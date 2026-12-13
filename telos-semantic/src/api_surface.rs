//! Compiler-owned semantic API surface projection.
//!
//! Enumerates all documentable declarations, callable members, fields,
//! and relationships directly from canonical semantic database and snapshot authority.

use std::collections::BTreeMap;

mod provenance;
mod references;
mod signature_presenter;

use provenance::portable_type_provenance;
use references::ReferenceTableBuilder;

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ApiSurfaceError {
    #[error("conflicting canonical metadata for API reference target {target}")]
    ConflictingReferenceMetadata { target: Box<str> },
    #[error("type parameter owner is not portable in API documentation: {owner}")]
    UnsupportedTypeParameterOwner { owner: Box<str> },
    #[error("non-root class {declaration} has no effective superclass in the semantic hierarchy")]
    MissingEffectiveSuperclass { declaration: Box<str> },
}

use telos_common::modifier::{ImplementationKind, Visibility};
use telos_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiBinderOwnerV1, PortableApiDeclarationShapeV1, PortableApiEntityRefV1, PortableApiFoundationV1, PortableApiGroupRoleV1,
    PortableApiMember, PortableApiMemberFlagsV1, PortableApiMemberKindV1, PortableApiMutabilityV1, PortableApiReferenceV1, PortableApiRelationship,
    PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureElementV1, PortableApiSuperclassOriginV1, PortableApiSymbol, PortableApiSymbolKind,
    PortableApiTokenRoleV1, PortableApiTypeProvenanceV1, PortableApiVisibility, PortableDocMemberSideV1,
};
use telos_modules::ModuleId;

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
use crate::types::kind::{BinderMode, KindData, PackLane};
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeTerm};
use crate::types::store::{TypeData, TypeStore};

/// Product of projecting semantic authority into portable API data.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ApiSurfaceProjection {
    pub symbols: Vec<PortableApiSymbol>,
    pub signatures: Vec<PortableApiSignature>,
    pub references: Vec<PortableApiReferenceV1>,
    pub relationships: Vec<PortableApiRelationship>,
    pub total_eligible: usize,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum ApiTokenKind {
    Keyword,
    Identifier,
    Punctuation,
    Type,
    TypeParameter,
    Parameter,
    Constraint,
    Literal,
    Operator,
    Text,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ApiSignatureTokenDraft {
    kind: ApiTokenKind,
    text: Box<str>,
    target: Option<Box<str>>,
    target_entity: Option<PortableApiEntityRefV1>,
    semantic_identity: Option<StablePresentationTypeTermKey>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ApiSignatureDraft {
    id: Box<str>,
    tokens: Box<[ApiSignatureTokenDraft]>,
}

fn source_class_has_explicit_superclass(snapshot: &SemanticSnapshot, declaration: &crate::identity::DeclarationId) -> Option<bool> {
    let unit = snapshot.sources.get(&declaration.module)?;
    unit.program.statements.iter().find_map(|statement| match statement {
        telos_ast::ast::Statement::Class(class) if class.name == declaration.name.as_ref() => Some(class.superclass.is_some()),
        _ => None,
    })
}

fn source_ordered_variant_ids<'a>(
    source_case_names: impl IntoIterator<Item = &'a str>,
    variants: &'a [crate::identity::VariantId],
) -> Vec<&'a crate::identity::VariantId> {
    let mut used = vec![false; variants.len()];
    let mut ordered = Vec::with_capacity(variants.len());
    for name in source_case_names {
        if let Some((index, variant)) = variants
            .iter()
            .enumerate()
            .find(|(index, variant)| !used[*index] && matches!(&variant.selector.base, telos_common::selector::SelectorBase::Named(base) if base == name))
        {
            used[index] = true;
            ordered.push(variant);
        }
    }
    ordered.extend(variants.iter().enumerate().filter_map(|(index, variant)| (!used[index]).then_some(variant)));
    ordered
}

fn presentation_variant_order<'a>(
    snapshot: &'a SemanticSnapshot,
    declaration: &crate::identity::DeclarationId,
    variants: &'a [crate::identity::VariantId],
) -> Vec<&'a crate::identity::VariantId> {
    let source_case_names = snapshot.sources.get(&declaration.module).and_then(|unit| {
        unit.program.statements.iter().find_map(|statement| match statement {
            telos_ast::ast::Statement::Data(data) if data.name == declaration.name.as_ref() => {
                data.cases().map(|cases| cases.iter().map(|case| case.name.as_str()).collect::<Vec<_>>())
            }
            _ => None,
        })
    });
    source_case_names.map_or_else(|| variants.iter().collect(), |names| source_ordered_variant_ids(names, variants))
}

fn finalize_signature(draft: ApiSignatureDraft, references: &mut ReferenceTableBuilder) -> Result<PortableApiSignature, ApiSurfaceError> {
    let mut elements = Vec::with_capacity(draft.tokens.len() + 10);
    let mut groups = Vec::new();
    elements.push(PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration));
    for token in draft.tokens.iter() {
        let group = match token.text.as_ref() {
            "(" => Some(PortableApiGroupRoleV1::Parameters),
            "<" => Some(PortableApiGroupRoleV1::GenericParameters),
            "where" if token.kind == ApiTokenKind::Keyword => Some(PortableApiGroupRoleV1::WhereClause),
            _ => None,
        };
        if let Some(group) = group {
            elements.push(PortableApiSignatureElementV1::GroupStart(group));
            groups.push(match token.text.as_ref() {
                "(" => ")",
                "<" => ">",
                _ => "",
            });
        }
        let role = match token.kind {
            ApiTokenKind::Keyword => PortableApiTokenRoleV1::Keyword,
            ApiTokenKind::Identifier => PortableApiTokenRoleV1::Declaration,
            ApiTokenKind::Punctuation => PortableApiTokenRoleV1::Punctuation,
            ApiTokenKind::Type => PortableApiTokenRoleV1::NominalType,
            ApiTokenKind::TypeParameter => PortableApiTokenRoleV1::TypeParameter,
            ApiTokenKind::Parameter => PortableApiTokenRoleV1::Parameter,
            ApiTokenKind::Constraint => PortableApiTokenRoleV1::Kind,
            ApiTokenKind::Literal => PortableApiTokenRoleV1::Literal,
            ApiTokenKind::Operator => PortableApiTokenRoleV1::Operator,
            ApiTokenKind::Text => PortableApiTokenRoleV1::Text,
        };
        let reference = token
            .target_entity
            .clone()
            .map(|entity| references.intern(entity, &token.text, token.target.as_deref()))
            .transpose()?;
        if token.kind == ApiTokenKind::Punctuation && token.text.as_ref() == ", " {
            elements.push(PortableApiSignatureElementV1::Break { flat: token.text.clone() });
        } else {
            elements.push(PortableApiSignatureElementV1::Atom {
                role,
                text: token.text.clone(),
                reference,
                anchor: None,
            });
        }
        if matches!(token.text.as_ref(), ")" | ">") && groups.last().is_some_and(|end| *end == token.text.as_ref()) {
            groups.pop();
            elements.push(PortableApiSignatureElementV1::GroupEnd);
        }
    }
    while groups.pop().is_some() {
        elements.push(PortableApiSignatureElementV1::GroupEnd);
    }
    elements.push(PortableApiSignatureElementV1::GroupEnd);
    Ok(PortableApiSignature {
        id: draft.id,
        elements: elements.into_boxed_slice(),
    })
}

fn api_member(
    entity: PortableApiEntityRefV1,
    parent: Option<PortableApiEntityRefV1>,
    anchor: String,
    name: String,
    kind: PortableApiMemberKindV1,
    dispatch_side: Option<telos_type_meta::identity::StableDispatchSide>,
    mutability: Option<PortableApiMutabilityV1>,
    type_provenance: Option<PortableApiTypeProvenanceV1>,
    signature_id: Option<Box<str>>,
    flags: PortableApiMemberFlagsV1,
    summary: Option<Box<str>>,
    body_markdown: Option<Box<str>>,
) -> PortableApiMember {
    PortableApiMember {
        entity,
        parent,
        anchor: anchor.into(),
        name: name.into(),
        kind,
        dispatch_side,
        mutability,
        type_provenance,
        signature_id,
        flags,
        deprecated: None,
        summary,
        body_markdown,
    }
}

fn api_relationship(
    source: impl Into<Box<str>>,
    target: impl Into<Box<str>>,
    kind: PortableApiRelationshipKind,
    source_entity: PortableApiEntityRefV1,
    target_entity: PortableApiEntityRefV1,
) -> PortableApiRelationship {
    PortableApiRelationship {
        source: source.into(),
        target: target.into(),
        kind,
        source_entity,
        target_entity,
    }
}

fn foundation_name(foundation: PortableApiFoundationV1) -> &'static str {
    match foundation {
        PortableApiFoundationV1::Any => "Any",
        PortableApiFoundationV1::Never => "Never",
        PortableApiFoundationV1::Unit => "Unit",
        PortableApiFoundationV1::Dynamic => "Dynamic",
        PortableApiFoundationV1::Type => "Type",
    }
}

fn stable_static_domain_declaration(
    domain: &crate::identity::StaticDomainDeclarationId,
    identity_context: &StableIdentityContext<'_>,
) -> telos_type_meta::identity::StableStaticDomainDeclarationRef {
    match domain {
        crate::identity::StaticDomainDeclarationId::Nominal(owner) => telos_type_meta::identity::StableStaticDomainDeclarationRef::Nominal(
            crate::metadata::stable_identity::to_stable_declaration_with_context(owner, identity_context),
        ),
        crate::identity::StaticDomainDeclarationId::Associated(declaration) => {
            telos_type_meta::identity::StableStaticDomainDeclarationRef::Associated(telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
                owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&declaration.owner, identity_context),
                name: declaration.name.clone(),
            })
        }
    }
}

fn type_member_domain_tokens(
    domain: crate::types::type_member::TypeMemberDomain,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    match domain {
        crate::types::type_member::TypeMemberDomain::Kind(kind) => format_kind_signature_tokens(kind, store, identity_context),
        crate::types::type_member::TypeMemberDomain::ValueType(ty) => type_signature_tokens(ty, store, identity_context, Some(snapshot)),
    }
}

fn format_type_member_signature(
    id: &crate::types::type_member::TypeMemberDeclarationId,
    signature: &crate::types::type_member::TypeMemberSignature,
    entity: PortableApiEntityRefV1,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = vec![
        signature_token(ApiTokenKind::Keyword, "type", None),
        signature_token(ApiTokenKind::Text, " ", None),
    ];
    tokens.push(signature_token(ApiTokenKind::Identifier, id.selector.name(), Some(entity)));
    if !signature.parameters.is_empty() {
        tokens.push(signature_token(ApiTokenKind::Punctuation, "<", None));
        for (index, parameter) in signature.parameters.iter().enumerate() {
            if index > 0 {
                tokens.push(signature_token(ApiTokenKind::Punctuation, ", ", None));
            }
            tokens.push(signature_token(ApiTokenKind::TypeParameter, parameter.name.as_ref(), None));
            tokens.push(signature_token(ApiTokenKind::Punctuation, ": ", None));
            tokens.extend(type_member_domain_tokens(parameter.domain, store, identity_context, snapshot));
        }
        tokens.push(signature_token(ApiTokenKind::Punctuation, ">", None));
    }
    tokens.push(signature_token(ApiTokenKind::Punctuation, ": ", None));
    tokens.extend(type_member_domain_tokens(signature.result_domain, store, identity_context, snapshot));
    tokens
}

fn is_operator(name: &str) -> bool {
    name.chars().next().is_some_and(|c| !c.is_alphanumeric() && c != '_')
}

fn callable_member_kind(
    snapshot: &SemanticSnapshot,
    callable: Option<&CallableId>,
    selector: &telos_common::selector::Selector,
    name: &str,
) -> PortableApiMemberKindV1 {
    use crate::source_index::SourceCallableKind;
    let source_kind = callable
        .and_then(|callable| snapshot.source_index().callable_source(callable))
        .map(|source| source.kind);
    match source_kind {
        Some(SourceCallableKind::Constructor) => PortableApiMemberKindV1::Constructor,
        Some(SourceCallableKind::Getter | SourceCallableKind::Setter | SourceCallableKind::IndexGet | SourceCallableKind::IndexSet) => {
            PortableApiMemberKindV1::Property
        }
        Some(SourceCallableKind::Method) | None => match selector.kind {
            telos_common::selector::SelectorKind::Getter
            | telos_common::selector::SelectorKind::Setter
            | telos_common::selector::SelectorKind::SubscriptGet
            | telos_common::selector::SelectorKind::SubscriptSet => PortableApiMemberKindV1::Property,
            _ if is_operator(name) => PortableApiMemberKindV1::Operator,
            _ => PortableApiMemberKindV1::Method,
        },
    }
}

fn signature_token(kind: ApiTokenKind, text: impl Into<Box<str>>, target_entity: Option<PortableApiEntityRefV1>) -> ApiSignatureTokenDraft {
    ApiSignatureTokenDraft {
        kind,
        text: text.into(),
        target: None,
        target_entity,
        semantic_identity: None,
    }
}

fn append_keyword(tokens: &mut Vec<ApiSignatureTokenDraft>, keyword: &str) {
    tokens.push(signature_token(ApiTokenKind::Keyword, keyword, None));
    tokens.push(signature_token(ApiTokenKind::Text, " ", None));
}

fn declaration_modifiers(snapshot: &SemanticSnapshot, declaration: &crate::identity::DeclarationId) -> (ImplementationKind, bool) {
    snapshot
        .sources
        .get(&declaration.module)
        .and_then(|unit| {
            unit.program.statements.iter().find_map(|statement| match statement {
                telos_ast::ast::Statement::Class(definition) if definition.name == declaration.name.as_ref() => {
                    Some((definition.implementation, definition.is_primitive))
                }
                telos_ast::ast::Statement::Data(definition) if definition.name == declaration.name.as_ref() => Some((definition.implementation, false)),
                telos_ast::ast::Statement::TypeDefinition(definition) if definition.name == declaration.name.as_ref() => {
                    Some((definition.implementation, false))
                }
                #[allow(deprecated)]
                telos_ast::ast::Statement::TypeAlias(definition) if definition.name == declaration.name.as_ref() => Some((definition.implementation, false)),
                telos_ast::ast::Statement::Protocol(definition) if definition.name == declaration.name.as_ref() => {
                    Some((telos_ast::ast::ImplementationKind::Telos, false))
                }
                _ => None,
            })
        })
        .unwrap_or((ImplementationKind::Telos, false))
}

fn callable_source_modifiers(snapshot: &SemanticSnapshot, callable: &CallableId, native_fallback: bool) -> (ImplementationKind, bool) {
    let CallableOwnerId::Declaration(owner) = &callable.owner else {
        return (
            if native_fallback {
                ImplementationKind::Native
            } else {
                ImplementationKind::Telos
            },
            false,
        );
    };
    let source_member = snapshot.sources.get(&owner.module).and_then(|unit| {
        unit.program.statements.iter().find_map(|statement| {
            let telos_ast::ast::Statement::Class(class) = statement else { return None };
            if class.name != owner.name.as_ref() {
                return None;
            }
            class.members.iter().find_map(|member| {
                use telos_ast::ast::ClassMember;
                let (name, side, kind, implementation, is_primitive, params) = match member {
                    ClassMember::Method(method) => (
                        method.name.as_str(),
                        crate::checker::declaration::syntax_side(method.side),
                        telos_common::selector::SelectorKind::Method,
                        method.implementation,
                        method.is_primitive,
                        method.params.as_slice(),
                    ),
                    ClassMember::Getter(getter) => (
                        getter.name.as_str(),
                        crate::checker::declaration::syntax_side(getter.side),
                        telos_common::selector::SelectorKind::Getter,
                        getter.implementation,
                        getter.is_primitive,
                        &[][..],
                    ),
                    ClassMember::Setter(setter) => (
                        setter.name.as_str(),
                        crate::checker::declaration::syntax_side(setter.side),
                        telos_common::selector::SelectorKind::Setter,
                        setter.implementation,
                        setter.is_primitive,
                        std::slice::from_ref(&setter.param),
                    ),
                    _ => return None,
                };
                let telos_common::selector::SelectorBase::Named(selector_name) = &callable.selector.base else {
                    return None;
                };
                if name != selector_name || side != callable.side || kind != callable.selector.kind || params.len() != callable.selector.slots.len() {
                    return None;
                }
                let slots_match = params
                    .iter()
                    .zip(callable.selector.slots.iter())
                    .all(|(param, slot)| match (param.label.as_deref(), slot) {
                        (None, telos_common::selector::SelectorSlot::Positional) => true,
                        (Some(label), telos_common::selector::SelectorSlot::Label(slot_label)) => label == slot_label,
                        _ => false,
                    });
                slots_match.then_some((implementation, is_primitive))
            })
        })
    });
    source_member.unwrap_or((
        if native_fallback {
            ImplementationKind::Native
        } else {
            ImplementationKind::Telos
        },
        false,
    ))
}

fn row_signature_tokens(
    row: crate::types::id::RecordRowId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> Vec<ApiSignatureTokenDraft> {
    use crate::types::row::{AnonymousRecordRemainder, RecordRowTail};
    let row = store.record_row(row);
    let mut tokens = vec![signature_token(ApiTokenKind::Punctuation, "{", None)];
    let mut has_item = false;
    for field in row.fields.iter() {
        if has_item {
            tokens.push(signature_token(ApiTokenKind::Punctuation, ", ", None));
        }
        has_item = true;
        let key = match &field.key {
            crate::field_key::FieldKey::Symbol(name) => name.to_string(),
            other => format!("[{other}]"),
        };
        tokens.push(signature_token(ApiTokenKind::Identifier, key, None));
        tokens.push(signature_token(
            ApiTokenKind::Punctuation,
            if field.presence.is_optional() { "?: " } else { ": " },
            None,
        ));
        tokens.extend(type_signature_tokens(field.ty, store, identity_context, snapshot));
    }
    if !matches!(row.tail, RecordRowTail::Closed) {
        if has_item {
            tokens.push(signature_token(ApiTokenKind::Punctuation, ", ", None));
        }
        tokens.push(signature_token(ApiTokenKind::Punctuation, "**", None));
        match row.tail {
            RecordRowTail::Closed => {}
            RecordRowTail::Parameter(parameter) => {
                let parameter = store.type_parameter(parameter);
                tokens.push(signature_token(
                    ApiTokenKind::TypeParameter,
                    parameter.name.as_ref(),
                    type_parameter_entity(parameter, identity_context),
                ));
            }
            RecordRowTail::Projection(ty) => tokens.extend(type_signature_tokens(ty, store, identity_context, snapshot)),
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
                tokens.push(signature_token(ApiTokenKind::Punctuation, "[", None));
                tokens.extend(type_signature_tokens(key_type, store, identity_context, snapshot));
                tokens.push(signature_token(ApiTokenKind::Punctuation, "]: ...", None));
            }
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                tokens.push(signature_token(ApiTokenKind::Punctuation, "[", None));
                tokens.extend(type_signature_tokens(key_type, store, identity_context, snapshot));
                tokens.push(signature_token(ApiTokenKind::Punctuation, "]: ", None));
                tokens.extend(type_signature_tokens(value_type, store, identity_context, snapshot));
            }
        }
    }
    tokens.push(signature_token(ApiTokenKind::Punctuation, "}", None));
    tokens
}

