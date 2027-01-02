//! Canonical declaration-owned callable signature construction.
//!
//! This module is the one source-to-semantic boundary for source callable
//! declarations. It resolves declaration syntax into range-free semantic type
//! facts first; dispatch/member surfaces are projections of that result.

use super::context::CheckingContext;
use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::dispatch::{CallableParameter, CallableParameterContract, CallableSemanticKind, CallableSignature, RestValueContractKnowledge};
use crate::identity::{CallableId, CallableOwnerId, CallableParameterId, DeclarationId, DispatchSide, FieldId};
use crate::module_functions::callable_id_for_function;
use crate::signature::{
    CallableParameterSemantic, CallableSemanticSignature, FieldSemanticSignature, ParameterContract, RestValueContract, StaticCallContract,
};
use crate::types::annotation::{TypeFormResolution, TypeFormationOutcome, TypeFormationSite, type_level_binding_for_parameter};
use crate::types::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
use crate::types::id::KindId;
use crate::types::parameter::{TypeParameterOwner, TypeTerm};
use std::collections::HashMap;
use telos_ast::ast::{
    BehaviorMember, ClassMember, DelegatedAccessorDef, DelegatedAccessorKind, ExpansionMode, FunctionDef, GetterDef, IndexAccessor, IndexMethodDef,
    InitializerDef, InitializerFactorySyntax, MethodDef, ParameterAnnotationSyntax, ParameterDef, RestMode, SetterDef,
};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorSlot};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DelegationError {
    FieldNotFound(SourceRange),
    FieldTypeRequired(SourceRange),
    SetterRequiresMutableField(SourceRange),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StoredPropertyError {
    BackingFieldNotFound(SourceRange),
    BackingFieldMustBeMutable(SourceRange),
}

pub(crate) fn stored_property_getter_id(owner: &DeclarationId, property: &telos_ast::ast::StoredPropertyDef) -> CallableId {
    let selector = Selector::getter(&property.name).expect("a parsed property name is a valid getter selector");
    CallableId::new(
        CallableOwnerId::Declaration(owner.clone()),
        selector,
        super::declaration::syntax_side(property.side),
    )
}

pub(crate) fn stored_property_products(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    property: &telos_ast::ast::StoredPropertyDef,
) -> Result<(crate::signature::StoredPropertyProduct, Vec<crate::signature::CallableDeclarationContract>), StoredPropertyError> {
    use telos_ast::ast::PropertyBackingSyntax;
    let backing_field_id = stored_property_backing_field_id(owner, property);
    let side = backing_field_id.side;
    let field = ctx.resolve_field_signature(owner, side, &backing_field_id.name).ok_or_else(|| {
        let range = match &property.backing {
            PropertyBackingSyntax::Existing { field_range, .. } | PropertyBackingSyntax::Fused { field_range, .. } => *field_range,
            PropertyBackingSyntax::Implicit => property.name_range,
        };
        StoredPropertyError::BackingFieldNotFound(range)
    })?;
    let requires_mutable = match &property.backing {
        PropertyBackingSyntax::Existing { require_mutable, .. } => *require_mutable || property.writable,
        PropertyBackingSyntax::Fused { mutable, .. } => *mutable,
        PropertyBackingSyntax::Implicit => property.writable,
    };
    if requires_mutable && !field.mutable {
        let range = match &property.backing {
            PropertyBackingSyntax::Existing { field_range, .. } | PropertyBackingSyntax::Fused { field_range, .. } => *field_range,
            PropertyBackingSyntax::Implicit => property.name_range,
        };
        return Err(StoredPropertyError::BackingFieldMustBeMutable(range));
    }
    let backing_field = field.field.clone();
    let getter = stored_property_getter_id(owner, property);
    let source = crate::diagnostic::SemanticSourceSpan::new(ctx.current_module.clone(), property.range);
    let getter_contract = crate::signature::CallableDeclarationContract {
        callable: getter.clone(),
        owner: owner.clone(),
        side,
        selector: getter.selector.clone(),
        generics: None,
        parameters: Box::new([]),
        declared_return: field.declared_type.clone(),
        source: Some(source.clone()),
        implementation: property.implementation,
        native_id: None,
        effects: telos_native_meta::EffectSpec::Unknown,
        raises: telos_native_meta::RaisesSpec::Unknown,
        flow: telos_native_meta::ReturnFlowSpec::Value,
        lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
        static_call_contract: StaticCallContract::RuntimeOrdinary,
        is_final: false,
        is_intrinsic: false,
    };
    let setter = if property.writable {
        let selector = Selector::setter(&property.name).expect("a parsed property name is a valid setter selector");
        Some(CallableId::new(CallableOwnerId::Declaration(owner.clone()), selector, side))
    } else {
        None
    };
    let mut contracts = vec![getter_contract];
    if let Some(setter_id) = &setter {
        let selector = setter_id.selector.clone();
        let parameter =
            CallableParameterSemantic::new(CallableParameterId::new(setter_id.clone(), 0), "value", field.declared_type.clone()).with_source(source.clone());
        contracts.push(crate::signature::CallableDeclarationContract {
            callable: setter_id.clone(),
            owner: owner.clone(),
            side,
            selector,
            generics: None,
            parameters: vec![parameter].into_boxed_slice(),
            declared_return: DeclaredTypeFact::known(TypeTerm::Canonical(ctx.store.unit()), DeclaredTypeBasis::DeclarationSemantics),
            source: Some(source),
            implementation: property.implementation,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            static_call_contract: StaticCallContract::RuntimeOrdinary,
            is_final: false,
            is_intrinsic: false,
        });
    }
    let backing_origin = match &property.backing {
        PropertyBackingSyntax::Implicit => crate::signature::StoredPropertyBackingOrigin::Implicit,
        PropertyBackingSyntax::Existing { .. } => crate::signature::StoredPropertyBackingOrigin::Existing,
        PropertyBackingSyntax::Fused { .. } => crate::signature::StoredPropertyBackingOrigin::Fused,
    };
    Ok((
        crate::signature::StoredPropertyProduct {
            owner: owner.clone(),
            side,
            property_name: property.name.clone().into_boxed_str(),
            backing_field,
            getter,
            setter,
            backing_origin,
        },
        contracts,
    ))
}

pub(crate) fn delegated_accessor_contracts(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    delegation: &DelegatedAccessorDef,
) -> Result<Vec<crate::signature::CallableDeclarationContract>, DelegationError> {
    let Some(field) = ctx.resolve_field_signature(owner, DispatchSide::Instance, &delegation.target_field) else {
        return Err(DelegationError::FieldNotFound(delegation.target_range));
    };
    if !field.declared_type.is_known() {
        return Err(DelegationError::FieldTypeRequired(delegation.target_range));
    }
    let field_type = field.declared_type.clone();
    if matches!(delegation.kind, DelegatedAccessorKind::Setter | DelegatedAccessorKind::ReadWrite) && !field.mutable {
        return Err(DelegationError::SetterRequiresMutableField(delegation.range));
    }

    let source = crate::diagnostic::SemanticSourceSpan::new(ctx.current_module.clone(), delegation.range);
    let mut contracts = Vec::with_capacity(if delegation.kind == DelegatedAccessorKind::ReadWrite { 2 } else { 1 });

    let make_contract = |ctx: &mut CheckingContext<'_>, setter: bool| {
        let selector = if setter {
            Selector::setter(&delegation.name).expect("parser guarantees a valid delegated setter selector")
        } else {
            Selector::getter(&delegation.name).expect("parser guarantees a valid delegated getter selector")
        };
        let callable = CallableId::new(CallableOwnerId::Declaration(owner.clone()), selector.clone(), DispatchSide::Instance);
        let parameters = if setter {
            vec![CallableParameterSemantic::new(CallableParameterId::new(callable.clone(), 0), "_", field_type.clone()).with_source(source.clone())]
                .into_boxed_slice()
        } else {
            Box::new([])
        };
        let declared_return = if setter {
            DeclaredTypeFact::known(TypeTerm::Canonical(ctx.store.unit()), DeclaredTypeBasis::DeclarationSemantics)
        } else {
            field_type.clone()
        };
        crate::signature::CallableDeclarationContract {
            callable,
            owner: owner.clone(),
            side: DispatchSide::Instance,
            selector,
            generics: None,
            parameters,
            declared_return,
            source: Some(source.clone()),
            implementation: telos_common::modifier::ImplementationKind::Telos,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            static_call_contract: StaticCallContract::RuntimeOrdinary,
            is_final: false,
            is_intrinsic: false,
        }
    };

    match delegation.kind {
        DelegatedAccessorKind::Getter => contracts.push(make_contract(ctx, false)),
        DelegatedAccessorKind::Setter => contracts.push(make_contract(ctx, true)),
        DelegatedAccessorKind::ReadWrite => {
            contracts.push(make_contract(ctx, false));
            contracts.push(make_contract(ctx, true));
        }
    }
    Ok(contracts)
}

