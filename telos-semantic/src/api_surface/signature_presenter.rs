use std::collections::BTreeSet;

use crate::metadata::stable_identity::StableIdentityContext;
use crate::snapshot::SemanticSnapshot;
use crate::types::id::{ScopedTypeId, TypeLambdaId};
use crate::types::parameter::GenericParameterMode;
use crate::types::store::TypeStore;
use crate::types::type_lambda::{
    ScopedCallableType, ScopedOpenRecord, ScopedPackProjectionLane, ScopedPackRemainder, ScopedRecordField, ScopedRecordRow, ScopedRecordRowTail,
    ScopedRecordTail, ScopedTypeData,
};

use super::{ApiSignatureTokenDraft, ApiTokenKind, format_kind_signature_tokens, row_signature_tokens, signature_token, type_signature_tokens};
use telos_compiler_artifact::presentation::{PortableApiEntityRefV1, PortableApiFoundationV1};

/// Present a type lambda using its source binder names and its canonical scoped body.
pub(super) fn type_lambda_signature_tokens(
    lambda_id: TypeLambdaId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
) -> Vec<ApiSignatureTokenDraft> {
    type_lambda_signature_tokens_for_use(lambda_id, store, identity_context, snapshot, None)
}

/// Presents a type-lambda use with binder names owned by that particular
/// declaration use. Alpha-equivalent lambdas share a canonical ID, so their
/// authored names must come from the owning signature rather than whichever
/// source happened to intern the lambda first.
pub(super) fn type_lambda_signature_tokens_for_use(
    lambda_id: TypeLambdaId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    use_parameter_names: Option<&[Box<str>]>,
) -> Vec<ApiSignatureTokenDraft> {
    type_lambda_tokens(
        lambda_id,
        store,
        identity_context,
        snapshot,
        use_parameter_names,
        &mut Vec::new(),
        &mut BTreeSet::new(),
    )
}

fn type_lambda_tokens(
    lambda_id: TypeLambdaId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    use_parameter_names: Option<&[Box<str>]>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    if !active.insert(lambda_id) {
        return vec![signature_token(ApiTokenKind::Type, "recursive-type-lambda", None)];
    }
    let lambda = store.arena().get_lambda(lambda_id);
    let names = use_parameter_names.map_or_else(
        || {
            store
                .arena()
                .get_provenance(lambda_id)
                .map(|source| source.parameter_names.clone())
                .unwrap_or_default()
        },
        |names| names.to_vec().into_boxed_slice(),
    );
    let names = (0..lambda.parameter_kinds.len())
        .map(|index| names.get(index).cloned().unwrap_or_else(|| format!("T{index}").into_boxed_str()))
        .collect::<Vec<_>>();

    let mut tokens = vec![signature_token(ApiTokenKind::Keyword, "type lambda", None)];
    if !names.is_empty() {
        tokens.push(punctuation("<"));
        for (index, name) in names.iter().enumerate() {
            if index > 0 {
                tokens.push(punctuation(", "));
            }
            match lambda.parameter_modes.get(index).copied().unwrap_or(GenericParameterMode::Single) {
                GenericParameterMode::Single => {}
                GenericParameterMode::PositionalPack => tokens.push(punctuation("*")),
                GenericParameterMode::LabeledPack => tokens.push(punctuation("**")),
                GenericParameterMode::CompletePack => tokens.push(punctuation("***")),
            }
            tokens.push(signature_token(ApiTokenKind::TypeParameter, name.as_ref(), None));
            tokens.push(punctuation(": "));
            tokens.extend(format_kind_signature_tokens(lambda.parameter_kinds[index], store, identity_context));
        }
        tokens.push(punctuation(">"));
    }
    tokens.push(punctuation(" => "));
    binders.push(names);
    tokens.extend(scoped_type_signature_tokens(lambda.body, store, identity_context, snapshot, binders, active));
    binders.pop();
    active.remove(&lambda_id);
    tokens
}