fn type_parameter_entity(
    parameter: &crate::types::parameter::TypeParameterData,
    identity_context: &StableIdentityContext<'_>,
) -> Option<PortableApiEntityRefV1> {
    use crate::types::parameter::TypeParameterOwner;
    let owner = match &parameter.owner {
        TypeParameterOwner::Declaration(owner) => {
            PortableApiBinderOwnerV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(owner, identity_context))
        }
        TypeParameterOwner::Callable(owner) => {
            PortableApiBinderOwnerV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(owner, identity_context))
        }
        TypeParameterOwner::Impl(_) => return None,
    };
    Some(PortableApiEntityRefV1::TypeParameter { owner, index: parameter.index })
}

fn stable_static_domain(
    domain: crate::types::id::StaticDomainId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
) -> Option<telos_type_meta::identity::StableStaticDomainDeclarationRef> {
    use crate::types::store::StaticDomainData;
    match store.static_domain(domain)? {
        StaticDomainData::ConstInt => None,
        StaticDomainData::Nominal { declaration } => Some(telos_type_meta::identity::StableStaticDomainDeclarationRef::Nominal(
            crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
        )),
        StaticDomainData::Associated { declaration, .. } => Some(telos_type_meta::identity::StableStaticDomainDeclarationRef::Associated(
            telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
                owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&declaration.owner, identity_context),
                name: declaration.name.clone(),
            },
        )),
    }
}

/// Preserve canonical type structure and typed targets for interactive documentation.
fn type_signature_tokens(
    ty: TypeId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> Vec<ApiSignatureTokenDraft> {
    let punctuation = |text: &str| signature_token(ApiTokenKind::Punctuation, text, None);
    match store.get(ty) {
        TypeData::Never => vec![signature_token(
            ApiTokenKind::Type,
            "Never",
            Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Never)),
        )],
        TypeData::Unit => vec![signature_token(
            ApiTokenKind::Type,
            "Unit",
            Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Unit)),
        )],
        TypeData::Any => vec![signature_token(ApiTokenKind::Type, "Any", None)],
        TypeData::Nominal { declaration } => vec![signature_token(
            ApiTokenKind::Type,
            declaration.name.as_ref(),
            Some(PortableApiEntityRefV1::Declaration(
                crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
            )),
        )],
        TypeData::ClassObject { declaration } => vec![
            signature_token(ApiTokenKind::Keyword, "class ", None),
            signature_token(
                ApiTokenKind::Type,
                declaration.name.as_ref(),
                Some(PortableApiEntityRefV1::Declaration(
                    crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
                )),
            ),
        ],
        TypeData::StaticDomainForm { domain } => {
            let target = stable_static_domain(*domain, store, identity_context);
            let name = target.as_ref().map_or_else(
                || "ConstInt".to_owned(),
                |domain| match domain {
                    telos_type_meta::identity::StableStaticDomainDeclarationRef::Nominal(declaration) => {
                        declaration.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join(".")
                    }
                    telos_type_meta::identity::StableStaticDomainDeclarationRef::Associated(declaration) => format!(
                        "{}::{}",
                        declaration.owner.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join("."),
                        declaration.name
                    ),
                },
            );
            vec![signature_token(ApiTokenKind::Type, name, target.map(PortableApiEntityRefV1::StaticDomain))]
        }
        TypeData::Applied { origin, arguments } => {
            let mut tokens = type_signature_tokens(*origin, store, identity_context, snapshot);
            tokens.push(punctuation("<"));
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                match argument {
                    crate::types::store::StaticArgument::Term(argument) => tokens.extend(type_signature_tokens(*argument, store, identity_context, snapshot)),
                    crate::types::store::StaticArgument::RecordRow(row) => tokens.extend(row_signature_tokens(*row, store, identity_context, snapshot)),
                    crate::types::store::StaticArgument::DynamicType => tokens.push(signature_token(
                        ApiTokenKind::Type,
                        "Dynamic",
                        Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Dynamic)),
                    )),
                    crate::types::store::StaticArgument::Value(value) => tokens.push(signature_token(ApiTokenKind::Literal, store.format_value(*value), None)),
                }
            }
            tokens.push(punctuation(">"));
            tokens
        }
        TypeData::StaticApplication { definition, arguments, .. } => {
            let target = Some(PortableApiEntityRefV1::Declaration(
                crate::metadata::stable_identity::to_stable_declaration_with_context(definition, identity_context),
            ));
            let mut tokens = vec![signature_token(ApiTokenKind::Type, definition.name.as_ref(), target), punctuation("<")];
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                match argument {
                    crate::types::store::StaticArgument::Term(argument) => tokens.extend(type_signature_tokens(*argument, store, identity_context, snapshot)),
                    crate::types::store::StaticArgument::RecordRow(row) => tokens.extend(row_signature_tokens(*row, store, identity_context, snapshot)),
                    crate::types::store::StaticArgument::DynamicType => tokens.push(signature_token(
                        ApiTokenKind::Type,
                        "Dynamic",
                        Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Dynamic)),
                    )),
                    crate::types::store::StaticArgument::Value(value) => tokens.push(signature_token(ApiTokenKind::Literal, store.format_value(*value), None)),
                }
            }
            tokens.push(punctuation(">"));
            tokens
        }
        TypeData::Union(types) | TypeData::Intersection(types) => {
            let separator = if matches!(store.get(ty), TypeData::Union(_)) { " | " } else { " & " };
            let mut tokens = Vec::new();
            let mut members = types
                .iter()
                .copied()
                .map(|member| {
                    let member_tokens = type_signature_tokens(member, store, identity_context, snapshot);
                    (
                        presentation_type_term_key(&TypeTerm::Canonical(member), store, identity_context, snapshot),
                        member_tokens,
                    )
                })
                .collect::<Vec<_>>();
            members.sort_by(|left, right| left.0.cmp(&right.0));
            for (index, (_, member_tokens)) in members.into_iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(separator));
                }
                tokens.extend(member_tokens);
            }
            tokens
        }
        TypeData::Record(row) => row_signature_tokens(*row, store, identity_context, snapshot),
        TypeData::Tuple(tuple) => {
            let mut tokens = vec![punctuation("(")];
            let mut has_item = false;
            for element in tuple.elements.iter() {
                if has_item {
                    tokens.push(punctuation(", "));
                }
                has_item = true;
                if let Some(label) = &element.label {
                    tokens.push(signature_token(ApiTokenKind::Parameter, label.as_ref(), None));
                    tokens.push(punctuation(": "));
                }
                tokens.extend(type_signature_tokens(element.ty, store, identity_context, snapshot));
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
                        tokens.extend(type_signature_tokens(remainder_ty, store, identity_context, snapshot));
                    }
                }
            }
            tokens.push(punctuation(")"));
            tokens
        }
        TypeData::Surface(_) | TypeData::SurfaceRow(_) | TypeData::RecursiveSurface(_) | TypeData::SurfaceSelf(_) => {
            vec![signature_token(ApiTokenKind::Type, store.format_type(ty), None)]
        }
        TypeData::Callable(callable) => {
            let mut tokens = vec![punctuation("(")];
            for (index, parameter) in callable.parameters.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                let rest = match parameter.rest {
                    telos_ast::ast::RestMode::None => "",
                    telos_ast::ast::RestMode::Positional => "*",
                    telos_ast::ast::RestMode::Labeled => "**",
                    telos_ast::ast::RestMode::Complete => "***",
                };
                if !rest.is_empty() {
                    tokens.push(punctuation(rest));
                }
                if let Some(label) = &parameter.label {
                    tokens.push(signature_token(ApiTokenKind::Parameter, label.as_ref(), None));
                    tokens.push(punctuation(": "));
                }
                tokens.extend(type_signature_tokens(parameter.ty, store, identity_context, snapshot));
            }
            tokens.push(punctuation(") -> "));
            tokens.extend(type_signature_tokens(callable.return_type, store, identity_context, snapshot));
            tokens
        }
        TypeData::ExactCase { variant, .. } => {
            let variant = store.variant_identity(*variant);
            vec![signature_token(
                ApiTokenKind::Type,
                format!("{}::{}", variant.owner.name, variant.selector.encode()),
                Some(PortableApiEntityRefV1::Variant(
                    crate::metadata::stable_identity::to_stable_variant_with_context(variant, identity_context),
                )),
            )]
        }
        TypeData::TypePack(elements) => {
            let mut tokens = vec![punctuation("[")];
            for (index, element) in elements.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.extend(type_signature_tokens(*element, store, identity_context, snapshot));
            }
            tokens.push(punctuation("]"));
            tokens
        }
        TypeData::OpenTypePack { fixed, remainder } => {
            let mut tokens = vec![punctuation("[")];
            for (index, element) in fixed.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.extend(type_signature_tokens(*element, store, identity_context, snapshot));
            }
            match remainder {
                crate::types::store::AnonymousTupleRemainder::None => {}
                crate::types::store::AnonymousTupleRemainder::Unconstrained => {
                    if !fixed.is_empty() {
                        tokens.push(punctuation(", "));
                    }
                    tokens.push(punctuation("*:"));
                }
                crate::types::store::AnonymousTupleRemainder::Typed(ty) => {
                    if !fixed.is_empty() {
                        tokens.push(punctuation(", "));
                    }
                    tokens.push(punctuation("*: "));
                    tokens.extend(type_signature_tokens(*ty, store, identity_context, snapshot));
                }
            }
            tokens.push(punctuation("]"));
            tokens
        }
        TypeData::LabeledTypePack(elements) => {
            let mut tokens = vec![punctuation("[")];
            for (index, element) in elements.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.push(signature_token(ApiTokenKind::Parameter, element.label.as_ref(), None));
                tokens.push(punctuation(": "));
                tokens.extend(type_signature_tokens(element.element, store, identity_context, snapshot));
            }
            tokens.push(punctuation("]"));
            tokens
        }
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            let mut tokens = vec![punctuation("[")];
            for (index, element) in fixed.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.push(signature_token(ApiTokenKind::Parameter, element.label.as_ref(), None));
                tokens.push(punctuation(": "));
                tokens.extend(type_signature_tokens(element.element, store, identity_context, snapshot));
            }
            match remainder {
                crate::types::store::AnonymousTupleRemainder::None => {}
                crate::types::store::AnonymousTupleRemainder::Unconstrained => {
                    if !fixed.is_empty() {
                        tokens.push(punctuation(", "));
                    }
                    tokens.push(punctuation("**:"));
                }
                crate::types::store::AnonymousTupleRemainder::Typed(ty) => {
                    if !fixed.is_empty() {
                        tokens.push(punctuation(", "));
                    }
                    tokens.push(punctuation("**: "));
                    tokens.extend(type_signature_tokens(*ty, store, identity_context, snapshot));
                }
            }
            tokens.push(punctuation("]"));
            tokens
        }
        TypeData::CompleteTypePack { positionals, labeled } => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "CompleteTypePack", None), punctuation("(")];
            tokens.extend(type_signature_tokens(*positionals, store, identity_context, snapshot));
            tokens.push(punctuation(", "));
            tokens.extend(type_signature_tokens(*labeled, store, identity_context, snapshot));
            tokens.push(punctuation(")"));
            tokens
        }
        TypeData::TypePackConcat(segments) | TypeData::LabeledTypePackConcat(segments) => {
            let mut tokens = Vec::new();
            for (index, segment) in segments.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(" ++ "));
                }
                tokens.extend(type_signature_tokens(*segment, store, identity_context, snapshot));
            }
            tokens
        }
        TypeData::TupleFromPacks { positionals, labeled } => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "TupleFromPacks", None), punctuation("(")];
            tokens.extend(type_signature_tokens(*positionals, store, identity_context, snapshot));
            tokens.push(punctuation(", "));
            tokens.extend(type_signature_tokens(*labeled, store, identity_context, snapshot));
            tokens.push(punctuation(")"));
            tokens
        }
        TypeData::Pack(pack) => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "Pack", None), punctuation("<")];
            for (index, element) in pack.elements.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                if let Some(label) = &element.label {
                    tokens.push(signature_token(ApiTokenKind::Parameter, label.as_ref(), None));
                    tokens.push(punctuation(": "));
                }
                tokens.extend(type_signature_tokens(element.ty, store, identity_context, snapshot));
            }
            tokens.push(punctuation(">"));
            tokens
        }
        TypeData::PackFromPacks { positionals, labeled } => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "PackFromPacks", None), punctuation("(")];
            tokens.extend(type_signature_tokens(*positionals, store, identity_context, snapshot));
            tokens.push(punctuation(", "));
            tokens.extend(type_signature_tokens(*labeled, store, identity_context, snapshot));
            tokens.push(punctuation(")"));
            tokens
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "CallableFromPacks", None), punctuation("<")];
            tokens.extend(type_signature_tokens(*positionals, store, identity_context, snapshot));
            tokens.push(punctuation(", "));
            tokens.extend(type_signature_tokens(*labeled, store, identity_context, snapshot));
            tokens.push(punctuation(", "));
            tokens.extend(type_signature_tokens(*return_type, store, identity_context, snapshot));
            tokens.push(punctuation(">"));
            tokens
        }
        TypeData::Family(family) => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "family", None), punctuation(" { ")];
            for (index, member) in store.get_family(*family).members.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation("; "));
                }
                let operation = match member.operation.kind {
                    telos_common::selector::SelectorKind::Method => "method",
                    telos_common::selector::SelectorKind::Getter => "getter",
                    telos_common::selector::SelectorKind::Setter => "setter",
                    telos_common::selector::SelectorKind::SubscriptGet => "subscript_get",
                    telos_common::selector::SelectorKind::SubscriptSet => "subscript_set",
                };
                tokens.push(signature_token(ApiTokenKind::Identifier, operation, None));
                tokens.push(punctuation(": "));
                tokens.extend(type_signature_tokens(member.ty, store, identity_context, snapshot));
            }
            tokens.push(punctuation(" }"));
            tokens
        }
        TypeData::Parameter(parameter) => {
            let parameter = store.type_parameter(*parameter);
            let mut token = signature_token(
                ApiTokenKind::TypeParameter,
                parameter.name.as_ref(),
                type_parameter_entity(parameter, identity_context),
            );
            token.semantic_identity = Some(presentation_parameter_key(parameter, identity_context));
            vec![token]
        }
        TypeData::Lambda(lambda) => signature_presenter::type_lambda_signature_tokens(*lambda, store, identity_context, snapshot),
        TypeData::SelfType(value) => {
            let mut token = signature_token(ApiTokenKind::Type, "Self", None);
            token.semantic_identity = Some(StablePresentationTypeTermKey::SelfType {
                owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&value.owner, identity_context),
                side: crate::metadata::stable_identity::to_stable_dispatch_side(value.side),
                role: value.role,
            });
            vec![token]
        }
        TypeData::AssociatedProjection(projection) => {
            let name = snapshot
                .and_then(|snapshot| snapshot.trait_surfaces.get(&projection.requirement.owner))
                .and_then(|surface| surface.associated_types.get(&projection.requirement))
                .map(|requirement| requirement.name.clone());
            let mut tokens = vec![punctuation("<")];
            tokens.extend(type_signature_tokens(projection.subject, store, identity_context, snapshot));
            tokens.push(punctuation(" as "));
            tokens.push(signature_token(
                ApiTokenKind::Type,
                projection.trait_ref.declaration.name.as_ref(),
                Some(PortableApiEntityRefV1::Declaration(
                    crate::metadata::stable_identity::to_stable_declaration_with_context(&projection.trait_ref.declaration, identity_context),
                )),
            ));
            if !projection.trait_ref.arguments.is_empty() {
                tokens.push(punctuation("<"));
                for (index, argument) in projection.trait_ref.arguments.iter().enumerate() {
                    if index > 0 {
                        tokens.push(punctuation(", "));
                    }
                    tokens.extend(type_signature_tokens(*argument, store, identity_context, snapshot));
                }
                tokens.push(punctuation(">"));
            }
            tokens.push(punctuation(">::"));
            let display = name.clone().unwrap_or_else(|| "associated".into());
            tokens.push(signature_token(
                ApiTokenKind::Type,
                display.as_ref(),
                name.map(|name| PortableApiEntityRefV1::AssociatedType {
                    owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&projection.requirement.owner, identity_context),
                    name,
                }),
            ));
            tokens
        }
        TypeData::TypeMemberProjection(projection) => {
            let mut tokens = match projection.subject {
                crate::types::type_member::ProjectionSubject::Type(subject) => type_signature_tokens(subject, store, identity_context, snapshot),
                crate::types::type_member::ProjectionSubject::RecordRow(row) => row_signature_tokens(row, store, identity_context, snapshot),
            };
            tokens.push(punctuation("."));
            let target = projection.source_declaration.as_ref().map(|member| {
                PortableApiEntityRefV1::TypeMember(telos_type_meta::identity::StableTypeMemberRef {
                    owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&member.owner, identity_context),
                    selector: member.selector.name().into(),
                })
            });
            tokens.push(signature_token(ApiTokenKind::Identifier, projection.selector.name(), target));
            tokens
        }
        TypeData::ConstInt(value) => vec![signature_token(ApiTokenKind::Literal, format!("{value}#const"), None)],
        TypeData::Exact(value) => vec![signature_token(ApiTokenKind::Literal, format!("exact({})", store.format_value(*value)), None)],
        TypeData::Existential { trait_ref, .. } => {
            let mut tokens = vec![
                signature_token(ApiTokenKind::Keyword, "any ", None),
                signature_token(
                    ApiTokenKind::Type,
                    trait_ref.declaration.name.as_ref(),
                    Some(PortableApiEntityRefV1::Declaration(
                        crate::metadata::stable_identity::to_stable_declaration_with_context(&trait_ref.declaration, identity_context),
                    )),
                ),
            ];
            if !trait_ref.arguments.is_empty() {
                tokens.push(punctuation("<"));
                for (index, argument) in trait_ref.arguments.iter().enumerate() {
                    if index > 0 {
                        tokens.push(punctuation(", "));
                    }
                    tokens.extend(type_signature_tokens(*argument, store, identity_context, snapshot));
                }
                tokens.push(punctuation(">"));
            }
            tokens
        }
        TypeData::StaticData(term) => {
            let constructor = store.static_constructor(term.constructor);
            let domain = stable_static_domain(term.domain, store, identity_context);
            let target = constructor.and_then(|constructor| {
                domain.map(|domain| PortableApiEntityRefV1::StaticCase {
                    domain,
                    selector: constructor.case_name.clone(),
                })
            });
            let name = constructor.map_or_else(|| "static-case".to_owned(), |constructor| constructor.case_name.to_string());
            let mut token = signature_token(ApiTokenKind::Type, name, target);
            token.semantic_identity = Some(presentation_static_data_key(term, store, identity_context, snapshot));
            vec![token]
        }
        TypeData::TypeForm(kind) => {
            if *kind == KindId::TYPE {
                vec![signature_token(
                    ApiTokenKind::Type,
                    "Type",
                    Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Type)),
                )]
            } else {
                let mut tokens = vec![signature_token(ApiTokenKind::Type, "TypeForm", None), punctuation("<")];
                tokens.extend(format_kind_signature_tokens(*kind, store, identity_context));
                tokens.push(punctuation(">"));
                tokens
            }
        }
        TypeData::BoundType(level) => vec![signature_token(ApiTokenKind::Type, format!("BoundType({level})"), None)],
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct StablePresentationTokenKey {
    kind: ApiTokenKind,
    entity: Option<PortableApiEntityRefV1>,
    semantic_identity: Option<StablePresentationTypeTermKey>,
    text: Box<str>,
    target: Option<Box<str>>,
}