pub(crate) fn delegated_member_visibility(_name: &str, _attributes: &[telos_ast::ast::Attribute]) -> crate::surface::MemberVisibility {
    crate::surface::MemberVisibility::Public
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum CallableSyntaxRef<'a> {
    Method(&'a MethodDef),
    Getter(&'a GetterDef),
    Setter(&'a SetterDef),
    Index(&'a IndexMethodDef),
}

impl<'a> CallableSyntaxRef<'a> {
    pub(crate) fn dispatch_side(&self) -> DispatchSide {
        match self {
            CallableSyntaxRef::Method(method) => super::declaration::syntax_side(method.side),
            CallableSyntaxRef::Getter(getter) => super::declaration::syntax_side(getter.side),
            CallableSyntaxRef::Setter(setter) => super::declaration::syntax_side(setter.side),
            CallableSyntaxRef::Index(index) => super::declaration::syntax_side(index.side),
        }
    }

    pub(crate) fn implementation(&self) -> telos_common::modifier::ImplementationKind {
        match self {
            CallableSyntaxRef::Method(method) => method.implementation,
            CallableSyntaxRef::Getter(getter) => getter.implementation,
            CallableSyntaxRef::Setter(setter) => setter.implementation,
            CallableSyntaxRef::Index(index) => index.implementation,
        }
    }

    pub(crate) fn range(&self) -> SourceRange {
        match self {
            CallableSyntaxRef::Method(m) => m.range,
            CallableSyntaxRef::Getter(g) => g.range,
            CallableSyntaxRef::Setter(s) => s.range,
            CallableSyntaxRef::Index(i) => i.range,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn name_range(&self) -> SourceRange {
        match self {
            CallableSyntaxRef::Method(m) => m.name_range,
            CallableSyntaxRef::Getter(g) => g.name_range,
            CallableSyntaxRef::Setter(s) => s.name_range,
            CallableSyntaxRef::Index(i) => i.name_range,
        }
    }

    pub(crate) fn has_body(&self) -> bool {
        match self {
            CallableSyntaxRef::Method(m) => m.body.is_executable(),
            CallableSyntaxRef::Getter(g) => g.body.is_executable(),
            CallableSyntaxRef::Setter(s) => s.body.is_executable(),
            CallableSyntaxRef::Index(index) => index.body.is_executable(),
        }
    }

    #[allow(unused)]
    pub(crate) fn attributes(&self) -> &[telos_ast::ast::Attribute] {
        match self {
            CallableSyntaxRef::Method(m) => &m.attributes,
            CallableSyntaxRef::Getter(g) => &g.attributes,
            CallableSyntaxRef::Setter(s) => &s.attributes,
            CallableSyntaxRef::Index(i) => &i.attributes,
        }
    }

    /// Whether the source declaration carries the `const` modifier.
    pub(crate) fn is_const(&self) -> bool {
        match self {
            CallableSyntaxRef::Method(m) => m.is_const,
            CallableSyntaxRef::Getter(g) => g.is_const,
            CallableSyntaxRef::Setter(s) => s.is_const,
            CallableSyntaxRef::Index(i) => i.is_const,
        }
    }

    /// Whether the source declaration carries the `final` modifier.
    pub(crate) fn is_final(&self) -> bool {
        match self {
            CallableSyntaxRef::Method(m) => m.is_final,
            CallableSyntaxRef::Getter(g) => g.is_final,
            CallableSyntaxRef::Setter(s) => s.is_final,
            CallableSyntaxRef::Index(i) => i.is_final,
        }
    }

    /// Whether the source declaration carries the `intrinsic` modifier.
    pub(crate) fn is_intrinsic(&self) -> bool {
        match self {
            CallableSyntaxRef::Method(m) => m.is_intrinsic,
            CallableSyntaxRef::Getter(g) => g.is_intrinsic,
            CallableSyntaxRef::Setter(s) => s.is_intrinsic,
            CallableSyntaxRef::Index(i) => i.is_intrinsic,
        }
    }
}

/// Projects the source `const` modifier into the canonical static-call contract.
///
/// Every callable category maps through this one helper. Owner-kind legality
/// is checked separately once the owner resolves.
pub(crate) fn static_call_contract_for_syntax(syntax: CallableSyntaxRef<'_>) -> StaticCallContract {
    if syntax.is_const() {
        StaticCallContract::DeclaredConst
    } else {
        StaticCallContract::RuntimeOrdinary
    }
}

impl<'a> From<&'a BehaviorMember> for CallableSyntaxRef<'a> {
    fn from(member: &'a BehaviorMember) -> Self {
        match member {
            BehaviorMember::Method(m) => CallableSyntaxRef::Method(m),
            BehaviorMember::Getter(g) => CallableSyntaxRef::Getter(g),
            BehaviorMember::Setter(s) => CallableSyntaxRef::Setter(s),
            BehaviorMember::Index(i) => CallableSyntaxRef::Index(i),
        }
    }
}

pub(crate) fn callable_id_for_syntax(owner: &CallableOwnerId, syntax: CallableSyntaxRef<'_>, declared_side: DispatchSide) -> Option<CallableId> {
    match syntax {
        CallableSyntaxRef::Method(method) => {
            let slots = method
                .params
                .iter()
                .filter(|parameter| parameter.rest_mode == telos_ast::ast::RestMode::None)
                .map(|parameter| {
                    parameter
                        .label
                        .as_ref()
                        .map(|label| {
                            if label == "_" {
                                SelectorSlot::Positional
                            } else {
                                SelectorSlot::Label(label.clone())
                            }
                        })
                        .unwrap_or(SelectorSlot::Positional)
                })
                .collect::<Vec<_>>();
            let selector = Selector::method(&method.name, slots).ok()?;
            Some(CallableId::new(owner.clone(), selector, declared_side))
        }
        CallableSyntaxRef::Getter(getter) => Selector::getter(&getter.name)
            .ok()
            .map(|selector| CallableId::new(owner.clone(), selector, declared_side)),
        CallableSyntaxRef::Setter(setter) => Selector::setter(&setter.name)
            .ok()
            .map(|selector| CallableId::new(owner.clone(), selector, declared_side)),
        CallableSyntaxRef::Index(index) => {
            let slots = index
                .params
                .iter()
                .map(|parameter| {
                    parameter
                        .label
                        .as_ref()
                        .map(|label| {
                            if label == "_" {
                                SelectorSlot::Positional
                            } else {
                                SelectorSlot::Label(label.clone())
                            }
                        })
                        .unwrap_or(SelectorSlot::Positional)
                })
                .collect::<Vec<_>>();
            let selector = match &index.accessor {
                telos_ast::ast::IndexAccessor::Get => Selector::subscript_get(slots).ok()?,
                telos_ast::ast::IndexAccessor::Set { .. } => Selector::subscript_set(slots).ok()?,
            };
            Some(CallableId::new(owner.clone(), selector, declared_side))
        }
    }
}

pub(crate) fn callable_id_for_member(owner: &DeclarationId, member: &ClassMember) -> Option<CallableId> {
    if let ClassMember::Initializer(initializer) = member {
        return initializer_factory_id(owner, initializer);
    }
    let declared_side = super::declaration::member_side(member);
    let syntax = match member {
        ClassMember::Method(m) => CallableSyntaxRef::Method(m),
        ClassMember::Getter(g) => CallableSyntaxRef::Getter(g),
        ClassMember::Setter(s) => CallableSyntaxRef::Setter(s),
        ClassMember::Index(i) => CallableSyntaxRef::Index(i),
        ClassMember::Initializer(_) | ClassMember::Field(_) | ClassMember::StoredProperty(_) | ClassMember::Delegation(_) | ClassMember::TypeMember(_) => {
            return None;
        }
    };
    callable_id_for_syntax(&CallableOwnerId::Declaration(owner.clone()), syntax, declared_side)
}

/// Source-callable identity of `member` within its declaration's member list.
///
/// Repeated callable declarations of one `(owner, side, selector)` entry are
/// typed route candidates (TD-FORM-SOURCE-FIRST): the first keeps the primary
/// local id and each later one receives the next source ordinal. `member` must
/// be an element of `members` (pointer identity); a detached copy falls back to
/// the primary id.
pub(crate) fn callable_id_for_member_in(owner: &DeclarationId, members: &[ClassMember], member: &ClassMember) -> Option<CallableId> {
    let base = callable_id_for_member(owner, member)?;
    if matches!(member, ClassMember::Initializer(_)) {
        return Some(base);
    }
    let Some(index) = members.iter().position(|candidate| std::ptr::eq(candidate, member)) else {
        return Some(base);
    };
    let ordinal = members[..index]
        .iter()
        .filter(|candidate| !matches!(candidate, ClassMember::Initializer(_)))
        .filter(|candidate| callable_id_for_member(owner, candidate).is_some_and(|id| id == base))
        .count();
    Some(base.with_local(crate::identity::CallableLocalId(u32::try_from(ordinal).unwrap_or(u32::MAX))))
}

/// Source-callable identities of every member, in member order.
pub fn callable_ids_for_members(owner: &DeclarationId, members: &[ClassMember]) -> Vec<Option<CallableId>> {
    let mut seen = std::collections::HashMap::<CallableId, u32>::new();
    members
        .iter()
        .map(|member| {
            let base = callable_id_for_member(owner, member)?;
            if matches!(member, ClassMember::Initializer(_)) {
                return Some(base);
            }
            let ordinal = seen.entry(base.clone()).or_insert(0);
            let id = base.with_local(crate::identity::CallableLocalId(*ordinal));
            *ordinal += 1;
            Some(id)
        })
        .collect()
}

pub(crate) fn callable_type_annotations(member: &ClassMember) -> Vec<&telos_ast::ast::TypeAnnotation> {
    let syntax = match member {
        ClassMember::Method(method) => CallableSyntaxRef::Method(method),
        ClassMember::Getter(getter) => CallableSyntaxRef::Getter(getter),
        ClassMember::Setter(setter) => CallableSyntaxRef::Setter(setter),
        ClassMember::Index(index) => CallableSyntaxRef::Index(index),
        ClassMember::Initializer(_) | ClassMember::Field(_) | ClassMember::StoredProperty(_) | ClassMember::Delegation(_) | ClassMember::TypeMember(_) => {
            return Vec::new();
        }
    };
    callable_syntax_type_annotations(syntax)
}

pub(crate) fn callable_syntax_type_annotations(syntax: CallableSyntaxRef<'_>) -> Vec<&telos_ast::ast::TypeAnnotation> {
    fn add_parameter<'a>(annotations: &mut Vec<&'a telos_ast::ast::TypeAnnotation>, parameter: &'a ParameterDef) {
        if let Some(annotation) = parameter.type_annotation() {
            annotations.push(annotation);
        } else if let Some(lane) = parameter.rest_lane_annotation() {
            annotations.push(&lane.operand);
        }
    }

    let mut annotations = Vec::new();
    match syntax {
        CallableSyntaxRef::Method(method) => {
            for parameter in &method.params {
                add_parameter(&mut annotations, parameter);
            }
            annotations.extend(method.return_annotation.as_ref());
        }
        CallableSyntaxRef::Getter(getter) => annotations.extend(getter.return_annotation.as_ref()),
        CallableSyntaxRef::Setter(setter) => {
            add_parameter(&mut annotations, &setter.param);
            annotations.extend(setter.return_annotation.as_ref());
        }
        CallableSyntaxRef::Index(index) => {
            for parameter in &index.params {
                add_parameter(&mut annotations, parameter);
            }
            if let IndexAccessor::Set { value } = &index.accessor {
                add_parameter(&mut annotations, value);
            }
            annotations.extend(index.return_annotation.as_ref());
        }
    }
    annotations
}

pub(crate) fn annotation_has_computed_record_key(annotation: &telos_ast::ast::TypeAnnotation) -> bool {
    !crate::static_key::type_record_key_expressions(annotation, 0).is_empty()
}

fn annotation_fact(
    ctx: &mut CheckingContext<'_>,
    resolver: &dyn crate::types::annotation::TypeResolver,
    site: &TypeFormationSite,
    annotation: Option<&telos_ast::ast::TypeAnnotation>,
    missing: UnknownReason,
) -> DeclaredTypeFact {
    let Some(annotation) = annotation else {
        return DeclaredTypeFact::unknown(missing);
    };
    let mut diagnostics = Vec::new();
    let knowledge = crate::types::annotation::resolve_type_annotation(ctx.store, ctx.declarations, resolver, site, annotation, &mut diagnostics);
    ctx.publish_diagnostics(diagnostics);
    DeclaredTypeFact::from_knowledge_with_basis(&knowledge, DeclaredTypeBasis::SourceAnnotation)
}

fn parameter_fact(
    ctx: &mut CheckingContext<'_>,
    callable: &CallableId,
    index: usize,
    parameter: &ParameterDef,
    resolver: &dyn crate::types::annotation::TypeResolver,
    site: &TypeFormationSite,
    missing: UnknownReason,
) -> CallableParameterSemantic {
    let contract = if parameter.rest_mode == RestMode::None {
        let declared = match &parameter.annotation {
            Some(ParameterAnnotationSyntax::Type(ty)) => annotation_fact(ctx, resolver, site, Some(ty), missing),
            Some(ParameterAnnotationSyntax::RestLane(lane)) => {
                ctx.publish_diagnostics(vec![SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "rest lane annotation is only permitted on rest parameters",
                    lane.range,
                )]);
                DeclaredTypeFact::unknown(UnknownReason::SuppressedByInvalidCause)
            }
            None => DeclaredTypeFact::unknown(missing),
        };
        ParameterContract::Fixed(declared)
    } else {
        match &parameter.annotation {
            None => ParameterContract::Rest {
                mode: parameter.rest_mode,
                contract: RestValueContract::Unconstrained,
            },
            Some(ParameterAnnotationSyntax::Type(ann)) => {
                let mut diagnostics = Vec::new();
                let form = crate::types::annotation::resolve_type_form(ctx.store, ctx.declarations, resolver, site, ann, &mut diagnostics);
                let declared = match form {
                    TypeFormResolution::Ready(ty) => {
                        let kind = ctx.store.kind_of(ty);
                        if kind != KindId::TYPE {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                format!(
                                    "rest element contract requires a proper Type; `{}` has domain {kind:?}",
                                    ann.origin_symbol_ref().map(|s| s.root.as_str()).unwrap_or("operand")
                                ),
                                ann.range,
                            ));
                            DeclaredTypeFact::unknown(UnknownReason::SuppressedByInvalidCause)
                        } else {
                            DeclaredTypeFact::known(TypeTerm::Canonical(ty), DeclaredTypeBasis::SourceAnnotation)
                        }
                    }
                    _ => DeclaredTypeFact::unknown(missing),
                };
                ctx.publish_diagnostics(diagnostics);
                ParameterContract::Rest {
                    mode: parameter.rest_mode,
                    contract: RestValueContract::Element(declared),
                }
            }
            Some(ParameterAnnotationSyntax::RestLane(lane)) => {
                let expansion_mode = match lane.mode {
                    ExpansionMode::Positional => RestMode::Positional,
                    ExpansionMode::Labeled => RestMode::Labeled,
                    ExpansionMode::Complete => RestMode::Complete,
                };
                if expansion_mode != parameter.rest_mode {
                    ctx.publish_diagnostics(vec![SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "rest parameter mode and lane annotation mode do not match",
                        lane.range,
                    )]);
                    ParameterContract::Rest {
                        mode: parameter.rest_mode,
                        contract: RestValueContract::Invalid(UnknownReason::SuppressedByInvalidCause),
                    }
                } else {
                    let mut diagnostics = Vec::new();
                    let form = crate::types::annotation::resolve_type_form(ctx.store, ctx.declarations, resolver, site, &lane.operand, &mut diagnostics);
                    let lane_id = match form {
                        TypeFormResolution::Ready(operand_ty) => {
                            let projected = if let Some(proper) = ctx.store.project_proper_rest_pack(operand_ty, parameter.rest_mode) {
                                proper
                            } else {
                                match parameter.rest_mode {
                                    RestMode::Positional => ctx.store.project_positionals(operand_ty),
                                    RestMode::Labeled => ctx.store.project_labeled(operand_ty),
                                    RestMode::Complete => ctx.store.project_complete(operand_ty),
                                    RestMode::None => unreachable!(),
                                }
                            };
                            match projected {
                                Ok(p) => Some(p),
                                // Whole-pack lane: `***xs: ***A` where `A` is an abstract proper
                                // type (a parameter or projection bounded by a Pack top). The lane
                                // keeps the proper type itself; the binding has type `A` and call
                                // sites relate the captured Pack type to `A`.
                                Err(_) if ctx.store.is_abstract_whole_pack_operand(operand_ty) => {
                                    if is_bounded_by_pack_top(ctx, site, operand_ty, parameter.rest_mode) {
                                        Some(operand_ty)
                                    } else {
                                        diagnostics.push(SemanticDiagnostic::error_in(
                                            ctx.current_module.clone(),
                                            DiagnosticCode::AnnotationUnsupported,
                                            "whole-pack rest lane operand requires a `where ... <: Pack<***: Any>` bound",
                                            lane.range,
                                        ));
                                        None
                                    }
                                }
                                Err(err) => {
                                    diagnostics.push(SemanticDiagnostic::error_in(
                                        ctx.current_module.clone(),
                                        DiagnosticCode::AnnotationUnsupported,
                                        format!("failed to project {:?}: {err}", parameter.rest_mode),
                                        lane.range,
                                    ));
                                    None
                                }
                            }
                        }
                        _ => None,
                    };
                    ctx.publish_diagnostics(diagnostics);
                    match lane_id {
                        Some(lane_ty) => ParameterContract::Rest {
                            mode: parameter.rest_mode,
                            contract: RestValueContract::Lane(lane_ty),
                        },
                        None => ParameterContract::Rest {
                            mode: parameter.rest_mode,
                            contract: RestValueContract::Invalid(UnknownReason::SuppressedByInvalidCause),
                        },
                    }
                }
            }
        }
    };

    let mut semantic = CallableParameterSemantic::new(
        CallableParameterId::new(callable.clone(), index as u32),
        parameter.name.clone(),
        contract.declared_type(),
    )
    .with_contract(contract)
    .with_source(crate::diagnostic::SemanticSourceSpan::new(
        ctx.current_module.clone(),
        parameter.name_range.unwrap_or(parameter.range),
    ));

    if let Some(label) = &parameter.label {
        semantic = semantic.with_label(label.clone());
    }

    semantic
}

