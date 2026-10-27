//! Compiler-owned semantic API surface projection.
//!
//! Enumerates all documentable declarations, callable members, fields,
//! and relationships directly from canonical semantic database and snapshot authority.

use std::collections::BTreeMap;

use phalcom_common::modifier::{ImplementationKind, Visibility};
use phalcom_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiEntityRefV1, PortableApiMember, PortableApiRelationship, PortableApiRelationshipKind, PortableApiSignature,
    PortableApiSignatureToken, PortableApiSymbol, PortableApiSymbolKind, PortableApiTokenKind, PortableApiVisibility, PortableDocMemberSideV1,
};
use phalcom_modules::ModuleId;

use crate::declaration_type::{DeclaredTypeFact, DeclaredTypeState};
use crate::dispatch::CallableSignature;
use crate::documentation::DocumentationOwnerId;
use crate::enum_semantics::{AlgebraicCasePayloadKind, VariantInfo};
use crate::identity::{CallableId, CallableOwnerId, DispatchSide};
use crate::metadata::stable_identity::StableIdentityContext;
use crate::signature::CallableParameterSemantic;
use crate::snapshot::SemanticSnapshot;
use crate::types::evidence::TypeKnowledge;
use crate::types::id::{KindId, TypeId};
use crate::types::kind::KindData;
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeTerm};
use crate::types::store::{TypeData, TypeStore};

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

fn stable_type_target(ty: TypeId, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Option<PortableApiEntityRefV1> {
    let declaration = match store.get(ty) {
        TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => declaration,
        TypeData::Applied { origin, .. } => return stable_type_target(*origin, store, identity_context),
        TypeData::ExactCase { enum_type, .. } => return stable_type_target(*enum_type, store, identity_context),
        _ => return None,
    };
    Some(PortableApiEntityRefV1::Declaration(
        crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
    ))
}

fn signature_token(kind: PortableApiTokenKind, text: impl Into<Box<str>>, target_entity: Option<PortableApiEntityRefV1>) -> PortableApiSignatureToken {
    PortableApiSignatureToken {
        kind,
        text: text.into(),
        target: None,
        target_entity,
    }
}

fn append_keyword(tokens: &mut Vec<PortableApiSignatureToken>, keyword: &str) {
    tokens.push(signature_token(PortableApiTokenKind::Keyword, keyword, None));
    tokens.push(signature_token(PortableApiTokenKind::Text, " ", None));
}

fn declaration_modifiers(snapshot: &SemanticSnapshot, declaration: &crate::identity::DeclarationId) -> (ImplementationKind, bool) {
    snapshot
        .sources
        .get(&declaration.module)
        .and_then(|unit| {
            unit.program.statements.iter().find_map(|statement| match statement {
                phalcom_ast::ast::Statement::Class(definition) if definition.name == declaration.name.as_ref() => {
                    Some((definition.implementation, definition.is_primitive))
                }
                phalcom_ast::ast::Statement::Data(definition) if definition.name == declaration.name.as_ref() => Some((definition.implementation, false)),
                phalcom_ast::ast::Statement::TypeDefinition(definition) if definition.name == declaration.name.as_ref() => Some((definition.implementation, false)),
                #[allow(deprecated)]
                phalcom_ast::ast::Statement::TypeAlias(definition) if definition.name == declaration.name.as_ref() => Some((definition.implementation, false)),
                _ => None,
            })
        })
        .unwrap_or((ImplementationKind::Phalcom, false))
}

fn callable_source_modifiers(snapshot: &SemanticSnapshot, callable: &CallableId, native_fallback: bool) -> (ImplementationKind, bool) {
    let CallableOwnerId::Declaration(owner) = &callable.owner else {
        return (if native_fallback { ImplementationKind::Native } else { ImplementationKind::Phalcom }, false);
    };
    let source_member = snapshot.sources.get(&owner.module).and_then(|unit| {
        unit.program.statements.iter().find_map(|statement| {
            let phalcom_ast::ast::Statement::Class(class) = statement else { return None };
            if class.name != owner.name.as_ref() { return None; }
            class.members.iter().find_map(|member| {
                use phalcom_ast::ast::ClassMember;
                let (name, is_static, kind, implementation, is_primitive, params) = match member {
                    ClassMember::Method(method) => (method.name.as_str(), method.is_static, phalcom_common::selector::SelectorKind::Method, method.implementation, method.is_primitive, method.params.as_slice()),
                    ClassMember::Getter(getter) => (getter.name.as_str(), getter.is_static, phalcom_common::selector::SelectorKind::Getter, getter.implementation, getter.is_primitive, &[][..]),
                    ClassMember::Setter(setter) => (setter.name.as_str(), setter.is_static, phalcom_common::selector::SelectorKind::Setter, setter.implementation, setter.is_primitive, std::slice::from_ref(&setter.param)),
                    _ => return None,
                };
                let phalcom_common::selector::SelectorBase::Named(selector_name) = &callable.selector.base else { return None; };
                if name != selector_name || is_static != (callable.side == DispatchSide::Class) || kind != callable.selector.kind || params.len() != callable.selector.slots.len() {
                    return None;
                }
                let slots_match = params.iter().zip(callable.selector.slots.iter()).all(|(param, slot)| match (param.label.as_deref(), slot) {
                    (None, phalcom_common::selector::SelectorSlot::Positional) => true,
                    (Some(label), phalcom_common::selector::SelectorSlot::Label(slot_label)) => label == slot_label,
                    _ => false,
                });
                slots_match.then_some((implementation, is_primitive))
            })
        })
    });
    source_member.unwrap_or((if native_fallback { ImplementationKind::Native } else { ImplementationKind::Phalcom }, false))
}

fn source_type_tokens(source: &str, annotation: &phalcom_ast::ast::TypeAnnotation, binders: &[String]) -> Vec<PortableApiSignatureToken> {
    let Some(expression) = source.get(annotation.range.start..annotation.range.end) else { return Vec::new(); };
    let mut tokens = Vec::new();
    let mut chars = expression.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        if ch.is_whitespace() {
            if tokens.last().is_some_and(|token: &PortableApiSignatureToken| !token.text.ends_with(' ')) {
                tokens.push(signature_token(PortableApiTokenKind::Text, " ", None));
            }
            continue;
        }
        if ch == '_' || ch.is_alphabetic() {
            let mut end = start + ch.len_utf8();
            while let Some(&(next, next_ch)) = chars.peek() {
                if next_ch == '_' || next_ch.is_alphanumeric() { chars.next(); end = next + next_ch.len_utf8(); } else { break; }
            }
            let text = &expression[start..end];
            let kind = if binders.iter().any(|binder| binder == text) { PortableApiTokenKind::TypeParameter } else { PortableApiTokenKind::Type };
            tokens.push(signature_token(kind, text, None));
            continue;
        }
        let pair = expression.get(start..start + 2);
        if pair == Some("::") || pair == Some("->") {
            chars.next();
            tokens.push(signature_token(if pair == Some("->") { PortableApiTokenKind::Operator } else { PortableApiTokenKind::Punctuation }, pair.unwrap(), None));
            continue;
        }
        let mut end = start + ch.len_utf8();
        if ch == '*' || ch == '|' {
            while let Some(&(next, next_ch)) = chars.peek() { if next_ch == ch { chars.next(); end = next + next_ch.len_utf8(); } else { break; } }
        }
        tokens.push(signature_token(if ch == '*' || ch == '|' { PortableApiTokenKind::Operator } else if ch.is_ascii_digit() { PortableApiTokenKind::Literal } else { PortableApiTokenKind::Punctuation }, &expression[start..end], None));
    }
    tokens
}

fn source_type_alias(snapshot: &SemanticSnapshot, declaration: &crate::identity::DeclarationId) -> Option<(String, phalcom_ast::ast::TypeAnnotation, Vec<String>)> {
    let unit = snapshot.sources.get(&declaration.module)?;
    let definition = unit.program.statements.iter().find_map(|statement| match statement {
        phalcom_ast::ast::Statement::TypeDefinition(definition) if definition.name == declaration.name.as_ref() => Some(definition),
        #[allow(deprecated)]
        phalcom_ast::ast::Statement::TypeAlias(definition) if definition.name == declaration.name.as_ref() => Some(definition),
        _ => None,
    })?;
    Some((unit.text.to_string(), definition.type_form_body()?.clone(), definition.generic_parameters().iter().map(|parameter| parameter.name.clone()).collect()))
}