fn presentation_token_key(tokens: &[ApiSignatureTokenDraft]) -> Vec<StablePresentationTokenKey> {
    tokens
        .iter()
        .map(|token| StablePresentationTokenKey {
            kind: token.kind,
            entity: token.target_entity.clone(),
            semantic_identity: token.semantic_identity.clone(),
            text: token.text.clone(),
            target: token.target.clone(),
        })
        .collect()
}

fn declared_type_signature_tokens(
    fact: &DeclaredTypeFact,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> Vec<ApiSignatureTokenDraft> {
    match &fact.state {
        DeclaredTypeState::Known(TypeTerm::Canonical(ty)) => type_signature_tokens(*ty, store, identity_context, snapshot),
        DeclaredTypeState::Known(TypeTerm::SelfType(_)) => vec![signature_token(ApiTokenKind::Type, "Self", None)],
        DeclaredTypeState::Dynamic(_) => vec![signature_token(
            ApiTokenKind::Type,
            "Dynamic",
            Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Dynamic)),
        )],
        DeclaredTypeState::Known(TypeTerm::Infer(_)) | DeclaredTypeState::Unknown(_) => {
            vec![signature_token(ApiTokenKind::Type, "_", None)]
        }
    }
}

fn format_callable_signature(
    name: &str,
    sig: &CallableSignature,
    _side: DispatchSide,
    implementation: ImplementationKind,
    is_primitive: bool,
    entity: Option<PortableApiEntityRefV1>,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = Vec::new();
    if !implementation.is_telos() {
        append_keyword(&mut tokens, implementation.as_str());
    }
    if is_primitive {
        append_keyword(&mut tokens, "primitive");
    }
    tokens.push(ApiSignatureTokenDraft {
        kind: if is_operator(name) {
            ApiTokenKind::Operator
        } else {
            ApiTokenKind::Identifier
        },
        text: name.into(),
        target: None,
        target_entity: entity,
        semantic_identity: None,
    });

    if let Some(generics) = &sig.generics {
        tokens.extend(format_type_parameters(generics, store, identity_context));
    }

    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: "(".into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });

    for (i, param) in sig.parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
                semantic_identity: None,
            });
        }
        let rest = match param.rest {
            telos_ast::ast::RestMode::None => "",
            telos_ast::ast::RestMode::Positional => "*",
            telos_ast::ast::RestMode::Labeled => "**",
            telos_ast::ast::RestMode::Complete => "***",
        };
        if !rest.is_empty() {
            tokens.push(signature_token(ApiTokenKind::Punctuation, rest, None));
        }
        // Preserve both call-site and local spellings when the source declares
        // distinct names, for example `_ value` or `input value`.
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Parameter,
            text: if param.rest != telos_ast::ast::RestMode::None {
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
            semantic_identity: None,
        });
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        match &param.ty {
            TypeKnowledge::Known(evidence) => tokens.extend(type_signature_tokens(evidence.ty(), store, identity_context, Some(snapshot))),
            TypeKnowledge::Dynamic(_) => tokens.push(signature_token(
                ApiTokenKind::Type,
                "Dynamic",
                Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Dynamic)),
            )),
            TypeKnowledge::Unknown(_) => tokens.push(signature_token(ApiTokenKind::Type, "_", None)),
        }
    }

    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: ")".into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });

    if let TypeKnowledge::Known(evidence) = &sig.return_type {
        if !matches!(store.get(evidence.ty()), TypeData::Unit) {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Punctuation,
                text: " -> ".into(),
                target: None,
                target_entity: None,
                semantic_identity: None,
            });
            tokens.extend(type_signature_tokens(evidence.ty(), store, identity_context, Some(snapshot)));
        }
    }

    tokens.extend(format_where_clause(sig.generics.as_ref(), store, identity_context, snapshot));
    tokens
}

fn format_canonical_callable_signature(
    name: &str,
    sig: &crate::signature::CallableSemanticSignature,
    entity: Option<PortableApiEntityRefV1>,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = Vec::new();
    if !sig.implementation.is_telos() {
        append_keyword(&mut tokens, sig.implementation.as_str());
    }
    if sig.static_call_contract == crate::signature::StaticCallContract::DeclaredConst {
        append_keyword(&mut tokens, "const");
    }
    tokens.push(ApiSignatureTokenDraft {
        kind: if is_operator(name) {
            ApiTokenKind::Operator
        } else {
            ApiTokenKind::Identifier
        },
        text: name.into(),
        target: None,
        target_entity: entity,
        semantic_identity: None,
    });
    if let Some(generics) = &sig.generics {
        tokens.extend(format_type_parameters(generics, store, identity_context));
    }
    tokens.push(signature_token(ApiTokenKind::Punctuation, "(", None));
    for (i, param) in sig.parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(signature_token(ApiTokenKind::Punctuation, ", ", None));
        }
        let rest = match param.rest {
            telos_ast::ast::RestMode::None => "",
            telos_ast::ast::RestMode::Positional => "*",
            telos_ast::ast::RestMode::Labeled => "**",
            telos_ast::ast::RestMode::Complete => "***",
        };
        if !rest.is_empty() {
            tokens.push(signature_token(ApiTokenKind::Punctuation, rest, None));
        }
        let param_label: Box<str> = if param.rest != telos_ast::ast::RestMode::None {
            param.local_name.clone()
        } else {
            match param.external_label.as_deref() {
                Some(label) if label != param.local_name.as_ref() => format!("{label} {}", param.local_name).into_boxed_str(),
                Some(label) => label.into(),
                None => format!("_ {}", param.local_name).into_boxed_str(),
            }
        };
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Parameter,
            text: param_label,
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.push(signature_token(ApiTokenKind::Punctuation, ": ", None));
        if let Some(ty) = param.declared_type.canonical_type() {
            tokens.extend(type_signature_tokens(ty, store, identity_context, Some(snapshot)));
        } else {
            tokens.push(signature_token(ApiTokenKind::Type, "_", None));
        }
    }
    tokens.push(signature_token(ApiTokenKind::Punctuation, ")", None));
    if let Some(ret_ty) = sig
        .declared_return
        .canonical_type()
        .or_else(|| sig.inferred_return.as_ref().and_then(TypeKnowledge::ty))
    {
        if !matches!(store.get(ret_ty), TypeData::Unit) {
            tokens.push(signature_token(ApiTokenKind::Punctuation, " -> ", None));
            tokens.extend(type_signature_tokens(ret_ty, store, identity_context, Some(snapshot)));
        }
    }
    tokens.extend(format_where_clause(sig.generics.as_ref(), store, identity_context, snapshot));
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
fn format_type_parameters(generics: &GenericSignature, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<ApiSignatureTokenDraft> {
    if generics.parameters.is_empty() {
        return Vec::new();
    }
    let mut tokens = vec![ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: "<".into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    }];
    for (i, &param_id) in generics.parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
                semantic_identity: None,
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
            tokens.push(signature_token(ApiTokenKind::Operator, mode, None));
        }
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::TypeParameter,
            text: parameter.name.clone(),
            target: None,
            target_entity: type_parameter_entity(parameter, identity_context),
            semantic_identity: None,
        });
        if !is_pack {
            if let Some(&kind) = generics.parameter_kinds.get(i) {
                tokens.push(ApiSignatureTokenDraft {
                    kind: ApiTokenKind::Punctuation,
                    text: ": ".into(),
                    target: None,
                    target_entity: None,
                    semantic_identity: None,
                });
                tokens.extend(format_kind_signature_tokens(kind, store, identity_context));
            }
        }
    }
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: ">".into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });
    tokens
}

fn format_kind_signature_tokens(kind: KindId, store: &TypeStore, identity_context: &StableIdentityContext<'_>) -> Vec<ApiSignatureTokenDraft> {
    match store.get_kind(kind) {
        KindData::Type => vec![signature_token(
            ApiTokenKind::Type,
            "Type",
            Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Type)),
        )],
        KindData::SelectorRow => vec![signature_token(ApiTokenKind::Type, "SelectorRow", None)],
        KindData::Row { field } => {
            let mut tokens = vec![
                signature_token(ApiTokenKind::Type, "Row", None),
                signature_token(ApiTokenKind::Punctuation, "(", None),
            ];
            tokens.extend(type_signature_tokens(*field, store, identity_context, None));
            tokens.push(signature_token(ApiTokenKind::Punctuation, ")", None));
            tokens
        }
        KindData::Arrow { parameters, result } => {
            let mut tokens = Vec::new();
            let parenthesize = parameters.len() != 1;
            if parenthesize {
                tokens.push(signature_token(ApiTokenKind::Punctuation, "(", None));
            }
            for (index, parameter) in parameters.iter().enumerate() {
                if index > 0 {
                    tokens.push(signature_token(ApiTokenKind::Punctuation, ", ", None));
                }
                match parameter.mode {
                    BinderMode::Single => {}
                    BinderMode::Positional => tokens.push(signature_token(ApiTokenKind::Punctuation, "*", None)),
                    BinderMode::Labeled => tokens.push(signature_token(ApiTokenKind::Punctuation, "**", None)),
                    BinderMode::Complete => tokens.push(signature_token(ApiTokenKind::Punctuation, "***", None)),
                    BinderMode::Fields => tokens.push(signature_token(ApiTokenKind::Keyword, "fields ", None)),
                }
                tokens.extend(type_signature_tokens(parameter.element, store, identity_context, None));
            }
            if parenthesize {
                tokens.push(signature_token(ApiTokenKind::Punctuation, ")", None));
            }
            tokens.push(signature_token(ApiTokenKind::Punctuation, " -> ", None));
            tokens.extend(type_signature_tokens(*result, store, identity_context, None));
            tokens
        }
        KindData::Bound { level } => vec![signature_token(ApiTokenKind::Type, format!("Bound({level})"), None)],
        KindData::Parameter(param) => vec![signature_token(ApiTokenKind::Type, format!("Parameter({param:?})"), None)],
        KindData::PackRepr { lane, element } => {
            let lane_name = match lane {
                PackLane::Positional => "PositionalPack",
                PackLane::Labeled => "LabeledPack",
                PackLane::Complete => "CompletePack",
            };
            let mut tokens = vec![
                signature_token(ApiTokenKind::Type, lane_name, None),
                signature_token(ApiTokenKind::Punctuation, "<", None),
            ];
            tokens.extend(type_signature_tokens(*element, store, identity_context, None));
            tokens.push(signature_token(ApiTokenKind::Punctuation, ">", None));
            tokens
        }
        KindData::StaticDomain(domain) => {
            let (name, target) = match store.static_domain(*domain) {
                Some(crate::types::store::StaticDomainData::ConstInt) => ("ConstInt".to_owned(), None),
                Some(crate::types::store::StaticDomainData::Nominal { declaration }) => (
                    declaration.name.to_string(),
                    Some(PortableApiEntityRefV1::StaticDomain(
                        telos_type_meta::identity::StableStaticDomainDeclarationRef::Nominal(
                            crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
                        ),
                    )),
                ),
                Some(crate::types::store::StaticDomainData::Associated { declaration, .. }) => (
                    declaration.name.to_string(),
                    Some(PortableApiEntityRefV1::StaticDomain(
                        telos_type_meta::identity::StableStaticDomainDeclarationRef::Associated(
                            telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
                                owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&declaration.owner, identity_context),
                                name: declaration.name.clone(),
                            },
                        ),
                    )),
                ),
                None => ("StaticDomain".to_owned(), None),
            };
            vec![signature_token(ApiTokenKind::Type, name, target)]
        }
    }
}

/// Signature of a trait requirement, from its semantic callable signature.
fn format_requirement_signature(
    name: &str,
    _side: DispatchSide,
    generics: Option<&GenericSignature>,
    parameters: &[CallableParameterSemantic],
    declared_return: &DeclaredTypeFact,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = Vec::new();
    tokens.push(ApiSignatureTokenDraft {
        kind: if is_operator(name) {
            ApiTokenKind::Operator
        } else {
            ApiTokenKind::Identifier
        },
        text: name.into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });
    if let Some(generics) = generics {
        tokens.extend(format_type_parameters(generics, store, identity_context));
    }
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: "(".into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });
    for (i, parameter) in parameters.iter().enumerate() {
        if i > 0 {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
                semantic_identity: None,
            });
        }
        let rest = match parameter.rest {
            telos_ast::ast::RestMode::None => "",
            telos_ast::ast::RestMode::Positional => "*",
            telos_ast::ast::RestMode::Labeled => "**",
            telos_ast::ast::RestMode::Complete => "***",
        };
        if !rest.is_empty() {
            tokens.push(signature_token(ApiTokenKind::Punctuation, rest, None));
        }
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Parameter,
            text: if parameter.rest != telos_ast::ast::RestMode::None {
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
            semantic_identity: None,
        });
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.extend(declared_type_signature_tokens(
            &parameter.declared_type,
            store,
            identity_context,
            Some(snapshot),
        ));
    }
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: ")".into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });
    if matches!(declared_return.state, DeclaredTypeState::Known(_)) {
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Punctuation,
            text: " -> ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.extend(declared_type_signature_tokens(declared_return, store, identity_context, Some(snapshot)));
    }
    tokens.extend(format_where_clause(generics, store, identity_context, snapshot));
    tokens
}

