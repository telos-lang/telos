//! Compiler-owned semantic API surface projection.
//!
//! Enumerates all documentable declarations, callable members, fields,
//! and relationships directly from canonical semantic database and snapshot authority.

use std::collections::BTreeMap;

use phalcom_common::modifier::Visibility;
use phalcom_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiMember, PortableApiRelationship, PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureToken,
    PortableApiSymbol, PortableApiSymbolKind, PortableApiTokenKind, PortableApiVisibility, PortableDocMemberSideV1,
};
use phalcom_modules::ModuleId;

use crate::declaration_type::{DeclaredTypeFact, DeclaredTypeState};
use crate::dispatch::CallableSignature;
use crate::documentation::DocumentationOwnerId;
use crate::enum_semantics::{AlgebraicCasePayloadKind, VariantInfo};
use crate::identity::DispatchSide;
use crate::signature::CallableParameterSemantic;
use crate::snapshot::SemanticSnapshot;
use crate::types::evidence::TypeKnowledge;
use crate::types::id::KindId;
use crate::types::kind::KindData;
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeTerm};
use crate::types::store::TypeStore;

/// Product of projecting semantic authority into portable API data.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ApiSurfaceProjection {
    pub symbols: Vec<PortableApiSymbol>,
    pub signatures: Vec<PortableApiSignature>,
    pub relationships: Vec<PortableApiRelationship>,
    pub total_eligible: usize,
}

fn is_operator(name: &str) -> bool {
    name.chars().next().is_some_and(|c| !c.is_alphanumeric() && c != '_')
}

fn format_callable_signature(name: &str, sig: &CallableSignature, side: DispatchSide, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    if side == DispatchSide::Class {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Modifier,
            text: "@class ".into(),
            target: None,
        });
    }
    tokens.push(PortableApiSignatureToken {
        kind: if is_operator(name) {
            PortableApiTokenKind::Operator
        } else {
            PortableApiTokenKind::Identifier
        },
        text: name.into(),
        target: None,
    });

    if let Some(generics) = &sig.generics {
        tokens.extend(format_type_parameters(generics, store));
    }

    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: "(".into(),
        target: None,
    });

    for (i, param) in sig.parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
            });
        }
        // The external label is the caller-facing name. `_` marks a positional parameter, and the local name is not shown.
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: param.external_label.as_ref().map_or("_", |label| label.as_str()).into(),
            target: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
        });
        let type_str = match &param.ty {
            TypeKnowledge::Known(evidence) => store.format_type(evidence.ty()),
            _ => "Any".to_string(),
        };
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Type,
            text: type_str.into(),
            target: None,
        });
    }

    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: ")".into(),
        target: None,
    });

    if let TypeKnowledge::Known(evidence) = &sig.return_type {
        let ret_str = store.format_type(evidence.ty());
        if ret_str != "Void" && ret_str != "()" {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: " -> ".into(),
                target: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Type,
                text: ret_str.into(),
                target: None,
            });
        }
    }

    tokens.extend(format_where_clause(sig.generics.as_ref(), store));
    tokens
}

/// Symbol id of a declaration: its dotted module path, then its name. Matches the ids of [`build_api_surface`] symbols.
fn declaration_symbol_id(declaration: &crate::identity::DeclarationId) -> String {
    let module = declaration.module.path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join(".");
    if module.is_empty() {
        declaration.name.to_string()
    } else {
        format!("{module}.{}", declaration.name)
    }
}

/// Type parameters with their kinds, as in `<T: Type, F: Type -> Type>`.
fn format_type_parameters(generics: &GenericSignature, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    if generics.parameters.is_empty() {
        return Vec::new();
    }
    let mut tokens = vec![PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: "<".into(),
        target: None,
    }];
    for (i, &param_id) in generics.parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
            });
        }
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::TypeParameter,
            text: store.type_parameter(param_id).name.clone(),
            target: None,
        });
        if let Some(&kind) = generics.parameter_kinds.get(i) {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ": ".into(),
                target: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Type,
                text: format_kind_syntax(kind, store).into(),
                target: None,
            });
        }
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: ">".into(),
        target: None,
    });
    tokens
}

