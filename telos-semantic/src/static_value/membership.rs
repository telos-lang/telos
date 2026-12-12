//! Static membership of closed static values in types (P2 §5.1).
//!
//! `v ∈ T` for a closed static value follows the static-evaluation proof mapping
//! (static-evaluation.md §7): a proof is [`StaticMembership::Member`], a refutation is
//! [`StaticMembership::NotMember`], and a type that still mentions open structure is
//! [`StaticMembership::Unknown`]. This is the static half of the membership kernel;
//! P5 reuses it for static `is`.
#![deny(missing_docs)]

use super::store::{StaticValueData, StaticValueRef, StaticValueStore};
use crate::data_semantics::DataSemanticTable;
use crate::enum_semantics::EnumSemanticTable;
use crate::types::id::TypeId;
use crate::types::outcome::{BlockReason, BudgetReport, CancellationToken, DynamicBoundaryObligation, QueryBudget, RelationFailure, RelationOutcome};
use crate::types::relation::{TypeHierarchy, check_subtype_bounded};
use crate::types::store::{StaticArgument, TypeData, TypeStore};

/// Result of a static membership query (static-evaluation.md §7 proof mapping).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticMembership {
    /// The value is proven to inhabit the type.
    Member,
    /// The value is proven not to inhabit the type.
    NotMember,
    /// The type mentions open structure (parameters, projections, families), so membership
    /// cannot be decided for a closed value yet.
    Unknown,
    /// Canonical evidence is not available.
    Blocked(BlockReason),
    /// A dynamic boundary prevents a static decision.
    Dynamic(DynamicBoundaryObligation),
    /// The caller cancelled the query.
    Cancelled,
    /// The caller's bounded relation or traversal budget was exhausted.
    BudgetExceeded(BudgetReport),
    /// The relation engine reported an internal failure.
    InternalFailure(String),
}

/// Semantic tables that give structural static values their canonical types.
#[derive(Clone, Copy)]
pub struct StaticMembershipTables<'a> {
    /// Declared data products, for `Data` values.
    pub data: &'a DataSemanticTable,
    /// Declared sums, for `Variant` values.
    pub enums: &'a EnumSemanticTable,
}

/// `v ∈ T` for a closed static value.
///
/// Rules (P2 §5.1): scalar, tuple, sequence, record, data, and variant values are members
/// exactly when their canonical type is a subtype of `ty` — so `Data`/`Variant` values are
/// decided by nominal declaration and recorded type arguments, unions and `Any`/`Never`
/// structurally, and class types refute every static value (TDR-0098 §3). A type value `t`
/// is a member of `TypeForm<k>` exactly when `kind_of(t) == k`.
pub fn static_value_in_type(
    values: &mut StaticValueStore,
    types: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    tables: StaticMembershipTables<'_>,
    value: StaticValueRef,
    ty: TypeId,
) -> StaticMembership {
    static_value_in_type_bounded(
        values,
        types,
        hierarchy,
        tables,
        value,
        ty,
        &mut QueryBudget::default(),
        &CancellationToken::new(),
    )
}

