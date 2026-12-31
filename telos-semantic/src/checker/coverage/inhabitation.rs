//! Productive inhabitation for closed recursive coverage domains.

use crate::checker::context::CheckerControl;
use crate::declarations::DeclarationTypeTable;
use crate::enum_semantics::EnumSemanticTable;
use crate::types::evidence::UnknownReason;
use crate::types::id::TypeId;
use crate::types::outcome::BlockReason;
use crate::types::relation::TypeHierarchy;
use crate::types::rigid::RigidArena;
use crate::types::store::{TypeData, TypeStore};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::domain::{DomainDecomposition, decompose_domain};
use super::subject::CoverageSubject;
use super::usefulness::CoverageMetrics;

/// Result of asking whether a type has a finite inhabitant.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Inhabitation {
    Inhabited,
    Uninhabited,
    Unknown,
    Blocked(BlockReason),
}

#[derive(Clone, Debug, Default)]
struct DomainNode {
    constructors: Vec<Vec<TypeId>>,
    open: bool,
    uncertain_constructor: bool,
}

/// Computes the least productive fixed point of one closed coverage domain.
///
/// Recursive edges start uninhabited, so a cycle with no finite base path stays
/// uninhabited while a constructor with a finite payload path becomes inhabited.
/// All decomposition and fixed-point work remains query-local.
#[allow(clippy::too_many_arguments)]
pub(crate) fn check_inhabitation(
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    rigids: &mut RigidArena,
    enum_table: Option<&EnumSemanticTable>,
    data_table: Option<&crate::data_semantics::DataSemanticTable>,
    subject: &CoverageSubject,
    control: &CheckerControl,
    metrics: &mut CoverageMetrics,
) -> Inhabitation {
    check_inhabitation_impl(declarations, store, hierarchy, rigids, enum_table, data_table, subject, control, metrics, None)
}

/// Exact observation authority. Unlike coverage's conservative open-domain
/// policy, an unknown constructor cannot witness a value.
pub(crate) fn check_exact_inhabitation(
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    enum_table: Option<&EnumSemanticTable>,
    data_table: Option<&crate::data_semantics::DataSemanticTable>,
    ty: TypeId,
    control: &CheckerControl,
    observe: &dyn Fn(&crate::identity::DeclarationId, bool),
    observe_missing: Option<&dyn Fn(&crate::identity::DeclarationId)>,
) -> Inhabitation {
    check_inhabitation_impl(
        declarations,
        store,
        hierarchy,
        &mut RigidArena::new(),
        enum_table,
        data_table,
        &CoverageSubject::canonical(ty),
        control,
        &mut CoverageMetrics::default(),
        Some((observe, observe_missing)),
    )
}