fn row_signature_tokens(row: crate::types::id::RecordRowId, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<PortableApiSignatureToken> {
    use crate::types::row::{AnonymousRecordRemainder, RecordRowTail};
    let row = store.record_row(row);
    let mut tokens = vec![signature_token(PortableApiTokenKind::Punctuation, "{", None)];
    let mut has_item = false;
    for field in row.fields.iter() {
        if has_item {
            tokens.push(signature_token(PortableApiTokenKind::Punctuation, ", ", None));
        }
        has_item = true;
        let key = match &field.key {
            crate::field_key::FieldKey::Symbol(name) => name.to_string(),
            other => format!("[{other}]"),
        };
        tokens.push(signature_token(PortableApiTokenKind::Identifier, key, None));
        tokens.push(signature_token(
            PortableApiTokenKind::Punctuation,
            if field.presence.is_optional() { "?: " } else { ": " },
            None,
        ));
        tokens.extend(type_signature_tokens(field.ty, store, identity_context));
    }
    if !matches!(row.tail, RecordRowTail::Closed) {
        if has_item {
            tokens.push(signature_token(PortableApiTokenKind::Punctuation, ", ", None));
        }
        tokens.push(signature_token(PortableApiTokenKind::Punctuation, "**", None));
        match row.tail {
            RecordRowTail::Closed => {}
            RecordRowTail::Parameter(parameter) => tokens.push(signature_token(
                PortableApiTokenKind::TypeParameter,
                store.type_parameter(parameter).name.as_ref(),
                None,
            )),
            RecordRowTail::Projection(ty) => tokens.extend(type_signature_tokens(ty, store, identity_context)),
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
                tokens.push(signature_token(PortableApiTokenKind::Punctuation, "[", None));
                tokens.extend(type_signature_tokens(key_type, store, identity_context));
                tokens.push(signature_token(PortableApiTokenKind::Punctuation, "]: ...", None));
            }
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                tokens.push(signature_token(PortableApiTokenKind::Punctuation, "[", None));
                tokens.extend(type_signature_tokens(key_type, store, identity_context));
                tokens.push(signature_token(PortableApiTokenKind::Punctuation, "]: ", None));
                tokens.extend(type_signature_tokens(value_type, store, identity_context));
            }
        }
    }
    tokens.push(signature_token(PortableApiTokenKind::Punctuation, "}", None));
    tokens
}

/// Preserve the shape of common compound types so each nominal component can
/// link to its canonical declaration identity. Less common structural forms
/// retain the canonical TypeStore spelling as one unlinked span.
fn type_signature_tokens(ty: TypeId, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<PortableApiSignatureToken> {
    let punctuation = |text: &str| signature_token(PortableApiTokenKind::Punctuation, text, None);
    match store.get(ty) {
        TypeData::Nominal { declaration } => vec![signature_token(
            PortableApiTokenKind::Type,
            declaration.name.as_ref(),
            Some(PortableApiEntityRefV1::Declaration(
                crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
            )),
        )],
        TypeData::ClassObject { declaration } => vec![
            signature_token(PortableApiTokenKind::Keyword, "class ", None),
            signature_token(
                PortableApiTokenKind::Type,
                declaration.name.as_ref(),
                Some(PortableApiEntityRefV1::Declaration(
                    crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
                )),
            ),
        ],
        TypeData::Applied { origin, arguments } => {
            let mut tokens = type_signature_tokens(*origin, store, identity_context);
            tokens.push(punctuation("<"));
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                match argument {
                    crate::types::store::StaticArgument::Term(argument) => tokens.extend(type_signature_tokens(*argument, store, identity_context)),
                    crate::types::store::StaticArgument::RecordRow(row) => tokens.extend(row_signature_tokens(*row, store, identity_context)),
                    crate::types::store::StaticArgument::DynamicType => tokens.push(signature_token(PortableApiTokenKind::Type, "Dynamic", None)),
                }
            }
            tokens.push(punctuation(">"));
            tokens
        }
        TypeData::Union(types) => {
            let mut tokens = Vec::new();
            for (index, member) in types.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(" | "));
                }
                tokens.extend(type_signature_tokens(*member, store, identity_context));
            }
            tokens
        }
        TypeData::Record(row) => row_signature_tokens(*row, store, identity_context),
        TypeData::Tuple(tuple) => {
            let mut tokens = vec![punctuation("(")];
            let mut has_item = false;
            for element in tuple.elements.iter() {
                if has_item {
                    tokens.push(punctuation(", "));
                }
                has_item = true;
                if let Some(label) = &element.label {
                    tokens.push(signature_token(PortableApiTokenKind::Parameter, label.as_ref(), None));
                    tokens.push(punctuation(": "));
                }
                tokens.extend(type_signature_tokens(element.ty, store, identity_context));
            }
            for (remainder, marker) in [(tuple.positional_remainder, "*:"), (tuple.labeled_remainder, "**:")] {
                match remainder {
                    crate::types::store::AnonymousTupleRemainder::None => {}
                    crate::types::store::AnonymousTupleRemainder::Unconstrained => {
                        if has_item {
                            tokens.push(punctuation(", "));
                        }
                        has_item = true;
                        tokens.push(punctuation(marker));
                    }
                    crate::types::store::AnonymousTupleRemainder::Typed(remainder_ty) => {
                        if has_item {
                            tokens.push(punctuation(", "));
                        }
                        has_item = true;
                        tokens.push(punctuation(&format!("{marker} ")));
                        tokens.extend(type_signature_tokens(remainder_ty, store, identity_context));
                    }
                }
            }
            tokens.push(punctuation(")"));
            tokens
        }
        TypeData::Callable(callable) => {
            let mut tokens = vec![punctuation("(")];
            for (index, parameter) in callable.parameters.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                let rest = match parameter.rest {
                    phalcom_ast::ast::RestMode::None => "",
                    phalcom_ast::ast::RestMode::Positional => "*",
                    phalcom_ast::ast::RestMode::Labeled => "**",
                    phalcom_ast::ast::RestMode::Complete => "***",
                };
                if !rest.is_empty() {
                    tokens.push(punctuation(rest));
                }
                if let Some(label) = &parameter.label {
                    tokens.push(signature_token(PortableApiTokenKind::Parameter, label.as_ref(), None));
                    tokens.push(punctuation(": "));
                }
                tokens.extend(type_signature_tokens(parameter.ty, store, identity_context));
            }
            tokens.push(punctuation(") -> "));
            tokens.extend(type_signature_tokens(callable.return_type, store, identity_context));
            tokens
        }
        _ => vec![signature_token(
            PortableApiTokenKind::Type,
            store.format_type(ty),
            stable_type_target(ty, store, identity_context),
        )],
    }
}