pub(crate) fn declaration_type_level_bindings_for_side(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    _side: DispatchSide,
) -> HashMap<String, crate::types::annotation::TypeLevelBinding> {
    declaration_type_level_bindings(ctx, owner)
}

fn declaration_type_level_bindings(ctx: &mut CheckingContext<'_>, owner: &DeclarationId) -> HashMap<String, crate::types::annotation::TypeLevelBinding> {
    let parameter_ids = ctx
        .declaration_generic_signature(owner)
        .map(|signature| signature.parameters.to_vec())
        .unwrap_or_default();
    let parameters = parameter_ids
        .into_iter()
        .map(|parameter_id| {
            let data = ctx.store.type_parameter(parameter_id);
            (data.name.to_string(), parameter_id)
        })
        .collect::<Vec<_>>();
    parameters
        .into_iter()
        .map(|(name, parameter_id)| (name, type_level_binding_for_parameter(ctx.store, parameter_id)))
        .collect()
}

pub(crate) fn field_id_for_member(owner: &DeclarationId, member: &ClassMember) -> Option<FieldId> {
    match member {
        ClassMember::Field(field) => Some(FieldId::new(owner.clone(), field.name.clone(), super::declaration::member_side(member))),
        ClassMember::StoredProperty(property) => Some(stored_property_backing_field_id(owner, property)),
        _ => None,
    }
}

