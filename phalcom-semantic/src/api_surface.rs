//! Compiler-owned semantic API surface projection.
//!
//! Enumerates all documentable declarations, callable members, fields,
//! and relationships directly from canonical semantic database and snapshot authority.

use std::collections::BTreeMap;

use phalcom_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiMember, PortableApiRelationship, PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureToken,
    PortableApiSymbol, PortableApiSymbolKind, PortableApiTokenKind, PortableApiVisibility, PortableDocMemberSideV1,
};
use phalcom_modules::ModuleId;

use crate::dispatch::CallableSignature;
use crate::documentation::DocumentationOwnerId;
use crate::identity::DispatchSide;
use crate::snapshot::SemanticSnapshot;
use crate::types::evidence::TypeKnowledge;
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
        kind: PortableApiTokenKind::Keyword,
        text: "fn".into(),
        target: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Text,
        text: " ".into(),
        target: None,
    });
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
        if !generics.parameters.is_empty() {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: "<".into(),
                target: None,
            });
            for (i, &param_id) in generics.parameters.iter().enumerate() {
                if i > 0 {
                    tokens.push(PortableApiSignatureToken {
                        kind: PortableApiTokenKind::Punctuation,
                        text: ", ".into(),
                        target: None,
                    });
                }
                let param_name = store.type_parameter(param_id).name.clone();
                tokens.push(PortableApiSignatureToken {
                    kind: PortableApiTokenKind::TypeParameter,
                    text: param_name.into(),
                    target: None,
                });
            }
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ">".into(),
                target: None,
            });
        }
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
        if let Some(label) = &param.external_label {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Parameter,
                text: label.as_str().into(),
                target: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Text,
                text: " ".into(),
                target: None,
            });
        }
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: param.local_name.as_str().into(),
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

    tokens
}

fn format_declaration_signature(name: &str, kind: PortableApiSymbolKind, type_params: &[Box<str>], superclass: Option<&str>) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    let kw = match kind {
        PortableApiSymbolKind::Class => "class",
        PortableApiSymbolKind::Trait => "trait",
        PortableApiSymbolKind::Data => "data",
        PortableApiSymbolKind::Enum => "enum",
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
        target: None,
    });
    if !type_params.is_empty() {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: "<".into(),
            target: None,
        });
        for (i, param) in type_params.iter().enumerate() {
            if i > 0 {
                tokens.push(PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Punctuation,
                    text: ", ".into(),
                    target: None,
                });
            }
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::TypeParameter,
                text: param.clone(),
                target: None,
            });
        }
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ">".into(),
            target: None,
        });
    }
    if let Some(super_name) = superclass {
        if !super_name.ends_with(".Object") && super_name != "Object" {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: " : ".into(),
                target: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Type,
                text: super_name.into(),
                target: Some(super_name.into()),
            });
        }
    }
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

        for (decl_id, _) in &source_module.structure.declaration_sources {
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

            let mut type_params = Vec::new();
            if let Some(decl_info) = snapshot.declarations.get(decl_id) {
                if let Some(sig) = &decl_info.generic_signature {
                    for &p in sig.parameters.iter() {
                        type_params.push(snapshot.store.type_parameter(p).name.clone().into());
                    }
                }
            } else if let Some(trait_header) = snapshot.trait_headers.get(decl_id) {
                if let Some(sig) = &trait_header.generic_signature {
                    for &p in sig.parameters.iter() {
                        type_params.push(snapshot.store.type_parameter(p).name.clone().into());
                    }
                }
            }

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
            let decl_tokens = format_declaration_signature(decl_name, kind, &type_params, superclass_name.as_deref());
            signatures.insert(
                sig_id.clone(),
                PortableApiSignature {
                    id: sig_id.clone().into(),
                    tokens: decl_tokens.into_boxed_slice(),
                },
            );

            let mut members = Vec::new();

            if let Some(surface) = snapshot.surfaces.get(decl_id) {
                // Instance callables
                for (selector, sig) in surface.instance.callable_signatures.iter() {
                    let member_name = match &selector.base {
                        phalcom_common::selector::SelectorBase::Named(name) => name.clone(),
                        phalcom_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    let anchor = format!("{member_name}:instance");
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
                    let member_name = match &selector.base {
                        phalcom_common::selector::SelectorBase::Named(name) => name.clone(),
                        phalcom_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    let anchor = format!("{member_name}:class");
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