/// A kind in Telos spelling: `Type -> Type`, with parentheses only around several or arrow parameters.
fn format_kind_syntax(kind: KindId, store: &TypeStore) -> String {
    match store.get_kind(kind) {
        KindData::Arrow { parameters, result } => {
            let result = format_kind_syntax(*result, store);
            match parameters.as_ref() {
                [single] if !matches!(store.get_kind(*single), KindData::Arrow { .. }) => format!("{} -> {result}", format_kind_syntax(*single, store)),
                parameters => {
                    let parameters = parameters
                        .iter()
                        .map(|&parameter| format_kind_syntax(parameter, store))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("({parameters}) -> {result}")
                }
            }
        }
        _ => store.format_kind(kind),
    }
}

/// Signature of a trait requirement, from its semantic callable signature.
fn format_requirement_signature(
    name: &str,
    side: DispatchSide,
    generics: Option<&GenericSignature>,
    parameters: &[CallableParameterSemantic],
    declared_return: &DeclaredTypeFact,
    store: &TypeStore,
) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    if side == DispatchSide::Class {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Modifier,
            text: "@class ".into(),
            target: None,
        });
    }
    tokens.push(PortableApiSignatureToken {
        kind: if is_operator(name) {
            PortableApiTokenKind::Operator
        } else {
            PortableApiTokenKind::Identifier
        },
        text: name.into(),
        target: None,
    });
    if let Some(generics) = generics {
        tokens.extend(format_type_parameters(generics, store));
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: "(".into(),
        target: None,
    });
    for (i, parameter) in parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
            });
        }
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: parameter.external_label.as_deref().unwrap_or("_").into(),
            target: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Type,
            text: format_declared_type(&parameter.declared_type, store).into(),
            target: None,
        });
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: ")".into(),
        target: None,
    });
    if matches!(declared_return.state, DeclaredTypeState::Known(_)) {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: " -> ".into(),
            target: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Type,
            text: format_declared_type(declared_return, store).into(),
            target: None,
        });
    }
    tokens.extend(format_where_clause(generics, store));
    tokens
}

/// The `where` clause of a declaration or callable, or nothing when it has no constraints.
fn format_where_clause(generics: Option<&GenericSignature>, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    let Some(generics) = generics.filter(|generics| !generics.constraints.is_empty()) else {
        return Vec::new();
    };
    let mut tokens = vec![
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Text,
            text: " ".into(),
            target: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Keyword,
            text: "where".into(),
            target: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Text,
            text: " ".into(),
            target: None,
        },
    ];
    for (i, constraint) in generics.constraints.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
            });
        }
        tokens.extend(format_constraint(constraint, store));
    }
    tokens
}

fn format_constraint(constraint: &GenericConstraint, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    let punctuation = |text: &str| PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: text.into(),
        target: None,
    };
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => {
            let mut tokens = format_term(subject, store);
            tokens.push(punctuation(" |= "));
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Type,
                text: trait_ref.declaration.name.to_string().into(),
                target: Some(declaration_symbol_id(&trait_ref.declaration).into()),
            });
            if !trait_ref.arguments.is_empty() {
                tokens.push(punctuation("<"));
                for (i, argument) in trait_ref.arguments.iter().enumerate() {
                    if i > 0 {
                        tokens.push(punctuation(", "));
                    }
                    tokens.push(PortableApiSignatureToken {
                        kind: PortableApiTokenKind::Type,
                        text: store.format_type(*argument).into(),
                        target: None,
                    });
                }
                tokens.push(punctuation(">"));
            }
            tokens
        }
        GenericConstraint::Subtype { lower, upper } => {
            let mut tokens = format_term(lower, store);
            tokens.push(punctuation(" <: "));
            tokens.extend(format_term(upper, store));
            tokens
        }
        GenericConstraint::Equivalent { left, right } => {
            let mut tokens = format_term(left, store);
            tokens.push(punctuation(" == "));
            tokens.extend(format_term(right, store));
            tokens
        }
    }
}

fn format_term(term: &TypeTerm, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    let text = match term {
        TypeTerm::Canonical(ty) => store.format_type(*ty),
        TypeTerm::SelfType(_) => "Self".to_string(),
        TypeTerm::Infer(_) => "_".to_string(),
    };
    vec![PortableApiSignatureToken {
        kind: PortableApiTokenKind::Type,
        text: text.into(),
        target: None,
    }]
}