/// The `where` clause of a declaration or callable, or nothing when it has no constraints.
fn format_where_clause(
    generics: Option<&GenericSignature>,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let Some(generics) = generics.filter(|generics| !generics.constraints.is_empty()) else {
        return Vec::new();
    };
    let mut tokens = vec![
        ApiSignatureTokenDraft {
            kind: ApiTokenKind::Text,
            text: " ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        },
        ApiSignatureTokenDraft {
            kind: ApiTokenKind::Keyword,
            text: "where".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        },
        ApiSignatureTokenDraft {
            kind: ApiTokenKind::Text,
            text: " ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        },
    ];
    let normalized = canonical_presentation_constraints(generics, store, identity_context, Some(snapshot));
    for (i, constraint) in normalized.iter().enumerate() {
        if i > 0 {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
                semantic_identity: None,
            });
        }
        tokens.extend(format_constraint(constraint, store, identity_context, Some(snapshot)));
    }
    tokens
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum StablePresentationTypeTermKey {
    Canonical(Vec<StablePresentationTokenKey>),
    Parameter {
        owner: StablePresentationParameterOwner,
        index: u32,
    },
    SelfType {
        owner: telos_type_meta::identity::StableDeclarationRef,
        side: telos_type_meta::identity::StableDispatchSide,
        role: crate::types::parameter::SelfRole,
    },
    AssociatedProjection {
        subject: Box<StablePresentationTypeTermKey>,
        trait_owner: telos_type_meta::identity::StableDeclarationRef,
        trait_arguments: Vec<StablePresentationTypeTermKey>,
        requirement_owner: telos_type_meta::identity::StableDeclarationRef,
        requirement_index: u32,
        requirement_name: Box<str>,
    },
    TypeMemberProjection {
        subject: StablePresentationProjectionSubject,
        selector: crate::types::type_member::TypeMemberSelector,
        source: Option<telos_type_meta::identity::StableTypeMemberRef>,
        arguments: Vec<StablePresentationTypeMemberArgument>,
    },
    StaticData {
        domain: StablePresentationStaticDomain,
        constructor_owner: telos_type_meta::identity::StableDeclarationRef,
        constructor: Box<str>,
        arguments: Vec<StablePresentationStaticArgument>,
    },
    Inference,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum StablePresentationProjectionSubject {
    Type(Box<StablePresentationTypeTermKey>),
    RecordRow(Vec<StablePresentationTokenKey>),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum StablePresentationTypeMemberArgument {
    Type(StablePresentationTypeTermKey),
    ConstInt(crate::scalar::StaticInt),
    SelectorPattern(telos_common::selector::SelectorPattern),
    RecordRow(Vec<StablePresentationTokenKey>),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum StablePresentationStaticDomain {
    ConstInt,
    Nominal(telos_type_meta::identity::StableDeclarationRef),
    Associated {
        declaration: telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef,
        owner_arguments: Vec<StablePresentationStaticArgument>,
    },
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum StablePresentationStaticArgument {
    Term(StablePresentationTypeTermKey),
    RecordRow(Vec<StablePresentationTokenKey>),
    DynamicType,
    /// A static value argument, keyed by its rendered canonical value.
    Value(Box<str>),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum StablePresentationParameterOwner {
    Declaration(telos_type_meta::identity::StableDeclarationRef),
    Callable(telos_type_meta::identity::StableCallableRef),
    Impl(telos_type_meta::identity::StableImplRef),
}

fn presentation_parameter_key(
    parameter: &crate::types::parameter::TypeParameterData,
    identity_context: &StableIdentityContext<'_>,
) -> StablePresentationTypeTermKey {
    use crate::types::parameter::TypeParameterOwner;
    let owner = match &parameter.owner {
        TypeParameterOwner::Declaration(owner) => {
            StablePresentationParameterOwner::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(owner, identity_context))
        }
        TypeParameterOwner::Callable(owner) => {
            StablePresentationParameterOwner::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(owner, identity_context))
        }
        TypeParameterOwner::Impl(owner) => {
            StablePresentationParameterOwner::Impl(crate::metadata::stable_identity::to_stable_impl_with_context(owner, identity_context))
        }
    };
    StablePresentationTypeTermKey::Parameter { owner, index: parameter.index }
}

fn presentation_static_argument_key(
    argument: crate::types::store::StaticArgument,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> StablePresentationStaticArgument {
    use crate::types::store::StaticArgument;
    match argument {
        StaticArgument::Term(argument) => {
            StablePresentationStaticArgument::Term(presentation_type_term_key(&TypeTerm::Canonical(argument), store, identity_context, snapshot))
        }
        StaticArgument::RecordRow(row) => {
            StablePresentationStaticArgument::RecordRow(presentation_token_key(&row_signature_tokens(row, store, identity_context, snapshot)))
        }
        StaticArgument::DynamicType => StablePresentationStaticArgument::DynamicType,
        StaticArgument::Value(value) => StablePresentationStaticArgument::Value(store.format_value(value).into()),
    }
}

fn presentation_static_data_key(
    term: &crate::types::store::AlgebraicStaticTerm,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> StablePresentationTypeTermKey {
    use crate::types::store::StaticDomainData;
    let domain = match store.static_domain(term.domain).expect("canonical static terms have a valid domain") {
        StaticDomainData::ConstInt => StablePresentationStaticDomain::ConstInt,
        StaticDomainData::Nominal { declaration } => StablePresentationStaticDomain::Nominal(
            crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
        ),
        StaticDomainData::Associated { declaration, owner_arguments } => StablePresentationStaticDomain::Associated {
            declaration: telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
                owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&declaration.owner, identity_context),
                name: declaration.name.clone(),
            },
            owner_arguments: owner_arguments
                .iter()
                .copied()
                .map(|argument| presentation_static_argument_key(argument, store, identity_context, snapshot))
                .collect(),
        },
    };
    let constructor = store
        .static_constructor(term.constructor)
        .expect("canonical static terms have a valid constructor");
    StablePresentationTypeTermKey::StaticData {
        domain,
        constructor_owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&constructor.declaration, identity_context),
        constructor: constructor.case_name.clone(),
        arguments: term
            .arguments
            .iter()
            .copied()
            .map(|argument| presentation_static_argument_key(argument, store, identity_context, snapshot))
            .collect(),
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum StablePresentationConstraintKey {
    Subtype(StablePresentationTypeTermKey, StablePresentationTypeTermKey),
    Equivalent(StablePresentationTypeTermKey, StablePresentationTypeTermKey),
    Conforms {
        subject: StablePresentationTypeTermKey,
        trait_owner: telos_type_meta::identity::StableDeclarationRef,
        arguments: Vec<StablePresentationTypeTermKey>,
    },
}

struct CanonicalPresentationConstraint {
    key: StablePresentationConstraintKey,
    constraint: GenericConstraint,
}

fn presentation_type_term_key(
    term: &TypeTerm,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> StablePresentationTypeTermKey {
    match term {
        TypeTerm::Canonical(ty) => match store.get(*ty) {
            TypeData::Parameter(parameter) => {
                let parameter = store.type_parameter(*parameter);
                presentation_parameter_key(parameter, identity_context)
            }
            TypeData::SelfType(value) => StablePresentationTypeTermKey::SelfType {
                owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&value.owner, identity_context),
                side: crate::metadata::stable_identity::to_stable_dispatch_side(value.side),
                role: value.role,
            },
            TypeData::AssociatedProjection(projection) => {
                let requirement_name = snapshot
                    .and_then(|snapshot| snapshot.trait_surfaces.get(&projection.requirement.owner))
                    .and_then(|surface| surface.associated_types.get(&projection.requirement))
                    .map_or_else(|| "associated".into(), |requirement| requirement.name.clone());
                StablePresentationTypeTermKey::AssociatedProjection {
                    subject: Box::new(presentation_type_term_key(
                        &TypeTerm::Canonical(projection.subject),
                        store,
                        identity_context,
                        snapshot,
                    )),
                    trait_owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&projection.trait_ref.declaration, identity_context),
                    trait_arguments: projection
                        .trait_ref
                        .arguments
                        .iter()
                        .copied()
                        .map(|argument| presentation_type_term_key(&TypeTerm::Canonical(argument), store, identity_context, snapshot))
                        .collect(),
                    requirement_owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&projection.requirement.owner, identity_context),
                    requirement_index: projection.requirement.index,
                    requirement_name,
                }
            }
            TypeData::TypeMemberProjection(projection) => {
                use crate::types::type_member::{ProjectionSubject, TypeMemberArgument};
                let subject = match projection.subject {
                    ProjectionSubject::Type(subject) => StablePresentationProjectionSubject::Type(Box::new(presentation_type_term_key(
                        &TypeTerm::Canonical(subject),
                        store,
                        identity_context,
                        snapshot,
                    ))),
                    ProjectionSubject::RecordRow(row) => {
                        StablePresentationProjectionSubject::RecordRow(presentation_token_key(&row_signature_tokens(row, store, identity_context, snapshot)))
                    }
                };
                StablePresentationTypeTermKey::TypeMemberProjection {
                    subject,
                    selector: projection.selector.clone(),
                    source: projection
                        .source_declaration
                        .as_ref()
                        .map(|member| telos_type_meta::identity::StableTypeMemberRef {
                            owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&member.owner, identity_context),
                            selector: member.selector.name().into(),
                        }),
                    arguments: projection
                        .arguments
                        .iter()
                        .map(|argument| match argument {
                            TypeMemberArgument::Type(argument) => StablePresentationTypeMemberArgument::Type(presentation_type_term_key(
                                &TypeTerm::Canonical(*argument),
                                store,
                                identity_context,
                                snapshot,
                            )),
                            TypeMemberArgument::Const(crate::types::type_member::ConstTerm::Int(value)) => {
                                StablePresentationTypeMemberArgument::ConstInt(value.clone())
                            }
                            TypeMemberArgument::Const(crate::types::type_member::ConstTerm::SelectorPattern(pattern)) => {
                                StablePresentationTypeMemberArgument::SelectorPattern(pattern.clone())
                            }
                            TypeMemberArgument::RecordRow(row) => StablePresentationTypeMemberArgument::RecordRow(presentation_token_key(
                                &row_signature_tokens(*row, store, identity_context, snapshot),
                            )),
                        })
                        .collect(),
                }
            }
            TypeData::StaticData(term) => presentation_static_data_key(term, store, identity_context, snapshot),
            _ => StablePresentationTypeTermKey::Canonical(presentation_token_key(&type_signature_tokens(*ty, store, identity_context, snapshot))),
        },
        TypeTerm::SelfType(value) => StablePresentationTypeTermKey::SelfType {
            owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&value.owner, identity_context),
            side: crate::metadata::stable_identity::to_stable_dispatch_side(value.side),
            role: value.role,
        },
        TypeTerm::Infer(_) => StablePresentationTypeTermKey::Inference,
    }
}

/// Produces one presentation-owned canonical sequence for both rendered
/// constraints and structured constraint facts. Type operands are ordered by
/// their typed signature-token structure and stable entity links, never by
/// local TypeId coordinates. The token sequence itself remains the renderer's
/// original compiler-owned representation; no text is reparsed.
fn canonical_presentation_constraints(
    generics: &GenericSignature,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> Vec<GenericConstraint> {
    let mut projected = generics
        .constraints
        .iter()
        .map(|constraint| canonicalize_presentation_constraint(constraint, store, identity_context, snapshot))
        .collect::<Vec<_>>();
    projected.sort_by(|left, right| left.key.cmp(&right.key));
    projected.dedup_by(|left, right| left.key == right.key);
    projected.into_iter().map(|item| item.constraint).collect()
}

fn canonicalize_presentation_constraint(
    constraint: &GenericConstraint,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> CanonicalPresentationConstraint {
    let mut normalized = constraint.clone();
    let key = match &mut normalized {
        GenericConstraint::Subtype { lower, upper } => StablePresentationConstraintKey::Subtype(
            presentation_type_term_key(lower, store, identity_context, snapshot),
            presentation_type_term_key(upper, store, identity_context, snapshot),
        ),
        GenericConstraint::Equivalent { left, right } => {
            let left_key = presentation_type_term_key(left, store, identity_context, snapshot);
            let right_key = presentation_type_term_key(right, store, identity_context, snapshot);
            if right_key < left_key {
                std::mem::swap(left, right);
                StablePresentationConstraintKey::Equivalent(right_key, left_key)
            } else {
                StablePresentationConstraintKey::Equivalent(left_key, right_key)
            }
        }
        GenericConstraint::Conforms { subject, trait_ref } => StablePresentationConstraintKey::Conforms {
            subject: presentation_type_term_key(subject, store, identity_context, snapshot),
            trait_owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&trait_ref.declaration, identity_context),
            arguments: trait_ref
                .arguments
                .iter()
                .copied()
                .map(|argument| presentation_type_term_key(&TypeTerm::Canonical(argument), store, identity_context, snapshot))
                .collect(),
        },
    };
    CanonicalPresentationConstraint { key, constraint: normalized }
}

fn format_constraint(
    constraint: &GenericConstraint,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> Vec<ApiSignatureTokenDraft> {
    let punctuation = |text: &str| ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: text.into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    };
    let constraint_mark = |text: &str| ApiSignatureTokenDraft {
        kind: ApiTokenKind::Constraint,
        text: text.into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    };
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => {
            let mut tokens = format_term(subject, store, identity_context, snapshot);
            tokens.push(constraint_mark(" |= "));
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Type,
                text: trait_ref.declaration.name.to_string().into(),
                target: Some(declaration_symbol_id(&trait_ref.declaration).into()),
                target_entity: Some(PortableApiEntityRefV1::Declaration(
                    crate::metadata::stable_identity::to_stable_declaration_with_context(&trait_ref.declaration, identity_context),
                )),
                semantic_identity: None,
            });
            if !trait_ref.arguments.is_empty() {
                tokens.push(punctuation("<"));
                for (i, argument) in trait_ref.arguments.iter().enumerate() {
                    if i > 0 {
                        tokens.push(punctuation(", "));
                    }
                    tokens.extend(type_signature_tokens(*argument, store, identity_context, snapshot));
                }
                tokens.push(punctuation(">"));
            }
            tokens
        }
        GenericConstraint::Subtype { lower, upper } => {
            let mut tokens = format_term(lower, store, identity_context, snapshot);
            tokens.push(constraint_mark(" <: "));
            tokens.extend(format_term(upper, store, identity_context, snapshot));
            tokens
        }
        GenericConstraint::Equivalent { left, right } => {
            let mut tokens = format_term(left, store, identity_context, snapshot);
            tokens.push(constraint_mark(" == "));
            tokens.extend(format_term(right, store, identity_context, snapshot));
            tokens
        }
    }
}

fn format_term(
    term: &TypeTerm,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> Vec<ApiSignatureTokenDraft> {
    match term {
        TypeTerm::Canonical(ty) => type_signature_tokens(*ty, store, identity_context, snapshot),
        TypeTerm::SelfType(_) => vec![signature_token(ApiTokenKind::Type, "Self", None)],
        TypeTerm::Infer(_) => vec![signature_token(ApiTokenKind::Type, "_", None)],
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
    alias_info: Option<&crate::type_alias::TypeAliasInfo>,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = Vec::new();
    let (implementation, is_primitive) = declaration_modifiers(snapshot, declaration);
    if !implementation.is_telos() {
        append_keyword(&mut tokens, implementation.as_str());
    }
    if is_primitive {
        append_keyword(&mut tokens, "primitive");
    }
    let kw = match kind {
        PortableApiSymbolKind::Class => "class",
        PortableApiSymbolKind::Trait => "trait",
        // Algebraic enums are declared with `data`; `enum` is a retired keyword.
        PortableApiSymbolKind::Data => "data",
        PortableApiSymbolKind::TypeAlias => "type",
        _ => "declaration",
    };
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Keyword,
        text: kw.into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Text,
        text: " ".into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Identifier,
        text: name.into(),
        target: Some(symbol_id.into()),
        target_entity: Some(PortableApiEntityRefV1::Declaration(
            crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context),
        )),
        semantic_identity: None,
    });
    if let Some(generics) = generics {
        tokens.extend(format_type_parameters(generics, store, identity_context));
    }
    if let Some(super_name) = superclass {
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Text,
            text: " ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Keyword,
            text: "is".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Text,
            text: " ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        if let Some(supertype) = supertype {
            tokens.extend(type_signature_tokens(supertype, store, identity_context, Some(snapshot)));
        } else {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Type,
                text: super_name.into(),
                target: Some(super_name.into()),
                target_entity: superclass_declaration.map(|declaration| {
                    PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                        declaration,
                        identity_context,
                    ))
                }),
                semantic_identity: None,
            });
        }
    }
    if kind == PortableApiSymbolKind::TypeAlias {
        if let Some(alias_info) = alias_info {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Punctuation,
                text: " = ".into(),
                target: None,
                target_entity: None,
                semantic_identity: None,
            });
            if let TypeData::Lambda(lambda) = store.get(alias_info.form) {
                let binder_names = alias_info.generic_signature.as_ref().map(|signature| {
                    signature
                        .parameters
                        .iter()
                        .map(|parameter| store.type_parameter(*parameter).name.clone())
                        .collect::<Vec<_>>()
                });
                let binder_names = binder_names.filter(|names| names.len() == store.arena().get_lambda(*lambda).parameter_kinds.len());
                tokens.extend(signature_presenter::type_lambda_signature_tokens_for_use(
                    *lambda,
                    store,
                    identity_context,
                    Some(snapshot),
                    binder_names.as_deref(),
                ));
            } else {
                tokens.extend(type_signature_tokens(alias_info.form, store, identity_context, Some(snapshot)));
            }
        }
    }
    tokens.extend(format_where_clause(generics, store, identity_context, snapshot));
    tokens
}