#[allow(clippy::too_many_arguments)]
fn check_inhabitation_impl(
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    rigids: &mut RigidArena,
    enum_table: Option<&EnumSemanticTable>,
    data_table: Option<&crate::data_semantics::DataSemanticTable>,
    subject: &CoverageSubject,
    control: &CheckerControl,
    metrics: &mut CoverageMetrics,
    exact: Option<(&dyn Fn(&crate::identity::DeclarationId, bool), Option<&dyn Fn(&crate::identity::DeclarationId)>)>,
) -> Inhabitation {
    let mut nodes = BTreeSet::new();
    let mut pending = vec![subject.canonical];
    let mut domains = BTreeMap::<TypeId, DomainNode>::new();

    while let Some(ty) = pending.pop() {
        if control.is_cancelled() {
            return Inhabitation::Blocked(BlockReason::UnknownType(UnknownReason::InferenceCancelled));
        }
        if !nodes.insert(ty) {
            continue;
        }
        if let Err(report) = control.charge_step() {
            return Inhabitation::Blocked(BlockReason::BudgetExceeded(report));
        }
        let current = CoverageSubject::canonical(ty);
        metrics.constructor_decompositions += 1;
        if let Some((observe, observe_missing)) = exact {
            use crate::types::tuple_calculus::{Inhabitance, intrinsic_inhabitance};
            match intrinsic_inhabitance(store, ty) {
                Inhabitance::Inhabited => {
                    domains.insert(
                        ty,
                        DomainNode {
                            constructors: vec![vec![]],
                            ..Default::default()
                        },
                    );
                    continue;
                }
                Inhabitance::Empty => {
                    domains.insert(ty, DomainNode::default());
                    continue;
                }
                Inhabitance::Unresolved => {}
            }

            // Keep disjunctions explicit. Coverage's Open union fallback
            // discards known productive alternatives, which is unsuitable here.
            let direct = match store.get(ty) {
                TypeData::Union(members) => Some(members.iter().map(|t| vec![*t]).collect::<Vec<_>>()),
                TypeData::Record(row) => {
                    let row = store.record_row(*row);
                    if matches!(
                        row.tail,
                        crate::types::row::RecordRowTail::Closed | crate::types::row::RecordRowTail::Anonymous(_)
                    ) {
                        Some(vec![row.fields.iter().filter(|f| f.presence.is_required()).map(|f| f.ty).collect()])
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(constructors) = direct {
                for field in constructors.iter().flatten() {
                    if let Err(report) = control.charge_step() {
                        return Inhabitation::Blocked(BlockReason::BudgetExceeded(report));
                    }
                    pending.push(*field);
                }
                domains.insert(
                    ty,
                    DomainNode {
                        constructors,
                        ..Default::default()
                    },
                );
                continue;
            }
            if let Some(owner) = store.nominal_origin_declaration(ty) {
                let has_data = data_table.is_some_and(|t| t.data_info(owner).is_some());
                let has_enum = enum_table.is_some_and(|t| t.enum_info(owner).is_some());
                if has_data {
                    observe(owner, false);
                }
                if has_enum {
                    observe(owner, true);
                }
                if !has_data
                    && !has_enum
                    && let Some(observe_missing) = observe_missing
                {
                    observe_missing(owner);
                }
                // A branch proof may refine an abstract scrutinee, but that
                // is not an unconditional witness for its original type.
                let open = control.relation(|budget, cancellation| crate::static_value::membership::mentions_open_structure(store, ty, budget, cancellation));
                use crate::static_value::membership::StaticMembership;
                let open = match open {
                    Ok(open) => open,
                    Err(StaticMembership::Cancelled) => return Inhabitation::Blocked(BlockReason::UnknownType(UnknownReason::InferenceCancelled)),
                    Err(StaticMembership::BudgetExceeded(report)) => return Inhabitation::Blocked(BlockReason::BudgetExceeded(report)),
                    Err(_) => true,
                };
                let invalid_enum = enum_table.and_then(|t| t.enum_info(owner)).is_some_and(|info| {
                    info.static_data.is_some()
                        || info.variants.iter().any(|id| {
                            enum_table
                                .and_then(|t| t.variant_info(id))
                                .is_none_or(|v| v.fields.iter().any(|f| f.declared_type.canonical_type().is_none()))
                        })
                });
                let invalid_data = data_table
                    .and_then(|t| t.data_info(owner))
                    .is_some_and(|info| info.components.iter().any(|c| c.declared_type.canonical_type().is_none()));
                // The legacy coverage List shortcut is spelling-based.
                // Only the canonical owner may use it in exact proof mode.
                let dependent_exact = match store.get(ty) {
                    TypeData::ExactCase { variant, .. } => enum_table
                        .and_then(|t| t.variant_info(store.variant_identity(*variant)))
                        .is_some_and(|v| !v.case_environment.is_empty()),
                    _ => false,
                };
                if open
                    || invalid_enum
                    || invalid_data
                    || dependent_exact
                    || (owner.name.as_ref() == "List" && *owner != crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::List))
                {
                    domains.insert(
                        ty,
                        DomainNode {
                            open: true,
                            ..Default::default()
                        },
                    );
                    continue;
                }
            }
        }
        let domain = match decompose_domain(declarations, store, hierarchy, rigids, enum_table, data_table, &current, control) {
            DomainDecomposition::Blocked(reason) => return Inhabitation::Blocked(reason),
            DomainDecomposition::Empty => DomainNode::default(),
            DomainDecomposition::Open
            | DomainDecomposition::Int
            | DomainDecomposition::String
            | DomainDecomposition::Symbol
            | DomainDecomposition::OpenSelector
            | DomainDecomposition::ClosedSurface { .. } => DomainNode {
                constructors: Vec::new(),
                open: true,
                ..Default::default()
            },
            DomainDecomposition::Closed(cases) => {
                let mut node = DomainNode::default();
                for case in cases.iter() {
                    if exact.is_some()
                        && (case.fields.iter().any(CoverageSubject::contains_local_rigids) || case.case_instantiation.as_ref().is_some_and(|c| c.is_local()))
                    {
                        node.uncertain_constructor = true;
                        continue;
                    }
                    let fields = case.fields.iter().map(|field| field.canonical).collect::<Vec<_>>();
                    pending.extend(fields.iter().copied());
                    node.constructors.push(fields);
                }
                node
            }
            DomainDecomposition::Char => DomainNode {
                constructors: vec![Vec::new()],
                open: false,
                ..Default::default()
            },
            DomainDecomposition::ClosedWithChar(cases) => {
                let mut node = DomainNode {
                    constructors: vec![Vec::new()],
                    open: false,
                    ..Default::default()
                };
                for case in cases.iter() {
                    if exact.is_some()
                        && (case.fields.iter().any(CoverageSubject::contains_local_rigids) || case.case_instantiation.as_ref().is_some_and(|c| c.is_local()))
                    {
                        node.uncertain_constructor = true;
                        continue;
                    }
                    let fields = case.fields.iter().map(|field| field.canonical).collect::<Vec<_>>();
                    pending.extend(fields.iter().copied());
                    node.constructors.push(fields);
                }
                node
            }
        };
        domains.insert(ty, domain);
    }

    let mut states = nodes.iter().map(|ty| (*ty, Inhabitation::Uninhabited)).collect::<BTreeMap<_, _>>();
    let mut dependents = BTreeMap::<TypeId, Vec<TypeId>>::new();
    for (owner, domain) in &domains {
        for constructor in &domain.constructors {
            for field in constructor {
                let owners = dependents.entry(*field).or_default();
                if !owners.contains(owner) {
                    owners.push(*owner);
                }
            }
        }
    }

    // One worklist run is one fixed-point round. The old synchronous scan
    // spent one SCC charge per graph depth, so a finite recursive payload
    // chain could exhaust the round budget before reaching its base case.
    // State updates remain monotone (Uninhabited -> Unknown -> Inhabited), and
    // only affected constructors are revisited, preserving the least
    // productive fixed point while charging each unique domain decomposition
    // as one normal checker step.
    if control.is_cancelled() {
        return Inhabitation::Blocked(BlockReason::UnknownType(UnknownReason::InferenceCancelled));
    }
    if let Err(report) = control.charge_scc_iteration() {
        return Inhabitation::Blocked(BlockReason::BudgetExceeded(report));
    }
    metrics.inhabitation_iterations += 1;

    let mut queue = nodes.iter().copied().collect::<VecDeque<_>>();
    let mut queued = nodes.clone();
    while let Some(ty) = queue.pop_front() {
        queued.remove(&ty);
        if control.is_cancelled() {
            return Inhabitation::Blocked(BlockReason::UnknownType(UnknownReason::InferenceCancelled));
        }
        if exact.is_some() {
            if let Err(report) = control.charge_step() {
                return Inhabitation::Blocked(BlockReason::BudgetExceeded(report));
            }
        }
        let Some(domain) = domains.get(&ty) else {
            continue;
        };
        let state = if domain.open {
            if exact.is_some() {
                match crate::types::tuple_calculus::intrinsic_inhabitance(store, ty) {
                    crate::types::tuple_calculus::Inhabitance::Inhabited => Inhabitation::Inhabited,
                    crate::types::tuple_calculus::Inhabitance::Empty => Inhabitation::Uninhabited,
                    crate::types::tuple_calculus::Inhabitance::Unresolved => Inhabitation::Unknown,
                }
            } else {
                terminal_inhabitation(store, ty)
            }
        } else {
            let mut saw_unknown = domain.uncertain_constructor;
            let mut productive = false;
            for constructor in &domain.constructors {
                let mut constructor_unknown = false;
                let mut constructor_productive = true;
                for field in constructor {
                    if exact.is_some() {
                        if let Err(report) = control.charge_step() {
                            return Inhabitation::Blocked(BlockReason::BudgetExceeded(report));
                        }
                    }
                    match states.get(field).unwrap_or(&Inhabitation::Unknown) {
                        Inhabitation::Inhabited => {}
                        Inhabitation::Unknown => constructor_unknown = true,
                        Inhabitation::Uninhabited => constructor_productive = false,
                        Inhabitation::Blocked(reason) => return Inhabitation::Blocked(reason.clone()),
                    }
                }
                if constructor_productive && !constructor_unknown {
                    productive = true;
                    break;
                }
                saw_unknown |= constructor_unknown && (exact.is_none() || constructor_productive);
            }
            if productive {
                Inhabitation::Inhabited
            } else if saw_unknown {
                Inhabitation::Unknown
            } else {
                Inhabitation::Uninhabited
            }
        };
        if states.get(&ty) != Some(&state) {
            states.insert(ty, state);
            if let Some(parents) = dependents.get(&ty) {
                for parent in parents {
                    if queued.insert(*parent) {
                        queue.push_back(*parent);
                    }
                }
            }
        }
    }

    states.get(&subject.canonical).cloned().unwrap_or(Inhabitation::Unknown)
}

fn terminal_inhabitation(store: &TypeStore, ty: TypeId) -> Inhabitation {
    match store.get(ty) {
        TypeData::Never => Inhabitation::Uninhabited,
        TypeData::Lambda(_) | TypeData::Family(_) | TypeData::SelfType(_) => Inhabitation::Unknown,
        _ => Inhabitation::Inhabited,
    }
}