/// Declaration header: `class A<T: Type> is B where …`. The name and superclass link to their declarations.
fn format_declaration_signature(
    name: &str,
    symbol_id: &str,
    kind: PortableApiSymbolKind,
    generics: Option<&GenericSignature>,
    superclass: Option<&str>,
    store: &TypeStore,
) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    let kw = match kind {
        PortableApiSymbolKind::Class => "class",
        PortableApiSymbolKind::Trait => "trait",
        // Algebraic enums are declared with `data`; `enum` is a retired keyword.
        PortableApiSymbolKind::Data | PortableApiSymbolKind::Enum => "data",
        PortableApiSymbolKind::TypeAlias => "type",
        _ => "declaration",
    };
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Keyword,
        text: kw.into(),
        target: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Text,
        text: " ".into(),
        target: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Identifier,
        text: name.into(),
        target: Some(symbol_id.into()),
    });
    if let Some(generics) = generics {
        tokens.extend(format_type_parameters(generics, store));
    }
    if let Some(super_name) = superclass {
        if !super_name.ends_with(".Object") && super_name != "Object" {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Text,
                text: " ".into(),
                target: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Keyword,
                text: "is".into(),
                target: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Text,
                text: " ".into(),
                target: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Type,
                text: super_name.into(),
                target: Some(super_name.into()),
            });
        }
    }
    tokens.extend(format_where_clause(generics, store));
    tokens
}

fn format_field_signature(name: &str, ty: &TypeKnowledge, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Keyword,
        text: "let".into(),
        target: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Text,
        text: " ".into(),
        target: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Identifier,
        text: name.into(),
        target: None,
    });
    if let TypeKnowledge::Known(evidence) = ty {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Type,
            text: store.format_type(evidence.ty()).into(),
            target: None,
        });
    }
    tokens
}

fn format_declared_type(fact: &DeclaredTypeFact, store: &TypeStore) -> String {
    match &fact.state {
        DeclaredTypeState::Known(TypeTerm::Canonical(ty)) => store.format_type(*ty),
        DeclaredTypeState::Known(TypeTerm::SelfType(_)) => "Self".to_string(),
        DeclaredTypeState::Known(TypeTerm::Infer(_)) | DeclaredTypeState::Dynamic(_) | DeclaredTypeState::Unknown(_) => "Any".to_string(),
    }
}

/// A stored data component, rendered as the field it declares: `let name: T`.
fn format_declared_field_signature(name: &str, declared: &DeclaredTypeFact, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    vec![
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Keyword,
            text: "let".into(),
            target: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Text,
            text: " ".into(),
            target: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Identifier,
            text: name.into(),
            target: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Type,
            text: format_declared_type(declared, store).into(),
            target: None,
        },
    ]
}

/// Renders a variant in declaration form: `Name`, `Name()`, `Name(label local: T)`, or
/// `Name { local: T }` for a record payload, whose labels are its field names.
fn format_variant_signature(name: &str, variant: &VariantInfo, store: &TypeStore) -> Vec<PortableApiSignatureToken> {
    let mut tokens = vec![PortableApiSignatureToken {
        kind: PortableApiTokenKind::Identifier,
        text: name.into(),
        target: None,
    }];
    let record = variant.payload_kind == AlgebraicCasePayloadKind::Record;
    let (open, close) = match variant.payload_kind {
        AlgebraicCasePayloadKind::Singleton => return tokens,
        AlgebraicCasePayloadKind::Record => (" { ", " }"),
        AlgebraicCasePayloadKind::Tuple | AlgebraicCasePayloadKind::ExplicitEmpty => ("(", ")"),
    };
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: open.into(),
        target: None,
    });
    for (i, field) in variant.fields.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
            });
        }
        // Tuple fields show their external label, or `_` when positional. Record fields are named by their own label.
        let label = if record {
            field.local_name.as_ref()
        } else {
            field.external_label.as_deref().unwrap_or("_")
        };
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: label.into(),
            target: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Type,
            text: format_declared_type(&field.declared_type, store).into(),
            target: None,
        });
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: close.into(),
        target: None,
    });
    tokens
}