fn declared_type_signature_tokens(fact: &DeclaredTypeFact, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<PortableApiSignatureToken> {
    match &fact.state {
        DeclaredTypeState::Known(TypeTerm::Canonical(ty)) => type_signature_tokens(*ty, store, identity_context),
        DeclaredTypeState::Known(TypeTerm::SelfType(_)) => vec![signature_token(PortableApiTokenKind::Type, "Self", None)],
        DeclaredTypeState::Dynamic(_) => vec![signature_token(PortableApiTokenKind::Type, "Dynamic", None)],
        DeclaredTypeState::Known(TypeTerm::Infer(_)) | DeclaredTypeState::Unknown(_) => {
            vec![signature_token(PortableApiTokenKind::Type, "_", None)]
        }
    }
}

fn format_callable_signature(
    name: &str,
    sig: &CallableSignature,
    side: DispatchSide,
    implementation: ImplementationKind,
    is_primitive: bool,
    entity: Option<PortableApiEntityRefV1>,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    if !implementation.is_phalcom() {
        append_keyword(&mut tokens, implementation.as_str());
    }
    if is_primitive {
        append_keyword(&mut tokens, "primitive");
    }
    if side == DispatchSide::Class {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Modifier,
            text: "@class ".into(),
            target: None,
            target_entity: None,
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
        target_entity: entity,
    });

    if let Some(generics) = &sig.generics {
        tokens.extend(format_type_parameters(generics, store));
    }

    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: "(".into(),
        target: None,
        target_entity: None,
    });

    for (i, param) in sig.parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
            });
        }
        let rest = match param.rest {
            phalcom_ast::ast::RestMode::None => "",
            phalcom_ast::ast::RestMode::Positional => "*",
            phalcom_ast::ast::RestMode::Labeled => "**",
            phalcom_ast::ast::RestMode::Complete => "***",
        };
        if !rest.is_empty() {
            tokens.push(signature_token(PortableApiTokenKind::Punctuation, rest, None));
        }
        // Preserve both call-site and local spellings when the source declares
        // distinct names, for example `_ value` or `input value`.
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: if param.rest != phalcom_ast::ast::RestMode::None {
                param.local_name.clone().into_boxed_str()
            } else {
                match param.external_label.as_deref() {
                    Some(label) if label != param.local_name.as_str() => format!("{label} {}", param.local_name).into_boxed_str(),
                    Some(label) => label.into(),
                    None => format!("_ {}", param.local_name).into_boxed_str(),
                }
            },
            target: None,
            target_entity: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
        });
        match &param.ty {
            TypeKnowledge::Known(evidence) => tokens.extend(type_signature_tokens(evidence.ty(), store, identity_context)),
            TypeKnowledge::Dynamic(_) => tokens.push(signature_token(PortableApiTokenKind::Type, "Dynamic", None)),
            TypeKnowledge::Unknown(_) => tokens.push(signature_token(PortableApiTokenKind::Type, "_", None)),
        }
    }

    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: ")".into(),
        target: None,
        target_entity: None,
    });

    if let TypeKnowledge::Known(evidence) = &sig.return_type {
        let ret_str = store.format_type(evidence.ty());
        if ret_str != "Void" && ret_str != "()" {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: " -> ".into(),
                target: None,
                target_entity: None,
            });
            tokens.extend(type_signature_tokens(evidence.ty(), store, identity_context));
        }
    }

    tokens.extend(format_where_clause(sig.generics.as_ref(), store, identity_context));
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
        target_entity: None,
    }];
    for (i, &param_id) in generics.parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
            });
        }
        let parameter = store.type_parameter(param_id);
        let (mode, is_pack) = match parameter.mode {
            crate::types::parameter::GenericParameterMode::Single => ("", false),
            crate::types::parameter::GenericParameterMode::PositionalPack => ("*", true),
            crate::types::parameter::GenericParameterMode::LabeledPack => ("**", true),
            crate::types::parameter::GenericParameterMode::CompletePack => ("***", true),
        };
        if !mode.is_empty() {
            tokens.push(signature_token(PortableApiTokenKind::Operator, mode, None));
        }
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::TypeParameter,
            text: parameter.name.clone(),
            target: None,
            target_entity: None,
        });
        if !is_pack {
            if let Some(&kind) = generics.parameter_kinds.get(i) {
                tokens.push(PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Punctuation,
                    text: ": ".into(),
                    target: None,
                    target_entity: None,
                });
                tokens.push(PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Type,
                    text: format_kind_syntax(kind, store).into(),
                    target: None,
                    target_entity: None,
                });
            }
        }
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: ">".into(),
        target: None,
        target_entity: None,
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
    identity_context: &StableIdentityContext<'_>,
) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    if side == DispatchSide::Class {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Modifier,
            text: "@class ".into(),
            target: None,
            target_entity: None,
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
        target_entity: None,
    });
    if let Some(generics) = generics {
        tokens.extend(format_type_parameters(generics, store));
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: "(".into(),
        target: None,
        target_entity: None,
    });
    for (i, parameter) in parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
            });
        }
        let rest = match parameter.rest {
            phalcom_ast::ast::RestMode::None => "",
            phalcom_ast::ast::RestMode::Positional => "*",
            phalcom_ast::ast::RestMode::Labeled => "**",
            phalcom_ast::ast::RestMode::Complete => "***",
        };
        if !rest.is_empty() {
            tokens.push(signature_token(PortableApiTokenKind::Punctuation, rest, None));
        }
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: if parameter.rest != phalcom_ast::ast::RestMode::None {
                parameter.local_name.clone()
            } else {
                match parameter.external_label.as_deref() {
                    Some(label) if label != parameter.local_name.as_ref() => format!("{label} {}", parameter.local_name).into_boxed_str(),
                    Some(label) => label.into(),
                    None => format!("_ {}", parameter.local_name).into_boxed_str(),
                }
            },
            target: None,
            target_entity: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
        });
        tokens.extend(declared_type_signature_tokens(&parameter.declared_type, store, identity_context));
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: ")".into(),
        target: None,
        target_entity: None,
    });
    if matches!(declared_return.state, DeclaredTypeState::Known(_)) {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: " -> ".into(),
            target: None,
            target_entity: None,
        });
        tokens.extend(declared_type_signature_tokens(declared_return, store, identity_context));
    }
    tokens.extend(format_where_clause(generics, store, identity_context));
    tokens
}

/// The `where` clause of a declaration or callable, or nothing when it has no constraints.
fn format_where_clause(generics: Option<&GenericSignature>, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<PortableApiSignatureToken> {
    let Some(generics) = generics.filter(|generics| !generics.constraints.is_empty()) else {
        return Vec::new();
    };
    let mut tokens = vec![
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Text,
            text: " ".into(),
            target: None,
            target_entity: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Keyword,
            text: "where".into(),
            target: None,
            target_entity: None,
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Text,
            text: " ".into(),
            target: None,
            target_entity: None,
        },
    ];
    for (i, constraint) in generics.constraints.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
            });
        }
        tokens.extend(format_constraint(constraint, store, identity_context));
    }
    tokens
}

fn format_constraint(constraint: &GenericConstraint, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<PortableApiSignatureToken> {
    let punctuation = |text: &str| PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: text.into(),
        target: None,
        target_entity: None,
    };
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => {
            let mut tokens = format_term(subject, store, identity_context);
            tokens.push(punctuation(" |= "));
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Type,
                text: trait_ref.declaration.name.to_string().into(),
                target: Some(declaration_symbol_id(&trait_ref.declaration).into()),
                target_entity: Some(PortableApiEntityRefV1::Declaration(
                    crate::metadata::stable_identity::to_stable_declaration_with_context(&trait_ref.declaration, identity_context),
                )),
            });
            if !trait_ref.arguments.is_empty() {
                tokens.push(punctuation("<"));
                for (i, argument) in trait_ref.arguments.iter().enumerate() {
                    if i > 0 {
                        tokens.push(punctuation(", "));
                    }
                    tokens.extend(type_signature_tokens(*argument, store, identity_context));
                }
                tokens.push(punctuation(">"));
            }
            tokens
        }
        GenericConstraint::Subtype { lower, upper } => {
            let mut tokens = format_term(lower, store, identity_context);
            tokens.push(punctuation(" <: "));
            tokens.extend(format_term(upper, store, identity_context));
            tokens
        }
        GenericConstraint::Equivalent { left, right } => {
            let mut tokens = format_term(left, store, identity_context);
            tokens.push(punctuation(" == "));
            tokens.extend(format_term(right, store, identity_context));
            tokens
        }
    }
}

fn format_term(term: &TypeTerm, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<PortableApiSignatureToken> {
    match term {
        TypeTerm::Canonical(ty) => type_signature_tokens(*ty, store, identity_context),
        TypeTerm::SelfType(_) => vec![signature_token(PortableApiTokenKind::Type, "Self", None)],
        TypeTerm::Infer(_) => vec![signature_token(PortableApiTokenKind::Type, "_", None)],
    }
}

/// Declaration header: `class A<T: Type> is B where …`. The name and superclass link to their declarations.
fn format_declaration_signature(
    name: &str,
    symbol_id: &str,
    declaration: &crate::identity::DeclarationId,
    snapshot: &SemanticSnapshot,
    kind: PortableApiSymbolKind,
    generics: Option<&GenericSignature>,
    superclass: Option<&str>,
    superclass_declaration: Option<&crate::identity::DeclarationId>,
    supertype: Option<TypeId>,
    alias_form: Option<TypeId>,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    let (implementation, is_primitive) = declaration_modifiers(snapshot, declaration);
    if !implementation.is_phalcom() {
        append_keyword(&mut tokens, implementation.as_str());
    }
    if is_primitive {
        append_keyword(&mut tokens, "primitive");
    }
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
        target_entity: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Text,
        text: " ".into(),
        target: None,
        target_entity: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Identifier,
        text: name.into(),
        target: Some(symbol_id.into()),
        target_entity: Some(PortableApiEntityRefV1::Declaration(
            crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
        )),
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
                target_entity: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Keyword,
                text: "is".into(),
                target: None,
                target_entity: None,
            });
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Text,
                text: " ".into(),
                target: None,
                target_entity: None,
            });
            if let Some(supertype) = supertype {
                tokens.extend(type_signature_tokens(supertype, store, identity_context));
            } else {
                tokens.push(PortableApiSignatureToken {
                    kind: PortableApiTokenKind::Type,
                    text: super_name.into(),
                    target: Some(super_name.into()),
                    target_entity: superclass_declaration.map(|declaration| {
                        PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                            declaration,
                            identity_context,
                        ))
                    }),
                });
            }
        }
    }
    if kind == PortableApiSymbolKind::TypeAlias {
        if let Some((source, annotation, binders)) = source_type_alias(snapshot, declaration) {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: " = ".into(),
                target: None,
                target_entity: None,
            });
            tokens.extend(source_type_tokens(&source, &annotation, &binders));
        } else if let Some(alias_form) = alias_form.filter(|form| !matches!(store.get(*form), TypeData::Lambda(_))) {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: " = ".into(),
                target: None,
                target_entity: None,
            });
            tokens.extend(type_signature_tokens(alias_form, store, identity_context));
        }
    }
    tokens.extend(format_where_clause(generics, store, identity_context));
    tokens
}