fn scoped_type_signature_tokens(
    id: ScopedTypeId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    match store.arena().get_scoped(id) {
        ScopedTypeData::Bound { depth, index } => {
            let name = binders
                .len()
                .checked_sub(*depth as usize + 1)
                .and_then(|scope| binders.get(scope))
                .and_then(|names| names.get(*index as usize))
                .map(|name| name.to_string())
                .unwrap_or_else(|| format!("T{depth}_{index}"));
            vec![signature_token(ApiTokenKind::TypeParameter, name, None)]
        }
        ScopedTypeData::Free(ty) => type_signature_tokens(*ty, store, identity_context, snapshot),
        ScopedTypeData::Applied { origin, arguments } => {
            let mut tokens = scoped_type_signature_tokens(*origin, store, identity_context, snapshot, binders, active);
            tokens.push(punctuation("<"));
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.extend(scoped_type_signature_tokens(*argument, store, identity_context, snapshot, binders, active));
            }
            tokens.push(punctuation(">"));
            tokens
        }
        ScopedTypeData::StaticApplication { definition, arguments, .. } => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, definition.name.as_ref(), None), punctuation("<")];
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                match argument {
                    crate::types::type_lambda::ScopedStaticArgument::Term(argument) => {
                        tokens.extend(scoped_type_signature_tokens(*argument, store, identity_context, snapshot, binders, active));
                    }
                    crate::types::type_lambda::ScopedStaticArgument::RecordRow(row) => {
                        tokens.extend(row_signature_tokens(*row, store, identity_context, snapshot));
                    }
                    crate::types::type_lambda::ScopedStaticArgument::DynamicType => {
                        tokens.push(signature_token(
                            ApiTokenKind::Type,
                            "Dynamic",
                            Some(PortableApiEntityRefV1::Foundation(PortableApiFoundationV1::Dynamic)),
                        ));
                    }
                    crate::types::type_lambda::ScopedStaticArgument::Value(value) => {
                        tokens.push(signature_token(ApiTokenKind::Literal, store.format_value(*value), None));
                    }
                }
            }
            tokens.push(punctuation(">"));
            tokens
        }
        ScopedTypeData::Union(members) => {
            let mut tokens = Vec::new();
            for (index, member) in members.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(" | "));
                }
                tokens.extend(scoped_type_signature_tokens(*member, store, identity_context, snapshot, binders, active));
            }
            tokens
        }
        ScopedTypeData::Tuple(elements) => {
            let mut tokens = vec![punctuation("(")];
            for (index, element) in elements.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                if let Some(label) = &element.label {
                    tokens.push(signature_token(ApiTokenKind::Parameter, label.as_ref(), None));
                    tokens.push(punctuation(": "));
                }
                tokens.extend(scoped_type_signature_tokens(element.ty, store, identity_context, snapshot, binders, active));
            }
            if elements.len() == 1 {
                tokens.push(punctuation(","));
            }
            tokens.push(punctuation(")"));
            tokens
        }
        ScopedTypeData::Record(fields) => record_tokens(fields, None, store, identity_context, snapshot, binders, active),
        ScopedTypeData::OpenRecord(record) => open_record_tokens(record, store, identity_context, snapshot, binders, active),
        ScopedTypeData::RecordRow(row) => record_row_tokens(row, store, identity_context, snapshot, binders, active),
        ScopedTypeData::Callable(callable) => callable_tokens(callable, store, identity_context, snapshot, binders, active),
        ScopedTypeData::OpenTuple(tuple) => {
            let mut tokens = vec![punctuation("(")];
            let mut first = true;
            for (labeled, remainder, marker) in [(false, tuple.positional_remainder, "*"), (true, tuple.labeled_remainder, "**")] {
                for element in tuple.elements.iter().filter(|e| e.label.is_some() == labeled) {
                    if !first {
                        tokens.push(punctuation(", "));
                    }
                    first = false;
                    if let Some(label) = &element.label {
                        tokens.push(signature_token(ApiTokenKind::Parameter, label.as_ref(), None));
                        tokens.push(punctuation(": "));
                    }
                    tokens.extend(scoped_type_signature_tokens(element.ty, store, identity_context, snapshot, binders, active));
                }
                if let Some(remainder) = remainder_tokens(remainder, marker, store, identity_context, snapshot, binders, active) {
                    if !first {
                        tokens.push(punctuation(", "));
                    }
                    first = false;
                    tokens.extend(remainder);
                }
            }
            tokens.push(punctuation(")"));
            tokens
        }
        ScopedTypeData::Pack(pack) => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "Pack", None), punctuation("<")];
            for (index, element) in pack.elements.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                if let Some(label) = &element.label {
                    tokens.push(signature_token(ApiTokenKind::Parameter, label.as_ref(), None));
                    tokens.push(punctuation(": "));
                }
                tokens.extend(scoped_type_signature_tokens(element.ty, store, identity_context, snapshot, binders, active));
            }
            for (remainder, marker) in [(pack.positional_remainder, "*"), (pack.labeled_remainder, "**")] {
                if let Some(remainder) = remainder_tokens(remainder, marker, store, identity_context, snapshot, binders, active) {
                    if !pack.elements.is_empty() {
                        tokens.push(punctuation(", "));
                    }
                    tokens.extend(remainder);
                }
            }
            tokens.push(punctuation(">"));
            tokens
        }
        ScopedTypeData::TypePack(elements) => sequence_tokens("[", "]", elements, store, identity_context, snapshot, binders, active),
        ScopedTypeData::OpenTypePack { fixed, remainder } => {
            let mut tokens = vec![punctuation("[")];
            for (index, element) in fixed.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.extend(scoped_type_signature_tokens(*element, store, identity_context, snapshot, binders, active));
            }
            if let Some(tail) = remainder_tokens(*remainder, "*:", store, identity_context, snapshot, binders, active) {
                if !fixed.is_empty() {
                    tokens.push(punctuation(", "));
                }
                tokens.extend(tail);
            }
            tokens.push(punctuation("]"));
            tokens
        }
        ScopedTypeData::LabeledTypePack(elements) => {
            let mut tokens = vec![punctuation("[")];
            for (index, element) in elements.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.push(signature_token(ApiTokenKind::Parameter, element.label.as_ref(), None));
                tokens.push(punctuation(": "));
                tokens.extend(scoped_type_signature_tokens(
                    element.element,
                    store,
                    identity_context,
                    snapshot,
                    binders,
                    active,
                ));
            }
            tokens.push(punctuation("]"));
            tokens
        }
        ScopedTypeData::OpenLabeledTypePack { fixed, remainder } => {
            let mut tokens = vec![punctuation("[")];
            for (index, element) in fixed.iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.push(signature_token(ApiTokenKind::Parameter, element.label.as_ref(), None));
                tokens.push(punctuation(": "));
                tokens.extend(scoped_type_signature_tokens(
                    element.element,
                    store,
                    identity_context,
                    snapshot,
                    binders,
                    active,
                ));
            }
            if let Some(tail) = remainder_tokens(*remainder, "**:", store, identity_context, snapshot, binders, active) {
                if !fixed.is_empty() {
                    tokens.push(punctuation(", "));
                }
                tokens.extend(tail);
            }
            tokens.push(punctuation("]"));
            tokens
        }
        ScopedTypeData::CompleteTypePack { positionals, labeled } => {
            binary_constructor_tokens("CompleteTypePack", *positionals, *labeled, store, identity_context, snapshot, binders, active)
        }
        ScopedTypeData::TypePackConcat(segments) | ScopedTypeData::LabeledTypePackConcat(segments) => {
            join_scoped_types(segments, " ++ ", store, identity_context, snapshot, binders, active)
        }
        ScopedTypeData::TupleFromPacks { positionals, labeled } => {
            binary_constructor_tokens("TupleFromPacks", *positionals, *labeled, store, identity_context, snapshot, binders, active)
        }
        ScopedTypeData::PackFromPacks { positionals, labeled } => {
            binary_constructor_tokens("PackFromPacks", *positionals, *labeled, store, identity_context, snapshot, binders, active)
        }
        ScopedTypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            let mut tokens = vec![signature_token(ApiTokenKind::Type, "CallableFromPacks", None), punctuation("<")];
            for (index, part) in [*positionals, *labeled, *return_type].into_iter().enumerate() {
                if index > 0 {
                    tokens.push(punctuation(", "));
                }
                tokens.extend(scoped_type_signature_tokens(part, store, identity_context, snapshot, binders, active));
            }
            tokens.push(punctuation(">"));
            tokens
        }
        ScopedTypeData::PackProjection { subject, lane } => {
            let mut tokens = scoped_type_signature_tokens(*subject, store, identity_context, snapshot, binders, active);
            tokens.push(punctuation(match lane {
                ScopedPackProjectionLane::Positionals => ".positionals",
                ScopedPackProjectionLane::Labeled => ".labeled",
                ScopedPackProjectionLane::Complete => ".complete",
            }));
            tokens
        }
        ScopedTypeData::TypeMemberProjection(proj) => {
            let subj = match proj.subject {
                crate::types::type_lambda::ScopedProjectionSubject::Type(ty) | crate::types::type_lambda::ScopedProjectionSubject::RecordRow(ty) => ty,
            };
            let mut tokens = scoped_type_signature_tokens(subj, store, identity_context, snapshot, binders, active);
            tokens.push(punctuation("::"));
            tokens.push(signature_token(ApiTokenKind::Type, proj.selector.name(), None));
            if !proj.arguments.is_empty() {
                tokens.push(punctuation("<"));
                for (index, arg) in proj.arguments.iter().enumerate() {
                    if index > 0 {
                        tokens.push(punctuation(", "));
                    }
                    match arg {
                        crate::types::type_lambda::ScopedTypeMemberArgument::Type(ty) | crate::types::type_lambda::ScopedTypeMemberArgument::RecordRow(ty) => {
                            tokens.extend(scoped_type_signature_tokens(*ty, store, identity_context, snapshot, binders, active));
                        }
                        crate::types::type_lambda::ScopedTypeMemberArgument::Const(val) => {
                            tokens.push(punctuation(&format!("{val:?}")));
                        }
                    }
                }
                tokens.push(punctuation(">"));
            }
            tokens
        }
        ScopedTypeData::Surface(_) | ScopedTypeData::SurfaceRow(_) | ScopedTypeData::RecursiveSurface(_) => {
            vec![signature_token(ApiTokenKind::Type, "protocol { ... }", None)]
        }
        ScopedTypeData::SurfaceSelf(_) => vec![signature_token(ApiTokenKind::Type, "Self", None)],
        ScopedTypeData::ExactCase { variant, enum_type } => {
            let mut tokens = scoped_type_signature_tokens(*enum_type, store, identity_context, snapshot, binders, active);
            tokens.push(punctuation("::"));
            let selector = store.variant_identity(*variant).selector.encode();
            tokens.push(signature_token(ApiTokenKind::Type, selector.as_str(), None));
            tokens
        }
        ScopedTypeData::Lambda(nested) => type_lambda_tokens(*nested, store, identity_context, snapshot, None, binders, active),
    }
}