/// Forms the one canonical backing-field identity from stored-property syntax.
fn stored_property_backing_field_id(owner: &DeclarationId, property: &telos_ast::ast::StoredPropertyDef) -> FieldId {
    use telos_ast::ast::PropertyBackingSyntax;
    let name = match &property.backing {
        PropertyBackingSyntax::Implicit => format!("_{}", property.name),
        PropertyBackingSyntax::Existing { field, .. } | PropertyBackingSyntax::Fused { field, .. } => field.clone(),
    };
    FieldId::new(owner.clone(), name, super::declaration::syntax_side(property.side))
}

/// Builds the canonical class-side factory identity declared by an initializer.
pub(crate) fn initializer_factory_id(owner: &DeclarationId, initializer: &InitializerDef) -> Option<CallableId> {
    let name = match &initializer.factory {
        InitializerFactorySyntax::Primary { .. } => "call",
        InitializerFactorySyntax::Named { name, .. } => name,
    };
    let slots = initializer
        .params
        .iter()
        .filter(|parameter| parameter.rest_mode == RestMode::None)
        .map(|parameter| {
            parameter
                .label
                .as_ref()
                .filter(|label| label.as_str() != "_")
                .map_or(SelectorSlot::Positional, |label| SelectorSlot::Label(label.clone()))
        })
        .collect::<Vec<_>>();
    Some(CallableId::new(owner.clone(), Selector::method(name, slots).ok()?, DispatchSide::Class))
}

/// Returns the paired instance-side body identity for one source initializer.
pub(crate) fn initializer_body_id(owner: &DeclarationId, initializer: &InitializerDef) -> Option<CallableId> {
    let factory = initializer_factory_id(owner, initializer)?;
    let name = match &factory.selector.base {
        telos_common::selector::SelectorBase::Named(name) => name.as_str(),
        telos_common::selector::SelectorBase::Subscript => return None,
    };
    let selector = Selector::method(format!("init {name}"), factory.selector.slots.to_vec()).ok()?;
    Some(CallableId::new(owner.clone(), selector, DispatchSide::Instance))
}

/// Forms the canonical constructor factory declaration contract directly from `InitializerDef`.
pub(crate) fn semantic_contract_for_initializer(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    initializer: &InitializerDef,
) -> Option<crate::signature::CallableDeclarationContract> {
    let callable = initializer_factory_id(owner, initializer)?;
    let type_parameters = declaration_type_level_bindings_for_side(ctx, owner, DispatchSide::Class);
    let parent_resolver = ctx.resolver.clone();
    let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters,
    };
    let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), owner.clone(), DispatchSide::Class));
    let generic_signature = resolve_callable_local_generics(
        ctx,
        &declaration_resolver,
        &formation_site,
        &callable,
        &initializer.generic_parameters,
        initializer.where_clause.as_ref(),
        initializer.range,
        "initializer",
    );
    let member_site = formation_site.clone().with_generic_evidence(compose_signature_evidence(
        ctx,
        &formation_site,
        owner,
        generic_signature.as_ref(),
        initializer.range,
    )?);
    let initializer_type_parameters = generic_signature
        .as_ref()
        .map(|signature| signature.parameters.to_vec())
        .unwrap_or_default()
        .into_iter()
        .map(|parameter_id| {
            let name = ctx.store.type_parameter(parameter_id).name.to_string();
            let binding = type_level_binding_for_parameter(ctx.store, parameter_id);
            (name, binding)
        })
        .collect();
    let resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &declaration_resolver,
        type_parameters: initializer_type_parameters,
    };
    let parameters = initializer
        .params
        .iter()
        .enumerate()
        .map(|(index, parameter)| parameter_fact(ctx, &callable, index, parameter, &resolver, &member_site, UnknownReason::NoTypeEvidence))
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let self_type = ctx.store.self_type(crate::types::parameter::SelfTypeTerm {
        owner: owner.clone(),
        side: DispatchSide::Class,
        role: crate::types::parameter::SelfRole::InstanceType,
    });
    let knowledge = TypeKnowledge::established(self_type, EvidenceOrigin::ConstructorSemantics);
    let source = crate::diagnostic::SemanticSourceSpan::new(ctx.current_module.clone(), initializer.range);
    Some(crate::signature::CallableDeclarationContract {
        callable: callable.clone(),
        owner: owner.clone(),
        side: DispatchSide::Class,
        selector: callable.selector.clone(),
        generics: generic_signature,
        parameters,
        declared_return: DeclaredTypeFact::from_knowledge_with_basis(&knowledge, DeclaredTypeBasis::ConstructorSemantics),
        source: Some(source),
        implementation: initializer.implementation,
        native_id: None,
        effects: telos_native_meta::EffectSpec::Unknown,
        raises: telos_native_meta::RaisesSpec::Unknown,
        flow: telos_native_meta::ReturnFlowSpec::Value,
        lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
        static_call_contract: StaticCallContract::RuntimeOrdinary,
        is_final: false,
        is_intrinsic: false,
    })
}

pub(crate) fn semantic_signature_for_initializer(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    initializer: &InitializerDef,
) -> Option<CallableSemanticSignature> {
    semantic_contract_for_initializer(ctx, owner, initializer).map(|contract| contract.to_initial_effective_signature())
}

pub(crate) fn semantic_field_signature_for_member(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    member: &ClassMember,
) -> Option<FieldSemanticSignature> {
    semantic_field_signature_for_member_with_initializer_mode(ctx, owner, member, StoredPropertyInitializerMode::Ignore)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StoredPropertyInitializerMode {
    Ignore,
    Infer,
    DependenciesOnly,
}

/// Builds a field signature, optionally using an unannotated stored property's
/// default expression as its canonical type evidence.
#[allow(unused)]
pub(crate) fn semantic_field_signature_for_member_with_initializer_inference(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    member: &ClassMember,
    infer_stored_property_initializer: bool,
) -> Option<FieldSemanticSignature> {
    semantic_field_signature_for_member_with_initializer_mode(
        ctx,
        owner,
        member,
        if infer_stored_property_initializer {
            StoredPropertyInitializerMode::Infer
        } else {
            StoredPropertyInitializerMode::Ignore
        },
    )
}

/// Analyzes an unannotated stored property's initializer for semantic
/// dependencies while deliberately keeping its published field type unknown.
pub(crate) fn semantic_field_signature_for_member_with_initializer_dependencies(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    member: &ClassMember,
) -> Option<FieldSemanticSignature> {
    semantic_field_signature_for_member_with_initializer_mode(ctx, owner, member, StoredPropertyInitializerMode::DependenciesOnly)
}

pub(crate) fn semantic_field_signature_for_member_with_initializer_mode(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    member: &ClassMember,
    initializer_mode: StoredPropertyInitializerMode,
) -> Option<FieldSemanticSignature> {
    if let ClassMember::StoredProperty(property) = member {
        if matches!(&property.backing, telos_ast::ast::PropertyBackingSyntax::Existing { .. }) {
            return None;
        }
        let field = field_id_for_member(owner, member)?;
        let side = field.side;
        let declaration_type_parameters = declaration_type_level_bindings_for_side(ctx, owner, side);
        let parent_resolver = ctx.resolver.clone();
        let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
            parent: &parent_resolver,
            type_parameters: declaration_type_parameters,
        };
        let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), owner.clone(), side));
        let declared_type = if let Some(annotation) = property.annotation.as_ref() {
            let evidence = compose_signature_evidence(ctx, &formation_site, owner, None, annotation.range)?;
            let formation_site = formation_site.with_generic_evidence(evidence);
            annotation_fact(
                ctx,
                &declaration_resolver,
                &formation_site,
                Some(annotation),
                UnknownReason::UnannotatedDeclaration,
            )
        } else if initializer_mode == StoredPropertyInitializerMode::Infer
            && let Some(initializer) = property.default.as_ref()
        {
            let old_class = ctx.current_class.replace(owner.clone());
            let old_side = std::mem::replace(&mut ctx.current_side, side);
            let knowledge = super::expression::synthesize_expr(ctx, initializer);
            ctx.current_class = old_class;
            ctx.current_side = old_side;
            DeclaredTypeFact::from_knowledge_with_basis(&knowledge, DeclaredTypeBasis::InitializerInference)
        } else {
            if initializer_mode == StoredPropertyInitializerMode::DependenciesOnly
                && let Some(initializer) = property.default.as_ref()
            {
                let old_class = ctx.current_class.replace(owner.clone());
                let old_side = std::mem::replace(&mut ctx.current_side, side);
                let _ = super::expression::synthesize_expr(ctx, initializer);
                ctx.current_class = old_class;
                ctx.current_side = old_side;
            }
            annotation_fact(ctx, &declaration_resolver, &formation_site, None, UnknownReason::UnannotatedDeclaration)
        };
        let mutable = match &property.backing {
            telos_ast::ast::PropertyBackingSyntax::Implicit => property.writable,
            telos_ast::ast::PropertyBackingSyntax::Fused { mutable, .. } => *mutable,
            telos_ast::ast::PropertyBackingSyntax::Existing { .. } => unreachable!("existing backing returned above"),
        };
        return Some(FieldSemanticSignature {
            field,
            owner: owner.clone(),
            side,
            name: field_id_for_member(owner, member)?.name.clone(),
            mutable,
            declared_type,
            source: None,
        });
    }
    let ClassMember::Field(field) = member else { return None };
    let field_id = field_id_for_member(owner, member)?;
    let side = field_id.side;
    let declaration_type_parameters = declaration_type_level_bindings_for_side(ctx, owner, side);
    let parent_resolver = ctx.resolver.clone();
    let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: declaration_type_parameters,
    };
    let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), owner.clone(), side));
    // Field annotations use the same lexical owner constraints as callable
    // annotations. The type-parameter bindings alone cannot resolve associated
    // members of a constrained parameter.
    let formation_site = if let Some(annotation) = field.annotation.as_ref() {
        let evidence = compose_signature_evidence(ctx, &formation_site, owner, None, annotation.range)?;
        formation_site.with_generic_evidence(evidence)
    } else {
        formation_site
    };
    let declared_type = annotation_fact(
        ctx,
        &declaration_resolver,
        &formation_site,
        field.annotation.as_ref(),
        UnknownReason::UnannotatedDeclaration,
    );
    Some(FieldSemanticSignature {
        field: field_id,
        owner: owner.clone(),
        side,
        name: field.name.clone().into(),
        mutable: field.mutable,
        declared_type,
        source: None,
    })
}