/// Static membership using the caller's query budget and cancellation token.
/// Terminal outcomes are never converted to negative membership or uncertainty.
#[allow(clippy::too_many_arguments)]
pub fn static_value_in_type_bounded(
    values: &mut StaticValueStore,
    types: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    tables: StaticMembershipTables<'_>,
    value: StaticValueRef,
    ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> StaticMembership {
    if cancellation.is_cancelled() {
        return StaticMembership::Cancelled;
    }
    if let Err(report) = budget.charge_step() {
        return StaticMembership::BudgetExceeded(report);
    }
    // A union is a disjunction, not an all-or-nothing closedness check.
    let Some(target) = types.try_get(ty) else {
        return StaticMembership::InternalFailure("membership target references an unavailable type".into());
    };
    if !types.is_proper_type(ty) {
        return StaticMembership::InternalFailure("membership target is not a proper type".into());
    }
    if let TypeData::Union(members) = target.clone() {
        return union_membership(values, types, hierarchy, tables, value, &members, budget, cancellation);
    }
    if let TypeData::Intersection(members) = target.clone() {
        return intersection_membership(values, types, hierarchy, tables, value, &members, budget, cancellation);
    }
    match mentions_open_structure(types, ty, budget, cancellation) {
        Ok(true) => return StaticMembership::Unknown,
        Ok(false) => {}
        Err(terminal) => return terminal,
    }
    if matches!(types.get(ty), TypeData::Exact(_)) {
        return match types.exact(values, value) {
            Ok(actual_exact) if actual_exact == ty => StaticMembership::Member,
            Ok(_) => StaticMembership::NotMember,
            Err(_) => StaticMembership::Unknown,
        };
    }
    let Ok(data) = values.get(value).cloned() else {
        return StaticMembership::Unknown;
    };
    if let StaticValueData::Type(value_type) = data {
        return type_value_in_type(types, hierarchy, value_type, false, ty, budget, cancellation);
    }
    if let StaticValueData::TestCarrier(value_type) = data {
        return type_value_in_type(types, hierarchy, value_type, true, ty, budget, cancellation);
    }
    let Ok(value_type) = values.static_value_type(value, types, tables.data, tables.enums) else {
        return StaticMembership::Unknown;
    };
    membership_from_relation(check_subtype_bounded(types, hierarchy, value_type, ty, budget, cancellation))
}

/// A failed or incomplete proof is not a refutation of membership.
fn membership_from_relation(outcome: RelationOutcome) -> StaticMembership {
    match outcome {
        RelationOutcome::Proven { .. } => StaticMembership::Member,
        RelationOutcome::Refuted(
            RelationFailure::TypeMismatch { .. } | RelationFailure::IncompatibleNominal { .. } | RelationFailure::UnionMemberMismatch { .. },
        ) => StaticMembership::NotMember,
        RelationOutcome::Blocked(BlockReason::BudgetExceeded(report)) | RelationOutcome::BudgetExceeded(report) => StaticMembership::BudgetExceeded(report),
        RelationOutcome::Blocked(reason) => StaticMembership::Blocked(reason),
        RelationOutcome::DynamicBoundary(obligation) => StaticMembership::Dynamic(obligation),
        RelationOutcome::Cancelled => StaticMembership::Cancelled,
        RelationOutcome::InternalFailure(message) => StaticMembership::InternalFailure(message),
        RelationOutcome::Refuted(_) => StaticMembership::Unknown,
    }
}

/// Membership in a union decides each alternative on its own, so an `exact(v)` alternative is
/// proved by canonical identity without the ordinary classifier of `v`. Any proven alternative
/// makes the value a member. Otherwise an alternative that could not be decided (for example
/// because a classifier is unavailable) keeps the result [`StaticMembership::Unknown`].
#[allow(clippy::too_many_arguments)]
fn union_membership(
    values: &mut StaticValueStore,
    types: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    tables: StaticMembershipTables<'_>,
    value: StaticValueRef,
    members: &[TypeId],
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> StaticMembership {
    let mut unknown = false;
    let mut blocked: Option<BlockReason> = None;
    let mut dynamic: Option<DynamicBoundaryObligation> = None;
    for &member in members {
        match static_value_in_type_bounded(values, types, hierarchy, tables, value, member, budget, cancellation) {
            StaticMembership::Member => return StaticMembership::Member,
            StaticMembership::Unknown => unknown = true,
            StaticMembership::NotMember => {}
            StaticMembership::Blocked(reason) => {
                blocked = Some(match blocked.take() {
                    Some(previous) => previous.join(reason),
                    None => reason,
                });
            }
            StaticMembership::Dynamic(obligation) => {
                if dynamic.as_ref().is_none_or(|previous| previous.reason < obligation.reason) {
                    dynamic = Some(obligation);
                }
            }
            terminal => return terminal,
        }
    }
    if let Some(reason) = blocked {
        StaticMembership::Blocked(reason)
    } else if unknown {
        StaticMembership::Unknown
    } else if let Some(obligation) = dynamic {
        StaticMembership::Dynamic(obligation)
    } else {
        StaticMembership::NotMember
    }
}

/// Membership in an intersection is conjunction. A single definitive
/// refutation decides the whole query even when another factor is open or
/// symbolic; otherwise unresolved factor outcomes are preserved.
#[allow(clippy::too_many_arguments)]
fn intersection_membership(
    values: &mut StaticValueStore,
    types: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    tables: StaticMembershipTables<'_>,
    value: StaticValueRef,
    members: &[TypeId],
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> StaticMembership {
    let mut unknown = false;
    let mut blocked: Option<BlockReason> = None;
    let mut dynamic: Option<DynamicBoundaryObligation> = None;
    for &member in members {
        match static_value_in_type_bounded(values, types, hierarchy, tables, value, member, budget, cancellation) {
            StaticMembership::Member => {}
            StaticMembership::NotMember => return StaticMembership::NotMember,
            StaticMembership::Unknown => unknown = true,
            StaticMembership::Blocked(reason) => {
                blocked = Some(match blocked.take() {
                    Some(previous) => previous.join(reason),
                    None => reason,
                });
            }
            StaticMembership::Dynamic(obligation) => {
                if dynamic.as_ref().is_none_or(|previous| previous.reason < obligation.reason) {
                    dynamic = Some(obligation);
                }
            }
            terminal => return terminal,
        }
    }
    if let Some(reason) = blocked {
        StaticMembership::Blocked(reason)
    } else if unknown {
        StaticMembership::Unknown
    } else if let Some(obligation) = dynamic {
        StaticMembership::Dynamic(obligation)
    } else {
        StaticMembership::Member
    }
}

/// A type-level entity against a proper target. Refined carriers constrain
/// the denotation, not the ordinary class of a descriptor object.
pub(crate) fn type_value_in_type(
    types: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    value_type: TypeId,
    certified_test: bool,
    ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> StaticMembership {
    use crate::types::classifier::{TypeValueCarrier, type_value_carrier};
    use crate::types::id::KindId;
    let Some(_) = types.try_get(value_type) else {
        return StaticMembership::InternalFailure("static type value references an unavailable type".into());
    };
    if ty == types.any() {
        return StaticMembership::Member;
    }
    let Some(carrier) = type_value_carrier(types, ty) else {
        return StaticMembership::NotMember;
    };
    let bound = match carrier {
        TypeValueCarrier::AnyForm => return StaticMembership::Member,
        TypeValueCarrier::Form(kind) => {
            return if types.kind_of(value_type) == kind {
                StaticMembership::Member
            } else {
                StaticMembership::NotMember
            };
        }
        TypeValueCarrier::SubtypeOf(bound) | TypeValueCarrier::TestOf(bound) | TypeValueCarrier::Meta(bound) => bound,
    };
    if types.kind_of(value_type) != KindId::TYPE {
        return StaticMembership::NotMember;
    }
    let membership = membership_from_relation(check_subtype_bounded(types, hierarchy, value_type, bound, budget, cancellation));
    // A plain Type value has no TestOf or Meta evidence; a certified
    // TestCarrier satisfies TestOf<B> and SubtypeOf<B> but still does not
    // synthesize Meta<B> class-object identity.
    let satisfied = match carrier {
        TypeValueCarrier::SubtypeOf(_) => true,
        TypeValueCarrier::TestOf(_) => certified_test,
        TypeValueCarrier::Meta(_) => false,
        TypeValueCarrier::AnyForm | TypeValueCarrier::Form(_) => unreachable!(),
    };
    if membership == StaticMembership::Member && !satisfied {
        StaticMembership::Unknown
    } else {
        membership
    }
}

/// Whether `ty` still mentions structure a closed value cannot be decided against.
/// Traverse all structural lanes, including row arguments and typed remainders.
/// Recursive surface self references are bound by their enclosing surface.
pub(crate) fn mentions_open_structure(
    types: &TypeStore,
    ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> Result<bool, StaticMembership> {
    use crate::types::id::RecordRowId;
    use crate::types::store::{AnonymousTupleRemainder, RecordRowTail, SurfaceRowTail};

    #[derive(Clone, Copy, Eq, PartialEq, Hash)]
    enum Node {
        Type(TypeId),
        RecordRow(RecordRowId),
    }

    let mut pending = vec![Node::Type(ty)];
    let mut visited = std::collections::HashSet::new();
    let argument_node = |argument: &StaticArgument| match argument {
        StaticArgument::Term(term) => Some(Node::Type(*term)),
        StaticArgument::RecordRow(row) => Some(Node::RecordRow(*row)),
        StaticArgument::DynamicType | StaticArgument::Value(_) => None,
    };
    while let Some(next) = pending.pop() {
        if cancellation.is_cancelled() {
            return Err(StaticMembership::Cancelled);
        }
        budget.charge_step().map_err(StaticMembership::BudgetExceeded)?;
        if !visited.insert(next) {
            continue;
        }
        let ty = match next {
            Node::Type(ty) => ty,
            Node::RecordRow(row) => {
                let row = types.record_row(row);
                pending.extend(row.fields.iter().map(|field| Node::Type(field.ty)));
                match row.tail {
                    RecordRowTail::Closed => {}
                    RecordRowTail::Anonymous(remainder) => {
                        pending.push(Node::Type(remainder.key_type()));
                        pending.extend(remainder.value_type().map(Node::Type));
                    }
                    RecordRowTail::Parameter(_) => return Ok(true),
                    RecordRowTail::Projection(projection) => pending.push(Node::Type(projection)),
                }
                continue;
            }
        };
        let Some(data) = types.try_get(ty) else {
            return Err(StaticMembership::InternalFailure("membership target references an unavailable type".into()));
        };
        match data {
            TypeData::Parameter(_)
            | TypeData::BoundType(_)
            | TypeData::SelfType(_)
            | TypeData::AssociatedProjection(_)
            | TypeData::TypeMemberProjection(_)
            | TypeData::Lambda(_)
            | TypeData::StaticApplication { .. } => return Ok(true),
            TypeData::Applied { origin, arguments } => {
                pending.push(Node::Type(*origin));
                pending.extend(arguments.iter().filter_map(argument_node));
            }
            TypeData::ExactCase { enum_type, .. } => pending.push(Node::Type(*enum_type)),
            TypeData::Union(members)
            | TypeData::Intersection(members)
            | TypeData::TypePack(members)
            | TypeData::TypePackConcat(members)
            | TypeData::LabeledTypePackConcat(members) => {
                pending.extend(members.iter().copied().map(Node::Type));
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                pending.extend(fixed.iter().copied().map(Node::Type));
                if let AnonymousTupleRemainder::Typed(ty) = remainder {
                    pending.push(Node::Type(*ty));
                }
            }
            TypeData::LabeledTypePack(members) => {
                pending.extend(members.iter().map(|member| Node::Type(member.element)));
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                pending.extend(fixed.iter().map(|member| Node::Type(member.element)));
                if let AnonymousTupleRemainder::Typed(ty) = remainder {
                    pending.push(Node::Type(*ty));
                }
            }
            TypeData::Tuple(tuple) => {
                pending.extend(tuple.elements.iter().map(|element| Node::Type(element.ty)));
                for remainder in [tuple.positional_remainder, tuple.labeled_remainder] {
                    if let AnonymousTupleRemainder::Typed(ty) = remainder {
                        pending.push(Node::Type(ty));
                    }
                }
            }
            TypeData::Pack(pack) => {
                pending.extend(pack.elements.iter().map(|element| Node::Type(element.ty)));
                for remainder in [pack.positional_remainder, pack.labeled_remainder] {
                    if let AnonymousTupleRemainder::Typed(ty) = remainder {
                        pending.push(Node::Type(ty));
                    }
                }
            }
            TypeData::Record(row) => pending.push(Node::RecordRow(*row)),
            TypeData::Surface(row) | TypeData::SurfaceRow(row) | TypeData::RecursiveSurface(row) => {
                let row = types.surface_row(*row);
                pending.extend(row.entries.iter().flat_map(|entry| entry.arms.iter().map(|arm| Node::Type(arm.signature))));
                pending.extend(row.rest_entries.iter().flat_map(|entry| entry.arms.iter().map(|arm| Node::Type(arm.signature))));
                match row.tail {
                    SurfaceRowTail::Closed | SurfaceRowTail::Open => {}
                    SurfaceRowTail::Parameter(_) => return Ok(true),
                    SurfaceRowTail::Projection(projection) => pending.push(Node::Type(projection)),
                }
            }
            TypeData::CompleteTypePack { positionals, labeled }
            | TypeData::TupleFromPacks { positionals, labeled }
            | TypeData::PackFromPacks { positionals, labeled } => {
                pending.extend([Node::Type(*positionals), Node::Type(*labeled)]);
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                pending.extend([Node::Type(*positionals), Node::Type(*labeled), Node::Type(*return_type)]);
            }
            TypeData::Callable(callable) => {
                pending.extend(callable.parameters.iter().map(|parameter| Node::Type(parameter.ty)));
                pending.push(Node::Type(callable.return_type));
            }
            TypeData::Family(family) => {
                pending.extend(types.get_family(*family).members.iter().map(|member| Node::Type(member.ty)));
            }
            TypeData::StaticData(term) => pending.extend(term.arguments.iter().filter_map(argument_node)),
            TypeData::Existential { trait_ref, associated } => {
                pending.extend(trait_ref.arguments.iter().copied().map(Node::Type));
                pending.extend(associated.iter().map(|(_, ty)| Node::Type(*ty)));
            }
            TypeData::Never
            | TypeData::Unit
            | TypeData::Any
            | TypeData::TypeForm(_)
            | TypeData::ClassObject { .. }
            | TypeData::Nominal { .. }
            | TypeData::StaticDomainForm { .. }
            | TypeData::SurfaceSelf(_)
            | TypeData::ConstInt(_)
            | TypeData::Exact(_) => {}
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{DataConstructorId, DeclarationId, ModuleId};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::{
        id::KindId,
        parameter::{TypeParameterData, TypeParameterOwner},
    };

    fn tables() -> (DataSemanticTable, EnumSemanticTable) {
        (DataSemanticTable::default(), EnumSemanticTable::default())
    }

    #[test]
    fn membership_does_not_refute_blocked_or_incomplete_relation() {
        use crate::types::outcome::{BlockReason, BudgetKind, BudgetReport};
        let types = TypeStore::new();
        let unit = types.unit();
        let never = types.never();
        assert_eq!(membership_from_relation(RelationOutcome::proven(())), StaticMembership::Member);
        assert_eq!(
            membership_from_relation(RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: unit, expected: never })),
            StaticMembership::NotMember,
        );
        let report = BudgetReport::new(BudgetKind::RelationPairs, 1, 2);
        for (outcome, expected) in [
            (
                RelationOutcome::Blocked(BlockReason::ReflectionBoundary),
                StaticMembership::Blocked(BlockReason::ReflectionBoundary),
            ),
            (RelationOutcome::Cancelled, StaticMembership::Cancelled),
            (
                RelationOutcome::BudgetExceeded(report.clone()),
                StaticMembership::BudgetExceeded(report.clone()),
            ),
            (
                RelationOutcome::Blocked(BlockReason::BudgetExceeded(report.clone())),
                StaticMembership::BudgetExceeded(report),
            ),
            (
                RelationOutcome::Refuted(RelationFailure::CycleDetected { sub: unit, sup: never }),
                StaticMembership::Unknown,
            ),
            (RelationOutcome::Refuted(RelationFailure::DepthExceeded), StaticMembership::Unknown),
            (
                RelationOutcome::InternalFailure("unavailable".into()),
                StaticMembership::InternalFailure("unavailable".into()),
            ),
        ] {
            assert_eq!(membership_from_relation(outcome), expected);
        }
    }

    #[test]
    fn bounded_membership_preserves_cancellation_and_shared_budget() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit = values.intern_unit();
        let target = types.unit();
        let cancellation = CancellationToken::new();
        let mut budget = QueryBudget::default();
        let first = static_value_in_type_bounded(&mut values, &mut types, &hierarchy, tables, unit, target, &mut budget, &cancellation);
        assert_eq!(first, StaticMembership::Member);
        assert!(budget.steps_taken > 0);
        budget.max_steps = budget.steps_taken;
        assert!(matches!(
            static_value_in_type_bounded(&mut values, &mut types, &hierarchy, tables, unit, target, &mut budget, &cancellation),
            StaticMembership::BudgetExceeded(report) if report.kind == crate::types::outcome::BudgetKind::Steps
        ));
        cancellation.cancel();
        assert_eq!(
            static_value_in_type_bounded(&mut values, &mut types, &hierarchy, tables, unit, target, &mut budget, &cancellation),
            StaticMembership::Cancelled
        );
    }

    #[test]
    fn union_with_open_alternative_retains_decisive_membership() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "Membership".into()));
        let parameter = types.intern_type_parameter(TypeParameterData::new(owner, 0, "T", KindId::TYPE));
        let open = types.parameter_form(parameter);
        let int = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let _string = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::String));
        let target = types.union(&[open, int]);
        let hit = values.intern_int(7);
        let miss = values.intern_string("unknown");
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, hit, target),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, miss, target),
            StaticMembership::Unknown
        );
    }

    #[test]
    fn intersection_with_open_factor_retains_decisive_refutation() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "Membership".into()));
        let parameter = types.intern_type_parameter(TypeParameterData::new(owner, 0, "T", KindId::TYPE));
        let open = types.parameter_form(parameter);
        let int = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let _string = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::String));
        let target = types.intersection(&[open, int]);
        let hit = values.intern_int(7);
        let miss = values.intern_string("definitely-not-an-int");

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, hit, target),
            StaticMembership::Unknown,
            "open factor prevents a positive proof"
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, miss, target),
            StaticMembership::NotMember,
            "one refuted intersection factor decides non-membership"
        );
    }

    #[test]
    fn nested_structural_targets_retain_open_evidence() {
        use crate::types::store::{
            AnonymousRecordRemainder, AnonymousTupleRemainder, CallableType, RecordRowField, RecordRowTail, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry,
            TupleTypeElement,
        };
        let mut types = TypeStore::new();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "Membership".into()));
        let parameter = types.intern_type_parameter(TypeParameterData::new(owner, 0, "T", KindId::TYPE));
        let open = types.parameter_form(parameter);
        let int = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let _string = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::String));
        let tuple = types.open_tuple(
            Box::new([TupleTypeElement::unlabeled(int)]),
            AnonymousTupleRemainder::Typed(open),
            AnonymousTupleRemainder::None,
        );
        let pack = types
            .open_pack(Box::new([]), AnonymousTupleRemainder::None, AnonymousTupleRemainder::Typed(open))
            .unwrap();
        let record = types
            .record_row_type_checked(vec![RecordRowField::symbol_required("field", open)], RecordRowTail::Closed)
            .unwrap();
        let tail = types
            .record_row_type_checked(
                vec![],
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: int,
                    value_type: open,
                }),
            )
            .unwrap();
        let callable = types.callable(CallableType {
            parameters: Box::new([]),
            return_type: open,
        });
        let surface = types.surface(
            SurfaceRowData::closed(vec![SurfaceRowEntry {
                selector: telos_common::selector::Selector::getter("get").unwrap(),
                optional: false,
                arms: Box::new([SurfaceRouteArm {
                    signature: callable,
                    is_final: false,
                    routable: true,
                }]),
            }])
            .unwrap(),
        );
        let nested = types.tuple(Box::new([TupleTypeElement::unlabeled(record)]));
        let closed = types.tuple(Box::new([TupleTypeElement::unlabeled(int)]));
        let cancellation = CancellationToken::new();
        for target in [tuple, pack, record, tail, callable, surface, nested] {
            let mut budget = QueryBudget::default();
            assert_eq!(mentions_open_structure(&types, target, &mut budget, &cancellation), Ok(true), "{target:?}");
        }
        assert_eq!(mentions_open_structure(&types, closed, &mut QueryBudget::default(), &cancellation), Ok(false));
    }

    #[test]
    fn reified_value_membership_distinguishes_bound_from_testability() {
        let builtins = crate::typing_builtins::TypingBuiltins::shared().expect("canonical typing identities");
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut types = TypeStore::new();
        let mut values = StaticValueStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit = types.unit();
        let any = types.any();
        let never = types.never();
        let kind = types.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let apply = |types: &mut TypeStore, declaration: DeclarationId, bound: TypeId| {
            let origin = types.nominal_form(declaration, kind);
            types.apply_type_form(origin, &[bound]).unwrap()
        };
        let sub_unit = apply(&mut types, builtins.subtype_of.clone(), unit);
        let sub_never = apply(&mut types, builtins.subtype_of.clone(), never);
        let test_any = apply(&mut types, builtins.test_of.clone(), any);
        let test_never = apply(&mut types, builtins.test_of.clone(), never);
        let meta_any = apply(&mut types, builtins.meta.clone(), any);
        let any_form = types.nominal_type(builtins.any_form.clone());
        let value = values.intern_type(unit, &types).unwrap();
        for (target, expected) in [
            (sub_unit, StaticMembership::Member),
            (sub_never, StaticMembership::NotMember),
            (test_any, StaticMembership::Unknown),
            (test_never, StaticMembership::NotMember),
            (meta_any, StaticMembership::Unknown),
            (any_form, StaticMembership::Member),
        ] {
            assert_eq!(static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, target), expected);
        }
    }

    #[test]
    fn malformed_membership_target_is_not_negative_evidence() {
        let (data, enums) = tables();
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let value = values.intern_int(7);
        assert!(matches!(
            static_value_in_type(
                &mut values,
                &mut types,
                &MapTypeHierarchy::default(),
                StaticMembershipTables { data: &data, enums: &enums },
                value,
                TypeId(u32::MAX)
            ),
            StaticMembership::InternalFailure(_)
        ));
    }

    #[test]
    fn unit_value_is_member_of_unit_and_any_and_refutes_never() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit = values.intern_unit();
        let (unit_type, any, never) = (types.unit(), types.any(), types.never());
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit, unit_type),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit, any),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit, never),
            StaticMembership::NotMember
        );
    }

    #[test]
    fn type_value_is_member_of_type_form_of_its_kind_only() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit_type = types.unit();
        let value = values.intern_type(unit_type, &types).expect("Unit is a proper type");
        let type_classifier = types.type_classifier();
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, type_classifier),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, unit_type),
            StaticMembership::NotMember
        );
    }

    #[test]
    fn scalar_exact_membership_uses_canonical_value_identity() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let seven = values.intern_int(7);
        let eight = values.intern_int(8);
        let exact_seven = types.exact(&values, seven).expect("same-lineage exact value");

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, seven, exact_seven),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, eight, exact_seven),
            StaticMembership::NotMember
        );

        let mut other_values = StaticValueStore::new();
        let unavailable_seven = other_values.intern_int(7);
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, unavailable_seven, exact_seven,),
            StaticMembership::Unknown
        );
    }

    #[test]
    fn scalar_membership_respects_union_members_and_refutations() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let int_type = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let string_type = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::String));
        let bool_type = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Bool));
        let int_or_string = types.union(&[int_type, string_type]);
        let bool_or_string = types.union(&[bool_type, string_type]);
        let value = values.intern_int(7);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, int_or_string),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, bool_or_string),
            StaticMembership::NotMember
        );
    }

    #[test]
    fn type_value_exact_membership_uses_value_identity() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit_type = types.unit();
        let never_type = types.never();
        let unit_value = values.intern_type(unit_type, &types).expect("Unit is a proper type");
        let never_value = values.intern_type(never_type, &types).expect("Never is a proper type");
        let exact_unit = types.exact(&values, unit_value).expect("same-line exact value");

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit_value, exact_unit),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, never_value, exact_unit),
            StaticMembership::NotMember
        );
    }

    #[test]
    fn membership_in_open_target_is_unknown() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "Membership".into()));
        let parameter = types.intern_type_parameter(TypeParameterData::new(owner, 0, "T", KindId::TYPE));
        let open_target = types.parameter_form(parameter);
        let value = values.intern_int(7);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, open_target),
            StaticMembership::Unknown
        );
    }

    /// A reconstructed `Point` value whose declaration is absent from the (empty) data table,
    /// so its ordinary classifier is unavailable while its `exact(_)` identity is not.
    fn unclassifiable_point(values: &mut StaticValueStore, types: &mut TypeStore) -> StaticValueRef {
        let point = DeclarationId::new(ModuleId::universe_root(), "Point".into());
        let point_type = types.nominal_type(point.clone());
        values
            .intern_data_reconstructed(point.clone(), DataConstructorId::new(point), point_type, Vec::new())
            .expect("reconstructed data value")
    }

    #[test]
    fn union_exact_alternative_is_proved_without_ordinary_classifier() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let point_value = unclassifiable_point(&mut values, &mut types);
        assert!(values.static_value_type(point_value, &mut types, &data, &enums).is_err());
        let exact_point = types.exact(&values, point_value).expect("same-lineage exact value");
        let other = types.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Other".into()));
        let other_or_exact_point = types.union(&[other, exact_point]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, point_value, other_or_exact_point),
            StaticMembership::Member
        );
    }

    #[test]
    fn union_unavailable_classifier_without_proof_is_unknown() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let point_value = unclassifiable_point(&mut values, &mut types);
        let eight = values.intern_int(8);
        let exact_eight = types.exact(&values, eight).expect("same-lineage exact value");
        let other = types.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Other".into()));
        let other_or_exact_eight = types.union(&[other, exact_eight]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, point_value, other_or_exact_eight),
            StaticMembership::Unknown
        );
    }

    #[test]
    fn union_exact_mismatch_defers_to_matching_alternative() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let seven = values.intern_int(7);
        let eight = values.intern_int(8);
        let exact_eight = types.exact(&values, eight).expect("same-lineage exact value");
        let int_type = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let exact_eight_or_int = types.union(&[exact_eight, int_type]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, seven, exact_eight_or_int),
            StaticMembership::Member
        );
    }

    #[test]
    fn union_without_matching_alternative_refutes() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let seven = values.intern_int(7);
        let eight = values.intern_int(8);
        let exact_eight = types.exact(&values, eight).expect("same-lineage exact value");
        // Registers `Int` so the ordinary classifier of `7` is available to refute `String`.
        types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let string_type = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::String));
        let exact_eight_or_string = types.union(&[exact_eight, string_type]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, seven, exact_eight_or_string),
            StaticMembership::NotMember
        );
    }

    #[test]
    fn test_carrier_satisfies_testof_and_subtype_while_uncertified_type_remains_unknown() {
        let builtins = crate::typing_builtins::TypingBuiltins::shared().expect("canonical typing builtins");
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();

        let int_type = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let string_type = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::String));
        let any_type = types.any();

        let unary = types.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let apply_unary = |types: &mut TypeStore, decl: DeclarationId, arg: TypeId| {
            let origin = types.nominal_form(decl, unary);
            types.apply_type_form(origin, &[arg]).unwrap()
        };
        let test_of_int = apply_unary(&mut types, builtins.test_of.clone(), int_type);
        let test_of_any = apply_unary(&mut types, builtins.test_of.clone(), any_type);
        let test_of_string = apply_unary(&mut types, builtins.test_of.clone(), string_type);
        let subtype_of_int = apply_unary(&mut types, builtins.subtype_of.clone(), int_type);
        let meta_int = apply_unary(&mut types, builtins.meta.clone(), int_type);

        let carrier = values.intern_test_carrier_imported(int_type, &mut types).expect("carrier interns");
        let plain = values.intern_type(int_type, &types).expect("plain type interns");

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, carrier, test_of_int),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, carrier, test_of_any),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, carrier, subtype_of_int),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, carrier, test_of_string),
            StaticMembership::NotMember
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, carrier, meta_int),
            StaticMembership::Unknown
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, plain, test_of_int),
            StaticMembership::Unknown
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, plain, subtype_of_int),
            StaticMembership::Member
        );
        assert!(values.semantic_eq(carrier, plain).unwrap());
        assert_ne!(values.content_fingerprint(carrier).unwrap(), values.content_fingerprint(plain).unwrap());
    }
}
