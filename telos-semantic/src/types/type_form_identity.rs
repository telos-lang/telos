//! Bounded semantic identity for first-class `TypeForm<K>` values.
//!
//! Equality is kind-aware. Proper types use the canonical subtype relation in
//! both directions; non-proper forms use their canonical structural semantics.
//! Hashing mirrors those decisions, including subtype absorption inside unions,
//! so semantic equality implies equal hashes without relying on descriptor or
//! store-local identity.

use super::id::{KindId, TypeId};
use super::outcome::{BlockReason, BudgetReport, DynamicBoundaryObligation, RelationFailure, RelationOutcome};
use super::relation::{TypeHierarchy, check_subtype_bounded};
use super::row::{RecordRowTail, SurfaceRowTail};
use super::store::{AnonymousTupleRemainder, StaticArgument, TypeData, TypeStore};
use crate::conformance_identity::PortableIdentity;
use crate::db::{CancellationToken, QueryBudget};
use crate::static_value::membership::{StaticMembership, mentions_open_structure};
use crate::types::evidence::UnknownReason;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use telos_type_meta::stable_hash::StableHasher;

/// Terminal result of a bounded first-class type-form identity query.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeFormIdentityOutcome<T> {
    Decided(T),
    Symbolic(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}

impl<T> TypeFormIdentityOutcome<T> {
    fn map<U>(self, f: impl FnOnce(T) -> U) -> TypeFormIdentityOutcome<U> {
        match self {
            Self::Decided(value) => TypeFormIdentityOutcome::Decided(f(value)),
            Self::Symbolic(reason) => TypeFormIdentityOutcome::Symbolic(reason),
            Self::Blocked(reason) => TypeFormIdentityOutcome::Blocked(reason),
            Self::Dynamic(obligation) => TypeFormIdentityOutcome::Dynamic(obligation),
            Self::Cancelled => TypeFormIdentityOutcome::Cancelled,
            Self::BudgetExceeded(report) => TypeFormIdentityOutcome::BudgetExceeded(report),
            Self::InternalFailure(message) => TypeFormIdentityOutcome::InternalFailure(message),
        }
    }
}

fn definitive_refutation(failure: &RelationFailure) -> bool {
    matches!(
        failure,
        RelationFailure::TypeMismatch { .. } | RelationFailure::IncompatibleNominal { .. } | RelationFailure::UnionMemberMismatch { .. }
    )
}

fn relation_bool(outcome: RelationOutcome) -> TypeFormIdentityOutcome<bool> {
    match outcome {
        RelationOutcome::Proven { .. } => TypeFormIdentityOutcome::Decided(true),
        RelationOutcome::Refuted(failure) if definitive_refutation(&failure) => TypeFormIdentityOutcome::Decided(false),
        RelationOutcome::Refuted(_) => TypeFormIdentityOutcome::Symbolic(UnknownReason::UnderconstrainedTypeVariable),
        RelationOutcome::Blocked(BlockReason::BudgetExceeded(report)) | RelationOutcome::BudgetExceeded(report) => {
            TypeFormIdentityOutcome::BudgetExceeded(report)
        }
        RelationOutcome::Blocked(reason) => TypeFormIdentityOutcome::Blocked(reason),
        RelationOutcome::DynamicBoundary(obligation) => TypeFormIdentityOutcome::Dynamic(obligation),
        RelationOutcome::Cancelled => TypeFormIdentityOutcome::Cancelled,
        RelationOutcome::InternalFailure(message) => TypeFormIdentityOutcome::InternalFailure(message),
    }
}