pub(crate) fn project_field_signature(signature: &FieldSemanticSignature) -> TypeKnowledge {
    signature.declared_type.to_knowledge()
}

#[allow(dead_code)]
pub(crate) fn semantic_signature_for_syntax(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    let declaration_owner = owner.declaration();
    let formation_side = declared_side;
    let declaration_type_parameters = declaration_type_level_bindings_for_side(ctx, declaration_owner, formation_side);
    let parent_resolver = ctx.resolver.clone();
    let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: declaration_type_parameters,
    };
    semantic_signature_for_syntax_with_resolver(ctx, owner, &declaration_resolver, syntax, declared_side)
}

#[allow(dead_code)]
pub(crate) fn semantic_signature_for_syntax_with_resolver(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    declaration_resolver: &dyn crate::types::annotation::TypeResolver,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    let declaration_owner = owner.declaration().clone();
    semantic_signature_for_syntax_with_owner(ctx, owner, &declaration_owner, declaration_resolver, syntax, declared_side)
}

/// Builds an inherent-impl member signature whose annotations are formed under
/// the impl's own `where` clauses (`impl<A> T<A> where A <: Pack<***: Any>`).
///
/// The impl's parameters are distinct from the target declaration's, so the
/// declaration owner's constraints alone cannot bound an impl parameter; the
/// impl evidence is layered under the member's formation site.
#[allow(dead_code)]
pub(crate) fn semantic_signature_for_impl_member_syntax(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    impl_resolver: &dyn crate::types::annotation::TypeResolver,
    impl_signature: Option<&crate::types::parameter::GenericSignature>,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    let callable = callable_id_for_syntax(owner, syntax, declared_side)?;
    semantic_signature_for_impl_member_syntax_as(ctx, owner, impl_resolver, impl_signature, None, callable, syntax, declared_side)
}

/// Builds an inherent-impl signature under an exact source-callable identity.
/// Repeated members of one dispatch entry use distinct local ordinals so typed
/// route arms survive signature publication and artifact transport.
#[allow(clippy::too_many_arguments)]
pub(crate) fn semantic_signature_for_impl_member_syntax_as(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    impl_resolver: &dyn crate::types::annotation::TypeResolver,
    impl_signature: Option<&crate::types::parameter::GenericSignature>,
    self_type_override: Option<crate::types::id::TypeId>,
    callable: CallableId,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    let declaration_owner = owner.declaration().clone();
    let mut formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), declaration_owner.clone(), declared_side));
    if let Some(self_type) = self_type_override {
        formation_site = formation_site.with_self_type_override(self_type);
    }
    if let Some(impl_signature) = impl_signature.filter(|signature| !signature.constraints.is_empty()) {
        let empty_surfaces = crate::traits::TraitSurfaceTable::default();
        let trait_surfaces = ctx
            .conformance_semantics
            .map(|v| v.trait_surfaces)
            .or(ctx.trait_surface_table)
            .unwrap_or(&empty_surfaces);
        let evidence = crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
            &impl_signature.constraints,
            impl_signature.owner.clone(),
            trait_surfaces,
        )
        .map_err(|error| report_signature_evidence_error(ctx, error, syntax.range()))
        .ok()?;
        formation_site = formation_site.with_generic_evidence(evidence);
    }
    contract_for_callable_syntax(ctx, callable, &declaration_owner, impl_resolver, &formation_site, syntax)
        .map(|contract| contract.to_initial_effective_signature())
}

/// Builds a callable signature with an explicit nominal/presentation owner.
///
/// Conformance witnesses use a conformance-owned [`CallableId`], but the
/// existing signature product still carries a declaration owner for receiver
/// and presentation projections. Keeping that input explicit prevents the
/// conformance owner from being mistaken for a lexical declaration owner.
#[allow(dead_code)]
pub(crate) fn semantic_signature_for_syntax_with_owner(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    declaration_owner: &DeclarationId,
    declaration_resolver: &dyn crate::types::annotation::TypeResolver,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    let formation_side = declared_side;
    let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), declaration_owner.clone(), formation_side));
    semantic_signature_for_syntax_with_owner_and_site(ctx, owner, declaration_owner, declaration_resolver, &formation_site, syntax, declared_side)
}

fn is_bounded_by_pack_top(ctx: &mut CheckingContext<'_>, site: &TypeFormationSite, operand_ty: crate::types::id::TypeId, mode: RestMode) -> bool {
    let any_ty = ctx.store.nominal_type(ctx.core_ids.any.clone());
    let (pos_rem, lab_rem) = match mode {
        RestMode::Positional => (
            crate::types::store::AnonymousTupleRemainder::Typed(any_ty),
            crate::types::store::AnonymousTupleRemainder::None,
        ),
        RestMode::Labeled => (
            crate::types::store::AnonymousTupleRemainder::None,
            crate::types::store::AnonymousTupleRemainder::Typed(any_ty),
        ),
        RestMode::Complete | RestMode::None => (
            crate::types::store::AnonymousTupleRemainder::Typed(any_ty),
            crate::types::store::AnonymousTupleRemainder::Typed(any_ty),
        ),
    };
    let tuple_top = ctx.store.open_tuple(Box::new([]), pos_rem, lab_rem);
    let Ok(pack_top) = ctx.store.open_pack(Box::new([]), pos_rem, lab_rem) else {
        return false;
    };
    let constraints = site.generic_evidence.as_ref().map(|env| env.constraints()).unwrap_or(&[]);
    let mut visited = std::collections::HashSet::new();
    let mut queue = std::collections::VecDeque::from([operand_ty]);
    while let Some(ty) = queue.pop_front() {
        if !visited.insert(ty) {
            continue;
        }
        if ctx
            .check_knowledge_against_type(&TypeKnowledge::established(ty, EvidenceOrigin::DeclarationSemantics), tuple_top)
            .is_proven()
            || ctx
                .check_knowledge_against_type(&TypeKnowledge::established(ty, EvidenceOrigin::DeclarationSemantics), pack_top)
                .is_proven()
        {
            return true;
        }
        for constraint in constraints {
            if let crate::types::parameter::GenericConstraint::Subtype {
                lower: crate::types::parameter::TypeTerm::Canonical(lower),
                upper: crate::types::parameter::TypeTerm::Canonical(upper),
            } = constraint
            {
                let matches_lower = *lower == ty
                    || site
                        .generic_evidence
                        .as_ref()
                        .is_some_and(|env| env.are_types_equivalent(ctx.store, *lower, ty).is_proven());
                if matches_lower {
                    queue.push_back(*upper);
                }
            }
        }
    }
    false
}

/// Composes the evidence a member signature is formed under: any evidence the
/// formation site already carries (an inherent or conformance impl's
/// `where` clauses over its own parameters), the declaration owner's
/// constraints, and the callable's local generic constraints.
fn compose_signature_evidence(
    ctx: &mut CheckingContext<'_>,
    site: &TypeFormationSite,
    declaration_owner: &DeclarationId,
    generic_signature: Option<&crate::types::parameter::GenericSignature>,
    range: SourceRange,
) -> Option<crate::generic_evidence::GenericEvidenceEnvironment> {
    use crate::generic_evidence::GenericEvidenceEnvironment;

    let empty_surfaces = crate::traits::TraitSurfaceTable::default();
    let trait_surfaces = ctx
        .conformance_semantics
        .map(|v| v.trait_surfaces)
        .or(ctx.trait_surface_table)
        .unwrap_or(&empty_surfaces);

    let evidence = (|| {
        let method_env = generic_signature
            .map(|generics| GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), trait_surfaces))
            .transpose()?
            .unwrap_or_default();
        let owner_env = ctx
            .declaration_generic_signature(declaration_owner)
            .map(|signature| GenericEvidenceEnvironment::try_from_constraints(&signature.constraints, signature.owner.clone(), trait_surfaces))
            .transpose()?
            .unwrap_or_default();
        let composed = owner_env.try_compose(&method_env, trait_surfaces)?;
        match site.generic_evidence.as_ref() {
            Some(base) => base.try_compose(&composed, trait_surfaces),
            None => Ok(composed),
        }
    })();
    evidence.map_err(|error| report_signature_evidence_error(ctx, error, range)).ok()
}