fn format_field_signature(
    name: &str,
    fact: &DeclaredTypeFact,
    mutable: bool,
    entity: PortableApiEntityRefV1,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = Vec::new();
    if mutable {
        tokens.push(signature_token(ApiTokenKind::Keyword, "mut", None));
        tokens.push(signature_token(ApiTokenKind::Text, " ", None));
    }
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Identifier,
        text: name.into(),
        target: None,
        target_entity: Some(entity),
        semantic_identity: None,
    });
    if fact.is_known() {
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.extend(declared_type_signature_tokens(fact, store, identity_context, Some(snapshot)));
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
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let binding = match external_label {
        Some(label) if label != name => format!("{label} {name}"),
        Some(label) => label.to_owned(),
        None => format!("_ {name}"),
    };
    let mut tokens = vec![
        ApiSignatureTokenDraft {
            kind: ApiTokenKind::Parameter,
            text: binding.into(),
            target: None,
            target_entity: Some(entity),
            semantic_identity: None,
        },
        ApiSignatureTokenDraft {
            kind: ApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        },
    ];
    tokens.extend(declared_type_signature_tokens(declared, store, identity_context, Some(snapshot)));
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
    snapshot: &SemanticSnapshot,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = vec![ApiSignatureTokenDraft {
        kind: ApiTokenKind::Identifier,
        text: name.into(),
        target: None,
        target_entity: Some(entity),
        semantic_identity: None,
    }];
    let record = variant.payload_kind == AlgebraicCasePayloadKind::Record;
    let (open, close) = match variant.payload_kind {
        AlgebraicCasePayloadKind::Singleton => return tokens,
        AlgebraicCasePayloadKind::Record => (" { ", " }"),
        AlgebraicCasePayloadKind::Tuple | AlgebraicCasePayloadKind::ExplicitEmpty => ("(", ")"),
    };
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: open.into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
    });
    for (i, field) in variant.fields.iter().enumerate() {
        if i > 0 {
            tokens.push(ApiSignatureTokenDraft {
                kind: ApiTokenKind::Punctuation,
                text: ", ".into(),
                target: None,
                target_entity: None,
                semantic_identity: None,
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
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Parameter,
            text: parameter_name.into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.push(ApiSignatureTokenDraft {
            kind: ApiTokenKind::Punctuation,
            text: ": ".into(),
            target: None,
            target_entity: None,
            semantic_identity: None,
        });
        tokens.extend(declared_type_signature_tokens(&field.declared_type, store, identity_context, Some(snapshot)));
    }
    tokens.push(ApiSignatureTokenDraft {
        kind: ApiTokenKind::Punctuation,
        text: close.into(),
        target: None,
        target_entity: None,
        semantic_identity: None,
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
) -> Result<ApiSurfaceProjection, ApiSurfaceError> {
    let mut symbols = Vec::new();
    let mut signatures = BTreeMap::<String, ApiSignatureDraft>::new();
    let mut references = ReferenceTableBuilder::new();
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
                shape: PortableApiDeclarationShapeV1::Module,
                members: Box::new([]),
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
            let symbol_entity =
                PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(decl_id, identity_context));

            // The source index is the canonical declaration-family product.
            // Not every declaration registered in the nominal namespace is a
            // runtime class: `type data` contributes a static domain and must
            // never acquire a fabricated metaclass or superclass.
            let source_kind = source_module
                .structure
                .declaration_sources
                .get(decl_id)
                .expect("declaration source keys have declaration metadata")
                .kind;
            let kind = match source_kind {
                crate::source_index::SourceDeclarationKind::Class => PortableApiSymbolKind::Class,
                crate::source_index::SourceDeclarationKind::Trait => PortableApiSymbolKind::Trait,
                crate::source_index::SourceDeclarationKind::Data | crate::source_index::SourceDeclarationKind::TypeData => PortableApiSymbolKind::Data,
                crate::source_index::SourceDeclarationKind::TypeAlias | crate::source_index::SourceDeclarationKind::IntrinsicType => {
                    PortableApiSymbolKind::TypeAlias
                }
            };

            let generics = snapshot
                .declarations
                .get(decl_id)
                .and_then(|info| info.generic_signature.as_ref())
                .or_else(|| snapshot.trait_headers.get(decl_id).and_then(|header| header.generic_signature.as_ref()))
                .or_else(|| snapshot.enum_semantics.enum_info(decl_id).and_then(|info| info.generic_signature.as_ref()))
                .or_else(|| snapshot.data_semantics.get(decl_id).and_then(|info| info.generic_signature.as_ref()));
            if let Some(generics) = generics {
                for (index, parameter) in generics.parameters.iter().enumerate() {
                    let target = PortableApiEntityRefV1::TypeParameter {
                        owner: telos_compiler_artifact::presentation::PortableApiBinderOwnerV1::Declaration(
                            crate::metadata::stable_identity::to_stable_declaration_with_context(decl_id, identity_context),
                        ),
                        index: index as u32,
                    };
                    references.intern(target, snapshot.store.type_parameter(*parameter).name.as_ref(), None)?;
                }
            }

            let superclass_declaration = (kind == PortableApiSymbolKind::Class).then(|| snapshot.hierarchy.superclass(decl_id)).flatten();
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
                let source_entity =
                    PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(decl_id, identity_context));
                let target_entity = PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                    super_declaration,
                    identity_context,
                ));
                relationships.push(api_relationship(
                    symbol_id.clone(),
                    super_id.clone(),
                    PortableApiRelationshipKind::Inherits,
                    source_entity.clone(),
                    target_entity.clone(),
                ));
                relationships.push(api_relationship(
                    symbol_id.clone(),
                    super_id.clone(),
                    PortableApiRelationshipKind::Subtypes,
                    source_entity,
                    target_entity,
                ));
            }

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
                    let source_entity =
                        PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(decl_id, identity_context));
                    let target_entity =
                        PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(trait_id, identity_context));
                    relationships.push(api_relationship(
                        symbol_id.clone(),
                        trait_sym.clone(),
                        PortableApiRelationshipKind::ConformsTo,
                        source_entity.clone(),
                        target_entity.clone(),
                    ));
                    if snapshot
                        .conformance_witness_plans
                        .get(&contribution.head_id)
                        .is_some_and(|plan| plan.completeness == crate::impls::ConformanceCompleteness::Complete)
                    {
                        relationships.push(api_relationship(
                            symbol_id.clone(),
                            trait_sym,
                            PortableApiRelationshipKind::Implements,
                            source_entity,
                            target_entity,
                        ));
                    }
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
                (kind == PortableApiSymbolKind::Class)
                    .then(|| snapshot.hierarchy.supertype_template(decl_id).map(|template| template.supertype))
                    .flatten(),
                snapshot.type_aliases.get(decl_id),
                &snapshot.store,
                identity_context,
            );
            signatures.insert(
                sig_id.clone(),
                ApiSignatureDraft {
                    id: sig_id.clone().into(),
                    tokens: decl_tokens.into_boxed_slice(),
                },
            );

            let mut members = Vec::new();

            // Every declared variant is a member, documented or not, and gets its own anchor.
            if let Some(enum_info) = snapshot.enum_semantics.enum_info(decl_id) {
                for variant_id in presentation_variant_order(snapshot, decl_id, &enum_info.variants) {
                    let Some(variant) = snapshot.enum_semantics.variant_info(variant_id) else {
                        continue;
                    };
                    if retention == DocumentationRetentionV1::Public
                        && (variant.visibility.name != Visibility::Public || variant.visibility.construct != Visibility::Public)
                    {
                        continue;
                    }
                    let member_name = match &variant_id.selector.base {
                        telos_common::selector::SelectorBase::Named(name) => name.clone(),
                        telos_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    // The full selector identifies a variant: overloaded variants can share a base name.
                    let anchor = format!("{}:variant", variant_id.selector.encode());
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let signature_id: Option<Box<str>> = Some({
                        let member_tokens = format_variant_signature(
                            &member_name,
                            variant,
                            PortableApiEntityRefV1::Variant(crate::metadata::stable_identity::to_stable_variant_with_context(variant_id, identity_context)),
                            &snapshot.store,
                            identity_context,
                            snapshot,
                        );
                        signatures.insert(
                            member_sig_id.clone(),
                            ApiSignatureDraft {
                                id: member_sig_id.clone().into(),
                                tokens: member_tokens.into_boxed_slice(),
                            },
                        );
                        member_sig_id.clone().into()
                    });
                    let variant_doc = snapshot.documentation.get(&DocumentationOwnerId::Variant(variant_id.clone()));

                    total_eligible += 1;
                    members.push(api_member(
                        PortableApiEntityRefV1::Variant(crate::metadata::stable_identity::to_stable_variant_with_context(variant_id, identity_context)),
                        Some(symbol_entity.clone()),
                        anchor.clone(),
                        member_name,
                        PortableApiMemberKindV1::Variant,
                        None,
                        None,
                        None,
                        signature_id,
                        PortableApiMemberFlagsV1::default(),
                        variant_doc.and_then(|d| d.summary.clone()),
                        variant_doc.map(|d| d.body_markdown.clone()),
                    ));

                    if retention == DocumentationRetentionV1::Public && variant.visibility.payload != Visibility::Public {
                        continue;
                    }
                    let variant_entity =
                        PortableApiEntityRefV1::Variant(crate::metadata::stable_identity::to_stable_variant_with_context(variant_id, identity_context));
                    for field in variant.fields.iter() {
                        let field_name = if field.local_name.is_empty() {
                            field.id.index.to_string()
                        } else {
                            field.local_name.to_string()
                        };
                        let field_anchor = format!("{anchor}.{field_name}");
                        let field_signature_id = format!("{symbol_id}#{field_anchor}");
                        let field_entity = PortableApiEntityRefV1::VariantField(crate::metadata::stable_identity::to_stable_variant_field_with_context(
                            &field.id,
                            identity_context,
                        ));
                        let tokens = format_declared_field_signature(
                            &field.local_name,
                            field.external_label.as_deref(),
                            &field.declared_type,
                            field_entity.clone(),
                            &snapshot.store,
                            identity_context,
                            snapshot,
                        );
                        signatures.insert(
                            field_signature_id.clone(),
                            ApiSignatureDraft {
                                id: field_signature_id.clone().into(),
                                tokens: tokens.into_boxed_slice(),
                            },
                        );
                        let field_doc = snapshot.documentation.get(&DocumentationOwnerId::VariantField(field.id.clone()));
                        total_eligible += 1;
                        members.push(api_member(
                            field_entity,
                            Some(variant_entity.clone()),
                            field_anchor,
                            field_name,
                            PortableApiMemberKindV1::VariantField,
                            None,
                            None,
                            Some(portable_type_provenance(&field.declared_type)),
                            Some(field_signature_id.into()),
                            PortableApiMemberFlagsV1::default(),
                            field_doc.and_then(|doc| doc.summary.clone()),
                            field_doc.map(|doc| doc.body_markdown.clone()),
                        ));
                    }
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
                        snapshot,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        ApiSignatureDraft {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );
                    let component_doc = snapshot.documentation.get(&DocumentationOwnerId::DataComponent(component.id.clone()));

                    total_eligible += 1;
                    members.push(api_member(
                        PortableApiEntityRefV1::DataComponent(crate::metadata::stable_identity::to_stable_data_component_with_context(
                            &component.id,
                            identity_context,
                        )),
                        Some(symbol_entity.clone()),
                        anchor,
                        component.local_name.to_string(),
                        PortableApiMemberKindV1::DataComponent,
                        None,
                        Some(PortableApiMutabilityV1::Immutable),
                        Some(portable_type_provenance(&component.declared_type)),
                        Some(member_sig_id.into()),
                        PortableApiMemberFlagsV1::default(),
                        component_doc.and_then(|d| d.summary.clone()),
                        component_doc.map(|d| d.body_markdown.clone()),
                    ));
                }
            }

            // A trait's requirements are its methods, documented or not.
            if let Some(trait_surface) = snapshot.trait_surfaces.get(decl_id) {
                for (_, requirement) in trait_surface.members.iter() {
                    if !requirement.origin.is_declared() {
                        continue;
                    }
                    let member_name = match &requirement.callable.selector.base {
                        telos_common::selector::SelectorBase::Named(name) => name.clone(),
                        telos_common::selector::SelectorBase::Subscript => "[]".to_string(),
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
                        snapshot,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        ApiSignatureDraft {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );
                    let requirement_doc = snapshot.documentation.get(&DocumentationOwnerId::Callable(requirement.callable.clone()));

                    relationships.push(api_relationship(
                        symbol_id.clone(),
                        format!("{symbol_id}#{anchor}"),
                        PortableApiRelationshipKind::Requires,
                        symbol_entity.clone(),
                        PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(
                            &requirement.callable,
                            identity_context,
                        )),
                    ));

                    total_eligible += 1;
                    members.push(api_member(
                        PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(
                            &requirement.callable,
                            identity_context,
                        )),
                        Some(symbol_entity.clone()),
                        anchor,
                        member_name.clone(),
                        callable_member_kind(snapshot, Some(&requirement.callable), &requirement.callable.selector, &member_name),
                        Some(crate::metadata::stable_identity::to_stable_dispatch_side(requirement.callable.side)),
                        None,
                        Some(portable_type_provenance(&signature.declared_return)),
                        Some(member_sig_id.into()),
                        PortableApiMemberFlagsV1 {
                            is_abstract: true,
                            ..Default::default()
                        },
                        requirement_doc.and_then(|d| d.summary.clone()),
                        requirement_doc.map(|d| d.body_markdown.clone()),
                    ));
                }

                for (_, associated) in trait_surface.associated_types.iter() {
                    let name = associated.name.to_string();
                    let entity = PortableApiEntityRefV1::AssociatedType {
                        owner: crate::metadata::stable_identity::to_stable_declaration_with_context(decl_id, identity_context),
                        name: associated.name.clone(),
                    };
                    let anchor = format!("{}:assoc", associated.name);
                    let signature_id = format!("{symbol_id}#{anchor}");
                    let tokens = vec![
                        signature_token(ApiTokenKind::Keyword, "type", None),
                        signature_token(ApiTokenKind::Text, " ", None),
                        signature_token(ApiTokenKind::Identifier, name.as_str(), Some(entity.clone())),
                        signature_token(ApiTokenKind::Punctuation, ": ", None),
                    ];
                    let mut tokens = tokens;
                    tokens.extend(type_member_domain_tokens(associated.domain, &snapshot.store, identity_context, snapshot));
                    signatures.insert(
                        signature_id.clone(),
                        ApiSignatureDraft {
                            id: signature_id.clone().into(),
                            tokens: tokens.into_boxed_slice(),
                        },
                    );
                    let doc = snapshot
                        .documentation
                        .get(&DocumentationOwnerId::AssociatedType(associated.requirement.clone()));
                    relationships.push(api_relationship(
                        symbol_id.clone(),
                        format!("{symbol_id}#{anchor}"),
                        PortableApiRelationshipKind::Requires,
                        symbol_entity.clone(),
                        entity.clone(),
                    ));
                    total_eligible += 1;
                    members.push(api_member(
                        entity,
                        Some(symbol_entity.clone()),
                        anchor,
                        name,
                        PortableApiMemberKindV1::AssociatedType,
                        None,
                        None,
                        None,
                        Some(signature_id.into()),
                        PortableApiMemberFlagsV1::default(),
                        doc.and_then(|doc| doc.summary.clone()),
                        doc.map(|doc| doc.body_markdown.clone()),
                    ));
                }
            }

            for (type_member_id, product) in snapshot.type_member_declarations.iter().filter(|(id, _)| id.owner == *decl_id) {
                let entity = PortableApiEntityRefV1::TypeMember(telos_type_meta::identity::StableTypeMemberRef {
                    owner: crate::metadata::stable_identity::to_stable_declaration_with_context(decl_id, identity_context),
                    selector: type_member_id.selector.name().into(),
                });
                let anchor = format!("{}:type-member", type_member_id.selector.name());
                let signature_id = format!("{symbol_id}#{anchor}");
                let tokens = format_type_member_signature(type_member_id, &product.signature, entity.clone(), &snapshot.store, identity_context, snapshot);
                signatures.insert(
                    signature_id.clone(),
                    ApiSignatureDraft {
                        id: signature_id.clone().into(),
                        tokens: tokens.into_boxed_slice(),
                    },
                );
                let doc = snapshot.documentation.get(&DocumentationOwnerId::TypeMember(type_member_id.clone()));
                total_eligible += 1;
                members.push(api_member(
                    entity,
                    Some(symbol_entity.clone()),
                    anchor,
                    type_member_id.selector.name().to_owned(),
                    PortableApiMemberKindV1::TypeMember,
                    None,
                    None,
                    None,
                    Some(signature_id.into()),
                    PortableApiMemberFlagsV1::default(),
                    doc.and_then(|doc| doc.summary.clone()),
                    doc.map(|doc| doc.body_markdown.clone()),
                ));
            }

            for (domain, catalog) in snapshot.static_case_catalogs.iter().filter(|(domain, _)| match domain {
                crate::identity::StaticDomainDeclarationId::Nominal(owner) => owner == decl_id,
                crate::identity::StaticDomainDeclarationId::Associated(associated) => &associated.owner == decl_id,
            }) {
                let stable_domain = stable_static_domain_declaration(domain, identity_context);
                for case in catalog.cases.iter() {
                    let entity = PortableApiEntityRefV1::StaticCase {
                        domain: stable_domain.clone(),
                        selector: case.id.selector.encode().into(),
                    };
                    let member_name = match &case.id.selector.base {
                        telos_common::selector::SelectorBase::Named(name) => name.to_string(),
                        telos_common::selector::SelectorBase::Subscript => "[]".to_owned(),
                    };
                    let anchor = format!("{}:static-case", case.id.selector.encode());
                    let signature_id = format!("{symbol_id}#{anchor}");
                    let tokens = vec![
                        signature_token(ApiTokenKind::Keyword, "case", None),
                        signature_token(ApiTokenKind::Text, " ", None),
                        signature_token(ApiTokenKind::Identifier, member_name.as_str(), Some(entity.clone())),
                    ];
                    signatures.insert(
                        signature_id.clone(),
                        ApiSignatureDraft {
                            id: signature_id.clone().into(),
                            tokens: tokens.into_boxed_slice(),
                        },
                    );
                    let doc = snapshot.documentation.get(&DocumentationOwnerId::StaticCase(case.id.clone()));
                    total_eligible += 1;
                    members.push(api_member(
                        entity,
                        Some(symbol_entity.clone()),
                        anchor,
                        member_name,
                        PortableApiMemberKindV1::StaticCase,
                        None,
                        None,
                        None,
                        Some(signature_id.into()),
                        PortableApiMemberFlagsV1::default(),
                        doc.and_then(|doc| doc.summary.clone()),
                        doc.map(|doc| doc.body_markdown.clone()),
                    ));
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
                        telos_common::selector::SelectorBase::Named(name) => name.clone(),
                        telos_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    let anchor = format!("{}:instance", selector.encode());
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let callable_id = surface.instance.callables_by_selector.get(selector).cloned();
                    let (implementation, is_primitive) = callable_id
                        .as_ref()
                        .map(|callable| callable_source_modifiers(snapshot, callable, sig.kind == crate::dispatch::CallableSemanticKind::Native))
                        .unwrap_or((
                            if sig.kind == crate::dispatch::CallableSemanticKind::Native {
                                ImplementationKind::Native
                            } else {
                                ImplementationKind::Telos
                            },
                            false,
                        ));
                    let member_tokens = format_callable_signature(
                        &member_name,
                        sig,
                        DispatchSide::Instance,
                        implementation,
                        is_primitive,
                        callable_id.as_ref().map(|callable| {
                            PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(callable, identity_context))
                        }),
                        &snapshot.store,
                        identity_context,
                        snapshot,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        ApiSignatureDraft {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );

                    let member_doc = callable_id
                        .as_ref()
                        .and_then(|cid| snapshot.documentation.get(&DocumentationOwnerId::Callable(cid.clone())));

                    total_eligible += 1;
                    members.push(api_member(
                        PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(
                            &callable_id
                                .clone()
                                .unwrap_or_else(|| CallableId::new(CallableOwnerId::Declaration(decl_id.clone()), selector.clone(), DispatchSide::Instance)),
                            identity_context,
                        )),
                        Some(symbol_entity.clone()),
                        anchor,
                        member_name.clone(),
                        callable_member_kind(snapshot, callable_id.as_ref(), selector, &member_name),
                        Some(telos_type_meta::identity::StableDispatchSide::Instance),
                        None,
                        Some(portable_type_provenance(&DeclaredTypeFact::from_knowledge(&sig.return_type))),
                        Some(member_sig_id.into()),
                        PortableApiMemberFlagsV1 {
                            is_native: implementation == ImplementationKind::Native,
                            is_primitive,
                            ..Default::default()
                        },
                        member_doc.and_then(|d| d.summary.clone()),
                        member_doc.map(|d| d.body_markdown.clone()),
                    ));
                }

                // Class callables
                for (selector, sig) in surface.class.callable_signatures.iter() {
                    if retention == DocumentationRetentionV1::Public
                        && surface.class.callable_visibility.get(selector).copied().unwrap_or_default() != Visibility::Public
                    {
                        continue;
                    }
                    let member_name = match &selector.base {
                        telos_common::selector::SelectorBase::Named(name) => name.clone(),
                        telos_common::selector::SelectorBase::Subscript => "[]".to_string(),
                    };
                    let anchor = format!("{}:class", selector.encode());
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let callable_id = surface.class.callables_by_selector.get(selector).cloned();
                    let (implementation, is_primitive) = callable_id
                        .as_ref()
                        .map(|callable| callable_source_modifiers(snapshot, callable, sig.kind == crate::dispatch::CallableSemanticKind::Native))
                        .unwrap_or((
                            if sig.kind == crate::dispatch::CallableSemanticKind::Native {
                                ImplementationKind::Native
                            } else {
                                ImplementationKind::Telos
                            },
                            false,
                        ));
                    let member_tokens = format_callable_signature(
                        &member_name,
                        sig,
                        DispatchSide::Class,
                        implementation,
                        is_primitive,
                        callable_id.as_ref().map(|callable| {
                            PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(callable, identity_context))
                        }),
                        &snapshot.store,
                        identity_context,
                        snapshot,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        ApiSignatureDraft {
                            id: member_sig_id.clone().into(),
                            tokens: member_tokens.into_boxed_slice(),
                        },
                    );

                    let member_doc = callable_id
                        .as_ref()
                        .and_then(|cid| snapshot.documentation.get(&DocumentationOwnerId::Callable(cid.clone())));

                    total_eligible += 1;
                    members.push(api_member(
                        PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(
                            &callable_id
                                .clone()
                                .unwrap_or_else(|| CallableId::new(CallableOwnerId::Declaration(decl_id.clone()), selector.clone(), DispatchSide::Class)),
                            identity_context,
                        )),
                        Some(symbol_entity.clone()),
                        anchor,
                        member_name.clone(),
                        callable_member_kind(snapshot, callable_id.as_ref(), selector, &member_name),
                        Some(telos_type_meta::identity::StableDispatchSide::Class),
                        None,
                        Some(portable_type_provenance(&DeclaredTypeFact::from_knowledge(&sig.return_type))),
                        Some(member_sig_id.into()),
                        PortableApiMemberFlagsV1 {
                            is_native: implementation == ImplementationKind::Native,
                            is_primitive,
                            ..Default::default()
                        },
                        member_doc.and_then(|d| d.summary.clone()),
                        member_doc.map(|d| d.body_markdown.clone()),
                    ));
                }

                // Storage ownership, mutability, and declared type authority come
                // from the canonical field-signature table for both dispatch sides.
                for (field_id, field) in snapshot.field_signatures.iter_owner(decl_id) {
                    let side_surface = match field.side {
                        DispatchSide::Instance => &surface.instance,
                        DispatchSide::Class => &surface.class,
                    };
                    if retention == DocumentationRetentionV1::Public
                        && side_surface.field_visibility.get(field.name.as_ref()).copied().unwrap_or_default() != Visibility::Public
                    {
                        continue;
                    }
                    let entity = PortableApiEntityRefV1::Field(crate::metadata::stable_identity::to_stable_field_with_context(field_id, identity_context));
                    let suffix = if field.side == DispatchSide::Class { "class-field" } else { "field" };
                    let anchor = format!("{}:{suffix}", field.name);
                    let member_sig_id = format!("{symbol_id}#{anchor}");
                    let field_doc = snapshot.documentation.get(&DocumentationOwnerId::Field(field_id.clone()));
                    let field_tokens = format_field_signature(
                        &field.name,
                        &field.declared_type,
                        field.mutable,
                        entity.clone(),
                        &snapshot.store,
                        identity_context,
                        snapshot,
                    );
                    signatures.insert(
                        member_sig_id.clone(),
                        ApiSignatureDraft {
                            id: member_sig_id.clone().into(),
                            tokens: field_tokens.into_boxed_slice(),
                        },
                    );
                    total_eligible += 1;
                    members.push(api_member(
                        entity,
                        Some(symbol_entity.clone()),
                        anchor,
                        field.name.to_string(),
                        if field.side == DispatchSide::Class {
                            PortableApiMemberKindV1::ClassField
                        } else {
                            PortableApiMemberKindV1::InstanceField
                        },
                        Some(crate::metadata::stable_identity::to_stable_dispatch_side(field.side)),
                        Some(if field.mutable {
                            PortableApiMutabilityV1::Mutable
                        } else {
                            PortableApiMutabilityV1::Immutable
                        }),
                        Some(portable_type_provenance(&field.declared_type)),
                        Some(member_sig_id.into()),
                        PortableApiMemberFlagsV1::default(),
                        field_doc.and_then(|d| d.summary.clone()),
                        field_doc.map(|d| d.body_markdown.clone()),
                    ));
                }

                for (side, side_surface) in [(DispatchSide::Instance, &surface.instance), (DispatchSide::Class, &surface.class)] {
                    let owners = snapshot.dispatch.dispatch_owners(snapshot.hierarchy.as_ref(), decl_id, side);
                    for selector in side_surface.callable_signatures.keys() {
                        if retention == DocumentationRetentionV1::Public
                            && side_surface.callable_visibility.get(selector).copied().unwrap_or_default() != Visibility::Public
                        {
                            continue;
                        }
                        let Some(callable) = side_surface.callables_by_selector.get(selector) else {
                            continue;
                        };
                        if callable.try_declaration_owner() != Some(decl_id) || source_index.callable_source(callable).is_none() {
                            continue;
                        }
                        let Some(ancestor) = owners.iter().skip(1).find(|owner| {
                            snapshot
                                .surfaces
                                .get(&owner.declaration)
                                .is_some_and(|ancestor_surface| ancestor_surface.get_callable(owner.side, selector).is_some())
                        }) else {
                            continue;
                        };
                        let inherited = CallableId::new(CallableOwnerId::Declaration(ancestor.declaration.clone()), selector.clone(), ancestor.side);
                        let source_entity =
                            PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(callable, identity_context));
                        let target_entity =
                            PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(&inherited, identity_context));
                        let side_name = if side == DispatchSide::Class { "class" } else { "instance" };
                        let inherited_side_name = if ancestor.side == DispatchSide::Class { "class" } else { "instance" };
                        relationships.push(api_relationship(
                            format!("{symbol_id}#{}:{side_name}", selector.encode()),
                            format!("{}#{}:{inherited_side_name}", declaration_symbol_id(&ancestor.declaration), selector.encode()),
                            PortableApiRelationshipKind::Overrides,
                            source_entity,
                            target_entity,
                        ));
                    }
                }
            }

            // Variants arrive in declaration order; retain it. Other surfaces
            // may be backed by hash maps and need stable identity ordering.
            members.sort_by(|left, right| {
                left.kind.cmp(&right.kind).then_with(|| {
                    if left.kind == PortableApiMemberKindV1::Variant {
                        std::cmp::Ordering::Equal
                    } else {
                        (&left.dispatch_side, &left.anchor, &left.entity).cmp(&(&right.dispatch_side, &right.anchor, &right.entity))
                    }
                })
            });
            let shape = match kind {
                PortableApiSymbolKind::Class => {
                    let PortableApiEntityRefV1::Declaration(stable_declaration) = &symbol_entity else {
                        unreachable!("class projection has declaration identity")
                    };
                    let metaclass_entity = PortableApiEntityRefV1::Metaclass(stable_declaration.clone());
                    let metaclass_id = format!("{symbol_id}.class");
                    let metaclass_name = format!("{decl_name} class");
                    let metaclass = references.intern(metaclass_entity.clone(), &metaclass_name, Some(&metaclass_id))?;
                    let effective_superclass = superclass_declaration
                        .map(|superclass| {
                            let target = PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                                superclass,
                                identity_context,
                            ));
                            references.intern(
                                target,
                                superclass.name.as_ref(),
                                Some(superclass_name.as_deref().unwrap_or(superclass.name.as_ref())),
                            )
                        })
                        .transpose()?;
                    let any_root = *decl_id == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any);
                    if effective_superclass.is_none() && !any_root {
                        return Err(ApiSurfaceError::MissingEffectiveSuperclass {
                            declaration: symbol_id.clone().into(),
                        });
                    }

                    let meta_superclass_entity = if any_root {
                        let class = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Class);
                        PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(&class, identity_context))
                    } else {
                        PortableApiEntityRefV1::Metaclass(crate::metadata::stable_identity::to_stable_declaration_with_context(
                            superclass_declaration.expect("non-root classes have a semantic superclass"),
                            identity_context,
                        ))
                    };
                    let meta_superclass_id = if any_root {
                        declaration_symbol_id(&crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Class))
                    } else {
                        format!(
                            "{}.class",
                            declaration_symbol_id(superclass_declaration.expect("non-root classes have a semantic superclass"))
                        )
                    };
                    let meta_superclass_name = if any_root {
                        "Class".to_owned()
                    } else {
                        format!("{} class", superclass_declaration.expect("non-root classes have a semantic superclass").name)
                    };
                    let instance_class = references.intern(symbol_entity.clone(), decl_name, Some(&symbol_id))?;
                    let meta_superclass = references.intern(meta_superclass_entity.clone(), &meta_superclass_name, Some(&meta_superclass_id))?;

                    let metaclass_of = PortableApiEntityRefV1::Metaclass(stable_declaration.clone());
                    relationships.push(api_relationship(
                        symbol_id.clone(),
                        metaclass_id.clone(),
                        PortableApiRelationshipKind::MetaclassOf,
                        symbol_entity.clone(),
                        metaclass_of.clone(),
                    ));
                    let universal_metaclass = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Metaclass);
                    relationships.push(api_relationship(
                        metaclass_id.clone(),
                        declaration_symbol_id(&universal_metaclass),
                        PortableApiRelationshipKind::InstanceOf,
                        metaclass_of.clone(),
                        PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                            &universal_metaclass,
                            identity_context,
                        )),
                    ));
                    relationships.push(api_relationship(
                        metaclass_id.clone(),
                        meta_superclass_id.clone(),
                        PortableApiRelationshipKind::Inherits,
                        metaclass_of.clone(),
                        meta_superclass_entity.clone(),
                    ));
                    relationships.push(api_relationship(
                        metaclass_id.clone(),
                        meta_superclass_id,
                        PortableApiRelationshipKind::Subtypes,
                        metaclass_of.clone(),
                        meta_superclass_entity,
                    ));
                    total_eligible += 1;
                    symbols.push(PortableApiSymbol {
                        entity: metaclass_of,
                        id: metaclass_id.into(),
                        module: module_path_boxed.clone(),
                        name: metaclass_name.into(),
                        kind: PortableApiSymbolKind::Metaclass,
                        visibility,
                        documented: false,
                        signature_id: None,
                        summary: None,
                        body_markdown: None,
                        shape: PortableApiDeclarationShapeV1::Metaclass {
                            instance_class,
                            effective_superclass: meta_superclass,
                        },
                        members: Box::new([]),
                    });
                    let superclass_origin = if any_root {
                        PortableApiSuperclassOriginV1::Root
                    } else if source_class_has_explicit_superclass(snapshot, decl_id) == Some(false) {
                        PortableApiSuperclassOriginV1::ImplicitObject
                    } else {
                        PortableApiSuperclassOriginV1::Explicit
                    };
                    PortableApiDeclarationShapeV1::Class {
                        effective_superclass,
                        superclass_origin,
                        metaclass,
                    }
                }
                PortableApiSymbolKind::Trait => {
                    let refines = snapshot
                        .trait_headers
                        .get(decl_id)
                        .and_then(|header| header.generic_signature.as_ref())
                        .into_iter()
                        .flat_map(|generics| generics.constraints.iter())
                        .filter_map(|constraint| match constraint {
                            GenericConstraint::Conforms {
                                subject: TypeTerm::SelfType(_),
                                trait_ref,
                            } => Some(trait_ref),
                            _ => None,
                        })
                        .map(|trait_ref| {
                            let target = PortableApiEntityRefV1::Declaration(crate::metadata::stable_identity::to_stable_declaration_with_context(
                                &trait_ref.declaration,
                                identity_context,
                            ));
                            let target_id = declaration_symbol_id(&trait_ref.declaration);
                            let index = references.intern(target.clone(), trait_ref.declaration.name.as_ref(), Some(&target_id))?;
                            relationships.push(api_relationship(
                                symbol_id.clone(),
                                target_id,
                                PortableApiRelationshipKind::Refines,
                                symbol_entity.clone(),
                                target,
                            ));
                            Ok::<u32, ApiSurfaceError>(index)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    PortableApiDeclarationShapeV1::Trait {
                        refines: refines.into_boxed_slice(),
                    }
                }
                PortableApiSymbolKind::Data
                    if snapshot.enum_semantics.enum_info(decl_id).is_some() || source_kind == crate::source_index::SourceDeclarationKind::TypeData =>
                {
                    PortableApiDeclarationShapeV1::DataSum
                }
                PortableApiSymbolKind::Data => PortableApiDeclarationShapeV1::DataProduct,
                PortableApiSymbolKind::TypeAlias => PortableApiDeclarationShapeV1::TypeAlias,
                PortableApiSymbolKind::Constant => PortableApiDeclarationShapeV1::Constant,
                PortableApiSymbolKind::Function => PortableApiDeclarationShapeV1::Function,
                PortableApiSymbolKind::Module | PortableApiSymbolKind::Metaclass => {
                    unreachable!("declaration source classification excludes module/meta symbols")
                }
            };

            for member in &members {
                relationships.push(api_relationship(
                    symbol_id.clone(),
                    format!("{symbol_id}#{}", member.anchor),
                    PortableApiRelationshipKind::Contains,
                    symbol_entity.clone(),
                    member.entity.clone(),
                ));
            }
            if !module_id_str.is_empty() || module_doc.is_some() {
                relationships.push(api_relationship(
                    if module_id_str.is_empty() { "root".to_owned() } else { module_id_str.clone() },
                    symbol_id.clone(),
                    PortableApiRelationshipKind::Contains,
                    PortableApiEntityRefV1::Module(crate::metadata::stable_identity::to_stable_module_with_context(module_id, identity_context)),
                    symbol_entity.clone(),
                ));
            }
            symbols.push(PortableApiSymbol {
                entity: symbol_entity,
                id: symbol_id.into(),
                module: module_path_boxed.clone(),
                name: decl_name.into(),
                kind,
                visibility,
                documented: decl_doc.is_some(),
                signature_id: Some(sig_id.into()),
                summary: decl_doc.and_then(|d| d.summary.clone()),
                body_markdown: decl_doc.map(|d| d.body_markdown.clone()),
                shape,
                members: members.into_boxed_slice(),
            });
        }

        for binding in source_module
            .structure
            .bindings
            .values()
            .filter(|binding| binding.kind == crate::source_index::SourceBindingKind::TopLevelConst)
        {
            if retention == DocumentationRetentionV1::Public && !is_exported(module_id, &binding.name) {
                continue;
            }
            let entity = PortableApiEntityRefV1::ModuleBinding {
                module: crate::metadata::stable_identity::to_stable_module_with_context(module_id, identity_context),
                name: binding.name.clone(),
            };
            let symbol_id = if module_id_str.is_empty() {
                binding.name.to_string()
            } else {
                format!("{module_id_str}.{}", binding.name)
            };
            let signature_id = format!("sig:{symbol_id}");
            let mut tokens = vec![
                signature_token(ApiTokenKind::Keyword, "const", None),
                signature_token(ApiTokenKind::Text, " ", None),
                signature_token(ApiTokenKind::Identifier, binding.name.as_ref(), Some(entity.clone())),
            ];
            let constant_id = crate::static_constant::StaticConstantId::new(module_id.clone(), binding.name.clone());
            if let Some(ty) = snapshot.static_constants.get(&constant_id).and_then(|product| {
                product
                    .checked
                    .as_ref()
                    .and_then(|checked| checked.result_type)
                    .or_else(|| product.authority.as_ref().and_then(|authority| authority.result_type))
            }) {
                tokens.push(signature_token(ApiTokenKind::Punctuation, ": ", None));
                tokens.extend(type_signature_tokens(ty, &snapshot.store, identity_context, Some(snapshot)));
            }
            signatures.insert(
                signature_id.clone(),
                ApiSignatureDraft {
                    id: signature_id.clone().into(),
                    tokens: tokens.into_boxed_slice(),
                },
            );
            let symbol = telos_modules::linker::SymbolId {
                module: module_id.clone(),
                name: binding.name.clone(),
            };
            let doc = snapshot.documentation.get(&DocumentationOwnerId::ModuleBinding(symbol));
            let is_public = is_exported(module_id, &binding.name);
            total_eligible += 1;
            if !module_id_str.is_empty() || module_doc.is_some() {
                relationships.push(api_relationship(
                    if module_id_str.is_empty() { "root".to_owned() } else { module_id_str.clone() },
                    symbol_id.clone(),
                    PortableApiRelationshipKind::Contains,
                    PortableApiEntityRefV1::Module(crate::metadata::stable_identity::to_stable_module_with_context(module_id, identity_context)),
                    entity.clone(),
                ));
            }
            symbols.push(PortableApiSymbol {
                entity,
                id: symbol_id.into(),
                module: module_path_boxed.clone(),
                name: binding.name.clone(),
                kind: PortableApiSymbolKind::Constant,
                visibility: if is_public {
                    PortableApiVisibility::Public
                } else {
                    PortableApiVisibility::Internal
                },
                documented: doc.is_some(),
                signature_id: Some(signature_id.into()),
                summary: doc.and_then(|doc| doc.summary.clone()),
                body_markdown: doc.map(|doc| doc.body_markdown.clone()),
                shape: PortableApiDeclarationShapeV1::Constant,
                members: Box::new([]),
            });
        }

        if let Some(function_table) = snapshot.module_function_tables.get(module_id) {
            for (selector, route) in function_table.iter() {
                let Some(callable_id) = route.callable() else {
                    continue;
                };
                let name = match &selector.base {
                    telos_common::selector::SelectorBase::Named(name) => name.clone(),
                    telos_common::selector::SelectorBase::Subscript => "[]".to_owned(),
                };
                let is_public = is_exported(module_id, &name);
                if retention == DocumentationRetentionV1::Public && !is_public {
                    continue;
                }
                let entity = PortableApiEntityRefV1::Callable(crate::metadata::stable_identity::to_stable_callable_with_context(callable_id, identity_context));
                let symbol_id = if module_id_str.is_empty() {
                    format!("fn:{}", selector.encode())
                } else {
                    format!("{module_id_str}.fn:{}", selector.encode())
                };
                let signature_id = format!("sig:{symbol_id}");
                let tokens = if let Some(sig) = snapshot.callable_signatures().get(callable_id) {
                    format_canonical_callable_signature(&name, sig, Some(entity.clone()), &snapshot.store, identity_context, snapshot)
                } else {
                    vec![
                        signature_token(ApiTokenKind::Keyword, "fn", None),
                        signature_token(ApiTokenKind::Text, " ", None),
                        signature_token(ApiTokenKind::Identifier, name.as_str(), Some(entity.clone())),
                    ]
                };
                signatures.insert(
                    signature_id.clone(),
                    ApiSignatureDraft {
                        id: signature_id.clone().into(),
                        tokens: tokens.into_boxed_slice(),
                    },
                );
                let doc = snapshot.documentation.get(&DocumentationOwnerId::Callable(callable_id.clone()));
                total_eligible += 1;
                if !module_id_str.is_empty() || module_doc.is_some() {
                    relationships.push(api_relationship(
                        if module_id_str.is_empty() { "root".to_owned() } else { module_id_str.clone() },
                        symbol_id.clone(),
                        PortableApiRelationshipKind::Contains,
                        PortableApiEntityRefV1::Module(crate::metadata::stable_identity::to_stable_module_with_context(module_id, identity_context)),
                        entity.clone(),
                    ));
                }
                symbols.push(PortableApiSymbol {
                    entity,
                    id: symbol_id.into(),
                    module: module_path_boxed.clone(),
                    name: name.into(),
                    kind: PortableApiSymbolKind::Function,
                    visibility: if is_public {
                        PortableApiVisibility::Public
                    } else {
                        PortableApiVisibility::Internal
                    },
                    documented: doc.is_some(),
                    signature_id: Some(signature_id.into()),
                    summary: doc.and_then(|doc| doc.summary.clone()),
                    body_markdown: doc.map(|doc| doc.body_markdown.clone()),
                    shape: PortableApiDeclarationShapeV1::Function,
                    members: Box::new([]),
                });
            }
        }
    }

    let any_entity = PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Any);
    let never_entity = PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Never);
    for foundation in [PortableApiFoundationV1::Any, PortableApiFoundationV1::Never, PortableApiFoundationV1::Dynamic] {
        let entity = PortableApiEntityRefV1::Foundation(foundation);
        let name = foundation_name(foundation);
        references.intern(entity, name, Some(name))?;
    }
    relationships.push(api_relationship(
        foundation_name(PortableApiFoundationV1::Never),
        foundation_name(PortableApiFoundationV1::Any),
        PortableApiRelationshipKind::Subtypes,
        never_entity.clone(),
        any_entity.clone(),
    ));
    for symbol in symbols.iter().filter(|symbol| {
        matches!(
            symbol.kind,
            PortableApiSymbolKind::Class | PortableApiSymbolKind::Metaclass | PortableApiSymbolKind::Data
        )
    }) {
        relationships.push(api_relationship(
            foundation_name(PortableApiFoundationV1::Never),
            symbol.id.clone(),
            PortableApiRelationshipKind::Subtypes,
            never_entity.clone(),
            symbol.entity.clone(),
        ));
        relationships.push(api_relationship(
            symbol.id.clone(),
            foundation_name(PortableApiFoundationV1::Any),
            PortableApiRelationshipKind::Subtypes,
            symbol.entity.clone(),
            any_entity.clone(),
        ));
    }

    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    relationships.sort_by(|a, b| (&a.source_entity, &a.target_entity, a.kind as u8).cmp(&(&b.source_entity, &b.target_entity, b.kind as u8)));
    relationships.dedup();

    let mut signatures = signatures
        .into_values()
        .map(|signature| finalize_signature(signature, &mut references))
        .collect::<Result<Vec<_>, _>>()?;
    let (reference_records, reference_remap) = references.finish();
    let remap = |index: &mut u32| {
        *index = reference_remap[*index as usize];
    };
    for symbol in &mut symbols {
        match &mut symbol.shape {
            PortableApiDeclarationShapeV1::Class {
                effective_superclass,
                metaclass,
                ..
            } => {
                if let Some(index) = effective_superclass {
                    remap(index);
                }
                remap(metaclass);
            }
            PortableApiDeclarationShapeV1::Metaclass {
                instance_class,
                effective_superclass,
            } => {
                remap(instance_class);
                remap(effective_superclass);
            }
            PortableApiDeclarationShapeV1::Trait { refines } => refines.iter_mut().for_each(&remap),
            _ => {}
        }
    }
    for signature in &mut signatures {
        for element in signature.elements.iter_mut() {
            if let PortableApiSignatureElementV1::Atom { reference: Some(index), .. } = element {
                remap(index);
            }
        }
    }
    Ok(ApiSurfaceProjection {
        symbols,
        signatures,
        references: reference_records,
        relationships,
        total_eligible,
    })
}