/// Projects complete API surface from compiler semantic snapshot.
pub fn build_api_surface(
    snapshot: &SemanticSnapshot,
    modules: &[ModuleId],
    retention: DocumentationRetentionV1,
    is_exported: &dyn Fn(&ModuleId, &str) -> bool,
) -> ApiSurfaceProjection {
    let mut symbols = Vec::new();
    let mut signatures = BTreeMap::<String, PortableApiSignature>::new();
    let mut relationships = Vec::new();
    let mut total_eligible = 0;

    let source_index = snapshot.source_index();

    for module_id in modules {
        let module_path = module_id.path.components().iter().map(|c| c.as_str().to_string()).collect::<Vec<_>>();
        let module_path_boxed = module_path.iter().map(|s| s.as_str().into()).collect::<Vec<Box<str>>>().into_boxed_slice();
        let module_id_str = module_path.join(".");

        let module_doc = snapshot.documentation.get(&DocumentationOwnerId::Module(module_id.clone()));
        if module_doc.is_some() || !module_id_str.is_empty() {
            total_eligible += 1;
            symbols.push(PortableApiSymbol {
                id: if module_id_str.is_empty() {
                    "root".into()
                } else {
                    module_id_str.clone().into()
                },
                module: module_path_boxed.clone(),
                name: module_path.last().cloned().unwrap_or_else(|| "root".into()).into(),
                kind: PortableApiSymbolKind::Module,
                visibility: PortableApiVisibility::Public,
                documented: module_doc.is_some(),
                signature_id: None,
                summary: module_doc.and_then(|d| d.summary.clone()),
                body_markdown: module_doc.map(|d| d.body_markdown.clone()),
                type_params: Box::new([]),
                members: Box::new([]),
                superclass: None,
                conformances: Box::new([]),
            });
        }

        let Some(source_module) = source_index.module(module_id) else {
            continue;
        };

        for decl_id in source_module.structure.declaration_sources.keys() {
            let decl_name = decl_id.name.as_ref();
            let exported = is_exported(module_id, decl_name);
            if retention == DocumentationRetentionV1::Public && !exported {
                continue;
            }
            total_eligible += 1;

            let visibility = if exported {
                PortableApiVisibility::Public
            } else {
                PortableApiVisibility::Internal
            };

            let symbol_id = if module_id_str.is_empty() {
                decl_name.to_string()
            } else {
                format!("{module_id_str}.{decl_name}")
            };

            let kind = if snapshot.trait_headers.get(decl_id).is_some() {
                PortableApiSymbolKind::Trait
            } else if snapshot.type_aliases.get(decl_id).is_some() {
                PortableApiSymbolKind::TypeAlias
            } else if snapshot.data_semantics.get(decl_id).is_some() {
                PortableApiSymbolKind::Data
            } else if snapshot.enum_semantics.enum_info(decl_id).is_some() {
                PortableApiSymbolKind::Enum
            } else {
                PortableApiSymbolKind::Class
            };

            let generics = snapshot
                .declarations
                .get(decl_id)
                .and_then(|info| info.generic_signature.as_ref())
                .or_else(|| snapshot.trait_headers.get(decl_id).and_then(|header| header.generic_signature.as_ref()))
                .or_else(|| snapshot.enum_semantics.enum_info(decl_id).and_then(|info| info.generic_signature.as_ref()))
                .or_else(|| snapshot.data_semantics.get(decl_id).and_then(|info| info.generic_signature.as_ref()));
            let type_params: Vec<Box<str>> = generics
                .map(|sig| sig.parameters.iter().map(|&p| snapshot.store.type_parameter(p).name.clone()).collect())
                .unwrap_or_default();

            let superclass_name = snapshot.hierarchy.superclass(decl_id).map(|super_id| {
                let super_module = super_id
                    .module
                    .path
                    .components()
                    .iter()
                    .map(|c| c.as_str().to_string())
                    .collect::<Vec<_>>()
                    .join(".");
                if super_module.is_empty() {
                    super_id.name.to_string()
                } else {
                    format!("{super_module}.{}", super_id.name)
                }
            });

            if let Some(ref super_id) = superclass_name {
                relationships.push(PortableApiRelationship {
                    source: symbol_id.clone().into(),
                    target: super_id.clone().into(),
                    kind: PortableApiRelationshipKind::Inherits,
                });
            }

            let mut conformances = Vec::new();
            for (_, contribution) in snapshot.conformance_index.iter() {
                if contribution.target.declaration() == decl_id {
                    let trait_id = &contribution.trait_ref.declaration;
                    let trait_mod = trait_id
                        .module
                        .path
                        .components()
                        .iter()
                        .map(|c| c.as_str().to_string())
                        .collect::<Vec<_>>()
                        .join(".");
                    let trait_sym = if trait_mod.is_empty() {
                        trait_id.name.to_string()
                    } else {
                        format!("{trait_mod}.{}", trait_id.name)
                    };
                    conformances.push(trait_sym.clone().into());
                    relationships.push(PortableApiRelationship {
                        source: symbol_id.clone().into(),
                        target: trait_sym.into(),
                        kind: PortableApiRelationshipKind::ConformsTo,
                    });
                }
            }

            let decl_doc = snapshot.documentation.get(&DocumentationOwnerId::Declaration(decl_id.clone()));
            let sig_id = format!("sig:{symbol_id}");
            let decl_tokens = format_declaration_signature(decl_name, &symbol_id, kind, generics, superclass_name.as_deref(), &snapshot.store);
            signatures.insert(
                sig_id.clone(),
                PortableApiSignature {
                    id: sig_id.clone().into(),
                    tokens: decl_tokens.into_boxed_slice(),
                },
            );

            let mut members = Vec::new();

            // Every declared variant is a member, documented or not, and gets its own anchor.
            if let Some(enum_info) = snapshot.enum_semantics.enum_info(decl_id) {
                for variant_id in enum_info.variants.iter() {
                    let member_name = match &variant_id.selector.base {
                        phalcom_common::selector::SelectorBase::Named(name) => name.clone(),
                        phalcom_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    // The full selector identifies a variant: overloaded variants can share a base name.
                    let anchor = format!("{}:variant", variant_id.selector.encode());
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let signature_id: Option<Box<str>> = snapshot.enum_semantics.variant_info(variant_id).map(|variant| {
                        let member_tokens = format_variant_signature(&member_name, variant, &snapshot.store);
                        signatures.insert(
                            member_sig_id.clone(),
                            PortableApiSignature {
                                id: member_sig_id.clone().into(),
                                tokens: member_tokens.into_boxed_slice(),
                            },
                        );
                        member_sig_id.clone().into()
                    });
                    let variant_doc = snapshot.documentation.get(&DocumentationOwnerId::Variant(variant_id.clone()));

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        anchor: anchor.into(),
                        name: member_name.into(),
                        kind: PortableApiSymbolKind::Variant,
                        side: None,
                        signature_id,
                        summary: variant_doc.and_then(|d| d.summary.clone()),
                        body_markdown: variant_doc.map(|d| d.body_markdown.clone()),
                    });
                }
            }

            // A product data declaration's stored components are its fields.
            if let Some(data_info) = snapshot.data_semantics.get(decl_id) {
                for component in data_info.components.iter() {
                    let anchor = format!("{}:field", component.local_name);
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let member_tokens = format_declared_field_signature(&component.local_name, &component.declared_type, &snapshot.store);
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );
                    let component_doc = snapshot.documentation.get(&DocumentationOwnerId::DataComponent(component.id.clone()));

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        anchor: anchor.into(),
                        name: component.local_name.clone(),
                        kind: PortableApiSymbolKind::Field,
                        side: None,
                        signature_id: Some(member_sig_id.into()),
                        summary: component_doc.and_then(|d| d.summary.clone()),
                        body_markdown: component_doc.map(|d| d.body_markdown.clone()),
                    });
                }
            }

            // A trait's requirements are its methods, documented or not.
            if let Some(trait_surface) = snapshot.trait_surfaces.get(decl_id) {
                for (_, requirement) in trait_surface.members.iter() {
                    let member_name = match &requirement.callable.selector.base {
                        phalcom_common::selector::SelectorBase::Named(name) => name.clone(),
                        phalcom_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    let side = match requirement.callable.side {
                        DispatchSide::Instance => PortableDocMemberSideV1::Instance,
                        DispatchSide::Class => PortableDocMemberSideV1::Class,
                    };
                    let side_name = match side {
                        PortableDocMemberSideV1::Instance => "instance",
                        PortableDocMemberSideV1::Class => "class",
                    };
                    let anchor = format!("{}:{side_name}", requirement.callable.selector.encode());
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let signature = &requirement.signature;
                    let member_tokens = format_requirement_signature(
                        &member_name,
                        requirement.callable.side,
                        signature.generics.as_ref(),
                        &signature.parameters,
                        &signature.declared_return,
                        &snapshot.store,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );
                    let requirement_doc = snapshot.documentation.get(&DocumentationOwnerId::Callable(requirement.callable.clone()));

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        anchor: anchor.into(),
                        name: member_name.into(),
                        kind: PortableApiSymbolKind::Method,
                        side: Some(side),
                        signature_id: Some(member_sig_id.into()),
                        summary: requirement_doc.and_then(|d| d.summary.clone()),
                        body_markdown: requirement_doc.map(|d| d.body_markdown.clone()),
                    });
                }
            }

            if let Some(surface) = snapshot.surfaces.get(decl_id) {
                // Instance callables
                for (selector, sig) in surface.instance.callable_signatures.iter() {
                    if retention == DocumentationRetentionV1::Public
                        && surface.instance.callable_visibility.get(selector).copied().unwrap_or_default() != Visibility::Public
                    {
                        continue;
                    }
                    let member_name = match &selector.base {
                        phalcom_common::selector::SelectorBase::Named(name) => name.clone(),
                        phalcom_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    let anchor = format!("{}:instance", selector.encode());
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let member_tokens = format_callable_signature(&member_name, sig, DispatchSide::Instance, &snapshot.store);
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );

                    let callable_id = surface.instance.callables_by_selector.get(selector).cloned();
                    let member_doc = callable_id.and_then(|cid| snapshot.documentation.get(&DocumentationOwnerId::Callable(cid)));

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        anchor: anchor.into(),
                        name: member_name.clone().into(),
                        kind: PortableApiSymbolKind::Method,
                        side: Some(PortableDocMemberSideV1::Instance),
                        signature_id: Some(member_sig_id.into()),
                        summary: member_doc.and_then(|d| d.summary.clone()),
                        body_markdown: member_doc.map(|d| d.body_markdown.clone()),
                    });
                }

                // Class callables
                for (selector, sig) in surface.class.callable_signatures.iter() {
                    if retention == DocumentationRetentionV1::Public
                        && surface.class.callable_visibility.get(selector).copied().unwrap_or_default() != Visibility::Public
                    {
                        continue;
                    }
                    let member_name = match &selector.base {
                        phalcom_common::selector::SelectorBase::Named(name) => name.clone(),
                        phalcom_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    let anchor = format!("{}:class", selector.encode());
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let member_tokens = format_callable_signature(&member_name, sig, DispatchSide::Class, &snapshot.store);
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );

                    let callable_id = surface.class.callables_by_selector.get(selector).cloned();
                    let member_doc = callable_id.and_then(|cid| snapshot.documentation.get(&DocumentationOwnerId::Callable(cid)));

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        anchor: anchor.into(),
                        name: member_name.clone().into(),
                        kind: PortableApiSymbolKind::Method,
                        side: Some(PortableDocMemberSideV1::Class),
                        signature_id: Some(member_sig_id.into()),
                        summary: member_doc.and_then(|d| d.summary.clone()),
                        body_markdown: member_doc.map(|d| d.body_markdown.clone()),
                    });
                }

                // Fields
                for (field_name, field_id) in surface.instance.fields_by_name.iter() {
                    if retention == DocumentationRetentionV1::Public
                        && surface.instance.field_visibility.get(field_name).copied().unwrap_or_default() != Visibility::Public
                    {
                        continue;
                    }
                    let anchor = format!("{field_name}:field");
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let field_doc = snapshot.documentation.get(&DocumentationOwnerId::Field(field_id.clone()));
                    let ty_knowledge = surface
                        .instance
                        .get_field(field_name)
                        .cloned()
                        .unwrap_or(TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence));
                    let field_tokens = format_field_signature(field_name, &ty_knowledge, &snapshot.store);
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: field_tokens.into_boxed_slice(),
                        },
                    );

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        anchor: anchor.into(),
                        name: field_name.clone().into(),
                        kind: PortableApiSymbolKind::Field,
                        side: Some(PortableDocMemberSideV1::Instance),
                        signature_id: Some(member_sig_id.into()),
                        summary: field_doc.and_then(|d| d.summary.clone()),
                        body_markdown: field_doc.map(|d| d.body_markdown.clone()),
                    });
                }
            }

            symbols.push(PortableApiSymbol {
                id: symbol_id.into(),
                module: module_path_boxed.clone(),
                name: decl_name.into(),
                kind,
                visibility,
                documented: decl_doc.is_some(),
                signature_id: Some(sig_id.into()),
                summary: decl_doc.and_then(|d| d.summary.clone()),
                body_markdown: decl_doc.map(|d| d.body_markdown.clone()),
                type_params: type_params.into_boxed_slice(),
                members: members.into_boxed_slice(),
                superclass: superclass_name.map(Into::into),
                conformances: conformances.into_boxed_slice(),
            });
        }
    }

    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    relationships.sort_by(|a, b| (&a.source, &a.target, a.kind as u8).cmp(&(&b.source, &b.target, b.kind as u8)));
    relationships.dedup();

    ApiSurfaceProjection {
        symbols,
        signatures: signatures.into_values().collect(),
        relationships,
        total_eligible,
    }
}