fn report_signature_evidence_error(ctx: &mut CheckingContext<'_>, error: crate::generic_evidence::GenericEvidenceLayoutError, range: SourceRange) {
    use crate::generic_evidence::GenericEvidenceLayoutError;

    let (code, message) = match error {
        GenericEvidenceLayoutError::SlotCapacityExceeded(slot) => (
            DiagnosticCode::AnalysisBudgetExceeded,
            format!("cannot form this callable signature because generic evidence exceeds the 65536-slot limit at slot {slot}"),
        ),
        GenericEvidenceLayoutError::MissingTraitParameterForm(parameter) => (
            DiagnosticCode::AnalysisInternalFailure,
            format!("cannot form this callable signature because generic evidence references missing trait parameter form {parameter:?}"),
        ),
    };
    ctx.publish_diagnostics([SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range)]);
}

pub(crate) fn semantic_contract_for_syntax_with_owner_and_site(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    declaration_owner: &DeclarationId,
    declaration_resolver: &dyn crate::types::annotation::TypeResolver,
    formation_site: &TypeFormationSite,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<crate::signature::CallableDeclarationContract> {
    let callable = callable_id_for_syntax(owner, syntax, declared_side)?;
    contract_for_callable_syntax(ctx, callable, declaration_owner, declaration_resolver, formation_site, syntax)
}

pub(crate) fn semantic_signature_for_syntax_with_owner_and_site(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    declaration_owner: &DeclarationId,
    declaration_resolver: &dyn crate::types::annotation::TypeResolver,
    formation_site: &TypeFormationSite,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    semantic_contract_for_syntax_with_owner_and_site(ctx, owner, declaration_owner, declaration_resolver, formation_site, syntax, declared_side)
        .map(|contract| contract.to_initial_effective_signature())
}

/// Builds the canonical declaration contract for one source callable whose
/// identity has already been derived. Callers own identity construction, so a
/// syntax form that is shared by several selector kinds (for example a module
/// getter and a zero-argument method) keeps its own selector.
fn contract_for_callable_syntax(
    ctx: &mut CheckingContext<'_>,
    callable: CallableId,
    declaration_owner: &DeclarationId,
    declaration_resolver: &dyn crate::types::annotation::TypeResolver,
    formation_site: &TypeFormationSite,
    syntax: CallableSyntaxRef<'_>,
) -> Option<crate::signature::CallableDeclarationContract> {
    let (generics, parameters, declared_return) = match syntax {
        CallableSyntaxRef::Method(method) => {
            let generic_signature = resolve_callable_local_generics(
                ctx,
                declaration_resolver,
                formation_site,
                &callable,
                &method.generic_parameters,
                method.where_clause.as_ref(),
                method.range,
                "method",
            );
            let member_site = formation_site.clone().with_generic_evidence(compose_signature_evidence(
                ctx,
                formation_site,
                declaration_owner,
                generic_signature.as_ref(),
                method.range,
            )?);
            let method_type_parameters = generic_signature
                .as_ref()
                .map(|signature| signature.parameters.to_vec())
                .unwrap_or_default()
                .into_iter()
                .map(|parameter_id| {
                    let name = ctx.store.type_parameter(parameter_id).name.to_string();
                    (name, parameter_id)
                })
                .collect::<Vec<_>>()
                .into_iter()
                .map(|(name, parameter_id)| (name, type_level_binding_for_parameter(ctx.store, parameter_id)))
                .collect();
            let method_resolver = crate::types::annotation::ScopedTypeResolver {
                parent: declaration_resolver,
                type_parameters: method_type_parameters,
            };
            let parameters = method
                .params
                .iter()
                .enumerate()
                .map(|(index, parameter)| parameter_fact(ctx, &callable, index, parameter, &method_resolver, &member_site, UnknownReason::NoTypeEvidence))
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let declared_return = annotation_fact(
                ctx,
                &method_resolver,
                &member_site,
                method.return_annotation.as_ref(),
                UnknownReason::UnannotatedDeclaration,
            );
            (generic_signature, parameters, declared_return)
        }
        CallableSyntaxRef::Getter(getter) => {
            let generic_signature = resolve_callable_local_generics(
                ctx,
                declaration_resolver,
                formation_site,
                &callable,
                &getter.generic_parameters,
                getter.where_clause.as_ref(),
                getter.range,
                "getter",
            );
            let member_site = formation_site.clone().with_generic_evidence(compose_signature_evidence(
                ctx,
                formation_site,
                declaration_owner,
                generic_signature.as_ref(),
                getter.range,
            )?);
            let getter_type_parameters = generic_signature
                .as_ref()
                .map(|signature| signature.parameters.to_vec())
                .unwrap_or_default()
                .into_iter()
                .map(|parameter_id| {
                    let name = ctx.store.type_parameter(parameter_id).name.to_string();
                    (name, parameter_id)
                })
                .collect::<Vec<_>>()
                .into_iter()
                .map(|(name, parameter_id)| (name, type_level_binding_for_parameter(ctx.store, parameter_id)))
                .collect();
            let getter_resolver = crate::types::annotation::ScopedTypeResolver {
                parent: declaration_resolver,
                type_parameters: getter_type_parameters,
            };
            (
                generic_signature,
                Vec::<CallableParameterSemantic>::new().into_boxed_slice(),
                annotation_fact(
                    ctx,
                    &getter_resolver,
                    &member_site,
                    getter.return_annotation.as_ref(),
                    UnknownReason::UnannotatedDeclaration,
                ),
            )
        }
        CallableSyntaxRef::Setter(setter) => {
            let generic_signature = resolve_callable_local_generics(
                ctx,
                declaration_resolver,
                formation_site,
                &callable,
                &setter.generic_parameters,
                setter.where_clause.as_ref(),
                setter.range,
                "setter",
            );
            let member_site = formation_site.clone().with_generic_evidence(compose_signature_evidence(
                ctx,
                formation_site,
                declaration_owner,
                generic_signature.as_ref(),
                setter.range,
            )?);
            let setter_type_parameters = generic_signature
                .as_ref()
                .map(|signature| signature.parameters.to_vec())
                .unwrap_or_default()
                .into_iter()
                .map(|parameter_id| {
                    let name = ctx.store.type_parameter(parameter_id).name.to_string();
                    (name, type_level_binding_for_parameter(ctx.store, parameter_id))
                })
                .collect();
            let setter_resolver = crate::types::annotation::ScopedTypeResolver {
                parent: declaration_resolver,
                type_parameters: setter_type_parameters,
            };
            let parameter = parameter_fact(
                ctx,
                &callable,
                0,
                &setter.param,
                &setter_resolver,
                &member_site,
                UnknownReason::UnannotatedDeclaration,
            );
            let unit = TypeKnowledge::established(ctx.store.unit(), EvidenceOrigin::DeclarationSemantics);
            (
                generic_signature,
                vec![parameter].into_boxed_slice(),
                DeclaredTypeFact::from_knowledge_with_basis(&unit, DeclaredTypeBasis::DeclarationSemantics),
            )
        }
        CallableSyntaxRef::Index(index) => {
            let generic_signature = resolve_callable_local_generics(
                ctx,
                declaration_resolver,
                formation_site,
                &callable,
                &index.generic_parameters,
                index.where_clause.as_ref(),
                index.range,
                "index member",
            );
            let member_site = formation_site.clone().with_generic_evidence(compose_signature_evidence(
                ctx,
                formation_site,
                declaration_owner,
                generic_signature.as_ref(),
                index.range,
            )?);
            let index_type_parameters = generic_signature
                .as_ref()
                .map(|signature| signature.parameters.to_vec())
                .unwrap_or_default()
                .into_iter()
                .map(|parameter_id| {
                    let name = ctx.store.type_parameter(parameter_id).name.to_string();
                    (name, type_level_binding_for_parameter(ctx.store, parameter_id))
                })
                .collect();
            let index_resolver = crate::types::annotation::ScopedTypeResolver {
                parent: declaration_resolver,
                type_parameters: index_type_parameters,
            };
            let mut parameters = index
                .params
                .iter()
                .enumerate()
                .map(|(parameter_index, parameter)| {
                    parameter_fact(
                        ctx,
                        &callable,
                        parameter_index,
                        parameter,
                        &index_resolver,
                        &member_site,
                        UnknownReason::NoTypeEvidence,
                    )
                })
                .collect::<Vec<_>>();
            let declared_return = match &index.accessor {
                telos_ast::ast::IndexAccessor::Get => annotation_fact(
                    ctx,
                    &index_resolver,
                    &member_site,
                    index.return_annotation.as_ref(),
                    UnknownReason::NoTypeEvidence,
                ),
                telos_ast::ast::IndexAccessor::Set { value } => {
                    let value_semantic = parameter_fact(
                        ctx,
                        &callable,
                        parameters.len(),
                        value,
                        &index_resolver,
                        &member_site,
                        UnknownReason::NoTypeEvidence,
                    );
                    let result = if index.return_annotation.is_some() {
                        annotation_fact(
                            ctx,
                            &index_resolver,
                            &member_site,
                            index.return_annotation.as_ref(),
                            UnknownReason::NoTypeEvidence,
                        )
                    } else {
                        value_semantic.declared_type.clone()
                    };
                    parameters.push(value_semantic);
                    result
                }
            };
            (generic_signature, parameters.into_boxed_slice(), declared_return)
        }
    };

    let implementation = syntax.implementation();

    Some(crate::signature::CallableDeclarationContract {
        callable: callable.clone(),
        owner: declaration_owner.clone(),
        side: callable.side,
        selector: callable.selector.clone(),
        generics,
        parameters,
        declared_return,
        source: Some(crate::diagnostic::SemanticSourceSpan::new(ctx.current_module.clone(), syntax.range())),
        implementation,
        native_id: None,
        effects: telos_native_meta::EffectSpec::Unknown,
        raises: telos_native_meta::RaisesSpec::Unknown,
        flow: telos_native_meta::ReturnFlowSpec::Value,
        lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
        static_call_contract: static_call_contract_for_syntax(syntax),
        is_final: syntax.is_final(),
        is_intrinsic: syntax.is_intrinsic(),
    })
}

/// Builds the canonical signature for one accepted, receiverless module function.
///
/// Identity comes from [`callable_id_for_function`], so the getter and
/// zero-argument method forms stay distinct. The formation site is
/// [`TypeFormationSite::module`], which carries no `Self` term: a module
/// function has no receiver for `Self` to denote. Bodies are not checked here.
#[allow(unused)]
pub(crate) fn semantic_signature_for_module_function(ctx: &mut CheckingContext<'_>, function: &FunctionDef) -> Option<CallableSemanticSignature> {
    let callable = callable_id_for_function(ctx.current_module.clone(), function)?;
    semantic_signature_for_module_function_as(ctx, function, callable)
}

/// Builds the canonical module-function declaration contract keyed by an exact
/// source-callable identity (typed route arms of one entry stay distinct).
pub(crate) fn semantic_contract_for_module_function_as(
    ctx: &mut CheckingContext<'_>,
    function: &FunctionDef,
    callable: CallableId,
) -> Option<crate::signature::CallableDeclarationContract> {
    let module = ctx.current_module.clone();
    let holder = callable.declaration_owner().clone();
    let parent_resolver = ctx.resolver.clone();
    let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: HashMap::new(),
    };
    let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::module(module));
    let contract = contract_for_callable_syntax(
        ctx,
        callable,
        &holder,
        &declaration_resolver,
        &formation_site,
        CallableSyntaxRef::from(&function.behavior),
    )?;
    if contract.static_call_contract == crate::signature::StaticCallContract::DeclaredConst
        && contract.implementation == telos_common::modifier::ImplementationKind::Native
    {
        super::declaration::validate_const_native(ctx, &contract.callable, function.range());
    }
    Some(contract)
}