fn format_field_signature(name: &str, ty: &TypeKnowledge, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<PortableApiSignatureToken> {
    let mut tokens = Vec::new();
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Keyword,
        text: "let".into(),
        target: None,
        target_entity: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Text,
        text: " ".into(),
        target: None,
        target_entity: None,
    });
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Identifier,
        text: name.into(),
        target: None,
        target_entity: None,
    });
    if let TypeKnowledge::Known(evidence) = ty {
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
        });
        tokens.extend(type_signature_tokens(evidence.ty(), store, identity_context));
    }
    tokens
}

/// A data component rendered in source form, preserving positional labels and local names.
fn format_declared_field_signature(
    name: &str,
    external_label: Option<&str>,
    declared: &DeclaredTypeFact,
    entity: PortableApiEntityRefV1,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
) -> Vec<PortableApiSignatureToken> {
    let binding = match external_label {
        Some(label) if label != name => format!("{label} {name}"),
        Some(label) => label.to_owned(),
        None => format!("_ {name}"),
    };
    let mut tokens = vec![
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: binding.into(),
            target: None,
            target_entity: Some(entity),
        },
        PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
        },
    ];
    tokens.extend(declared_type_signature_tokens(declared, store, identity_context));
    tokens
}

/// Renders a variant in declaration form: `Name`, `Name()`, `Name(label local: T)`, or
/// `Name { local: T }` for a record payload, whose labels are its field names.
fn format_variant_signature(
    name: &str,
    variant: &VariantInfo,
    entity: PortableApiEntityRefV1,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
) -> Vec<PortableApiSignatureToken> {
    let mut tokens = vec![PortableApiSignatureToken {
        kind: PortableApiTokenKind::Identifier,
        text: name.into(),
        target: None,
        target_entity: Some(entity),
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
        target_entity: None,
    });
    for (i, field) in variant.fields.iter().enumerate() {
        if i > 0 {
            tokens.push(PortableApiSignatureToken {
                kind: PortableApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
            });
        }
        // Tuple fields show their external label, or `_` when positional. Record fields are named by their own label.
        let label = if record {
            field.local_name.as_ref()
        } else {
            field.external_label.as_deref().unwrap_or("_")
        };
        let parameter_name = if record {
            label.to_owned()
        } else if field.external_label.as_deref().is_some_and(|external| external != field.local_name.as_ref()) {
            format!("{label} {}", field.local_name)
        } else if field.external_label.is_none() {
            format!("_ {}", field.local_name)
        } else {
            label.to_owned()
        };
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Parameter,
            text: parameter_name.into(),
            target: None,
            target_entity: None,
        });
        tokens.push(PortableApiSignatureToken {
            kind: PortableApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
        });
        tokens.extend(declared_type_signature_tokens(&field.declared_type, store, identity_context));
    }
    tokens.push(PortableApiSignatureToken {
        kind: PortableApiTokenKind::Punctuation,
        text: close.into(),
        target: None,
        target_entity: None,
    });
    tokens
}