fn sequence_tokens(
    open: &str,
    close: &str,
    elements: &[ScopedTypeId],
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = vec![punctuation(open)];
    for (index, element) in elements.iter().enumerate() {
        if index > 0 {
            tokens.push(punctuation(", "));
        }
        tokens.extend(scoped_type_signature_tokens(*element, store, identity_context, snapshot, binders, active));
    }
    tokens.push(punctuation(close));
    tokens
}

fn join_scoped_types(
    elements: &[ScopedTypeId],
    separator: &str,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = Vec::new();
    for (index, element) in elements.iter().enumerate() {
        if index > 0 {
            tokens.push(punctuation(separator));
        }
        tokens.extend(scoped_type_signature_tokens(*element, store, identity_context, snapshot, binders, active));
    }
    tokens
}

fn binary_constructor_tokens(
    name: &str,
    left: ScopedTypeId,
    right: ScopedTypeId,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = vec![signature_token(ApiTokenKind::Type, name, None), punctuation("(")];
    tokens.extend(scoped_type_signature_tokens(left, store, identity_context, snapshot, binders, active));
    tokens.push(punctuation(", "));
    tokens.extend(scoped_type_signature_tokens(right, store, identity_context, snapshot, binders, active));
    tokens.push(punctuation(")"));
    tokens
}