fn subtype(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<bool> {
    relation_bool(check_subtype_bounded(store, hierarchy, sub, sup, budget, cancellation))
}

fn closed_proper_type(store: &TypeStore, ty: TypeId, budget: &mut QueryBudget, cancellation: &CancellationToken) -> TypeFormIdentityOutcome<()> {
    match mentions_open_structure(store, ty, budget, cancellation) {
        Ok(false) => TypeFormIdentityOutcome::Decided(()),
        Ok(true) => TypeFormIdentityOutcome::Symbolic(UnknownReason::UnderconstrainedTypeVariable),
        Err(StaticMembership::Cancelled) => TypeFormIdentityOutcome::Cancelled,
        Err(StaticMembership::BudgetExceeded(report)) => TypeFormIdentityOutcome::BudgetExceeded(report),
        Err(StaticMembership::Blocked(reason)) => TypeFormIdentityOutcome::Blocked(reason),
        Err(StaticMembership::Dynamic(obligation)) => TypeFormIdentityOutcome::Dynamic(obligation),
        Err(StaticMembership::InternalFailure(message)) => TypeFormIdentityOutcome::InternalFailure(message),
        Err(_) => TypeFormIdentityOutcome::Symbolic(UnknownReason::UnderconstrainedTypeVariable),
    }
}

/// Computes the bounded semantic join of two closed proper types.
///
/// Representation-exact union laws are applied first, then the flattened
/// members are reduced to the most-general semantic antichain. Incomplete
/// relation evidence is preserved rather than treated as a negative proof.
pub fn union_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    left: TypeId,
    right: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<TypeId> {
    if cancellation.is_cancelled() {
        return TypeFormIdentityOutcome::Cancelled;
    }
    if store.try_get(left).is_none() || store.try_get(right).is_none() {
        return TypeFormIdentityOutcome::InternalFailure("type-form union references an unavailable type".into());
    }
    if !store.is_proper_type(left) || !store.is_proper_type(right) {
        return TypeFormIdentityOutcome::InternalFailure("type-form union requires proper types".into());
    }

    for ty in [left, right] {
        match closed_proper_type(store, ty, budget, cancellation) {
            TypeFormIdentityOutcome::Decided(()) => {}
            other => return other.map(|_| ty),
        }
    }

    let represented = store.union(&[left, right]);
    let TypeData::Union(members) = store.get(represented).clone() else {
        return TypeFormIdentityOutcome::Decided(represented);
    };
    match semantic_union_antichain(store, hierarchy, members.into_vec(), budget, cancellation) {
        TypeFormIdentityOutcome::Decided(retained) => TypeFormIdentityOutcome::Decided(store.union(&retained)),
        other => other.map(|_| represented),
    }
}

/// Computes the bounded semantic meet of two closed proper types.
///
/// Representation-exact intersection laws are applied first, then the
/// flattened members are reduced to the most-specific semantic antichain.
/// Incomplete relation evidence is preserved explicitly; it never becomes a
/// false claim of disjointness.
pub fn intersection_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    left: TypeId,
    right: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<TypeId> {
    if cancellation.is_cancelled() {
        return TypeFormIdentityOutcome::Cancelled;
    }
    if store.try_get(left).is_none() || store.try_get(right).is_none() {
        return TypeFormIdentityOutcome::InternalFailure("type-form intersection references an unavailable type".into());
    }
    if !store.is_proper_type(left) || !store.is_proper_type(right) {
        return TypeFormIdentityOutcome::InternalFailure("type-form intersection requires proper types".into());
    }

    for ty in [left, right] {
        match closed_proper_type(store, ty, budget, cancellation) {
            TypeFormIdentityOutcome::Decided(()) => {}
            other => return other.map(|_| ty),
        }
    }

    let represented = store.intersection(&[left, right]);
    let TypeData::Intersection(members) = store.get(represented).clone() else {
        return TypeFormIdentityOutcome::Decided(represented);
    };
    match semantic_intersection_antichain(store, hierarchy, members.into_vec(), budget, cancellation) {
        TypeFormIdentityOutcome::Decided(retained) => TypeFormIdentityOutcome::Decided(store.intersection(&retained)),
        other => other.map(|_| represented),
    }
}

/// Decides semantic equality of two canonical first-class type forms.
pub fn equal_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    left: TypeId,
    right: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<bool> {
    if cancellation.is_cancelled() {
        return TypeFormIdentityOutcome::Cancelled;
    }
    if store.try_get(left).is_none() || store.try_get(right).is_none() {
        return TypeFormIdentityOutcome::InternalFailure("type-form equality references an unavailable type".into());
    }
    if left == right {
        return TypeFormIdentityOutcome::Decided(true);
    }
    let left_kind = store.kind_of(left);
    let right_kind = store.kind_of(right);
    if left_kind != right_kind {
        return TypeFormIdentityOutcome::Decided(false);
    }
    if left_kind == KindId::TYPE {
        if let outcome @ (TypeFormIdentityOutcome::Symbolic(_)
        | TypeFormIdentityOutcome::Blocked(_)
        | TypeFormIdentityOutcome::Dynamic(_)
        | TypeFormIdentityOutcome::Cancelled
        | TypeFormIdentityOutcome::BudgetExceeded(_)
        | TypeFormIdentityOutcome::InternalFailure(_)) = closed_proper_type(store, left, budget, cancellation)
        {
            return outcome.map(|_| false);
        }
        if let outcome @ (TypeFormIdentityOutcome::Symbolic(_)
        | TypeFormIdentityOutcome::Blocked(_)
        | TypeFormIdentityOutcome::Dynamic(_)
        | TypeFormIdentityOutcome::Cancelled
        | TypeFormIdentityOutcome::BudgetExceeded(_)
        | TypeFormIdentityOutcome::InternalFailure(_)) = closed_proper_type(store, right, budget, cancellation)
        {
            return outcome.map(|_| false);
        }
        match subtype(store, hierarchy, left, right, budget, cancellation) {
            TypeFormIdentityOutcome::Decided(false) => TypeFormIdentityOutcome::Decided(false),
            TypeFormIdentityOutcome::Decided(true) => subtype(store, hierarchy, right, left, budget, cancellation),
            other => other,
        }
    } else {
        equal_nonproper(store, hierarchy, left, right, budget, cancellation)
    }
}
fn equal_nonproper(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    left: TypeId,
    right: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<bool> {
    if cancellation.is_cancelled() {
        return TypeFormIdentityOutcome::Cancelled;
    }
    if let Err(report) = budget.charge_step() {
        return TypeFormIdentityOutcome::BudgetExceeded(report);
    }
    let left_data = store.get(left).clone();
    let right_data = store.get(right).clone();
    match (left_data, right_data) {
        (
            TypeData::Applied {
                origin: left_origin,
                arguments: left_arguments,
            },
            TypeData::Applied {
                origin: right_origin,
                arguments: right_arguments,
            },
        ) if left_arguments.len() == right_arguments.len() => {
            match equal_bounded(store, hierarchy, left_origin, right_origin, budget, cancellation) {
                TypeFormIdentityOutcome::Decided(true) => {}
                TypeFormIdentityOutcome::Decided(false) => return TypeFormIdentityOutcome::Decided(false),
                other => return other,
            }
            for (left, right) in left_arguments.iter().copied().zip(right_arguments.iter().copied()) {
                match (left, right) {
                    (StaticArgument::Term(left), StaticArgument::Term(right)) => match equal_bounded(store, hierarchy, left, right, budget, cancellation) {
                        TypeFormIdentityOutcome::Decided(true) => {}
                        TypeFormIdentityOutcome::Decided(false) => return TypeFormIdentityOutcome::Decided(false),
                        other => return other,
                    },
                    _ if left == right => {}
                    _ => return TypeFormIdentityOutcome::Decided(false),
                }
            }
            TypeFormIdentityOutcome::Decided(true)
        }
        (TypeData::TypePack(left), TypeData::TypePack(right)) if left.len() == right.len() => {
            for (left, right) in left.iter().copied().zip(right.iter().copied()) {
                match equal_bounded(store, hierarchy, left, right, budget, cancellation) {
                    TypeFormIdentityOutcome::Decided(true) => {}
                    TypeFormIdentityOutcome::Decided(false) => return TypeFormIdentityOutcome::Decided(false),
                    other => return other,
                }
            }
            TypeFormIdentityOutcome::Decided(true)
        }
        (TypeData::LabeledTypePack(left), TypeData::LabeledTypePack(right)) if left.len() == right.len() => {
            for (left, right) in left.iter().zip(right.iter()) {
                if left.label != right.label {
                    return TypeFormIdentityOutcome::Decided(false);
                }
                match equal_bounded(store, hierarchy, left.element, right.element, budget, cancellation) {
                    TypeFormIdentityOutcome::Decided(true) => {}
                    TypeFormIdentityOutcome::Decided(false) => return TypeFormIdentityOutcome::Decided(false),
                    other => return other,
                }
            }
            TypeFormIdentityOutcome::Decided(true)
        }
        (TypeData::CompleteTypePack { positionals: lp, labeled: ll }, TypeData::CompleteTypePack { positionals: rp, labeled: rl }) => {
            for (left, right) in [(lp, rp), (ll, rl)] {
                match equal_bounded(store, hierarchy, left, right, budget, cancellation) {
                    TypeFormIdentityOutcome::Decided(true) => {}
                    TypeFormIdentityOutcome::Decided(false) => return TypeFormIdentityOutcome::Decided(false),
                    other => return other,
                }
            }
            TypeFormIdentityOutcome::Decided(true)
        }
        (TypeData::TypeForm(left), TypeData::TypeForm(right)) => TypeFormIdentityOutcome::Decided(left == right),
        _ => {
            for ty in [left, right] {
                match contains_open_form(store, ty, budget, cancellation) {
                    Ok(false) => {}
                    Ok(true) => return TypeFormIdentityOutcome::Symbolic(UnknownReason::UnderconstrainedTypeVariable),
                    Err(outcome) => return outcome,
                }
            }
            TypeFormIdentityOutcome::Decided(false)
        }
    }
}

fn contains_open_form(
    store: &TypeStore,
    root: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> Result<bool, TypeFormIdentityOutcome<bool>> {
    let mut pending = vec![root];
    let mut seen = HashSet::new();
    while let Some(ty) = pending.pop() {
        if cancellation.is_cancelled() {
            return Err(TypeFormIdentityOutcome::Cancelled);
        }
        // Charge edges before deduplication: a wide pack may contain the same
        // canonical node repeatedly, but traversing those edges still costs work.
        budget.charge_step().map_err(TypeFormIdentityOutcome::BudgetExceeded)?;
        if !seen.insert(ty) {
            continue;
        }
        let data = store
            .try_get(ty)
            .ok_or_else(|| TypeFormIdentityOutcome::InternalFailure("type-form identity references an unavailable type".into()))?;
        let push_argument = |argument: &StaticArgument, pending: &mut Vec<TypeId>| -> bool {
            match argument {
                StaticArgument::Term(ty) => {
                    pending.push(*ty);
                    false
                }
                StaticArgument::DynamicType => true,
                StaticArgument::RecordRow(_) | StaticArgument::Value(_) => false,
            }
        };
        match data {
            TypeData::Parameter(_)
            | TypeData::BoundType(_)
            | TypeData::SelfType(_)
            | TypeData::AssociatedProjection(_)
            | TypeData::TypeMemberProjection(_)
            | TypeData::StaticApplication { .. } => return Ok(true),
            TypeData::Applied { origin, arguments } => {
                pending.push(*origin);
                if arguments.iter().any(|argument| push_argument(argument, &mut pending)) {
                    return Ok(true);
                }
            }
            TypeData::Union(members)
            | TypeData::Intersection(members)
            | TypeData::TypePack(members)
            | TypeData::TypePackConcat(members)
            | TypeData::LabeledTypePackConcat(members) => pending.extend(members.iter().copied()),
            TypeData::OpenTypePack { fixed, remainder } => {
                pending.extend(fixed.iter().copied());
                if let AnonymousTupleRemainder::Typed(ty) = remainder {
                    pending.push(*ty);
                }
            }
            TypeData::LabeledTypePack(members) => pending.extend(members.iter().map(|member| member.element)),
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                pending.extend(fixed.iter().map(|member| member.element));
                if let AnonymousTupleRemainder::Typed(ty) = remainder {
                    pending.push(*ty);
                }
            }
            TypeData::Tuple(tuple) => {
                pending.extend(tuple.elements.iter().map(|element| element.ty));
                for remainder in [tuple.positional_remainder, tuple.labeled_remainder] {
                    if let AnonymousTupleRemainder::Typed(ty) = remainder {
                        pending.push(ty);
                    }
                }
            }
            TypeData::Pack(pack) => {
                pending.extend(pack.elements.iter().map(|element| element.ty));
                for remainder in [pack.positional_remainder, pack.labeled_remainder] {
                    if let AnonymousTupleRemainder::Typed(ty) = remainder {
                        pending.push(ty);
                    }
                }
            }
            TypeData::Record(row) => {
                let row = store.record_row(*row);
                pending.extend(row.fields.iter().map(|field| field.ty));
                if !matches!(row.tail, RecordRowTail::Closed | RecordRowTail::Anonymous(_)) {
                    return Ok(true);
                }
                if let RecordRowTail::Anonymous(remainder) = row.tail {
                    pending.push(remainder.key_type());
                    pending.extend(remainder.value_type());
                }
            }
            TypeData::Surface(row) | TypeData::SurfaceRow(row) | TypeData::RecursiveSurface(row) => {
                let row = store.surface_row(*row);
                pending.extend(row.entries.iter().flat_map(|entry| entry.arms.iter().map(|arm| arm.signature)));
                pending.extend(row.rest_entries.iter().flat_map(|entry| entry.arms.iter().map(|arm| arm.signature)));
                match row.tail {
                    SurfaceRowTail::Closed | SurfaceRowTail::Open => {}
                    SurfaceRowTail::Parameter(_) | SurfaceRowTail::Projection(_) => return Ok(true),
                }
            }
            TypeData::CompleteTypePack { positionals, labeled }
            | TypeData::TupleFromPacks { positionals, labeled }
            | TypeData::PackFromPacks { positionals, labeled } => pending.extend([*positionals, *labeled]),
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => pending.extend([*positionals, *labeled, *return_type]),
            TypeData::Callable(callable) => {
                pending.extend(callable.parameters.iter().map(|parameter| parameter.ty));
                pending.push(callable.return_type);
            }
            TypeData::Family(family) => pending.extend(store.get_family(*family).members.iter().map(|member| member.ty)),
            TypeData::ExactCase { enum_type, .. } => pending.push(*enum_type),
            TypeData::Existential { trait_ref, associated } => {
                pending.extend(trait_ref.arguments.iter().copied());
                pending.extend(associated.iter().map(|(_, ty)| *ty));
            }
            TypeData::StaticData(term) => {
                if term.arguments.iter().any(|argument| push_argument(argument, &mut pending)) {
                    return Ok(true);
                }
            }
            TypeData::Lambda(_) => {}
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

fn stable<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = StableHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn combine(tag: u8, values: impl IntoIterator<Item = u64>) -> u64 {
    let mut hasher = StableHasher::new();
    tag.hash(&mut hasher);
    for value in values {
        value.hash(&mut hasher);
    }
    hasher.finish()
}

/// Computes a stable hash that is lawful with semantic type-form equality.
pub fn hash_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<u64> {
    if store.try_get(ty).is_none() {
        return TypeFormIdentityOutcome::InternalFailure("type-form hash references an unavailable type".into());
    }
    if store.kind_of(ty) == KindId::TYPE {
        match closed_proper_type(store, ty, budget, cancellation) {
            TypeFormIdentityOutcome::Decided(()) => {}
            other => return other.map(|_| 0),
        }
    } else {
        match contains_open_form(store, ty, budget, cancellation) {
            Ok(false) => {}
            Ok(true) => return TypeFormIdentityOutcome::Symbolic(UnknownReason::UnderconstrainedTypeVariable),
            Err(outcome) => return outcome.map(|_| 0),
        }
    }
    let mut memo = HashMap::new();
    hash_form(store, hierarchy, ty, budget, cancellation, &mut memo)
}
fn hash_form(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    memo: &mut HashMap<TypeId, u64>,
) -> TypeFormIdentityOutcome<u64> {
    if let Some(hash) = memo.get(&ty).copied() {
        return TypeFormIdentityOutcome::Decided(hash);
    }
    if cancellation.is_cancelled() {
        return TypeFormIdentityOutcome::Cancelled;
    }
    if let Err(report) = budget.charge_step() {
        return TypeFormIdentityOutcome::BudgetExceeded(report);
    }

    let kind = store.kind_of(ty);
    let data = store.get(ty).clone();
    let result = match data {
        TypeData::Applied { origin, arguments } => {
            let origin_hash = match hash_form(store, hierarchy, origin, budget, cancellation, memo) {
                TypeFormIdentityOutcome::Decided(hash) => hash,
                other => return other,
            };
            let mut parts = Vec::with_capacity(arguments.len() + 1);
            parts.push(origin_hash);
            for argument in arguments.iter().copied() {
                let hash = match argument {
                    StaticArgument::Term(ty) => match hash_form(store, hierarchy, ty, budget, cancellation, memo) {
                        TypeFormIdentityOutcome::Decided(hash) => hash,
                        other => return other,
                    },
                    _ => PortableIdentity::new(store).static_argument(&argument),
                };
                parts.push(hash);
            }
            combine(5, parts)
        }
        TypeData::ExactCase { variant, enum_type } => {
            let enum_hash = match hash_form(store, hierarchy, enum_type, budget, cancellation, memo) {
                TypeFormIdentityOutcome::Decided(hash) => hash,
                other => return other,
            };
            combine(6, [stable(store.variant_identity(variant)), enum_hash])
        }
        TypeData::Union(members) => {
            let retained = match semantic_union_antichain(store, hierarchy, members.into_vec(), budget, cancellation) {
                TypeFormIdentityOutcome::Decided(members) => members,
                other => return other.map(|_| 0),
            };
            let mut hashes = Vec::with_capacity(retained.len());
            for member in retained {
                let hash = match hash_form(store, hierarchy, member, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                hashes.push(hash);
            }
            hashes.sort_unstable();
            hashes.dedup();
            if hashes.len() == 1 { hashes[0] } else { combine(7, hashes) }
        }
        TypeData::Intersection(members) => {
            let retained = match semantic_intersection_antichain(store, hierarchy, members.into_vec(), budget, cancellation) {
                TypeFormIdentityOutcome::Decided(members) => members,
                other => return other.map(|_| 0),
            };
            let mut hashes = Vec::with_capacity(retained.len());
            for member in retained {
                let hash = match hash_form(store, hierarchy, member, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                hashes.push(hash);
            }
            hashes.sort_unstable();
            hashes.dedup();
            if hashes.len() == 1 { hashes[0] } else { combine(47, hashes) }
        }
        TypeData::Tuple(tuple) => {
            let mut parts = Vec::with_capacity(tuple.elements.len() + 2);
            for element in tuple.elements.iter() {
                let child = match hash_form(store, hierarchy, element.ty, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(combine(0, [stable(&element.label), child]));
            }
            for remainder in [tuple.positional_remainder, tuple.labeled_remainder] {
                let hash = match remainder {
                    AnonymousTupleRemainder::None => stable(&0u8),
                    AnonymousTupleRemainder::Unconstrained => stable(&1u8),
                    AnonymousTupleRemainder::Typed(ty) => {
                        let child = match hash_form(store, hierarchy, ty, budget, cancellation, memo) {
                            TypeFormIdentityOutcome::Decided(hash) => hash,
                            other => return other,
                        };
                        combine(2, [child])
                    }
                };
                parts.push(hash);
            }
            combine(8, parts)
        }
        TypeData::Pack(pack) => {
            let mut parts = Vec::with_capacity(pack.elements.len() + 2);
            for element in pack.elements.iter() {
                let child = match hash_form(store, hierarchy, element.ty, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(combine(0, [stable(&element.label), child]));
            }
            for remainder in [pack.positional_remainder, pack.labeled_remainder] {
                let hash = match remainder {
                    AnonymousTupleRemainder::None => stable(&0u8),
                    AnonymousTupleRemainder::Unconstrained => stable(&1u8),
                    AnonymousTupleRemainder::Typed(ty) => {
                        let child = match hash_form(store, hierarchy, ty, budget, cancellation, memo) {
                            TypeFormIdentityOutcome::Decided(hash) => hash,
                            other => return other,
                        };
                        combine(2, [child])
                    }
                };
                parts.push(hash);
            }
            combine(16, parts)
        }
        TypeData::Record(row_id) => {
            let row = store.record_row(row_id).clone();
            let mut parts = Vec::with_capacity(row.fields.len() + 1);
            for field in row.fields.iter() {
                let child = match hash_form(store, hierarchy, field.ty, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(combine(0, [stable(&field.key), stable(&field.presence), child]));
            }
            let tail = match row.tail {
                RecordRowTail::Closed => stable(&0u8),
                RecordRowTail::Anonymous(remainder) => {
                    let key = match hash_form(store, hierarchy, remainder.key_type(), budget, cancellation, memo) {
                        TypeFormIdentityOutcome::Decided(hash) => hash,
                        other => return other,
                    };
                    let value = match remainder.value_type() {
                        Some(value) => match hash_form(store, hierarchy, value, budget, cancellation, memo) {
                            TypeFormIdentityOutcome::Decided(hash) => hash,
                            other => return other,
                        },
                        None => 0,
                    };
                    combine(1, [key, value])
                }
                RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => {
                    return TypeFormIdentityOutcome::Symbolic(UnknownReason::UnderconstrainedTypeVariable);
                }
            };
            parts.push(tail);
            combine(9, parts)
        }
        TypeData::Callable(callable) => {
            let mut parts = Vec::with_capacity(callable.parameters.len() + 1);
            for parameter in callable.parameters.iter() {
                let child = match hash_form(store, hierarchy, parameter.ty, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(combine(0, [stable(&parameter.label), stable(&parameter.rest), child]));
            }
            let result = match hash_form(store, hierarchy, callable.return_type, budget, cancellation, memo) {
                TypeFormIdentityOutcome::Decided(hash) => hash,
                other => return other,
            };
            parts.push(result);
            combine(19, parts)
        }
        TypeData::Family(family_id) => {
            let family = store.get_family(family_id).clone();
            let mut parts = Vec::with_capacity(family.members.len());
            for member in family.members.iter() {
                let child = match hash_form(store, hierarchy, member.ty, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(combine(0, [stable(&member.operation), stable(&member.member_kind), child]));
            }
            combine(20, parts)
        }
        TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id) => {
            let row = store.surface_row(row_id).clone();
            let mut parts = Vec::new();
            for entry in row.entries.iter() {
                let mut entry_parts = vec![stable(&entry.selector), stable(&entry.optional)];
                for arm in entry.arms.iter() {
                    let signature = match hash_form(store, hierarchy, arm.signature, budget, cancellation, memo) {
                        TypeFormIdentityOutcome::Decided(hash) => hash,
                        other => return other,
                    };
                    entry_parts.push(combine(0, [signature, stable(&arm.is_final), stable(&arm.routable)]));
                }
                parts.push(combine(0, entry_parts));
            }
            for entry in row.rest_entries.iter() {
                let mut entry_parts = vec![
                    match &entry.domain {
                        telos_common::selector::SurfaceRestDomain::LegacyPattern(pattern) => stable(pattern),
                        domain => stable(domain),
                    },
                    stable(&entry.optional),
                ];
                for arm in entry.arms.iter() {
                    let signature = match hash_form(store, hierarchy, arm.signature, budget, cancellation, memo) {
                        TypeFormIdentityOutcome::Decided(hash) => hash,
                        other => return other,
                    };
                    entry_parts.push(combine(0, [signature, stable(&arm.is_final), stable(&arm.routable)]));
                }
                parts.push(combine(1, entry_parts));
            }
            parts.push(match row.tail {
                SurfaceRowTail::Closed => stable(&0u8),
                SurfaceRowTail::Open => stable(&1u8),
                SurfaceRowTail::Parameter(_) | SurfaceRowTail::Projection(_) => {
                    return TypeFormIdentityOutcome::Symbolic(UnknownReason::UnderconstrainedTypeVariable);
                }
            });
            combine(42, parts)
        }
        TypeData::Existential { trait_ref, associated } => {
            let mut parts = vec![stable(&trait_ref.declaration)];
            for argument in trait_ref.arguments.iter().copied() {
                let hash = match hash_form(store, hierarchy, argument, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(hash);
            }
            for (requirement, ty) in associated.iter() {
                let hash = match hash_form(store, hierarchy, *ty, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(combine(0, [stable(requirement), hash]));
            }
            combine(46, parts)
        }
        TypeData::TypePack(elements) => {
            let mut parts = Vec::with_capacity(elements.len());
            for element in elements.iter().copied() {
                let hash = match hash_form(store, hierarchy, element, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(hash);
            }
            combine(10, parts)
        }
        TypeData::LabeledTypePack(elements) => {
            let mut parts = Vec::with_capacity(elements.len());
            for element in elements.iter() {
                let hash = match hash_form(store, hierarchy, element.element, budget, cancellation, memo) {
                    TypeFormIdentityOutcome::Decided(hash) => hash,
                    other => return other,
                };
                parts.push(combine(0, [stable(&element.label), hash]));
            }
            combine(11, parts)
        }
        TypeData::CompleteTypePack { positionals, labeled } => {
            let positionals = match hash_form(store, hierarchy, positionals, budget, cancellation, memo) {
                TypeFormIdentityOutcome::Decided(hash) => hash,
                other => return other,
            };
            let labeled = match hash_form(store, hierarchy, labeled, budget, cancellation, memo) {
                TypeFormIdentityOutcome::Decided(hash) => hash,
                other => return other,
            };
            combine(12, [positionals, labeled])
        }
        _ => {
            // These forms are either nominal/atomic under the subtype relation,
            // or canonical non-proper forms whose semantic equality is their
            // alpha-normalized structural identity.
            combine(250, [PortableIdentity::new(store).kind(kind), PortableIdentity::new(store).ty(ty)])
        }
    };
    memo.insert(ty, result);
    TypeFormIdentityOutcome::Decided(result)
}

fn semantic_union_antichain(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    mut members: Vec<TypeId>,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<Vec<TypeId>> {
    // Stable structural order makes the representative selected for mutually
    // equivalent members independent of store-local TypeId allocation order.
    {
        let identity = PortableIdentity::new(store);
        members.sort_by_cached_key(|member| identity.ty(*member));
    }
    let mut retained = Vec::<TypeId>::new();

    'candidate: for candidate in members {
        let mut remove = Vec::new();
        for (index, &existing) in retained.iter().enumerate() {
            match subtype(store, hierarchy, candidate, existing, budget, cancellation) {
                TypeFormIdentityOutcome::Decided(true) => continue 'candidate,
                TypeFormIdentityOutcome::Decided(false) => {}
                other => return other.map(|_| Vec::new()),
            }
            match subtype(store, hierarchy, existing, candidate, budget, cancellation) {
                TypeFormIdentityOutcome::Decided(true) => remove.push(index),
                TypeFormIdentityOutcome::Decided(false) => {}
                other => return other.map(|_| Vec::new()),
            }
        }
        for index in remove.into_iter().rev() {
            retained.remove(index);
        }
        retained.push(candidate);
    }
    TypeFormIdentityOutcome::Decided(retained)
}

fn semantic_intersection_antichain(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    mut members: Vec<TypeId>,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> TypeFormIdentityOutcome<Vec<TypeId>> {
    // Intersection absorption is dual to union absorption: if A <: B then
    // A & B == A, so retain the most-specific antichain. Stable structural
    // order makes mutually equivalent representative choice allocation-neutral.
    {
        let identity = PortableIdentity::new(store);
        members.sort_by_cached_key(|member| identity.ty(*member));
    }
    let mut retained = Vec::<TypeId>::new();

    'candidate: for candidate in members {
        let mut remove = Vec::new();
        for (index, &existing) in retained.iter().enumerate() {
            match subtype(store, hierarchy, existing, candidate, budget, cancellation) {
                TypeFormIdentityOutcome::Decided(true) => continue 'candidate,
                TypeFormIdentityOutcome::Decided(false) => {}
                other => return other.map(|_| Vec::new()),
            }
            match subtype(store, hierarchy, candidate, existing, budget, cancellation) {
                TypeFormIdentityOutcome::Decided(true) => remove.push(index),
                TypeFormIdentityOutcome::Decided(false) => {}
                other => return other.map(|_| Vec::new()),
            }
        }
        for index in remove.into_iter().rev() {
            retained.remove(index);
        }
        retained.push(candidate);
    }
    TypeFormIdentityOutcome::Decided(retained)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{DeclarationId, ModuleId};
    use crate::types::relation::MapTypeHierarchy;

    fn declaration(name: &str) -> DeclarationId {
        DeclarationId::new(ModuleId::universe_root(), name.into())
    }

    fn assert_equal_hash_law(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, left: TypeId, right: TypeId) {
        let cancellation = CancellationToken::new();
        let mut equality_budget = QueryBudget::default();
        assert!(
            matches!(
                equal_bounded(store, hierarchy, left, right, &mut equality_budget, &cancellation),
                TypeFormIdentityOutcome::Decided(true)
            ),
            "expected semantic equality: {} vs {}",
            store.format_type(left),
            store.format_type(right)
        );

        let mut left_budget = QueryBudget::default();
        let left_hash = match hash_bounded(store, hierarchy, left, &mut left_budget, &cancellation) {
            TypeFormIdentityOutcome::Decided(hash) => hash,
            other => panic!("left hash did not decide: {other:?}"),
        };
        let mut right_budget = QueryBudget::default();
        let right_hash = match hash_bounded(store, hierarchy, right, &mut right_budget, &cancellation) {
            TypeFormIdentityOutcome::Decided(hash) => hash,
            other => panic!("right hash did not decide: {other:?}"),
        };
        assert_eq!(
            left_hash,
            right_hash,
            "semantic equality must imply equal hashes: {} vs {}",
            store.format_type(left),
            store.format_type(right)
        );
    }

    #[test]
    fn semantic_equality_implies_equal_hash_for_algebraic_forms() {
        let mut store = TypeStore::new();
        let animal_decl = declaration("Animal");
        let dog_decl = declaration("Dog");
        let cat_decl = declaration("Cat");
        let animal = store.nominal(animal_decl.clone());
        let dog = store.nominal(dog_decl.clone());
        let cat = store.nominal(cat_decl);
        let mut hierarchy = MapTypeHierarchy::new();
        hierarchy.insert(dog_decl, animal_decl);

        let redundant_union = store.union(&[dog, animal]);
        assert_equal_hash_law(&mut store, &hierarchy, redundant_union, animal);

        let redundant_intersection = store.intersection(&[animal, dog]);
        assert_equal_hash_law(&mut store, &hierarchy, redundant_intersection, dog);

        let union_forward = store.union(&[dog, cat]);
        let union_reverse = store.union(&[cat, dog]);
        assert_equal_hash_law(&mut store, &hierarchy, union_forward, union_reverse);

        let intersection_forward = store.intersection(&[dog, cat]);
        let intersection_reverse = store.intersection(&[cat, dog]);
        assert_equal_hash_law(&mut store, &hierarchy, intersection_forward, intersection_reverse);
    }

    #[test]
    fn nonproper_identity_preflight_charges_repeated_edges_and_cancels() {
        let mut store = TypeStore::new();
        let element = store.nominal(declaration("Element"));
        let left = store.type_pack(vec![element; 64].into_boxed_slice()).unwrap();
        let right = store.type_pack(vec![element; 63].into_boxed_slice()).unwrap();
        let hierarchy = MapTypeHierarchy::new();
        let cancellation = CancellationToken::new();

        assert!(matches!(
            hash_bounded(&mut store, &hierarchy, left, &mut QueryBudget::new(4), &cancellation),
            TypeFormIdentityOutcome::BudgetExceeded(_)
        ));
        assert!(matches!(
            equal_bounded(&mut store, &hierarchy, left, right, &mut QueryBudget::new(4), &cancellation),
            TypeFormIdentityOutcome::BudgetExceeded(_)
        ));
        assert!(matches!(
            equal_bounded(&mut store, &hierarchy, left, right, &mut QueryBudget::default(), &cancellation),
            TypeFormIdentityOutcome::Decided(false)
        ));

        cancellation.cancel();
        assert_eq!(
            hash_bounded(&mut store, &hierarchy, left, &mut QueryBudget::default(), &cancellation),
            TypeFormIdentityOutcome::Cancelled
        );
    }

    #[test]
    fn bounded_union_reduces_redundant_members_across_flattened_operands() {
        let mut store = TypeStore::new();
        let animal_decl = declaration("Animal");
        let dog_decl = declaration("Dog");
        let vehicle_decl = declaration("Vehicle");
        let animal = store.nominal(animal_decl.clone());
        let dog = store.nominal(dog_decl.clone());
        let vehicle = store.nominal(vehicle_decl);
        let mut hierarchy = MapTypeHierarchy::new();
        hierarchy.insert(dog_decl, animal_decl);

        let left = store.union(&[dog, vehicle]);
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let TypeFormIdentityOutcome::Decided(result) = union_bounded(&mut store, &hierarchy, left, animal, &mut budget, &cancellation) else {
            panic!("bounded union must decide closed nominal operands");
        };

        assert!(matches!(
            store.get(result),
            TypeData::Union(members)
                if members.len() == 2
                    && members.contains(&animal)
                    && members.contains(&vehicle)
                    && !members.contains(&dog)
        ));
    }

    #[test]
    fn bounded_intersection_reduces_redundant_members_across_flattened_operands() {
        let mut store = TypeStore::new();
        let animal_decl = declaration("Animal");
        let dog_decl = declaration("Dog");
        let vehicle_decl = declaration("Vehicle");
        let animal = store.nominal(animal_decl.clone());
        let dog = store.nominal(dog_decl.clone());
        let vehicle = store.nominal(vehicle_decl);
        let mut hierarchy = MapTypeHierarchy::new();
        hierarchy.insert(dog_decl, animal_decl);

        let left = store.intersection(&[animal, vehicle]);
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let TypeFormIdentityOutcome::Decided(result) = intersection_bounded(&mut store, &hierarchy, left, dog, &mut budget, &cancellation) else {
            panic!("bounded intersection must decide closed nominal operands");
        };

        assert!(matches!(
            store.get(result),
            TypeData::Intersection(members)
                if members.len() == 2
                    && members.contains(&dog)
                    && members.contains(&vehicle)
                    && !members.contains(&animal)
        ));
    }
}