/// Projects complete API surface from compiler semantic snapshot.
pub fn build_api_surface(
    snapshot: &SemanticSnapshot,
    modules: &[ModuleId],
    retention: DocumentationRetentionV1,
    is_exported: &dyn Fn(&ModuleId, &str) -> bool,
    identity_context: &StableIdentityContext<'_>,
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
                entity: PortableApiEntityRefV1::Module(crate::metadata::stable_identity::to_stable_module_with_context(module_id, identity_context)),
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

            let superclass_declaration = snapshot.hierarchy.superclass(decl_id);
            let superclass_name = superclass_declaration.map(|super_id| {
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

            if let (Some(super_id), Some(super_declaration)) = (&superclass_name, superclass_declaration) {
                relationships.push(PortableApiRelationship {
                    source: symbol_id.clone().into(),
                    target: super_id.clone().into(),
                    kind: PortableApiRelationshipKind::Inherits,
                    source_entity: PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                        decl_id,
                        identity_context,
                    )),
                    target_entity: PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                        super_declaration,
                        identity_context,
                    )),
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
                        source_entity: PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                            decl_id,
                            identity_context,
                        )),
                        target_entity: PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                            trait_id,
                            identity_context,
                        )),
                    });
                }
            }

            let decl_doc = snapshot.documentation.get(&DocumentationOwnerId::Declaration(decl_id.clone()));
            let sig_id = format!("sig:{symbol_id}");
            let decl_tokens = format_declaration_signature(
                decl_name,
                &symbol_id,
                decl_id,
                snapshot,
                kind,
                generics,
                superclass_name.as_deref(),
                superclass_declaration,
                snapshot.hierarchy.supertype_template(decl_id).map(|template| template.supertype),
                snapshot.type_aliases.get(decl_id).map(|alias| alias.form),
                &snapshot.store,
                identity_context,
            );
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
                        let member_tokens = format_variant_signature(
                            &member_name,
                            variant,
                            PortableApiEntityRefV1::Variant(crate::metadata::stable_identity::to_stable_variant_with_context(variant_id, identity_context)),
                            &snapshot.store,
                            identity_context,
                        );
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
                        entity: PortableApiEntityRefV1::Variant(crate::metadata::stable_identity::to_stable_variant_with_context(variant_id, identity_context)),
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
                    let member_tokens = format_declared_field_signature(
                        &component.local_name,
                        component.external_label.as_deref(),
                        &component.declared_type,
                        PortableApiEntityRefV1::DataComponent(crate::metadata::stable_identity::to_stable_data_component_with_context(
                            &component.id,
                            identity_context,
                        )),
                        &snapshot.store,
                        identity_context,
                    );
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
                        entity: PortableApiEntityRefV1::DataComponent(crate::metadata::stable_identity::to_stable_data_component_with_context(
                            &component.id,
                            identity_context,
                        )),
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
                        identity_context,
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
                        entity: PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(
                            &requirement.callable,
                            identity_context,
                        )),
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
                    let callable_id = surface.instance.callables_by_selector.get(selector).cloned();
                    let (implementation, is_primitive) = callable_id
                        .as_ref()
                        .map(|callable| callable_source_modifiers(snapshot, callable, sig.kind == crate::dispatch::CallableSemanticKind::Native))
                        .unwrap_or((if sig.kind == crate::dispatch::CallableSemanticKind::Native { ImplementationKind::Native } else { ImplementationKind::Phalcom }, false));
                    let member_tokens = format_callable_signature(
                        &member_name,
                        sig,
                        DispatchSide::Instance,
                        implementation,
                        is_primitive,
                        callable_id.as_ref().map(|callable| PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(callable, identity_context))),
                        &snapshot.store,
                        identity_context,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );

                    let member_doc = callable_id
                        .as_ref()
                        .and_then(|cid| snapshot.documentation.get(&DocumentationOwnerId::Callable(cid.clone())));

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        entity: PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(
                            &callable_id
                                .clone()
                                .unwrap_or_else(|| CallableId::new(CallableOwnerId::Declaration(decl_id.clone()), selector.clone(), DispatchSide::Instance)),
                            identity_context,
                        )),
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
                    let callable_id = surface.class.callables_by_selector.get(selector).cloned();
                    let (implementation, is_primitive) = callable_id
                        .as_ref()
                        .map(|callable| callable_source_modifiers(snapshot, callable, sig.kind == crate::dispatch::CallableSemanticKind::Native))
                        .unwrap_or((if sig.kind == crate::dispatch::CallableSemanticKind::Native { ImplementationKind::Native } else { ImplementationKind::Phalcom }, false));
                    let member_tokens = format_callable_signature(
                        &member_name,
                        sig,
                        DispatchSide::Class,
                        implementation,
                        is_primitive,
                        callable_id.as_ref().map(|callable| PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(callable, identity_context))),
                        &snapshot.store,
                        identity_context,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );

                    let member_doc = callable_id
                        .as_ref()
                        .and_then(|cid| snapshot.documentation.get(&DocumentationOwnerId::Callable(cid.clone())));

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        entity: PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(
                            &callable_id
                                .clone()
                                .unwrap_or_else(|| CallableId::new(CallableOwnerId::Declaration(decl_id.clone()), selector.clone(), DispatchSide::Class)),
                            identity_context,
                        )),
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
                    let field_tokens = format_field_signature(field_name, &ty_knowledge, &snapshot.store, identity_context);
                    signatures.insert(
                        member_sig_id.clone(),
                        PortableApiSignature {
                            id: member_sig_id.clone().into(),
                            tokens: field_tokens.into_boxed_slice(),
                        },
                    );

                    total_eligible += 1;
                    members.push(PortableApiMember {
                        entity: PortableApiEntityRefV1::Field(crate::metadata::stable_identity::to_stable_field_with_context(field_id, identity_context)),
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

            // Variants arrive in declaration order; retain it. Other surfaces
            // may be backed by hash maps and need stable identity ordering.
            members.sort_by(|left, right| {
                left.kind.cmp(&right.kind).then_with(|| {
                    if left.kind == PortableApiSymbolKind::Variant {
                        std::cmp::Ordering::Equal
                    } else {
                        (&left.side, &left.anchor, &left.entity).cmp(&(&right.side, &right.anchor, &right.entity))
                    }
                })
            });
            conformances.sort();
            conformances.dedup();

            symbols.push(PortableApiSymbol {
                entity: PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(decl_id, identity_context)),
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
    relationships.sort_by(|a, b| (&a.source_entity, &a.target_entity, a.kind as u8).cmp(&(&b.source_entity, &b.target_entity, b.kind as u8)));
    relationships.dedup();

    ApiSurfaceProjection {
        symbols,
        signatures: signatures.into_values().collect(),
        relationships,
        total_eligible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::row::{RecordRowField, RecordRowTail};
    use phalcom_modules::ProjectUniverse;

    #[test]
    fn unresolved_and_dynamic_declared_types_remain_distinct() {
        use crate::declaration_type::DeclaredTypeBasis;
        use crate::types::evidence::{DynamicReason, UnknownReason};
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let store = TypeStore::new();
        let unknown = DeclaredTypeFact::unknown(UnknownReason::UnderconstrainedTypeVariable);
        let dynamic = DeclaredTypeFact { state: DeclaredTypeState::Dynamic(DynamicReason::ExplicitEscape), basis: DeclaredTypeBasis::SourceAnnotation };
        assert_eq!(declared_type_signature_tokens(&unknown, &store, &identity)[0].text.as_ref(), "_");
        assert_eq!(declared_type_signature_tokens(&dynamic, &store, &identity)[0].text.as_ref(), "Dynamic");
    }

    #[test]
    fn row_signature_uses_semantic_fields_and_stable_type_targets() {
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let mut store = TypeStore::new();
        let declaration = crate::identity::DeclarationId::new(ModuleId::universe_root(), "Thing".into());
        let ty = store.nominal_type(declaration.clone());
        let row = store
            .record_row_checked(vec![RecordRowField::symbol_optional("item", ty)], RecordRowTail::Closed)
            .unwrap();
        let record = store.record_type(row);
        let tokens = type_signature_tokens(record, &store, &identity);
        let text: String = tokens.iter().map(|token| token.text.as_ref()).collect();
        assert_eq!(text, "{item?: Thing}");
        assert_eq!(
            tokens
                .iter()
                .find(|token| token.text.as_ref() == "Thing")
                .and_then(|token| token.target_entity.as_ref()),
            Some(&PortableApiEntityRefV1::Declaration(
                crate::metadata::stable_identity::to_stable_declaration_with_context(&declaration, &identity,)
            ))
        );
    }
}

fn portable_unknown_reason(reason: &crate::types::evidence::UnknownReason) -> phalcom_compiler_artifact::presentation::SignatureUnknownReasonV1 {
    use crate::types::evidence::UnknownReason as U;
    use phalcom_compiler_artifact::presentation::SignatureUnknownReasonV1 as P;
    match reason {
        U::NoTypeEvidence => P::NoTypeEvidence, U::MissingInitializer => P::MissingInitializer,
        U::UnannotatedDeclaration => P::UnannotatedDeclaration, U::UnresolvedName(name) => P::UnresolvedName { name: name.to_string() },
        U::DynamicMessageSend => P::DynamicMessageSend, U::OpaqueNative => P::OpaqueNative, U::RecursiveFixpoint => P::RecursiveFixpoint,
        U::UncheckedExpression => P::UncheckedExpression, U::SyntaxError => P::SyntaxError,
        U::UnderconstrainedTypeVariable => P::UnderconstrainedTypeVariable, U::InferenceConflict => P::InferenceConflict,
        U::InferenceAmbiguous => P::InferenceAmbiguous, U::InferenceBlocked => P::InferenceBlocked,
        U::InferenceCancelled => P::InferenceCancelled, U::InferenceBudgetExceeded => P::InferenceBudgetExceeded,
        U::SuppressedByInvalidCause => P::SuppressedByInvalidCause, U::ExistentialEscape => P::ExistentialEscape,
    }
}

fn portable_dynamic_reason(reason: &crate::types::evidence::DynamicReason) -> phalcom_compiler_artifact::presentation::SignatureDynamicReasonV1 {
    use crate::types::evidence::DynamicReason as D;
    use phalcom_compiler_artifact::presentation::SignatureDynamicReasonV1 as P;
    match reason { D::ExplicitEscape => P::ExplicitEscape, D::DynamicRestPack => P::DynamicRestPack, D::RuntimeReflection => P::RuntimeReflection }
}

fn portable_declared_fact(fact: &DeclaredTypeFact, identity: &StableIdentityContext<'_>) -> phalcom_compiler_artifact::presentation::SignatureFactKnowledgeV1 {
    use crate::declaration_type::DeclaredTypeBasis as B;
    use crate::types::parameter::SelfRole;
    use phalcom_compiler_artifact::presentation::{SignatureDeclaredBasisV1 as P, SignatureFactKnowledgeV1, SignatureTypeStateV1 as S};
    use phalcom_compiler_artifact::semantic::type_store::{SelfRoleV1, SelfTypeV1};
    let basis = match fact.basis {
        B::Unspecified => P::Unspecified, B::SourceAnnotation => P::SourceAnnotation, B::NativeSignature => P::NativeSignature,
        B::DeclarationSemantics => P::DeclarationSemantics, B::ConstructorSemantics => P::ConstructorSemantics,
        B::InitializerInference => P::InitializerInference, B::BodyInference => P::BodyInference,
        B::ContextualTyping => P::ContextualTyping, B::PatternDecomposition => P::PatternDecomposition,
    };
    let state = match &fact.state {
        DeclaredTypeState::Known(TypeTerm::Canonical(_)) => S::Canonical,
        DeclaredTypeState::Known(TypeTerm::Infer(_)) => S::Inference,
        DeclaredTypeState::Known(TypeTerm::SelfType(term)) => S::SelfType { value: SelfTypeV1 {
            owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&term.owner, identity),
            side: crate::metadata::stable_identity::to_stable_dispatch_side(term.side),
            role: match term.role { SelfRole::InstanceType => SelfRoleV1::InstanceType, SelfRole::ReceiverValue => SelfRoleV1::ReceiverValue },
        } },
        DeclaredTypeState::Unknown(reason) => S::Unknown { reason: portable_unknown_reason(reason) },
        DeclaredTypeState::Dynamic(reason) => S::Dynamic { reason: portable_dynamic_reason(reason) },
    };
    SignatureFactKnowledgeV1::Declared { state, basis }
}

fn portable_inferred_fact(fact: &TypeKnowledge) -> phalcom_compiler_artifact::presentation::SignatureFactKnowledgeV1 {
    use crate::types::evidence::{EvidenceOrigin as O, EvidenceStatus};
    use phalcom_compiler_artifact::presentation::{SignatureEvidenceOriginV1 as P, SignatureEvidenceStatusV1, SignatureFactKnowledgeV1, SignatureTypeStateV1 as S};
    let (state, status, origin) = match fact {
        TypeKnowledge::Known(evidence) => (S::Canonical, Some(match evidence.status() { EvidenceStatus::Established => SignatureEvidenceStatusV1::Established, EvidenceStatus::Assumed => SignatureEvidenceStatusV1::Assumed }), Some(match evidence.origin() {
            O::Syntax => P::Syntax, O::DeclarationSemantics => P::DeclarationSemantics, O::ConstructorSemantics => P::ConstructorSemantics,
            O::CallableSignature => P::CallableSignature, O::NativeSignature => P::NativeSignature, O::DeveloperAnnotation => P::DeveloperAnnotation,
            O::GenericInference => P::GenericInference, O::Flow => P::Flow, O::FieldLifecycle => P::FieldLifecycle,
            O::ContextualDerivation => P::ContextualDerivation, O::PatternDecomposition => P::PatternDecomposition,
        })),
        TypeKnowledge::Unknown(reason) => (S::Unknown { reason: portable_unknown_reason(reason) }, None, None),
        TypeKnowledge::Dynamic(reason) => (S::Dynamic { reason: portable_dynamic_reason(reason) }, None, None),
    };
    SignatureFactKnowledgeV1::Inferred { state, status, origin }
}

/// Presentation-owned signature graph and semantic facts.
pub struct ApiSignatureTypeProjection {
    pub graph: Option<phalcom_compiler_artifact::semantic::type_store::TypeGraphV1>,
    pub roots: Vec<phalcom_compiler_artifact::presentation::SignatureTypeRootV1>,
    pub facts: Vec<phalcom_compiler_artifact::presentation::SignatureTypeFactV1>,
    pub parameters: Vec<phalcom_compiler_artifact::presentation::SignatureParameterV1>,
    pub constraints: Vec<phalcom_compiler_artifact::presentation::SignatureConstraintV1>,
}

/// Projects selected signature roots into a graph separate from compiler products.
/// Roots use retained stable API identities and section-local graph references.
pub fn build_api_declaration_type_graph(
    snapshot: &SemanticSnapshot,
    modules: &[ModuleId],
    symbols: &[PortableApiSymbol],
    identity_context: &StableIdentityContext<'_>,
    limits: &phalcom_compiler_artifact::limits::ValidationLimits,
) -> Result<ApiSignatureTypeProjection, phalcom_compiler_artifact::ArtifactError> {
    use crate::types::id::TypeParameterId;
    use crate::types::store::artifact::TypeExportContext;
    use phalcom_compiler_artifact::presentation::{
        SignatureGraphRefV1, SignatureRootRoleV1, SignatureTypeRootV1, SignatureTypeFactV1,
        SignatureParameterV1, SignatureRestModeV1, SignatureParameterContractV1,
        SignatureConstraintV1, SignatureConstraintTermV1, SignatureConstraintKindV1,
    };
    use phalcom_compiler_artifact::semantic::type_store::{
        CanonicalRootFamilyTag, CanonicalTypeRootKey, StableOwnerRef,
    };
    use std::collections::BTreeSet;

    #[derive(Clone, Copy, Eq, PartialEq)]
    enum Root {
        Type(TypeId),
        Parameter(TypeParameterId),
        Kind(KindId),
    }
    fn append_callable_facts(
        signature: &crate::signature::CallableSemanticSignature,
        owner: &PortableApiEntityRefV1,
        key_owner: &StableOwnerRef,
        identity: &StableIdentityContext<'_>,
        roots: &mut Vec<(PortableApiEntityRefV1, StableOwnerRef, SignatureRootRoleV1, u32, Root)>,
        facts: &mut Vec<SignatureTypeFactV1>,
        parameters: &mut Vec<SignatureParameterV1>,
    ) {
        use crate::signature::{ParameterContract, RestValueContract};
        use phalcom_ast::ast::RestMode;
        for parameter in signature.parameters.iter() {
            let ordinal = parameter.index();
            let rest = match parameter.rest { RestMode::None => SignatureRestModeV1::None, RestMode::Positional => SignatureRestModeV1::Positional, RestMode::Labeled => SignatureRestModeV1::Labeled, RestMode::Complete => SignatureRestModeV1::Complete };
            let contract = match &parameter.contract {
                ParameterContract::Fixed(fact) => {
                    facts.push(SignatureTypeFactV1 { owner: owner.clone(), role: SignatureRootRoleV1::ParameterContract, ordinal, knowledge: portable_declared_fact(fact, identity) });
                    if let Some(ty) = fact.canonical_type() {
                        roots.push((owner.clone(), key_owner.clone(), SignatureRootRoleV1::ParameterContract, ordinal, Root::Type(ty)));
                    }
                    SignatureParameterContractV1::Fixed
                },
                ParameterContract::Rest { contract: RestValueContract::Unconstrained, .. } => SignatureParameterContractV1::Unconstrained,
                ParameterContract::Rest { contract: RestValueContract::Element(fact), .. } => {
                    facts.push(SignatureTypeFactV1 { owner: owner.clone(), role: SignatureRootRoleV1::ParameterContract, ordinal, knowledge: portable_declared_fact(fact, identity) });
                    if let Some(ty) = fact.canonical_type() {
                        roots.push((owner.clone(), key_owner.clone(), SignatureRootRoleV1::ParameterContract, ordinal, Root::Type(ty)));
                    }
                    SignatureParameterContractV1::Element
                },
                ParameterContract::Rest { contract: RestValueContract::Lane(ty), .. } => {
                    roots.push((owner.clone(), key_owner.clone(), SignatureRootRoleV1::ParameterContract, ordinal, Root::Type(*ty)));
                    SignatureParameterContractV1::Lane
                },
                ParameterContract::Rest { contract: RestValueContract::Invalid(reason), .. } => SignatureParameterContractV1::Invalid { reason: portable_unknown_reason(reason) },
            };
            parameters.push(SignatureParameterV1 { owner: owner.clone(), ordinal, local_name: parameter.local_name.to_string(), external_label: parameter.external_label.as_ref().map(|label| label.to_string()), rest, contract });
            facts.push(SignatureTypeFactV1 { owner: owner.clone(), role: SignatureRootRoleV1::ParameterDeclared, ordinal, knowledge: portable_declared_fact(&parameter.declared_type, identity) });
        }
        facts.push(SignatureTypeFactV1 { owner: owner.clone(), role: SignatureRootRoleV1::ReturnDeclared, ordinal: 0, knowledge: portable_declared_fact(&signature.declared_return, identity) });
        if let Some(inferred) = &signature.inferred_return {
            facts.push(SignatureTypeFactV1 { owner: owner.clone(), role: SignatureRootRoleV1::ReturnResolved, ordinal: 0, knowledge: portable_inferred_fact(inferred) });
        }
    }
    fn append_constraints(
        generics: &GenericSignature,
        owner: &PortableApiEntityRefV1,
        key_owner: &StableOwnerRef,
        identity: &StableIdentityContext<'_>,
        roots: &mut Vec<(PortableApiEntityRefV1, StableOwnerRef, SignatureRootRoleV1, u32, Root)>,
        constraints: &mut Vec<SignatureConstraintV1>,
    ) -> Result<(), phalcom_compiler_artifact::ArtifactError> {
        use phalcom_compiler_artifact::semantic::type_store::{SelfRoleV1, SelfTypeV1};
        let mut next_root = 0u32;
        for (index, constraint) in generics.constraints.iter().enumerate() {
            let mut term = |value: &TypeTerm| -> Result<SignatureConstraintTermV1, phalcom_compiler_artifact::ArtifactError> {
                match value {
                    TypeTerm::Canonical(ty) => {
                        let ordinal = next_root;
                        next_root = next_root.checked_add(1).ok_or_else(|| phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("constraint operand ordinal overflow".into()))?;
                        roots.push((owner.clone(), key_owner.clone(), SignatureRootRoleV1::Constraint, ordinal, Root::Type(*ty)));
                        Ok(SignatureConstraintTermV1::TypeRoot { ordinal })
                    }
                    TypeTerm::SelfType(value) => Ok(SignatureConstraintTermV1::SelfType { value: SelfTypeV1 {
                        owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&value.owner, identity),
                        side: crate::metadata::stable_identity::to_stable_dispatch_side(value.side),
                        role: match value.role { crate::types::parameter::SelfRole::InstanceType => SelfRoleV1::InstanceType, crate::types::parameter::SelfRole::ReceiverValue => SelfRoleV1::ReceiverValue },
                    } }),
                    TypeTerm::Infer(_) => Ok(SignatureConstraintTermV1::Inference),
                }
            };
            let kind = match constraint {
                GenericConstraint::Subtype { lower, upper } => SignatureConstraintKindV1::Subtype { lower: term(lower)?, upper: term(upper)? },
                GenericConstraint::Equivalent { left, right } => SignatureConstraintKindV1::Equivalent { left: term(left)?, right: term(right)? },
                GenericConstraint::Conforms { subject, trait_ref } => {
                    let subject = term(subject)?;
                    let mut arguments = Vec::with_capacity(trait_ref.arguments.len());
                    for &argument in trait_ref.arguments.iter() {
                        let SignatureConstraintTermV1::TypeRoot { ordinal } = term(&TypeTerm::Canonical(argument))? else { unreachable!("canonical argument") };
                        arguments.push(ordinal);
                    }
                    SignatureConstraintKindV1::Conforms { subject, trait_owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&trait_ref.declaration, identity), arguments }
                }
            };
            constraints.push(SignatureConstraintV1 { owner: owner.clone(), ordinal: u32::try_from(index).map_err(|_| phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("constraint ordinal overflow".into()))?, kind });
        }
        Ok(())
    }
    let retained = symbols
        .iter()
        .flat_map(|symbol| {
            std::iter::once(&symbol.entity)
                .chain(symbol.members.iter().map(|member| &member.entity))
        })
        .collect::<BTreeSet<_>>();
    let mut roots = Vec::new();
    let mut facts = Vec::<SignatureTypeFactV1>::new();
    let mut parameters = Vec::<SignatureParameterV1>::new();
    let mut constraints = Vec::<SignatureConstraintV1>::new();
    for module in modules {
        let Some(source) = snapshot.source_index().module(module) else {
            continue;
        };
        for declaration in source.structure.declaration_sources.keys() {
            let stable = crate::metadata::stable_identity::to_stable_declaration_with_context(
                declaration,
                identity_context,
            );
            let owner = PortableApiEntityRefV1::Declaration(stable.clone());
            if !retained.contains(&owner) {
                continue;
            }
            if let Some(supertype) = snapshot.hierarchy.supertype_template(declaration) {
                roots.push((
                    owner.clone(),
                    StableOwnerRef::Declaration(stable.clone()),
                    SignatureRootRoleV1::Superclass,
                    0,
                    Root::Type(supertype.supertype),
                ));
            }
            if let Some(alias) = snapshot.type_aliases.get(declaration) {
                roots.push((
                    owner.clone(),
                    StableOwnerRef::Declaration(stable.clone()),
                    SignatureRootRoleV1::Alias,
                    0,
                    Root::Type(alias.form),
                ));
            }
            let generics = snapshot
                .declarations
                .get(declaration)
                .and_then(|info| info.generic_signature.as_ref())
                .or_else(|| {
                    snapshot
                        .trait_headers
                        .get(declaration)
                        .and_then(|header| header.generic_signature.as_ref())
                })
                .or_else(|| {
                    snapshot
                        .enum_semantics
                        .enum_info(declaration)
                        .and_then(|info| info.generic_signature.as_ref())
                })
                .or_else(|| {
                    snapshot
                        .data_semantics
                        .get(declaration)
                        .and_then(|info| info.generic_signature.as_ref())
                });
            if let Some(generics) = generics {
                append_constraints(generics, &owner, &StableOwnerRef::Declaration(stable.clone()), identity_context, &mut roots, &mut constraints)?;
                for (index, &parameter) in generics.parameters.iter().enumerate() {
                    let ordinal = u32::try_from(index).map_err(|_| {
                        phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                            "generic parameter ordinal overflow".into(),
                        )
                    })?;
                    roots.push((
                        owner.clone(),
                        StableOwnerRef::Declaration(stable.clone()),
                        SignatureRootRoleV1::GenericParameter,
                        ordinal,
                        Root::Parameter(parameter),
                    ));
                    roots.push((
                        owner.clone(),
                        StableOwnerRef::Declaration(stable.clone()),
                        SignatureRootRoleV1::GenericKind,
                        ordinal,
                        Root::Kind(snapshot.store.type_parameter(parameter).kind),
                    ));
                }
            }
            if let Some(trait_surface) = snapshot.trait_surfaces.get(declaration) {
                for (_, requirement) in trait_surface.members.iter() {
                    let callable =
                        crate::metadata::stable_identity::to_stable_callable_with_context(
                            &requirement.callable,
                            identity_context,
                        );
                    let member = PortableApiEntityRefV1::Callable(callable.clone());
                    if !retained.contains(&member) {
                        continue;
                    }
                    let key_owner = StableOwnerRef::Callable(callable);
                    append_callable_facts(&requirement.signature, &member, &key_owner, identity_context, &mut roots, &mut facts, &mut parameters);
                    for parameter in requirement.signature.parameters.iter() {
                        if let Some(ty) = parameter.declared_type.canonical_type() {
                            roots.push((
                                member.clone(),
                                key_owner.clone(),
                                SignatureRootRoleV1::ParameterDeclared,
                                parameter.index(),
                                Root::Type(ty),
                            ));
                        }
                    }
                    if let Some(ty) = requirement.signature.declared_return.canonical_type() {
                        roots.push((
                            member.clone(),
                            key_owner.clone(),
                            SignatureRootRoleV1::ReturnDeclared,
                            0,
                            Root::Type(ty),
                        ));
                    }
                    if let Some(generics) = &requirement.signature.generics {
                        append_constraints(generics, &member, &key_owner, identity_context, &mut roots, &mut constraints)?;
                        for (index, &parameter) in generics.parameters.iter().enumerate() {
                            let ordinal = u32::try_from(index).map_err(|_| phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("generic parameter ordinal overflow".into()))?;
                            roots.push((
                                member.clone(),
                                key_owner.clone(),
                                SignatureRootRoleV1::GenericParameter,
                                ordinal,
                                Root::Parameter(parameter),
                            ));
                            roots.push((
                                member.clone(),
                                key_owner.clone(),
                                SignatureRootRoleV1::GenericKind,
                                ordinal,
                                Root::Kind(snapshot.store.type_parameter(parameter).kind),
                            ));
                        }
                    }
                }
            }
            if let Some(surface) = snapshot.surfaces.get(declaration) {
                for (side, side_surface) in [(DispatchSide::Instance, &surface.instance), (DispatchSide::Class, &surface.class)] {
                    for (selector, signature) in side_surface.callable_signatures.iter() {
                        let callable = side_surface.callables_by_selector.get(selector).cloned().unwrap_or_else(|| CallableId::new(CallableOwnerId::Declaration(declaration.clone()), selector.clone(), side));
                        if callable.owner != CallableOwnerId::Declaration(declaration.clone()) { continue; }
                        let stable_callable = crate::metadata::stable_identity::to_stable_callable_with_context(&callable, identity_context);
                        let member = PortableApiEntityRefV1::Callable(stable_callable.clone());
                        if !retained.contains(&member) { continue; }
                        let Some(canonical) = snapshot.callable_signatures().get(&callable) else { continue };
                        if canonical.parameters.len() != signature.parameters.len() {
                            return Err(phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("surface and canonical callable parameter counts disagree".into()).into());
                        }
                        for (index, parameter) in signature.parameters.iter().enumerate() {
                            let ordinal = u32::try_from(index).map_err(|_| phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("parameter ordinal overflow".into()))?;
                            facts.push(SignatureTypeFactV1 { owner: member.clone(), role: SignatureRootRoleV1::ParameterResolved, ordinal, knowledge: portable_inferred_fact(&parameter.ty) });
                            if let Some(ty) = parameter.ty.ty() {
                                roots.push((member.clone(), StableOwnerRef::Callable(stable_callable.clone()), SignatureRootRoleV1::ParameterResolved, ordinal, Root::Type(ty)));
                            }
                        }
                    }
                }
            }
            let fields = snapshot
                .field_signatures
                .iter_owner(declaration)
                .map(|(field, _)| field)
                .collect::<BTreeSet<_>>();
            for field in fields {
                let Some(signature) = snapshot.field_signatures.get(field) else {
                    continue;
                };
                let field_owner = PortableApiEntityRefV1::Field(
                    crate::metadata::stable_identity::to_stable_field_with_context(
                        field,
                        identity_context,
                    ),
                );
                if retained.contains(&field_owner) {
                    facts.push(SignatureTypeFactV1 { owner: field_owner.clone(), role: SignatureRootRoleV1::FieldDeclared, ordinal: 0, knowledge: portable_declared_fact(&signature.declared_type, identity_context) });
                    if let Some(ty) = signature.declared_type.canonical_type() {
                        roots.push((
                            field_owner.clone(),
                            StableOwnerRef::Declaration(stable.clone()),
                            SignatureRootRoleV1::FieldDeclared,
                            0,
                            Root::Type(ty),
                        ));
                    }
                    if let Some(resolved) = snapshot.surfaces.get(declaration).and_then(|surface| surface.get_field(signature.side, &signature.name)) {
                        facts.push(SignatureTypeFactV1 { owner: field_owner.clone(), role: SignatureRootRoleV1::FieldResolved, ordinal: 0, knowledge: portable_inferred_fact(resolved) });
                        if let Some(ty) = resolved.ty() {
                            roots.push((field_owner, StableOwnerRef::Declaration(stable.clone()), SignatureRootRoleV1::FieldResolved, 0, Root::Type(ty)));
                        }
                    }
                }
            }
            if let Some(data) = snapshot.data_semantics.get(declaration) {
                for component in data.components.iter() {
                    let component_owner = PortableApiEntityRefV1::DataComponent(
                        crate::metadata::stable_identity::to_stable_data_component_with_context(
                            &component.id,
                            identity_context,
                        ),
                    );
                    if retained.contains(&component_owner) {
                        facts.push(SignatureTypeFactV1 { owner: component_owner.clone(), role: SignatureRootRoleV1::FieldDeclared, ordinal: 0, knowledge: portable_declared_fact(&component.declared_type, identity_context) });
                        if let Some(ty) = component.declared_type.canonical_type() {
                            roots.push((
                                component_owner,
                                StableOwnerRef::Declaration(stable.clone()),
                                SignatureRootRoleV1::FieldDeclared,
                                0,
                                Root::Type(ty),
                            ));
                        }
                    }
                }
            }
        }
        let callables = snapshot
            .callable_signatures()
            .iter_module(module)
            .map(|(callable, _)| callable)
            .collect::<BTreeSet<_>>();
        for callable in callables {
            let Some(signature) = snapshot.callable_signatures().get(callable) else {
                continue;
            };
            let stable = crate::metadata::stable_identity::to_stable_callable_with_context(
                callable,
                identity_context,
            );
            let owner = PortableApiEntityRefV1::Callable(stable.clone());
            if !retained.contains(&owner) {
                continue;
            }
            let key_owner = StableOwnerRef::Callable(stable);
            append_callable_facts(signature, &owner, &key_owner, identity_context, &mut roots, &mut facts, &mut parameters);
            for parameter in signature.parameters.iter() {
                if let Some(ty) = parameter.declared_type.canonical_type() {
                    roots.push((
                        owner.clone(),
                        key_owner.clone(),
                        SignatureRootRoleV1::ParameterDeclared,
                        parameter.index(),
                        Root::Type(ty),
                    ));
                }
            }
            if let Some(ty) = signature.declared_return.canonical_type() {
                roots.push((
                    owner.clone(),
                    key_owner.clone(),
                    SignatureRootRoleV1::ReturnDeclared,
                    0,
                    Root::Type(ty),
                ));
            }
            if let Some(ty) = signature
                .inferred_return
                .as_ref()
                .and_then(TypeKnowledge::ty)
            {
                roots.push((
                    owner.clone(),
                    key_owner.clone(),
                    SignatureRootRoleV1::ReturnResolved,
                    0,
                    Root::Type(ty),
                ));
            }
            if let Some(generics) = &signature.generics {
                append_constraints(generics, &owner, &key_owner, identity_context, &mut roots, &mut constraints)?;
                for (index, &parameter) in generics.parameters.iter().enumerate() {
                    let ordinal = u32::try_from(index).map_err(|_| {
                        phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                            "generic parameter ordinal overflow".into(),
                        )
                    })?;
                    roots.push((
                        owner.clone(),
                        key_owner.clone(),
                        SignatureRootRoleV1::GenericParameter,
                        ordinal,
                        Root::Parameter(parameter),
                    ));
                    roots.push((
                        owner.clone(),
                        key_owner.clone(),
                        SignatureRootRoleV1::GenericKind,
                        ordinal,
                        Root::Kind(snapshot.store.type_parameter(parameter).kind),
                    ));
                }
            }
        }
    }
    facts.sort_by(|a, b| (&a.owner, a.role, a.ordinal).cmp(&(&b.owner, b.role, b.ordinal)));
    for pair in facts.windows(2) {
        if (&pair[0].owner, pair[0].role, pair[0].ordinal) == (&pair[1].owner, pair[1].role, pair[1].ordinal) && pair[0] != pair[1] {
            return Err(phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("conflicting semantic signature facts".into()).into());
        }
    }
    facts.dedup_by(|a, b| (&a.owner, a.role, a.ordinal) == (&b.owner, b.role, b.ordinal));
    parameters.sort_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
    for pair in parameters.windows(2) {
        if (&pair[0].owner, pair[0].ordinal) == (&pair[1].owner, pair[1].ordinal) && pair[0] != pair[1] {
            return Err(phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("conflicting semantic signature parameters".into()).into());
        }
    }
    parameters.dedup_by(|a, b| (&a.owner, a.ordinal) == (&b.owner, b.ordinal));
    constraints.sort_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
    for pair in constraints.windows(2) {
        if (&pair[0].owner, pair[0].ordinal) == (&pair[1].owner, pair[1].ordinal) && pair[0] != pair[1] {
            return Err(phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity("conflicting semantic signature constraints".into()).into());
        }
    }
    constraints.dedup_by(|a, b| (&a.owner, a.ordinal) == (&b.owner, b.ordinal));
    if roots.is_empty() {
        return Ok(ApiSignatureTypeProjection { graph: None, roots: Vec::new(), facts, parameters, constraints });
    }
    roots.sort_by(|a, b| (&a.0, a.2, a.3).cmp(&(&b.0, b.2, b.3)));
    for pair in roots.windows(2) {
        if (&pair[0].0, pair[0].2, pair[0].3) == (&pair[1].0, pair[1].2, pair[1].3)
            && pair[0].4 != pair[1].4
        {
            return Err(
                phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                    "conflicting semantic signature roots".into(),
                )
                .into(),
            );
        }
    }
    roots.dedup_by(|a, b| (&a.0, a.2, a.3) == (&b.0, b.2, b.3));
    let mut export = TypeExportContext::new(&snapshot.store, *identity_context);
    for (index, (_, owner, _, _, value)) in roots.iter().enumerate() {
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::SelectedQueryRoot,
            owner: owner.clone(),
            product_subkey: u32::try_from(index).map_err(|_| {
                phalcom_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                    "signature root count overflow".into(),
                )
            })?,
        };
        match value {
            Root::Type(id) => export.register_type_root(export.expected_lineage(), key, *id)?,
            Root::Parameter(id) => {
                export.register_parameter_root(export.expected_lineage(), key, *id)?
            }
            Root::Kind(id) => export.register_kind_root(export.expected_lineage(), key, *id)?,
        }
    }
    export.close_graph(&snapshot.store, limits)?;
    let graph = export.project_graph(&snapshot.store, limits)?;
    let roots = roots
        .into_iter()
        .map(|(owner, _, role, ordinal, value)| {
            let value = match value {
                Root::Type(id) => SignatureGraphRefV1::Type(export.ty(id)?),
                Root::Parameter(id) => SignatureGraphRefV1::Parameter(export.parameter(id)?),
                Root::Kind(id) => SignatureGraphRefV1::Kind(export.kind(id)?),
            };
            Ok(SignatureTypeRootV1 {
                owner,
                role,
                ordinal,
                value,
            })
        })
        .collect::<Result<Vec<_>, phalcom_compiler_artifact::ArtifactError>>()?;
    Ok(ApiSignatureTypeProjection { graph: Some(graph), roots, facts, parameters, constraints })
}