/// Builds the canonical module-function signature keyed by an exact
/// source-callable identity (typed route arms of one entry stay distinct).
pub(crate) fn semantic_signature_for_module_function_as(
    ctx: &mut CheckingContext<'_>,
    function: &FunctionDef,
    callable: CallableId,
) -> Option<CallableSemanticSignature> {
    semantic_contract_for_module_function_as(ctx, function, callable).map(|contract| contract.to_initial_effective_signature())
}

pub(crate) fn semantic_signature_for_conformance_syntax(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    target_owner: &DeclarationId,
    impl_signature: Option<&crate::types::parameter::GenericSignature>,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), target_owner.clone(), declared_side));
    semantic_signature_for_conformance_syntax_with_site(ctx, owner, target_owner, impl_signature, &formation_site, syntax, declared_side)
}

pub(crate) fn semantic_signature_for_conformance_syntax_with_site(
    ctx: &mut CheckingContext<'_>,
    owner: &CallableOwnerId,
    target_owner: &DeclarationId,
    impl_signature: Option<&crate::types::parameter::GenericSignature>,
    formation_site: &TypeFormationSite,
    syntax: CallableSyntaxRef<'_>,
    declared_side: DispatchSide,
) -> Option<CallableSemanticSignature> {
    let type_parameters = impl_signature
        .map(|signature| {
            signature
                .parameters
                .iter()
                .map(|&parameter| {
                    let name = ctx.store.type_parameter(parameter).name.to_string();
                    (name, type_level_binding_for_parameter(ctx.store, parameter))
                })
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    let parent = ctx.resolver.clone();
    let resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent,
        type_parameters,
    };
    semantic_signature_for_syntax_with_owner_and_site(ctx, owner, target_owner, &resolver, formation_site, syntax, declared_side)
}

#[allow(clippy::too_many_arguments)]
fn resolve_callable_local_generics(
    ctx: &mut CheckingContext<'_>,
    declaration_resolver: &dyn crate::types::annotation::TypeResolver,
    formation_site: &TypeFormationSite,
    callable: &CallableId,
    generic_parameters: &[telos_ast::ast::GenericParameterSyntax],
    where_clause: Option<&telos_ast::ast::WhereClauseSyntax>,
    range: SourceRange,
    callable_kind: &str,
) -> Option<crate::types::parameter::GenericSignature> {
    let has_where_constraints = where_clause.is_some_and(|clause| !clause.constraints.is_empty());
    if generic_parameters.is_empty() && !has_where_constraints {
        return None;
    }

    let mut diagnostics = Vec::new();
    let signature = crate::types::annotation::resolve_generic_signature(
        ctx.store,
        ctx.declarations,
        declaration_resolver,
        formation_site,
        TypeParameterOwner::Callable(callable.clone()),
        crate::types::annotation::GenericBinderSite::Callable,
        generic_parameters,
        where_clause,
        &mut diagnostics,
    );
    let signature = match signature {
        TypeFormationOutcome::Ready(signature) => Some(signature),
        TypeFormationOutcome::Dynamic => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                format!("generic {callable_kind} signature depends on a dynamic type-form boundary"),
                range,
            ));
            None
        }
        TypeFormationOutcome::Missing(reason) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                format!("generic {callable_kind} signature publication missing: {reason:?}"),
                range,
            ));
            None
        }
        TypeFormationOutcome::Unresolved(_) | TypeFormationOutcome::Invalid(_) => None,
        TypeFormationOutcome::Blocked(reason) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnalysisBlocked,
                format!("generic {callable_kind} signature publication blocked: {reason:?}"),
                range,
            ));
            None
        }
        TypeFormationOutcome::Cancelled => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnalysisBlocked,
                format!("generic {callable_kind} signature publication cancelled"),
                range,
            ));
            None
        }
        TypeFormationOutcome::BudgetExceeded(report) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnalysisBudgetExceeded,
                format!("generic {callable_kind} signature publication exceeded budget: {report:?}"),
                range,
            ));
            None
        }
        TypeFormationOutcome::InternalFailure(failure) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnalysisInternalFailure,
                format!("generic {callable_kind} signature publication failed: {failure}"),
                range,
            ));
            None
        }
    };
    ctx.publish_diagnostics(diagnostics);
    signature
}

pub(crate) fn semantic_contract_for_member_in(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    members: &[ClassMember],
    member: &ClassMember,
) -> Option<crate::signature::CallableDeclarationContract> {
    let callable = callable_id_for_member_in(owner, members, member)?;
    semantic_contract_for_member_as(ctx, owner, member, callable)
}

/// Form the contract using the exact source identity already resolved by the caller.
pub(crate) fn semantic_contract_for_member_as(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    member: &ClassMember,
    callable: CallableId,
) -> Option<crate::signature::CallableDeclarationContract> {
    if callable.local.is_primary() {
        return semantic_contract_for_member(ctx, owner, member);
    }
    let declared_side = super::declaration::member_side(member);
    let syntax = match member {
        ClassMember::Method(m) => CallableSyntaxRef::Method(m),
        ClassMember::Setter(s) => CallableSyntaxRef::Setter(s),
        ClassMember::Index(i) => CallableSyntaxRef::Index(i),
        ClassMember::Getter(g) => CallableSyntaxRef::Getter(g),
        _ => return semantic_contract_for_member(ctx, owner, member),
    };
    let declaration_type_parameters = declaration_type_level_bindings_for_side(ctx, owner, declared_side);
    let parent_resolver = ctx.resolver.clone();
    let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: declaration_type_parameters,
    };
    let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), owner.clone(), declared_side));
    contract_for_callable_syntax(ctx, callable, owner, &declaration_resolver, &formation_site, syntax)
}

pub(crate) fn semantic_contract_for_member(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    member: &ClassMember,
) -> Option<crate::signature::CallableDeclarationContract> {
    if let ClassMember::Initializer(initializer) = member {
        return semantic_contract_for_initializer(ctx, owner, initializer);
    }
    let declared_side = super::declaration::member_side(member);
    let syntax = match member {
        ClassMember::Method(m) => CallableSyntaxRef::Method(m),
        ClassMember::Getter(g) => CallableSyntaxRef::Getter(g),
        ClassMember::Setter(s) => CallableSyntaxRef::Setter(s),
        ClassMember::Index(i) => CallableSyntaxRef::Index(i),
        ClassMember::Initializer(_) | ClassMember::Field(_) | ClassMember::StoredProperty(_) | ClassMember::Delegation(_) | ClassMember::TypeMember(_) => {
            return None;
        }
    };
    let declaration_type_parameters = declaration_type_level_bindings_for_side(ctx, owner, declared_side);
    let parent_resolver = ctx.resolver.clone();
    let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: declaration_type_parameters,
    };
    let formation_site = ctx.site_with_trait_surfaces(TypeFormationSite::member(ctx.current_module.clone(), owner.clone(), declared_side));
    semantic_contract_for_syntax_with_owner_and_site(
        ctx,
        &CallableOwnerId::Declaration(owner.clone()),
        owner,
        &declaration_resolver,
        &formation_site,
        syntax,
        declared_side,
    )
}

#[allow(dead_code)]
pub(crate) fn semantic_signature_for_member(ctx: &mut CheckingContext<'_>, owner: &DeclarationId, member: &ClassMember) -> Option<CallableSemanticSignature> {
    semantic_contract_for_member(ctx, owner, member).map(|contract| contract.to_initial_effective_signature())
}