fn portable_unknown_reason(reason: &crate::types::evidence::UnknownReason) -> telos_compiler_artifact::presentation::SignatureUnknownReasonV1 {
    use crate::types::evidence::UnknownReason as U;
    use telos_compiler_artifact::presentation::SignatureUnknownReasonV1 as P;
    match reason {
        U::NoTypeEvidence => P::NoTypeEvidence,
        U::MissingInitializer => P::MissingInitializer,
        U::UnannotatedDeclaration => P::UnannotatedDeclaration,
        U::UnresolvedName(name) => P::UnresolvedName { name: name.to_string() },
        U::DynamicMessageSend => P::DynamicMessageSend,
        U::OpaqueNative => P::OpaqueNative,
        U::RecursiveFixpoint => P::RecursiveFixpoint,
        U::UncheckedExpression => P::UncheckedExpression,
        U::SyntaxError => P::SyntaxError,
        U::UnderconstrainedTypeVariable => P::UnderconstrainedTypeVariable,
        U::InferenceConflict => P::InferenceConflict,
        U::InferenceAmbiguous => P::InferenceAmbiguous,
        U::InferenceBlocked => P::InferenceBlocked,
        U::InferenceCancelled => P::InferenceCancelled,
        U::InferenceBudgetExceeded => P::InferenceBudgetExceeded,
        U::SuppressedByInvalidCause => P::SuppressedByInvalidCause,
        U::ExistentialEscape => P::ExistentialEscape,
    }
}