fn callable_tokens(
    callable: &ScopedCallableType,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = vec![punctuation("(")];
    for (index, parameter) in callable.parameters.iter().enumerate() {
        if index > 0 {
            tokens.push(punctuation(", "));
        }
        match parameter.rest {
            telos_ast::ast::RestMode::None => {}
            telos_ast::ast::RestMode::Positional => tokens.push(punctuation("*")),
            telos_ast::ast::RestMode::Labeled => tokens.push(punctuation("**")),
            telos_ast::ast::RestMode::Complete => tokens.push(punctuation("***")),
        }
        if let Some(label) = &parameter.label {
            tokens.push(signature_token(ApiTokenKind::Parameter, label.as_ref(), None));
            tokens.push(punctuation(": "));
        }
        tokens.extend(scoped_type_signature_tokens(parameter.ty, store, identity_context, snapshot, binders, active));
    }
    tokens.push(punctuation(") -> "));
    tokens.extend(scoped_type_signature_tokens(
        callable.return_type,
        store,
        identity_context,
        snapshot,
        binders,
        active,
    ));
    tokens
}

fn open_record_tokens(
    record: &ScopedOpenRecord,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    let tail = record_tail_tokens(record.tail, store, identity_context, snapshot, binders, active);
    record_tokens(&record.fields, Some(tail), store, identity_context, snapshot, binders, active)
}