/// Builds the canonical signature of `member` keyed by its exact
/// source-callable identity within `members` (typed route arms keep distinct
/// signature, parameter, and body identities).
pub(crate) fn semantic_signature_for_member_in(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    members: &[ClassMember],
    member: &ClassMember,
) -> Option<CallableSemanticSignature> {
    semantic_contract_for_member_in(ctx, owner, members, member).map(|contract| contract.to_initial_effective_signature())
}

pub(crate) fn project_declaration_contract(contract: &crate::signature::CallableDeclarationContract) -> CallableSignature {
    project_semantic_signature(&contract.to_initial_effective_signature())
}

pub(crate) fn project_semantic_signature(signature: &CallableSemanticSignature) -> CallableSignature {
    let parameters = signature
        .parameters
        .iter()
        .map(|parameter| {
            let contract_knowledge = match &parameter.contract {
                ParameterContract::Fixed(fact) => CallableParameterContract::Fixed(fact.to_knowledge()),
                ParameterContract::Rest { mode, contract } => CallableParameterContract::Rest {
                    mode: *mode,
                    contract: match contract {
                        RestValueContract::Unconstrained => RestValueContractKnowledge::Unconstrained,
                        RestValueContract::Element(fact) => RestValueContractKnowledge::Element(fact.to_knowledge()),
                        RestValueContract::Lane(lane_id) => RestValueContractKnowledge::Lane(*lane_id),
                        RestValueContract::Invalid(reason) => RestValueContractKnowledge::Invalid(reason.clone()),
                    },
                },
            };
            let mut projected =
                CallableParameter::new(parameter.local_name.to_string(), parameter.declared_type.to_knowledge()).with_contract(contract_knowledge);
            if let Some(label) = &parameter.external_label {
                projected = projected.with_label(label.to_string());
            }
            projected
        })
        .collect::<Vec<_>>();

    let kind = if signature.declared_return.basis == DeclaredTypeBasis::ConstructorSemantics {
        CallableSemanticKind::Constructor
    } else if signature.implementation != telos_common::modifier::ImplementationKind::Telos {
        CallableSemanticKind::Native
    } else {
        CallableSemanticKind::Ordinary
    };

    let mut projected = CallableSignature::new(signature.selector.clone(), parameters, signature.published_return_knowledge()).with_kind(kind);
    if let Some(generics) = &signature.generics {
        projected = projected.with_generics(generics.clone());
    }
    projected
}

pub(crate) fn project_semantic_signature_with_allocation_budget(
    signature: &CallableSemanticSignature,
    allocations: &mut telos_type_meta::allocation::AllocationBudget,
) -> Result<CallableSignature, telos_type_meta::allocation::AllocationError> {
    use crate::dispatch::{CallableParameterContract, RestValueContractKnowledge};
    use crate::signature::{ParameterContract, RestValueContract};
    use telos_common::selector::{SelectorBase, SelectorSlot};

    fn clone_selector(
        selector: &Selector,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Selector, telos_type_meta::allocation::AllocationError> {
        let base = match &selector.base {
            SelectorBase::Named(name) => SelectorBase::Named(allocations.string(name)?),
            SelectorBase::Subscript => SelectorBase::Subscript,
        };
        let mut slots = allocations.vector(selector.slots.len())?;
        for slot in selector.slots.iter() {
            slots.push(match slot {
                SelectorSlot::Positional => SelectorSlot::Positional,
                SelectorSlot::Label(label) => SelectorSlot::Label(allocations.string(label)?),
            });
        }
        Ok(Selector {
            base,
            kind: selector.kind,
            slots: allocations.boxed_slice(slots)?,
        })
    }

    let mut parameters = allocations.vector(signature.parameters.len())?;
    for parameter in signature.parameters.iter() {
        let contract = match &parameter.contract {
            ParameterContract::Fixed(fact) => CallableParameterContract::Fixed(fact.to_knowledge_with_allocation_budget(allocations)?),
            ParameterContract::Rest { mode, contract } => CallableParameterContract::Rest {
                mode: *mode,
                contract: match contract {
                    RestValueContract::Unconstrained => RestValueContractKnowledge::Unconstrained,
                    RestValueContract::Element(fact) => RestValueContractKnowledge::Element(fact.to_knowledge_with_allocation_budget(allocations)?),
                    RestValueContract::Lane(lane) => RestValueContractKnowledge::Lane(*lane),
                    RestValueContract::Invalid(reason) => RestValueContractKnowledge::Invalid(reason.clone_with_allocation_budget(allocations)?),
                },
            },
        };
        let ty = match &contract {
            CallableParameterContract::Fixed(ty) => ty.clone_with_allocation_budget(allocations)?,
            CallableParameterContract::Rest {
                contract: RestValueContractKnowledge::Element(ty),
                ..
            } => ty.clone_with_allocation_budget(allocations)?,
            CallableParameterContract::Rest {
                contract: RestValueContractKnowledge::Invalid(reason),
                ..
            } => crate::types::evidence::TypeKnowledge::Unknown(reason.clone_with_allocation_budget(allocations)?),
            CallableParameterContract::Rest { .. } => crate::types::evidence::TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
        };
        parameters.push(CallableParameter {
            external_label: parameter.external_label.as_ref().map(|label| allocations.string(label)).transpose()?,
            local_name: allocations.string(&parameter.local_name)?,
            ty,
            rest: contract.rest_mode(),
            contract,
        });
    }

    let kind = if signature.declared_return.basis == DeclaredTypeBasis::ConstructorSemantics {
        CallableSemanticKind::Constructor
    } else if signature.implementation != telos_common::modifier::ImplementationKind::Telos {
        CallableSemanticKind::Native
    } else {
        CallableSemanticKind::Ordinary
    };
    let return_type = signature.published_return_knowledge_with_allocation_budget(allocations)?;
    let generics = signature
        .generics
        .as_ref()
        .map(|generics| generics.clone_with_allocation_budget(allocations))
        .transpose()?;

    Ok(CallableSignature {
        selector: clone_selector(&signature.selector, allocations)?,
        parameters,
        return_type,
        generics,
        phantom_generic_arity: 0,
        kind,
        route: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generic_evidence::GenericEvidenceEnvironment;
    use crate::types::annotation::SimpleTypeResolver;
    use crate::types::parameter::{GenericConstraint, GenericSignature};
    use std::sync::Arc;

    #[test]
    fn signature_evidence_capacity_failure_rejects_owner_method_and_impl_environments() {
        let module = crate::identity::ModuleId::universe_root();
        let source: Arc<str> = Arc::from("trait Required { required -> Int }\nclass Owner { value -> Int { 1 } }\n");
        let parsed = telos_ast::parse(&source, 0);
        assert!(parsed.errors.is_empty(), "{:#?}", parsed.errors);
        let program = Arc::new(parsed.program);
        let analysis = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            program.clone(),
            crate::request::SemanticProductRequest::workspace_full(),
        )
        .expect("signature fixture analysis");
        let owner = DeclarationId::new(module.clone(), "Owner".into());
        let required = crate::traits::TraitRef::new(DeclarationId::new(module.clone(), "Required".into()), Vec::new());
        let mut store = (*analysis.snapshot.store).clone();
        let constraints = (0..=u16::MAX as usize + 1)
            .map(|index| GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(store.nominal_type(DeclarationId::new(module.clone(), format!("Subject{index}").into_boxed_str()))),
                trait_ref: required.clone(),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let signature = GenericSignature::with_constraints(TypeParameterOwner::Declaration(owner.clone()), Box::new([]), constraints);
        let mut declarations = (*analysis.snapshot.declarations).clone();
        let mut owner_info = declarations.get(&owner).expect("Owner declaration").clone();
        owner_info.generic_signature = Some(signature.clone());
        declarations.replace_authoritative(owner_info);
        let resolver = SimpleTypeResolver::new();
        let mut ctx = CheckingContext::new_with_dispatch(
            &mut store,
            analysis.snapshot.hierarchy.as_ref(),
            &resolver,
            &declarations,
            crate::dispatch::SurfaceDispatchResolver::new(),
            module.clone(),
        );
        ctx.trait_surface_table = Some(&analysis.snapshot.trait_surfaces);
        let site = TypeFormationSite::member(module, owner.clone(), DispatchSide::Instance).with_generic_evidence(GenericEvidenceEnvironment::empty());
        let range = SourceRange { start: 0, end: 1 };

        assert!(
            compose_signature_evidence(&mut ctx, &site, &owner, None, range).is_none(),
            "owner evidence overflow rejects the signature"
        );
        assert!(
            compose_signature_evidence(&mut ctx, &site, &owner, Some(&signature), range).is_none(),
            "method evidence overflow rejects the signature"
        );
        let telos_ast::ast::Statement::Class(class) = &program.statements[1] else {
            panic!("Owner class");
        };
        let ClassMember::Getter(getter) = &class.members[0] else {
            panic!("Owner.value getter");
        };
        assert!(
            semantic_signature_for_impl_member_syntax(
                &mut ctx,
                &CallableOwnerId::Declaration(owner),
                &resolver,
                Some(&signature),
                CallableSyntaxRef::Getter(getter),
                DispatchSide::Instance,
            )
            .is_none(),
            "impl evidence overflow rejects the signature"
        );
        assert_eq!(ctx.diagnostics.len(), 3);
        assert!(
            ctx.diagnostics
                .iter()
                .all(|diagnostic| diagnostic.code == DiagnosticCode::AnalysisBudgetExceeded)
        );
    }
}