fn portable_dynamic_reason(reason: &crate::types::evidence::DynamicReason) -> telos_compiler_artifact::presentation::SignatureDynamicReasonV1 {
    use crate::types::evidence::DynamicReason as D;
    use telos_compiler_artifact::presentation::SignatureDynamicReasonV1 as P;
    match reason {
        D::ExplicitEscape => P::ExplicitEscape,
        D::DynamicRestPack => P::DynamicRestPack,
        D::RuntimeReflection => P::RuntimeReflection,
    }
}

fn portable_declared_fact(fact: &DeclaredTypeFact, identity: &StableIdentityContext<'_>) -> telos_compiler_artifact::presentation::SignatureFactKnowledgeV1 {
    use crate::declaration_type::DeclaredTypeBasis as B;
    use crate::types::parameter::SelfRole;
    use telos_compiler_artifact::presentation::{SignatureDeclaredBasisV1 as P, SignatureFactKnowledgeV1, SignatureTypeStateV1 as S};
    use telos_compiler_artifact::semantic::type_store::{SelfRoleV1, SelfTypeV1};
    let basis = match fact.basis {
        B::Unspecified => P::Unspecified,
        B::SourceAnnotation => P::SourceAnnotation,
        B::NativeSignature => P::NativeSignature,
        B::DeclarationSemantics => P::DeclarationSemantics,
        B::ConstructorSemantics => P::ConstructorSemantics,
        B::InitializerInference => P::InitializerInference,
        B::BodyInference => P::BodyInference,
        B::ContextualTyping => P::ContextualTyping,
        B::PatternDecomposition => P::PatternDecomposition,
    };
    let state = match &fact.state {
        DeclaredTypeState::Known(TypeTerm::Canonical(_)) => S::Canonical,
        DeclaredTypeState::Known(TypeTerm::Infer(_)) => S::Inference,
        DeclaredTypeState::Known(TypeTerm::SelfType(term)) => S::SelfType {
            value: SelfTypeV1 {
                owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&term.owner, identity),
                side: crate::metadata::stable_identity::to_stable_dispatch_side(term.side),
                role: match term.role {
                    SelfRole::InstanceType => SelfRoleV1::InstanceType,
                    SelfRole::ReceiverValue => SelfRoleV1::ReceiverValue,
                },
            },
        },
        DeclaredTypeState::Unknown(reason) => S::Unknown {
            reason: portable_unknown_reason(reason),
        },
        DeclaredTypeState::Dynamic(reason) => S::Dynamic {
            reason: portable_dynamic_reason(reason),
        },
    };
    SignatureFactKnowledgeV1::Declared { state, basis }
}

fn portable_inferred_fact(fact: &TypeKnowledge) -> telos_compiler_artifact::presentation::SignatureFactKnowledgeV1 {
    use crate::types::evidence::{EvidenceOrigin as O, EvidenceStatus};
    use telos_compiler_artifact::presentation::{
        SignatureEvidenceOriginV1 as P, SignatureEvidenceStatusV1, SignatureFactKnowledgeV1, SignatureTypeStateV1 as S,
    };
    let (state, status, origin) = match fact {
        TypeKnowledge::Known(evidence) => (
            S::Canonical,
            Some(match evidence.status() {
                EvidenceStatus::Established => SignatureEvidenceStatusV1::Established,
                EvidenceStatus::Assumed => SignatureEvidenceStatusV1::Assumed,
            }),
            Some(match evidence.origin() {
                O::Syntax => P::Syntax,
                O::DeclarationSemantics => P::DeclarationSemantics,
                O::ConstructorSemantics => P::ConstructorSemantics,
                O::CallableSignature => P::CallableSignature,
                O::NativeSignature => P::NativeSignature,
                O::DeveloperAnnotation => P::DeveloperAnnotation,
                O::GenericInference => P::GenericInference,
                O::Flow => P::Flow,
                O::FieldLifecycle => P::FieldLifecycle,
                O::ContextualDerivation => P::ContextualDerivation,
                O::PatternDecomposition => P::PatternDecomposition,
            }),
        ),
        TypeKnowledge::Unknown(reason) => (
            S::Unknown {
                reason: portable_unknown_reason(reason),
            },
            None,
            None,
        ),
        TypeKnowledge::Dynamic(reason) => (
            S::Dynamic {
                reason: portable_dynamic_reason(reason),
            },
            None,
            None,
        ),
    };
    SignatureFactKnowledgeV1::Inferred { state, status, origin }
}

/// Presentation-owned signature graph and semantic facts.
pub struct ApiSignatureTypeProjection {
    pub graph: Option<telos_compiler_artifact::semantic::type_store::TypeGraphV1>,
    pub roots: Vec<telos_compiler_artifact::presentation::SignatureTypeRootV1>,
    pub facts: Vec<telos_compiler_artifact::presentation::SignatureTypeFactV1>,
    pub parameters: Vec<telos_compiler_artifact::presentation::SignatureParameterV1>,
    pub constraints: Vec<telos_compiler_artifact::presentation::SignatureConstraintV1>,
}