fn record_row_tokens(
    row: &ScopedRecordRow,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    let tail = match row.tail {
        ScopedRecordRowTail::Closed => Vec::new(),
        ScopedRecordRowTail::Anonymous(remainder) => {
            let mut tokens = vec![punctuation(" | ")];
            tokens.extend(scoped_type_signature_tokens(
                remainder.key_type(),
                store,
                identity_context,
                snapshot,
                binders,
                active,
            ));
            if let Some(value) = remainder.value_type() {
                tokens.push(punctuation(" => "));
                tokens.extend(scoped_type_signature_tokens(value, store, identity_context, snapshot, binders, active));
            }
            tokens
        }
        ScopedRecordRowTail::Bound { depth, index } => {
            let mut tokens = vec![punctuation(" | ")];
            tokens.extend(bound_parameter_tokens(depth, index, binders));
            tokens
        }
        ScopedRecordRowTail::FreeParameter(parameter) => {
            let parameter = store.type_parameter(parameter);
            let target = super::type_parameter_entity(parameter, identity_context);
            let mut tokens = vec![punctuation(" | ")];
            tokens.push(signature_token(ApiTokenKind::TypeParameter, parameter.name.as_ref(), target));
            tokens
        }
        ScopedRecordRowTail::Projection(ty) => {
            let mut tokens = vec![punctuation(" | ")];
            tokens.extend(type_signature_tokens(ty, store, identity_context, snapshot));
            tokens
        }
    };
    record_tokens(&row.fields, Some(tail), store, identity_context, snapshot, binders, active)
}