/// Projects selected signature roots into a graph separate from compiler products.
/// Roots use retained stable API identities and section-local graph references.
pub fn build_api_declaration_type_graph(
    snapshot: &SemanticSnapshot,
    modules: &[ModuleId],
    symbols: &[PortableApiSymbol],
    identity_context: &StableIdentityContext<'_>,
    limits: &telos_compiler_artifact::limits::ValidationLimits,
) -> Result<ApiSignatureTypeProjection, telos_compiler_artifact::ArtifactError> {
    use crate::types::id::TypeParameterId;
    use crate::types::store::artifact::TypeExportContext;
    use std::collections::BTreeSet;
    use telos_compiler_artifact::presentation::{
        SignatureConstraintKindV1, SignatureConstraintTermV1, SignatureConstraintV1, SignatureGraphRefV1, SignatureParameterContractV1, SignatureParameterV1,
        SignatureRestModeV1, SignatureRootRoleV1, SignatureTypeFactV1, SignatureTypeRootV1,
    };
    use telos_compiler_artifact::semantic::type_store::{CanonicalRootFamilyTag, CanonicalTypeRootKey, StableOwnerRef};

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
        use telos_ast::ast::RestMode;
        for parameter in signature.parameters.iter() {
            let ordinal = parameter.index();
            let rest = match parameter.rest {
                RestMode::None => SignatureRestModeV1::None,
                RestMode::Positional => SignatureRestModeV1::Positional,
                RestMode::Labeled => SignatureRestModeV1::Labeled,
                RestMode::Complete => SignatureRestModeV1::Complete,
            };
            let contract = match &parameter.contract {
                ParameterContract::Fixed(fact) => {
                    facts.push(SignatureTypeFactV1 {
                        owner: owner.clone(),
                        role: SignatureRootRoleV1::ParameterContract,
                        ordinal,
                        knowledge: portable_declared_fact(fact, identity),
                    });
                    if let Some(ty) = fact.canonical_type() {
                        roots.push((
                            owner.clone(),
                            key_owner.clone(),
                            SignatureRootRoleV1::ParameterContract,
                            ordinal,
                            Root::Type(ty),
                        ));
                    }
                    SignatureParameterContractV1::Fixed
                }
                ParameterContract::Rest {
                    contract: RestValueContract::Unconstrained,
                    ..
                } => SignatureParameterContractV1::Unconstrained,
                ParameterContract::Rest {
                    contract: RestValueContract::Element(fact),
                    ..
                } => {
                    facts.push(SignatureTypeFactV1 {
                        owner: owner.clone(),
                        role: SignatureRootRoleV1::ParameterContract,
                        ordinal,
                        knowledge: portable_declared_fact(fact, identity),
                    });
                    if let Some(ty) = fact.canonical_type() {
                        roots.push((
                            owner.clone(),
                            key_owner.clone(),
                            SignatureRootRoleV1::ParameterContract,
                            ordinal,
                            Root::Type(ty),
                        ));
                    }
                    SignatureParameterContractV1::Element
                }
                ParameterContract::Rest {
                    contract: RestValueContract::Lane(ty),
                    ..
                } => {
                    roots.push((
                        owner.clone(),
                        key_owner.clone(),
                        SignatureRootRoleV1::ParameterContract,
                        ordinal,
                        Root::Type(*ty),
                    ));
                    SignatureParameterContractV1::Lane
                }
                ParameterContract::Rest {
                    contract: RestValueContract::Invalid(reason),
                    ..
                } => SignatureParameterContractV1::Invalid {
                    reason: portable_unknown_reason(reason),
                },
            };
            parameters.push(SignatureParameterV1 {
                owner: owner.clone(),
                ordinal,
                local_name: parameter.local_name.to_string(),
                external_label: parameter.external_label.as_ref().map(|label| label.to_string()),
                rest,
                contract,
            });
            facts.push(SignatureTypeFactV1 {
                owner: owner.clone(),
                role: SignatureRootRoleV1::ParameterDeclared,
                ordinal,
                knowledge: portable_declared_fact(&parameter.declared_type, identity),
            });
        }
        facts.push(SignatureTypeFactV1 {
            owner: owner.clone(),
            role: SignatureRootRoleV1::ReturnDeclared,
            ordinal: 0,
            knowledge: portable_declared_fact(&signature.declared_return, identity),
        });
        if let Some(inferred) = &signature.inferred_return {
            facts.push(SignatureTypeFactV1 {
                owner: owner.clone(),
                role: SignatureRootRoleV1::ReturnResolved,
                ordinal: 0,
                knowledge: portable_inferred_fact(inferred),
            });
        }
    }
    fn append_constraints(
        generics: &GenericSignature,
        owner: &PortableApiEntityRefV1,
        key_owner: &StableOwnerRef,
        identity: &StableIdentityContext<'_>,
        snapshot: &SemanticSnapshot,
        roots: &mut Vec<(PortableApiEntityRefV1, StableOwnerRef, SignatureRootRoleV1, u32, Root)>,
        constraints: &mut Vec<SignatureConstraintV1>,
    ) -> Result<(), telos_compiler_artifact::ArtifactError> {
        use telos_compiler_artifact::semantic::type_store::{SelfRoleV1, SelfTypeV1};
        let mut next_root = 0u32;
        let normalized = canonical_presentation_constraints(generics, &snapshot.store, identity, Some(snapshot));
        for (index, constraint) in normalized.iter().enumerate() {
            let mut term = |value: &TypeTerm| -> Result<SignatureConstraintTermV1, telos_compiler_artifact::ArtifactError> {
                match value {
                    TypeTerm::Canonical(ty) => {
                        let ordinal = next_root;
                        next_root = next_root.checked_add(1).ok_or_else(|| {
                            telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("constraint operand ordinal overflow".into())
                        })?;
                        roots.push((owner.clone(), key_owner.clone(), SignatureRootRoleV1::Constraint, ordinal, Root::Type(*ty)));
                        Ok(SignatureConstraintTermV1::TypeRoot { ordinal })
                    }
                    TypeTerm::SelfType(value) => Ok(SignatureConstraintTermV1::SelfType {
                        value: SelfTypeV1 {
                            owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&value.owner, identity),
                            side: crate::metadata::stable_identity::to_stable_dispatch_side(value.side),
                            role: match value.role {
                                crate::types::parameter::SelfRole::InstanceType => SelfRoleV1::InstanceType,
                                crate::types::parameter::SelfRole::ReceiverValue => SelfRoleV1::ReceiverValue,
                            },
                        },
                    }),
                    TypeTerm::Infer(_) => Ok(SignatureConstraintTermV1::Inference),
                }
            };
            let kind = match constraint {
                GenericConstraint::Subtype { lower, upper } => SignatureConstraintKindV1::Subtype {
                    lower: term(lower)?,
                    upper: term(upper)?,
                },
                GenericConstraint::Equivalent { left, right } => SignatureConstraintKindV1::Equivalent {
                    left: term(left)?,
                    right: term(right)?,
                },
                GenericConstraint::Conforms { subject, trait_ref } => {
                    let subject = term(subject)?;
                    let mut arguments = Vec::with_capacity(trait_ref.arguments.len());
                    for &argument in trait_ref.arguments.iter() {
                        let SignatureConstraintTermV1::TypeRoot { ordinal } = term(&TypeTerm::Canonical(argument))? else {
                            unreachable!("canonical argument")
                        };
                        arguments.push(ordinal);
                    }
                    SignatureConstraintKindV1::Conforms {
                        subject,
                        trait_owner: crate::metadata::stable_identity::to_stable_declaration_with_context(&trait_ref.declaration, identity),
                        arguments,
                    }
                }
            };
            constraints.push(SignatureConstraintV1 {
                owner: owner.clone(),
                ordinal: u32::try_from(index)
                    .map_err(|_| telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("constraint ordinal overflow".into()))?,
                kind,
            });
        }
        Ok(())
    }
    let retained = symbols
        .iter()
        .flat_map(|symbol| std::iter::once(&symbol.entity).chain(symbol.members.iter().map(|member| &member.entity)))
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
            let stable = crate::metadata::stable_identity::to_stable_declaration_with_context(declaration, identity_context);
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
                .or_else(|| snapshot.trait_headers.get(declaration).and_then(|header| header.generic_signature.as_ref()))
                .or_else(|| snapshot.enum_semantics.enum_info(declaration).and_then(|info| info.generic_signature.as_ref()))
                .or_else(|| snapshot.data_semantics.get(declaration).and_then(|info| info.generic_signature.as_ref()));
            if let Some(generics) = generics {
                append_constraints(
                    generics,
                    &owner,
                    &StableOwnerRef::Declaration(stable.clone()),
                    identity_context,
                    snapshot,
                    &mut roots,
                    &mut constraints,
                )?;
                for (index, &parameter) in generics.parameters.iter().enumerate() {
                    let ordinal = u32::try_from(index)
                        .map_err(|_| telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("generic parameter ordinal overflow".into()))?;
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
                    if !requirement.origin.is_declared() {
                        continue;
                    }
                    let callable = crate::metadata::stable_identity::to_stable_callable_with_context(&requirement.callable, identity_context);
                    let member = PortableApiEntityRefV1::Callable(callable.clone());
                    if !retained.contains(&member) {
                        continue;
                    }
                    let key_owner = StableOwnerRef::Callable(callable);
                    append_callable_facts(
                        &requirement.signature,
                        &member,
                        &key_owner,
                        identity_context,
                        &mut roots,
                        &mut facts,
                        &mut parameters,
                    );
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
                        roots.push((member.clone(), key_owner.clone(), SignatureRootRoleV1::ReturnDeclared, 0, Root::Type(ty)));
                    }
                    if let Some(generics) = &requirement.signature.generics {
                        append_constraints(generics, &member, &key_owner, identity_context, snapshot, &mut roots, &mut constraints)?;
                        for (index, &parameter) in generics.parameters.iter().enumerate() {
                            let ordinal = u32::try_from(index).map_err(|_| {
                                telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("generic parameter ordinal overflow".into())
                            })?;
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
                        let callable = side_surface
                            .callables_by_selector
                            .get(selector)
                            .cloned()
                            .unwrap_or_else(|| CallableId::new(CallableOwnerId::Declaration(declaration.clone()), selector.clone(), side));
                        if callable.owner != CallableOwnerId::Declaration(declaration.clone()) {
                            continue;
                        }
                        let stable_callable = crate::metadata::stable_identity::to_stable_callable_with_context(&callable, identity_context);
                        let member = PortableApiEntityRefV1::Callable(stable_callable.clone());
                        if !retained.contains(&member) {
                            continue;
                        }
                        let Some(canonical) = snapshot.callable_signatures().get(&callable) else {
                            continue;
                        };
                        if canonical.parameters.len() != signature.parameters.len() {
                            return Err(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                                "surface and canonical callable parameter counts disagree".into(),
                            )
                            .into());
                        }
                        for (index, parameter) in signature.parameters.iter().enumerate() {
                            let ordinal = u32::try_from(index)
                                .map_err(|_| telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("parameter ordinal overflow".into()))?;
                            facts.push(SignatureTypeFactV1 {
                                owner: member.clone(),
                                role: SignatureRootRoleV1::ParameterResolved,
                                ordinal,
                                knowledge: portable_inferred_fact(&parameter.ty),
                            });
                            if let Some(ty) = parameter.ty.ty() {
                                roots.push((
                                    member.clone(),
                                    StableOwnerRef::Callable(stable_callable.clone()),
                                    SignatureRootRoleV1::ParameterResolved,
                                    ordinal,
                                    Root::Type(ty),
                                ));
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
                let field_owner = PortableApiEntityRefV1::Field(crate::metadata::stable_identity::to_stable_field_with_context(field, identity_context));
                if retained.contains(&field_owner) {
                    facts.push(SignatureTypeFactV1 {
                        owner: field_owner.clone(),
                        role: SignatureRootRoleV1::FieldDeclared,
                        ordinal: 0,
                        knowledge: portable_declared_fact(&signature.declared_type, identity_context),
                    });
                    if let Some(ty) = signature.declared_type.canonical_type() {
                        roots.push((
                            field_owner.clone(),
                            StableOwnerRef::Declaration(stable.clone()),
                            SignatureRootRoleV1::FieldDeclared,
                            0,
                            Root::Type(ty),
                        ));
                    }
                    if let Some(resolved) = snapshot
                        .surfaces
                        .get(declaration)
                        .and_then(|surface| surface.get_field(signature.side, &signature.name))
                    {
                        facts.push(SignatureTypeFactV1 {
                            owner: field_owner.clone(),
                            role: SignatureRootRoleV1::FieldResolved,
                            ordinal: 0,
                            knowledge: portable_inferred_fact(resolved),
                        });
                        if let Some(ty) = resolved.ty() {
                            roots.push((
                                field_owner,
                                StableOwnerRef::Declaration(stable.clone()),
                                SignatureRootRoleV1::FieldResolved,
                                0,
                                Root::Type(ty),
                            ));
                        }
                    }
                }
            }
            if let Some(data) = snapshot.data_semantics.get(declaration) {
                for component in data.components.iter() {
                    let component_owner = PortableApiEntityRefV1::DataComponent(crate::metadata::stable_identity::to_stable_data_component_with_context(
                        &component.id,
                        identity_context,
                    ));
                    if retained.contains(&component_owner) {
                        facts.push(SignatureTypeFactV1 {
                            owner: component_owner.clone(),
                            role: SignatureRootRoleV1::FieldDeclared,
                            ordinal: 0,
                            knowledge: portable_declared_fact(&component.declared_type, identity_context),
                        });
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
            let stable = crate::metadata::stable_identity::to_stable_callable_with_context(callable, identity_context);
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
                roots.push((owner.clone(), key_owner.clone(), SignatureRootRoleV1::ReturnDeclared, 0, Root::Type(ty)));
            }
            if let Some(ty) = signature.inferred_return.as_ref().and_then(TypeKnowledge::ty) {
                roots.push((owner.clone(), key_owner.clone(), SignatureRootRoleV1::ReturnResolved, 0, Root::Type(ty)));
            }
            if let Some(generics) = &signature.generics {
                append_constraints(generics, &owner, &key_owner, identity_context, snapshot, &mut roots, &mut constraints)?;
                for (index, &parameter) in generics.parameters.iter().enumerate() {
                    let ordinal = u32::try_from(index)
                        .map_err(|_| telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("generic parameter ordinal overflow".into()))?;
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
            return Err(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("conflicting semantic signature facts".into()).into());
        }
    }
    facts.dedup_by(|a, b| (&a.owner, a.role, a.ordinal) == (&b.owner, b.role, b.ordinal));
    parameters.sort_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
    for pair in parameters.windows(2) {
        if (&pair[0].owner, pair[0].ordinal) == (&pair[1].owner, pair[1].ordinal) && pair[0] != pair[1] {
            return Err(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("conflicting semantic signature parameters".into()).into());
        }
    }
    parameters.dedup_by(|a, b| (&a.owner, a.ordinal) == (&b.owner, b.ordinal));
    constraints.sort_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
    for pair in constraints.windows(2) {
        if (&pair[0].owner, pair[0].ordinal) == (&pair[1].owner, pair[1].ordinal) && pair[0] != pair[1] {
            return Err(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("conflicting semantic signature constraints".into()).into());
        }
    }
    constraints.dedup_by(|a, b| (&a.owner, a.ordinal) == (&b.owner, b.ordinal));
    if roots.is_empty() {
        return Ok(ApiSignatureTypeProjection {
            graph: None,
            roots: Vec::new(),
            facts,
            parameters,
            constraints,
        });
    }
    roots.sort_by(|a, b| (&a.0, a.2, a.3).cmp(&(&b.0, b.2, b.3)));
    for pair in roots.windows(2) {
        if (&pair[0].0, pair[0].2, pair[0].3) == (&pair[1].0, pair[1].2, pair[1].3) && pair[0].4 != pair[1].4 {
            return Err(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("conflicting semantic signature roots".into()).into());
        }
    }
    roots.dedup_by(|a, b| (&a.0, a.2, a.3) == (&b.0, b.2, b.3));
    let mut export = TypeExportContext::new(&snapshot.store, *identity_context);
    for (index, (_, owner, _, _, value)) in roots.iter().enumerate() {
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::SelectedQueryRoot,
            owner: owner.clone(),
            product_subkey: u32::try_from(index)
                .map_err(|_| telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("signature root count overflow".into()))?,
        };
        match value {
            Root::Type(id) => export.register_type_root(export.expected_lineage(), key, *id)?,
            Root::Parameter(id) => export.register_parameter_root(export.expected_lineage(), key, *id)?,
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
            Ok(SignatureTypeRootV1 { owner, role, ordinal, value })
        })
        .collect::<Result<Vec<_>, telos_compiler_artifact::ArtifactError>>()?;
    Ok(ApiSignatureTypeProjection {
        graph: Some(graph),
        roots,
        facts,
        parameters,
        constraints,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::DeclarationId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::row::{RecordRowField, RecordRowTail};
    use telos_modules::ProjectUniverse;

    fn generic_signature(owner: DeclarationId, constraints: Vec<GenericConstraint>) -> GenericSignature {
        GenericSignature {
            owner: TypeParameterOwner::Declaration(owner),
            parameters: Vec::new().into_boxed_slice(),
            parameter_kinds: Vec::new().into_boxed_slice(),
            parameter_kind_shapes: Vec::new().into_boxed_slice(),
            parameter_variances: Vec::new().into_boxed_slice(),
            parameter_modes: Vec::new().into_boxed_slice(),
            constraint_shapes: Vec::new().into_boxed_slice(),
            constraints: constraints.into_boxed_slice(),
        }
    }

    fn stable_constraint_keys(signature: &GenericSignature, store: &TypeStore, identity: &StableIdentityContext<'_>) -> Vec<StablePresentationConstraintKey> {
        canonical_presentation_constraints(signature, store, identity, None)
            .iter()
            .map(|constraint| canonicalize_presentation_constraint(constraint, store, identity, None).key)
            .collect()
    }

    fn rendered_constraint_tokens(signature: &GenericSignature, store: &TypeStore, identity: &StableIdentityContext<'_>) -> Vec<StablePresentationTokenKey> {
        let mut tokens = Vec::new();
        for constraint in canonical_presentation_constraints(signature, store, identity, None) {
            tokens.extend(format_constraint(&constraint, store, identity, None));
        }
        presentation_token_key(&tokens)
    }

    #[test]
    fn presentation_constraints_ignore_type_store_interning_order() {
        use crate::types::id::KindId;
        use crate::types::parameter::TypeTerm;

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let owner = DeclarationId::new(ModuleId::universe_root(), "Owner".into());
        let left = DeclarationId::new(ModuleId::universe_root(), "Left".into());
        let right = DeclarationId::new(ModuleId::universe_root(), "Right".into());
        let trait_decl = DeclarationId::new(ModuleId::universe_root(), "Marker".into());

        let mut cold_store = TypeStore::new();
        let left_cold = cold_store.nominal_type(left.clone());
        let right_cold = cold_store.nominal_type(right.clone());
        let cold = generic_signature(
            owner.clone(),
            vec![
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(left_cold),
                    right: TypeTerm::Canonical(right_cold),
                },
                GenericConstraint::Conforms {
                    subject: TypeTerm::Canonical(left_cold),
                    trait_ref: crate::traits::TraitRef::new(trait_decl.clone(), Vec::<TypeId>::new()),
                },
                GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(left_cold),
                    upper: TypeTerm::Canonical(right_cold),
                },
            ],
        );

        let mut warm_store = TypeStore::new();
        let right_warm = warm_store.nominal_type(right);
        let left_warm = warm_store.nominal_type(left);
        let warm = generic_signature(
            owner.clone(),
            vec![
                GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(left_warm),
                    upper: TypeTerm::Canonical(right_warm),
                },
                GenericConstraint::Conforms {
                    subject: TypeTerm::Canonical(left_warm),
                    trait_ref: crate::traits::TraitRef::new(trait_decl, Vec::<TypeId>::new()),
                },
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(right_warm),
                    right: TypeTerm::Canonical(left_warm),
                },
            ],
        );

        assert_ne!(left_cold, left_warm, "the fixture must reverse local type coordinates");
        assert_eq!(
            stable_constraint_keys(&cold, &cold_store, &identity),
            stable_constraint_keys(&warm, &warm_store, &identity)
        );
        assert_eq!(
            rendered_constraint_tokens(&cold, &cold_store, &identity),
            rendered_constraint_tokens(&warm, &warm_store, &identity),
            "rendered constraint tokens use the same stable canonical ordering"
        );

        let forward = generic_signature(
            owner.clone(),
            vec![GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(left_cold),
                upper: TypeTerm::Canonical(right_cold),
            }],
        );
        let reverse = generic_signature(
            owner,
            vec![GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(right_cold),
                upper: TypeTerm::Canonical(left_cold),
            }],
        );
        assert_ne!(
            stable_constraint_keys(&forward, &cold_store, &identity),
            stable_constraint_keys(&reverse, &cold_store, &identity),
            "subtype constraints preserve their lower-to-upper direction"
        );

        let first_owner = DeclarationId::new(ModuleId::universe_root(), "FirstOwner".into());
        let second_owner = DeclarationId::new(ModuleId::universe_root(), "SecondOwner".into());
        let first_parameter = cold_store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(first_owner), 0, "T", KindId::TYPE));
        let second_parameter = cold_store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(second_owner), 0, "T", KindId::TYPE));
        let first_type = cold_store.parameter_form(first_parameter);
        let second_type = cold_store.parameter_form(second_parameter);
        let different_binders = generic_signature(
            DeclarationId::new(ModuleId::universe_root(), "BinderOwner".into()),
            vec![GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(first_type),
                right: TypeTerm::Canonical(second_type),
            }],
        );
        let keys = stable_constraint_keys(&different_binders, &cold_store, &identity);
        assert_eq!(keys.len(), 1);
        assert!(
            matches!(
                &keys[0],
                StablePresentationConstraintKey::Equivalent(left, right) if left != right
            ),
            "same-named generic parameters retain their distinct owners"
        );

        let first_impl = crate::identity::ImplId::new(owner_module(), crate::identity::ImplLocalId(3));
        let second_impl = crate::identity::ImplId::new(owner_module(), crate::identity::ImplLocalId(4));
        let first_impl_parameter = cold_store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(first_impl), 0, "T", KindId::TYPE));
        let second_impl_parameter = cold_store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(second_impl), 0, "T", KindId::TYPE));
        let first_argument = cold_store.parameter_form(first_impl_parameter);
        let first_applied = cold_store.tuple(vec![crate::types::store::TupleTypeElement::unlabeled(first_argument)].into_boxed_slice());
        let second_argument = cold_store.parameter_form(second_impl_parameter);
        let second_applied = cold_store.tuple(vec![crate::types::store::TupleTypeElement::unlabeled(second_argument)].into_boxed_slice());
        let first_nested = generic_signature(
            DeclarationId::new(ModuleId::universe_root(), "FirstNestedOwner".into()),
            vec![GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(first_applied),
                upper: TypeTerm::Canonical(left_cold),
            }],
        );
        let second_nested = generic_signature(
            DeclarationId::new(ModuleId::universe_root(), "SecondNestedOwner".into()),
            vec![GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(second_applied),
                upper: TypeTerm::Canonical(left_cold),
            }],
        );
        assert_ne!(
            stable_constraint_keys(&first_nested, &cold_store, &identity),
            stable_constraint_keys(&second_nested, &cold_store, &identity),
            "nested same-named implementation parameters retain distinct stable owners"
        );
    }

    #[test]
    fn type_alias_lambda_binder_names_are_selected_per_use() {
        use crate::types::id::KindId;
        use crate::types::type_lambda::{ScopedTypeData, TypeLambdaProvenance};

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let mut store = TypeStore::new();
        let body = store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
        let first = store.arena_mut().intern_lambda(
            vec![KindId::TYPE].into_boxed_slice(),
            body,
            KindId::TYPE,
            Some(TypeLambdaProvenance {
                parameter_names: vec!["T".into()].into_boxed_slice(),
                ..TypeLambdaProvenance::default()
            }),
        );
        let second = store.arena_mut().intern_lambda(
            vec![KindId::TYPE].into_boxed_slice(),
            body,
            KindId::TYPE,
            Some(TypeLambdaProvenance {
                parameter_names: vec!["U".into()].into_boxed_slice(),
                ..TypeLambdaProvenance::default()
            }),
        );
        assert_eq!(first, second, "alpha-equivalent source lambdas share semantic identity");

        let render = |name: &str| {
            signature_presenter::type_lambda_signature_tokens_for_use(first, &store, &identity, None, Some(&[name.into()]))
                .into_iter()
                .map(|token| token.text.to_string())
                .collect::<String>()
        };
        assert!(render("T").contains("type lambda<T: Type> => T"));
        assert!(render("U").contains("type lambda<U: Type> => U"));
    }

    #[test]
    fn enum_presentation_keeps_source_variant_order() {
        use crate::identity::VariantId;
        use telos_common::selector::Selector;

        let owner = DeclarationId::new(ModuleId::universe_root(), "Ordering".into());
        let variants = ["Equal", "Greater", "Less", "Unordered"]
            .into_iter()
            .map(|name| VariantId::new(owner.clone(), Selector::getter(name).unwrap()))
            .collect::<Vec<_>>();
        let ordered = source_ordered_variant_ids(["Less", "Equal", "Greater", "Unordered"], &variants);
        let names = ordered
            .iter()
            .map(|variant| match &variant.selector.base {
                telos_common::selector::SelectorBase::Named(name) => name.as_ref(),
                telos_common::selector::SelectorBase::Subscript => "[]",
            })
            .collect::<Vec<_>>();
        assert_eq!(names, ["Less", "Equal", "Greater", "Unordered"]);
    }

    fn owner_module() -> ModuleId {
        ModuleId::universe_root()
    }

    #[test]
    fn unresolved_and_dynamic_declared_types_remain_distinct() {
        use crate::declaration_type::DeclaredTypeBasis;
        use crate::types::evidence::{DynamicReason, UnknownReason};
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let store = TypeStore::new();
        let unknown = DeclaredTypeFact::unknown(UnknownReason::UnderconstrainedTypeVariable);
        let dynamic = DeclaredTypeFact {
            state: DeclaredTypeState::Dynamic(DynamicReason::ExplicitEscape),
            basis: DeclaredTypeBasis::SourceAnnotation,
        };
        assert_eq!(declared_type_signature_tokens(&unknown, &store, &identity, None)[0].text.as_ref(), "_");
        assert_eq!(declared_type_signature_tokens(&dynamic, &store, &identity, None)[0].text.as_ref(), "Dynamic");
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
        let tokens = type_signature_tokens(record, &store, &identity, None);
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