fn record_tail_tokens(
    tail: ScopedRecordTail,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    match tail {
        ScopedRecordTail::Bound { depth, index } => {
            let mut tokens = vec![punctuation(" | ")];
            tokens.extend(bound_parameter_tokens(depth, index, binders));
            tokens
        }
        ScopedRecordTail::FreeParameter(parameter) => {
            let parameter = store.type_parameter(parameter);
            let target = super::type_parameter_entity(parameter, identity_context);
            let mut tokens = vec![punctuation(" | ")];
            tokens.push(signature_token(ApiTokenKind::TypeParameter, parameter.name.as_ref(), target));
            tokens
        }
        ScopedRecordTail::Anonymous(remainder) => {
            let mut tokens = vec![punctuation(" | ")];
            tokens.extend(scoped_type_signature_tokens(
                remainder.key_type(),
                store,
                identity_context,
                snapshot,
                binders,
                active,
            ));
            if let Some(value) = remainder.value_type() {
                tokens.push(punctuation(" => "));
                tokens.extend(scoped_type_signature_tokens(value, store, identity_context, snapshot, binders, active));
            }
            tokens
        }
    }
}

fn record_tokens(
    fields: &[ScopedRecordField],
    tail: Option<Vec<ApiSignatureTokenDraft>>,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Vec<ApiSignatureTokenDraft> {
    let mut tokens = vec![punctuation("{")];
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            tokens.push(punctuation(", "));
        }
        match &field.key {
            crate::field_key::FieldKey::Symbol(name) => tokens.push(signature_token(ApiTokenKind::Identifier, name.as_ref(), None)),
            crate::field_key::FieldKey::String(name) => tokens.push(signature_token(ApiTokenKind::Literal, format!("\"{name}\""), None)),
            crate::field_key::FieldKey::Int(value) => tokens.push(signature_token(ApiTokenKind::Literal, value.to_string(), None)),
            crate::field_key::FieldKey::Bool(value) => tokens.push(signature_token(ApiTokenKind::Literal, value.to_string(), None)),
        }
        if field.presence.is_optional() {
            tokens.push(punctuation("?"));
        }
        tokens.push(punctuation(": "));
        tokens.extend(scoped_type_signature_tokens(field.ty, store, identity_context, snapshot, binders, active));
    }
    if let Some(tail) = tail.filter(|tail| !tail.is_empty()) {
        if !fields.is_empty() {
            tokens.push(punctuation(","));
        }
        tokens.extend(tail);
    }
    tokens.push(punctuation("}"));
    tokens
}

fn remainder_tokens(
    remainder: ScopedPackRemainder,
    marker: &str,
    store: &TypeStore,
    identity_context: &StableIdentityContext<'_>,
    snapshot: Option<&SemanticSnapshot>,
    binders: &mut Vec<Vec<Box<str>>>,
    active: &mut BTreeSet<TypeLambdaId>,
) -> Option<Vec<ApiSignatureTokenDraft>> {
    match remainder {
        ScopedPackRemainder::None => None,
        ScopedPackRemainder::Unconstrained => Some(vec![punctuation(marker)]),
        ScopedPackRemainder::Typed(ty) => {
            let mut tokens = vec![punctuation(&format!("{marker} "))];
            tokens.extend(scoped_type_signature_tokens(ty, store, identity_context, snapshot, binders, active));
            Some(tokens)
        }
    }
}

fn bound_parameter_tokens(depth: u32, index: u32, binders: &[Vec<Box<str>>]) -> Vec<ApiSignatureTokenDraft> {
    let name = binders
        .len()
        .checked_sub(depth as usize + 1)
        .and_then(|scope| binders.get(scope))
        .and_then(|names| names.get(index as usize))
        .map(|name| name.to_string())
        .unwrap_or_else(|| format!("T{depth}_{index}"));
    vec![signature_token(ApiTokenKind::TypeParameter, name, None)]
}

fn punctuation(text: &str) -> ApiSignatureTokenDraft {
    signature_token(ApiTokenKind::Punctuation, text, None)
}
