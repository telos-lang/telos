use crate::access::{AccessContext, is_member_accessible};
use crate::checker::analysis::{AnalysisStatus, ExpressionAnalysis, ExpressionAnalysisIndex, SemanticDependency};
use crate::checker::binding::{BindingContract, BindingContractOrigin, BindingDeclarationResult, BindingSeed, BindingWriteResult, reconcile_binding_relation};
use crate::checker::flow::FlowState;
use crate::checker::incident::{
    BindingContractSummary, InternalFailurePolicy, InternalSemanticIncident, InternalSemanticIncidentDetails, InternalSemanticIncidentKind,
};
use crate::core_surface::CoreDeclarationIds;
use crate::db::budget::{BudgetReport, CancellationToken, QueryBudget};
use crate::db::key::QueryKey;
use crate::declarations::{DeclarationTypeInfo, DeclarationTypeTable};
use crate::diagnostic::SemanticDiagnostic;
use crate::dispatch::{DispatchResult, ResolvedDispatch, ResolvedDispatchResult, SurfaceDispatchResolver};
use crate::identity::{
    AnalysisIncidentId, BindingId, BodyId, CallableId, DeclarationId, DiagnosticCauseId, DispatchSide, ExpressionId, LocalExpressionId, ModuleId,
};
use crate::signature::FieldSignatureTable;
use crate::surface::DeclarationSurface;
use crate::types::TypeView;
use crate::types::annotation::{ModuleRouteResolution, TypeFormResolution, TypeFormationSite, TypeLevelBinding, TypeResolver};
use crate::types::denotation::{SemanticDenotation, ValueSemanticFact};
use crate::types::evidence::{ContractAssumptionEligibility, EvidenceOrigin, TypeKnowledge, UnknownReason};
use crate::types::id::TypeId;
use crate::types::native::register_native_surfaces;
use crate::types::outcome::{DynamicBoundaryObligation, RelationOutcome};
use crate::types::relation::{TypeHierarchy, check_assignability_bounded, check_knowledge_against_type_bounded};
use crate::types::rigid::{LocalConstraint, LocalType, RigidArena};
use crate::types::specialization::SpecializationControl;
use crate::types::specialization::{
    ReceiverSpecialization, ReceiverSpecializationFailure, project_direct_supertype, projected_owner_environment, specialize_receiver_to_owner,
};
use crate::types::store::{TypeData, TypeStore};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use telos_common::modifier::Visibility;
use telos_common::range::SourceRange;
use telos_common::selector::Selector;
use telos_native_surface::NATIVE_SURFACES;

/// Branch proof assumptions stay diagnostic-only until D7 validates every
/// dependency at expression, binding, join, return, closure, and loop
/// publication boundaries. Do not flip this gate independently of that work.
const CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED: bool = true;

/// Retain first-occurrence order while resolving each distinct native owner once.
fn native_core_available(resolver: &dyn TypeResolver, declarations: &DeclarationTypeTable, module: &ModuleId) -> bool {
    static OWNERS: std::sync::OnceLock<Vec<telos_native_meta::UniverseKey>> = std::sync::OnceLock::new();
    OWNERS
        .get_or_init(|| {
            let mut owners = Vec::new();
            for record in NATIVE_SURFACES.iter() {
                if !owners.contains(&record.owner()) {
                    owners.push(record.owner());
                }
            }
            owners
        })
        .iter()
        .all(|&key| {
            let owner = resolver
                .resolve_type_name(module, key.name(), &[])
                .unwrap_or_else(|| crate::core_surface::universe_declaration(key));
            declarations.form(&owner).is_some()
        })
}

#[derive(Debug)]
struct NativeDispatchSnapshot {
    dispatch: SurfaceDispatchResolver,
    // Replay native binder registrations in catalog order, preserving the
    // current owner/index mapping and source attachments of the old constructor.
    binders: Vec<(crate::types::id::TypeParameterId, crate::types::parameter::TypeParameterData)>,
    store_id: crate::types::id::TypeStoreId,
    types: usize,
    kinds: usize,
    parameters: usize,
}

/// Session-owned reusable native dispatch cache. Cleared whenever any
/// Universe/native module changes or the session has no prior snapshot; each
/// lookup still validates store ID, monotonic counts, and binder IDs.
#[derive(Debug, Default)]
pub(crate) struct NativeDispatchCache {
    complete: Option<NativeDispatchSnapshot>,
    incomplete: Option<NativeDispatchSnapshot>,
}

impl NativeDispatchCache {
    pub(crate) fn clear(&mut self) {
        self.complete = None;
        self.incomplete = None;
    }
}

/// One compatible semantic phase of a single candidate workspace update. The declaration
/// table is borrowed immutably and only the caller's one append-only working
/// store is used.
pub(crate) struct NativeCheckingContextCache<'d> {
    declarations: &'d DeclarationTypeTable,
    complete: Option<NativeDispatchSnapshot>,
    incomplete: Option<NativeDispatchSnapshot>,
    shared_dispatch: Option<&'d mut NativeDispatchCache>,
    // The exact linked name resolver is borrowed for this phase. Its static
    // definition table is the only mutable input of unqualified type-name
    // lookup; a changed immutable table invalidates every availability receipt.
    name_resolver: Option<&'d crate::resolver::LinkedTypeResolver>,
    availability_definitions: Option<Arc<crate::static_definition::StaticDefinitionTable>>,
    availability: HashMap<ModuleId, bool>,
    enabled: bool,
    #[cfg(feature = "perf-observability")]
    origin: &'static str,
}

impl<'d> NativeCheckingContextCache<'d> {
    pub(crate) fn new(declarations: &'d DeclarationTypeTable) -> Self {
        Self {
            declarations,
            complete: None,
            incomplete: None,
            shared_dispatch: None,
            name_resolver: None,
            availability_definitions: None,
            availability: HashMap::new(),
            enabled: true,
            #[cfg(feature = "perf-observability")]
            origin: "signature",
        }
    }

    pub(crate) fn with_shared_dispatch(mut self, shared: &'d mut NativeDispatchCache) -> Self {
        self.shared_dispatch = Some(shared);
        self
    }

    pub(crate) fn with_linked_resolver(declarations: &'d DeclarationTypeTable, resolver: &'d crate::resolver::LinkedTypeResolver) -> Self {
        Self {
            name_resolver: Some(resolver),
            ..Self::new(declarations)
        }
    }

    /// Phase-local reuse with a fresh-constructor control for matched debug
    /// measurements. The control is only available in observability builds.
    pub(crate) fn for_semantic_phase(declarations: &'d DeclarationTypeTable, resolver: &'d crate::resolver::LinkedTypeResolver, _origin: &'static str) -> Self {
        let cache = Self::with_linked_resolver(declarations, resolver);
        #[cfg(feature = "perf-observability")]
        let cache = Self {
            enabled: std::env::var_os("TELOS_PERF_FRESH_NATIVE_DISPATCH").is_none(),
            origin: _origin,
            ..cache
        };
        cache
    }

    fn native_availability(&mut self, resolver: &dyn TypeResolver, module: &ModuleId) -> (bool, bool) {
        let Some(linked) = self.name_resolver else {
            return (native_core_available(resolver, self.declarations, module), false);
        };
        // Only the explicitly borrowed linked resolver can mint receipts.
        // Projected Record-key resolvers delegate name lookup to this parent;
        // their callers supply that parent, never an arbitrary overlay.
        // The same concrete resolver can acquire distinct trait-object vtable
        // addresses in different codegen units. Compare the borrowed data
        // address, not vtable identity; both live borrows belong to this phase.
        if !std::ptr::addr_eq(linked as &dyn TypeResolver, resolver) {
            return (native_core_available(resolver, self.declarations, module), false);
        }
        let Some(definitions) = linked.static_definitions_table() else {
            self.availability.clear();
            self.availability_definitions = None;
            return (native_core_available(resolver, self.declarations, module), false);
        };
        if self
            .availability_definitions
            .as_ref()
            .is_none_or(|previous| !Arc::ptr_eq(previous, &definitions))
        {
            self.availability.clear();
            self.availability_definitions = Some(definitions);
        }
        if let Some(&complete) = self.availability.get(module) {
            return (complete, true);
        }
        let complete = native_core_available(resolver, self.declarations, module);
        self.availability.insert(module.clone(), complete);
        (complete, false)
    }

    fn dispatch(&mut self, store: &mut TypeStore, resolver: &dyn TypeResolver, module: &ModuleId) -> &SurfaceDispatchResolver {
        #[cfg(feature = "perf-observability")]
        let perf = telos_observability::PerfContext::current_thread();
        #[cfg(feature = "perf-observability")]
        let availability = perf
            .collects_details()
            .then(|| perf.span(telos_observability::PerfPhase::CheckerNativeAvailability));
        let (complete, _availability_hit) = self.native_availability(resolver, module);
        #[cfg(feature = "perf-observability")]
        if let Some(mut span) = availability {
            span.tag("origin", self.origin.to_string());
            span.tag("hit", _availability_hit.to_string());
            span.finish(telos_observability::PerfOutcome::Success);
        }
        let entry = if let Some(shared) = self.shared_dispatch.as_deref_mut() {
            if complete { &mut shared.complete } else { &mut shared.incomplete }
        } else if complete {
            &mut self.complete
        } else {
            &mut self.incomplete
        };
        #[cfg(feature = "perf-observability")]
        let reuse = perf
            .collects_details()
            .then(|| perf.span(telos_observability::PerfPhase::CheckerNativeDispatchReuse));
        let reusable = entry.as_ref().is_some_and(|cached| {
            // The scoped caller guarantees the canonical store prefix. These
            // additional checks reject resets/truncation and binder ID drift.
            cached.store_id == store.id()
                && cached.types <= store.type_count()
                && cached.kinds <= store.kind_count()
                && cached.parameters <= store.parameter_count()
                && cached.binders.iter().all(|(id, data)| store.intern_type_parameter(data.clone()) == *id)
        });
        #[cfg(feature = "perf-observability")]
        if let Some(mut span) = reuse {
            span.tag("origin", self.origin.to_string());
            span.tag("complete", complete.to_string());
            span.tag("hit", reusable.to_string());
            span.finish(telos_observability::PerfOutcome::Success);
        }
        if !reusable {
            #[cfg(feature = "perf-observability")]
            let span = perf
                .collects_details()
                .then(|| perf.span(telos_observability::PerfPhase::CheckerNativeDispatch));
            let mut dispatch = SurfaceDispatchResolver::new();
            let mut binders = Vec::new();
            if complete {
                let report = register_native_surfaces(store, self.declarations, resolver, module, &mut dispatch)
                    .expect("canonical native surface must import during checking");
                for (_, signature) in &report.callable_signatures {
                    if let Some(generics) = &signature.generics {
                        for &id in &generics.parameters {
                            let mut data = store.type_parameter(id).clone();
                            data.source = None;
                            binders.push((id, data));
                        }
                    }
                }
            }
            ensure_core_object_type_tests(store, self.declarations, &mut dispatch);
            *entry = Some(NativeDispatchSnapshot {
                dispatch,
                binders,
                store_id: store.id(),
                types: store.type_count(),
                kinds: store.kind_count(),
                parameters: store.parameter_count(),
            });
            #[cfg(feature = "perf-observability")]
            if let Some(mut span) = span {
                span.tag("origin", self.origin.to_string());
                span.tag("complete", complete.to_string());
                span.finish(telos_observability::PerfOutcome::Success);
            }
        }
        &entry.as_ref().expect("native dispatch initialized").dispatch
    }
}

/// Storage abstraction for dispatch resolver avoiding per-callable cloning.
///
/// Borrowed workspace dispatch remains read-only until a checker operation needs
/// to register a local/nested declaration. At that point [`Self::make_mut`]
/// lazily detaches by cloning once, preserving the no-clone fast path for normal
/// callable analysis.
pub enum DispatchAccess<'a> {
    /// Context owns its dispatch table and may mutate it directly.
    Owned(SurfaceDispatchResolver),
    /// Context borrows the immutable workspace dispatch table.
    Borrowed(&'a SurfaceDispatchResolver),
}

impl<'a> DispatchAccess<'a> {
    /// Returns the current dispatch resolver for read-only queries.
    pub fn get(&self) -> &SurfaceDispatchResolver {
        match self {
            Self::Owned(d) => d,
            Self::Borrowed(d) => d,
        }
    }

    /// Returns a mutable resolver, lazily detaching a borrowed resolver on first mutation.
    pub fn make_mut(&mut self) -> &mut SurfaceDispatchResolver {
        let detached = match self {
            Self::Borrowed(dispatch) => Some((**dispatch).clone()),
            Self::Owned(_) => None,
        };
        if let Some(detached) = detached {
            *self = Self::Owned(detached);
        }
        match self {
            Self::Owned(dispatch) => dispatch,
            Self::Borrowed(_) => unreachable!("borrowed dispatch was detached above"),
        }
    }
}

impl<'a> std::ops::Deref for DispatchAccess<'a> {
    type Target = SurfaceDispatchResolver;

    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

/// Consumed semantic subjects, independently of captured fingerprints.
type SharedSemanticDependencies = Rc<RefCell<BTreeSet<SemanticDependency>>>;
/// First captured fingerprint per key, shared by the owning checker and wrappers.
/// Unlike DependencyRecorder, this cannot represent conflicting repeated reads.
type SharedSemanticObservations = Rc<RefCell<BTreeMap<QueryKey, crate::db::ProductFingerprint>>>;

/// Exact evidence of a single tracked relation invocation. Subjects without
/// captured observations remain unresolved/deferred; replay must not read a
/// newer fingerprint for them or manufacture an absence product.
#[derive(Clone, Debug)]
pub(crate) struct RelationDependencyEvidence {
    subjects: Box<[SemanticDependency]>,
    observations: Box<[crate::db::SemanticObservation]>,
}

impl RelationDependencyEvidence {
    fn capture(dependencies: &SharedSemanticDependencies, observations: &SharedSemanticObservations) -> Self {
        Self {
            subjects: dependencies.borrow().iter().cloned().collect::<Vec<_>>().into_boxed_slice(),
            observations: observations
                .borrow()
                .iter()
                .map(|(dependency, observed_fingerprint)| crate::db::SemanticObservation {
                    dependency: dependency.clone(),
                    observed_fingerprint: *observed_fingerprint,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    }
}

/// Conflicting evidence cannot be represented by the first-capture map. Keep
/// the first conflict separately and block publication of the owning attempt.
#[derive(Clone, Debug, Eq, PartialEq)]
struct RelationObservationConflict {
    dependency: QueryKey,
    first: crate::db::ProductFingerprint,
    conflicting: crate::db::ProductFingerprint,
}

type SharedRelationObservationConflict = Rc<RefCell<Option<RelationObservationConflict>>>;

// Validate the whole batch before extending the enclosing observation map.
// All inputs originate from a normalized map or its cached exact projection.
fn merge_relation_observations<'k>(
    enclosing: &mut BTreeMap<QueryKey, crate::db::ProductFingerprint>,
    incoming: impl Iterator<Item = (&'k QueryKey, crate::db::ProductFingerprint)> + Clone,
) -> Option<RelationObservationConflict> {
    for (key, fingerprint) in incoming.clone() {
        if let Some(&first) = enclosing.get(key)
            && first != fingerprint
        {
            return Some(RelationObservationConflict {
                dependency: key.clone(),
                first,
                conflicting: fingerprint,
            });
        }
    }
    for (key, fingerprint) in incoming {
        enclosing.entry(key.clone()).or_insert(fingerprint);
    }
    None
}
/// Selected owner queries that require materialization before a valid attempt.
type SharedSemanticQueryDemands = Rc<RefCell<BTreeSet<QueryKey>>>;

/// Query-local facts for one actual argument analyzed during a generic call.
/// These retain the exact argument/formal association long enough to decide
/// whether a native case-call transfer can be published. They are discarded
/// after the call and never enter imported or portable analysis products.
#[derive(Clone, Debug)]
pub(crate) struct CheckedCaseCallArgumentFact {
    pub binding: crate::checker::analysis::CheckedCaseCallArgumentBinding,
    pub knowledge: TypeKnowledge,
    pub local_type: Option<LocalType>,
    pub status: AnalysisStatus,
    pub causal_invalidity: crate::checker::causal::CausalInvalidity,
    pub binding_read: Option<BindingId>,
}

/// Stable semantic identity for an idempotent finite static-iteration grant.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct FiniteGrantKey {
    pub callable: Option<CallableId>,
    pub source_expression: ExpressionId,
    pub static_iteration_path: Vec<crate::checker::static_iteration::StaticIterationPathStep>,
}

/// Failure returned when certifying or committing a finite static-iteration grant.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum FiniteGrantError {
    Cancelled,
    BudgetExceeded(BudgetReport),
    ExtentMismatch { recorded_steps: u64, requested_steps: u64 },
}

/// Shared control for one callable/query semantic analysis.
///
/// Relation checks and statement transfer consume the same budget and
/// cancellation token. This prevents nested relation calls from silently
/// resetting query limits or escaping cancellation.
#[derive(Clone)]
pub struct CheckerControl {
    pub(crate) budget: Rc<RefCell<QueryBudget>>,
    pub(crate) cancellation: CancellationToken,
    pub(crate) finite_grants: Rc<RefCell<BTreeMap<FiniteGrantKey, u64>>>,
    /// Shared by control clones. Extras replay exact captured observations
    /// and dependency subjects, without acquiring new fingerprints.
    /// Architecture: `docs/spec/arch/semantic/foundations/relation-outcomes.md`.
    pub(crate) relation_cache: Rc<RefCell<crate::types::relation::ScopedRelationCache<RelationDependencyEvidence>>>,
    pub(crate) probe_helpers: Rc<RefCell<crate::checker::probe_helpers::ProbeHelperCaches>>,
    pub(crate) projection_proof_memo: Rc<RefCell<crate::types::projection::ProjectionProofMemo>>,
}

impl SpecializationControl for CheckerControl {
    fn charge_step(&self) -> Result<(), crate::types::outcome::BudgetReport> {
        Self::charge_step(self)
    }

    fn is_cancelled(&self) -> bool {
        Self::is_cancelled(self)
    }
}

impl Default for CheckerControl {
    fn default() -> Self {
        Self::new(QueryBudget::default(), &CancellationToken::new())
    }
}

impl CheckerControl {
    pub fn new(budget: QueryBudget, cancellation: &CancellationToken) -> Self {
        Self {
            budget: Rc::new(RefCell::new(budget)),
            cancellation: cancellation.clone(),
            finite_grants: Rc::new(RefCell::new(BTreeMap::new())),
            relation_cache: Rc::new(RefCell::new(crate::types::relation::ScopedRelationCache::default())),
            probe_helpers: Rc::new(RefCell::new(crate::checker::probe_helpers::ProbeHelperCaches::default())),
            projection_proof_memo: Rc::new(RefCell::new(Default::default())),
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    pub fn charge_step(&self) -> Result<(), BudgetReport> {
        self.budget.borrow_mut().charge_step()
    }

    /// Starts a new fixed-point round so the iteration cap applies per fixed point.
    pub fn begin_scc_round(&self) {
        self.budget.borrow_mut().begin_scc_round();
    }

    /// Grants extra steps for a finite extent that is about to be unrolled.
    pub fn grant_steps(&self, steps: u64) {
        self.budget.borrow_mut().grant_steps(steps);
    }

    /// Idempotently grants finite-iteration steps once per semantic iteration
    /// instance (`key`), failing closed on cancellation, arithmetic overflow,
    /// or conflicting extent without mutating the grant ledger or budget.
    pub(crate) fn grant_finite_iteration_steps(&self, key: FiniteGrantKey, item_count: usize, steps_per_item: u64) -> Result<bool, FiniteGrantError> {
        if self.is_cancelled() {
            return Err(FiniteGrantError::Cancelled);
        }
        let steps = u64::try_from(item_count)
            .ok()
            .and_then(|count| count.checked_mul(steps_per_item))
            .ok_or_else(|| {
                let b = self.budget.borrow();
                FiniteGrantError::BudgetExceeded(BudgetReport::new(crate::types::outcome::BudgetKind::Steps, b.max_steps, b.steps_taken))
            })?;
        let mut grants = self.finite_grants.borrow_mut();
        if let Some(&recorded_steps) = grants.get(&key) {
            return if recorded_steps == steps {
                Ok(false)
            } else {
                Err(FiniteGrantError::ExtentMismatch {
                    recorded_steps,
                    requested_steps: steps,
                })
            };
        }
        self.budget.borrow_mut().checked_grant_steps(steps).map_err(FiniteGrantError::BudgetExceeded)?;
        grants.insert(key, steps);
        Ok(true)
    }

    /// Charges one shared fixed-point iteration against query policy.
    pub fn charge_scc_iteration(&self) -> Result<(), BudgetReport> {
        self.budget.borrow_mut().charge_scc_iteration()
    }

    pub fn relation<R>(&self, f: impl FnOnce(&mut QueryBudget, &CancellationToken) -> R) -> R {
        let mut budget = self.budget.borrow_mut();
        f(&mut budget, &self.cancellation)
    }
}

#[cfg(test)]
mod checker_control_grant_tests {
    use super::{CheckerControl, FiniteGrantKey};
    use crate::checker::static_iteration::StaticIterationPathStep;
    use crate::identity::{BodyId, ExpressionId, LocalExpressionId};
    use crate::types::outcome::{CancellationToken, QueryBudget};

    #[test]
    fn finite_grant_is_idempotent_per_instance_and_fails_closed_on_overflow() {
        let control = CheckerControl::new(QueryBudget::new(100), &CancellationToken::new());
        let expr1 = ExpressionId {
            owner: BodyId(0),
            local: LocalExpressionId(1),
        };
        let expr2 = ExpressionId {
            owner: BodyId(0),
            local: LocalExpressionId(2),
        };
        let key_a = FiniteGrantKey {
            callable: None,
            source_expression: expr1,
            static_iteration_path: vec![StaticIterationPathStep {
                source_expression: expr1,
                item_index: 0,
            }],
        };
        let key_b = FiniteGrantKey {
            callable: None,
            source_expression: expr1,
            static_iteration_path: vec![StaticIterationPathStep {
                source_expression: expr1,
                item_index: 1,
            }],
        };

        assert_eq!(control.grant_finite_iteration_steps(key_a.clone(), 2, 128), Ok(true));
        assert_eq!(control.budget.borrow().max_steps, 356);
        // Repeated probe for the same instance is a no-op.
        assert_eq!(control.grant_finite_iteration_steps(key_a, 2, 128), Ok(false));
        assert_eq!(control.budget.borrow().max_steps, 356);
        // Distinct nested instance receives its own single grant.
        assert_eq!(control.grant_finite_iteration_steps(key_b, 1, 128), Ok(true));
        assert_eq!(control.budget.borrow().max_steps, 484);

        // Overflow fails closed instead of saturating.
        let overflow_key = FiniteGrantKey {
            callable: None,
            source_expression: expr2,
            static_iteration_path: Vec::new(),
        };
        assert!(control.grant_finite_iteration_steps(overflow_key, usize::MAX, 128).is_err());
    }

    #[test]
    fn failed_grant_leaves_ledger_and_budget_unchanged_and_rejects_mismatched_extent() {
        use super::FiniteGrantError;
        use crate::types::outcome::BudgetKind;

        let initial_max = u64::MAX - 10;
        let control = CheckerControl::new(QueryBudget::new(initial_max), &CancellationToken::new());
        let expr1 = ExpressionId {
            owner: BodyId(0),
            local: LocalExpressionId(1),
        };
        let key_overflow = FiniteGrantKey {
            callable: None,
            source_expression: expr1,
            static_iteration_path: Vec::new(),
        };

        // Quota overflow fails closed with exact (limit, used) and leaves ledger + budget untouched.
        let err = control.grant_finite_iteration_steps(key_overflow.clone(), 1, 128).unwrap_err();
        match err {
            FiniteGrantError::BudgetExceeded(report) => {
                assert_eq!(report.kind, BudgetKind::Steps);
                assert_eq!(report.limit, initial_max);
                assert_eq!(report.used, 0);
            }
            other => panic!("expected BudgetExceeded, got {other:?}"),
        }
        assert!(control.finite_grants.borrow().is_empty());
        assert_eq!(control.budget.borrow().max_steps, initial_max);

        // Retrying the same key must still fail rather than returning Ok(false).
        assert!(matches!(
            control.grant_finite_iteration_steps(key_overflow.clone(), 1, 128),
            Err(FiniteGrantError::BudgetExceeded(_))
        ));

        // Same key with different extent fails closed without mutating budget or ledger.
        let control2 = CheckerControl::new(QueryBudget::new(100), &CancellationToken::new());
        assert_eq!(control2.grant_finite_iteration_steps(key_overflow.clone(), 2, 128), Ok(true));
        assert_eq!(
            control2.grant_finite_iteration_steps(key_overflow.clone(), 3, 128),
            Err(FiniteGrantError::ExtentMismatch {
                recorded_steps: 256,
                requested_steps: 384,
            })
        );
        assert_eq!(control2.budget.borrow().max_steps, 356);

        // Cancellation before grant fails closed without mutating ledger or budget.
        let token = CancellationToken::new();
        token.cancel();
        let cancelled_control = CheckerControl::new(QueryBudget::new(100), &token);
        assert_eq!(
            cancelled_control.grant_finite_iteration_steps(key_overflow, 1, 128),
            Err(FiniteGrantError::Cancelled)
        );
        assert!(cancelled_control.finite_grants.borrow().is_empty());
        assert_eq!(cancelled_control.budget.borrow().max_steps, 100);
    }
}

#[derive(Clone, Default)]
pub(crate) struct LoopFlowFrame {
    pub continues: Vec<FlowState>,
    pub breaks: Vec<FlowState>,
}

/// Every module identity participates in dependency tracking. Bootstrap
/// declarations are filtered separately by [`is_bootstrap_declaration`]; a
/// legacy-looking module path must not silently become a dependency-free
/// sentinel.
fn is_query_owned_module(module: &ModuleId) -> bool {
    let _ = module;
    true
}

/// Returns whether declaration is the aggregate Universe-root bootstrap input.
///
/// Canonical built-in declarations owned by concrete Universe source modules
/// remain ordinary semantic identities and must retain their fine-grained
/// dependency edges. Only the aggregate root is bootstrap-owned here.
fn is_bootstrap_declaration(declaration: &DeclarationId) -> bool {
    declaration.module == ModuleId::universe_root() || crate::checker::proof_predicate::is_proof_predicate_declaration(declaration).is_some()
}

/// The compiler-owned `Object.is` type-test facade (TDR-0103 §1) is not a
/// runtime selector. It may be consumed during body checking, but it must not
/// create a dependency on a query product, because it has no runtime owner.
fn is_builtin_type_test_callable(callable: &CallableId) -> bool {
    callable.side == DispatchSide::Instance
        && (callable.declaration_owner() == &crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any)
            || callable.declaration_owner() == &crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Object))
        && matches!(&callable.selector.base, telos_common::selector::SelectorBase::Named(name) if name.as_str() == "is")
        && matches!(callable.selector.kind, telos_common::selector::SelectorKind::Method)
        && callable.selector.slots.len() == 1
}

fn record_query_dependency(dependencies: &SharedSemanticDependencies, dependency: SemanticDependency) {
    dependencies.borrow_mut().insert(dependency);
}

/// Captures the first available fingerprint, preferring the conformance view
/// for dispatch heads and buckets. Missing evidence leaves the key uncaptured;
/// it does not prove a negative semantic fact.
fn observe_semantic_dependency(
    observations: &SharedSemanticObservations,
    observation_db: Option<&crate::db::SemanticDb>,
    conformance_semantics: Option<&crate::trait_dispatch::ConformanceSemanticView<'_>>,
    dependency: &SemanticDependency,
) {
    let key = crate::db::query::semantic_dependency_query_key(dependency);
    if observations.borrow().contains_key(&key) {
        return;
    }
    let fingerprint = match dependency {
        SemanticDependency::ConformanceDispatch(impl_id) => conformance_semantics
            .and_then(|view| view.fingerprint_for(impl_id))
            .or_else(|| observation_db.and_then(|db| db.dependency_fingerprint(&key))),
        SemanticDependency::TraitDispatchBucket(bucket) => conformance_semantics
            .map(|view| view.bucket_fingerprint(bucket))
            .or_else(|| observation_db.and_then(|db| db.dependency_fingerprint(&key))),
        _ => observation_db.and_then(|db| db.observe_dependency(&key).ok().map(|obs| obs.observed_fingerprint)),
    };
    if let Some(fp) = fingerprint {
        observations.borrow_mut().entry(key).or_insert(fp);
    }
}

/// Records the subject even if no exact fingerprint can be captured yet.
/// The provider must disposition uncaptured dependencies before publication.
fn record_observed_query_dependency(
    dependencies: &SharedSemanticDependencies,
    observations: &SharedSemanticObservations,
    observation_db: Option<&crate::db::SemanticDb>,
    conformance_semantics: Option<&crate::trait_dispatch::ConformanceSemanticView<'_>>,
    dependency: SemanticDependency,
) {
    observe_semantic_dependency(observations, observation_db, conformance_semantics, &dependency);
    record_query_dependency(dependencies, dependency);
}

fn is_synthetic_module_declaration(declaration: &DeclarationId) -> bool {
    matches!(declaration.name.as_ref(), crate::identity::MODULE_BEHAVIOR_DECLARATION_NAME | "<main>")
}

fn record_declaration_surface_dependency(
    dependencies: &SharedSemanticDependencies,
    observations: &SharedSemanticObservations,
    observation_db: Option<&crate::db::SemanticDb>,
    declaration: &DeclarationId,
) {
    if is_query_owned_module(&declaration.module) && !is_bootstrap_declaration(declaration) && !is_synthetic_module_declaration(declaration) {
        record_observed_query_dependency(
            dependencies,
            observations,
            observation_db,
            None,
            SemanticDependency::DeclarationSurface(declaration.clone()),
        );
    }
}

fn record_declaration_shell_dependency(
    dependencies: &SharedSemanticDependencies,
    observations: &SharedSemanticObservations,
    observation_db: Option<&crate::db::SemanticDb>,
    declaration: &DeclarationId,
) {
    if is_query_owned_module(&declaration.module) && !is_bootstrap_declaration(declaration) && !is_synthetic_module_declaration(declaration) {
        record_observed_query_dependency(
            dependencies,
            observations,
            observation_db,
            None,
            SemanticDependency::DeclarationShell(declaration.clone()),
        );
    }
}

fn record_hierarchy_dependency(
    dependencies: &SharedSemanticDependencies,
    observations: &SharedSemanticObservations,
    observation_db: Option<&crate::db::SemanticDb>,
    declaration: &DeclarationId,
) {
    if is_query_owned_module(&declaration.module) && !is_bootstrap_declaration(declaration) && !is_synthetic_module_declaration(declaration) {
        record_observed_query_dependency(
            dependencies,
            observations,
            observation_db,
            None,
            SemanticDependency::HierarchyEdge(declaration.clone()),
        );
    }
}

/// Type resolver wrapper that records declaration and linked-interface reads during body checking.
///
/// Tracks exact owning facts, including unsuccessful name and route lookups.
/// Dependency names, captured fingerprints and demands are separate shared
/// collections. The wrapper can record names without an attached database.
///
/// Architecture: `docs/spec/arch/semantic/queries/dependency-observation.md`.
#[derive(Clone)]
pub struct TrackingTypeResolver<'a> {
    inner: &'a dyn TypeResolver,
    dependencies: SharedSemanticDependencies,
    observations: SharedSemanticObservations,
    observation_db: Option<&'a crate::db::SemanticDb>,
    conformance_semantics: Option<&'a crate::trait_dispatch::ConformanceSemanticView<'a>>,
    query_demands: SharedSemanticQueryDemands,
    deferred_static_definitions: Rc<RefCell<BTreeSet<DeclarationId>>>,
}

impl<'a> TrackingTypeResolver<'a> {
    fn new(inner: &'a dyn TypeResolver, dependencies: SharedSemanticDependencies) -> Self {
        Self {
            inner,
            dependencies,
            observations: Rc::new(RefCell::new(BTreeMap::new())),
            observation_db: None,
            conformance_semantics: None,
            query_demands: Rc::new(RefCell::new(BTreeSet::new())),
            deferred_static_definitions: Rc::new(RefCell::new(BTreeSet::new())),
        }
    }

    fn with_observations(mut self, observations: SharedSemanticObservations) -> Self {
        self.observations = observations;
        self
    }

    fn with_inner<'b>(&'b self, inner: &'b dyn TypeResolver) -> TrackingTypeResolver<'b> {
        TrackingTypeResolver {
            inner,
            dependencies: self.dependencies.clone(),
            observations: self.observations.clone(),
            observation_db: self.observation_db,
            conformance_semantics: self.conformance_semantics,
            query_demands: self.query_demands.clone(),
            deferred_static_definitions: self.deferred_static_definitions.clone(),
        }
    }

    fn record(&self, dependency: SemanticDependency) {
        record_observed_query_dependency(
            &self.dependencies,
            &self.observations,
            self.observation_db,
            self.conformance_semantics,
            dependency,
        );
    }

    /// Marks known alias owners whose canonical forms are intentionally absent
    /// until their computed Record keys have been projected. A lookup that
    /// selects one of these owners suspends on its exact StaticDefinition key
    /// instead of publishing the ordinary missing-form diagnostic.
    pub(crate) fn track_deferred_static_definition(&self, declaration: DeclarationId) {
        self.deferred_static_definitions.borrow_mut().insert(declaration);
    }

    pub(crate) fn semantic_query_demands_snapshot(&self) -> BTreeSet<QueryKey> {
        self.query_demands.borrow().clone()
    }

    /// Records an exact static-constant owner selected from checked lexical
    /// binding identity. The body owner can suspend and let the query driver
    /// acquire this product before retrying analysis.
    pub(crate) fn demand_static_constant(&self, id: crate::static_constant::StaticConstantId) {
        self.query_demands.borrow_mut().insert(QueryKey::StaticConstant(id));
    }

    pub(crate) fn inner(&self) -> &'a dyn TypeResolver {
        self.inner
    }

    /// Returns a view that answers every read from the untracked resolver but
    /// records the static-case catalog and signature products it selects.
    pub(crate) fn static_case_tracking(&self) -> StaticCaseTrackingResolver<'a> {
        StaticCaseTrackingResolver {
            inner: self.inner,
            dependencies: Rc::clone(&self.dependencies),
            observations: Rc::clone(&self.observations),
            observation_db: self.observation_db,
        }
    }

    /// Resolves an application target through the ordinary linked-name
    /// resolver while recording the static-definition product as its
    /// declaration dependency. Value-domain static definitions do not publish
    /// a nominal declaration shell or C3 alias product.
    pub(crate) fn resolve_static_definition_name(
        &self,
        current_module: &ModuleId,
        root: &str,
        members: &[String],
    ) -> Option<(DeclarationId, Arc<crate::static_definition::StaticDefinitionProduct>)> {
        if is_query_owned_module(current_module) {
            self.record(SemanticDependency::LinkedName(current_module.clone(), root.to_string()));
        }

        let qualified_target = if members.len() == 1 {
            self.inner.resolve_module_alias(current_module, root)
        } else {
            None
        };
        if let Some(target) = &qualified_target {
            if is_query_owned_module(target) {
                self.record(SemanticDependency::PublicExport(target.clone(), members[0].clone()));
            }
        }

        let declaration = self.inner.resolve_type_name(current_module, root, members)?;
        let product = self.inner.resolve_static_definition(&declaration)?;
        if is_query_owned_module(&declaration.module) && !is_bootstrap_declaration(&declaration) {
            self.record(SemanticDependency::StaticDefinition(declaration.clone()));
        }
        Some((declaration, product))
    }
}

/// Resolves one type name while exposing the exact semantic facts consumed by
/// the resolver. Formal query products use this boundary to own their reverse
/// invalidation edges instead of falling back to an aggregate interface edge.
pub(crate) fn resolve_type_name_with_dependencies(
    resolver: &dyn TypeResolver,
    current_module: &ModuleId,
    root: &str,
    members: &[String],
) -> (Option<DeclarationId>, BTreeSet<SemanticDependency>) {
    let dependencies = Rc::new(RefCell::new(BTreeSet::new()));
    let tracking = TrackingTypeResolver::new(resolver, dependencies.clone());
    let resolved = tracking.resolve_type_name(current_module, root, members);
    (resolved, dependencies.borrow().clone())
}

/// Resolves the declaration-level parent of a source class using the same
/// canonical name-resolution path used by formal hierarchy queries.
///
/// The returned dependencies are recorded by workspace queries. Immutable
/// Universe baseline construction consumes the same declaration result but
/// does not need workspace invalidation edges.
pub(crate) fn resolve_source_class_superclass(
    class_decl: &DeclarationId,
    class_def: &telos_ast::ast::ClassDef,
    resolver: &dyn TypeResolver,
) -> (Option<DeclarationId>, BTreeSet<SemanticDependency>) {
    let super_decl = if let Some(super_ref) = class_def.superclass_ref() {
        let members = super_ref.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
        let (resolved, dependencies) = resolve_type_name_with_dependencies(resolver, &class_decl.module, &super_ref.root, &members);
        let resolved = resolved.or_else(|| match (super_ref.root.as_str(), members.is_empty()) {
            ("Some", true) => Some(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Some)),
            ("None", true) => Some(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::None)),
            ("True", true) => Some(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::True)),
            ("False", true) => Some(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::False)),
            _ => None,
        });
        return (resolved, dependencies);
    } else {
        let any = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any);
        let object = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Object);
        if class_decl == &any {
            None
        } else if class_decl == &object {
            Some(any)
        } else {
            Some(object)
        }
    };
    (super_decl, BTreeSet::new())
}

impl TypeResolver for TrackingTypeResolver<'_> {
    fn resolve_type_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        if is_query_owned_module(current_module) {
            self.record(SemanticDependency::LinkedName(current_module.clone(), root.to_string()));
        }

        let qualified_target = if members.len() == 1 {
            self.inner.resolve_module_alias(current_module, root)
        } else {
            None
        };

        if let Some(target) = &qualified_target {
            if is_query_owned_module(target) {
                self.record(SemanticDependency::PublicExport(target.clone(), members[0].clone()));
            }
        }

        let declaration = self.inner.resolve_type_name(current_module, root, members);

        if let Some(declaration) = &declaration {
            // `Dynamic` is a static constant with no declaration shell, and type position reads only its identity.
            let is_dynamic_constant = crate::typing_builtins::TypingBuiltins::shared()
                .is_some_and(|builtins| builtins.classify(declaration) == Some(crate::typing_builtins::TypingBuiltin::Dynamic));
            if !is_dynamic_constant {
                if self.inner.resolve_trait_header(declaration).is_some() {
                    // Traits publish a header, not a nominal declaration shell.
                    // Even a rejected type/value use must observe its real owner.
                    self.record(SemanticDependency::TraitHeader(declaration.clone()));
                } else if let Some(product) = self.inner.resolve_static_definition(declaration) {
                    if product.alias_info.is_none() {
                        self.record(SemanticDependency::StaticDefinition(declaration.clone()));
                    } else {
                        record_declaration_shell_dependency(&self.dependencies, &self.observations, self.observation_db, declaration);
                    }
                } else {
                    record_declaration_shell_dependency(&self.dependencies, &self.observations, self.observation_db, declaration);
                }
            }
        }

        declaration
    }

    fn projected_record_key(&self, syntax: &telos_ast::ast::RecordKeySyntax) -> Option<crate::static_key::ProjectedRecordKeyFact> {
        self.inner.projected_record_key(syntax)
    }

    fn resolve_trait_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        if is_query_owned_module(current_module) {
            self.record(SemanticDependency::LinkedName(current_module.clone(), root.to_string()));
        }

        let qualified_target = if members.len() == 1 {
            self.inner.resolve_module_alias(current_module, root)
        } else {
            None
        };

        if let Some(target) = &qualified_target {
            if is_query_owned_module(target) {
                self.record(SemanticDependency::PublicExport(target.clone(), members[0].clone()));
            }
        }

        let declaration = self.inner.resolve_type_name(current_module, root, members);
        if let Some(declaration) = &declaration {
            self.record(SemanticDependency::TraitHeader(declaration.clone()));
        }
        declaration
    }

    fn resolve_trait_header(&self, declaration: &DeclarationId) -> Option<Arc<crate::traits::TraitHeader>> {
        self.record(SemanticDependency::TraitHeader(declaration.clone()));
        self.inner.resolve_trait_header(declaration)
    }

    fn resolve_type_level_binding(&self, name: &str) -> Option<TypeLevelBinding> {
        self.inner.resolve_type_level_binding(name)
    }

    fn resolve_alias_form(&self, declaration: &DeclarationId) -> Option<TypeId> {
        let form = self.inner.resolve_alias_form(declaration);
        if form.is_none() && self.deferred_static_definitions.borrow().contains(declaration) {
            self.query_demands.borrow_mut().insert(QueryKey::StaticDefinition(declaration.clone()));
        }
        form
    }

    fn resolve_static_definition(&self, declaration: &DeclarationId) -> Option<Arc<crate::static_definition::StaticDefinitionProduct>> {
        let product = self.inner.resolve_static_definition(declaration);
        if product.is_some() {
            self.record(SemanticDependency::StaticDefinition(declaration.clone()));
        } else if self.deferred_static_definitions.borrow().contains(declaration) {
            self.query_demands.borrow_mut().insert(QueryKey::StaticDefinition(declaration.clone()));
        }
        product
    }

    fn resolve_module_alias(&self, current_module: &ModuleId, alias: &str) -> Option<ModuleId> {
        self.inner.resolve_module_alias(current_module, alias)
    }

    fn resolve_imported_capability(
        &self,
        current_module: &ModuleId,
        name: &str,
        selector: &telos_common::selector::Selector,
    ) -> Option<telos_modules::linker::SymbolicImportBinding> {
        if is_query_owned_module(current_module) {
            self.record(SemanticDependency::LinkedName(current_module.clone(), name.to_string()));
        }
        let capability = self.inner.resolve_imported_capability(current_module, name, selector);
        if let Some(ref binding) = capability {
            if let telos_modules::linker::SymbolicImportTarget::Function { ref provider, ref selector } = binding.target {
                if is_query_owned_module(provider) {
                    self.record(SemanticDependency::PublicExport(provider.clone(), selector.encode()));
                }
            }
        }
        capability
    }

    fn resolve_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
        let route = self.inner.resolve_module_route(module, selector);
        if is_query_owned_module(module) {
            // Exact public route products represent both presence and absence.
            // A missing selector must stay selector-scoped so adding some other
            // route in the same interface does not invalidate this consumer.
            self.record(SemanticDependency::PublicExport(module.clone(), selector.encode()));
        }
        route
    }

    fn resolve_internal_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
        let route = self.inner.resolve_internal_module_route(module, selector);
        // Modules without a source behavior surface (imported artifact worlds)
        // are immutable external authority, not query-owned.
        if is_query_owned_module(module) && !matches!(route, ModuleRouteResolution::Unavailable) {
            self.record(SemanticDependency::ModuleBehaviorRoute(module.clone(), selector.clone()));
        }
        route
    }

    fn resolve_import_binding_id(&self, current_module: &ModuleId, name: &str) -> Option<telos_modules::identity::SourceImportBindingId> {
        self.inner.resolve_import_binding_id(current_module, name)
    }

    fn resolve_associated_type_requirement(&self, trait_declaration: &DeclarationId, name: &str) -> Option<crate::traits::AssociatedTypeRequirementId> {
        self.inner.resolve_associated_type_requirement(trait_declaration, name)
    }

    fn resolve_associated_type_member(
        &self,
        owner: &DeclarationId,
        selector: &crate::types::type_member::TypeMemberSelector,
    ) -> Option<std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        let id = self.inner.resolve_associated_type_member_id(owner, selector)?;
        let Some(product) = self.inner.resolve_associated_type_member(owner, selector) else {
            // Selection is authoritative even when its checked product has not
            // reached the current resolver view. Suspend on that exact owner;
            // never turn this absence into a source diagnostic or dependency.
            self.query_demands.borrow_mut().insert(QueryKey::TypeMemberDeclaration(id));
            return None;
        };
        if product.id == id {
            self.record(SemanticDependency::AssociatedSurface(owner.clone()));
            self.record(SemanticDependency::TypeMemberDeclaration(product.id.clone()));
            Some(product)
        } else {
            // The resolver must never answer a stable surface identity with a
            // different checked product. Treat disagreement as unavailable so
            // the owner boundary can refresh and retry canonically.
            self.query_demands.borrow_mut().insert(QueryKey::TypeMemberDeclaration(id));
            None
        }
    }

    fn resolve_associated_type_member_id(
        &self,
        owner: &DeclarationId,
        selector: &crate::types::type_member::TypeMemberSelector,
    ) -> Option<crate::types::type_member::TypeMemberDeclarationId> {
        self.inner.resolve_associated_type_member_id(owner, selector)
    }

    fn resolve_static_case_catalog(
        &self,
        domain: &crate::identity::StaticDomainDeclarationId,
    ) -> Option<std::sync::Arc<crate::static_case::StaticDomainCaseCatalogProduct>> {
        let product = self.inner.resolve_static_case_catalog(domain);
        if product.is_some() {
            self.record(SemanticDependency::StaticDomainCaseCatalog(domain.clone()));
        }
        product
    }

    fn resolve_static_case_signature(&self, case: &crate::identity::StaticCaseId) -> Option<std::sync::Arc<crate::static_case::StaticCaseSignatureProduct>> {
        let product = self.inner.resolve_static_case_signature(case);
        if product.is_some() {
            self.record(SemanticDependency::StaticCaseSignature(case.clone()));
        }
        product
    }

    fn resolve_associated_static_domain(&self, owner: &DeclarationId, name: &str) -> Option<crate::identity::AssociatedStaticDomainDeclarationId> {
        let selected = self.inner.resolve_associated_static_domain(owner, name);
        self.record(SemanticDependency::AssociatedSurface(owner.clone()));
        selected
    }

    fn resolve_enum_info(&self, owner: &DeclarationId) -> Option<Arc<crate::enum_semantics::EnumInfo>> {
        let info = self.inner.resolve_enum_info(owner);
        if info.is_some() {
            self.record(SemanticDependency::EnumDeclaration(owner.clone()));
        }
        info
    }

    fn resolve_variant_info(&self, variant: &crate::identity::VariantId) -> Option<Arc<crate::enum_semantics::VariantInfo>> {
        let info = self.inner.resolve_variant_info(variant);
        if info.is_some() {
            self.record(SemanticDependency::EnumDeclaration(variant.owner.clone()));
        }
        info
    }

    fn static_definitions_table(&self) -> Option<Arc<crate::static_definition::StaticDefinitionTable>> {
        self.inner.static_definitions_table()
    }

    fn static_constants_table(&self) -> Option<Arc<crate::static_constant::StaticConstantTable>> {
        self.inner.static_constants_table()
    }

    fn static_values_store(&self) -> Option<crate::static_value::StaticValueStore> {
        self.inner.static_values_store()
    }

    fn resolve_static_constant(
        &self,
        current_module: &ModuleId,
        root: &str,
        members: &[String],
    ) -> Option<(crate::static_constant::StaticConstantId, Arc<crate::static_constant::StaticConstantProduct>)> {
        let resolved = self.inner.resolve_static_constant(current_module, root, members);
        if let Some((ref id, _)) = resolved {
            self.record(SemanticDependency::StaticConstant(id.clone()));
        }
        resolved
    }

    fn observe_inhabitance_owner(&self, owner: &DeclarationId, is_enum: bool) {
        self.record(if is_enum {
            SemanticDependency::EnumDeclaration(owner.clone())
        } else {
            SemanticDependency::DataDeclaration(owner.clone())
        });
        self.inner.observe_inhabitance_owner(owner, is_enum);
    }

    fn observe_missing_inhabitance_owner(&self, owner: &DeclarationId) {
        self.inner.observe_missing_inhabitance_owner(owner);
    }

    fn data_semantics_table(&self) -> Option<Arc<crate::data_semantics::DataSemanticTable>> {
        self.inner.data_semantics_table()
    }

    fn enum_semantics_table(&self) -> Option<Arc<crate::enum_semantics::EnumSemanticTable>> {
        self.inner.enum_semantics_table()
    }

    fn class_hierarchy(&self) -> Option<Arc<crate::types::relation::MapTypeHierarchy>> {
        self.inner.class_hierarchy()
    }

    fn static_callable_programs_table(&self) -> Option<Arc<crate::static_callable::StaticCallableProgramTable>> {
        self.inner.static_callable_programs_table()
    }
}

/// Resolver view that records only static-case catalog and signature reads.
///
/// Type-form expressions resolve names that may denote static definitions,
/// which publish no declaration shell, so they cannot use the full
/// [`TrackingTypeResolver`]. A static-case selection is still a semantic input
/// of the checked body and is recorded here.
pub(crate) struct StaticCaseTrackingResolver<'a> {
    inner: &'a dyn TypeResolver,
    dependencies: SharedSemanticDependencies,
    observations: SharedSemanticObservations,
    observation_db: Option<&'a crate::db::SemanticDb>,
}

impl StaticCaseTrackingResolver<'_> {
    fn record(&self, dependency: SemanticDependency) {
        record_observed_query_dependency(&self.dependencies, &self.observations, self.observation_db, None, dependency);
    }
}

impl TypeResolver for StaticCaseTrackingResolver<'_> {
    fn resolve_type_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.inner.resolve_type_name(current_module, root, members)
    }

    fn projected_record_key(&self, syntax: &telos_ast::ast::RecordKeySyntax) -> Option<crate::static_key::ProjectedRecordKeyFact> {
        self.inner.projected_record_key(syntax)
    }

    fn resolve_trait_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.inner.resolve_trait_name(current_module, root, members)
    }

    fn resolve_trait_header(&self, declaration: &DeclarationId) -> Option<Arc<crate::traits::TraitHeader>> {
        self.inner.resolve_trait_header(declaration)
    }

    fn resolve_type_level_binding(&self, name: &str) -> Option<TypeLevelBinding> {
        self.inner.resolve_type_level_binding(name)
    }

    fn resolve_alias_form(&self, declaration: &DeclarationId) -> Option<TypeId> {
        self.inner.resolve_alias_form(declaration)
    }

    fn resolve_static_definition(&self, declaration: &DeclarationId) -> Option<Arc<crate::static_definition::StaticDefinitionProduct>> {
        self.inner.resolve_static_definition(declaration)
    }

    fn resolve_type_parameter(&self, name: &str) -> Option<TypeId> {
        self.inner.resolve_type_parameter(name)
    }

    fn resolve_module_alias(&self, current_module: &ModuleId, alias: &str) -> Option<ModuleId> {
        self.inner.resolve_module_alias(current_module, alias)
    }

    fn resolve_imported_capability(
        &self,
        current_module: &ModuleId,
        name: &str,
        selector: &telos_common::selector::Selector,
    ) -> Option<telos_modules::linker::SymbolicImportBinding> {
        self.inner.resolve_imported_capability(current_module, name, selector)
    }

    fn resolve_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
        self.inner.resolve_module_route(module, selector)
    }

    fn resolve_internal_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
        self.inner.resolve_internal_module_route(module, selector)
    }

    fn resolve_import_binding_id(&self, current_module: &ModuleId, name: &str) -> Option<telos_modules::identity::SourceImportBindingId> {
        self.inner.resolve_import_binding_id(current_module, name)
    }

    fn resolve_associated_type_requirement(&self, trait_declaration: &DeclarationId, name: &str) -> Option<crate::traits::AssociatedTypeRequirementId> {
        self.inner.resolve_associated_type_requirement(trait_declaration, name)
    }

    fn resolve_associated_type_member(
        &self,
        owner: &DeclarationId,
        selector: &crate::types::type_member::TypeMemberSelector,
    ) -> Option<Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        self.inner.resolve_associated_type_member(owner, selector)
    }

    fn resolve_associated_type_member_id(
        &self,
        owner: &DeclarationId,
        selector: &crate::types::type_member::TypeMemberSelector,
    ) -> Option<crate::types::type_member::TypeMemberDeclarationId> {
        self.inner.resolve_associated_type_member_id(owner, selector)
    }

    fn resolve_static_case_catalog(
        &self,
        domain: &crate::identity::StaticDomainDeclarationId,
    ) -> Option<Arc<crate::static_case::StaticDomainCaseCatalogProduct>> {
        let product = self.inner.resolve_static_case_catalog(domain);
        if product.is_some() {
            self.record(SemanticDependency::StaticDomainCaseCatalog(domain.clone()));
        }
        product
    }

    fn resolve_static_case_signature(&self, case: &crate::identity::StaticCaseId) -> Option<Arc<crate::static_case::StaticCaseSignatureProduct>> {
        let product = self.inner.resolve_static_case_signature(case);
        if product.is_some() {
            self.record(SemanticDependency::StaticCaseSignature(case.clone()));
        }
        product
    }

    fn resolve_associated_static_domain(&self, owner: &DeclarationId, name: &str) -> Option<crate::identity::AssociatedStaticDomainDeclarationId> {
        self.inner.resolve_associated_static_domain(owner, name)
    }

    fn resolve_enum_info(&self, owner: &DeclarationId) -> Option<Arc<crate::enum_semantics::EnumInfo>> {
        let info = self.inner.resolve_enum_info(owner);
        if info.is_some() {
            self.record(SemanticDependency::EnumDeclaration(owner.clone()));
        }
        info
    }

    fn resolve_variant_info(&self, variant: &crate::identity::VariantId) -> Option<Arc<crate::enum_semantics::VariantInfo>> {
        let info = self.inner.resolve_variant_info(variant);
        if info.is_some() {
            self.record(SemanticDependency::EnumDeclaration(variant.owner.clone()));
        }
        info
    }

    fn static_definitions_table(&self) -> Option<Arc<crate::static_definition::StaticDefinitionTable>> {
        self.inner.static_definitions_table()
    }

    fn static_constants_table(&self) -> Option<Arc<crate::static_constant::StaticConstantTable>> {
        self.inner.static_constants_table()
    }

    fn static_values_store(&self) -> Option<crate::static_value::StaticValueStore> {
        self.inner.static_values_store()
    }

    fn resolve_static_constant(
        &self,
        current_module: &ModuleId,
        root: &str,
        members: &[String],
    ) -> Option<(crate::static_constant::StaticConstantId, Arc<crate::static_constant::StaticConstantProduct>)> {
        let resolved = self.inner.resolve_static_constant(current_module, root, members);
        if let Some((ref id, _)) = resolved {
            self.record(SemanticDependency::StaticConstant(id.clone()));
        }
        resolved
    }

    fn observe_inhabitance_owner(&self, owner: &DeclarationId, is_enum: bool) {
        self.record(if is_enum {
            SemanticDependency::EnumDeclaration(owner.clone())
        } else {
            SemanticDependency::DataDeclaration(owner.clone())
        });
        self.inner.observe_inhabitance_owner(owner, is_enum);
    }

    fn observe_missing_inhabitance_owner(&self, owner: &DeclarationId) {
        self.inner.observe_missing_inhabitance_owner(owner);
    }

    fn data_semantics_table(&self) -> Option<Arc<crate::data_semantics::DataSemanticTable>> {
        self.inner.data_semantics_table()
    }

    fn enum_semantics_table(&self) -> Option<Arc<crate::enum_semantics::EnumSemanticTable>> {
        self.inner.enum_semantics_table()
    }

    fn class_hierarchy(&self) -> Option<Arc<crate::types::relation::MapTypeHierarchy>> {
        self.inner.class_hierarchy()
    }

    fn static_callable_programs_table(&self) -> Option<Arc<crate::static_callable::StaticCallableProgramTable>> {
        self.inner.static_callable_programs_table()
    }
}

/// Hierarchy wrapper that records each mutable direct edge consumed by body checking.
///
/// Subclass traversal records consulted direct links, including a terminal
/// missing parent. Structural surface projection also tracks relevant surface
/// and signature products. Same-type equality requires no traversal.
///
/// Architecture: `docs/spec/arch/semantic/queries/dependency-observation.md`.
pub struct TrackingTypeHierarchy<'a> {
    relation_generation: u64,
    relation_assumptions: RefCell<Option<RelationAssumptionIdentity>>,
    inner: &'a dyn TypeHierarchy,
    declarations: &'a DeclarationTypeTable,
    dependencies: SharedSemanticDependencies,
    observations: SharedSemanticObservations,
    observation_db: Option<&'a crate::db::SemanticDb>,
    /// Trait and conformance products for existential relations, attached
    /// together with the checker's conformance view.
    authority: Option<crate::types::relation::TraitAuthority<'a>>,
    /// Published declaration member surfaces, read to compute behavioral
    /// surfaces (`T::Surface`) for structural `<:` against protocols.
    member_surfaces: Option<Arc<crate::parent_map::ParentMap<DeclarationId, crate::surface::DeclarationSurface>>>,
    callable_signatures: Option<&'a crate::signature::CallableSignatureTable>,
}

// These are process-local identities, not persistent fingerprints. Exhaustion
// must fail rather than reuse a previously issued authority coordinate.
fn fresh_relation_generation() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    #[allow(deprecated)]
    NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |next| next.checked_add(1))
        .expect("relation authority generation exhausted")
}

struct RelationAssumptionIdentity {
    hash: u64,
    constraints: Box<[crate::types::parameter::GenericConstraint]>,
    token: u64,
}

impl Clone for TrackingTypeHierarchy<'_> {
    fn clone(&self) -> Self {
        Self {
            relation_generation: fresh_relation_generation(),
            relation_assumptions: RefCell::new(None),
            inner: self.inner,
            declarations: self.declarations,
            dependencies: self.dependencies.clone(),
            observations: self.observations.clone(),
            observation_db: self.observation_db,
            authority: self.authority,
            member_surfaces: self.member_surfaces.clone(),
            callable_signatures: self.callable_signatures,
        }
    }
}

impl<'a> TrackingTypeHierarchy<'a> {
    fn renew_relation_authority(&mut self) {
        self.relation_generation = fresh_relation_generation();
        *self.relation_assumptions.get_mut() = None;
    }

    // Retain only the most recent exact contextual constraint sequence.
    // A hash match is a prefilter, not evidence of equality. Switching
    // environments conservatively abandons the old contextual cache keys.
    // Zero is reserved for the non-contextual relation path.
    fn relation_assumptions_token(&self, hash: u64, constraints: &[crate::types::parameter::GenericConstraint]) -> u64 {
        let mut current = self.relation_assumptions.borrow_mut();
        if let Some(identity) = current.as_ref()
            && identity.hash == hash
            && identity.constraints.as_ref() == constraints
        {
            return identity.token;
        }
        let token = fresh_relation_generation();
        *current = Some(RelationAssumptionIdentity {
            hash,
            constraints: constraints.into(),
            token,
        });
        token
    }

    fn new(inner: &'a dyn TypeHierarchy, declarations: &'a DeclarationTypeTable, dependencies: SharedSemanticDependencies) -> Self {
        Self {
            relation_generation: fresh_relation_generation(),
            relation_assumptions: RefCell::new(None),
            inner,
            declarations,
            dependencies,
            observations: Rc::new(RefCell::new(BTreeMap::new())),
            observation_db: None,
            authority: None,
            member_surfaces: None,
            callable_signatures: None,
        }
    }

    fn with_observations(mut self, observations: SharedSemanticObservations, observation_db: Option<&'a crate::db::SemanticDb>) -> Self {
        self.observations = observations;
        self.observation_db = observation_db;
        self.renew_relation_authority();
        self
    }

    fn with_authority(mut self, authority: Option<crate::types::relation::TraitAuthority<'a>>) -> Self {
        self.authority = authority;
        self.renew_relation_authority();
        self
    }

    fn with_member_surfaces(mut self, member_surfaces: Option<Arc<crate::parent_map::ParentMap<DeclarationId, crate::surface::DeclarationSurface>>>) -> Self {
        self.member_surfaces = member_surfaces;
        self.renew_relation_authority();
        self
    }

    fn with_callable_signatures(mut self, signatures: Option<&'a crate::signature::CallableSignatureTable>) -> Self {
        self.callable_signatures = signatures;
        self.renew_relation_authority();
        self
    }

    pub(crate) fn inner(&self) -> &'a dyn TypeHierarchy {
        self.inner
    }
}

impl TypeHierarchy for TrackingTypeHierarchy<'_> {
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        record_hierarchy_dependency(&self.dependencies, &self.observations, self.observation_db, declaration);
        self.inner.superclass(declaration)
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        if sub == sup {
            return true;
        }

        let mut current = sub;
        let mut visited = BTreeSet::new();
        while visited.insert(current.clone()) {
            record_hierarchy_dependency(&self.dependencies, &self.observations, self.observation_db, current);
            let Some(parent) = self.inner.superclass(current) else {
                return false;
            };
            if parent == sup {
                return true;
            }
            current = parent;
        }
        false
    }

    fn inheritance_policy(&self, declaration: &DeclarationId) -> Option<crate::types::relation::ClassInheritancePolicy> {
        record_hierarchy_dependency(&self.dependencies, &self.observations, self.observation_db, declaration);
        self.inner.inheritance_policy(declaration)
    }

    fn supertype_template(&self, declaration: &DeclarationId) -> Option<&crate::declarations::GenericSupertypeTemplate> {
        record_hierarchy_dependency(&self.dependencies, &self.observations, self.observation_db, declaration);
        self.inner
            .supertype_template(declaration)
            .or_else(|| self.declarations.supertype_template(declaration))
    }

    fn trait_authority(&self) -> Option<crate::types::relation::TraitAuthority<'_>> {
        self.authority.or_else(|| self.inner.trait_authority())
    }

    /// Projects the public instance members of a ground nominal subject, most
    /// derived first, into a `Surface` row. The implicit `Any`/`Object` base is
    /// omitted (PROT-ANY-BASE). Rest entries preserve declaration-owned
    /// formal roles and minimum selectors; unsupported exact overrides must
    /// not disappear underneath a retained symbolic route.
    fn behavioral_surface(&self, store: &mut TypeStore, subject: TypeId) -> Option<TypeId> {
        use crate::types::row::{SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail, declared_rest_domain};
        use crate::types::store::CallableType;
        let surfaces = self.member_surfaces.as_ref().or_else(|| self.inner.member_surfaces())?;
        let receiver = match store.get(subject) {
            TypeData::ExactCase { enum_type, .. } => *enum_type,
            _ => subject,
        };
        let start = match store.get(receiver) {
            TypeData::Nominal { declaration } => declaration.clone(),
            TypeData::Applied { .. } => store.nominal_origin_declaration(receiver)?.clone(),
            _ => return None,
        };
        let base = [
            crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any),
            crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Object),
        ];
        let mut entries = Vec::new();
        let mut rest_entries = Vec::new();
        let mut seen = BTreeSet::new();
        let mut seen_rest_bases = BTreeSet::new();
        let mut unavailable_exact = Vec::new();
        let mut visited = BTreeSet::new();
        let mut owner = Some(start.clone());
        let mut projected = Some(receiver);
        let mut incomplete = false;
        let mut owners = Vec::new();
        let mut environments = BTreeMap::new();
        while let Some(current) = owner {
            if base.contains(&current) {
                break;
            }
            if !visited.insert(current.clone()) {
                incomplete = true;
                break;
            }
            if let Some(environment) = projected.and_then(|form| projected_owner_environment(store, form, &current, receiver)) {
                environments.insert(current.clone(), environment);
            }
            owners.push(current.clone());
            owner = self.superclass(&current).cloned();
            projected = projected.and_then(|form| project_direct_supertype(store, self, form));
            if owner.as_ref().is_some_and(|owner| !base.contains(owner)) && projected.is_none() {
                incomplete = true;
            }
        }

        // Project individual certified arms rather than an entry-level union.
        let lower_arm =
            |store: &mut TypeStore, signature: &crate::dispatch::CallableSignature, owner: &DeclarationId, is_final, routable| -> Option<SurfaceRouteArm> {
                if signature.generics.is_some() {
                    return None;
                }
                let environment = environments.get(owner)?;
                let specialize = |store: &mut TypeStore, ty| TypeView::new(ty, environment.clone()).materialize(store);
                let mut parameters = Vec::with_capacity(signature.parameters.len());
                for parameter in &signature.parameters {
                    let mut parameter = parameter.structural_type(store)?;
                    parameter.ty = specialize(store, parameter.ty);
                    if !store.is_proper_type(parameter.ty)
                        || parameter.rest_value == Some(telos_type_meta::declaration::RestValueKindRef::Lane)
                            && !store.is_structural_rest_lane_operand(parameter.ty)
                    {
                        return None;
                    }
                    parameters.push(parameter);
                }
                let return_type = specialize(store, signature.return_type.ty()?);
                if !store.is_proper_type(return_type) {
                    return None;
                }
                let signature = store.callable(CallableType {
                    parameters: parameters.into_boxed_slice(),
                    return_type,
                });
                Some(SurfaceRouteArm { signature, is_final, routable })
            };
        for current in owners {
            if let Some(surface) = surfaces.get(&current) {
                record_declaration_surface_dependency(&self.dependencies, &self.observations, self.observation_db, &current);
                for (selector, signature) in surface.instance.callable_signatures.iter() {
                    let is_rest = signature.parameters.iter().any(|p| p.is_rest());
                    if is_rest {
                        // The runtime has one effective rest declaration per
                        // base; a derived rest declaration shadows that base,
                        // even when its contract is not projectable.
                        if !seen_rest_bases.insert(selector.base.clone()) {
                            continue;
                        }
                    } else if !seen.insert(selector.clone()) {
                        continue;
                    }
                    let visibility = surface.instance.callable_visibility.get(selector).copied().unwrap_or_default();
                    if visibility != crate::surface::MemberVisibility::Public {
                        if !is_rest {
                            unavailable_exact.push(selector.clone());
                        }
                        continue;
                    }
                    // An unavailable public declaration is present, not absent.
                    // Preserve exact shadow identity; rest domains without a
                    // representable contract make the extension tail unknown.
                    let mut unavailable = || {
                        if is_rest {
                            incomplete = true;
                        } else {
                            unavailable_exact.push(selector.clone());
                            entries.push(SurfaceRowEntry {
                                selector: selector.clone(),
                                optional: false,
                                arms: Box::new([]),
                            });
                        }
                    };
                    let arms = if let Some(route) = &signature.route {
                        route
                            .arms
                            .iter()
                            .map(|arm| {
                                let owner = arm.source_callable.try_declaration_owner()?;
                                let origin = surfaces.get(owner)?;
                                if origin.instance.callable_visibility.get(&arm.signature.selector).copied().unwrap_or_default()
                                    != crate::surface::MemberVisibility::Public
                                {
                                    return None;
                                }
                                lower_arm(store, &arm.signature, owner, arm.is_final, !arm.is_intrinsic)
                            })
                            .collect::<Option<Vec<_>>>()
                    } else {
                        let contract = surface
                            .instance
                            .callables_by_selector
                            .get(selector)
                            .and_then(|callable| self.callable_signatures.and_then(|table| table.get(callable)));
                        if let Some(contract) = contract {
                            if is_query_owned_module(contract.callable.module()) && !is_bootstrap_declaration(&current) {
                                record_observed_query_dependency(
                                    &self.dependencies,
                                    &self.observations,
                                    self.observation_db,
                                    None,
                                    SemanticDependency::CallableSignature(contract.callable.clone()),
                                );
                            }
                        }
                        lower_arm(
                            store,
                            signature,
                            &current,
                            contract.is_some_and(|contract| contract.is_final),
                            !contract.is_some_and(|contract| contract.is_intrinsic),
                        )
                        .map(|arm| vec![arm])
                    };
                    let Some(arms) = arms.filter(|arms| !arms.is_empty()) else {
                        unavailable();
                        continue;
                    };
                    let domain = if is_rest {
                        let mut domain = None;
                        let mut valid = true;
                        for arm in &arms {
                            let TypeData::Callable(callable) = store.get(arm.signature) else {
                                valid = false;
                                break;
                            };
                            let Some(candidate) = declared_rest_domain(selector.clone(), &callable.parameters) else {
                                valid = false;
                                break;
                            };
                            if domain.as_ref().is_some_and(|domain| domain != &candidate) {
                                valid = false;
                                break;
                            }
                            domain = Some(candidate);
                        }
                        if !valid || domain.is_none() {
                            unavailable();
                            continue;
                        }
                        domain
                    } else {
                        None
                    };
                    let arms = arms.into_boxed_slice();
                    if let Some(domain) = domain {
                        rest_entries.push(SurfaceRestEntry { domain, optional: false, arms });
                    } else {
                        entries.push(SurfaceRowEntry {
                            selector: selector.clone(),
                            optional: false,
                            arms,
                        });
                    }
                }
            } else {
                incomplete = true;
            }
        }
        // A hidden or incomplete exact override can prevent an otherwise
        // valid rest promise. Until exclusions are representable, remove
        // the shadowed rest contract and do not claim closed absence.
        let rest_count = rest_entries.len();
        rest_entries.retain(|entry| !unavailable_exact.iter().any(|selector| entry.domain.contains(selector)));
        incomplete |= rest_entries.len() != rest_count;
        let tail = if incomplete || self.inheritance_policy(&start).is_some_and(|policy| policy.is_base) {
            SurfaceRowTail::Open
        } else {
            SurfaceRowTail::Closed
        };
        let row = SurfaceRowData::new(entries, rest_entries, tail).ok()?;
        Some(store.surface(row))
    }

    fn member_surfaces(&self) -> Option<&Arc<crate::parent_map::ParentMap<DeclarationId, crate::surface::DeclarationSurface>>> {
        self.member_surfaces.as_ref().or_else(|| self.inner.member_surfaces())
    }
}

/// Executes one relation with an isolated read scope. The outer maps are
/// moved, not cloned. Cached extras are merged by reference, and a conflict
/// rejects the result without replacing any earlier observation.
fn check_tracked_subtype(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    authority: crate::types::relation::RelationAuthorityKey,
    dependencies: &SharedSemanticDependencies,
    observations: &SharedSemanticObservations,
    conflict: &SharedRelationObservationConflict,
    control: &CheckerControl,
) -> RelationOutcome {
    use crate::types::outcome::BlockReason;
    use crate::types::relation::{DefinitiveRelationKey, check_subtype_bounded_with_cache};
    if control.cancellation.is_cancelled() {
        return RelationOutcome::Cancelled;
    }
    if conflict.borrow().is_some() {
        return RelationOutcome::Blocked(BlockReason::SuppressedDependency);
    }
    let mut enclosing_dependencies = std::mem::take(&mut *dependencies.borrow_mut());
    let mut enclosing_observations = std::mem::take(&mut *observations.borrow_mut());
    let mut replay_conflict = None;
    let mut budget = control.budget.borrow_mut();
    let mut cache = control.relation_cache.borrow_mut();
    let outcome = check_subtype_bounded_with_cache(
        store,
        hierarchy,
        sub,
        sup,
        &mut budget,
        &control.cancellation,
        &mut cache,
        authority,
        || RelationDependencyEvidence::capture(dependencies, observations),
        |evidence| {
            enclosing_dependencies.extend(evidence.subjects.iter().cloned());
            replay_conflict = merge_relation_observations(
                &mut enclosing_observations,
                evidence.observations.iter().map(|o| (&o.dependency, o.observed_fingerprint)),
            );
        },
    );
    let captured_dependencies = std::mem::take(&mut *dependencies.borrow_mut());
    let captured_observations = std::mem::take(&mut *observations.borrow_mut());
    enclosing_dependencies.extend(captured_dependencies);
    let conflict_found =
        replay_conflict.or_else(|| merge_relation_observations(&mut enclosing_observations, captured_observations.iter().map(|(key, fp)| (key, *fp))));
    *dependencies.borrow_mut() = enclosing_dependencies;
    *observations.borrow_mut() = enclosing_observations;
    if let Some(found) = conflict_found {
        cache.remove(&DefinitiveRelationKey { authority, sub, sup });
        *conflict.borrow_mut() = Some(found);
        // Preserve operational terminal outcomes. The owning attempt cannot
        // publish even if a higher-level checker recovers from this relation.
        return match outcome {
            RelationOutcome::Cancelled | RelationOutcome::BudgetExceeded(_) | RelationOutcome::InternalFailure(_) => outcome,
            _ => RelationOutcome::Blocked(BlockReason::SuppressedDependency),
        };
    }
    outcome
}

struct InferenceTypeHierarchy<'a> {
    inner: &'a TrackingTypeHierarchy<'a>,
    evidence: &'a crate::generic_evidence::GenericEvidenceEnvironment,
}

impl TypeHierarchy for InferenceTypeHierarchy<'_> {
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        self.inner.superclass(declaration)
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        self.inner.is_subclass(sub, sup)
    }

    fn inheritance_policy(&self, declaration: &DeclarationId) -> Option<crate::types::relation::ClassInheritancePolicy> {
        self.inner.inheritance_policy(declaration)
    }

    fn supertype_template(&self, declaration: &DeclarationId) -> Option<&crate::declarations::GenericSupertypeTemplate> {
        self.inner.supertype_template(declaration)
    }

    fn trait_authority(&self) -> Option<crate::types::relation::TraitAuthority<'_>> {
        self.inner.trait_authority()
    }

    fn behavioral_surface(&self, store: &mut TypeStore, subject: TypeId) -> Option<TypeId> {
        self.inner.behavioral_surface(store, subject)
    }

    fn member_surfaces(&self) -> Option<&Arc<crate::parent_map::ParentMap<DeclarationId, crate::surface::DeclarationSurface>>> {
        self.inner.member_surfaces()
    }

    fn generic_upper_bounds(&self, sub: TypeId) -> Vec<TypeId> {
        use crate::types::parameter::{GenericConstraint, TypeTerm};
        let mut bounds = Vec::new();
        for constraint in self.evidence.constraints() {
            match constraint {
                GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(l),
                    upper: TypeTerm::Canonical(u),
                } if *l == sub && !bounds.contains(u) => bounds.push(*u),
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(l),
                    right: TypeTerm::Canonical(r),
                } if *l == sub && !bounds.contains(r) => bounds.push(*r),
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(l),
                    right: TypeTerm::Canonical(r),
                } if *r == sub && !bounds.contains(l) => bounds.push(*l),
                _ => {}
            }
        }
        bounds
    }

    fn generic_lower_bounds(&self, sup: TypeId) -> Vec<TypeId> {
        use crate::types::parameter::{GenericConstraint, TypeTerm};
        let mut bounds = Vec::new();
        for constraint in self.evidence.constraints() {
            match constraint {
                GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(l),
                    upper: TypeTerm::Canonical(u),
                } if *u == sup && !bounds.contains(l) => bounds.push(*l),
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(l),
                    right: TypeTerm::Canonical(r),
                } if *l == sup && !bounds.contains(r) => bounds.push(*r),
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(l),
                    right: TypeTerm::Canonical(r),
                } if *r == sup && !bounds.contains(l) => bounds.push(*l),
                _ => {}
            }
        }
        bounds
    }
}

/// Metadata for a scoped local variable binding.
#[derive(Clone, Debug)]
pub struct LocalBindingInfo {
    pub id: BindingId,
    pub denotation: Option<SemanticDenotation>,
}

pub(crate) type CallCapture = (
    crate::checker::causal::CausalInvalidity,
    Vec<crate::identity::ExplanationId>,
    Option<AnalysisStatus>,
    Vec<(TypeId, LocalType)>,
);

#[derive(Clone, Default)]
struct CallDependencyFrame {
    causal_invalidity: crate::checker::causal::CausalInvalidity,
    explanations: Vec<crate::identity::ExplanationId>,
    status: Option<AnalysisStatus>,
    local_types: Vec<(TypeId, LocalType)>,
}

/// Declared callable return contract. This is checking context, not value
/// evidence; return expressions are judged against its type and provenance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableReturnContract {
    pub ty: TypeId,
    pub basis: crate::declaration_type::DeclaredTypeBasis,
    pub origin: crate::types::evidence::EvidenceOrigin,
    pub is_dynamic: bool,
    pub source: Option<SourceRange>,
}

/// Structured result of applying one bounded relation at a checker boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelationApplication {
    pub outcome: RelationOutcome<()>,
    pub cause: Option<DiagnosticCauseId>,
    pub status: Option<AnalysisStatus>,
    pub explanation: Option<crate::identity::ExplanationId>,
}

pub struct FlowProbeResult<T> {
    pub value: T,
    pub flow: FlowState,
    /// Iteration-scoped semantic products explicitly captured by static loop probes.
    pub static_iteration_products: crate::checker::static_iteration::StaticIterationScopedProductIndex,
}

/// Scoped evaluation phase fact distinguishing runtime execution from static evaluation (COLL006.C1.P1).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EvaluationPhase {
    #[default]
    Runtime,
    Static,
}

/// The active context during semantic type checking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiverContext {
    None,
    Instance { owner: DeclarationId, receiver_type: TypeId },
    Class { owner: DeclarationId, receiver_type: TypeId },
    Module { module: ModuleId },
}

/// Staged call-boundary state collected while analyzing a send expression.
#[derive(Clone, Debug)]
enum StagedCallBoundary {
    /// All receiver routes resolved statically against `S`.
    Proven(crate::caller_contract::ProvenSendContract),
    /// Unbound / Dynamic send with caller argument slots recorded.
    Unbound(crate::caller_contract::CallerArgumentSlots),
}

pub struct CheckingContext<'a> {
    pub store: &'a mut TypeStore,
    pub hierarchy: TrackingTypeHierarchy<'a>,
    pub resolver: TrackingTypeResolver<'a>,
    pub declarations: &'a DeclarationTypeTable,
    pub current_module: ModuleId,
    pub caller_package: Option<ModuleId>,
    pub access_topology: Option<&'a telos_modules::topology::ModuleTopology>,
    pub phase: EvaluationPhase,
    pub execution_mode: crate::attribute_analysis::AttributeExecutionMode,
    /// Checked module value facts available to this body. These facts retain
    /// canonical source `SymbolId`s even when reached through an import alias.
    module_value_bindings: Option<&'a crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>>,
    pub current_class: Option<DeclarationId>,
    pub current_side: DispatchSide,
    pub current_callable: Option<CallableId>,
    /// Semantic owner of the checked executable body. This is normally the
    /// current callable, but module initialization uses synthetic `<main>`
    /// while intentionally retaining no ordinary callable receiver/signature.
    pub current_body_owner: Option<CallableId>,
    pub(crate) imported_source_bindings: BTreeMap<BindingId, telos_modules::identity::SourceImportBindingId>,
    pub(crate) observed_import_phases: BTreeMap<telos_modules::identity::SourceImportBindingId, telos_modules::graph::DependencyPhase>,
    /// Owner whose canonical instance constructor body is currently checked.
    /// Set only from a declaration signature carrying constructor semantics.
    pub(crate) current_constructor_owner: Option<DeclarationId>,
    /// Stable identity of the enclosing checked static-definition body.
    /// Static application ordinals are local to this owner, not to their target.
    pub(crate) current_static_body_owner: Option<crate::static_definition::StaticBodyId>,
    /// Checker-owned type forms that are visible only within the active static
    /// iteration body. Resolver bindings remain the canonical owner for generic
    /// parameters; these overlays represent exact finite-loop rows and indices.
    type_level_binding_overrides: BTreeMap<String, TypeLevelBinding>,
    /// Exact enclosing static-loop rows for iteration-scoped checked products.
    pub(crate) static_iteration_path: Vec<crate::checker::static_iteration::StaticIterationPathStep>,
    /// Product sidecar kept separate from ordinary probe publication.
    pub(crate) static_iteration_products: crate::checker::static_iteration::StaticIterationScopedProductIndex,
    pub internal_failure_policy: InternalFailurePolicy,
    pub control: CheckerControl,
    pub expected_return: Option<CallableReturnContract>,
    /// Contextual return expectation inside a closure block (`EXEC-RETURN-LOCAL`).
    /// Guides expression synthesis (e.g., `return None`) without emitting
    /// inner `ReturnMismatch` diagnostics.
    pub(crate) expected_closure_return: Option<crate::checker::ExpectedType>,
    /// Expected kind for a return from a kinded static definition. Ordinary
    /// callable and value-domain returns use `expected_return` above.
    pub expected_kinded_return: Option<crate::types::id::KindId>,
    stable_record_row_lacks: HashSet<(crate::types::id::TypeParameterId, crate::field_key::FieldKey)>,
    pub scopes: Vec<HashMap<String, LocalBindingInfo>>,
    pub flow: FlowState,
    pub(crate) is_flow_probe: bool,
    pub(crate) normal_return_exits: Vec<crate::checker::analysis::NormalReturnFact>,
    pub(crate) throw_exit_flows: Vec<crate::checker::analysis::FlowStateSummary>,
    /// Binding products remain queryable after a branch-local scope closes.
    pub binding_history: BTreeMap<BindingId, crate::checker::analysis::BindingState>,
    /// Query-local declaration phase retained by stable lexical binding identity.
    binding_phases: BTreeMap<BindingId, telos_ast::ast::BindingPhase>,
    pub(crate) loop_frames: Vec<LoopFlowFrame>,
    pub body_id: BodyId,
    pub next_local_expr_id: u32,
    pub next_diagnostic_cause: u32,
    pub next_analysis_incident: u32,
    pub next_binding_id: u32,
    pub expressions: ExpressionAnalysisIndex,
    /// Lexical misses recorded by the ordinary resolver while checking this
    /// body. They remain provisional until executable authority is finalized.
    unresolved_lexical_names: BTreeMap<ExpressionId, (Box<str>, SourceRange)>,
    pub(crate) checked_static_applications: Vec<crate::static_definition::CheckedStaticApplication>,
    pub(crate) checked_callable_static_applications: BTreeMap<ExpressionId, crate::static_definition::CheckedCallableStaticApplication>,
    pub(crate) checked_static_constructions: BTreeMap<ExpressionId, crate::static_definition::CheckedStaticConstruction>,
    pub(crate) checked_static_type_member_projections: BTreeMap<ExpressionId, crate::static_definition::OperationalNode>,
    pub for_iteration_lanes: crate::checker::analysis::ForIterationLaneResolutionIndex,
    pub static_iteration_lanes: crate::checker::static_iteration::StaticIterationLaneResolutionIndex,
    pub positional_expansions: crate::checker::analysis::PositionalExpansionIterationResolutionIndex,
    pub known_invalid_positional_expansions: crate::checker::analysis::KnownInvalidPositionalExpansionIndex,
    /// Checked type-test products consumed by flow refinement and core lowering.
    pub type_tests: crate::checker::type_test::TypeTestAnalysisIndex,
    /// Checked conversions into `any Tr`, keyed by the converted value's range.
    pub existential_coercions: crate::checker::existential_coercion::ExistentialCoercionIndex,
    /// Set while analyzing the send synthesized for a `throw`. The send takes it
    /// before analyzing its operand, so nested throws never observe it.
    pub(crate) opens_throw_operand: bool,
    /// Lexically scoped handler inputs. None is reserved for the explicit
    /// Dynamic payload of a catch-all during the class transition.
    pub(crate) handler_binders: Vec<(SourceRange, Option<TypeId>)>,
    /// Statement ranges the checker analyzed in some pass.
    pub(crate) reached_statements: std::collections::BTreeSet<SourceRange>,
    /// Statement ranges the checker skipped because control flow cannot reach them.
    pub(crate) skipped_unreachable_statements: std::collections::BTreeSet<SourceRange>,
    pub sequence_literals: crate::checker::analysis::SequenceLiteralResolutionIndex,
    pub tuple_constructions: crate::checker::analysis::TupleConstructionResolutionIndex,
    pub(crate) sequence_publication: super::sequence_publication::SequencePublication,
    pub(crate) deferred_applications: BTreeMap<super::sequence_publication::PublicationOwner, super::sequence_publication::DeferredApplicationRequirements>,
    pub(crate) call_publication_owners: BTreeMap<ExpressionId, Vec<(super::sequence_publication::PublicationOwner, bool)>>,
    /// Lossless explicit method generic syntax (`value.method<...>(...)`)
    /// keyed by call-site range. Presence of a key distinguishes an explicit
    /// empty `<>` from omission; heterogeneous arguments and `_` are
    /// interpreted only after the selected callable's binder signature is known.
    pub(crate) explicit_method_type_arguments: BTreeMap<SourceRange, Vec<telos_ast::ast::GenericArgumentSyntax>>,
    pub associated_resolutions: crate::checker::associated::AssociatedResolutionIndex,
    pub callable_reference_resolutions: crate::checker::associated::CallableReferenceResolutionIndex,
    pub family_applications: crate::checker::associated::FamilyApplicationResolutionIndex,
    pub match_resolutions: crate::match_semantics::MatchResolutionIndex,
    pub pattern_site_resolutions: crate::match_semantics::PatternSiteResolutionIndex,
    pub match_test_resolutions: crate::match_semantics::MatchTestResolutionIndex,
    pub proof_predicates: crate::checker::proof_predicate::ProofPredicateResolutionIndex,
    pub explanations: crate::explain::ExplanationArena,
    expression_owners: Vec<ExpressionId>,
    expression_owned_causes: BTreeMap<ExpressionId, crate::identity::DiagnosticCauseId>,
    resolved_callables: BTreeMap<ExpressionId, CallableId>,
    resolved_conditional_dispatches: BTreeMap<ExpressionId, crate::dispatch::ConditionalDispatchSelection>,
    resolved_conditional_capabilities: BTreeMap<ExpressionId, crate::dispatch::ConditionalSelectedCallCapability>,
    resolved_alternate_conditional_capabilities: BTreeMap<ExpressionId, crate::dispatch::ConditionalSelectedCallCapability>,
    resolved_trait_dispatches: BTreeMap<ExpressionId, crate::trait_dispatch::TraitDispatchSite>,
    resolved_trait_dispatch_candidates: BTreeMap<ExpressionId, Box<[crate::trait_dispatch::TraitEvidencedMemberCandidate]>>,
    /// Requirements of an ambiguous send resolved through generic bounds or
    /// abstract `Self`, where no exact conformance evidence exists to report.
    ambiguous_trait_requirements: BTreeMap<ExpressionId, Box<[crate::traits::TraitRequirementId]>>,
    call_dependency_frames: Vec<CallDependencyFrame>,
    pub flow_graph: Option<std::sync::Arc<crate::checker::flow::graph::FlowGraph>>,
    pub dependencies: BTreeSet<CallableId>,
    semantic_dependencies: SharedSemanticDependencies,
    semantic_observations: SharedSemanticObservations,
    relation_observation_conflict: SharedRelationObservationConflict,
    observation_db: Option<&'a crate::db::SemanticDb>,
    /// Import provenance follows the selected lexical identity, so shadowing
    /// does not observe a module product merely because an import was seeded.
    module_binding_dependencies: BTreeMap<BindingId, Vec<SemanticDependency>>,
    /// Storage origins for module values copied into this callable's scope.
    /// Other binding handles are body-local and are materialized as such when
    /// the callable analysis is finalized.
    pub(crate) seeded_module_value_origins: BTreeMap<BindingId, crate::checker::analysis::CallableBindingOrigin>,
    /// Direct module constants still own their source body-local storage.
    /// Keep their checked static-read identity separate from imported aliases.
    pub(crate) module_initializer_constant_ids: BTreeMap<BindingId, crate::static_constant::StaticConstantId>,
    field_signatures: Option<&'a FieldSignatureTable>,
    field_lifecycle: Option<&'a crate::checker::field_lifecycle::FieldLifecycleTable>,
    pub(crate) constructor_initializations: Option<&'a crate::signature::ConstructorInitializationTable>,
    pub(crate) class_instantiation: Option<&'a crate::class_instantiation::ClassInstantiationTable>,
    pub(crate) callable_signatures: Option<&'a crate::signature::CallableSignatureTable>,
    pub(crate) constructor_parent_owner: Option<DeclarationId>,
    pub(crate) constructor_super_required: bool,
    pub(crate) constructor_super_prologue_allowed: bool,
    pub(crate) constructor_super_call_seen: bool,
    pub(crate) constructor_super_initializer: Option<crate::checker::analysis::ConstructorSuperCallResolution>,
    pub(crate) in_ensures_contract: bool,
    pub data_table: Option<&'a crate::data_semantics::DataSemanticTable>,
    pub enum_table: Option<&'a crate::enum_semantics::EnumSemanticTable>,
    pub associated_table: Option<&'a crate::associated::AssociatedFamilyTable>,
    /// Trait contract visible while checking a trait default body. This is
    /// deliberately separate from ordinary declaration dispatch surfaces.
    pub trait_surface: Option<&'a crate::traits::TraitSurface>,
    pub conformance_semantics: Option<&'a crate::trait_dispatch::ConformanceSemanticView<'a>>,
    /// Owned copy of the visible trait surfaces, built on first use so that
    /// annotation formation can check `any Tr` dispatchability.
    trait_surface_handle: std::cell::OnceCell<Arc<crate::traits::TraitSurfaceTable>>,
    /// Trait surfaces consulted by existential formation in this context.
    surface_reads: crate::types::annotation::SurfaceReadSink,
    /// Trait surfaces published before conformance views exist, as when
    /// declaration signatures are formed.
    pub(crate) trait_surface_table: Option<&'a crate::traits::TraitSurfaceTable>,
    pub dispatch: DispatchAccess<'a>,
    pub generic_evidence: crate::generic_evidence::GenericEvidenceEnvironment,
    pub ambient_constraints: Vec<crate::types::parameter::GenericConstraint>,
    pub receiver_value_override: Option<TypeId>,
    pub instance_self_override: Option<TypeId>,
    pub receiver_context: ReceiverContext,
    pub core_ids: CoreDeclarationIds,
    pub(crate) rigids: RigidArena,
    /// Active branch-local constraints used only while checking one branch.
    pub(crate) active_local_constraints: Vec<LocalConstraint>,
    pub(crate) active_case_witness: Option<super::expression::ActiveCaseWitness>,
    /// Active selector/interception refinements scoped to the current match arm.
    pub(crate) active_selector_refinements: Vec<crate::match_semantics::SelectorBranchRefinement>,
    /// Query-local type views for live bindings. Durable flow state remains
    /// canonical and cannot contain rigid variables.
    local_binding_types: BTreeMap<BindingId, LocalType>,
    /// Certified immutable case-call results retained for callable publication.
    /// Live authority is granted only by `checked_case_result_binding`, which
    /// also requires the exact binding to remain in lexical scope.
    checked_case_result_bindings: BTreeMap<BindingId, crate::checker::analysis::CheckedCaseResultBinding>,
    /// Source-only staging for immutable local aliases of entry parameters.
    /// Only a checked pack use publishes the exact initializer identity.
    pub(crate) checked_pack_local_aliases: BTreeMap<BindingId, ExpressionId>,
    /// Local types read by the currently analyzed closure from an enclosing
    /// scope. Closure environments are not existential packages, so these
    /// values must be rejected before the closure is published.
    closure_capture_frames: Vec<(usize, Vec<LocalType>)>,
    pub diagnostics: Vec<SemanticDiagnostic>,
    /// Certified module-function route sets resolved by this context, keyed by
    /// dispatch entry (`None` caches a one-arm or rejected entry).
    pub(crate) module_routes: HashMap<crate::identity::DispatchEntryId, Option<std::sync::Arc<crate::routes::DeclaredRouteSet>>>,
    pub analysis_incidents: BTreeMap<AnalysisIncidentId, InternalSemanticIncident>,
    pub terminal_status: Option<AnalysisStatus>,
    pub(crate) control_terminal: crate::checker::analysis::AnalysisControlTerminal,
    inference_contexts: BTreeMap<crate::checker::inference::InferenceContextId, Rc<RefCell<crate::checker::inference::InferenceCoordinator>>>,
    next_inference_context_id: u32,
    inference_frames: Vec<(crate::checker::inference::InferenceContextId, crate::checker::inference::InferenceFrameId)>,
    symbolic_inference_results: BTreeMap<ExpressionId, crate::checker::typed_expr::SymbolicInferenceResult>,
    call_specializations: BTreeMap<ExpressionId, crate::checker::analysis::CallSpecialization>,
    staged_case_call_arguments: BTreeMap<ExpressionId, Vec<CheckedCaseCallArgumentFact>>,
    checked_case_call_transfers: BTreeMap<ExpressionId, crate::checker::analysis::CheckedCaseCallTransfer>,
    /// Staged call-boundary facts of sends still being analyzed, keyed by
    /// the owning send expression.
    staged_call_boundaries: BTreeMap<ExpressionId, StagedCallBoundary>,
    /// Resolved boundary classifications formed for the next expression publication.
    call_boundaries: BTreeMap<ExpressionId, crate::caller_contract::CallBoundaryAnalysis>,
    staged_caller_surfaces: BTreeMap<ExpressionId, TypeId>,
    staged_actual_scalar_arguments: BTreeMap<ExpressionId, crate::caller_contract::ActualScalarArguments>,
    staged_checked_pack_arguments: BTreeMap<ExpressionId, crate::caller_contract::CheckedPackArguments>,
    pub(crate) consumed_proof_dependencies: RefCell<crate::proof_fact::ProofDependencySet>,
}

impl<'a> CheckingContext<'a> {
    /// Returns lexical evidence while branch proof escape validation is gated.
    pub(crate) fn projection_proof_generation(&self) -> u64 {
        self.hierarchy.relation_generation
    }

    pub(crate) fn effective_generic_evidence(&self) -> std::borrow::Cow<'_, crate::generic_evidence::GenericEvidenceEnvironment> {
        if CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty() {
            std::borrow::Cow::Owned(self.generic_evidence.with_branch_assumptions(&self.flow.proofs))
        } else {
            std::borrow::Cow::Borrowed(&self.generic_evidence)
        }
    }

    /// Checks a subtype relation with the lexical generic assumptions of the
    /// active body. Generic call obligations must use this path rather than the
    /// bare declaration hierarchy so bounds such as `U <: T` remain available
    /// after call-site instantiation. Reuse is scoped to the hierarchy
    /// generation and exact effective constraint sequence, not pointer/hash
    /// identity alone. These tokens are not portable proof identities.
    pub(crate) fn check_subtype_with_generic_evidence(&mut self, sub: TypeId, sup: TypeId) -> RelationOutcome {
        let owned_evidence;
        let evidence = if CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty() {
            owned_evidence = self.generic_evidence.with_branch_assumptions(&self.flow.proofs);
            &owned_evidence
        } else {
            &self.generic_evidence
        };
        let authority = crate::types::relation::RelationAuthorityKey {
            store_id: self.store.id(),
            variance_epoch: self.store.variance_epoch(),
            hierarchy_token: self.hierarchy.relation_generation,
            assumptions_token: self.hierarchy.relation_assumptions_token(evidence.constraints_hash(), evidence.constraints()),
        };
        let hierarchy = InferenceTypeHierarchy {
            inner: &self.hierarchy,
            evidence,
        };
        let outcome = check_tracked_subtype(
            self.store,
            &hierarchy,
            sub,
            sup,
            authority,
            &self.semantic_dependencies,
            &self.semantic_observations,
            &self.relation_observation_conflict,
            &self.control,
        );
        self.record_relation_terminal(&outcome);
        outcome
    }

    pub(crate) fn record_proof_dependency(&self, fact: crate::proof_fact::ProofFact) {
        if !CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED {
            return;
        }
        self.consumed_proof_dependencies.borrow_mut().insert(fact);
    }

    pub(crate) fn record_proof_dependencies(&self, facts: impl IntoIterator<Item = crate::proof_fact::ProofFact>) {
        if !CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED {
            return;
        }
        let mut deps = self.consumed_proof_dependencies.borrow_mut();
        for fact in facts {
            deps.insert(fact);
        }
    }

    pub(crate) fn take_consumed_proof_dependencies(&self) -> crate::proof_fact::ProofDependencySet {
        std::mem::take(&mut *self.consumed_proof_dependencies.borrow_mut())
    }

    pub(crate) fn restore_consumed_proof_dependencies(&self, saved: crate::proof_fact::ProofDependencySet) {
        *self.consumed_proof_dependencies.borrow_mut() = saved;
    }
    pub fn new(
        store: &'a mut TypeStore,
        hierarchy: &'a dyn TypeHierarchy,
        resolver: &'a dyn TypeResolver,
        declarations: &'a DeclarationTypeTable,
        current_module: ModuleId,
    ) -> Self {
        let mut dispatch = SurfaceDispatchResolver::new();
        #[cfg(feature = "perf-observability")]
        let perf = telos_observability::PerfContext::current_thread();
        #[cfg(feature = "perf-observability")]
        let availability_span = perf
            .collects_details()
            .then(|| perf.span(telos_observability::PerfPhase::CheckerNativeAvailability));
        let has_complete_native_core = native_core_available(resolver, declarations, &current_module);
        #[cfg(feature = "perf-observability")]
        if let Some(span) = availability_span {
            span.finish(telos_observability::PerfOutcome::Success);
        }
        #[cfg(feature = "perf-observability")]
        let native_span = perf
            .collects_details()
            .then(|| perf.span(telos_observability::PerfPhase::CheckerNativeDispatch));
        if has_complete_native_core {
            register_native_surfaces(store, declarations, resolver, &current_module, &mut dispatch)
                .expect("canonical native surface must import during checking");
        }
        ensure_core_object_type_tests(store, declarations, &mut dispatch);

        #[cfg(feature = "perf-observability")]
        if let Some(span) = native_span {
            span.finish(telos_observability::PerfOutcome::Success);
        }
        #[cfg(feature = "perf-observability")]
        let initialize_span = perf
            .collects_details()
            .then(|| perf.span(telos_observability::PerfPhase::CheckerContextInitialize));
        let context = Self::new_with_dispatch(store, hierarchy, resolver, declarations, dispatch, current_module);
        #[cfg(feature = "perf-observability")]
        if let Some(span) = initialize_span {
            span.finish(telos_observability::PerfOutcome::Success);
        }
        context
    }

    /// Borrow the exact native-only authority, not the evolving workspace dispatch.
    pub(crate) fn new_with_scoped_native_dispatch(
        store: &'a mut TypeStore,
        hierarchy: &'a dyn TypeHierarchy,
        resolver: &'a dyn TypeResolver,
        name_resolver: &dyn TypeResolver,
        declarations: &'a DeclarationTypeTable,
        current_module: ModuleId,
        cache: Option<&'a mut NativeCheckingContextCache<'_>>,
    ) -> Self {
        if let Some(cache) = cache.filter(|cache| cache.enabled) {
            assert!(std::ptr::eq(declarations, cache.declarations));
            let dispatch = cache.dispatch(store, name_resolver, &current_module);
            Self::new_with_dispatch_ref(store, hierarchy, resolver, declarations, dispatch, current_module)
        } else {
            Self::new(store, hierarchy, resolver, declarations, current_module)
        }
    }

    pub fn new_with_dispatch(
        store: &'a mut TypeStore,
        hierarchy: &'a dyn TypeHierarchy,
        resolver: &'a dyn TypeResolver,
        declarations: &'a DeclarationTypeTable,
        dispatch: SurfaceDispatchResolver,
        current_module: ModuleId,
    ) -> Self {
        let mut dispatch = dispatch;
        ensure_core_object_type_tests(store, declarations, &mut dispatch);
        let semantic_dependencies = Rc::new(RefCell::new(BTreeSet::new()));
        let semantic_observations = Rc::new(RefCell::new(BTreeMap::new()));
        let member_surfaces = Some(dispatch.surfaces().clone());
        Self {
            store,
            hierarchy: TrackingTypeHierarchy::new(hierarchy, declarations, semantic_dependencies.clone())
                .with_observations(semantic_observations.clone(), None)
                .with_member_surfaces(member_surfaces),
            resolver: TrackingTypeResolver::new(resolver, semantic_dependencies.clone()).with_observations(semantic_observations.clone()),
            declarations,
            current_module,
            caller_package: None,
            access_topology: None,
            phase: EvaluationPhase::Runtime,
            execution_mode: crate::attribute_analysis::AttributeExecutionMode::Debug,
            module_binding_dependencies: BTreeMap::new(),
            seeded_module_value_origins: BTreeMap::new(),
            module_initializer_constant_ids: BTreeMap::new(),
            module_value_bindings: None,
            current_class: None,
            current_side: DispatchSide::Instance,
            current_callable: None,
            current_body_owner: None,
            imported_source_bindings: BTreeMap::new(),
            observed_import_phases: BTreeMap::new(),
            current_constructor_owner: None,
            current_static_body_owner: None,
            type_level_binding_overrides: BTreeMap::new(),
            static_iteration_path: Vec::new(),
            static_iteration_products: Default::default(),
            internal_failure_policy: InternalFailurePolicy::Contain,
            control: CheckerControl::default(),
            expected_return: None,
            expected_closure_return: None,
            expected_kinded_return: None,
            stable_record_row_lacks: HashSet::new(),
            scopes: vec![HashMap::new()],
            flow: FlowState::new(),
            is_flow_probe: false,
            normal_return_exits: Vec::new(),
            throw_exit_flows: Vec::new(),
            binding_history: BTreeMap::new(),
            binding_phases: BTreeMap::new(),
            loop_frames: Vec::new(),
            body_id: BodyId(0),
            next_local_expr_id: 0,
            next_diagnostic_cause: 0,
            next_analysis_incident: 0,
            next_binding_id: 0,
            expressions: ExpressionAnalysisIndex::new(),
            unresolved_lexical_names: BTreeMap::new(),
            checked_static_applications: Vec::new(),
            checked_callable_static_applications: BTreeMap::new(),
            checked_static_constructions: BTreeMap::new(),
            checked_static_type_member_projections: BTreeMap::new(),
            for_iteration_lanes: Default::default(),
            static_iteration_lanes: Default::default(),
            positional_expansions: Default::default(),
            known_invalid_positional_expansions: Default::default(),
            type_tests: Default::default(),
            existential_coercions: Default::default(),
            opens_throw_operand: false,
            handler_binders: Vec::new(),
            reached_statements: Default::default(),
            skipped_unreachable_statements: Default::default(),
            sequence_literals: Default::default(),
            tuple_constructions: Default::default(),
            sequence_publication: Default::default(),
            call_publication_owners: BTreeMap::new(),
            explicit_method_type_arguments: BTreeMap::new(),
            deferred_applications: BTreeMap::new(),
            associated_resolutions: crate::checker::associated::AssociatedResolutionIndex::new(),
            callable_reference_resolutions: crate::checker::associated::CallableReferenceResolutionIndex::new(),
            family_applications: crate::checker::associated::FamilyApplicationResolutionIndex::new(),
            match_resolutions: crate::match_semantics::MatchResolutionIndex::new(),
            pattern_site_resolutions: crate::match_semantics::PatternSiteResolutionIndex::new(),
            match_test_resolutions: crate::match_semantics::MatchTestResolutionIndex::new(),
            proof_predicates: BTreeMap::new(),
            explanations: crate::explain::ExplanationArena::new(),
            expression_owners: Vec::new(),
            expression_owned_causes: BTreeMap::new(),
            resolved_callables: BTreeMap::new(),
            resolved_conditional_dispatches: BTreeMap::new(),
            resolved_conditional_capabilities: BTreeMap::new(),
            resolved_alternate_conditional_capabilities: BTreeMap::new(),
            resolved_trait_dispatches: BTreeMap::new(),
            resolved_trait_dispatch_candidates: BTreeMap::new(),
            ambiguous_trait_requirements: BTreeMap::new(),
            call_dependency_frames: Vec::new(),
            flow_graph: None,
            dependencies: BTreeSet::new(),
            semantic_dependencies,
            semantic_observations,
            relation_observation_conflict: Rc::new(RefCell::new(None)),
            observation_db: None,
            field_signatures: None,
            field_lifecycle: None,
            constructor_initializations: None,
            class_instantiation: None,
            callable_signatures: None,
            constructor_parent_owner: None,
            constructor_super_required: false,
            constructor_super_prologue_allowed: false,
            constructor_super_call_seen: false,
            constructor_super_initializer: None,
            in_ensures_contract: false,
            data_table: None,
            enum_table: None,
            associated_table: None,
            trait_surface: None,
            conformance_semantics: None,
            trait_surface_handle: Default::default(),
            surface_reads: Default::default(),
            trait_surface_table: None,
            dispatch: DispatchAccess::Owned(dispatch),
            generic_evidence: crate::generic_evidence::GenericEvidenceEnvironment::empty(),
            ambient_constraints: Vec::new(),
            receiver_value_override: None,
            instance_self_override: None,
            receiver_context: ReceiverContext::None,
            core_ids: CoreDeclarationIds::default(),
            rigids: RigidArena::new(),
            active_local_constraints: Vec::new(),
            active_case_witness: None,
            active_selector_refinements: Vec::new(),
            local_binding_types: BTreeMap::new(),
            checked_case_result_bindings: BTreeMap::new(),
            checked_pack_local_aliases: BTreeMap::new(),
            closure_capture_frames: Vec::new(),

            diagnostics: Vec::new(),
            module_routes: HashMap::new(),
            analysis_incidents: BTreeMap::new(),
            terminal_status: None,
            control_terminal: crate::checker::analysis::AnalysisControlTerminal::None,
            inference_contexts: BTreeMap::new(),
            next_inference_context_id: 0,
            inference_frames: Vec::new(),
            symbolic_inference_results: BTreeMap::new(),
            call_specializations: BTreeMap::new(),
            staged_case_call_arguments: BTreeMap::new(),
            checked_case_call_transfers: BTreeMap::new(),
            staged_call_boundaries: BTreeMap::new(),
            call_boundaries: BTreeMap::new(),
            staged_caller_surfaces: BTreeMap::new(),
            staged_actual_scalar_arguments: BTreeMap::new(),
            staged_checked_pack_arguments: BTreeMap::new(),
            consumed_proof_dependencies: RefCell::new(Default::default()),
        }
    }

    pub fn new_with_dispatch_ref(
        store: &'a mut TypeStore,
        hierarchy: &'a dyn TypeHierarchy,
        resolver: &'a dyn TypeResolver,
        declarations: &'a DeclarationTypeTable,
        dispatch: &'a SurfaceDispatchResolver,
        current_module: ModuleId,
    ) -> Self {
        Self::new_with_dispatch_ref_and_control(store, hierarchy, resolver, declarations, dispatch, current_module, CheckerControl::default())
    }

    pub fn new_with_dispatch_ref_and_control(
        store: &'a mut TypeStore,
        hierarchy: &'a dyn TypeHierarchy,
        resolver: &'a dyn TypeResolver,
        declarations: &'a DeclarationTypeTable,
        dispatch: &'a SurfaceDispatchResolver,
        current_module: ModuleId,
        control: CheckerControl,
    ) -> Self {
        let semantic_dependencies = Rc::new(RefCell::new(BTreeSet::new()));
        let semantic_observations = Rc::new(RefCell::new(BTreeMap::new()));
        Self {
            store,
            hierarchy: TrackingTypeHierarchy::new(hierarchy, declarations, semantic_dependencies.clone())
                .with_observations(semantic_observations.clone(), None)
                .with_member_surfaces(Some(dispatch.surfaces().clone())),
            resolver: TrackingTypeResolver::new(resolver, semantic_dependencies.clone()).with_observations(semantic_observations.clone()),
            declarations,
            current_module,
            caller_package: None,
            access_topology: None,
            phase: EvaluationPhase::Runtime,
            execution_mode: crate::attribute_analysis::AttributeExecutionMode::Debug,
            module_binding_dependencies: BTreeMap::new(),
            seeded_module_value_origins: BTreeMap::new(),
            module_initializer_constant_ids: BTreeMap::new(),
            module_value_bindings: None,
            current_class: None,
            current_side: DispatchSide::Instance,
            current_callable: None,
            current_body_owner: None,
            imported_source_bindings: BTreeMap::new(),
            observed_import_phases: BTreeMap::new(),
            current_constructor_owner: None,
            current_static_body_owner: None,
            type_level_binding_overrides: BTreeMap::new(),
            static_iteration_path: Vec::new(),
            static_iteration_products: Default::default(),
            internal_failure_policy: InternalFailurePolicy::Contain,
            control,
            expected_return: None,
            expected_closure_return: None,
            expected_kinded_return: None,
            stable_record_row_lacks: HashSet::new(),
            scopes: vec![HashMap::new()],
            flow: FlowState::new(),
            is_flow_probe: false,
            normal_return_exits: Vec::new(),
            throw_exit_flows: Vec::new(),
            binding_history: BTreeMap::new(),
            binding_phases: BTreeMap::new(),
            loop_frames: Vec::new(),
            body_id: BodyId(0),
            next_local_expr_id: 0,
            next_diagnostic_cause: 0,
            next_analysis_incident: 0,
            next_binding_id: 0,
            expressions: ExpressionAnalysisIndex::new(),
            unresolved_lexical_names: BTreeMap::new(),
            checked_static_applications: Vec::new(),
            checked_callable_static_applications: BTreeMap::new(),
            checked_static_constructions: BTreeMap::new(),
            checked_static_type_member_projections: BTreeMap::new(),
            for_iteration_lanes: Default::default(),
            static_iteration_lanes: Default::default(),
            positional_expansions: Default::default(),
            known_invalid_positional_expansions: Default::default(),
            type_tests: Default::default(),
            existential_coercions: Default::default(),
            opens_throw_operand: false,
            handler_binders: Vec::new(),
            reached_statements: Default::default(),
            skipped_unreachable_statements: Default::default(),
            sequence_literals: Default::default(),
            tuple_constructions: Default::default(),
            sequence_publication: Default::default(),
            call_publication_owners: BTreeMap::new(),
            explicit_method_type_arguments: BTreeMap::new(),
            deferred_applications: BTreeMap::new(),
            associated_resolutions: crate::checker::associated::AssociatedResolutionIndex::new(),
            callable_reference_resolutions: crate::checker::associated::CallableReferenceResolutionIndex::new(),
            family_applications: crate::checker::associated::FamilyApplicationResolutionIndex::new(),
            match_resolutions: crate::match_semantics::MatchResolutionIndex::new(),
            pattern_site_resolutions: crate::match_semantics::PatternSiteResolutionIndex::new(),
            match_test_resolutions: crate::match_semantics::MatchTestResolutionIndex::new(),
            proof_predicates: BTreeMap::new(),
            explanations: crate::explain::ExplanationArena::new(),
            expression_owners: Vec::new(),
            expression_owned_causes: BTreeMap::new(),
            resolved_callables: BTreeMap::new(),
            resolved_conditional_dispatches: BTreeMap::new(),
            resolved_conditional_capabilities: BTreeMap::new(),
            resolved_alternate_conditional_capabilities: BTreeMap::new(),
            resolved_trait_dispatches: BTreeMap::new(),
            resolved_trait_dispatch_candidates: BTreeMap::new(),
            ambiguous_trait_requirements: BTreeMap::new(),
            call_dependency_frames: Vec::new(),
            flow_graph: None,
            dependencies: BTreeSet::new(),
            semantic_dependencies,
            semantic_observations,
            relation_observation_conflict: Rc::new(RefCell::new(None)),
            observation_db: None,
            field_signatures: None,
            field_lifecycle: None,
            constructor_initializations: None,
            class_instantiation: None,
            callable_signatures: None,
            constructor_parent_owner: None,
            constructor_super_required: false,
            constructor_super_prologue_allowed: false,
            constructor_super_call_seen: false,
            constructor_super_initializer: None,
            in_ensures_contract: false,
            data_table: None,
            enum_table: None,
            associated_table: None,
            trait_surface: None,
            conformance_semantics: None,
            trait_surface_handle: Default::default(),
            surface_reads: Default::default(),
            trait_surface_table: None,
            dispatch: DispatchAccess::Borrowed(dispatch),
            generic_evidence: crate::generic_evidence::GenericEvidenceEnvironment::empty(),
            ambient_constraints: Vec::new(),
            receiver_value_override: None,
            instance_self_override: None,
            receiver_context: ReceiverContext::None,
            core_ids: CoreDeclarationIds::default(),
            rigids: RigidArena::new(),
            active_local_constraints: Vec::new(),
            active_case_witness: None,
            active_selector_refinements: Vec::new(),
            local_binding_types: BTreeMap::new(),
            checked_case_result_bindings: BTreeMap::new(),
            checked_pack_local_aliases: BTreeMap::new(),
            closure_capture_frames: Vec::new(),
            diagnostics: Vec::new(),
            module_routes: HashMap::new(),
            analysis_incidents: BTreeMap::new(),
            terminal_status: None,
            control_terminal: crate::checker::analysis::AnalysisControlTerminal::None,
            inference_contexts: BTreeMap::new(),
            next_inference_context_id: 0,
            inference_frames: Vec::new(),
            symbolic_inference_results: BTreeMap::new(),
            call_specializations: BTreeMap::new(),
            staged_case_call_arguments: BTreeMap::new(),
            checked_case_call_transfers: BTreeMap::new(),
            staged_call_boundaries: BTreeMap::new(),
            call_boundaries: BTreeMap::new(),
            staged_caller_surfaces: BTreeMap::new(),
            staged_actual_scalar_arguments: BTreeMap::new(),
            staged_checked_pack_arguments: BTreeMap::new(),
            consumed_proof_dependencies: RefCell::new(Default::default()),
        }
    }

    pub fn with_resolver<'b>(&'b mut self, resolver: &'b dyn TypeResolver) -> CheckingContext<'b> {
        CheckingContext {
            store: self.store,
            hierarchy: TrackingTypeHierarchy::new(self.hierarchy.inner, self.declarations, self.semantic_dependencies.clone())
                .with_observations(self.semantic_observations.clone(), self.observation_db)
                .with_authority(self.hierarchy.authority)
                .with_member_surfaces(self.hierarchy.member_surfaces.clone())
                .with_callable_signatures(self.hierarchy.callable_signatures),
            resolver: self.resolver.with_inner(resolver),
            declarations: self.declarations,
            current_module: self.current_module.clone(),
            caller_package: self.caller_package.clone(),
            access_topology: self.access_topology,
            phase: self.phase,
            execution_mode: self.execution_mode,
            module_binding_dependencies: self.module_binding_dependencies.clone(),
            seeded_module_value_origins: self.seeded_module_value_origins.clone(),
            module_initializer_constant_ids: self.module_initializer_constant_ids.clone(),
            module_value_bindings: self.module_value_bindings,
            current_class: self.current_class.clone(),
            current_side: self.current_side,
            current_callable: self.current_callable.clone(),
            current_body_owner: self.current_body_owner.clone(),
            imported_source_bindings: self.imported_source_bindings.clone(),
            observed_import_phases: self.observed_import_phases.clone(),
            current_constructor_owner: self.current_constructor_owner.clone(),
            current_static_body_owner: self.current_static_body_owner.clone(),
            type_level_binding_overrides: self.type_level_binding_overrides.clone(),
            static_iteration_path: self.static_iteration_path.clone(),
            static_iteration_products: self.static_iteration_products.clone(),
            internal_failure_policy: self.internal_failure_policy,
            control: self.control.clone(),
            expected_return: self.expected_return.clone(),
            expected_closure_return: self.expected_closure_return.clone(),
            expected_kinded_return: self.expected_kinded_return,
            stable_record_row_lacks: self.stable_record_row_lacks.clone(),
            scopes: self.scopes.clone(),
            flow: self.flow.clone(),
            is_flow_probe: self.is_flow_probe,
            normal_return_exits: self.normal_return_exits.clone(),
            throw_exit_flows: self.throw_exit_flows.clone(),
            binding_history: self.binding_history.clone(),
            binding_phases: self.binding_phases.clone(),
            loop_frames: self.loop_frames.clone(),
            body_id: self.body_id,
            next_local_expr_id: self.next_local_expr_id,
            next_diagnostic_cause: self.next_diagnostic_cause,
            next_analysis_incident: self.next_analysis_incident,
            next_binding_id: self.next_binding_id,
            expressions: self.expressions.clone(),
            unresolved_lexical_names: self.unresolved_lexical_names.clone(),
            checked_static_applications: self.checked_static_applications.clone(),
            checked_callable_static_applications: self.checked_callable_static_applications.clone(),
            checked_static_constructions: self.checked_static_constructions.clone(),
            checked_static_type_member_projections: self.checked_static_type_member_projections.clone(),
            for_iteration_lanes: self.for_iteration_lanes.clone(),
            static_iteration_lanes: self.static_iteration_lanes.clone(),
            positional_expansions: self.positional_expansions.clone(),
            known_invalid_positional_expansions: self.known_invalid_positional_expansions.clone(),
            type_tests: self.type_tests.clone(),
            existential_coercions: self.existential_coercions.clone(),
            opens_throw_operand: self.opens_throw_operand,
            handler_binders: self.handler_binders.clone(),
            reached_statements: self.reached_statements.clone(),
            skipped_unreachable_statements: self.skipped_unreachable_statements.clone(),
            sequence_literals: self.sequence_literals.clone(),
            tuple_constructions: self.tuple_constructions.clone(),
            sequence_publication: self.sequence_publication.clone(),
            call_publication_owners: self.call_publication_owners.clone(),
            explicit_method_type_arguments: self.explicit_method_type_arguments.clone(),
            deferred_applications: self.deferred_applications.clone(),
            associated_resolutions: self.associated_resolutions.clone(),
            callable_reference_resolutions: self.callable_reference_resolutions.clone(),
            family_applications: self.family_applications.clone(),
            match_resolutions: self.match_resolutions.clone(),
            pattern_site_resolutions: self.pattern_site_resolutions.clone(),
            match_test_resolutions: self.match_test_resolutions.clone(),
            proof_predicates: self.proof_predicates.clone(),
            explanations: self.explanations.clone(),
            expression_owners: self.expression_owners.clone(),
            expression_owned_causes: self.expression_owned_causes.clone(),
            resolved_callables: self.resolved_callables.clone(),
            resolved_conditional_dispatches: self.resolved_conditional_dispatches.clone(),
            resolved_conditional_capabilities: self.resolved_conditional_capabilities.clone(),
            resolved_alternate_conditional_capabilities: self.resolved_alternate_conditional_capabilities.clone(),
            resolved_trait_dispatches: self.resolved_trait_dispatches.clone(),
            resolved_trait_dispatch_candidates: self.resolved_trait_dispatch_candidates.clone(),
            ambiguous_trait_requirements: self.ambiguous_trait_requirements.clone(),
            call_dependency_frames: self.call_dependency_frames.clone(),
            flow_graph: self.flow_graph.clone(),
            dependencies: self.dependencies.clone(),
            semantic_dependencies: self.semantic_dependencies.clone(),
            semantic_observations: self.semantic_observations.clone(),
            relation_observation_conflict: self.relation_observation_conflict.clone(),
            observation_db: self.observation_db,
            field_signatures: self.field_signatures,
            field_lifecycle: self.field_lifecycle,
            constructor_initializations: self.constructor_initializations,
            class_instantiation: self.class_instantiation,
            callable_signatures: self.callable_signatures,
            constructor_parent_owner: self.constructor_parent_owner.clone(),
            constructor_super_required: self.constructor_super_required,
            constructor_super_prologue_allowed: self.constructor_super_prologue_allowed,
            constructor_super_call_seen: self.constructor_super_call_seen,
            constructor_super_initializer: self.constructor_super_initializer.clone(),
            in_ensures_contract: self.in_ensures_contract,
            data_table: self.data_table,
            enum_table: self.enum_table,
            associated_table: self.associated_table,
            trait_surface: self.trait_surface,
            conformance_semantics: self.conformance_semantics,
            trait_surface_handle: Default::default(),
            surface_reads: self.surface_reads.clone(),
            trait_surface_table: self.trait_surface_table,
            dispatch: DispatchAccess::Borrowed(self.dispatch.get()),
            generic_evidence: self.generic_evidence.clone(),
            ambient_constraints: self.ambient_constraints.clone(),
            receiver_value_override: self.receiver_value_override,
            instance_self_override: self.instance_self_override,
            receiver_context: self.receiver_context.clone(),
            core_ids: self.core_ids.clone(),
            rigids: self.rigids.clone(),
            active_local_constraints: self.active_local_constraints.clone(),
            active_case_witness: self.active_case_witness.clone(),
            active_selector_refinements: self.active_selector_refinements.clone(),
            local_binding_types: self.local_binding_types.clone(),
            checked_case_result_bindings: self.checked_case_result_bindings.clone(),
            checked_pack_local_aliases: self.checked_pack_local_aliases.clone(),
            closure_capture_frames: self.closure_capture_frames.clone(),

            diagnostics: Vec::new(),
            module_routes: HashMap::new(),

            analysis_incidents: self.analysis_incidents.clone(),
            terminal_status: self.terminal_status.clone(),
            control_terminal: self.control_terminal.clone(),
            inference_contexts: self.inference_contexts.clone(),
            next_inference_context_id: self.next_inference_context_id,
            inference_frames: self.inference_frames.clone(),
            symbolic_inference_results: self.symbolic_inference_results.clone(),
            call_specializations: self.call_specializations.clone(),
            staged_case_call_arguments: self.staged_case_call_arguments.clone(),
            checked_case_call_transfers: self.checked_case_call_transfers.clone(),
            staged_call_boundaries: self.staged_call_boundaries.clone(),
            call_boundaries: self.call_boundaries.clone(),
            staged_caller_surfaces: self.staged_caller_surfaces.clone(),
            staged_actual_scalar_arguments: self.staged_actual_scalar_arguments.clone(),
            staged_checked_pack_arguments: self.staged_checked_pack_arguments.clone(),
            consumed_proof_dependencies: RefCell::new(self.consumed_proof_dependencies.borrow().clone()),
        }
    }

    /// Supplies the canonical package identity for the current caller module.
    pub fn set_caller_package(&mut self, package: ModuleId) {
        self.caller_package = Some(package);
    }

    pub fn set_access_topology(&mut self, topology: &'a telos_modules::topology::ModuleTopology) {
        self.access_topology = Some(topology);
    }

    /// Attaches canonical checked value facts for module imports and qualified
    /// module exports.
    pub(crate) fn attach_module_value_bindings(
        &mut self,
        bindings: &'a crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>,
    ) {
        self.module_value_bindings = Some(bindings);
    }

    /// Seeds the current module's already checked values plus selective
    /// imports into a callable body's outer scope.
    pub(crate) fn seed_linked_module_import_values(
        &mut self,
        linked_module: &telos_modules::linker::LinkedModule,
        bindings: &crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>,
    ) {
        self.seed_current_module_values(bindings);
        self.seed_linked_import_values(linked_module, bindings);
    }

    /// Seeds the current module's already checked top-level values into a
    /// callable body's outer scope.
    pub(crate) fn seed_current_module_values(
        &mut self,
        bindings: &crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>,
    ) {
        if let Some(index) = bindings.get(&self.current_module).cloned() {
            for (name, fact) in index.visible_bindings() {
                if fact.symbol.module != self.current_module {
                    continue;
                }
                self.declare_module_value_binding(name.to_owned(), &fact.state, fact.phase, fact.symbol.clone(), None);
            }
        }
    }

    /// Seeds only selective imports from the canonical linked target.
    ///
    /// Top-level module rechecking must use this form: its local declarations
    /// are about to be checked from source and seeding their already checked
    /// facts would redeclare every local binding in the same lexical scope.
    pub(crate) fn seed_linked_import_values(
        &mut self,
        linked_module: &telos_modules::linker::LinkedModule,
        bindings: &crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>,
    ) {
        for (local_name, import_id) in &linked_module.bindings.imports {
            let Some(telos_modules::linker::LinkedReadSpec::Binding(symbol)) = linked_module.linked_reads.get(import_id.0 as usize) else {
                continue;
            };
            let Some(fact) = bindings.get(&symbol.module).and_then(|index| index.get(symbol)) else {
                continue;
            };
            let mut state = fact.state.clone();
            state.mutable = state.mutable && linked_module.bindings.import_writes.contains_key(&**local_name);
            self.declare_module_value_binding(local_name.to_string(), &state, fact.phase, symbol.clone(), Some(*import_id));
        }
    }

    pub(crate) fn record_import_phase(&mut self, id: &telos_modules::identity::SourceImportBindingId, phase: telos_modules::graph::DependencyPhase) {
        self.observed_import_phases
            .entry(id.clone())
            .and_modify(|p| *p = p.join(phase))
            .or_insert(phase);
    }

    pub(crate) fn seed_symbolic_module_import_values(
        &mut self,
        semantic_module: &telos_modules::linker::SemanticLinkedModule,
        linked_module: &telos_modules::linker::LinkedModule,
        bindings: &crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>,
    ) {
        for import_binding in semantic_module.imports.bindings.values() {
            let telos_modules::linker::SymbolicImportTarget::Binding {
                ref symbol,
                access: telos_modules::interface::ModuleBindingAccess::Get,
                ..
            } = import_binding.target
            else {
                continue;
            };
            let Some(fact) = bindings.get(&symbol.module).and_then(|index| index.get(symbol)) else {
                continue;
            };
            let local_name = import_binding.local_name.to_string();
            let import_id = linked_module
                .bindings
                .imports
                .get(local_name.as_str())
                .copied()
                .expect("symbolic imported binding must have a linked import slot");
            assert!(
                matches!(
                    linked_module.linked_reads.get(import_id.0 as usize),
                    Some(telos_modules::linker::LinkedReadSpec::Binding(linked_symbol)) if linked_symbol == symbol
                ),
                "symbolic imported binding slot must resolve to the same canonical symbol"
            );
            self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::LinkedName(
                self.current_module.clone(),
                local_name.clone(),
            ));
            self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ModuleStaticBindings(symbol.module.clone()));
            let mut state = fact.state.clone();
            let setter_imported = telos_common::selector::Selector::setter(&local_name)
                .ok()
                .and_then(|setter| semantic_module.imports.capability(&local_name, &setter))
                .is_some_and(|cap| {
                    matches!(
                        cap.target,
                        telos_modules::linker::SymbolicImportTarget::Binding {
                            access: telos_modules::interface::ModuleBindingAccess::Set,
                            ..
                        }
                    )
                });
            state.mutable = state.mutable && setter_imported;
            if let BindingDeclarationResult::Inserted(binding_id) =
                self.declare_module_value_binding(local_name, &state, fact.phase, symbol.clone(), Some(import_id))
            {
                self.imported_source_bindings.insert(binding_id, import_binding.id.clone());
            }
        }
    }

    /// Seeds the current module's checked top-level values and its symbolic
    /// imports into a callable body's outer scope.
    pub(crate) fn seed_symbolic_module_values(
        &mut self,
        semantic_module: &telos_modules::linker::SemanticLinkedModule,
        linked_module: &telos_modules::linker::LinkedModule,
        bindings: &crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>,
    ) {
        self.seed_current_module_values(bindings);
        self.seed_symbolic_module_import_values(semantic_module, linked_module, bindings);
    }

    /// Resolves `module_alias.public_name` as an exported *value*, routing through
    /// exact Getter route authority.
    pub(crate) fn resolve_module_export_value(&self, module_alias: &str, public_name: &str) -> Option<ValueSemanticFact> {
        self.record_semantic_dependency(SemanticDependency::LinkedName(self.current_module.clone(), module_alias.to_owned()));
        let module = self.resolver.resolve_module_alias(&self.current_module, module_alias)?;
        let selector = telos_common::selector::Selector::getter(public_name).ok()?;
        let route = match self.resolver.resolve_module_route(&module, &selector) {
            ModuleRouteResolution::AvailablePresent(route) => route,
            ModuleRouteResolution::Unavailable | ModuleRouteResolution::AvailableAbsent => return None,
        };
        let symbol = match &route.target {
            telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol, .. } => symbol.clone(),
            _ => return None,
        };
        let bindings = self.module_value_bindings?;
        let fact = bindings.get(&symbol.module)?.get(&symbol)?;
        self.record_semantic_dependency(SemanticDependency::ModuleStaticBindings(symbol.module.clone()));
        Some(ValueSemanticFact {
            knowledge: fact.state.current.clone(),
            denotation: fact.state.denotation.clone(),
        })
    }

    pub(crate) fn resolve_imported_capability(
        &self,
        name: &str,
        selector: &telos_common::selector::Selector,
    ) -> Option<telos_modules::linker::SymbolicImportBinding> {
        self.resolver.resolve_imported_capability(&self.current_module, name, selector)
    }

    pub(crate) fn resolve_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
        self.resolver.resolve_module_route(module, selector)
    }

    pub(crate) fn resolve_internal_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
        self.resolver.resolve_internal_module_route(module, selector)
    }

    pub(crate) fn module_binding_fact(
        &self,
        module: &ModuleId,
        symbol: &telos_modules::linker::SymbolId,
    ) -> Option<&crate::module_bindings::ModuleBindingFact> {
        self.module_value_bindings
            .and_then(|bindings| bindings.get(module))
            .and_then(|index| index.get(symbol))
    }

    /// Projects the current checker scope into the shared access relation.
    pub fn access_context(&self) -> AccessContext {
        AccessContext::with_provenance(
            self.current_class.clone(),
            self.current_callable.clone(),
            Some(self.current_module.clone()),
            self.caller_package.clone(),
            Some(self.current_module.project),
        )
    }

    pub(crate) fn declaration_member_is_accessible(&self, owner: &DeclarationId, visibility: Visibility) -> bool {
        let declaration_package = self.access_topology.map(|topology| topology.owning_package(&owner.module));
        is_member_accessible(visibility, owner, declaration_package.as_ref(), &self.access_context(), &self.hierarchy)
    }

    pub(crate) fn data_constructor_is_accessible(&self, data_info: &crate::data_semantics::DataInfo) -> bool {
        self.declaration_member_is_accessible(&data_info.owner, data_info.constructor.visibility)
    }

    /// Checks whether a nominal data component is observable to the current viewer:
    /// slot-only components (`_name`) are never observable, and synthesized getters
    /// respect their declared visibility on `owner`.
    pub(crate) fn data_component_is_visible(&self, owner: &DeclarationId, component: &crate::data_semantics::DataComponentSemantic) -> bool {
        if !component.is_projectable() {
            return false;
        }
        let Ok(selector) = telos_common::selector::Selector::getter(component.local_name.as_ref()) else {
            return false;
        };
        if let Some(surfaces) = self.hierarchy.member_surfaces()
            && let Some(surface) = surfaces.get(owner)
            && let Some(visibility) = surface.get_callable_visibility(DispatchSide::Instance, &selector)
        {
            return self.declaration_member_is_accessible(owner, visibility);
        }
        true
    }

    fn dispatch_is_accessible(&self, resolved: &ResolvedDispatch) -> bool {
        let Some(owner) = resolved
            .trait_dispatch
            .as_ref()
            .map(|site| match site {
                crate::trait_dispatch::TraitDispatchSite::Evidenced(selection) => selection.requirement.owner.clone(),
                crate::trait_dispatch::TraitDispatchSite::Assumed(selection) => selection.requirement.owner.clone(),
                crate::trait_dispatch::TraitDispatchSite::HeaderAssumed { coordinate, .. } => coordinate.requirement.owner.clone(),
                crate::trait_dispatch::TraitDispatchSite::AbstractRequirement { requirement } => requirement.owner.clone(),
                crate::trait_dispatch::TraitDispatchSite::Existential(selection) => selection.requirement.owner.clone(),
            })
            .or_else(|| resolved.callable.try_declaration_owner().cloned())
        else {
            return true;
        };
        self.declaration_member_is_accessible(&owner, resolved.visibility)
    }

    fn authorize_dispatch(&self, mut resolved: ResolvedDispatch) -> ResolvedDispatch {
        resolved.access_denied = !self.dispatch_is_accessible(&resolved);
        resolved
    }

    /// Checks a candidate without committing solver, flow, rigid or publication
    /// state. Dependency reads and budget/cancellation remain shared. A unique
    /// winner must subsequently be checked through the live application path.
    pub(crate) fn run_candidate_probe<T>(&mut self, run: impl FnOnce(&mut CheckingContext<'_>) -> T) -> T {
        let resolver = self.resolver.inner;
        let mut probe = self.with_resolver(resolver);
        probe.inference_contexts = probe
            .inference_contexts
            .iter()
            .map(|(id, session)| (*id, Rc::new(RefCell::new(session.borrow().fork()))))
            .collect();
        let deferred = probe.resolver.deferred_static_definitions.borrow().clone();
        probe.resolver.deferred_static_definitions = Rc::new(RefCell::new(deferred));
        let result = run(&mut probe);
        let dependencies = probe.dependencies.clone();
        drop(probe);
        self.dependencies.extend(dependencies);
        result
    }

    /// Runs a speculative flow probe in an isolated child context.
    /// Child-local products (diagnostics, derivations, callable exits, expressions,
    /// dependencies) are discarded while the canonical TypeStore is updated monotonically
    /// and CheckerControl budget/cancellation are shared.
    pub fn run_flow_probe<T>(&mut self, entry: FlowState, run: impl FnOnce(&mut CheckingContext<'_>) -> T) -> FlowProbeResult<T> {
        let mut probe = CheckingContext::new_with_dispatch_ref_and_control(
            self.store,
            self.hierarchy.inner(),
            self.resolver.inner(),
            self.declarations,
            self.dispatch.get(),
            self.current_module.clone(),
            self.control.clone(),
        );

        probe.caller_package = self.caller_package.clone();
        probe.access_topology = self.access_topology;
        probe.phase = self.phase;
        probe.current_static_body_owner = self.current_static_body_owner.clone();
        probe.type_level_binding_overrides = self.type_level_binding_overrides.clone();
        probe.static_iteration_path = self.static_iteration_path.clone();
        // Flow probes publish only the targeted static-iteration sidecar. All
        // other child products remain isolated as before.
        probe.static_iteration_products = Default::default();
        probe.module_binding_dependencies = self.module_binding_dependencies.clone();
        probe.seeded_module_value_origins = self.seeded_module_value_origins.clone();
        probe.module_initializer_constant_ids = self.module_initializer_constant_ids.clone();
        probe.module_value_bindings = self.module_value_bindings;
        probe.current_class = self.current_class.clone();
        probe.current_side = self.current_side;
        probe.current_callable = self.current_callable.clone();
        probe.current_body_owner = self.current_body_owner.clone();
        // A probe analyzes code of the same body, so it sees the same where-clause
        // assumptions; without them a forwarded `I |= Trait` cannot be discharged.
        probe.generic_evidence = self.generic_evidence.clone();
        probe.expected_return = self.expected_return.clone();
        probe.expected_kinded_return = self.expected_kinded_return;
        probe.stable_record_row_lacks = self.stable_record_row_lacks.clone();
        probe.scopes = self.scopes.clone();
        probe.flow = entry;
        probe.is_flow_probe = true;
        probe.body_id = self.body_id;
        probe.field_signatures = self.field_signatures;
        probe.field_lifecycle = self.field_lifecycle;
        probe.data_table = self.data_table;
        probe.enum_table = self.enum_table;
        probe.associated_table = self.associated_table;
        probe.trait_surface = self.trait_surface;
        probe.conformance_semantics = self.conformance_semantics;
        probe.binding_history = self.binding_history.clone();
        probe.binding_phases = self.binding_phases.clone();
        probe.next_binding_id = self.next_binding_id;
        probe.next_local_expr_id = self.next_local_expr_id;
        probe.next_diagnostic_cause = self.next_diagnostic_cause;
        probe.next_analysis_incident = self.next_analysis_incident;
        probe.inference_contexts = self.inference_contexts.clone();
        probe.next_inference_context_id = self.next_inference_context_id;
        probe.inference_frames = self.inference_frames.clone();
        probe.sequence_publication = self.sequence_publication.probe();
        probe.symbolic_inference_results = self.symbolic_inference_results.clone();
        probe.rigids = self.rigids.clone();
        probe.active_local_constraints = self.active_local_constraints.clone();
        probe.active_case_witness = self.active_case_witness.clone();
        probe.active_selector_refinements = self.active_selector_refinements.clone();
        probe.local_binding_types = self.local_binding_types.clone();
        probe.closure_capture_frames = self.closure_capture_frames.clone();

        let value = run(&mut probe);
        if let Some(conflict) = probe.relation_observation_conflict.borrow().clone() {
            self.relation_observation_conflict.borrow_mut().get_or_insert(conflict);
        }
        let flow = probe.flow;
        let static_iteration_products = std::mem::take(&mut probe.static_iteration_products);
        self.rigids = probe.rigids;
        self.control_terminal.record(probe.control_terminal);
        if let Some(status) = probe.terminal_status {
            self.record_terminal_status(status);
        }

        FlowProbeResult {
            value,
            flow,
            static_iteration_products,
        }
    }

    pub fn alloc_binding(&mut self) -> BindingId {
        let id = self.next_binding_id;
        self.next_binding_id += 1;
        BindingId(id)
    }

    pub fn charge_step(&self) -> Result<(), BudgetReport> {
        self.control.charge_step()
    }

    /// Records that the checker analyzes `statement`. A statement analyzed in any
    /// pass is never published as unreachable, even if an earlier pass skipped it.
    pub(crate) fn record_statement_reached(&mut self, statement: &telos_ast::ast::Statement) {
        let range = statement.range();
        self.reached_statements.insert(range);
        if let Some(products) = self.active_static_iteration_products_mut() {
            products.unreachable_statements.remove(&range);
        }
    }

    /// Records statements the checker skips because control flow cannot reach them.
    pub(crate) fn record_statements_skipped_as_unreachable(&mut self, statements: &[telos_ast::ast::Statement]) {
        if let Some(products) = self.active_static_iteration_products_mut() {
            products.unreachable_statements.extend(statements.iter().map(telos_ast::ast::Statement::range));
        } else {
            self.skipped_unreachable_statements
                .extend(statements.iter().map(telos_ast::ast::Statement::range));
        }
    }

    /// Records a brace-less branch expression the checker reached, keyed by
    /// its range just as an expression statement is.
    pub(crate) fn record_expression_reached(&mut self, expr: &telos_ast::ast::Expr) {
        let range = expr.range();
        self.reached_statements.insert(range);
        if let Some(products) = self.active_static_iteration_products_mut() {
            products.unreachable_statements.remove(&range);
        }
    }

    /// Records a brace-less branch expression control flow cannot reach.
    pub(crate) fn record_expression_skipped_as_unreachable(&mut self, expr: &telos_ast::ast::Expr) {
        if let Some(products) = self.active_static_iteration_products_mut() {
            products.unreachable_statements.insert(expr.range());
        } else {
            self.skipped_unreachable_statements.insert(expr.range());
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.control.is_cancelled()
    }

    pub fn current_flow_summary(&self) -> crate::checker::analysis::FlowStateSummary {
        let bindings = self
            .flow
            .bindings
            .iter()
            .map(|(binding, state)| {
                (
                    *binding,
                    crate::checker::analysis::FlowBindingSummary {
                        knowledge: state.current.clone(),
                        contract: state.contract.clone(),
                        consistency: state.consistency.clone(),
                        mutable: state.mutable,
                        initialization: state.initialization,
                    },
                )
            })
            .collect();
        crate::checker::analysis::FlowStateSummary {
            bindings,
            fields: self
                .flow
                .fields
                .iter()
                .map(|(field, state)| {
                    (
                        field.clone(),
                        crate::checker::analysis::FlowFieldSummary {
                            contract: state.contract.clone(),
                            current: state.current.clone(),
                            initialization: state.initialization,
                            validity: state.validity.clone(),
                            causal_invalidity: state.causal_invalidity,
                        },
                    )
                })
                .collect(),

            fact_count: self.flow.facts.len(),
        }
    }

    pub fn record_return_exit(&mut self, fact: crate::checker::analysis::NormalReturnFact) {
        self.normal_return_exits.push(fact);
        self.flow.mark_unreachable();
    }

    #[allow(dead_code)]
    pub(crate) fn record_throw_exit(&mut self) {
        self.record_throw_exit_and_terminate();
    }

    pub(crate) fn record_throw_exit_and_terminate(&mut self) {
        self.throw_exit_flows.push(self.current_flow_summary());
        self.flow.mark_unreachable();
    }

    pub(crate) fn has_intrinsic_member_context(&self) -> bool {
        if let Some(callable) = &self.current_callable {
            return callable.try_declaration_owner().is_none_or(|owner| owner.name.as_ref() != "<main>");
        }
        !matches!(self.receiver_context, ReceiverContext::None)
    }

    pub(crate) fn record_bottom_intrinsic_and_terminate(&mut self, intrinsic: crate::bottom_intrinsic::BottomIntrinsic) {
        match intrinsic {
            crate::bottom_intrinsic::BottomIntrinsic::Unimplemented | crate::bottom_intrinsic::BottomIntrinsic::Unsupported => {
                self.throw_exit_flows.push(self.current_flow_summary());
            }
            crate::bottom_intrinsic::BottomIntrinsic::Unreachable => {}
        }
        self.flow.mark_unreachable();
    }

    pub(crate) fn record_break_and_terminate(&mut self) {
        self.record_break();
        self.flow.mark_unreachable();
    }

    pub(crate) fn record_continue_and_terminate(&mut self) {
        self.record_continue();
        self.flow.mark_unreachable();
    }

    pub fn normal_return_exits(&self) -> &[crate::checker::analysis::NormalReturnFact] {
        &self.normal_return_exits
    }

    pub(crate) fn take_normal_return_exits(&mut self) -> Vec<crate::checker::analysis::NormalReturnFact> {
        std::mem::take(&mut self.normal_return_exits)
    }

    pub(crate) fn solve_inference(&mut self, session: &mut crate::checker::inference::InferenceCoordinator) -> crate::checker::inference::InferenceOutcome {
        session.solve_with_control(self.store, &self.hierarchy, &self.control)
    }

    pub(crate) fn propagate_inference(
        &mut self,
        session: &mut crate::checker::inference::InferenceCoordinator,
    ) -> Result<(), Box<crate::checker::inference::InferenceOutcome>> {
        self.propagate_and_normalize_inference(session, None)
    }

    fn propagate_and_normalize_inference(
        &mut self,
        session: &mut crate::checker::inference::InferenceCoordinator,
        frame: Option<crate::checker::inference::InferenceFrameId>,
    ) -> Result<(), Box<crate::checker::inference::InferenceOutcome>> {
        let empty_surfaces = crate::traits::TraitSurfaceTable::new();
        const MAX_ASSOCIATED_INFERENCE_ITERATIONS: usize = 16;
        for _ in 0..MAX_ASSOCIATED_INFERENCE_ITERATIONS {
            let inference_result = {
                let evidence = if CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty() {
                    std::borrow::Cow::Owned(self.generic_evidence.with_branch_assumptions(&self.flow.proofs))
                } else {
                    std::borrow::Cow::Borrowed(&self.generic_evidence)
                };
                let inference_hierarchy = InferenceTypeHierarchy {
                    inner: &self.hierarchy,
                    evidence: evidence.as_ref(),
                };
                session.propagate_with_control(self.store, &inference_hierarchy, &self.control)
            };
            match inference_result {
                Ok(_) => {
                    let mut progress = false;
                    let mut used_goals = std::collections::BTreeSet::new();
                    // Keep inference on lexical evidence until D7 escape
                    // validation is complete. Preserve the old branch overlay
                    // behind the same explicit gate for later reactivation.
                    let evidence = if CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty() {
                        self.generic_evidence.with_branch_assumptions(&self.flow.proofs)
                    } else {
                        self.generic_evidence.clone()
                    };
                    let mut consulted = std::collections::BTreeSet::new();
                    let mut norm_terminal: Option<crate::checker::inference::InferenceOutcome> = None;
                    let norm_progress = {
                        let mut budget = self.control.budget.borrow_mut();
                        let mut norm_context = crate::types::ProjectionNormalizationContext::new(
                            crate::types::ProjectionNormalizationMode::Generic {
                                evidence: &evidence,
                                conformance_index: self.conformance_semantics.map(|cs| cs.conformance_index),
                                witness_plans: self.conformance_semantics.map(|cs| cs.witness_plans),
                                trait_surfaces: self.conformance_semantics.map(|cs| cs.trait_surfaces).unwrap_or(&empty_surfaces),
                                derived_rules: self.conformance_semantics.map(|cs| cs.derived_conformance_rules),
                                declarations: self.declarations,
                                hierarchy: self.hierarchy.inner(),
                            },
                            &mut budget,
                            &self.control.cancellation,
                        )
                        .with_used_proof_goals(&mut used_goals)
                        .with_consulted_conformances(&mut consulted);
                        session.extract_and_normalize_projections(self.store, |store, ty| {
                            if norm_terminal.is_some() {
                                return None;
                            }
                            match crate::types::normalize_type(store, ty, &mut norm_context) {
                                crate::types::projection::ProjectionNormalizationResult::Cancelled => {
                                    norm_terminal = Some(crate::checker::inference::InferenceOutcome::Cancelled);
                                    None
                                }
                                crate::types::projection::ProjectionNormalizationResult::BudgetExceeded(report) => {
                                    norm_terminal = Some(crate::checker::inference::InferenceOutcome::BudgetExceeded(report));
                                    None
                                }
                                other => other.type_id(),
                            }
                        })
                    };
                    self.record_consulted_conformances(consulted);
                    for key in used_goals {
                        self.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key });
                    }
                    if let Some(terminal) = norm_terminal {
                        match &terminal {
                            crate::checker::inference::InferenceOutcome::Cancelled => {
                                self.record_terminal_status(AnalysisStatus::Cancelled);
                            }
                            crate::checker::inference::InferenceOutcome::BudgetExceeded(report) => {
                                self.record_terminal_status(AnalysisStatus::BudgetExceeded(report.clone()));
                            }
                            _ => {}
                        }
                        return Err(Box::new(terminal));
                    }
                    match norm_progress {
                        Ok(changed) => {
                            if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                                eprintln!(
                                    "inference frame {:?}: projection rewrite changed={changed} residual={:?}",
                                    frame,
                                    session.residual_obligations()
                                );
                            }
                            // Rewrites, including reflexive equalities with no
                            // new binding, require a canonical residual retry.
                            progress |= changed;
                        }
                        Err(failure) => {
                            return Err(Box::new(session.failure_outcome(failure, None, None)));
                        }
                    }
                    if !progress {
                        break;
                    }
                }
                Err(outcome) => return Err(outcome),
            }
        }
        Ok(())
    }

    pub(crate) fn solve_inference_in_frame(
        &mut self,
        session: &mut crate::checker::inference::InferenceCoordinator,
        frame: crate::checker::inference::InferenceFrameId,
    ) -> crate::checker::inference::InferenceOutcome {
        if let Err(outcome) = self.propagate_and_normalize_inference(session, Some(frame)) {
            return *outcome;
        }
        if let Err(outcome) = session.refute_settled_pack_lane_relations(self.store, &self.hierarchy, &self.control) {
            return *outcome;
        }
        session.finish_frame(frame)
    }

    /// Creates one query-local inference graph and its root application frame.
    pub(crate) fn create_inference_context(&mut self) -> (crate::checker::inference::InferenceContextId, crate::checker::inference::InferenceFrameId) {
        let mut context = crate::checker::inference::InferenceContextId(self.next_inference_context_id);
        while self.inference_contexts.contains_key(&context) {
            self.next_inference_context_id = self.next_inference_context_id.saturating_add(1);
            context = crate::checker::inference::InferenceContextId(self.next_inference_context_id);
        }
        self.next_inference_context_id = self.next_inference_context_id.saturating_add(1);
        let mut session = crate::checker::inference::InferenceCoordinator::new();
        let frame = session.root_frame();
        self.inference_contexts.insert(context, Rc::new(RefCell::new(session)));
        self.sequence_publication
            .register(super::sequence_publication::PublicationOwner(context, frame), None);
        (context, frame)
    }

    /// Returns a cloneable handle to an active query-local inference graph.
    pub(crate) fn inference_session(
        &self,
        context: crate::checker::inference::InferenceContextId,
    ) -> Option<Rc<RefCell<crate::checker::inference::InferenceCoordinator>>> {
        self.inference_contexts.get(&context).cloned()
    }

    /// Begins a child application frame in an existing query-local graph.
    pub(crate) fn begin_inference_frame(
        &mut self,
        context: crate::checker::inference::InferenceContextId,
        parent: crate::checker::inference::InferenceFrameId,
    ) -> Option<crate::checker::inference::InferenceFrameId> {
        let session = self.inference_contexts.get(&context)?.clone();
        let session_state = session.borrow();
        if session_state.frame_is_closed(parent) || (parent.0 != 0 && session_state.frame_parent(parent).is_none()) {
            return None;
        }
        drop(session_state);
        let frame = session.borrow_mut().begin_frame(Some(parent));
        self.sequence_publication.register(
            super::sequence_publication::PublicationOwner(context, frame),
            Some(super::sequence_publication::PublicationOwner(context, parent)),
        );
        Some(frame)
    }

    pub(crate) fn current_inference_frame(
        &self,
        context: crate::checker::inference::InferenceContextId,
    ) -> Option<crate::checker::inference::InferenceFrameId> {
        self.inference_frames
            .iter()
            .rev()
            .find_map(|(active_context, frame)| (*active_context == context).then_some(*frame))
    }

    pub(crate) fn push_inference_frame(&mut self, context: crate::checker::inference::InferenceContextId, frame: crate::checker::inference::InferenceFrameId) {
        self.inference_frames.push((context, frame));
    }

    pub(crate) fn pop_inference_frame(&mut self, context: crate::checker::inference::InferenceContextId, frame: crate::checker::inference::InferenceFrameId) {
        if let Some(index) = self
            .inference_frames
            .iter()
            .rposition(|(active_context, active_frame)| *active_context == context && *active_frame == frame)
        {
            self.inference_frames.remove(index);
        }
    }

    pub(crate) fn publish_symbolic_inference_result(&mut self, expression: ExpressionId, result: crate::checker::typed_expr::SymbolicInferenceResult) {
        self.symbolic_inference_results.insert(expression, result);
    }

    pub(crate) fn take_symbolic_inference_result(&mut self, expression: ExpressionId) -> Option<crate::checker::typed_expr::SymbolicInferenceResult> {
        self.symbolic_inference_results.remove(&expression)
    }

    /// Drops a completed query-local graph. No solver-local identity survives
    /// this boundary into snapshots or other durable semantic products.
    pub(crate) fn finish_inference_context(&mut self, context: crate::checker::inference::InferenceContextId) {
        self.sequence_publication.dispose(context, &mut self.sequence_literals);
        self.sequence_publication.flush_tuples(&mut self.tuple_constructions);
        self.sequence_publication.flush_tuple_lookups(&mut self.expressions);
        self.deferred_applications.retain(|owner, _| owner.0 != context);
        self.inference_contexts.remove(&context);
    }

    pub(crate) fn sequence_dependencies(&self) -> super::sequence_publication::PublicationDependencies {
        self.current_expression_id()
            .and_then(|expression| self.sequence_publication.expression_dependencies.get(&expression))
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn stage_sequence(
        &mut self,
        resolution: super::analysis::SequenceLiteralResolution,
        mut dependencies: super::sequence_publication::PublicationDependencies,
    ) {
        dependencies.extend(self.sequence_dependencies());
        self.sequence_publication.stage(resolution, dependencies, &mut self.sequence_literals);
    }

    pub(crate) fn stage_tuple_construction(
        &mut self,
        resolution: super::analysis::TupleConstructionResolution,
        mut dependencies: super::sequence_publication::PublicationDependencies,
    ) {
        dependencies.extend(self.sequence_dependencies());
        self.sequence_publication.stage_tuple(resolution, dependencies, &mut self.tuple_constructions);
    }

    pub(crate) fn sequence_local_resolution(&self, expression: ExpressionId) -> Option<&super::analysis::SequenceLiteralResolution> {
        self.sequence_literals
            .get(&expression)
            .or_else(|| self.sequence_publication.local_resolution(expression))
    }

    pub(crate) fn reject_sequence_literal_expression(&mut self, expression: ExpressionId) {
        self.sequence_publication.discard_sequence_literal(expression);
        self.sequence_literals
            .remove_source(&expression)
            .expect("checking context sequence products are source mutable");
    }

    pub(crate) fn reject_sequence_expression(&mut self, expression: ExpressionId) {
        self.sequence_publication.discard_expression(expression);
        if let Some(analysis) = self
            .expressions
            .get_source_mut(&expression)
            .expect("checking context expression products are source mutable")
        {
            analysis.tuple_at_source_observation = None;
            analysis.actual_scalar_arguments = None;
            analysis.checked_pack_arguments = None;
        }
        self.sequence_literals
            .remove_source(&expression)
            .expect("checking context sequence products are source mutable");
        // Tuple construction evidence is another successful checked-expression
        // product. If the owning expression is later invalidated by contextual
        // checking, it must not survive as detached portable/lowering authority.
        self.tuple_constructions
            .remove_source(&expression)
            .expect("checking context Tuple construction products are source mutable");
    }

    pub(crate) fn reject_all_sequence_products(&mut self) {
        let expressions = self
            .sequence_literals
            .keys()
            .chain(self.tuple_constructions.keys())
            .chain(self.expressions.iter().filter_map(|(id, analysis)| {
                (analysis.tuple_at_source_observation.is_some() || analysis.actual_scalar_arguments.is_some() || analysis.checked_pack_arguments.is_some())
                    .then_some(id)
            }))
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        for expression in expressions {
            self.reject_sequence_expression(expression);
        }
        let contexts = self.inference_contexts.keys().copied().collect::<Vec<_>>();
        for context in contexts {
            self.finish_inference_context(context);
        }
    }

    pub(crate) fn accept_sequence_owner(&mut self, owner: super::sequence_publication::PublicationOwner) -> Result<(), AnalysisStatus> {
        // An outstanding call needs its own bindings and proofs even when
        // its arguments contain no literal. Wait for the outer frame before
        // finishing deferred children so a rejected ancestor publishes none.
        let root = self.sequence_publication.is_root(owner);
        let needs_products = self.sequence_publication.requires_owner(owner);
        let requirements = self
            .deferred_applications
            .values()
            .filter(|requirements| {
                let required = if requirements.deferred.is_some() { root } else { needs_products };
                required && !self.sequence_publication.rejected(&requirements.owner) && self.sequence_publication.depends_on(requirements.owner, owner)
            })
            .cloned()
            .collect::<Vec<_>>();
        let mut completed = Vec::new();
        for requirements in &requirements {
            match requirements.validate(self) {
                Ok(Some(call)) => completed.push((requirements.expression, call)),
                Ok(None) => {}
                Err(status) => {
                    self.reject_sequence_owner(owner);
                    if matches!(status, AnalysisStatus::Blocked(_)) {
                        self.emit_diagnostic(SemanticDiagnostic::error_in(
                            self.current_module.clone(),
                            crate::diagnostic::DiagnosticCode::GenericInferenceUnderconstrained,
                            "required generic application is not ready for construction publication",
                            requirements.range,
                        ));
                    }
                    if let Some(expression) = self
                        .expressions
                        .get_source_mut(&requirements.expression)
                        .expect("checking context expression products are source mutable")
                    {
                        if let AnalysisStatus::Invalid(cause) = status {
                            expression.causal_invalidity = expression.causal_invalidity.join(super::causal::CausalInvalidity::One(cause));
                        }
                        expression.status = status.clone();
                    }
                    if !status.allows_sequence_publication() {
                        self.reject_sequence_expression(requirements.expression);
                    }
                    self.record_terminal_status(status.clone());
                    return Err(status);
                }
            }
        }
        for (id, call) in completed {
            if let Some(expression) = self
                .expressions
                .get_source_mut(&id)
                .expect("checking context expression products are source mutable")
            {
                expression.call_specialization = call.specialization;
                if let Some(result) = call.result
                    && matches!(
                        expression.knowledge,
                        TypeKnowledge::Unknown(UnknownReason::UnderconstrainedTypeVariable | UnknownReason::InferenceBlocked)
                    )
                {
                    expression.knowledge = result;
                }
            }
        }
        // Readiness validation completes for every required child before any
        // terminal owner receipt can flush a product into the committed map.
        for requirements in requirements {
            if requirements.deferred.is_some() {
                self.deferred_applications.remove(&requirements.owner);
            }
            self.sequence_publication.locally_ready(requirements.owner, &mut self.sequence_literals);
            self.sequence_publication.flush_tuples(&mut self.tuple_constructions);
            self.sequence_publication.flush_tuple_lookups(&mut self.expressions);
        }
        self.sequence_publication.locally_ready(owner, &mut self.sequence_literals);
        self.sequence_publication.flush_tuples(&mut self.tuple_constructions);
        self.sequence_publication.flush_tuple_lookups(&mut self.expressions);
        Ok(())
    }

    pub(crate) fn reject_sequence_owner(&mut self, owner: super::sequence_publication::PublicationOwner) {
        self.sequence_publication.reject(owner, &mut self.sequence_literals);
        self.sequence_publication.flush_tuples(&mut self.tuple_constructions);
        self.sequence_publication.flush_tuple_lookups(&mut self.expressions);
        self.deferred_applications.remove(&owner);
    }

    pub(crate) fn finish_call_sequence_publication(&mut self, status: &mut AnalysisStatus, causal: super::causal::CausalInvalidity) {
        let Some(expression) = self.current_expression_id() else {
            return;
        };
        let owners = self.call_publication_owners.remove(&expression).unwrap_or_default();
        for (owner, owns_context) in owners {
            let readiness = self.deferred_applications.get(&owner);
            // A separate dynamic argument does not invalidate a solved literal.
            // Owner validation still requires completed frames, materialized
            // substitutions and independent proof of the result.
            if status.allows_sequence_publication() && matches!(causal, super::causal::CausalInvalidity::Clean) && readiness.is_some() {
                if readiness.is_some_and(|requirements| requirements.deferred.is_none()) {
                    if let Err(failure) = self.accept_sequence_owner(owner) {
                        self.call_specializations.remove(&expression);
                        *status = failure;
                    }
                }
            } else {
                self.reject_sequence_owner(owner);
            }
            if owns_context {
                self.finish_inference_context(owner.0);
            }
        }
    }

    pub(crate) fn record_sequence_dependencies(&mut self, dependencies: &super::sequence_publication::PublicationDependencies) {
        if let Some(expression) = self.current_expression_id() {
            self.sequence_publication
                .expression_dependencies
                .entry(expression)
                .or_default()
                .extend(dependencies.iter().copied());
        }
    }

    /// Durable artifacts cannot be marked ready while executable facts still
    /// await an owner decision. Existing source errors remain the primary cause.
    pub(crate) fn ensure_sequence_publication_settled(&mut self, range: SourceRange) -> bool {
        if !self.sequence_publication.has_pending() {
            return true;
        }
        if !self
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == crate::diagnostic::DiagnosticSeverity::Error)
        {
            self.publish_analysis_incident("sequence construction reached artifact extraction with an unsettled inference owner");
            self.emit_diagnostic(SemanticDiagnostic::error_in(
                self.current_module.clone(),
                crate::diagnostic::DiagnosticCode::AnalysisInternalFailure,
                "sequence construction inference has not completed",
                range,
            ));
        }
        let contexts = self.inference_contexts.keys().copied().collect::<Vec<_>>();
        for context in contexts {
            self.finish_inference_context(context);
        }
        false
    }

    pub fn alloc_expression_id(&mut self) -> ExpressionId {
        let local = LocalExpressionId(self.next_local_expr_id);
        self.next_local_expr_id += 1;
        ExpressionId::new(self.body_id, local)
    }

    /// Allocates a monotonic diagnostic cause independent of expression IDs.
    pub fn alloc_diagnostic_cause(&mut self) -> crate::identity::DiagnosticCauseId {
        let cause = crate::identity::DiagnosticCauseId(self.next_diagnostic_cause);
        self.next_diagnostic_cause = self.next_diagnostic_cause.saturating_add(1);
        cause
    }

    pub fn push_expression_owner(&mut self, id: ExpressionId) {
        self.expression_owners.push(id);
    }

    /// Records the exact use site of a failed ordinary lexical lookup without
    /// turning a provisional unknown into a diagnostic immediately.
    pub(crate) fn record_unresolved_lexical_name(&mut self, name: &str, source: SourceRange) {
        if let Some(expression) = self.current_expression_id() {
            self.unresolved_lexical_names.insert(expression, (name.into(), source));
        }
    }

    /// Materializes resolver-owned lexical misses only when this body crosses
    /// into final executable authority. Explanation ancestry identifies
    /// dependent unknown expressions so one source occurrence owns one error.
    pub(crate) fn finalize_unresolved_lexical_names(&mut self, required: &BTreeSet<ExpressionId>) {
        let pending = self
            .unresolved_lexical_names
            .iter()
            .filter(|(expression, _)| required.contains(expression))
            .map(|(expression, (name, source))| (*expression, name.clone(), *source))
            .collect::<Vec<_>>();
        let mut roots = BTreeMap::new();

        for (expression, name, source) in pending {
            let is_live_lexical_miss = self.expressions.get(&expression).is_some_and(|analysis| {
                (analysis.status.is_ready()
                    || matches!(
                        &analysis.status,
                        AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(
                            UnknownReason::UnresolvedName(actual)
                        )) if actual == &name
                    ))
                    && matches!(analysis.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean)
                    && matches!(&analysis.knowledge, TypeKnowledge::Unknown(UnknownReason::UnresolvedName(actual)) if actual == &name)
            });
            if !is_live_lexical_miss {
                continue;
            }

            let cause = self.emit_diagnostic(SemanticDiagnostic::error_in(
                self.current_module.clone(),
                crate::diagnostic::DiagnosticCode::NameUnresolved,
                format!("unresolved name `{name}`"),
                source,
            ));
            let Some(cause) = cause else { continue };
            if let Some(analysis) = self
                .expressions
                .get_source_mut(&expression)
                .expect("checking context expressions are source mutable")
            {
                analysis.status = AnalysisStatus::Invalid(cause);
                analysis.causal_invalidity = analysis.causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                if let Some(explanation) = analysis.explanation {
                    roots.insert(explanation, (name, cause));
                }
            }
        }

        if roots.is_empty() {
            return;
        }

        let dependents = self
            .expressions
            .iter()
            .filter_map(|(expression, analysis)| {
                if !required.contains(expression)
                    || !analysis.status.is_ready()
                    || !matches!(analysis.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean)
                {
                    return None;
                }
                let TypeKnowledge::Unknown(UnknownReason::UnresolvedName(name)) = &analysis.knowledge else {
                    return None;
                };
                Some((*expression, name.clone(), analysis.explanation))
            })
            .collect::<Vec<_>>();

        for (expression, name, explanation) in dependents {
            let Some(explanation) = explanation else { continue };
            let mut pending = vec![explanation];
            let mut visited = BTreeSet::new();
            let mut causes = BTreeSet::new();
            while let Some(explanation) = pending.pop() {
                if !visited.insert(explanation) {
                    continue;
                }
                if let Some((root_name, cause)) = roots.get(&explanation)
                    && root_name == &name
                {
                    causes.insert(*cause);
                    continue;
                }
                if let Some(node) = self.explanations.get(explanation) {
                    pending.extend(node.parents.iter().copied());
                }
            }
            if causes.is_empty() {
                continue;
            }

            let mut causes = causes.into_iter();
            let first = causes.next().expect("non-empty lexical root set");
            if let Some(analysis) = self
                .expressions
                .get_source_mut(&expression)
                .expect("checking context expressions are source mutable")
            {
                analysis.status = AnalysisStatus::Invalid(first);
                analysis.causal_invalidity = analysis.causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(first));
                for cause in causes {
                    analysis.causal_invalidity = analysis.causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                }
            }
        }
    }

    pub fn current_expression_id(&self) -> Option<ExpressionId> {
        self.expression_owners.last().copied()
    }

    pub(crate) fn with_case_call_transfer_context<R>(
        &mut self,
        context: super::expression::CaseCallTransferContext,
        operation: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let previous = self.active_case_witness.as_mut().map(|witness| witness.replace_transfer_context(context));
        let result = operation(self);
        if let (Some(previous), Some(witness)) = (previous, self.active_case_witness.as_mut()) {
            witness.replace_transfer_context(previous);
        }
        result
    }

    pub(crate) fn note_case_call_transfer_expression(&mut self, expression: ExpressionId) {
        let closure_depth = self.closure_capture_depth();
        if let Some(witness) = self.active_case_witness.as_mut() {
            witness.note_initializer_root(expression, closure_depth);
        }
    }

    /// Runs a dispatch probe while keeping semantic dependency tracking active,
    /// without mutating expression-level dispatch slots on the enclosing
    /// expression (e.g., when probing multiple candidates of a pattern Family).
    pub(crate) fn probe_without_expression_recording<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::take(&mut self.expression_owners);
        let result = f(self);
        self.expression_owners = saved;
        result
    }

    pub(crate) fn record_checked_static_application(
        &mut self,
        source_range: SourceRange,
        target: DeclarationId,
        signature: crate::static_definition::StaticDefinitionSignature,
        arguments: Box<[crate::static_definition::CheckedStaticApplicationArgument]>,
    ) -> Option<crate::static_definition::StaticApplicationId> {
        let expression = self.current_expression_id()?;
        let Some(body) = self.current_static_body_owner.clone() else {
            if self.current_callable.is_some() && matches!(signature.result_domain, crate::static_domain::StaticValueDomain::ValueType(_)) {
                self.checked_callable_static_applications.insert(
                    expression,
                    crate::static_definition::CheckedCallableStaticApplication {
                        source_range,
                        target,
                        signature,
                        arguments,
                    },
                );
            }
            return None;
        };
        let ordinal = u32::try_from(self.checked_static_applications.len()).ok()?;
        let id = crate::static_definition::StaticApplicationId { body, ordinal };
        self.checked_static_applications.push(crate::static_definition::CheckedStaticApplication {
            id: id.clone(),
            expression,
            source_range,
            target,
            signature,
            arguments,
        });
        Some(id)
    }

    pub(crate) fn record_checked_static_construction(&mut self, construction: crate::static_definition::CheckedStaticConstruction) {
        self.checked_static_constructions.insert(construction.expression, construction);
    }

    pub(crate) fn expression_id_for_static_range(&self, range: telos_common::range::SourceRange) -> Option<ExpressionId> {
        let mut matches = self.expressions.iter().filter_map(|(id, analysis)| (analysis.range == range).then_some(*id));
        let expression = matches.next()?;
        matches.next().is_none().then_some(expression)
    }

    pub(crate) fn trait_dispatch_candidates_for_current_expression(&self) -> Option<&[crate::trait_dispatch::TraitEvidencedMemberCandidate]> {
        self.current_expression_id()
            .and_then(|id| self.resolved_trait_dispatch_candidates.get(&id))
            .map(Box::as_ref)
    }

    /// Requirements recorded for an ambiguous generic or abstract trait send
    /// at the current expression.
    pub(crate) fn ambiguous_trait_requirements_for_current_expression(&self) -> Option<&[crate::traits::TraitRequirementId]> {
        self.current_expression_id()
            .and_then(|id| self.ambiguous_trait_requirements.get(&id))
            .map(Box::as_ref)
    }

    fn record_ambiguous_trait_requirements<'m>(&mut self, members: impl IntoIterator<Item = &'m crate::traits::TraitSurfaceMember>) {
        if let Some(expression) = self.current_expression_id() {
            let requirements = members.into_iter().map(|member| member.requirement.clone()).collect();
            self.ambiguous_trait_requirements.insert(expression, requirements);
        }
    }

    pub fn resolved_callable_for_current_expression(&self) -> Option<CallableId> {
        self.current_expression_id().and_then(|id| self.resolved_callables.get(&id).cloned())
    }

    pub(crate) fn record_explicit_callable_selection(&mut self, callable: &CallableId) {
        self.dependencies.insert(callable.clone());
        if let Some(expression) = self.current_expression_id() {
            self.resolved_callables.insert(expression, callable.clone());
        }
    }

    pub(crate) fn seed_stable_record_row_lacks(&mut self, facts: impl IntoIterator<Item = crate::checker::row_inference::StableRecordRowLack>) {
        for fact in facts {
            self.stable_record_row_lacks.insert((fact.parameter, fact.field));
        }
    }

    pub(crate) fn stable_record_row_lacks(&self, parameter: crate::types::id::TypeParameterId, field: &crate::field_key::FieldKey) -> bool {
        self.stable_record_row_lacks
            .iter()
            .any(|(candidate, key)| *candidate == parameter && key == field)
    }

    pub(crate) fn owning_cause_for_current_expression(&self) -> Option<DiagnosticCauseId> {
        self.current_expression_id().and_then(|id| self.expression_owned_causes.get(&id).copied())
    }

    pub(crate) fn begin_call_causal_capture(&mut self) {
        self.call_dependency_frames.push(CallDependencyFrame::default());
    }

    pub(crate) fn record_call_dependency(
        &mut self,
        causal_invalidity: crate::checker::causal::CausalInvalidity,
        explanation: Option<crate::identity::ExplanationId>,
    ) {
        if let Some(frame) = self.call_dependency_frames.last_mut() {
            frame.causal_invalidity = frame.causal_invalidity.join(causal_invalidity);
            if let Some(explanation) = explanation {
                if !frame.explanations.contains(&explanation) {
                    frame.explanations.push(explanation);
                }
            }
        }
    }

    pub(crate) fn record_call_status(&mut self, status: AnalysisStatus) {
        if matches!(status, AnalysisStatus::Ready) {
            return;
        }
        if std::env::var_os("TELOS_DEBUG_TY").is_some() {
            eprintln!(
                "[CALLSTATUS] {status:?} {}",
                std::backtrace::Backtrace::force_capture()
                    .to_string()
                    .lines()
                    .filter(|l| l.contains("telos_semantic::checker"))
                    .take(6)
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
        }
        if let Some(frame) = self.call_dependency_frames.last_mut() {
            if frame.status.as_ref().is_none_or(|current| status.precedence() > current.precedence()) {
                frame.status = Some(status);
            }
        } else {
            self.record_terminal_status(status);
        }
    }

    pub(crate) fn record_call_local_type(&mut self, ty: TypeId, local_type: LocalType) {
        if let Some(frame) = self.call_dependency_frames.last_mut() {
            if !frame.local_types.iter().any(|(existing, local)| *existing == ty && *local == local_type) {
                frame.local_types.push((ty, local_type));
            }
        }
    }

    pub(crate) fn call_status_is_recorded(&self) -> bool {
        self.call_dependency_frames.last().is_some_and(|frame| frame.status.is_some())
    }

    /// Returns `true` when the active call frame recorded a non-executable status
    /// (unlike `DynamicBoundary` and `Blocked`, which still compile and need their call specialization).
    pub(crate) fn call_status_blocks_specialization(&self) -> bool {
        self.call_dependency_frames.last().is_some_and(|frame| {
            frame
                .status
                .as_ref()
                .is_some_and(|status| !matches!(status, AnalysisStatus::DynamicBoundary(_) | AnalysisStatus::Blocked(_)))
        })
    }

    pub(crate) fn current_call_explanations(&self) -> Vec<crate::identity::ExplanationId> {
        self.call_dependency_frames.last().map(|frame| frame.explanations.clone()).unwrap_or_default()
    }

    /// Checks `sub <: sup` using the caller's shared resource control,
    /// recording any operational terminal on `self`.
    pub(crate) fn check_subtype_with_control(&mut self, sub: TypeId, sup: TypeId) -> RelationOutcome {
        let authority = crate::types::relation::RelationAuthorityKey {
            store_id: self.store.id(),
            variance_epoch: self.store.variance_epoch(),
            hierarchy_token: self.hierarchy.relation_generation,
            assumptions_token: 0,
        };
        let outcome = check_tracked_subtype(
            self.store,
            &self.hierarchy,
            sub,
            sup,
            authority,
            &self.semantic_dependencies,
            &self.semantic_observations,
            &self.relation_observation_conflict,
            &self.control,
        );
        self.record_relation_terminal(&outcome);
        outcome
    }

    pub(crate) fn record_relation_terminal(&mut self, outcome: &RelationOutcome) {
        match outcome {
            RelationOutcome::Cancelled => self.record_terminal_status(AnalysisStatus::Cancelled),
            RelationOutcome::BudgetExceeded(report) => self.record_terminal_status(AnalysisStatus::BudgetExceeded(report.clone())),
            RelationOutcome::InternalFailure(message) => {
                self.publish_analysis_incident(message.clone());
            }
            _ => {}
        }
    }

    pub(crate) fn record_terminal_status(&mut self, status: AnalysisStatus) {
        if matches!(status, AnalysisStatus::Ready) {
            return;
        }
        self.control_terminal
            .record(crate::checker::analysis::AnalysisControlTerminal::from_analysis_status(&status));
        if self.terminal_status.as_ref().is_none_or(|current| status.precedence() > current.precedence()) {
            self.terminal_status = Some(status);
        }
    }

    /// Promotes a callable body status using the centralized operational-terminal
    /// precedence (`InternalFailure > Cancelled > BudgetExceeded > status`).
    pub(crate) fn promote_callable_status(
        &self,
        status: crate::checker::analysis::CallableAnalysisStatus,
    ) -> (
        crate::checker::analysis::CallableAnalysisStatus,
        crate::checker::analysis::AnalysisControlTerminal,
    ) {
        use crate::checker::analysis::{AnalysisControlTerminal, CallableAnalysisStatus};
        match &self.control_terminal {
            AnalysisControlTerminal::InternalFailure(incident) => (
                CallableAnalysisStatus::InternalFailure(*incident),
                AnalysisControlTerminal::InternalFailure(*incident),
            ),
            AnalysisControlTerminal::Cancelled => (CallableAnalysisStatus::Cancelled, AnalysisControlTerminal::Cancelled),
            AnalysisControlTerminal::BudgetExceeded(report) => {
                (CallableAnalysisStatus::BudgetExceeded, AnalysisControlTerminal::BudgetExceeded(report.clone()))
            }
            AnalysisControlTerminal::None => (status, AnalysisControlTerminal::None),
        }
    }

    pub(crate) fn apply_flow_predicate(&mut self, predicate: &crate::checker::flow::TrustedFlowPredicate) -> crate::checker::flow::PredicateTransfer {
        let prior_parent = predicate
            .predicate
            .binding()
            .and_then(|binding| self.flow.get_binding(binding))
            .and_then(|state| state.explanation);
        let hierarchy = &self.hierarchy;
        let outcome = self.control.relation(|budget, cancel| {
            crate::checker::flow::transfer::apply_predicate_with_control(&mut self.flow, predicate, self.store, hierarchy, budget, cancel)
        });
        match &outcome {
            crate::checker::flow::PredicateTransfer::Unchanged => {}
            crate::checker::flow::PredicateTransfer::Cancelled => {
                self.record_terminal_status(AnalysisStatus::Cancelled);
            }
            crate::checker::flow::PredicateTransfer::BudgetExceeded(report) => {
                self.record_terminal_status(AnalysisStatus::BudgetExceeded(report.clone()));
            }
            crate::checker::flow::PredicateTransfer::InternalFailure(message) => {
                let incident = self.publish_analysis_incident(message.clone());
                self.record_terminal_status(AnalysisStatus::InternalFailure(incident));
            }
            crate::checker::flow::PredicateTransfer::Contradiction { .. } => {
                self.flow.mark_unreachable();
            }
            crate::checker::flow::PredicateTransfer::Refined(applied) => {
                let predicate_kind = match &predicate.predicate {
                    crate::checker::flow::FlowPredicate::IsInstance { .. } => crate::explain::PredicateKind::IsInstance,
                    crate::checker::flow::FlowPredicate::IsNotInstance { .. } => crate::explain::PredicateKind::IsNotInstance,
                    crate::checker::flow::FlowPredicate::IsNil { .. } => crate::explain::PredicateKind::IsNil,
                    crate::checker::flow::FlowPredicate::NotNil { .. } => crate::explain::PredicateKind::NotNil,
                    crate::checker::flow::FlowPredicate::Equal { .. } | crate::checker::flow::FlowPredicate::EqualLiteral { .. } => {
                        crate::explain::PredicateKind::EqualLiteral
                    }
                    crate::checker::flow::FlowPredicate::NotEqual { .. } | crate::checker::flow::FlowPredicate::NotEqualLiteral { .. } => {
                        crate::explain::PredicateKind::NotEqualLiteral
                    }
                    crate::checker::flow::FlowPredicate::OrderedPredicate { .. } => crate::explain::PredicateKind::Ordered,
                    crate::checker::flow::FlowPredicate::Truthy { .. } | crate::checker::flow::FlowPredicate::Understands { .. } => {
                        crate::explain::PredicateKind::Truthy
                    }
                    crate::checker::flow::FlowPredicate::Falsy { .. } => crate::explain::PredicateKind::Falsy,
                };
                let explanation = self.record_derivation(
                    crate::explain::ExplanationStep::FlowRefinement {
                        binding: applied.binding,
                        predicate: predicate_kind,
                        prior: applied.prior.clone(),
                        refined: applied.refined.clone(),
                    },
                    crate::explain::DerivationRule::FlowRefinement { predicate_kind },
                    applied.refined.status().unwrap_or(crate::types::evidence::EvidenceStatus::Established),
                    crate::types::evidence::EvidenceOrigin::Flow,
                    Vec::new(),
                    prior_parent.into_iter().collect(),
                );
                self.flow.facts.insert(predicate.predicate.clone(), explanation);
                self.flow.set_binding_explanation(applied.binding, explanation);
                if let Some(state) = self.flow.get_binding(applied.binding).cloned() {
                    self.binding_history.insert(applied.binding, state);
                }
            }
        }
        outcome
    }

    pub fn join_flow_states(&mut self, states: &[FlowState]) -> Result<FlowState, crate::checker::flow::state::FlowInvariantFailure> {
        let owned_evidence;
        let evidence = if CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty() {
            owned_evidence = self.generic_evidence.with_branch_assumptions(&self.flow.proofs);
            &owned_evidence
        } else {
            &self.generic_evidence
        };
        let hierarchy = InferenceTypeHierarchy {
            inner: &self.hierarchy,
            evidence,
        };
        self.control
            .relation(|budget, cancel| FlowState::join_with_hierarchy_with_control(states, self.store, &hierarchy, budget, cancel))
    }

    pub(crate) fn widen_flow_states(
        &mut self,
        header: &FlowState,
        candidate: &FlowState,
    ) -> Result<FlowState, crate::checker::flow::state::FlowInvariantFailure> {
        let owned_evidence;
        let evidence = if CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty() {
            owned_evidence = self.generic_evidence.with_branch_assumptions(&self.flow.proofs);
            &owned_evidence
        } else {
            &self.generic_evidence
        };
        let hierarchy = InferenceTypeHierarchy {
            inner: &self.hierarchy,
            evidence,
        };
        self.control.relation(|budget, cancel| {
            FlowState::widen_loop_state_with_hierarchy_with_control(header, candidate, self.store, &hierarchy, budget, cancel)
        })
    }

    pub fn publish_flow_join_failure(&mut self, failure: crate::checker::flow::state::FlowInvariantFailure, range: SourceRange) -> AnalysisStatus {
        let details = match failure {
            crate::checker::flow::state::FlowInvariantFailure::DivergentBindingContract { binding, left, right } => {
                InternalSemanticIncidentDetails::DivergentBindingContract {
                    binding,
                    left: BindingContractSummary::from(left.as_ref()),
                    right: BindingContractSummary::from(right.as_ref()),
                }
            }
            crate::checker::flow::state::FlowInvariantFailure::DivergentMutability { binding, left, right } => {
                InternalSemanticIncidentDetails::DivergentMutability { binding, left, right }
            }
            crate::checker::flow::state::FlowInvariantFailure::DivergentFieldContract { field, left, right } => {
                InternalSemanticIncidentDetails::DivergentFieldContract {
                    field,
                    left: *left,
                    right: *right,
                }
            }
        };
        let incident = self.record_internal_incident(InternalSemanticIncidentKind::FlowInvariantViolation, details, Some(range));
        let status = AnalysisStatus::InternalFailure(incident);
        self.poison_flow(incident);
        status
    }

    pub fn poison_flow(&mut self, incident: AnalysisIncidentId) {
        self.flow = FlowState::poisoned(incident);
    }

    pub(crate) fn end_call_causal_capture(&mut self) -> CallCapture {
        let frame = self.call_dependency_frames.pop().unwrap_or_default();
        (frame.causal_invalidity, frame.explanations, frame.status, frame.local_types)
    }

    pub(crate) fn explanation_for_expression(&self, id: ExpressionId) -> Option<crate::identity::ExplanationId> {
        self.expressions.get(&id).and_then(|analysis| analysis.explanation)
    }

    pub fn pop_expression_owner(&mut self, id: ExpressionId) -> Option<crate::identity::DiagnosticCauseId> {
        let owner = self.expression_owners.pop();
        debug_assert_eq!(owner, Some(id));
        self.expression_owned_causes.remove(&id)
    }

    /// Emits one diagnostic and records its owning expression without using
    /// source ranges as a proxy for semantic ownership.
    pub fn emit_diagnostic(&mut self, mut diagnostic: SemanticDiagnostic) -> Option<crate::identity::DiagnosticCauseId> {
        if diagnostic.severity != crate::diagnostic::DiagnosticSeverity::Error {
            self.diagnostics.push(diagnostic);
            return None;
        }
        let cause = diagnostic.root_cause.unwrap_or_else(|| self.alloc_diagnostic_cause());
        diagnostic.root_cause = Some(cause);
        if let Some(owner) = self.expression_owners.last().copied() {
            self.expression_owned_causes.entry(owner).or_insert(cause);
        }
        self.diagnostics.push(diagnostic);
        Some(cause)
    }

    pub(crate) fn attach_explanation_to_cause(&mut self, cause: crate::identity::DiagnosticCauseId, explanation: crate::identity::ExplanationId) {
        let Some(callable) = self.current_callable.clone() else {
            return;
        };
        let reference = crate::diagnostic::ExplanationRef::new(callable, explanation);
        if let Some(diagnostic) = self.diagnostics.iter_mut().rev().find(|diagnostic| diagnostic.root_cause == Some(cause)) {
            if !diagnostic.explanations.contains(&reference) {
                diagnostic.explanations.push(reference);
            }
        }
    }

    /// Publishes diagnostics produced by a resolver while retaining every
    /// owning error cause in the bounded causal domain. Resolver APIs return a
    /// vector because one annotation may contain several invalid relations;
    /// callers must not append that vector directly to the context.
    pub fn publish_diagnostics(&mut self, diagnostics: impl IntoIterator<Item = SemanticDiagnostic>) -> crate::checker::causal::CausalInvalidity {
        diagnostics
            .into_iter()
            .filter_map(|diagnostic| self.emit_diagnostic(diagnostic))
            .map(crate::checker::causal::CausalInvalidity::One)
            .fold(crate::checker::causal::CausalInvalidity::Clean, crate::checker::causal::CausalInvalidity::join)
    }

    /// Resolves one source annotation and publishes all diagnostics under the
    /// current checker ownership frame.
    pub fn resolve_type_annotation(
        &mut self,
        resolver: &dyn TypeResolver,
        annotation: &telos_ast::ast::TypeAnnotation,
    ) -> (TypeKnowledge, crate::checker::causal::CausalInvalidity) {
        self.resolve_annotation_with_kind(resolver, annotation, true)
    }

    /// Resolves one explicit generic argument annotation of any kind and
    /// publishes all diagnostics under the current checker ownership frame.
    ///
    /// The kind is checked later against the callee binder it fixes.
    pub fn resolve_type_argument_annotation(
        &mut self,
        resolver: &dyn TypeResolver,
        annotation: &telos_ast::ast::TypeAnnotation,
    ) -> (TypeKnowledge, crate::checker::causal::CausalInvalidity) {
        self.resolve_annotation_with_kind(resolver, annotation, false)
    }

    fn resolve_annotation_with_kind(
        &mut self,
        resolver: &dyn TypeResolver,
        annotation: &telos_ast::ast::TypeAnnotation,
        require_proper: bool,
    ) -> (TypeKnowledge, crate::checker::causal::CausalInvalidity) {
        let mut roots = Vec::new();
        crate::phase_evidence::collect_type_annotation_roots(annotation, &mut roots);
        for root in roots {
            if let Some(import_id) = resolver.resolve_import_binding_id(&self.current_module, &root) {
                self.record_import_phase(&import_id, telos_modules::graph::DependencyPhase::InterfaceOnly);
            }
        }
        let mut diagnostics = Vec::new();
        let mut site = if let Some(owner) = self.current_class.clone() {
            TypeFormationSite::member(self.current_module.clone(), owner, self.current_side)
        } else if let Some(surface) = self.trait_surface {
            TypeFormationSite::member(self.current_module.clone(), surface.declaration.clone(), self.current_side)
        } else {
            TypeFormationSite::module(self.current_module.clone())
        };
        if let (Some(crate::identity::CallableOwnerId::Conformance(impl_id)), Some(view)) =
            (self.current_callable.as_ref().map(|callable| &callable.owner), self.conformance_semantics)
        {
            let contexts = view
                .conformance_index
                .iter()
                .filter(|(head_id, _)| &head_id.source_impl == impl_id)
                .map(|(_, contribution)| (&contribution.trait_ref, contribution.target_head))
                .chain(
                    view.derived_conformance_rules
                        .iter()
                        .filter(|rule| &rule.impl_id == impl_id)
                        .map(|rule| (&rule.trait_ref, rule.target_template)),
                )
                .filter_map(|(trait_ref, target)| {
                    let surface = view.trait_surfaces.get(&trait_ref.declaration)?;
                    Some((
                        crate::types::annotation::AssociatedTypeFormationContext {
                            trait_ref: trait_ref.clone(),
                            associated_types: surface
                                .associated_types
                                .values()
                                .map(|requirement| (requirement.name.to_string(), requirement.requirement.clone()))
                                .collect(),
                        },
                        target,
                    ))
                })
                .collect::<Vec<_>>();
            if let Some((_, target)) = contexts.first() {
                site = site
                    .with_self_type_override(*target)
                    .with_associated_type_contexts(contexts.into_iter().map(|(context, _)| context).collect());
            }
        }
        if let Some(self_type) = self.instance_self_override {
            site = site.with_self_type_override(self_type);
        }
        site = self.site_with_trait_surfaces(
            site.with_type_level_binding_overrides(&self.type_level_binding_overrides)
                .with_generic_evidence(self.effective_generic_evidence().into_owned()),
        );
        let mut knowledge = if require_proper {
            crate::types::annotation::resolve_type_annotation(self.store, self.declarations, resolver, &site, annotation, &mut diagnostics)
        } else {
            crate::types::annotation::resolve_type_argument_annotation(self.store, self.declarations, resolver, &site, annotation, &mut diagnostics)
        };
        self.observe_surface_reads();
        if let Some(ty) = knowledge.ty() {
            let normalized = self.normalize_static_type_applications_deep(ty);
            if normalized != ty {
                knowledge = TypeKnowledge::established(normalized, crate::types::evidence::EvidenceOrigin::Flow);
            }
        }
        let causal_invalidity = self.publish_diagnostics(diagnostics);
        (knowledge, causal_invalidity)
    }

    /// Elaborates one source annotation, supporting inference holes in authorized
    /// initializer contexts (COLL006.C1.P1).
    pub fn elaborate_type_annotation(
        &mut self,
        resolver: &dyn TypeResolver,
        annotation: &telos_ast::ast::TypeAnnotation,
    ) -> (
        Option<crate::checker::annotation_elaboration::AnnotationElaboration>,
        crate::checker::causal::CausalInvalidity,
    ) {
        match crate::checker::annotation_elaboration::elaborate_annotation(self, resolver, annotation) {
            Ok(mut elaboration) => {
                if let crate::checker::annotation_elaboration::AnnotationElaboration::Canonical(ty) = &mut elaboration {
                    *ty = self.normalize_static_type_applications_deep(*ty);
                }
                (Some(elaboration), crate::checker::causal::CausalInvalidity::Clean)
            }
            Err(failure) => {
                let causal = self.publish_diagnostics(failure.diagnostics);
                (None, causal.join(failure.published_cause))
            }
        }
    }

    /// Returns whether `ty` applies the `List`, `Array`, or `Vector` family.
    pub(crate) fn is_sequence_family_type(&self, ty: TypeId) -> bool {
        self.store.applied_nominal_static_parts(ty).is_some_and(|(declaration, arguments)| {
            !arguments.is_empty() && (declaration == self.core_ids.list || declaration == self.core_ids.array || declaration == self.core_ids.vector)
        })
    }

    /// Resolves one expression type form without enforcing proper `Type` kind.
    ///
    /// Type-form expressions may denote constructors or lambdas. Their value
    /// descriptor type is assigned by the expression checker after this exact
    /// formation outcome is returned.
    /// Gives a formation site the trait surfaces this context can see, so
    /// `any Tr` formation checks dispatchability. The owned copy is built once
    /// per context, on first use.
    pub(crate) fn site_with_trait_surfaces(&self, site: TypeFormationSite) -> TypeFormationSite {
        if site.trait_surfaces.is_some() {
            return site;
        }
        let table = self.conformance_semantics.map(|view| view.trait_surfaces).or(self.trait_surface_table);
        match table {
            Some(table) => site
                .with_trait_surfaces(self.trait_surface_handle.get_or_init(|| Arc::new(table.clone())).clone())
                .with_surface_reads(self.surface_reads.clone()),
            None => site,
        }
    }

    pub fn resolve_type_form(
        &mut self,
        resolver: &dyn TypeResolver,
        site: &TypeFormationSite,
        annotation: &telos_ast::ast::TypeAnnotation,
    ) -> (TypeFormResolution, crate::checker::causal::CausalInvalidity) {
        let mut diagnostics = Vec::new();
        let site = self.site_with_trait_surfaces(
            site.clone()
                .with_type_level_binding_overrides(&self.type_level_binding_overrides)
                .with_generic_evidence(self.effective_generic_evidence().into_owned()),
        );
        let mut resolution = crate::types::annotation::resolve_type_form(self.store, self.declarations, resolver, &site, annotation, &mut diagnostics);
        self.observe_surface_reads();
        if let TypeFormResolution::Ready(ty) = resolution {
            let normalized = self.normalize_static_type_applications_deep(ty);
            resolution = TypeFormResolution::Ready(normalized);
        }
        let causal_invalidity = self.publish_diagnostics(diagnostics);
        (resolution, causal_invalidity)
    }

    /// Evaluates a closed static type-definition application to its reduced type.
    pub fn evaluate_static_type_application(&mut self, definition: &DeclarationId, arguments: &[crate::types::store::StaticArgument]) -> Option<TypeId> {
        if arguments.iter().any(|arg| match arg {
            crate::types::store::StaticArgument::Term(ty) => self.store.contains_any_type_parameter(*ty),
            crate::types::store::StaticArgument::RecordRow(_) | crate::types::store::StaticArgument::DynamicType => true,
            crate::types::store::StaticArgument::Value(_) => false,
        }) {
            return None;
        }
        let product = self.resolver.resolve_static_definition(definition)?;
        let signature = &product.definition.signature;
        if signature.parameters.len() != arguments.len() {
            return None;
        }
        // A source-denied import carries only its canonical program; source
        // definitions keep the checked body as their authority.
        let checked_body = product.checked_body.as_ref();
        let canonical_program = product.canonical_program.as_deref();
        if checked_body.is_none() && canonical_program.is_none() {
            return None;
        }
        let defs = self.resolver.static_definitions_table()?;

        let mut values = self.resolver.static_values_store().unwrap_or_default();
        let mut static_args = Vec::with_capacity(arguments.len());
        for (parameter, argument) in signature.parameters.iter().zip(arguments) {
            match (&parameter.domain, argument) {
                (crate::static_domain::StaticValueDomain::Kind(_), crate::types::store::StaticArgument::Term(ty)) => {
                    static_args.push(crate::static_eval::StaticArgument::Kinded(*ty));
                }
                (crate::static_domain::StaticValueDomain::ValueType(_), crate::types::store::StaticArgument::Value(val_id)) => {
                    let source_ref = crate::static_value::StaticValueRef::new(self.store.values().id(), *val_id);
                    let imported = values.import_value(self.store.values(), source_ref).ok()?;
                    static_args.push(crate::static_eval::StaticArgument::Value(imported));
                }
                (crate::static_domain::StaticValueDomain::ValueType(_), crate::types::store::StaticArgument::Term(ty)) => {
                    let type_val = values.intern_type(*ty, self.store).ok()?;
                    static_args.push(crate::static_eval::StaticArgument::Value(type_val));
                }
                _ => return None,
            }
        }
        let mut budget = crate::types::outcome::QueryBudget::default();
        let cancellation = crate::types::outcome::CancellationToken::new();

        let mut evaluator = match (checked_body, canonical_program) {
            (Some(body), _) => crate::static_eval::StaticEvaluator::new(body, &mut values, &mut budget, &cancellation, &static_args),
            (None, Some(program)) => crate::static_eval::StaticEvaluator::for_canonical_definition(
                &product.definition,
                program,
                &mut values,
                &mut budget,
                &cancellation,
                &static_args,
            ),
            (None, None) => return None,
        }
        .with_static_definitions(&defs);

        if let (Some(data_table), Some(enum_table)) = (self.data_table, self.enum_table) {
            evaluator = evaluator.with_semantic_tables_mut(self.store, data_table, enum_table);
        } else {
            evaluator = evaluator.with_type_store_mut(self.store);
        }

        let consts_table = self.resolver.static_constants_table();
        if let Some(ref consts) = consts_table {
            evaluator = evaluator.with_static_constants(consts);
        }
        let callable_programs = self.resolver.static_callable_programs_table();
        if let Some(ref programs) = callable_programs {
            evaluator = evaluator.with_callable_programs(programs);
        }
        evaluator = evaluator.with_hierarchy(self.hierarchy.inner());
        if let Some(conformance) = self.conformance_semantics {
            evaluator = evaluator
                .with_conformance(
                    conformance.conformance_index,
                    conformance.witness_plans,
                    conformance.trait_surfaces,
                    self.declarations,
                )
                .with_derived_rules(conformance.derived_conformance_rules);
        }

        let outcome = evaluator.evaluate();
        match outcome {
            crate::static_eval::StaticEvalOutcome::Reduced(value) => {
                if let Ok(crate::static_value::StaticValueData::Type(reduced_ty)) = values.get(value) {
                    Some(*reduced_ty)
                } else {
                    None
                }
            }
            crate::static_eval::StaticEvalOutcome::ReducedKinded(reduced_ty) => Some(reduced_ty),
            _ => None,
        }
    }

    /// Recursively normalizes `TypeData::StaticApplication` forms to their reduced types.
    pub fn normalize_static_type_applications_deep(&mut self, ty: TypeId) -> TypeId {
        match self.store.get(ty).clone() {
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                let normalized_args: Vec<crate::types::store::StaticArgument> = arguments
                    .iter()
                    .map(|arg| match arg {
                        crate::types::store::StaticArgument::Term(t) => {
                            crate::types::store::StaticArgument::Term(self.normalize_static_type_applications_deep(*t))
                        }
                        crate::types::store::StaticArgument::RecordRow(row) => crate::types::store::StaticArgument::RecordRow(*row),
                        crate::types::store::StaticArgument::DynamicType => crate::types::store::StaticArgument::DynamicType,
                        crate::types::store::StaticArgument::Value(val) => crate::types::store::StaticArgument::Value(*val),
                    })
                    .collect();
                if let Some(reduced) = self.evaluate_static_type_application(&definition, &normalized_args) {
                    return self.normalize_static_type_applications_deep(reduced);
                }
                if normalized_args.as_slice() != &arguments[..] {
                    self.store.intern_with_kind(
                        TypeData::StaticApplication {
                            definition,
                            arguments: normalized_args.into_boxed_slice(),
                            result_kind,
                        },
                        result_kind,
                    )
                } else {
                    ty
                }
            }
            TypeData::Applied { origin, arguments } => {
                let norm_origin = self.normalize_static_type_applications_deep(origin);
                let mut changed = norm_origin != origin;
                let normalized_args: Vec<crate::types::store::StaticArgument> = arguments
                    .iter()
                    .map(|arg| match arg {
                        crate::types::store::StaticArgument::Term(t) => {
                            let norm = self.normalize_static_type_applications_deep(*t);
                            if norm != *t {
                                changed = true;
                            }
                            crate::types::store::StaticArgument::Term(norm)
                        }
                        other => *other,
                    })
                    .collect();
                if changed {
                    let kind = self.store.kind_of(ty);
                    self.store.intern_with_kind(
                        TypeData::Applied {
                            origin: norm_origin,
                            arguments: normalized_args.into_boxed_slice(),
                        },
                        kind,
                    )
                } else {
                    ty
                }
            }
            TypeData::Tuple(mut tuple) => {
                use crate::types::store::AnonymousTupleRemainder as R;
                let mut changed = false;
                for elem in &mut tuple.elements {
                    let normalized = self.normalize_static_type_applications_deep(elem.ty);
                    changed |= normalized != elem.ty;
                    elem.ty = normalized;
                }
                for remainder in [&mut tuple.positional_remainder, &mut tuple.labeled_remainder] {
                    if let R::Typed(payload) = *remainder {
                        let normalized = self.normalize_static_type_applications_deep(payload);
                        changed |= normalized != payload || normalized == self.store.never();
                        *remainder = R::Typed(normalized);
                    }
                }
                if changed || (tuple.elements.is_empty() && tuple.is_closed()) {
                    self.store.open_tuple(tuple.elements, tuple.positional_remainder, tuple.labeled_remainder)
                } else {
                    ty
                }
            }
            _ => ty,
        }
    }

    /// Resolves one type-level binding through the same lexical override row
    /// used by type-form formation.
    pub(crate) fn resolve_type_level_binding(&self, resolver: &dyn TypeResolver, site: &TypeFormationSite, name: &str) -> Option<TypeLevelBinding> {
        site.clone()
            .with_type_level_binding_overrides(&self.type_level_binding_overrides)
            .resolve_type_level_binding(resolver, name)
    }

    /// Runs a checker operation with additional lexical type-form bindings.
    /// Existing overlays are restored afterward, so nested static contexts
    /// shadow the outer row only for the duration of their own body analysis.
    pub(crate) fn with_type_level_binding_overrides<R>(&mut self, overrides: &BTreeMap<String, TypeLevelBinding>, run: impl FnOnce(&mut Self) -> R) -> R {
        let previous = self.type_level_binding_overrides.clone();
        self.type_level_binding_overrides.extend(overrides.clone());
        let result = run(self);
        self.type_level_binding_overrides = previous;
        result
    }

    /// Attaches the exact static type form to a live pattern binding.
    pub(crate) fn set_binding_type_form_denotation(&mut self, binding: BindingId, form: TypeId) {
        let denotation = Some(SemanticDenotation::TypeForm(form));
        let updated = if let Some(state) = self.flow.get_binding_mut(binding) {
            state.denotation = denotation.clone();
            Some(state.clone())
        } else {
            None
        };
        if let Some(state) = updated {
            self.binding_history.insert(binding, state);
        }
    }

    pub(crate) fn record_type_relation_with_parents(
        &mut self,
        actual: &TypeKnowledge,
        expected: TypeId,
        outcome: &RelationOutcome<()>,
        range: SourceRange,
        parents: Vec<crate::identity::ExplanationId>,
    ) -> crate::identity::ExplanationId {
        let status = actual.status().unwrap_or(crate::types::evidence::EvidenceStatus::Assumed);
        let origin = actual.origin().unwrap_or(crate::types::evidence::EvidenceOrigin::Flow);
        self.record_derivation(
            crate::explain::ExplanationStep::TypeRelation {
                actual: actual.clone(),
                expected,
                outcome: outcome.clone(),
            },
            crate::explain::DerivationRule::TypeRelation,
            status,
            origin,
            vec![crate::explain::EvidenceRef::TypeId(expected), crate::explain::EvidenceRef::SourceSpan(range)],
            parents,
        )
    }

    fn record_type_relation(
        &mut self,
        actual: &TypeKnowledge,
        expected: TypeId,
        outcome: &RelationOutcome<()>,
        range: SourceRange,
    ) -> crate::identity::ExplanationId {
        let parents = self
            .current_expression_id()
            .and_then(|expression| self.explanation_for_expression(expression))
            .into_iter()
            .collect();
        self.record_type_relation_with_parents(actual, expected, outcome, range, parents)
    }

    pub fn apply_relation_outcome(
        &mut self,
        outcome: RelationOutcome<()>,
        code: crate::diagnostic::DiagnosticCode,
        message: impl Into<String>,
        range: SourceRange,
        owner: Option<ExpressionId>,
        explanation: Option<crate::identity::ExplanationId>,
    ) -> RelationApplication {
        let outcome = outcome.normalize_refutation();
        let message = message.into();
        let cause = if outcome.is_definitively_refuted() {
            let mut diagnostic = SemanticDiagnostic::error_in(self.current_module.clone(), code, message, range);
            if let (Some(callable), Some(explanation)) = (self.current_callable.clone(), explanation) {
                diagnostic = diagnostic.with_explanation(crate::diagnostic::ExplanationRef::new(callable, explanation));
            }
            self.emit_diagnostic(diagnostic)
        } else {
            None
        };

        let status = match (&outcome, cause) {
            (RelationOutcome::Proven { .. }, _) => None,
            (RelationOutcome::Refuted(_), Some(cause)) => Some(AnalysisStatus::Invalid(cause)),
            (RelationOutcome::DynamicBoundary(_), _) => Some(AnalysisStatus::DynamicBoundary(crate::types::evidence::DynamicReason::RuntimeReflection)),
            (RelationOutcome::Blocked(reason), _) => Some(AnalysisStatus::Blocked(reason.clone())),
            (RelationOutcome::Cancelled, _) => Some(AnalysisStatus::Cancelled),
            (RelationOutcome::BudgetExceeded(report), _) => Some(AnalysisStatus::BudgetExceeded(report.clone())),
            (RelationOutcome::InternalFailure(message), _) => Some(AnalysisStatus::InternalFailure(self.record_internal_incident(
                InternalSemanticIncidentKind::RelationInvariantViolation,
                InternalSemanticIncidentDetails::Message {
                    message: message.clone().into_boxed_str(),
                },
                Some(range),
            ))),
            (RelationOutcome::Refuted(_), None) => None,
        };
        if let Some(status) = status.clone() {
            self.record_call_status(status);
        }
        if let Some(cause) = cause {
            self.record_call_dependency(crate::checker::causal::CausalInvalidity::One(cause), None);
        }

        if let Some(owner) = owner {
            if let Some(status) = status.clone() {
                // Contextual relation checking can change a previously
                // published expression to Blocked/Invalid after construction
                // evidence has committed. Revoke the executable facts at
                // that transition, not in the portable writer.
                if !status.allows_sequence_publication() {
                    self.reject_sequence_expression(owner);
                }
                if let Some(analysis) = self
                    .expressions
                    .get_source_mut(&owner)
                    .expect("checking context expression products are source mutable")
                {
                    analysis.status = status;
                    if let Some(cause) = cause {
                        analysis.causal_invalidity = analysis.causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                    }
                }
            }
        }

        if let Some(explanation) = explanation {
            self.record_call_dependency(crate::checker::causal::CausalInvalidity::Clean, Some(explanation));
        }
        RelationApplication {
            outcome,
            cause,
            status,
            explanation,
        }
    }

    pub fn publish_analysis_incident(&mut self, message: impl Into<String>) -> AnalysisIncidentId {
        self.record_internal_incident(
            InternalSemanticIncidentKind::RelationInvariantViolation,
            InternalSemanticIncidentDetails::Message {
                message: message.into().into_boxed_str(),
            },
            None,
        )
    }

    pub fn record_internal_incident(
        &mut self,
        kind: InternalSemanticIncidentKind,
        details: InternalSemanticIncidentDetails,
        range: Option<SourceRange>,
    ) -> AnalysisIncidentId {
        let incident = crate::identity::InternalSemanticIncidentId(self.next_analysis_incident);
        self.next_analysis_incident += 1;
        let record = InternalSemanticIncident {
            id: incident,
            kind,
            module: self.current_module.clone(),
            callable: self.current_callable.clone(),
            expression: self.current_expression_id(),
            range,
            details,
        };
        self.analysis_incidents.insert(incident, record);
        self.record_terminal_status(AnalysisStatus::InternalFailure(incident));
        if matches!(self.internal_failure_policy, InternalFailurePolicy::FailFast) {
            let incident = self.analysis_incidents.get(&incident).expect("incident stored before fail-fast policy");
            panic!("INTERNAL SEMANTIC INVARIANT FAILURE\n{incident:#?}");
        }
        incident
    }

    pub fn set_internal_failure_policy(&mut self, policy: InternalFailurePolicy) {
        self.internal_failure_policy = policy;
    }

    /// Proves checker-local lexical equality without manufacturing a runtime
    /// conformance witness or choosing a canonical representative for symbolic
    /// associated projections.
    ///
    /// Direct lexical and branch-local equalities retain their existing
    /// authority. Header equality is evaluated only from declaration-owned
    /// generic evidence and returns its full operational proof state.
    pub(crate) fn lexical_type_equivalence(&mut self, actual: TypeId, expected: TypeId) -> crate::generic_evidence::GenericEquivalenceProof {
        use crate::generic_evidence::GenericEquivalenceProof;

        if self.control.is_cancelled() {
            return GenericEquivalenceProof::Cancelled;
        }
        if actual == expected || self.generic_evidence.are_types_equivalent(self.store, actual, expected).is_proven() {
            return GenericEquivalenceProof::Proven;
        }
        let left_term = crate::types::parameter::TypeTerm::Canonical(actual);
        let right_term = crate::types::parameter::TypeTerm::Canonical(expected);
        if CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty() {
            if let Some(deps) = self
                .generic_evidence
                .branch_equivalence_dependencies(&self.flow.proofs, &left_term, &right_term)
            {
                self.record_proof_dependencies(deps.positive);
                return GenericEquivalenceProof::Proven;
            }
            if self.effective_generic_evidence().are_types_equivalent(self.store, actual, expected).is_proven() {
                for fact in &self.flow.proofs.positive {
                    self.record_proof_dependency(fact.clone());
                }
                return GenericEquivalenceProof::Proven;
            }
        }

        // Projection refinement already handles header equalities that have an
        // authenticated rigid endpoint. The checker-level judgment is needed
        // only when both endpoints remain symbolic associated projections.
        // Keep unrelated nominal/scalar mismatches on the existing constant-
        // time relation path instead of spending the callable's proof budget
        // scanning trait headers.
        if !matches!(self.store.get(actual), TypeData::AssociatedProjection(_)) || !matches!(self.store.get(expected), TypeData::AssociatedProjection(_)) {
            return GenericEquivalenceProof::NotProven;
        }

        // Header implications are declaration-owned. Do not feed branch-added
        // conformances into this proof context: a branch fact may prove a local
        // relation, but cannot become declaration-transported header authority.
        let trait_surfaces = self.conformance_semantics.map(|view| view.trait_surfaces).or(self.trait_surface_table);
        let evidence = &self.generic_evidence;
        let control = self.control.clone();
        let mut reads = crate::generic_evidence::ContextualProofReads::default();
        let proof = control.relation(|budget, cancellation| {
            let mut context =
                crate::generic_evidence::ConformanceProofContext::new(Some(evidence), None, None, trait_surfaces, None, None, Some(&mut *self.store));
            context.contextual_reads = Some(crate::generic_evidence::ContextualProofReads::default());
            context.budget = *budget;
            context.cancellation = cancellation.clone();
            let proof = crate::generic_evidence::lexical_header_equivalence(&left_term, &right_term, &mut context);
            *budget = context.budget;
            reads = context.contextual_reads.take().unwrap_or_default();
            proof
        });
        for declaration in reads.trait_surfaces {
            self.record_semantic_dependency(SemanticDependency::TraitSurface(declaration));
        }
        proof
    }

    fn lexical_equivalence_terminal(proof: crate::generic_evidence::GenericEquivalenceProof) -> Option<RelationOutcome> {
        use crate::generic_evidence::GenericEquivalenceProof;
        match proof {
            GenericEquivalenceProof::Proven => Some(RelationOutcome::proven(())),
            GenericEquivalenceProof::NotProven => None,
            GenericEquivalenceProof::Ambiguous => Some(RelationOutcome::Blocked(crate::types::outcome::BlockReason::UnknownType(
                UnknownReason::InferenceAmbiguous,
            ))),
            GenericEquivalenceProof::Blocked(reason) => Some(RelationOutcome::Blocked(reason)),
            GenericEquivalenceProof::Dynamic(obligation) => Some(RelationOutcome::DynamicBoundary(obligation)),
            GenericEquivalenceProof::Recursive => Some(RelationOutcome::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint)),
            GenericEquivalenceProof::Cancelled => Some(RelationOutcome::Cancelled),
            GenericEquivalenceProof::BudgetExceeded(report) => Some(RelationOutcome::BudgetExceeded(report)),
            GenericEquivalenceProof::InternalFailure(message) => Some(RelationOutcome::InternalFailure(message.to_string())),
        }
    }

    pub fn apply_assignability(
        &mut self,
        actual: &TypeKnowledge,
        expected: &TypeKnowledge,
        code: crate::diagnostic::DiagnosticCode,
        message: impl Into<String>,
        range: SourceRange,
    ) -> RelationApplication {
        let actual_norm = if let Some(ty) = actual.ty() {
            let norm = self.normalize_static_type_applications_deep(ty);
            if norm != ty {
                Some(TypeKnowledge::established(norm, crate::types::evidence::EvidenceOrigin::Flow))
            } else {
                None
            }
        } else {
            None
        };
        let actual = actual_norm.as_ref().unwrap_or(actual);

        let expected_norm = if let Some(ty) = expected.ty() {
            let norm = self.normalize_static_type_applications_deep(ty);
            if norm != ty {
                Some(TypeKnowledge::established(norm, crate::types::evidence::EvidenceOrigin::Flow))
            } else {
                None
            }
        } else {
            None
        };
        let expected = expected_norm.as_ref().unwrap_or(expected);

        let lexical = match (actual.ty(), expected.ty()) {
            (Some(actual_ty), Some(expected_ty)) => Some(self.lexical_type_equivalence(actual_ty, expected_ty)),
            _ => None,
        };
        let lexical_terminal = lexical.and_then(Self::lexical_equivalence_terminal);
        let mut outcome = match lexical_terminal {
            Some(outcome) if outcome.is_proven() || outcome.is_cancelled() || outcome.is_budget_exceeded() || outcome.is_internal_failure() => outcome,
            lexical_terminal => {
                let used_branch_proofs = CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty();
                let relation = {
                    let owned_evidence;
                    let evidence = if used_branch_proofs {
                        owned_evidence = self.generic_evidence.with_branch_assumptions(&self.flow.proofs);
                        &owned_evidence
                    } else {
                        &self.generic_evidence
                    };
                    let hierarchy = InferenceTypeHierarchy {
                        inner: &self.hierarchy,
                        evidence,
                    };
                    self.control
                        .relation(|budget, cancellation| check_assignability_bounded(self.store, &hierarchy, actual, expected, budget, cancellation))
                };
                if used_branch_proofs && relation.is_proven() {
                    for fact in &self.flow.proofs.positive {
                        self.record_proof_dependency(fact.clone());
                    }
                }
                if relation.is_proven() || relation.is_cancelled() || relation.is_budget_exceeded() || relation.is_internal_failure() {
                    relation
                } else {
                    lexical_terminal.unwrap_or(relation)
                }
            }
        };
        if !outcome.is_proven()
            && !outcome.is_cancelled()
            && !outcome.is_budget_exceeded()
            && !outcome.is_internal_failure()
            && let (Some(actual_ty), Some(expected_ty)) = (actual.ty(), expected.ty())
            && let Some(fallback) = self.check_lexical_existential_pack(actual_ty, expected_ty)
        {
            outcome = fallback;
        }
        let explanation = expected.ty().map(|expected_ty| self.record_type_relation(actual, expected_ty, &outcome, range));
        if let (true, Some(actual_ty), Some(expected_ty)) = (outcome.is_proven(), actual.ty(), expected.ty()) {
            self.record_existential_coercion(actual_ty, expected_ty, range);
        }
        self.apply_relation_outcome(outcome, code, message, range, None, explanation)
    }

    pub fn apply_knowledge_against_type(
        &mut self,
        actual: &TypeKnowledge,
        expected: TypeId,
        code: crate::diagnostic::DiagnosticCode,
        message: impl Into<String>,
        range: SourceRange,
    ) -> RelationApplication {
        let expected = self.normalize_static_type_applications_deep(expected);
        let actual_norm = if let Some(ty) = actual.ty() {
            let norm = self.normalize_static_type_applications_deep(ty);
            if norm != ty {
                Some(TypeKnowledge::established(norm, crate::types::evidence::EvidenceOrigin::Flow))
            } else {
                None
            }
        } else {
            None
        };
        let actual = actual_norm.as_ref().unwrap_or(actual);
        let outcome = self.check_knowledge_against_type(actual, expected);
        let explanation = Some(self.record_type_relation(actual, expected, &outcome, range));
        if let (true, Some(actual_ty)) = (outcome.is_proven(), actual.ty()) {
            self.record_existential_coercion(actual_ty, expected, range);
        }
        self.apply_relation_outcome(outcome, code, message, range, None, explanation)
    }

    /// Evaluates one contract relation while sharing this body's budget and
    /// cancellation state. The caller owns diagnostic policy and reconciliation.
    pub fn check_knowledge_against_type(&mut self, actual: &TypeKnowledge, expected: TypeId) -> RelationOutcome {
        let expected = self.normalize_static_type_applications_deep(expected);
        let actual_norm = if let Some(ty) = actual.ty() {
            let norm = self.normalize_static_type_applications_deep(ty);
            if norm != ty {
                Some(TypeKnowledge::established(norm, crate::types::evidence::EvidenceOrigin::Flow))
            } else {
                None
            }
        } else {
            None
        };
        let actual = actual_norm.as_ref().unwrap_or(actual);
        let lexical = actual.ty().map(|actual_ty| self.lexical_type_equivalence(actual_ty, expected));
        let lexical_terminal = lexical.and_then(Self::lexical_equivalence_terminal);
        let mut outcome = match lexical_terminal {
            Some(outcome) if outcome.is_proven() || outcome.is_cancelled() || outcome.is_budget_exceeded() || outcome.is_internal_failure() => outcome,
            lexical_terminal => {
                let used_branch_proofs = CHECKER_BRANCH_PROOF_REFINEMENT_ENABLED && !self.flow.proofs.positive.is_empty();
                let relation = {
                    let owned_evidence;
                    let evidence = if used_branch_proofs {
                        owned_evidence = self.generic_evidence.with_branch_assumptions(&self.flow.proofs);
                        &owned_evidence
                    } else {
                        &self.generic_evidence
                    };
                    let hierarchy = InferenceTypeHierarchy {
                        inner: &self.hierarchy,
                        evidence,
                    };
                    self.control
                        .relation(|budget, cancellation| check_knowledge_against_type_bounded(self.store, &hierarchy, actual, expected, budget, cancellation))
                };
                if used_branch_proofs && relation.is_proven() {
                    for fact in &self.flow.proofs.positive {
                        self.record_proof_dependency(fact.clone());
                    }
                }
                if relation.is_proven() || relation.is_cancelled() || relation.is_budget_exceeded() || relation.is_internal_failure() {
                    relation
                } else {
                    lexical_terminal.unwrap_or(relation)
                }
            }
        };
        if !outcome.is_proven()
            && !outcome.is_cancelled()
            && !outcome.is_budget_exceeded()
            && !outcome.is_internal_failure()
            && let Some(actual_ty) = actual.ty()
            && let Some(fallback) = self.check_lexical_existential_pack(actual_ty, expected)
        {
            outcome = fallback;
        }
        // Callers such as final return validation may project the outcome to
        // Blocked without an expression diagnostic; preserve the exact stop.
        self.record_relation_terminal(&outcome);
        outcome
    }

    pub fn apply_knowledge_against_type_owned(
        &mut self,
        actual: &TypeKnowledge,
        expected: TypeId,
        code: crate::diagnostic::DiagnosticCode,
        message: impl Into<String>,
        range: SourceRange,
        owner: ExpressionId,
    ) -> RelationApplication {
        let expected = self.normalize_static_type_applications_deep(expected);
        let actual_norm = if let Some(ty) = actual.ty() {
            let norm = self.normalize_static_type_applications_deep(ty);
            if norm != ty {
                Some(TypeKnowledge::established(norm, crate::types::evidence::EvidenceOrigin::Flow))
            } else {
                None
            }
        } else {
            None
        };
        let actual = actual_norm.as_ref().unwrap_or(actual);
        let outcome = self.check_knowledge_against_type(actual, expected);
        let explanation = Some(self.record_type_relation(actual, expected, &outcome, range));
        if let (true, Some(actual_ty)) = (outcome.is_proven(), actual.ty()) {
            self.record_existential_coercion(actual_ty, expected, range);
        }
        let application = self.apply_relation_outcome(outcome, code, message, range, Some(owner), explanation);
        if let Some(cause) = application.cause {
            self.expression_owned_causes.entry(owner).or_insert(cause);
        }
        application
    }

    /// Publishes the complete expression product after analysis has settled.
    /// Production expression analysis uses this single publication path.
    pub(crate) fn publish_expression_analysis(
        &mut self,
        id: ExpressionId,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
        checked_case_operator: Option<crate::checker::analysis::CaseTraitOperator>,
        typed: &crate::checker::typed_expr::TypedExpression,
        explanation: Option<crate::identity::ExplanationId>,
    ) -> ExpressionAnalysis {
        typed.debug_assert_coherent();

        let mut analysis = ExpressionAnalysis::ready(id, range, typed.knowledge.clone());
        analysis.interpolation_site = interpolation_site;
        analysis.bottom_intrinsic = typed.bottom_intrinsic;
        analysis.bilateral_dispatch = typed.bilateral_dispatch.clone();
        analysis.case_trait_dispatch = typed.case_trait_dispatch.clone();
        analysis.checked_case_operator = checked_case_operator;
        analysis.callable = typed.callable.clone();
        // Consume the per-analysis publication so a later re-analysis cannot
        // accidentally inherit a specialization from an older solution.
        analysis.call_specialization = self.call_specializations.remove(&id);
        analysis.checked_case_call_transfer = self.checked_case_call_transfers.remove(&id);
        self.staged_case_call_arguments.remove(&id);
        analysis.call_boundary = self.call_boundaries.remove(&id);
        let caller_surface = self.staged_caller_surfaces.remove(&id);
        analysis.caller_surface = analysis.call_boundary.and(caller_surface);
        let checked_pack_arguments = self.staged_checked_pack_arguments.remove(&id);
        if typed.status.is_ready() && typed.causal_invalidity == crate::checker::causal::CausalInvalidity::Clean {
            analysis.checked_pack_arguments = checked_pack_arguments
                .filter(|shape| {
                    analysis.callable.as_ref() == Some(&shape.target)
                        && analysis.call_specialization.as_ref().is_some_and(|spec| spec.callable == shape.target)
                        && shape.matches_producers(id, range, &self.expressions)
                })
                .map(std::sync::Arc::new);
        }
        let actual_scalar_arguments = self.staged_actual_scalar_arguments.remove(&id);
        if typed.status.is_ready()
            && typed.causal_invalidity == crate::checker::causal::CausalInvalidity::Clean
            && analysis.call_boundary.is_some_and(|boundary| boundary.proven().is_some())
        {
            analysis.actual_scalar_arguments = actual_scalar_arguments
                .filter(|shape| analysis.callable.as_ref() == Some(&shape.target) && shape.matches_producers(id, range, &self.expressions))
                .map(std::sync::Arc::new);
        }
        analysis.conditional_dispatch = self.resolved_conditional_dispatches.get(&id).cloned();
        analysis.conditional_capability = self.resolved_conditional_capabilities.get(&id).cloned();
        analysis.alternate_conditional_capability = self.resolved_alternate_conditional_capabilities.get(&id).cloned();
        analysis.trait_dispatch = self.resolved_trait_dispatches.get(&id).cloned();
        analysis.trait_dispatch_candidates = self.resolved_trait_dispatch_candidates.get(&id).cloned();
        analysis.contextual_realization = typed.contextual_realization.clone();
        analysis.denotation = typed.denotation.clone();
        analysis.status = typed.status.clone();
        analysis.causal_invalidity = typed.causal_invalidity;
        let deferred_tuple_lookup = if analysis.status.is_ready() && analysis.causal_invalidity == crate::checker::causal::CausalInvalidity::Clean {
            let observation = typed
                .tuple_at_source_observation
                .as_ref()
                .filter(|observation| observation.belongs_to(id, analysis.callable.as_ref()))
                .cloned();
            if typed.publication_dependencies.is_empty() {
                analysis.tuple_at_source_observation = observation;
                None
            } else {
                observation
            }
        } else {
            None
        };
        if !analysis.status.is_ready() || analysis.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean {
            analysis.checked_case_call_transfer = None;
            analysis.checked_case_operator = None;
        }
        analysis.explanation = explanation;
        analysis.binding_read_safety = typed.binding_read_safety;
        analysis.binding_read = typed.binding_read;
        analysis.binding_write = typed.binding_write;

        if !analysis.status.allows_sequence_publication() || analysis.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean {
            self.reject_sequence_expression(id);
        } else if analysis.knowledge.ty().is_none() {
            self.reject_sequence_literal_expression(id);
        }
        self.expressions
            .insert_source(id, analysis.clone())
            .expect("checking context expression products are source mutable");
        if let Some(observation) = deferred_tuple_lookup {
            self.sequence_publication
                .stage_tuple_lookup(observation, typed.publication_dependencies.clone(), &mut self.expressions);
            analysis = self.expressions.get(&id).expect("published expression").clone();
        }
        self.capture_static_iteration_expression(id, analysis.clone());
        analysis
    }

    pub(crate) fn sync_expression_outcome(&mut self, typed: &crate::checker::typed_expr::TypedExpression) {
        typed.debug_assert_coherent();

        let Some(id) = typed.expression_id else {
            return;
        };
        let invalidated = !typed.status.is_ready() || typed.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean;
        if !typed.status.allows_sequence_publication() || typed.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean {
            self.reject_sequence_expression(id);
        } else if typed.knowledge.ty().is_none() {
            self.reject_sequence_literal_expression(id);
        }
        if invalidated {
            self.checked_case_call_transfers.remove(&id);
            self.staged_case_call_arguments.remove(&id);
            self.staged_actual_scalar_arguments.remove(&id);
            self.staged_checked_pack_arguments.remove(&id);
        }
        let updated = {
            let Some(analysis) = self
                .expressions
                .get_source_mut(&id)
                .expect("checking context expression products are source mutable")
            else {
                return;
            };

            analysis.knowledge = typed.knowledge.clone();
            analysis.bottom_intrinsic = typed.bottom_intrinsic;
            analysis.callable = typed.callable.clone();
            if let Some(specialization) = self.call_specializations.remove(&id) {
                analysis.call_specialization = Some(specialization);
            }
            if let Some(boundary) = self.call_boundaries.remove(&id) {
                analysis.call_boundary = Some(boundary);
            }
            if let Some(surface) = self.staged_caller_surfaces.remove(&id)
                && analysis.call_boundary.is_some()
            {
                analysis.caller_surface = Some(surface);
            }
            analysis.conditional_dispatch = self.resolved_conditional_dispatches.get(&id).cloned();
            analysis.conditional_capability = self.resolved_conditional_capabilities.get(&id).cloned();
            analysis.alternate_conditional_capability = self.resolved_alternate_conditional_capabilities.get(&id).cloned();
            analysis.trait_dispatch = self.resolved_trait_dispatches.get(&id).cloned();
            analysis.trait_dispatch_candidates = self.resolved_trait_dispatch_candidates.get(&id).cloned();
            analysis.contextual_realization = typed.contextual_realization.clone();
            analysis.denotation = typed.denotation.clone();
            analysis.status = typed.status.clone();
            analysis.causal_invalidity = typed.causal_invalidity;
            if invalidated
                || analysis
                    .actual_scalar_arguments
                    .as_ref()
                    .is_some_and(|shape| analysis.callable.as_ref() != Some(&shape.target))
            {
                analysis.actual_scalar_arguments = None;
            }
            if invalidated
                || analysis.checked_pack_arguments.as_ref().is_some_and(|shape| {
                    analysis.callable.as_ref() != Some(&shape.target) || analysis.call_specialization.as_ref().is_none_or(|spec| spec.callable != shape.target)
                })
            {
                analysis.checked_pack_arguments = None;
            }
            if invalidated {
                analysis.tuple_at_source_observation = None;
                analysis.checked_case_call_transfer = None;
                analysis.checked_case_operator = None;
            }
            analysis.binding_read_safety = typed.binding_read_safety;
            analysis.binding_read = typed.binding_read;
            analysis.binding_write = typed.binding_write;
            analysis.clone()
        };
        self.capture_static_iteration_expression(id, updated);
    }

    pub(crate) fn stage_checked_pack_arguments(&mut self, shape: crate::caller_contract::CheckedPackArguments) {
        if !self.is_flow_probe
            && let Some(owner) = self.current_expression_id()
        {
            self.staged_checked_pack_arguments.insert(owner, shape);
        }
    }

    pub(crate) fn stage_actual_scalar_arguments(&mut self, shape: crate::caller_contract::ActualScalarArguments) {
        if !self.is_flow_probe
            && let Some(owner) = self.current_expression_id()
        {
            self.staged_actual_scalar_arguments.insert(owner, shape);
        }
    }

    /// Records the checked receiver surface for the enclosing send.
    pub(crate) fn stage_caller_surface(&mut self, surface: Option<TypeId>) {
        if let (Some(site), Some(surface)) = (self.current_expression_id(), surface) {
            self.staged_caller_surfaces.insert(site, surface);
        }
    }

    /// Stages the caller argument facts of the unbound send being analyzed.
    ///
    /// The owning send is the innermost expression still under analysis; its
    /// arguments have already been published and popped.
    pub(crate) fn stage_caller_arguments(&mut self, slots: crate::caller_contract::CallerArgumentSlots) {
        if let Some(owner) = self.current_expression_id() {
            self.staged_call_boundaries.insert(owner, StagedCallBoundary::Unbound(slots));
        }
    }

    /// Explicitly marks the send under analysis as statically proven (e.g. a
    /// union call whose every arm resolved statically, even across distinct
    /// callables) with its compiler-proven `Site` contract on `S`.
    pub(crate) fn stage_proven_call(&mut self, contract: crate::caller_contract::ProvenSendContract) {
        if let Some(owner) = self.current_expression_id() {
            self.staged_call_boundaries.insert(owner, StagedCallBoundary::Proven(contract));
        }
    }

    pub(crate) fn build_checked_call_boundary(
        &mut self,
        staged: &crate::caller_contract::CallerArgumentSlots,
        expected_result: Option<TypeId>,
    ) -> Option<crate::caller_contract::CallBoundaryAnalysis> {
        fn caller_contract_contains_exact_case(store: &crate::types::TypeStore, ty: TypeId) -> bool {
            use crate::types::store::{StaticArgument, TypeData};
            match store.get(ty) {
                TypeData::ExactCase { .. } => true,
                TypeData::Applied { origin, arguments } => {
                    caller_contract_contains_exact_case(store, *origin)
                        || arguments.iter().any(|arg| match arg {
                            StaticArgument::Term(t) => caller_contract_contains_exact_case(store, *t),
                            StaticArgument::RecordRow(row) => caller_contract_row_contains_exact_case(store, *row),
                            StaticArgument::DynamicType | StaticArgument::Value(_) => false,
                        })
                }
                TypeData::Union(members) => members.iter().any(|&m| caller_contract_contains_exact_case(store, m)),
                TypeData::Tuple(elems) => elems.elements.iter().any(|e| caller_contract_contains_exact_case(store, e.ty)),
                TypeData::Pack(elems) => elems.elements.iter().any(|e| caller_contract_contains_exact_case(store, e.ty)),
                TypeData::Record(row_id) => caller_contract_row_contains_exact_case(store, *row_id),
                TypeData::Callable(call) => {
                    call.parameters.iter().any(|p| caller_contract_contains_exact_case(store, p.ty))
                        || caller_contract_contains_exact_case(store, call.return_type)
                }
                TypeData::Lambda(lambda_id) => {
                    let mut free_types = Vec::new();
                    let lambda = store.arena().get_lambda(*lambda_id);
                    store.arena().collect_free_types(lambda.body, &mut free_types);
                    free_types.into_iter().any(|t| caller_contract_contains_exact_case(store, t))
                }
                TypeData::TypeMemberProjection(proj) => {
                    let subject = match proj.subject {
                        crate::types::type_member::ProjectionSubject::Type(t) => caller_contract_contains_exact_case(store, t),
                        crate::types::type_member::ProjectionSubject::RecordRow(row) => caller_contract_row_contains_exact_case(store, row),
                    };
                    subject
                        || proj.arguments.iter().any(|arg| match arg {
                            crate::types::type_member::TypeMemberArgument::Type(t) => caller_contract_contains_exact_case(store, *t),
                            crate::types::type_member::TypeMemberArgument::RecordRow(row) => caller_contract_row_contains_exact_case(store, *row),
                            crate::types::type_member::TypeMemberArgument::Const(_) => false,
                        })
                }
                _ => false,
            }
        }
        fn caller_contract_row_contains_exact_case(store: &crate::types::TypeStore, row_id: crate::types::RecordRowId) -> bool {
            let row = store.record_row(row_id);
            row.fields.iter().any(|field| caller_contract_contains_exact_case(store, field.ty))
                || match row.tail {
                    crate::types::RecordRowTail::Projection(p) => caller_contract_contains_exact_case(store, p),
                    crate::types::RecordRowTail::Closed | crate::types::RecordRowTail::Parameter(_) => false,
                    crate::types::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type }) => {
                        caller_contract_contains_exact_case(store, key_type)
                    }
                    crate::types::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                        caller_contract_contains_exact_case(store, key_type) || caller_contract_contains_exact_case(store, value_type)
                    }
                }
        }
        let message = crate::caller_contract::message_declaration();
        self.data_info(&message)?;
        let Some(origin) = self.declaration_info(&message).map(|info| info.form) else {
            self.publish_analysis_incident("checked send boundary cannot find Message static form");
            return None;
        };
        let any = self.store.any();
        let arguments = if let Some(slots) = staged.static_slots() {
            let mut positionals = Vec::new();
            let mut labeled = Vec::new();
            let mut seen_labels = std::collections::HashSet::new();
            let mut duplicate_label = false;
            for slot in slots {
                let ty = slot
                    .ty
                    .filter(|ty| {
                        self.store.is_proper_type(*ty)
                            && crate::metadata::export::MetadataExporter::is_type_form_exportable(self.store, *ty)
                            && !caller_contract_contains_exact_case(self.store, *ty)
                    })
                    .unwrap_or(any);
                match &slot.label {
                    Some(label) => {
                        if !seen_labels.insert(label.clone()) {
                            duplicate_label = true;
                            break;
                        }
                        labeled.push(crate::types::store::TupleTypeElement {
                            label: Some(label.clone()),
                            ty,
                        });
                    }
                    None => positionals.push(crate::types::store::TupleTypeElement { label: None, ty }),
                }
            }
            if duplicate_label {
                // Malformed user call with duplicate labels falls back
                // to the open top pack rather than aborting analysis.
                self.store.classifier_of_kind(crate::types::id::KindId::COMPLETE_TYPE_PACK)
            } else {
                positionals.extend(labeled);
                let Ok(arguments) = self.store.try_tuple(positionals.into_boxed_slice()) else {
                    self.publish_analysis_incident("checked send boundary failed to build caller Tuple");
                    return None;
                };
                arguments
            }
        } else {
            // Dynamic-shape expansion packs (`*args`) have no static slot list;
            // classify arguments at the open top pack `Pack<***: Any>` so the
            // caller's expected result contract `R` is still preserved and enforced.
            self.store.classifier_of_kind(crate::types::id::KindId::COMPLETE_TYPE_PACK)
        };
        let result = expected_result.filter(|ty| self.store.is_proper_type(*ty)).unwrap_or(any);
        let selector_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector);
        let Some(selector_type) = self.core_type(&selector_decl) else {
            self.publish_analysis_incident("checked send boundary cannot resolve Selector core type");
            return None;
        };
        let Ok(message_type) = self.store.apply_static_form(
            origin,
            &[
                // The erased transport contract deliberately uses the broad
                // Selector type. Exact selector identity still lives in the
                // send-site/call-key path and may later refine this index.
                crate::types::store::StaticArgument::Term(selector_type),
                crate::types::store::StaticArgument::Term(arguments),
                crate::types::store::StaticArgument::Term(result),
            ],
        ) else {
            self.publish_analysis_incident("checked send boundary failed to instantiate Message<Selector, A, R>");
            return None;
        };
        Some(crate::caller_contract::CallBoundaryAnalysis::Checked(
            crate::caller_contract::CallerSendContract {
                message_type,
                arguments,
                result,
            },
        ))
    }

    /// Resolves the explicit [`crate::caller_contract::CallBoundaryAnalysis`] (`Proven` or
    /// `Checked(CallerSendContract)`) for expression `id`, ready for
    /// [`Self::publish_expression_analysis`].
    ///
    /// `expected_result` is the site's contextual expectation; an absent or
    /// improper expectation records `Any` (typed-dispatch.md, "The send site").
    pub(crate) fn resolve_call_boundary(&mut self, id: ExpressionId, expected_result: Option<TypeId>, bound: bool) {
        let staged = self.staged_call_boundaries.remove(&id);
        match (staged, bound) {
            (Some(StagedCallBoundary::Proven(contract)), _) => {
                self.call_boundaries.insert(id, crate::caller_contract::CallBoundaryAnalysis::Proven(contract));
            }
            (_, true) => {
                self.call_boundaries.insert(
                    id,
                    crate::caller_contract::CallBoundaryAnalysis::Proven(crate::caller_contract::ProvenSendContract::default()),
                );
            }
            (Some(StagedCallBoundary::Unbound(staged)), false) => {
                if let Some(boundary) = self.build_checked_call_boundary(&staged, expected_result) {
                    self.call_boundaries.insert(id, boundary);
                }
            }
            (None, false) => {}
        }
    }

    pub(crate) fn peek_call_specialization(&self, id: ExpressionId) -> Option<&crate::checker::analysis::CallSpecialization> {
        self.call_specializations.get(&id)
    }

    pub(crate) fn take_call_specialization(&mut self, id: ExpressionId) -> Option<crate::checker::analysis::CallSpecialization> {
        self.call_specializations.remove(&id)
    }

    pub(crate) fn publish_call_specialization(&mut self, id: ExpressionId, specialization: crate::checker::analysis::CallSpecialization) {
        self.call_specializations.insert(id, specialization);
    }

    pub(crate) fn begin_checked_case_call_argument_capture(&mut self, id: ExpressionId) {
        self.staged_case_call_arguments.insert(id, Vec::new());
        self.checked_case_call_transfers.remove(&id);
    }

    pub(crate) fn stage_checked_case_call_arguments(&mut self, id: ExpressionId, facts: Vec<CheckedCaseCallArgumentFact>) {
        self.staged_case_call_arguments.insert(id, facts);
    }

    pub(crate) fn take_checked_case_call_arguments(&mut self, id: ExpressionId) -> Option<Vec<CheckedCaseCallArgumentFact>> {
        self.staged_case_call_arguments.remove(&id)
    }

    pub(crate) fn publish_checked_case_call_transfer(&mut self, id: ExpressionId, transfer: crate::checker::analysis::CheckedCaseCallTransfer) {
        self.checked_case_call_transfers.insert(id, transfer);
    }

    pub(crate) fn peek_checked_case_call_transfer(&self, id: ExpressionId) -> Option<&crate::checker::analysis::CheckedCaseCallTransfer> {
        self.checked_case_call_transfers.get(&id)
    }

    pub(crate) fn discard_checked_case_call_transfer(&mut self, id: ExpressionId) {
        self.checked_case_call_transfers.remove(&id);
        self.staged_case_call_arguments.remove(&id);
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    /// Inserts one explicit binding seed, retaining first declaration identity
    /// when same-scope redeclaration is attempted.
    pub fn declare_binding(&mut self, seed: BindingSeed) -> BindingDeclarationResult {
        if let Some(intrinsic) = crate::bottom_intrinsic::BottomIntrinsic::from_name(&seed.name) {
            self.emit_diagnostic(SemanticDiagnostic::error_in(
                self.current_module.clone(),
                crate::diagnostic::DiagnosticCode::BindingRedeclared,
                format!("{} is reserved for the intrinsic call", intrinsic.name()),
                seed.range,
            ));
        }
        let Some(scope) = self.scopes.last() else {
            return BindingDeclarationResult::Redeclared(BindingId(u32::MAX));
        };
        if let Some(existing) = scope.get(&seed.name).cloned() {
            let mut diagnostic = SemanticDiagnostic::error_in(
                self.current_module.clone(),
                crate::diagnostic::DiagnosticCode::BindingRedeclared,
                format!("binding `{}` is already declared in this scope", seed.name),
                seed.range,
            );
            if let Some(previous) = self.flow.get_binding(existing.id) {
                diagnostic = diagnostic.with_label(previous.range, "first declaration");
            }
            self.emit_diagnostic(diagnostic);
            return BindingDeclarationResult::Redeclared(existing.id);
        }

        let binding_id = self.alloc_binding();
        let relation = match seed.contract.as_ref() {
            None => RelationOutcome::proven(()),
            Some(contract) => match &seed.current {
                TypeKnowledge::Unknown(reason)
                    if matches!(contract.origin, BindingContractOrigin::SourceAnnotation)
                        && reason.contract_assumption_eligibility() == ContractAssumptionEligibility::MaySupplyAssumption =>
                {
                    RelationOutcome::proven(())
                }
                TypeKnowledge::Unknown(reason) => RelationOutcome::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())),
                TypeKnowledge::Dynamic(_) => RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
                    reason: "binding contract crosses dynamic boundary".into(),
                }),
                TypeKnowledge::Known(_) => self.check_knowledge_against_type(&seed.current, contract.ty),
            },
        };
        let reconciliation = reconcile_binding_relation(seed.contract.as_ref(), &seed.current, relation);
        let denotation = seed.denotation.clone();
        let name = seed.name.clone();
        let contract_explanation = seed.contract.as_ref().map(|contract| {
            let actual = reconciliation.current.clone();
            let status = actual.status().unwrap_or(crate::types::evidence::EvidenceStatus::Assumed);
            let origin = actual.origin().unwrap_or(crate::types::evidence::EvidenceOrigin::DeveloperAnnotation);
            let mut evidence = Vec::new();
            if let Some(source) = contract.source {
                evidence.push(crate::explain::EvidenceRef::SourceSpan(source));
            }
            evidence.push(crate::explain::EvidenceRef::TypeId(contract.ty));
            if let Some(actual_ty) = actual.ty() {
                evidence.push(crate::explain::EvidenceRef::TypeId(actual_ty));
            }
            self.record_derivation(
                crate::explain::ExplanationStep::BindingContract {
                    binding: binding_id,
                    actual,
                    contract: contract.ty,
                    consistency: reconciliation.consistency.clone(),
                },
                crate::explain::DerivationRule::BindingContract,
                status,
                origin,
                evidence,
                Vec::new(),
            )
        });
        self.flow.declare_seed(binding_id, seed, reconciliation.current, reconciliation.consistency);
        if let Some(explanation) = contract_explanation {
            self.flow.set_binding_explanation(binding_id, explanation);
        }
        if let Some(state) = self.flow.get_binding(binding_id).cloned() {
            self.binding_history.insert(binding_id, state);
        }
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, LocalBindingInfo { id: binding_id, denotation });
        }
        BindingDeclarationResult::Inserted(binding_id)
    }

    pub(crate) fn record_binding_phase(&mut self, binding: BindingId, phase: telos_ast::ast::BindingPhase) {
        if phase == telos_ast::ast::BindingPhase::Static {
            self.binding_phases.insert(binding, phase);
        }
    }

    pub(crate) fn is_static_binding(&self, binding: BindingId) -> bool {
        self.binding_phases.get(&binding) == Some(&telos_ast::ast::BindingPhase::Static)
    }

    /// Imports an already checked binding fact into the current lexical scope
    /// with a fresh body-local identity, without rerunning contract inference.
    pub(crate) fn declare_checked_binding(
        &mut self,
        name: String,
        source: &crate::checker::analysis::BindingState,
        phase: crate::module_bindings::ModuleBindingPhase,
    ) -> BindingDeclarationResult {
        let Some(scope) = self.scopes.last() else {
            return BindingDeclarationResult::Redeclared(BindingId(u32::MAX));
        };
        if let Some(existing) = scope.get(&name).cloned() {
            let mut diagnostic = SemanticDiagnostic::error_in(
                self.current_module.clone(),
                crate::diagnostic::DiagnosticCode::BindingRedeclared,
                format!("binding `{name}` is already declared in this scope"),
                source.range,
            );
            if let Some(previous) = self.flow.get_binding(existing.id) {
                diagnostic = diagnostic.with_label(previous.range, "first declaration");
            }
            self.emit_diagnostic(diagnostic);
            return BindingDeclarationResult::Redeclared(existing.id);
        }

        let binding_id = self.alloc_binding();
        if phase == crate::module_bindings::ModuleBindingPhase::StaticConstant {
            self.record_binding_phase(binding_id, telos_ast::ast::BindingPhase::Static);
        }
        let seed = BindingSeed {
            name: name.clone(),
            parameter: None,
            range: source.range,
            contract: source.contract.clone(),
            current: source.current.clone(),
            denotation: source.denotation.clone(),
            causal_invalidity: source.causal_invalidity,
            mutable: source.mutable,
            initialization: source.initialization,
        };
        self.flow.declare_seed(binding_id, seed, source.current.clone(), source.consistency.clone());
        if let Some(state) = self.flow.get_binding(binding_id).cloned() {
            self.binding_history.insert(binding_id, state);
        }
        self.scopes.last_mut().expect("scope checked above").insert(
            name,
            LocalBindingInfo {
                id: binding_id,
                denotation: source.denotation.clone(),
            },
        );
        BindingDeclarationResult::Inserted(binding_id)
    }

    /// Retains the linker identity of a simple module constant declared in
    /// the module initializer itself. Unlike a seeded callable binding, this
    /// binding was just checked from source, so no new lexical slot is needed.
    ///
    /// Called only for direct module statements, after static-owner reduction.
    pub(crate) fn record_module_initializer_constant(&mut self, statement: &telos_ast::ast::Statement) {
        use telos_ast::ast::{BindingKind, Pattern, Statement};
        let Statement::Let(declaration) = statement else { return };
        let Pattern::Name { name, range } = &declaration.pattern else { return };
        if declaration.kind != BindingKind::Const {
            return;
        }
        let Some(binding) = self.scopes.last().and_then(|scope| scope.get(name)).map(|info| info.id) else {
            return;
        };
        if !self.is_static_binding(binding) || !self.flow.get_binding(binding).is_some_and(|state| state.range == *range && !state.mutable) {
            return;
        }
        let symbol = telos_modules::linker::SymbolId {
            module: self.current_module.clone(),
            name: name.clone().into_boxed_str(),
        };
        self.module_initializer_constant_ids
            .insert(binding, crate::static_constant::StaticConstantId(symbol));
    }

    /// Imports a checked module value under a fresh local binding handle and
    /// retains its canonical storage owner. The source binding's range may be
    /// owned by a different module; callers attach the local import site via
    /// the module source index rather than treating it as a body-local token.
    pub(crate) fn declare_module_value_binding(
        &mut self,
        name: String,
        source: &crate::checker::analysis::BindingState,
        phase: crate::module_bindings::ModuleBindingPhase,
        symbol: telos_modules::linker::SymbolId,
        import: Option<telos_modules::linker::ImportBindingId>,
    ) -> BindingDeclarationResult {
        let result = self.declare_checked_binding(name.clone(), source, phase);
        if let BindingDeclarationResult::Inserted(binding) = &result {
            self.seeded_module_value_origins.insert(
                *binding,
                crate::checker::analysis::CallableBindingOrigin::ModuleValue {
                    symbol: symbol.clone(),
                    import,
                },
            );
            let mut dependencies = Vec::with_capacity(2);
            if import.is_some() {
                dependencies.push(crate::checker::analysis::SemanticDependency::LinkedName(self.current_module.clone(), name));
            }
            dependencies.push(crate::checker::analysis::SemanticDependency::ModuleStaticBindings(symbol.module.clone()));
            self.module_binding_dependencies.insert(*binding, dependencies);
        }
        result
    }

    pub fn bind_callable_parameter(&mut self, name: impl Into<String>, current: TypeKnowledge, range: SourceRange) -> BindingDeclarationResult {
        self.bind_callable_parameter_with_identity(name, current, range, crate::checker::causal::CausalInvalidity::Clean, None)
    }

    pub fn bind_canonical_callable_parameter(
        &mut self,
        parameter: &crate::signature::CallableParameterSemantic,
        fallback_range: SourceRange,
    ) -> BindingDeclarationResult {
        let range = parameter.source.as_ref().map_or(fallback_range, |source| source.range);
        let body_type_fact = parameter.contract.derive_body_type(self.store);
        self.bind_callable_parameter_with_identity(
            parameter.local_name.to_string(),
            body_type_fact.to_knowledge(),
            range,
            crate::checker::causal::CausalInvalidity::Clean,
            Some(parameter.id.clone()),
        )
    }

    pub fn bind_callable_parameter_with_causal(
        &mut self,
        name: impl Into<String>,
        current: TypeKnowledge,
        range: SourceRange,
        causal_invalidity: crate::checker::causal::CausalInvalidity,
    ) -> BindingDeclarationResult {
        self.bind_callable_parameter_with_identity(name, current, range, causal_invalidity, None)
    }

    fn bind_callable_parameter_with_identity(
        &mut self,
        name: impl Into<String>,
        current: TypeKnowledge,
        range: SourceRange,
        causal_invalidity: crate::checker::causal::CausalInvalidity,
        parameter: Option<crate::identity::CallableParameterId>,
    ) -> BindingDeclarationResult {
        let current = current
            .ty()
            .map(|ty| TypeKnowledge::assumed(ty, crate::types::evidence::EvidenceOrigin::CallableSignature))
            .unwrap_or(current);
        let contract = current.ty().map(|ty| BindingContract {
            ty,
            origin: BindingContractOrigin::CallableParameter,
            source: Some(range),
        });
        self.declare_binding(BindingSeed {
            name: name.into(),
            parameter,
            range,
            contract,
            current,
            denotation: None,
            causal_invalidity,
            mutable: false,
            initialization: crate::checker::flow::InitializationState::DefinitelyInitialized,
        })
    }

    pub fn bind_contextual_block_parameter(&mut self, name: impl Into<String>, ty: TypeId, range: SourceRange) -> BindingDeclarationResult {
        // A group match proves membership of a raw raised value. As with
        // `is any Tr`, each read needs the ordinary checked opening.
        let origin = if self.handler_binders.contains(&(range, Some(ty))) && self.checked_existential_trait(ty).is_some() {
            EvidenceOrigin::Flow
        } else {
            EvidenceOrigin::ContextualDerivation
        };
        self.declare_binding(BindingSeed {
            parameter: None,
            name: name.into(),
            range,
            contract: Some(BindingContract {
                ty,
                origin: BindingContractOrigin::ContextualBlockParameter,
                source: Some(range),
            }),
            current: TypeKnowledge::assumed(ty, origin),
            denotation: None,
            causal_invalidity: crate::checker::causal::CausalInvalidity::Clean,
            mutable: false,
            initialization: crate::checker::flow::InitializationState::DefinitelyInitialized,
        })
    }

    pub fn bind_untyped_block_parameter(&mut self, name: impl Into<String>, range: SourceRange) -> BindingDeclarationResult {
        let current = if self.handler_binders.contains(&(range, None)) {
            TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::ExplicitEscape)
        } else {
            TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence)
        };
        self.declare_binding(BindingSeed {
            parameter: None,
            name: name.into(),
            range,
            contract: None,
            current,
            denotation: None,
            causal_invalidity: crate::checker::causal::CausalInvalidity::Clean,
            mutable: false,
            initialization: crate::checker::flow::InitializationState::DefinitelyInitialized,
        })
    }

    pub fn bind_pattern_binding_with_causal(
        &mut self,
        name: impl Into<String>,
        fact: ValueSemanticFact,
        range: SourceRange,
        causal_invalidity: crate::checker::causal::CausalInvalidity,
    ) -> BindingDeclarationResult {
        let contract = fact.knowledge.ty().map(|ty| BindingContract {
            ty,
            origin: BindingContractOrigin::PatternBinding,
            source: Some(range),
        });
        self.declare_binding(BindingSeed {
            parameter: None,
            name: name.into(),
            range,
            contract,
            current: fact.knowledge,
            denotation: fact.denotation,
            causal_invalidity,
            mutable: false,
            initialization: crate::checker::flow::InitializationState::DefinitelyInitialized,
        })
    }

    pub fn bind_pattern_binding(&mut self, name: impl Into<String>, fact: ValueSemanticFact, range: SourceRange) -> BindingDeclarationResult {
        self.bind_pattern_binding_with_causal(name, fact, range, crate::checker::causal::CausalInvalidity::Clean)
    }

    pub fn attach_causal_invalidity_to_binding(&mut self, binding: BindingId, causal_invalidity: crate::checker::causal::CausalInvalidity) {
        if causal_invalidity == crate::checker::causal::CausalInvalidity::Clean {
            return;
        }
        if let Some(state) = self.flow.bindings.get_mut(&binding) {
            state.causal_invalidity = state.causal_invalidity.join(causal_invalidity);
        }
    }

    pub fn lookup_binding_info(&self, name: &str) -> Option<&LocalBindingInfo> {
        for scope in self.scopes.iter().rev() {
            if let Some(info) = scope.get(name) {
                if let Some(dependencies) = self.module_binding_dependencies.get(&info.id) {
                    for dependency in dependencies {
                        self.record_semantic_dependency(dependency.clone());
                    }
                }
                return Some(info);
            }
        }
        None
    }

    pub(crate) fn binding_is_in_current_scope(&self, binding: BindingId) -> bool {
        self.scopes.last().is_some_and(|scope| scope.values().any(|info| info.id == binding))
    }

    pub(crate) fn is_enclosing_closure_binding(&self, binding: BindingId) -> bool {
        let Some(boundary) = self.closure_capture_frames.last().map(|(boundary, _)| *boundary) else {
            return false;
        };
        self.scopes.iter().take(boundary).any(|scope| scope.values().any(|info| info.id == binding))
    }

    pub(crate) fn substitute_type(&mut self, substitution: &crate::TypeSubstitution, ty: TypeId) -> TypeId {
        self.control.probe_helpers.borrow_mut().apply_substitution(substitution, self.store, ty)
    }

    pub(crate) fn query_generic_conformance_proof_cached(
        &mut self,
        subject: &crate::types::TypeTerm,
        trait_ref: &crate::TraitRef,
        environment: Option<&crate::generic_evidence::GenericEvidenceEnvironment>,
        conformance_index: Option<&crate::impls::ConformanceIndex>,
        witness_plans: Option<&crate::impls::ConformanceWitnessPlans>,
        trait_surfaces: Option<&crate::traits::TraitSurfaceTable>,
        derived_rules: Option<&crate::derived_conformance::DerivedConformanceRuleIndex>,
    ) -> crate::generic_evidence::GenericConformanceProof {
        let key = crate::generic_evidence::GenericConformanceKey::new(subject.clone(), trait_ref.clone());
        if let Some(cached) = self.control.probe_helpers.borrow_mut().conformance_proofs.get(&key, environment) {
            return cached;
        }
        let proof = crate::generic_evidence::query_generic_conformance_proof(
            subject,
            trait_ref,
            environment,
            conformance_index,
            witness_plans,
            trait_surfaces,
            derived_rules,
            Some(self.declarations),
            Some(self.hierarchy.inner()),
            Some(&mut *self.store),
        );
        self.control
            .probe_helpers
            .borrow_mut()
            .conformance_proofs
            .insert(key, environment.cloned(), proof.clone());
        proof
    }

    pub(crate) fn local_binding_type(&self, binding: BindingId) -> Option<&LocalType> {
        self.local_binding_types.get(&binding)
    }

    pub(crate) fn local_binding_types(&self) -> &BTreeMap<BindingId, LocalType> {
        &self.local_binding_types
    }

    pub(crate) fn has_terminal_control_status(&self) -> bool {
        matches!(
            self.terminal_status,
            Some(crate::checker::analysis::AnalysisStatus::Cancelled | crate::checker::analysis::AnalysisStatus::BudgetExceeded(_))
        ) || self.control.is_cancelled()
    }

    pub(crate) fn set_local_binding_type(&mut self, binding: BindingId, local_type: LocalType) {
        self.local_binding_types.insert(binding, local_type);
    }

    pub(crate) fn publish_checked_case_result_binding(&mut self, relation: crate::checker::analysis::CheckedCaseResultBinding) {
        self.checked_case_result_bindings.insert(relation.binding, relation);
    }

    /// Returns case-result provenance only while the exact binding is in a
    /// current lexical scope. Completed callable analysis retains the row for
    /// portable consumers after the lexical scope closes.
    pub(crate) fn checked_case_result_binding(&self, binding: BindingId) -> Option<&crate::checker::analysis::CheckedCaseResultBinding> {
        self.binding_is_live(binding).then(|| self.checked_case_result_bindings.get(&binding)).flatten()
    }

    pub(crate) fn binding_is_live(&self, binding: BindingId) -> bool {
        self.scopes.iter().any(|scope| scope.values().any(|info| info.id == binding))
    }

    pub(crate) fn closure_capture_depth(&self) -> usize {
        self.closure_capture_frames.len()
    }

    pub(crate) fn begin_closure_capture(&mut self) {
        self.closure_capture_frames.push((self.scopes.len(), Vec::new()));
    }

    pub(crate) fn record_local_capture(&mut self, binding: BindingId, local_type: LocalType) {
        let Some(boundary) = self.closure_capture_frames.last().map(|(boundary, _)| *boundary) else {
            return;
        };
        let is_outer_binding = self.scopes.iter().take(boundary).any(|scope| scope.values().any(|info| info.id == binding));
        if is_outer_binding {
            if let Some((_, captured)) = self.closure_capture_frames.last_mut() {
                if !captured.contains(&local_type) {
                    captured.push(local_type);
                }
            }
        }
    }

    pub(crate) fn end_closure_capture(&mut self) -> Vec<LocalType> {
        self.closure_capture_frames.pop().map(|(_, captured)| captured).unwrap_or_default()
    }

    /// Checks whether a query-local type may cross the current scope boundary.
    /// Canonical flow and metadata products never receive the local type; a
    /// successful check means the caller may publish its rigid-free contract
    /// view instead.
    pub(crate) fn check_local_type_escape(
        &mut self,
        local_type: Option<&LocalType>,
        expected: Option<TypeId>,
        additional_constraints: &[LocalConstraint],
        range: SourceRange,
    ) -> bool {
        let Some(local_type) = local_type else {
            return true;
        };
        if local_type.free_rigids().is_empty() {
            return true;
        }

        let mut constraints = self.active_local_constraints.clone();
        constraints.extend_from_slice(additional_constraints);
        if let Some(expected) = expected {
            if local_type_is_soundly_widenable(self, local_type, expected, &constraints) {
                return true;
            }
        }

        let rigids = local_type
            .free_rigids()
            .into_iter()
            .map(|rigid| format!("κ{}", rigid.0))
            .collect::<Vec<_>>()
            .join(", ");
        let outward = expected.map(|ty| self.store.format_type(ty)).unwrap_or_else(|| "inferred result".to_string());
        self.emit_diagnostic(SemanticDiagnostic::error_in(
            self.current_module.clone(),
            crate::diagnostic::DiagnosticCode::ExistentialEscape,
            format!("branch-local type {rigids} escapes into {outward}"),
            range,
        ));
        false
    }

    pub fn lookup_local(&self, name: &str) -> Option<ValueSemanticFact> {
        let Some(info) = self.lookup_binding_info(name) else {
            if self.module_value_bindings.is_some() {
                self.record_semantic_dependency(SemanticDependency::ModuleStaticBindingCatalog(self.current_module.clone()));
            }
            return None;
        };
        let state = self.flow.get_binding(info.id)?;
        Some(ValueSemanticFact {
            knowledge: state.current.clone(),
            denotation: state.denotation.clone(),
        })
    }

    pub fn lookup_local_knowledge(&self, name: &str) -> Option<TypeKnowledge> {
        if let Some(info) = self.lookup_binding_info(name) {
            if let Some(k) = self.flow.get_current_type(info.id) {
                return Some(k.clone());
            }
        }
        self.lookup_local(name).map(|f| f.knowledge)
    }

    pub fn write_existing(
        &mut self,
        name: &str,
        fact: ValueSemanticFact,
        consistency: crate::checker::binding::BindingConsistency,
        causal_invalidity: crate::checker::causal::CausalInvalidity,
    ) -> BindingWriteResult {
        let Some(info) = self.lookup_binding_info(name).cloned() else {
            return BindingWriteResult::Missing;
        };
        let result = self.flow.write(info.id, fact.knowledge, fact.denotation, consistency, causal_invalidity);
        if let Some(state) = self.flow.get_binding(info.id).cloned() {
            self.binding_history.insert(info.id, state);
        }
        result
    }

    pub(crate) fn push_loop_frame(&mut self) {
        self.loop_frames.push(LoopFlowFrame::default());
    }

    pub(crate) fn pop_loop_frame(&mut self) -> LoopFlowFrame {
        self.loop_frames.pop().unwrap_or_default()
    }

    pub(crate) fn record_continue(&mut self) {
        let state = self.flow.clone();
        if let Some(frame) = self.loop_frames.last_mut() {
            frame.continues.push(state);
        }
    }

    pub(crate) fn record_break(&mut self) {
        let state = self.flow.clone();
        if let Some(frame) = self.loop_frames.last_mut() {
            frame.breaks.push(state);
        }
    }

    /// Runs `f` and returns every semantic dependency recorded while it ran,
    /// including ones already present before the scope began. The captured set
    /// is merged back so the enclosing body keeps its full dependency set.
    pub(crate) fn capture_semantic_dependencies<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> (T, BTreeSet<SemanticDependency>) {
        let saved = std::mem::take(&mut *self.semantic_dependencies.borrow_mut());
        let value = f(self);
        let captured = std::mem::replace(&mut *self.semantic_dependencies.borrow_mut(), saved);
        self.semantic_dependencies.borrow_mut().extend(captured.iter().cloned());
        (value, captured)
    }

    /// Returns the declaration of `ty` when it is a closed nominal: a `data`,
    /// `enum`, or canonical primitive final Universe scalar (`Int`, `Float`,
    /// `Bool`, `Char`, `String`) whose inheritance policy forbids subclassing.
    /// Ordinary user classes, open `base` classes, unions, type parameters and
    /// `Dynamic` return `None`. The consulted declaration and hierarchy
    /// dependencies are recorded.
    pub(crate) fn closed_nominal_declaration(&self, ty: TypeId) -> Option<DeclarationId> {
        let declaration = self.store.nominal_origin_declaration(ty)?.clone();
        let is_canonical_closed_scalar = (declaration == self.core_ids.int
            || declaration == self.core_ids.float
            || declaration == self.core_ids.bool_
            || declaration == self.core_ids.char_
            || declaration == self.core_ids.string)
            && self.hierarchy.inheritance_policy(&declaration).is_some_and(|policy| !policy.is_base);
        (self.data_info(&declaration).is_some() || self.enum_info(&declaration).is_some() || is_canonical_closed_scalar).then_some(declaration)
    }

    /// Acquires fingerprints for trait-surface names from the separate read
    /// collector when the observation snapshot is formed.
    fn observe_surface_reads(&self) {
        for declaration in self.surface_reads.snapshot() {
            observe_semantic_dependency(
                &self.semantic_observations,
                self.observation_db,
                self.conformance_semantics,
                &SemanticDependency::TraitSurface(declaration),
            );
        }
    }

    /// Attaches database read authority to the context and tracking wrappers.
    pub fn attach_observation_db(&mut self, db: &'a crate::db::SemanticDb) {
        self.observation_db = Some(db);
        self.resolver.observation_db = Some(db);
        self.hierarchy.observation_db = Some(db);
        self.hierarchy.renew_relation_authority();
    }

    /// Finalizes the candidate and retrieves its exact captured evidence after
    /// finalization reads (notably return-contract validation) have completed.
    /// Uncaptured subjects still require the provider's disposition.
    pub(crate) fn finalize_with_observations(
        mut self,
        callable: CallableId,
        body_range: SourceRange,
        status: crate::checker::analysis::CallableAnalysisStatus,
    ) -> crate::checker::body::ObservedCallableAnalysis {
        let observations = self.semantic_observations.clone();
        let demands = self.resolver.query_demands.clone();
        let budget = self.control.budget.clone();
        let normal_returns = self.take_normal_return_exits();
        let (analysis, control) = self.finalize_with_normal_returns_and_control(callable, body_range, status, normal_returns);
        let observations = observations.borrow().clone();
        let pending_query_demands = demands.borrow().clone();
        let remaining_budget = *budget.borrow();
        crate::checker::body::ObservedCallableAnalysis {
            analysis,
            observations,
            pending_query_demands,
            control,
            remaining_budget,
        }
    }

    /// Records an explicitly consumed semantic dependency.
    pub(crate) fn record_semantic_dependency(&self, dependency: SemanticDependency) {
        record_observed_query_dependency(
            &self.semantic_dependencies,
            &self.semantic_observations,
            self.observation_db,
            self.conformance_semantics,
            dependency,
        );
    }

    /// Records the context-independent exact proof root when the checker
    /// actually consults the global exact proof path or receives no proof.
    /// Lexical assumptions and derived results stay attached to their owning
    /// evidence and are not represented by a bare proposition key.
    pub(crate) fn record_exact_conformance_query_dependency(
        &self,
        key: &crate::generic_evidence::GenericConformanceKey,
        proof: &crate::generic_evidence::GenericConformanceProof,
    ) {
        use crate::generic_evidence::{GenericConformanceEvidence, GenericConformanceProof};
        if let GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(assumed)) = proof {
            if let Some(key) = assumed.branch_dependency() {
                self.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key: key.clone() });
            }
            if let crate::generic_evidence::AssumedConformanceOrigin::Header { coordinate, .. } = &assumed.origin {
                self.record_semantic_dependency(SemanticDependency::TraitSurface(coordinate.source.trait_ref.declaration.clone()));
                self.record_semantic_dependency(SemanticDependency::TraitSurface(coordinate.instantiated.trait_ref.declaration.clone()));
            }
        }
        let context_sensitive = matches!(
            proof,
            GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::Derived(_))
        );
        if !context_sensitive && matches!(&key.subject, crate::types::parameter::TypeTerm::Canonical(_)) {
            self.record_semantic_dependency(SemanticDependency::GenericConformance(key.clone()));
        }
    }

    /// Records the propositions a projection normalization put to the global
    /// conformance index. An unreduced projection is as much an answer of that
    /// index as a selected binding, so adding a conformance must invalidate it.
    ///
    /// The goals may be open, so they are observed through their candidate
    /// catalogs rather than as standalone conformance proofs.
    pub(crate) fn record_consulted_conformances(&self, consulted: BTreeSet<crate::generic_evidence::GenericConformanceKey>) {
        if consulted.is_empty() {
            return;
        }
        self.record_contextual_dispatch_catalog_reads(&crate::generic_evidence::ContextualProofReads {
            goals: consulted,
            ..Default::default()
        });
    }

    /// Returns consumed subject names, including the trait-surface collector.
    /// The separate observation map carries captured fingerprints.
    pub(crate) fn semantic_dependencies_snapshot(&self) -> BTreeSet<SemanticDependency> {
        let mut dependencies = self.semantic_dependencies.borrow().clone();
        // Formation of `any Tr` consults the surface of `Tr`, so the checked
        // product depends on it, whether or not the form was accepted.
        dependencies.extend(self.surface_reads.snapshot().into_iter().map(SemanticDependency::TraitSurface));
        dependencies
    }

    /// Returns exact owner queries selected while their products were not yet
    /// current. Callers must discard this attempt's diagnostics and products.
    pub(crate) fn semantic_query_demands_snapshot(&self) -> BTreeSet<QueryKey> {
        self.resolver.semantic_query_demands_snapshot()
    }

    pub(crate) fn demand_static_constant(&self, id: crate::static_constant::StaticConstantId) {
        self.resolver.demand_static_constant(id);
    }

    /// Records a dispatch lookup's structural and callable-type dependencies.
    ///
    /// `DeclarationSurface` owns selector/visibility/hierarchy projection only;
    /// every query-owned callable's type contract is represented by its
    /// canonical `CallableSignature` product, including partial declarations.
    pub(crate) fn record_consumed_callable_signature(&self, callable: &CallableId, _signature: &crate::dispatch::CallableSignature) {
        // Generated constructor signatures are canonical snapshot members but
        // have no source CallableSignature query of their own. Their owner
        // ConstructorInitialization product is the dependency authority.
        if self
            .constructor_initializations
            .and_then(|products| products.get(callable))
            .is_some_and(|product| product.origin != crate::signature::ConstructorOrigin::SourceInitializer)
        {
            if let Some(owner) = callable.try_declaration_owner() {
                self.record_semantic_dependency(SemanticDependency::ConstructorInitialization(owner.clone()));
            }
            return;
        }
        let Some(owner) = callable.try_declaration_owner() else {
            self.record_semantic_dependency(SemanticDependency::CallableSignature(callable.clone()));
            return;
        };
        if !is_query_owned_module(callable.module()) || is_bootstrap_declaration(owner) || is_builtin_type_test_callable(callable) {
            return;
        }
        record_declaration_surface_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, owner);
        self.record_semantic_dependency(SemanticDependency::CallableSignature(callable.clone()));
    }

    /// Attaches compiler-owned canonical field declaration knowledge.
    pub fn attach_field_signatures(&mut self, field_signatures: &'a FieldSignatureTable) {
        self.field_signatures = Some(field_signatures);
    }

    /// Attaches compiler-owned instance field lifecycle table.
    pub fn attach_field_lifecycle(&mut self, field_lifecycle: &'a crate::checker::field_lifecycle::FieldLifecycleTable) {
        self.field_lifecycle = Some(field_lifecycle);
    }

    pub fn attach_constructor_initializations(&mut self, products: &'a crate::signature::ConstructorInitializationTable) {
        self.constructor_initializations = Some(products);
    }

    pub fn attach_class_instantiation(&mut self, table: &'a crate::class_instantiation::ClassInstantiationTable) {
        self.class_instantiation = Some(table);
    }

    pub(crate) fn is_class_effectively_abstract(&self, owner: &DeclarationId) -> bool {
        self.class_instantiation
            .and_then(|table| table.get(owner))
            .is_some_and(crate::class_instantiation::ClassInstantiationProduct::is_effectively_abstract)
    }

    pub fn attach_callable_signatures(&mut self, signatures: &'a crate::signature::CallableSignatureTable) {
        self.callable_signatures = Some(signatures);
        self.hierarchy.callable_signatures = Some(signatures);
        self.hierarchy.renew_relation_authority();
    }

    /// Attaches compiler-owned data semantics table.
    pub fn attach_data_semantics(&mut self, data_table: &'a crate::data_semantics::DataSemanticTable) {
        self.data_table = Some(data_table);
    }

    /// Supplies published trait surfaces for contexts that run before a
    /// conformance view exists.
    pub fn attach_trait_surface_table(&mut self, table: &'a crate::traits::TraitSurfaceTable) {
        self.trait_surface_table = Some(table);
    }

    pub fn attach_conformance_semantics(&mut self, view: &'a crate::trait_dispatch::ConformanceSemanticView<'a>) {
        self.conformance_semantics = Some(view);
        self.resolver.conformance_semantics = Some(view);
        self.hierarchy.authority = Some(crate::types::relation::TraitAuthority {
            conformance_index: view.conformance_index,
            witness_plans: view.witness_plans,
            trait_surfaces: view.trait_surfaces,
            derived_rules: view.derived_conformance_rules,
            declarations: self.declarations,
        });
        self.hierarchy.renew_relation_authority();
    }

    /// Reads data metadata while recording the data-declaration dependency.
    pub fn data_info(&self, owner: &DeclarationId) -> Option<&crate::data_semantics::DataInfo> {
        let info = self.data_table.and_then(|t| t.get(owner).map(|arc| &**arc));
        if info.is_some() {
            self.record_data_declaration_dependency(owner);
        }
        info
    }

    /// Attaches compiler-owned enum semantics table.
    pub fn attach_enum_semantics(&mut self, enum_table: &'a crate::enum_semantics::EnumSemanticTable) {
        self.enum_table = Some(enum_table);
    }

    /// Attaches compiler-owned associated family table.
    pub fn attach_associated_families(&mut self, associated_table: &'a crate::associated::AssociatedFamilyTable) {
        self.associated_table = Some(associated_table);
    }

    /// Reads enum metadata while recording the enum-declaration dependency.
    pub fn enum_info(&self, owner: &DeclarationId) -> Option<&crate::enum_semantics::EnumInfo> {
        let info = self.enum_table.and_then(|t| t.enums.get(owner).map(|arc| &**arc));
        if info.is_some() {
            self.record_enum_declaration_dependency(owner);
        }
        info
    }

    /// Reads variant metadata while recording the enum-declaration dependency.
    pub fn variant_info(&self, variant: &crate::identity::VariantId) -> Option<&crate::enum_semantics::VariantInfo> {
        let info = self.enum_table.and_then(|t| t.variants.get(variant).map(|arc| &**arc));
        if info.is_some() {
            self.record_enum_declaration_dependency(&variant.owner);
        }
        info
    }

    /// Reads associated family surface while recording the associated-surface dependency.
    pub fn associated_surface(&self, owner: &DeclarationId) -> Option<&crate::associated::AssociatedSurface> {
        let info = self.associated_table.and_then(|t| t.surfaces.get(owner).map(|arc| &**arc));
        if info.is_some() {
            self.record_associated_surface_dependency(owner);
        }
        info
    }

    /// Returns the dispatch resolver currently visible to this context.
    pub fn dispatch_ref(&self) -> &SurfaceDispatchResolver {
        self.dispatch.get()
    }

    /// Reads declaration metadata while recording the declaration-shell dependency.
    pub fn declaration_info(&self, declaration: &DeclarationId) -> Option<&DeclarationTypeInfo> {
        let info = self.declarations.get(declaration)?;
        record_declaration_shell_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, declaration);
        Some(info)
    }

    /// Returns whether a declaration's canonical result kind is a TypeOnly
    /// static domain. Generic algebraic declarations carry the domain in the
    /// final result of their arrow kind.
    pub fn declaration_is_type_only(&self, declaration: &DeclarationId) -> bool {
        let Some(info) = self.declaration_info(declaration) else {
            return false;
        };
        let mut kind = info.kind;
        loop {
            match self.store.get_kind(kind) {
                crate::types::kind::KindData::StaticDomain(_) => return true,
                crate::types::kind::KindData::Arrow { result, .. } => match self.store.get(*result) {
                    crate::types::store::TypeData::TypeForm(k) => kind = *k,
                    _ => return false,
                },
                _ => return false,
            }
        }
    }

    /// Reads a declaration generic signature while recording the declaration-shell dependency.
    pub fn declaration_generic_signature(&self, declaration: &DeclarationId) -> Option<crate::types::parameter::GenericSignature> {
        if !self.declarations.contains(declaration) {
            return None;
        }
        record_declaration_shell_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, declaration);
        self.declarations.generic_signature(declaration).cloned()
    }

    fn receiver_declaration(&self, receiver: TypeId) -> Option<DeclarationId> {
        let mut current = receiver;
        loop {
            match self.store.get(current) {
                TypeData::Applied { origin, .. } => current = *origin,
                TypeData::ExactCase { enum_type, .. } => current = *enum_type,
                TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => return Some(declaration.clone()),
                _ => return None,
            }
        }
    }

    pub(crate) fn specialize_self_type(&mut self, receiver: TypeId, ty: TypeId) -> TypeId {
        if let Some(origin) = self.receiver_declaration(receiver) {
            record_declaration_shell_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, &origin);
        }
        if let Some(owner) = self.current_class.as_ref() {
            record_declaration_shell_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, owner);
        }
        crate::types::substitution::specialize_self_type(self.store, self.declarations, receiver, ty)
    }

    /// Materializes one declaration-owned type template under an actual
    /// receiver, including an applied class-side type form.
    pub(crate) fn specialize_type_to_receiver(&mut self, receiver: TypeId, owner: &DeclarationId, ty: TypeId) -> Option<TypeId> {
        let specialization = specialize_receiver_to_owner(self.store, &self.hierarchy, receiver, owner, &self.control).ok()?;
        Some(crate::types::environment::TypeView::new(ty, specialization.environment).materialize(self.store))
    }

    pub(crate) fn dispatch_owner_for_lookup(&self, receiver: TypeId, lookup: crate::dispatch::DispatchLookup) -> Option<(DeclarationId, DispatchSide)> {
        match lookup {
            crate::dispatch::DispatchLookup::Super { defining_class, side } => {
                if self.trait_surface.is_some() {
                    return None;
                }
                self.hierarchy.superclass(&defining_class).cloned().map(|super_decl| (super_decl, side))
            }
            crate::dispatch::DispatchLookup::Normal => match self.store.get(receiver) {
                TypeData::ClassObject { declaration } => Some((declaration.clone(), DispatchSide::Class)),
                TypeData::Nominal { declaration } => Some((declaration.clone(), DispatchSide::Instance)),
                TypeData::Applied { origin, .. } => {
                    let mut curr_origin = *origin;
                    while let TypeData::Applied { origin: inner_origin, .. } = self.store.get(curr_origin) {
                        curr_origin = *inner_origin;
                    }
                    if let TypeData::Nominal { declaration } = self.store.get(curr_origin) {
                        Some((declaration.clone(), DispatchSide::Instance))
                    } else {
                        None
                    }
                }
                TypeData::ExactCase { enum_type, .. } => self.dispatch_owner_for_lookup(*enum_type, lookup),
                // Structural Family types are the precise compiler-owned view
                // of a bound live family. Runtime values still have the nominal
                // Universe `Family` class, so ordinary reflective members such
                // as `spec`, `selector`, `pattern`, `isExact`, and `class` must
                // resolve through that nominal surface without erasing the
                // structural member row carried by the type itself.
                TypeData::Family(_) => Some((
                    crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Family),
                    DispatchSide::Instance,
                )),
                // The top type owns the universal `Any` surface (`class`,
                // `toString`, `==`, `perform`, ...): every value answers it.
                TypeData::Any => Some((
                    crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any),
                    DispatchSide::Instance,
                )),
                TypeData::Unit
                | TypeData::Tuple(_)
                | TypeData::TupleFromPacks { .. }
                | TypeData::Record(_)
                | TypeData::Pack(_)
                | TypeData::PackFromPacks { .. } => crate::impls::structural_behavior_owner(self.store, receiver).map(|owner| (owner, DispatchSide::Instance)),
                _ => None,
            },
        }
    }

    /// Resolves direct compiler-owned behavior of a first-class type form
    /// before the universal `Any`/`Object` surface can shadow it.
    ///
    /// The generic `impl<K> TypeForm<K>` is a covering inherent impl, so its
    /// members are published on the ordinary `TypeForm` declaration surface
    /// rather than in the conditional-member table. A source expression such
    /// as `Dog` still dispatches through its class-object runtime carrier;
    /// `specialization_receiver` is the exact semantic type-form denotation.
    /// Only exact canonical TypeForm natives take this precedence. This keeps
    /// ordinary/user-defined equality and hashing on their normal dispatch
    /// path and avoids selector-spelling-based interception.
    fn direct_type_form_native_target(&mut self, receiver: TypeId, denotation: Option<TypeId>, selector: &Selector) -> Option<ResolvedDispatchResult> {
        use crate::types::classifier::{TypeValueCarrier, type_value_carrier};

        // Type literals carry their exact type-form denotation. First-class
        // runtime values carry either the broad TypeForm<K>/AnyForm classifier
        // or one of the canonical refined proper-type carriers. All of those
        // values denote type-level entities and therefore inherit TypeForm
        // identity operations; ordinary objects do not.
        let exact_denotation = denotation.is_some_and(|denotation| self.store.try_get(denotation).is_some());
        let carrier = type_value_carrier(self.store, receiver);
        let classified_form = matches!(
            carrier,
            Some(
                TypeValueCarrier::Form(_)
                    | TypeValueCarrier::AnyForm
                    | TypeValueCarrier::SubtypeOf(_)
                    | TypeValueCarrier::TestOf(_)
                    | TypeValueCarrier::Meta(_)
            )
        );
        if !exact_denotation && !classified_form {
            return None;
        }
        let proper_form = denotation.is_some_and(|denotation| self.store.is_proper_type(denotation))
            || matches!(
                carrier,
                Some(
                    TypeValueCarrier::Form(crate::types::KindId::TYPE)
                        | TypeValueCarrier::SubtypeOf(_)
                        | TypeValueCarrier::TestOf(_)
                        | TypeValueCarrier::Meta(_)
                )
            );

        let builtins = crate::typing_builtins::TypingBuiltins::shared()?;
        let result = self
            .dispatch
            .get()
            .resolve_dispatch_with_trace(&self.hierarchy, &builtins.type_form, DispatchSide::Instance, selector);
        let ResolvedDispatchResult::Found(mut resolved) = result else {
            return None;
        };
        if resolved.callable.declaration_owner() != &builtins.type_form {
            return None;
        }
        let operation = crate::const_native::ConstNativeRegistry::canonical().operation(&resolved.callable)?;
        let generic_identity = matches!(
            operation,
            crate::const_native::ConstNativeOperation::TypeFormEqual | crate::const_native::ConstNativeOperation::TypeFormHash
        );
        let proper_type_operation = matches!(
            operation,
            crate::const_native::ConstNativeOperation::TypeUnion
                | crate::const_native::ConstNativeOperation::TypeIntersection
                | crate::const_native::ConstNativeOperation::TypeSubtype
                | crate::const_native::ConstNativeOperation::TypeEquivalent
        );
        if !generic_identity && !(proper_form && proper_type_operation) {
            return None;
        }

        record_declaration_surface_dependency(
            &self.semantic_dependencies,
            &self.semantic_observations,
            self.observation_db,
            &builtins.type_form,
        );
        self.dependencies.insert(resolved.callable.clone());
        self.record_consumed_callable_signature(&resolved.callable, &resolved.signature);
        resolved = Box::new(self.authorize_dispatch(*resolved));
        if let Some(expression) = self.current_expression_id() {
            self.resolved_callables.insert(expression, resolved.callable.clone());
        }
        Some(ResolvedDispatchResult::Found(resolved))
    }

    /// Walks the acyclic canonical type-value carrier lattice for instance
    /// member lookup: `ClassObject(C) -> Meta<C> -> TestOf<C> -> SubtypeOf<C>`
    /// (for proper-kinded `C`) and `Type -> SubtypeOf<Any>`. This lets refined
    /// carriers and class objects inherit `asTest`, `admits`, and `narrow`
    /// with their exact upper bound specialized.
    fn carrier_dispatch_supertype(&mut self, receiver: TypeId, denotation: Option<TypeId>, selector: &Selector) -> Option<TypeId> {
        use crate::types::classifier::{TypeValueCarrier, type_value_carrier};
        let builtins = crate::typing_builtins::TypingBuiltins::shared()?;
        if let TypeData::ClassObject { declaration } = self.store.get(receiver).clone() {
            let info = self.declarations.get(&declaration)?;
            if self.store.kind_of(info.form) != crate::types::KindId::TYPE {
                // An applied generic type form has a descriptor with the
                // origin's class-object identity for class-side sends. Its
                // checked denotation, not the unsaturated origin, supplies
                // the bound for instance-side type-value behavior. It is
                // not implicitly a runtime test carrier.
                let form = denotation.filter(|&form| {
                    self.store.is_proper_type(form)
                        && matches!(self.store.get(form), TypeData::Applied { .. })
                        && self.store.nominal_origin_declaration(form) == Some(&declaration)
                })?;
                let origin = self.declarations.get(&builtins.subtype_of)?.form;
                return self.store.apply_type_form(origin, &[form]).ok();
            }
            let meta_origin = self.declarations.get(&builtins.meta)?.form;
            return self.store.apply_type_form(meta_origin, &[info.form]).ok();
        }
        let carrier = type_value_carrier(self.store, receiver)?;
        let (decl, bound) = match carrier {
            TypeValueCarrier::Meta(bound) => (&builtins.test_of, bound),
            TypeValueCarrier::TestOf(bound) => (&builtins.subtype_of, bound),
            TypeValueCarrier::Form(kind) if kind == crate::types::KindId::TYPE => (&builtins.subtype_of, self.store.any()),
            TypeValueCarrier::SubtypeOf(_) => {
                // TypeForm is represented canonically by TypeData::TypeForm,
                // but its source inherent impl retains a nominal head with
                // the exact Kind value. Project that admitted head only when
                // it denotes Kind::Type, never a different kind or open impl.
                let owner = crate::impls::InherentImplTarget::Declaration(builtins.type_form.clone());
                let member = self
                    .dispatch
                    .get()
                    .get_conditional_members(&owner)?
                    .get_member(DispatchSide::Instance, selector)?;
                let head = member.domain.head_type;
                let TypeData::Applied { origin, arguments } = self.store.get(head) else {
                    return None;
                };
                if !matches!(self.store.get(*origin), TypeData::Nominal { declaration } if *declaration == builtins.type_form) {
                    return None;
                }
                let [crate::types::store::StaticArgument::Value(value)] = arguments.as_ref() else {
                    return None;
                };
                let crate::static_value::StaticValueData::Variant(id) = self.store.value_data(*value)? else {
                    return None;
                };
                let value = self.store.values().get_variant(*id).ok()?;
                if value.variant.owner == builtins.kind && value.variant.selector.encode() == "Type" && value.fields.is_empty() {
                    return Some(head);
                }
                return None;
            }
            TypeValueCarrier::AnyForm | TypeValueCarrier::Form(_) => return None,
        };
        let origin = self.declarations.get(decl)?.form;
        self.store.apply_type_form(origin, &[bound]).ok()
    }

    fn conditional_selected_call_capability(
        &mut self,
        selection: crate::dispatch::ConditionalDispatchSelection,
        domain: &crate::impls::InherentImplDomain,
        applicability: crate::impls::InherentImplSpecialization,
    ) -> Option<crate::dispatch::ConditionalSelectedCallCapability> {
        if applicability.impl_id != selection.impl_id {
            return None;
        }
        let provenance = applicability.conformance_provenance.as_ref()?;
        let required = domain
            .constraints
            .iter()
            .filter(|constraint| matches!(constraint, crate::types::parameter::GenericConstraint::Conforms { .. }))
            .count();
        if provenance.len() != required {
            return None;
        }
        for binding in provenance.iter() {
            self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                binding.callee_conformance.trait_ref.declaration.clone(),
            ));
            match &binding.source {
                crate::checker::analysis::GenericCallConformanceSource::Exact { evidence } => {
                    self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(evidence.source_head.clone()));
                }
                crate::checker::analysis::GenericCallConformanceSource::Forwarded { caller_conformance } => {
                    self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                        caller_conformance.trait_ref.declaration.clone(),
                    ));
                }
                crate::checker::analysis::GenericCallConformanceSource::Derived { evidence } => {
                    self.record_derived_conformance_dependencies(evidence);
                }
                crate::checker::analysis::GenericCallConformanceSource::CompilerDerived { evidence } => {
                    self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                        evidence.key.trait_ref.declaration.clone(),
                    ));
                }
            }
        }
        Some(crate::dispatch::ConditionalSelectedCallCapability { selection, applicability })
    }

    fn record_derived_conformance_dependencies(&mut self, evidence: &crate::generic_evidence::DerivedConformanceEvidence) {
        match &evidence.origin {
            crate::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(
                    exact_source.source_head.clone(),
                ));
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                    exact_source.exact_trait_ref.declaration.clone(),
                ));
            }
            crate::generic_evidence::DerivedConformanceOrigin::GuardedRule { rule, exact_trait_ref, .. } => {
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(rule.head_id.clone()));
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(exact_trait_ref.declaration.clone()));
            }
        }
        for nested in evidence.nested.iter() {
            if let crate::generic_evidence::NestedGenericEvidence::Conformance(nested) = nested {
                match nested {
                    crate::generic_evidence::GenericConformanceEvidence::Exact(evidence) => {
                        self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(evidence.source_head.clone()));
                        self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                            evidence.exact_trait_ref.declaration.clone(),
                        ));
                    }
                    crate::generic_evidence::GenericConformanceEvidence::Derived(evidence) => self.record_derived_conformance_dependencies(evidence),
                    crate::generic_evidence::GenericConformanceEvidence::Assumed(evidence) => {
                        self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                            evidence.key.trait_ref.declaration.clone(),
                        ));
                    }
                    crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(evidence) => {
                        self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                            evidence.key.trait_ref.declaration.clone(),
                        ));
                    }
                }
            }
        }
    }

    /// Records the exact semantic inputs consumed by an algebraic
    /// realization capability selection.
    pub(crate) fn record_contextual_realization_dependencies(&mut self, selection: &crate::checker::analysis::RealizationCapabilitySelection) {
        match selection {
            crate::checker::analysis::RealizationCapabilitySelection::Evidenced(selection) => {
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitHeader(
                    selection.exact_trait_ref.declaration.clone(),
                ));
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                    selection.exact_trait_ref.declaration.clone(),
                ));
                match &selection.evidence {
                    crate::generic_evidence::GenericConformanceEvidence::Exact(evidence) => {
                        self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(evidence.source_head.clone()));
                    }
                    crate::generic_evidence::GenericConformanceEvidence::Derived(evidence) => self.record_derived_conformance_dependencies(evidence),
                    crate::generic_evidence::GenericConformanceEvidence::Assumed(evidence) => {
                        self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                            evidence.key.trait_ref.declaration.clone(),
                        ));
                    }
                    crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(evidence) => {
                        self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                            evidence.key.trait_ref.declaration.clone(),
                        ));
                    }
                }
                if let Some(callable) = &selection.callable {
                    self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::CallableSignature(callable.clone()));
                }
            }
            crate::checker::analysis::RealizationCapabilitySelection::Assumed(selection) => {
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitHeader(
                    selection.conformance.trait_ref.declaration.clone(),
                ));
                self.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                    selection.conformance.trait_ref.declaration.clone(),
                ));
            }
        }
    }

    /// Re-establishes the current expression's dispatch facts from the
    /// orientation that was actually selected.
    ///
    /// Dispatch resolution records its result per expression. A bilateral
    /// operator resolves both orientations for one expression, so the probe
    /// resolved last would otherwise leave its callable and conditional
    /// capability attached to a call that selected the other orientation.
    #[allow(unused)]
    pub(crate) fn record_selected_dispatch(&mut self, resolved: &crate::dispatch::ResolvedDispatch) {
        self.record_selected_dispatch_with_alternate(resolved, None);
    }

    /// Records the selected orientation together with the conditional
    /// capability of the other bilateral orientation, when that orientation
    /// resolved to a conditional member. The alternate is entered only after
    /// the selected candidate is absent or declines.
    pub(crate) fn record_selected_dispatch_with_alternate(
        &mut self,
        resolved: &crate::dispatch::ResolvedDispatch,
        alternate: Option<&crate::dispatch::ResolvedDispatch>,
    ) {
        if let Some(expression) = self.current_expression_id() {
            match alternate.and_then(|alternate| alternate.conditional_capability.clone()) {
                Some(capability)
                    if resolved
                        .conditional_capability
                        .as_ref()
                        .is_none_or(|selected| selected.selection != capability.selection) =>
                {
                    self.resolved_alternate_conditional_capabilities.insert(expression, capability);
                }
                _ => {
                    self.resolved_alternate_conditional_capabilities.remove(&expression);
                }
            }
        }
        self.record_selected_dispatch_inner(resolved);
    }

    fn record_selected_dispatch_inner(&mut self, resolved: &crate::dispatch::ResolvedDispatch) {
        let Some(expression) = self.current_expression_id() else { return };
        self.resolved_callables.insert(expression, resolved.callable.clone());
        match resolved.conditional.clone() {
            Some(selection) => {
                self.resolved_conditional_dispatches.insert(expression, selection);
            }
            None => {
                self.resolved_conditional_dispatches.remove(&expression);
            }
        }
        match resolved.conditional_capability.clone() {
            Some(capability) => {
                self.resolved_conditional_capabilities.insert(expression, capability);
            }
            None => {
                self.resolved_conditional_capabilities.remove(&expression);
            }
        }
    }

    /// Specializes one parameter's type and caller-facing contract (fixed or
    /// rest lane) through `specialize`, keeping `ty` and `contract` in step.
    pub(crate) fn specialize_parameter_with(&mut self, parameter: &mut crate::dispatch::CallableParameter, specialize: &dyn Fn(&mut Self, TypeId) -> TypeId) {
        parameter.ty = parameter.ty.map_type(|ty| specialize(self, ty));
        parameter.contract = match &parameter.contract {
            crate::dispatch::CallableParameterContract::Fixed(ty) => crate::dispatch::CallableParameterContract::Fixed(ty.map_type(|ty| specialize(self, ty))),
            crate::dispatch::CallableParameterContract::Rest { mode, contract } => crate::dispatch::CallableParameterContract::Rest {
                mode: *mode,
                contract: match contract {
                    crate::dispatch::RestValueContractKnowledge::Element(ty) => {
                        crate::dispatch::RestValueContractKnowledge::Element(ty.map_type(|ty| specialize(self, ty)))
                    }
                    crate::dispatch::RestValueContractKnowledge::Lane(lane_id) => crate::dispatch::RestValueContractKnowledge::Lane(specialize(self, *lane_id)),
                    crate::dispatch::RestValueContractKnowledge::Unconstrained => crate::dispatch::RestValueContractKnowledge::Unconstrained,
                    crate::dispatch::RestValueContractKnowledge::Invalid(reason) => crate::dispatch::RestValueContractKnowledge::Invalid(reason.clone()),
                },
            },
        };
    }

    pub(crate) fn specialize_dispatch_signature(
        &mut self,
        receiver: TypeId,
        declaring_owner: &DeclarationId,
        mut signature: crate::dispatch::CallableSignature,
    ) -> Result<(crate::dispatch::CallableSignature, ReceiverSpecialization), ReceiverSpecializationFailure> {
        let specialization = specialize_receiver_to_owner(&mut *self.store, &self.hierarchy, receiver, declaring_owner, &self.control)?;
        let environment = specialization.environment.clone();
        let specialize_type = |ctx: &mut Self, ty| {
            let self_specialized = ctx.specialize_self_type(receiver, ty);
            crate::types::environment::TypeView::new(self_specialized, environment.clone()).materialize(ctx.store)
        };
        let specialize_knowledge = |ctx: &mut Self, knowledge: TypeKnowledge| {
            if let Some(ty) = knowledge.ty()
                && let TypeData::Parameter(parameter) = ctx.store.get(ty)
                && environment.is_dynamic(*parameter)
            {
                return TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::ExplicitEscape);
            }
            knowledge.map_type(|ty| specialize_type(ctx, ty))
        };
        for parameter in &mut signature.parameters {
            parameter.ty = specialize_knowledge(self, parameter.ty.clone());
            parameter.contract = match &parameter.contract {
                crate::dispatch::CallableParameterContract::Fixed(ty) => {
                    crate::dispatch::CallableParameterContract::Fixed(specialize_knowledge(self, ty.clone()))
                }
                crate::dispatch::CallableParameterContract::Rest { mode, contract } => crate::dispatch::CallableParameterContract::Rest {
                    mode: *mode,
                    contract: match contract {
                        crate::dispatch::RestValueContractKnowledge::Element(ty) => {
                            crate::dispatch::RestValueContractKnowledge::Element(specialize_knowledge(self, ty.clone()))
                        }
                        crate::dispatch::RestValueContractKnowledge::Lane(lane_id) => {
                            crate::dispatch::RestValueContractKnowledge::Lane(specialize_type(self, *lane_id))
                        }
                        crate::dispatch::RestValueContractKnowledge::Unconstrained => crate::dispatch::RestValueContractKnowledge::Unconstrained,
                        crate::dispatch::RestValueContractKnowledge::Invalid(reason) => crate::dispatch::RestValueContractKnowledge::Invalid(reason.clone()),
                    },
                },
            };
        }
        signature.return_type = specialize_knowledge(self, signature.return_type.clone());
        if let Some(mut generics) = signature.generics.take() {
            generics.constraints = generics
                .constraints
                .iter()
                .map(|constraint| {
                    let constraint = crate::types::substitution::specialize_self_generic_constraint(self.store, self.declarations, receiver, constraint);
                    crate::types::parameter::map_generic_constraint(
                        &constraint,
                        self,
                        |ctx, ty| crate::types::environment::TypeView::new(ty, environment.clone()).materialize(ctx.store),
                        |ctx, self_term| {
                            let ty = ctx.store.self_type(self_term.clone());
                            crate::types::parameter::TypeTerm::Canonical(
                                crate::types::environment::TypeView::new(ty, environment.clone()).materialize(ctx.store),
                            )
                        },
                    )
                })
                .collect();
            let constraint_mentions_parameter = |term: &crate::types::parameter::TypeTerm, parameter| match term {
                crate::types::parameter::TypeTerm::Canonical(ty) => self.store.contains_type_parameter(*ty, parameter),
                crate::types::parameter::TypeTerm::SelfType(_) | crate::types::parameter::TypeTerm::Infer(_) => false,
            };
            let parameter_contract_mentions = |contract: &crate::dispatch::CallableParameterContract, p| match contract {
                crate::dispatch::CallableParameterContract::Fixed(ty) => ty.ty().is_some_and(|ty| self.store.contains_type_parameter(ty, p)),
                crate::dispatch::CallableParameterContract::Rest { contract, .. } => match contract {
                    crate::dispatch::RestValueContractKnowledge::Element(ty) => ty.ty().is_some_and(|ty| self.store.contains_type_parameter(ty, p)),
                    crate::dispatch::RestValueContractKnowledge::Lane(lane_id) => self.store.contains_type_parameter(*lane_id, p),
                    crate::dispatch::RestValueContractKnowledge::Unconstrained => false,
                    crate::dispatch::RestValueContractKnowledge::Invalid(_) => false,
                },
            };
            let remains_in_signature = generics.parameters.iter().copied().any(|parameter| {
                signature.parameters.iter().any(|p| parameter_contract_mentions(&p.contract, parameter))
                    || signature.return_type.ty().is_some_and(|ty| self.store.contains_type_parameter(ty, parameter))
                    || generics.constraints.iter().any(|constraint| match constraint {
                        crate::types::parameter::GenericConstraint::Subtype { lower, upper }
                        | crate::types::parameter::GenericConstraint::Equivalent { left: lower, right: upper } => {
                            constraint_mentions_parameter(lower, parameter) || constraint_mentions_parameter(upper, parameter)
                        }
                        crate::types::parameter::GenericConstraint::Conforms { subject, trait_ref } => {
                            constraint_mentions_parameter(subject, parameter)
                                || trait_ref.arguments.iter().any(|&arg| self.store.contains_type_parameter(arg, parameter))
                        }
                    })
            });
            // A callable may have no callable-owned binders while its `where`
            // clause constrains a declaration-owned parameter (for example, a
            // generic class constructor requiring `I |= Iterator`). Keep that
            // contract through receiver specialization so call checking can
            // discharge and publish its proof even when `parameters` is empty.
            let retained = remains_in_signature || !generics.constraints.is_empty();
            signature.phantom_generic_arity = if retained { 0 } else { generics.parameters.len() };
            signature.generics = retained.then_some(generics);
        }
        Ok((signature, specialization))
    }

    fn resolve_exact_case_conditional(
        &mut self,
        specialization_receiver: TypeId,
        side: DispatchSide,
        selector: &Selector,
        visited_owners: Box<[DeclarationId]>,
    ) -> ConditionalLookup {
        let variant = match self.store.get(specialization_receiver) {
            TypeData::ExactCase { variant, .. } => self.store.variant_identity(*variant).clone(),
            _ => return ConditionalLookup::Missing,
        };
        let Some(cond_set) = self
            .dispatch
            .get()
            .get_conditional_members(&crate::impls::InherentImplTarget::ExactEnumCase(variant.clone()))
            .cloned()
        else {
            return ConditionalLookup::Missing;
        };
        let Some(member) = cond_set.get_member(side, selector) else {
            return ConditionalLookup::Missing;
        };
        let proof_context = crate::impls::ConditionalImplProofContext {
            lexical_evidence: Some(&self.generic_evidence),
            conformance_index: self.conformance_semantics.map(|view| view.conformance_index),
            witness_plans: self.conformance_semantics.map(|view| view.witness_plans),
            trait_surfaces: self.conformance_semantics.map(|view| view.trait_surfaces),
            derived_rules: self.conformance_semantics.map(|view| view.derived_conformance_rules),
            declarations: Some(self.declarations),
        };
        let app = self.control.relation(|budget, cancel| {
            crate::impls::check_impl_domain_applicability_with_proofs_with_control(
                self.store,
                &self.hierarchy,
                &member.domain,
                specialization_receiver,
                specialization_receiver,
                &self.ambient_constraints,
                &proof_context,
                budget,
                cancel,
            )
        });
        let spec = match decide_conditional_candidate(app) {
            ConditionalCandidateDecision::Selected(spec) => spec,
            ConditionalCandidateDecision::NotApplicable => return ConditionalLookup::Missing,
            ConditionalCandidateDecision::Terminal(terminal) => return ConditionalLookup::Terminal(terminal),
        };

        let selection = crate::dispatch::ConditionalDispatchSelection {
            impl_id: member.impl_id.clone(),
            callable: member.callable.clone(),
            declaring_owner: variant.owner.clone(),
            side,
        };
        let Some(capability) = self.conditional_selected_call_capability(selection.clone(), &member.domain, spec) else {
            return ConditionalLookup::Terminal(incomplete_provenance_terminal());
        };

        let mut signature = crate::checker::declaration_signature::project_declaration_contract(&member.signature_template);
        let unspecialized_return = signature.return_type.clone();
        let mut environment = capability.applicability.environment.clone();
        if !member.is_conditionally_applicable
            && let Ok(owner_spec) = specialize_receiver_to_owner(&mut *self.store, &self.hierarchy, specialization_receiver, &variant.owner, &self.control)
        {
            for (&parameter, &ty) in &owner_spec.environment.bindings {
                let _ = environment.bind_param(parameter, ty);
            }
            for (&parameter, &value) in &owner_spec.environment.value_bindings {
                let _ = environment.bind_value(parameter, value);
            }
            for (&parameter, &row) in &owner_spec.environment.row_bindings {
                let _ = environment.bind_row(parameter, row);
            }
            for &parameter in &owner_spec.environment.dynamic_bindings {
                let _ = environment.bind_dynamic(parameter);
            }
        }
        let specialize_type = |ctx: &mut Self, ty| {
            let self_specialized = ctx.specialize_self_type(specialization_receiver, ty);
            crate::types::environment::TypeView::new(self_specialized, environment.clone()).materialize(ctx.store)
        };
        for parameter in &mut signature.parameters {
            self.specialize_parameter_with(parameter, &specialize_type);
        }
        signature.return_type = signature.return_type.map_type(|ty| specialize_type(self, ty));
        self.dependencies.insert(member.callable.clone());
        self.record_consumed_callable_signature(&member.callable, &signature);
        if let Some(expression) = self.current_expression_id() {
            self.resolved_callables.insert(expression, member.callable.clone());
            // The exact-case table also contains unconditional and covering
            // members. They are installed on the case behavior class, not in
            // the detached conditional-method registry.
            if member.is_conditionally_applicable {
                self.resolved_conditional_dispatches.insert(expression, selection.clone());
                self.resolved_conditional_capabilities.insert(expression, capability.clone());
            }
        }
        ConditionalLookup::Selected(Box::new(ResolvedDispatch {
            callable: member.callable.clone(),
            signature,
            visibility: member.visibility,
            access_denied: false,
            specialization: Some(crate::dispatch::DispatchSignatureSpecialization {
                receiver: specialization_receiver,
                declaring_owner: variant.owner.clone(),
                environment,
                path: Box::new([]),
                unspecialized_return,
                receiver_parameters_unsaturated: false,
            }),
            conditional: member.is_conditionally_applicable.then_some(selection),
            conditional_capability: member.is_conditionally_applicable.then_some(capability),
            trait_dispatch: None,
            abstract_contract: false,
            visited_owners,
        }))
    }

    pub(crate) fn resolve_dispatch_target(&mut self, receiver: TypeId, selector: &Selector, lookup: crate::dispatch::DispatchLookup) -> ResolvedDispatchResult {
        self.resolve_dispatch_target_with_specialization(receiver, None, DispatchSide::Instance, selector, lookup)
    }

    /// Grounds a symbolic row-preserving surface operator chain to a concrete
    /// `Surface` row: `C::Surface` grounds to the viewer surface of `C`
    /// (exactly what relation uses for nominal-to-protocol), idempotent
    /// `S::Surface::Surface` collapses, and each operator above is re-evaluated
    /// over the grounded subject. Returns `None` when any layer stays
    /// symbolic, so the caller keeps its ordinary fallback.
    fn ground_surface_operator_receiver(&mut self, receiver: TypeId, depth: u32) -> Option<TypeId> {
        use crate::types::type_member::{ProjectionSubject, TypeLevelProjection};
        const MAX_SURFACE_OPERATOR_DEPTH: u32 = 32;
        if depth > MAX_SURFACE_OPERATOR_DEPTH {
            return None;
        }
        if matches!(self.store.get(receiver), TypeData::Surface(_) | TypeData::RecursiveSurface(_)) {
            return Some(receiver);
        }
        let receiver = crate::impls::collapse_idempotent_behavioral_surface(self.store, receiver);
        if let Some(subject) = crate::types::projection::behavioral_surface_subject(self.store, receiver) {
            if crate::types::projection::is_protocol_form(self.store, subject) {
                return self.ground_surface_operator_receiver(subject, depth + 1);
            }
            let surface = crate::types::relation::TypeHierarchy::behavioral_surface(&self.hierarchy, self.store, subject);
            let surface = surface?;
            return matches!(self.store.get(surface), TypeData::Surface(_) | TypeData::RecursiveSurface(_)).then_some(surface);
        }
        let TypeData::TypeMemberProjection(projection) = self.store.get(receiver).clone() else {
            return None;
        };
        let ProjectionSubject::Type(subject) = projection.subject else {
            return None;
        };
        let grounded_subject = self.ground_surface_operator_receiver(subject, depth + 1)?;
        let kind = self.store.kind_of(receiver);
        let rebuilt = self.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(grounded_subject),
                selector: projection.selector,
                arguments: projection.arguments,
                source_declaration: projection.source_declaration,
                viewer: projection.viewer,
            },
            kind,
        );
        let normalized = crate::checker::iteration::normalize_projection(self, rebuilt).type_id()?;
        matches!(self.store.get(normalized), TypeData::Surface(_) | TypeData::RecursiveSurface(_)).then_some(normalized)
    }

    /// Re-normalizes a symbolic mapped surface over a nominal behavioral
    /// surface with this checker's member-surface-aware hierarchy, returning
    /// the rebuilt `Surface` row type when every operator reduces.
    pub(crate) fn ground_mapped_surface_receiver(&mut self, receiver: TypeId) -> Option<TypeId> {
        if !crate::types::projection::is_groundable_mapped_surface(self.store, receiver) {
            return None;
        }
        let empty_surfaces = crate::traits::TraitSurfaceTable::new();
        let evidence = self.generic_evidence.clone();
        let mut consulted = std::collections::BTreeSet::new();
        let normalized = {
            let mut budget = self.control.budget.borrow_mut();
            let mut context = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::Generic {
                    evidence: &evidence,
                    conformance_index: self.conformance_semantics.map(|cs| cs.conformance_index),
                    witness_plans: self.conformance_semantics.map(|cs| cs.witness_plans),
                    trait_surfaces: self.conformance_semantics.map(|cs| cs.trait_surfaces).unwrap_or(&empty_surfaces),
                    derived_rules: self.conformance_semantics.map(|cs| cs.derived_conformance_rules),
                    declarations: self.declarations,
                    hierarchy: &self.hierarchy,
                },
                &mut budget,
                &self.control.cancellation,
            )
            .with_inhabitance_resolver(&self.resolver)
            .with_consulted_conformances(&mut consulted);
            crate::types::normalize_type(self.store, receiver, &mut context)
        };
        self.record_consulted_conformances(consulted);
        let grounded = match normalized {
            crate::types::projection::ProjectionNormalizationResult::Cancelled => {
                self.record_terminal_status(AnalysisStatus::Cancelled);
                return None;
            }
            crate::types::projection::ProjectionNormalizationResult::BudgetExceeded(report) => {
                self.record_terminal_status(AnalysisStatus::BudgetExceeded(report));
                return None;
            }
            other => other.type_id()?,
        };
        matches!(self.store.get(grounded), TypeData::Surface(_) | TypeData::RecursiveSurface(_)).then_some(grounded)
    }

    /// Types a send on a structural protocol receiver from its effective
    /// row entry (step 2 of "Typing a send"). The send stays a dynamic selector
    /// send; no nominal callable is selected. A unique required declared rest
    /// entry retains its original formals for argument binding and lane checks.
    fn resolve_surface_row_target(&mut self, receiver: TypeId, selector: &Selector) -> Option<ResolvedDispatchResult> {
        let (TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id)) = self.store.get(receiver) else {
            return None;
        };
        let row = self.store.surface_row(*row_id).clone();
        let missing = ResolvedDispatchResult::Missing { visited_owners: Box::new([]) };
        use crate::types::row::EffectiveSurfaceRoute;
        use telos_common::selector::SurfaceRestDomain;
        let (minimum, arms, declared) = match row.effective_route(selector) {
            EffectiveSurfaceRoute::Exact(entry) if !entry.optional => (selector, entry.arms.as_ref(), None),
            EffectiveSurfaceRoute::Declared(entry) if !entry.optional && entry.arms.len() == 1 => {
                let SurfaceRestDomain::Declared(domain) = &entry.domain else {
                    return Some(missing);
                };
                (domain.fixed(), entry.arms.as_ref(), Some(&entry.domain))
            }
            _ => return Some(missing),
        };
        if arms.is_empty() {
            return Some(missing);
        }
        let any = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any);
        let mut candidates = Vec::with_capacity(arms.len());
        for arm in arms {
            let TypeData::Callable(callable) = self.store.get(arm.signature).clone() else {
                return Some(ResolvedDispatchResult::Dynamic);
            };
            if let Some(domain) = declared {
                if !arm.routable
                    || crate::types::row::declared_rest_domain(minimum.clone(), &callable.parameters).as_ref() != Some(domain)
                    || !domain.contains(selector)
                {
                    return Some(missing);
                }
            } else if callable.parameters.iter().any(|p| p.is_rest()) {
                return Some(missing);
            }
            let parameters = callable
                .parameters
                .iter()
                .enumerate()
                .map(|(index, parameter)| {
                    let knowledge = TypeKnowledge::established(parameter.ty, crate::types::evidence::EvidenceOrigin::DeclarationSemantics);
                    let mut lowered = super::call::structural_formal_parameter_with_knowledge(self.store, parameter, knowledge)?;
                    lowered.local_name = format!("_{index}");
                    if let Some(label) = &parameter.label {
                        lowered = lowered.with_label(label.to_string());
                    }
                    Some(lowered)
                })
                .collect::<Option<Vec<_>>>();
            let Some(parameters) = parameters else {
                return Some(missing);
            };
            let signature = crate::dispatch::CallableSignature::new(
                minimum.clone(),
                parameters,
                TypeKnowledge::established(callable.return_type, crate::types::evidence::EvidenceOrigin::DeclarationSemantics),
            );
            candidates.push(ResolvedDispatch {
                callable: CallableId::new(any.clone(), selector.clone(), DispatchSide::Instance),
                signature,
                visibility: crate::surface::MemberVisibility::Public,
                access_denied: false,
                specialization: None,
                conditional: None,
                conditional_capability: None,
                trait_dispatch: None,
                abstract_contract: true,
                visited_owners: Box::new([]),
            });
        }
        if candidates.len() == 1 {
            return Some(ResolvedDispatchResult::Found(Box::new(candidates.pop().expect("one surface arm"))));
        }
        let route_entry = crate::routes::DispatchEntryId::new(any.clone(), minimum.clone(), DispatchSide::Instance);
        let route_candidates = candidates
            .iter()
            .map(|candidate| crate::routes::RouteCandidate {
                callable: candidate.callable.clone(),
                signature: candidate.signature.clone(),
                is_final: false,
                is_intrinsic: false,
                declared_result: true,
                range: None,
            })
            .collect::<Vec<_>>();
        let formed = {
            let mut env = crate::routes::RouteRelationEnv {
                store: self.store,
                hierarchy: &self.hierarchy,
            };
            crate::routes::form_declared_route_set(&mut env, route_entry, &route_candidates)
        };
        if let Ok(route) = formed {
            let route = Arc::new(route);
            let signature = crate::routes::route_entry_signature(self.store, &route);
            return Some(ResolvedDispatchResult::Found(Box::new(ResolvedDispatch {
                callable: CallableId::new(any, selector.clone(), DispatchSide::Instance),
                signature,
                visibility: crate::surface::MemberVisibility::Public,
                access_denied: false,
                specialization: None,
                conditional: None,
                conditional_capability: None,
                trait_dispatch: None,
                abstract_contract: true,
                visited_owners: Box::new([]),
            })));
        }
        Some(ResolvedDispatchResult::Ambiguous(candidates))
    }

    fn resolve_trait_contract_target(
        &mut self,
        receiver: TypeId,
        selector: &Selector,
        lookup: &crate::dispatch::DispatchLookup,
    ) -> Option<ResolvedDispatchResult> {
        if !matches!(lookup, crate::dispatch::DispatchLookup::Normal) {
            return None;
        }
        let TypeData::SelfType(self_term) = self.store.get(receiver) else {
            return None;
        };
        let surface = self.trait_surface?;
        if self_term.owner != surface.declaration
            || self_term.side != DispatchSide::Instance
            || self_term.role != crate::types::parameter::SelfRole::InstanceType
        {
            return None;
        }
        let mut members = surface.members_for_selector(selector, DispatchSide::Instance);
        let Some(member) = members.next() else {
            // `where Self |= Other` promises `Other` without making it a
            // supertrait, so its requirements are absent from this surface.
            // They are reached through the header witness instead.
            return self
                .resolve_assumed_trait_target(receiver, selector, DispatchSide::Instance)
                .or_else(|| {
                    Some(ResolvedDispatchResult::Missing {
                        visited_owners: Box::new([surface.declaration.clone()]),
                    })
                });
        };
        // Several requirements with one selector (from distinct supertraits),
        // or one requirement with several application contracts, cannot be
        // chosen between by an unqualified send on abstract `Self`.
        let others = members.collect::<Vec<_>>();
        if !others.is_empty() || member.origin.has_multiple_applications() {
            self.record_ambiguous_trait_requirements(std::iter::once(member).chain(others.iter().copied()));
            let ambiguous = std::iter::once(member)
                .chain(others)
                .flat_map(|member| member.contracts().map(move |signature| (member, signature)))
                .map(|(member, signature)| ResolvedDispatch {
                    callable: member.callable.clone(),
                    signature: crate::checker::declaration_signature::project_semantic_signature(signature),
                    visibility: member.visibility,
                    access_denied: false,
                    specialization: None,
                    conditional: None,
                    conditional_capability: None,
                    trait_dispatch: None,
                    abstract_contract: true,
                    visited_owners: Box::new([surface.declaration.clone()]),
                })
                .collect();
            return Some(ResolvedDispatchResult::Ambiguous(ambiguous));
        }
        let signature = crate::checker::declaration_signature::project_semantic_signature(&member.signature);
        self.dependencies.insert(member.callable.clone());
        self.record_semantic_dependency(SemanticDependency::TraitSurface(surface.declaration.clone()));
        let site = crate::trait_dispatch::TraitDispatchSite::AbstractRequirement {
            requirement: member.requirement.clone(),
        };
        if let Some(expression) = self.current_expression_id() {
            self.resolved_callables.insert(expression, member.callable.clone());
            self.resolved_trait_dispatches.insert(expression, site.clone());
        }
        Some(ResolvedDispatchResult::Found(Box::new(self.authorize_dispatch(ResolvedDispatch {
            callable: member.callable.clone(),
            signature,
            visibility: member.visibility,
            access_denied: false,
            specialization: None,
            conditional: None,
            conditional_capability: None,
            trait_dispatch: Some(site),
            abstract_contract: true,
            visited_owners: Box::new([surface.declaration.clone()]),
        }))))
    }

    fn resolve_assumed_trait_target(&mut self, receiver: TypeId, selector: &Selector, side: DispatchSide) -> Option<ResolvedDispatchResult> {
        let mut assumed_candidates = Vec::new();
        // An existential receiver carries evidence for its own trait: it acts as
        // an assumed `any Tr |= Tr`, whose elaborated surface already includes
        // inherited requirements, so ambiguity rules match bounded receivers.
        let existential_key = match self.store.get(receiver) {
            crate::types::store::TypeData::Existential { trait_ref, .. } => Some(crate::generic_evidence::GenericConformanceKey::new(
                crate::types::parameter::TypeTerm::Canonical(receiver),
                trait_ref.clone(),
            )),
            _ => None,
        };
        for key in self.generic_evidence.conformances().keys().chain(existential_key.as_ref()) {
            if term_denotes(self.store, &key.subject, receiver) {
                if let Some(view) = self.conformance_semantics {
                    if let Some(surface) = view.trait_surfaces.get(&key.trait_ref.declaration) {
                        push_assumed_trait_candidates(&mut assumed_candidates, key, surface, selector, side);
                    }
                } else if let Some(surface) = self.trait_surface {
                    if surface.declaration == key.trait_ref.declaration {
                        let surface = std::sync::Arc::new((*surface).clone());
                        push_assumed_trait_candidates(&mut assumed_candidates, key, &surface, selector, side);
                    }
                }
            }
        }

        // Restricted first-level header dispatch: an exact associated
        // projection of a directly assumed source, or `Self` in a default body
        // of the trait whose header constrains it. Other subject forms and
        // equivalent/normalized paths need a separate completeness contract.
        // Slot numbering is not required for discovery: inspecting the complete
        // callable suffix here would demand unrelated, possibly unavailable surfaces.
        let header_source = match self.store.get(receiver) {
            TypeData::AssociatedProjection(projection) => Some(crate::generic_evidence::GenericConformanceKey::new(
                crate::types::parameter::TypeTerm::Canonical(projection.subject),
                projection.trait_ref.clone(),
            )),
            TypeData::SelfType(term) if side == DispatchSide::Instance => self
                .generic_evidence
                .conformances()
                .keys()
                .find(|key| key.trait_ref.declaration == term.owner && term_denotes(self.store, &key.subject, receiver))
                .cloned(),
            _ => None,
        };
        if let Some(source) = header_source
            && let Some(view) = self.conformance_semantics
        {
            use crate::generic_evidence::HeaderWitnessLayoutError as E;
            if self
                .generic_evidence
                .assumed_conformance(&source)
                .is_some_and(|assumption| assumption.has_direct_runtime_authority())
            {
                self.record_semantic_dependency(SemanticDependency::TraitSurface(source.trait_ref.declaration.clone()));
                let Some(source_surface) = view.trait_surfaces.get(&source.trait_ref.declaration) else {
                    return Some(ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Unknown(
                        UnknownReason::InferenceBlocked,
                    )));
                };
                if source_surface.generic_signature.as_ref().is_some_and(|sig| !sig.constraints.is_empty()) {
                    let result = self.control.relation(|budget, cancellation| {
                        crate::generic_evidence::instantiate_header_coordinates(
                            &source,
                            source_surface,
                            self.store,
                            &mut crate::types::outcome::DiscoveryControl::new(budget, cancellation),
                        )
                    });
                    let headers = match result {
                        Ok(headers) => headers,
                        Err(error) => {
                            use crate::trait_dispatch::TraitDispatchTerminal as T;
                            let terminal = match error {
                                E::Cancelled => T::Cancelled,
                                E::BudgetExceeded(report) => T::BudgetExceeded(report),
                                E::MissingSurface(declaration) => {
                                    self.record_semantic_dependency(SemanticDependency::TraitSurface(declaration));
                                    T::Unknown(UnknownReason::InferenceBlocked)
                                }
                                other => T::InternalFailure(format!("header witness layout: {other:?}").into_boxed_str()),
                            };
                            return Some(ResolvedDispatchResult::TraitTerminal(terminal));
                        }
                    };
                    for header in headers {
                        let key = &header.instantiated;
                        if !term_denotes(self.store, &key.subject, receiver) {
                            continue;
                        }
                        self.record_semantic_dependency(SemanticDependency::TraitSurface(key.trait_ref.declaration.clone()));
                        let Some(surface) = view.trait_surfaces.get(&key.trait_ref.declaration) else {
                            return Some(ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Unknown(
                                UnknownReason::InferenceBlocked,
                            )));
                        };
                        let arity = surface.generic_signature.as_ref().map_or(0, |sig| sig.parameters.len());
                        if key.trait_ref.arguments.len() != arity {
                            return Some(ResolvedDispatchResult::TraitTerminal(
                                crate::trait_dispatch::TraitDispatchTerminal::InternalFailure("header dispatch trait argument arity mismatch".into()),
                            ));
                        }
                        for member in surface.members_for_selector(selector, side) {
                            // Only directly owned requirement applications
                            // have a qualified exact materializer profile.
                            if member.requirement.owner != key.trait_ref.declaration {
                                continue;
                            }
                            let coordinate = crate::generic_evidence::HeaderWitnessCoordinate {
                                header: header.clone(),
                                requirement: member.requirement.clone(),
                            };
                            assumed_candidates.push((key.clone(), member.clone(), surface.clone(), Some(coordinate)));
                        }
                    }
                }
            }
        }
        if assumed_candidates.is_empty() {
            return None;
        }
        // Bounds `T |= Child` and `T |= Parent` both expose `Parent`'s
        // requirement with one contract; coherence makes them the same
        // obligation. Keep the bound that owns the requirement directly.
        assumed_candidates.sort_by_key(|(key, member, _, header)| (header.is_some(), key.trait_ref.declaration != member.requirement.owner));
        let mut seen = Vec::<(crate::traits::TraitRequirementId, crate::traits::TraitRef)>::new();
        let store = &mut *self.store;
        assumed_candidates.retain(|(key, member, surface, header)| {
            let identity = (member.requirement.clone(), assumed_requirement_application(store, key, member, surface));
            if seen.contains(&identity) {
                false
            } else {
                // Existing direct evidence for the same contract wins.
                // Distinct header paths are not coalesced with one another.
                if header.is_none() {
                    seen.push(identity);
                }
                true
            }
        });

        if assumed_candidates.len() == 1 {
            let (conformance_key, mut member, surface, header) = assumed_candidates.remove(0);
            if member.default_present {
                if let Some(canonical_signature) = self
                    .conformance_semantics
                    .and_then(|view| view.callable_signatures)
                    .and_then(|table| table.get(&member.callable))
                    .filter(|signature| signature.inferred_return.is_some())
                    .cloned()
                {
                    member.signature = canonical_signature;
                    self.record_semantic_dependency(SemanticDependency::CallableSignature(member.callable.clone()));
                }
            }
            let mut signature = crate::checker::declaration_signature::project_semantic_signature(&member.signature);
            let mut type_env = crate::types::environment::TypeEnvironment::default();
            // The proven subject may be a rigid caller parameter. Trait
            // `Self` denotes that subject for either requirement side.
            type_env.bind_self(receiver).expect("dispatch type environment is source mutable");
            if let Some(generics) = &surface.generic_signature {
                for (idx, &param) in generics.parameters.iter().enumerate() {
                    if let Some(&arg) = conformance_key.trait_ref.arguments.get(idx) {
                        type_env.bind_param(param, arg).expect("dispatch type environment is source mutable");
                    }
                }
            }
            let env_clone = type_env.clone();
            let specialize_type = |ctx: &mut Self, ty: TypeId| {
                let self_spec = ctx.specialize_self_type(receiver, ty);
                crate::types::environment::TypeView::new(self_spec, env_clone.clone()).materialize(ctx.store)
            };
            for parameter in &mut signature.parameters {
                self.specialize_parameter_with(parameter, &specialize_type);
            }
            signature.return_type = signature.return_type.map_type(|ty| specialize_type(self, ty));

            let callable = member.callable.clone();
            self.dependencies.insert(callable.clone());
            self.record_semantic_dependency(SemanticDependency::TraitSurface(surface.declaration.clone()));
            let site = if let Some(coordinate) = header {
                crate::trait_dispatch::TraitDispatchSite::HeaderAssumed {
                    coordinate,
                    signature: member.signature.clone(),
                }
            } else if existential_key.as_ref() == Some(&conformance_key) {
                crate::trait_dispatch::TraitDispatchSite::Existential(crate::trait_dispatch::ExistentialDispatchSelection {
                    trait_ref: conformance_key.trait_ref.clone(),
                    requirement: member.requirement.clone(),
                    signature: member.signature.clone(),
                })
            } else {
                crate::trait_dispatch::TraitDispatchSite::Assumed(crate::trait_dispatch::AssumedTraitDispatchSelection {
                    conformance: conformance_key,
                    requirement: member.requirement.clone(),
                    signature: member.signature.clone(),
                })
            };
            if let Some(expression) = self.current_expression_id() {
                self.resolved_callables.insert(expression, callable.clone());
                self.resolved_trait_dispatches.insert(expression, site.clone());
            }
            Some(ResolvedDispatchResult::Found(Box::new(self.authorize_dispatch(ResolvedDispatch {
                callable,
                signature,
                visibility: member.visibility,
                access_denied: false,
                specialization: None,
                conditional: None,
                conditional_capability: None,
                trait_dispatch: Some(site),
                abstract_contract: false,
                visited_owners: vec![].into_boxed_slice(),
            }))))
        } else {
            self.record_ambiguous_trait_requirements(assumed_candidates.iter().map(|(_, member, _, _)| member));
            let ambiguous = assumed_candidates
                .into_iter()
                .map(|(_, member, _, _)| ResolvedDispatch {
                    callable: member.callable.clone(),
                    signature: crate::checker::declaration_signature::project_semantic_signature(&member.signature),
                    visibility: member.visibility,
                    access_denied: false,
                    specialization: None,
                    conditional: None,
                    conditional_capability: None,
                    trait_dispatch: None,
                    abstract_contract: false,
                    visited_owners: vec![].into_boxed_slice(),
                })
                .collect();
            Some(ResolvedDispatchResult::Ambiguous(ambiguous))
        }
    }

    fn apply_inferred_trait_default_signature(&mut self, selection: &mut crate::trait_dispatch::TraitDispatchSelection, callable: &CallableId) {
        if !matches!(&selection.selection, crate::impls::RequirementSelectionTemplate::TraitDefault { .. }) {
            return;
        }
        let Some(view) = self.conformance_semantics else {
            return;
        };
        let Some(canonical_signature) = view.callable_signatures.and_then(|table| table.get(callable)) else {
            return;
        };
        let Some(projected) = crate::impls::project_inferred_trait_default_signature(
            self.store,
            selection,
            canonical_signature,
            view.trait_surfaces,
            view.conformance_index,
            view.witness_plans,
            self.declarations,
            self.hierarchy.inner(),
        ) else {
            return;
        };
        selection.signature = projected;
        self.record_semantic_dependency(SemanticDependency::CallableSignature(callable.clone()));
    }

    /// Observe the exact explicit-candidate bucket even when it is empty or
    /// selection is ambiguous. Selected witness dependencies alone cannot
    /// detect a newly introduced competing conformance.
    fn observe_trait_dispatch_candidates(&self, receiver: TypeId, selector: &Selector, side: DispatchSide) {
        // This supplemental observation belongs to the live body query graph,
        // not the portable CallableAnalysis dependency vocabulary.
        if self.observation_db.is_some()
            && let Some(view) = self.conformance_semantics
        {
            let key = QueryKey::DerivedDispatchCandidates(selector.clone(), side);
            if !self.semantic_observations.borrow().contains_key(&key) {
                let fingerprint = view.derived_candidate_fingerprint(selector, side, self.store);
                self.semantic_observations.borrow_mut().insert(key, fingerprint);
            }
        }
        if let Some(target_family) = crate::trait_dispatch::target_family_for_receiver(self.store, receiver) {
            let mut families = vec![target_family.clone()];
            if let crate::trait_dispatch::TraitDispatchTargetFamily::ExactEnumCase(variant) = &target_family {
                families.push(crate::trait_dispatch::TraitDispatchTargetFamily::Declaration(variant.owner.clone()));
            }
            let mut observed_selectors = BTreeSet::new();
            observed_selectors.insert(selector.clone());
            if let Some(view) = self.conformance_semantics {
                for (trait_declaration, requirements) in view.trait_surfaces.requirements_for_selector(selector, side) {
                    self.record_semantic_dependency(SemanticDependency::TraitSurface(trait_declaration));
                    for requirement in requirements {
                        observed_selectors.insert(requirement.selector);
                    }
                }
            }
            for family in families {
                for observed_selector in &observed_selectors {
                    self.record_semantic_dependency(SemanticDependency::TraitDispatchBucket(crate::trait_dispatch::TraitDispatchBucketKey {
                        target_family: family.clone(),
                        selector: observed_selector.clone(),
                        side,
                    }));
                }
            }
        }
    }

    /// Source-owned formal candidate catalogs are independent of lexical proof
    /// assumptions. Observe them for attempted goals, even if no witness was
    /// selected. This is conservative module-level source invalidation, not
    /// a claim that a contextual proposition has a reusable global proof.
    pub(crate) fn record_contextual_dispatch_catalog_reads(&self, reads: &crate::generic_evidence::ContextualProofReads) {
        let Some(db) = self.observation_db else {
            return;
        };
        for declaration in &reads.trait_surfaces {
            self.record_semantic_dependency(SemanticDependency::TraitSurface(declaration.clone()));
        }
        for head in &reads.witness_plans {
            self.record_semantic_dependency(SemanticDependency::ConformanceDispatch(head.clone()));
        }
        let mut modules = BTreeSet::new();
        for goal in &reads.goals {
            modules.insert(goal.trait_ref.declaration.module.clone());
            if let crate::types::parameter::TypeTerm::Canonical(target) = &goal.subject
                && let Some((declaration, _)) = self.store.applied_nominal_static_parts(*target)
            {
                modules.insert(declaration.module);
            }
        }
        let mut observations = self.semantic_observations.borrow_mut();
        if let Some(view) = self.conformance_semantics {
            for discovery in &reads.discovery {
                let key = QueryKey::ConformanceDiscovery(discovery.clone());
                observations
                    .entry(key)
                    .or_insert_with(|| view.conformance_index.discovery_fingerprint(discovery));
            }
        }
        for module in modules {
            let key = QueryKey::ConformanceCandidateCatalog(module);
            // Source catalog roots are published before body analysis; frozen
            // dependency modules intentionally have no mutable catalog root.
            if db.local_query_state(&key).is_some()
                && let Some(fingerprint) = db.ready_product_fingerprint(&key)
            {
                observations.entry(key).or_insert(fingerprint);
            }
        }
    }

    fn resolve_evidenced_trait_target(&mut self, receiver: TypeId, selector: &Selector, side: DispatchSide) -> Option<ResolvedDispatchResult> {
        let view = self.conformance_semantics?;
        self.observe_trait_dispatch_candidates(receiver, selector, side);
        let mut proof_reads = crate::generic_evidence::ContextualProofReads::default();
        let control = self.control.clone();
        let resolution = control.relation(|budget, cancellation| {
            crate::trait_dispatch::resolve_trait_evidenced_candidates_with_reads(
                view.trait_dispatch,
                view.conformance_index,
                view.witness_plans,
                view.trait_surfaces,
                view.derived_conformance_rules,
                Some(&self.generic_evidence),
                self.declarations,
                self.store,
                &self.hierarchy,
                receiver,
                selector,
                side,
                self.observation_db.is_some().then_some(&mut proof_reads),
                Some((budget, cancellation)),
            )
        });
        self.record_contextual_dispatch_catalog_reads(&proof_reads);
        match resolution {
            crate::trait_dispatch::TraitDispatchResolution::Found(mut selection) => {
                let callable = selection.callable.clone().unwrap_or_else(|| selection.requirement.source_callable());
                self.apply_inferred_trait_default_signature(&mut selection, &callable);
                let signature = crate::checker::declaration_signature::project_semantic_signature(&selection.signature);
                self.dependencies.insert(callable.clone());
                self.record_semantic_dependency(SemanticDependency::ConformanceDispatch(selection.source_head.clone()));
                self.record_semantic_dependency(SemanticDependency::TraitSurface(selection.requirement.owner.clone()));
                if let crate::generic_evidence::GenericConformanceEvidence::Derived(evidence) = &selection.evidence {
                    self.record_derived_conformance_dependencies(evidence);
                }
                if let Some(expression) = self.current_expression_id() {
                    self.resolved_callables.insert(expression, callable.clone());
                    self.resolved_trait_dispatches
                        .insert(expression, crate::trait_dispatch::TraitDispatchSite::Evidenced(selection.clone()));
                }
                let visibility = view
                    .trait_surfaces
                    .get(&selection.requirement.owner)
                    .and_then(|surface| surface.get(&selection.requirement))
                    .map(|member| member.visibility)
                    .unwrap_or(crate::surface::MemberVisibility::Public);
                Some(ResolvedDispatchResult::Found(Box::new(self.authorize_dispatch(ResolvedDispatch {
                    callable,
                    signature,
                    visibility,
                    access_denied: false,
                    specialization: None,
                    conditional: None,
                    conditional_capability: None,
                    trait_dispatch: Some(crate::trait_dispatch::TraitDispatchSite::Evidenced(selection)),
                    abstract_contract: false,
                    visited_owners: vec![].into_boxed_slice(),
                }))))
            }
            crate::trait_dispatch::TraitDispatchResolution::Ambiguous(candidates) => {
                if let Some(expression) = self.current_expression_id() {
                    self.resolved_trait_dispatch_candidates.insert(expression, candidates.clone());
                }
                let ambiguous = candidates
                    .into_iter()
                    .map(|candidate| {
                        let callable =
                            crate::trait_dispatch::selected_callable(&candidate.selection).unwrap_or_else(|| candidate.requirement.source_callable());
                        let visibility = view
                            .trait_surfaces
                            .get(&candidate.requirement.owner)
                            .and_then(|surface| surface.get(&candidate.requirement))
                            .map(|member| member.visibility)
                            .unwrap_or(crate::surface::MemberVisibility::Public);
                        ResolvedDispatch {
                            callable,
                            signature: crate::checker::declaration_signature::project_semantic_signature(&candidate.signature),
                            visibility,
                            access_denied: false,
                            specialization: None,
                            conditional: None,
                            conditional_capability: None,
                            trait_dispatch: None,
                            abstract_contract: false,
                            visited_owners: vec![].into_boxed_slice(),
                        }
                    })
                    .collect();
                Some(ResolvedDispatchResult::Ambiguous(ambiguous))
            }
            crate::trait_dispatch::TraitDispatchResolution::Missing => None,
            crate::trait_dispatch::TraitDispatchResolution::Incomplete(impl_id) => Some(ResolvedDispatchResult::TraitTerminal(
                crate::trait_dispatch::TraitDispatchTerminal::Incomplete(impl_id),
            )),
            crate::trait_dispatch::TraitDispatchResolution::CoherenceConflict(impl_ids) => Some(ResolvedDispatchResult::TraitTerminal(
                crate::trait_dispatch::TraitDispatchTerminal::CoherenceConflict(impl_ids),
            )),
            crate::trait_dispatch::TraitDispatchResolution::Unknown(reason) => Some(ResolvedDispatchResult::TraitTerminal(
                crate::trait_dispatch::TraitDispatchTerminal::Unknown(reason),
            )),
            crate::trait_dispatch::TraitDispatchResolution::Blocked(reason) => Some(ResolvedDispatchResult::TraitTerminal(
                crate::trait_dispatch::TraitDispatchTerminal::Blocked(reason),
            )),
            crate::trait_dispatch::TraitDispatchResolution::Dynamic(obligation) => Some(ResolvedDispatchResult::TraitTerminal(
                crate::trait_dispatch::TraitDispatchTerminal::Dynamic(obligation),
            )),
            crate::trait_dispatch::TraitDispatchResolution::Cancelled => {
                self.record_terminal_status(AnalysisStatus::Cancelled);
                Some(ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Cancelled))
            }
            crate::trait_dispatch::TraitDispatchResolution::BudgetExceeded(report) => {
                self.record_terminal_status(AnalysisStatus::BudgetExceeded(report.clone()));
                Some(ResolvedDispatchResult::TraitTerminal(
                    crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(report),
                ))
            }
            crate::trait_dispatch::TraitDispatchResolution::InternalFailure(message) => Some(ResolvedDispatchResult::TraitTerminal(
                crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(message),
            )),
        }
    }

    /// Resolves dispatch against `dispatch_receiver` while optionally
    /// specializing the selected signature against a distinct proper type
    /// form.  Class-object values carry dispatch identity, whereas an applied
    /// class type form carries declaration arguments needed by class-side
    /// templates.  Keeping those inputs separate preserves both facts.
    pub(crate) fn resolve_dispatch_target_with_specialization(
        &mut self,
        dispatch_receiver: TypeId,
        specialization_receiver: Option<TypeId>,
        fallback_side: DispatchSide,
        selector: &Selector,
        lookup: crate::dispatch::DispatchLookup,
    ) -> ResolvedDispatchResult {
        if fallback_side == DispatchSide::Instance && matches!(lookup, crate::dispatch::DispatchLookup::Normal) {
            // `T::Surface` has exactly `T`'s viewer-visible members, so a send
            // types against the subject (VIEW-SITES: the spelling module).
            if let Some(subject) = crate::types::projection::behavioral_surface_subject(self.store, dispatch_receiver) {
                let mut result =
                    self.resolve_dispatch_target_with_specialization(subject, specialization_receiver.map(|_| subject), fallback_side, selector, lookup);
                // Keep a checked final route as a normal mediated send.
                // Only the creating capability may dispatch its target witness.
                if let ResolvedDispatchResult::Found(found) = &mut result
                    && let Some(crate::trait_dispatch::TraitDispatchSite::Evidenced(proof)) = &found.trait_dispatch
                    && let Ok(registered) = crate::core_surface::trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT)
                    && proof.requirement.source_callable() == registered
                    && found.callable == registered
                {
                    found.trait_dispatch = None;
                    if let Some(expression) = self.current_expression_id() {
                        self.resolved_trait_dispatches.remove(&expression);
                    }
                    return result;
                }
                // The surface carries none of `T`'s conformances. A value of
                // this type may be a proxy, and binding `T`'s witness to it
                // would run the witness on the proxy without its interceptor.
                if matches!(&result, ResolvedDispatchResult::Found(found) if found.trait_dispatch.is_some()) {
                    if let Some(expression) = self.current_expression_id() {
                        self.resolved_callables.remove(&expression);
                        self.resolved_trait_dispatches.remove(&expression);
                    }
                    return ResolvedDispatchResult::Missing {
                        visited_owners: Box::new([]),
                    };
                }
                return result;
            }
            if let Some(result) = self.resolve_surface_row_target(dispatch_receiver, selector) {
                return result;
            }
            // A surface operator over a behavior-bearing subject, such as the
            // transformed `C::Surface::MapResults<F>`, has no declaration
            // owner. Ground its subject to the viewer surface row, evaluate
            // the operator, and type the send against the resulting row.
            if let Some(row) = self.ground_surface_operator_receiver(dispatch_receiver, 0)
                && row != dispatch_receiver
                && let Some(result) = self.resolve_surface_row_target(row, selector)
            {
                return result;
            }
            // Fallback: re-normalize the operator chain with this checker's
            // member-surface-aware hierarchy (agent grounding path).
            // `C::Surface::MapResults<F>` and friends stay symbolic until the
            // member surfaces of `C` are visible; ground them here.
            if let Some(grounded) = self.ground_mapped_surface_receiver(dispatch_receiver)
                && let Some(result) = self.resolve_surface_row_target(grounded, selector)
            {
                return result;
            }
        }
        if matches!(lookup, crate::dispatch::DispatchLookup::Normal)
            && let Some(result) = self.direct_type_form_native_target(dispatch_receiver, specialization_receiver, selector)
        {
            return result;
        }
        if let Some(result) = self.resolve_trait_contract_target(dispatch_receiver, selector, &lookup) {
            return result;
        }
        // A symbolic Type-returning static application has no nominal
        // declaration owner yet. When it is the receiver of a class-side
        // send, query the exact generic conformance subject carried by the
        // type-form denotation before falling back to the shared type-value
        // descriptor (which cannot identify this computed result's owner).
        if fallback_side == DispatchSide::Class
            && let Some(subject) = specialization_receiver
            && matches!(
                self.store.get(subject),
                crate::types::store::TypeData::StaticApplication { .. } | crate::types::store::TypeData::Parameter(_)
            )
            && let Some(result) = self.resolve_assumed_trait_target(subject, selector, DispatchSide::Class)
        {
            return result;
        }
        let Some((decl, side)) = self.dispatch_owner_for_lookup(dispatch_receiver, lookup.clone()) else {
            if let Some(result) = self.resolve_assumed_trait_target(dispatch_receiver, selector, fallback_side) {
                return result;
            }
            if let Some(result) = self.resolve_evidenced_trait_target(dispatch_receiver, selector, fallback_side) {
                return result;
            }
            // A type parameter constrained below one nominal type supports
            // that type's ordinary instance behavior. Preserve trait evidence
            // above, and do not guess when several nominal bounds compete.
            if fallback_side == DispatchSide::Instance
                && matches!(lookup, crate::dispatch::DispatchLookup::Normal)
                && matches!(self.store.get(dispatch_receiver), TypeData::Parameter(_))
            {
                use crate::types::parameter::{GenericConstraint, TypeTerm};
                let evidence = self.effective_generic_evidence();
                let mut bounds = evidence
                    .constraints()
                    .iter()
                    .filter_map(|constraint| match constraint {
                        GenericConstraint::Subtype {
                            lower: TypeTerm::Canonical(lower),
                            upper: TypeTerm::Canonical(upper),
                        } if *lower == dispatch_receiver && self.store.nominal_origin_declaration(*upper).is_some() => Some(*upper),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                bounds.sort_unstable();
                bounds.dedup();
                if let [bound] = bounds.as_slice() {
                    return self.resolve_dispatch_target_with_specialization(*bound, Some(*bound), fallback_side, selector, lookup);
                }
            }
            if matches!(lookup, crate::dispatch::DispatchLookup::Normal)
                && let Some(super_carrier) = self.carrier_dispatch_supertype(dispatch_receiver, specialization_receiver, selector)
            {
                return self.resolve_dispatch_target_with_specialization(super_carrier, Some(super_carrier), DispatchSide::Instance, selector, lookup);
            }
            return ResolvedDispatchResult::Missing { visited_owners: Box::new([]) };
        };

        // Keep the type form that identifies a conformance subject separate
        // from the class-object receiver used for ordinary class-side lookup.
        // A raw nominal form is not itself a runtime dispatch receiver, but
        // it is the exact target needed to query a class-side witness.
        let conformance_receiver = specialization_receiver.unwrap_or(dispatch_receiver);
        let result = self.dispatch.get().resolve_dispatch_with_trace(&self.hierarchy, &decl, side, selector);
        // A raw class type form carries declaration parameters only as a
        // template. Keep class-object `Self` formation for that case; applied
        // forms carry the actual receiver arguments used for specialization.
        let specialization_receiver = specialization_receiver
            .filter(|receiver| matches!(self.store.get(*receiver), TypeData::Applied { .. } | TypeData::ExactCase { .. }))
            .unwrap_or(dispatch_receiver);
        let structural_family_receiver = matches!(self.store.get(specialization_receiver), TypeData::Family(_));
        let visited_owners = match &result {
            ResolvedDispatchResult::Found(resolved) => resolved.visited_owners.clone(),
            ResolvedDispatchResult::Ambiguous(resolved) => resolved.first().map(|resolved| resolved.visited_owners.clone()).unwrap_or_else(|| Box::new([])),
            ResolvedDispatchResult::Missing { visited_owners } => visited_owners.clone(),
            ResolvedDispatchResult::TraitTerminal(_) | ResolvedDispatchResult::Dynamic => Box::new([]),
        };
        match self.resolve_exact_case_conditional(specialization_receiver, side, selector, visited_owners) {
            ConditionalLookup::Selected(resolved) => return ResolvedDispatchResult::Found(Box::new(self.authorize_dispatch(*resolved))),
            ConditionalLookup::Terminal(terminal) => return ResolvedDispatchResult::TraitTerminal(terminal),
            ConditionalLookup::Missing => {}
        }
        match result {
            ResolvedDispatchResult::Found(mut resolved) => {
                resolved = Box::new(self.authorize_dispatch(*resolved));
                for owner in resolved.visited_owners.iter() {
                    record_declaration_surface_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, owner);
                }
                self.dependencies.insert(resolved.callable.clone());
                self.record_consumed_callable_signature(&resolved.callable, &resolved.signature);
                if !structural_family_receiver {
                    let unspecialized_return = resolved.signature.return_type.clone();
                    let declaring_owner = resolved.callable.declaration_owner().clone();
                    let Ok((signature, specialization)) = self.specialize_dispatch_signature(specialization_receiver, &declaring_owner, resolved.signature)
                    else {
                        return ResolvedDispatchResult::Dynamic;
                    };
                    resolved.specialization = Some(crate::dispatch::DispatchSignatureSpecialization {
                        receiver: specialization_receiver,
                        declaring_owner,
                        environment: specialization.environment,
                        path: specialization.path,
                        unspecialized_return,
                        receiver_parameters_unsaturated: specialization.receiver_parameters_unsaturated,
                    });
                    resolved.signature = signature;
                }
                if let Some(expression) = self.current_expression_id() {
                    self.resolved_callables.insert(expression, resolved.callable.clone());
                }
                ResolvedDispatchResult::Found(resolved)
            }
            ResolvedDispatchResult::Ambiguous(mut ambiguous) => {
                for resolved in &mut ambiguous {
                    resolved.access_denied = !self.dispatch_is_accessible(resolved);
                    for owner in resolved.visited_owners.iter() {
                        record_declaration_surface_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, owner);
                    }
                    self.dependencies.insert(resolved.callable.clone());
                    self.record_consumed_callable_signature(&resolved.callable, &resolved.signature);
                    if !structural_family_receiver {
                        let unspecialized_return = resolved.signature.return_type.clone();
                        let declaring_owner = resolved.callable.declaration_owner().clone();
                        let Ok((signature, specialization)) =
                            self.specialize_dispatch_signature(specialization_receiver, &declaring_owner, resolved.signature.clone())
                        else {
                            return ResolvedDispatchResult::Dynamic;
                        };
                        resolved.specialization = Some(crate::dispatch::DispatchSignatureSpecialization {
                            receiver: specialization_receiver,
                            declaring_owner,
                            environment: specialization.environment,
                            path: specialization.path,
                            unspecialized_return,
                            receiver_parameters_unsaturated: specialization.receiver_parameters_unsaturated,
                        });
                        resolved.signature = signature;
                    }
                }
                ResolvedDispatchResult::Ambiguous(ambiguous)
            }
            ResolvedDispatchResult::Missing { visited_owners } => {
                for owner in visited_owners.iter() {
                    record_declaration_surface_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, owner);
                }

                // Owners are visited most-derived first. The first candidate that is
                // not proven `NotApplicable` decides the selector, so a terminal state
                // blocks trait fallback and every lower-precedence owner.
                for owner in visited_owners.iter() {
                    let cond_set = self
                        .dispatch
                        .get()
                        .get_conditional_members(&crate::impls::InherentImplTarget::Declaration(owner.clone()))
                        .cloned();
                    let Some(cond_set) = cond_set else {
                        continue;
                    };
                    let Some(member) = cond_set.get_member(side, selector) else {
                        continue;
                    };
                    let receiver_spec = match specialize_receiver_to_owner(&mut *self.store, &self.hierarchy, specialization_receiver, owner, &self.control) {
                        Ok(receiver_spec) => receiver_spec,
                        Err(error) => return ResolvedDispatchResult::TraitTerminal(receiver_specialization_terminal(error)),
                    };
                    let owner_type = receiver_spec.path.last().map(|s| s.specialized_form).unwrap_or(specialization_receiver);
                    let proof_context = crate::impls::ConditionalImplProofContext {
                        lexical_evidence: Some(&self.generic_evidence),
                        conformance_index: self.conformance_semantics.map(|view| view.conformance_index),
                        witness_plans: self.conformance_semantics.map(|view| view.witness_plans),
                        trait_surfaces: self.conformance_semantics.map(|view| view.trait_surfaces),
                        derived_rules: self.conformance_semantics.map(|view| view.derived_conformance_rules),
                        declarations: Some(self.declarations),
                    };
                    let app = self.control.relation(|budget, cancel| {
                        crate::impls::check_impl_domain_applicability_with_proofs_with_control(
                            self.store,
                            &self.hierarchy,
                            &member.domain,
                            specialization_receiver,
                            owner_type,
                            &self.ambient_constraints,
                            &proof_context,
                            budget,
                            cancel,
                        )
                    });
                    let spec = match decide_conditional_candidate(app) {
                        ConditionalCandidateDecision::Selected(spec) => spec,
                        ConditionalCandidateDecision::NotApplicable => continue,
                        ConditionalCandidateDecision::Terminal(terminal) => return ResolvedDispatchResult::TraitTerminal(terminal),
                    };
                    let selection = crate::dispatch::ConditionalDispatchSelection {
                        impl_id: member.impl_id.clone(),
                        callable: member.callable.clone(),
                        declaring_owner: owner.clone(),
                        side,
                    };
                    let Some(capability) = self.conditional_selected_call_capability(selection.clone(), &member.domain, spec) else {
                        return ResolvedDispatchResult::TraitTerminal(incomplete_provenance_terminal());
                    };
                    let mut signature = crate::checker::declaration_signature::project_declaration_contract(&member.signature_template);
                    let unspecialized_return = signature.return_type.clone();
                    let mut environment = receiver_spec.environment;
                    for (&p, &t) in &capability.applicability.bindings {
                        environment.bind_param(p, t).expect("conditional dispatch environment is source mutable");
                    }
                    let env = environment.clone();
                    let specialize_type = |ctx: &mut Self, ty| {
                        let self_specialized = ctx.specialize_self_type(specialization_receiver, ty);
                        crate::types::environment::TypeView::new(self_specialized, env.clone()).materialize(ctx.store)
                    };
                    for parameter in &mut signature.parameters {
                        self.specialize_parameter_with(parameter, &specialize_type);
                    }
                    signature.return_type = signature.return_type.map_type(|ty| specialize_type(self, ty));
                    self.dependencies.insert(member.callable.clone());
                    self.record_consumed_callable_signature(&member.callable, &signature);
                    if let Some(expression) = self.current_expression_id() {
                        self.resolved_callables.insert(expression, member.callable.clone());
                        self.resolved_conditional_dispatches.insert(expression, selection.clone());
                        self.resolved_conditional_capabilities.insert(expression, capability.clone());
                    }
                    return ResolvedDispatchResult::Found(Box::new(self.authorize_dispatch(ResolvedDispatch {
                        callable: member.callable.clone(),
                        signature,
                        visibility: member.visibility,
                        access_denied: false,
                        specialization: Some(crate::dispatch::DispatchSignatureSpecialization {
                            receiver: specialization_receiver,
                            declaring_owner: owner.clone(),
                            environment,
                            path: receiver_spec.path,
                            unspecialized_return,
                            receiver_parameters_unsaturated: receiver_spec.receiver_parameters_unsaturated,
                        }),
                        conditional: Some(selection),
                        conditional_capability: Some(capability),
                        trait_dispatch: None,
                        abstract_contract: false,
                        visited_owners,
                    })));
                }

                if let Some(result) = self.resolve_assumed_trait_target(conformance_receiver, selector, side) {
                    return result;
                }

                if let Some(view) = self.conformance_semantics {
                    self.observe_trait_dispatch_candidates(conformance_receiver, selector, side);
                    let mut proof_reads = crate::generic_evidence::ContextualProofReads::default();
                    let control = self.control.clone();
                    let trait_resolution = control.relation(|budget, cancellation| {
                        crate::trait_dispatch::resolve_trait_evidenced_candidates_with_reads(
                            view.trait_dispatch,
                            view.conformance_index,
                            view.witness_plans,
                            view.trait_surfaces,
                            view.derived_conformance_rules,
                            Some(&self.generic_evidence),
                            self.declarations,
                            self.store,
                            &self.hierarchy,
                            conformance_receiver,
                            selector,
                            side,
                            self.observation_db.is_some().then_some(&mut proof_reads),
                            Some((budget, cancellation)),
                        )
                    });
                    self.record_contextual_dispatch_catalog_reads(&proof_reads);
                    match trait_resolution {
                        crate::trait_dispatch::TraitDispatchResolution::Found(mut selection) => {
                            let callable = selection.callable.clone().unwrap_or_else(|| selection.requirement.source_callable());
                            self.apply_inferred_trait_default_signature(&mut selection, &callable);
                            let signature = crate::checker::declaration_signature::project_semantic_signature(&selection.signature);
                            self.dependencies.insert(callable.clone());
                            self.record_semantic_dependency(SemanticDependency::ConformanceDispatch(selection.source_head.clone()));
                            self.record_semantic_dependency(SemanticDependency::TraitSurface(selection.requirement.owner.clone()));
                            if let crate::generic_evidence::GenericConformanceEvidence::Derived(evidence) = &selection.evidence {
                                self.record_derived_conformance_dependencies(evidence);
                            }
                            if let Some(expression) = self.current_expression_id() {
                                self.resolved_callables.insert(expression, callable.clone());
                                self.resolved_trait_dispatches
                                    .insert(expression, crate::trait_dispatch::TraitDispatchSite::Evidenced(selection.clone()));
                            }
                            return ResolvedDispatchResult::Found(Box::new(
                                self.authorize_dispatch(ResolvedDispatch {
                                    callable,
                                    signature,
                                    visibility: view
                                        .trait_surfaces
                                        .get(&selection.requirement.owner)
                                        .and_then(|surface| surface.get(&selection.requirement))
                                        .map(|member| member.visibility)
                                        .unwrap_or(crate::surface::MemberVisibility::Public),
                                    access_denied: false,
                                    specialization: None,
                                    conditional: None,
                                    conditional_capability: None,
                                    trait_dispatch: Some(crate::trait_dispatch::TraitDispatchSite::Evidenced(selection)),
                                    abstract_contract: false,
                                    visited_owners: vec![].into_boxed_slice(),
                                }),
                            ));
                        }
                        crate::trait_dispatch::TraitDispatchResolution::Ambiguous(candidates) => {
                            if let Some(expression) = self.current_expression_id() {
                                self.resolved_trait_dispatch_candidates.insert(expression, candidates.clone());
                            }
                            let ambiguous = candidates
                                .into_iter()
                                .map(|candidate| ResolvedDispatch {
                                    callable: crate::trait_dispatch::selected_callable(&candidate.selection)
                                        .unwrap_or_else(|| candidate.requirement.source_callable()),
                                    signature: crate::checker::declaration_signature::project_semantic_signature(&candidate.signature),
                                    visibility: view
                                        .trait_surfaces
                                        .get(&candidate.requirement.owner)
                                        .and_then(|surface| surface.get(&candidate.requirement))
                                        .map(|member| member.visibility)
                                        .unwrap_or(crate::surface::MemberVisibility::Public),
                                    access_denied: false,
                                    specialization: None,
                                    conditional: None,
                                    conditional_capability: None,
                                    trait_dispatch: None,
                                    abstract_contract: false,
                                    visited_owners: vec![].into_boxed_slice(),
                                })
                                .collect();
                            return ResolvedDispatchResult::Ambiguous(ambiguous);
                        }
                        crate::trait_dispatch::TraitDispatchResolution::Missing => {}
                        crate::trait_dispatch::TraitDispatchResolution::Incomplete(impl_id) => {
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Incomplete(impl_id));
                        }
                        crate::trait_dispatch::TraitDispatchResolution::CoherenceConflict(impl_ids) => {
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::CoherenceConflict(impl_ids));
                        }
                        crate::trait_dispatch::TraitDispatchResolution::Unknown(reason) => {
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Unknown(reason));
                        }
                        crate::trait_dispatch::TraitDispatchResolution::Blocked(reason) => {
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Blocked(reason));
                        }
                        crate::trait_dispatch::TraitDispatchResolution::Dynamic(obligation) => {
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Dynamic(obligation));
                        }
                        crate::trait_dispatch::TraitDispatchResolution::Cancelled => {
                            self.record_terminal_status(AnalysisStatus::Cancelled);
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Cancelled);
                        }
                        crate::trait_dispatch::TraitDispatchResolution::BudgetExceeded(report) => {
                            self.record_terminal_status(AnalysisStatus::BudgetExceeded(report.clone()));
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(report));
                        }
                        crate::trait_dispatch::TraitDispatchResolution::InternalFailure(message) => {
                            return ResolvedDispatchResult::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(message));
                        }
                    }
                }
                if matches!(lookup, crate::dispatch::DispatchLookup::Normal)
                    && let Some(super_carrier) = self.carrier_dispatch_supertype(dispatch_receiver, Some(conformance_receiver), selector)
                {
                    let promoted =
                        self.resolve_dispatch_target_with_specialization(super_carrier, Some(super_carrier), DispatchSide::Instance, selector, lookup);
                    if !matches!(promoted, ResolvedDispatchResult::Missing { .. }) {
                        return promoted;
                    }
                }
                ResolvedDispatchResult::Missing { visited_owners }
            }
            ResolvedDispatchResult::TraitTerminal(terminal) => ResolvedDispatchResult::TraitTerminal(terminal),
            ResolvedDispatchResult::Dynamic => ResolvedDispatchResult::Dynamic,
        }
    }

    pub fn resolve_dispatch(&mut self, receiver: TypeId, selector: &Selector, lookup: crate::dispatch::DispatchLookup) -> DispatchResult {
        match self.resolve_dispatch_target(receiver, selector, lookup) {
            ResolvedDispatchResult::Found(resolved) => DispatchResult::Found(Box::new(resolved.signature)),
            ResolvedDispatchResult::Ambiguous(ambiguous) => DispatchResult::Ambiguous(ambiguous.into_iter().map(|resolved| resolved.signature).collect()),
            ResolvedDispatchResult::Missing { .. } => DispatchResult::Missing,
            ResolvedDispatchResult::TraitTerminal(_) | ResolvedDispatchResult::Dynamic => DispatchResult::Dynamic,
        }
    }

    pub fn register_surface(&mut self, decl: DeclarationId, surface: crate::surface::DeclarationSurface) {
        self.dispatch.make_mut().register_surface(decl, surface);
    }

    /// Publishes the receiver-relative route product after the local surface
    /// has been certified.  This is deliberately owned by the checking
    /// context: route composition needs the canonical type store and hierarchy
    /// and must not be reconstructed by dispatch consumers.
    pub(crate) fn publish_effective_route(
        &mut self,
        receiver: DeclarationId,
        route: crate::routes::DeclaredRouteSet,
    ) -> Option<std::sync::Arc<crate::routes::EffectiveRouteSet>> {
        let parent_route = self
            .hierarchy
            .superclass(&receiver)
            .and_then(|parent| self.dispatch.get().effective_route(parent, route.entry.side, &route.entry.selector))
            .cloned();
        let mut env = crate::routes::RouteRelationEnv {
            store: self.store,
            hierarchy: &self.hierarchy,
        };
        match crate::routes::compose_effective_route(
            &mut env,
            receiver,
            route.entry.side,
            route.entry.selector.clone(),
            parent_route.as_deref(),
            &route,
        ) {
            Ok(effective) => {
                let effective = std::sync::Arc::new(effective);
                self.dispatch.make_mut().register_effective_route((*effective).clone());
                Some(effective)
            }
            Err(errors) => {
                let candidates = route
                    .arms
                    .iter()
                    .map(|arm| crate::routes::RouteCandidate {
                        callable: arm.source_callable.clone(),
                        signature: arm.signature.clone(),
                        is_final: arm.is_final,
                        is_intrinsic: arm.is_intrinsic,
                        declared_result: arm.result.ty().is_some(),
                        range: arm.provenance.declaration_range,
                    })
                    .collect::<Vec<_>>();
                for error in errors {
                    let message = crate::routes::describe_formation_error(self.store, &route.entry, &candidates, &error);
                    let range = candidates
                        .get(error.primary_candidate())
                        .and_then(|candidate| candidate.range)
                        .or_else(|| candidates.iter().find_map(|candidate| candidate.range))
                        .unwrap_or_default();
                    self.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        self.current_module.clone(),
                        error.diagnostic_code(),
                        message,
                        range,
                    ));
                }
                None
            }
        }
    }

    pub fn get_surface(&self, decl: &DeclarationId) -> Option<&crate::surface::DeclarationSurface> {
        record_declaration_surface_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, decl);
        self.dispatch.get().get_surface(decl)
    }

    pub fn get_field(&self, decl: &DeclarationId, side: DispatchSide, name: &str) -> Option<TypeKnowledge> {
        let field = crate::identity::FieldId::new(decl.clone(), name, side);
        let signature = self.field_signatures?.get(&field)?;
        if is_query_owned_module(&field.owner.module) {
            self.record_semantic_dependency(SemanticDependency::FieldSignature(field));
        }
        Some(signature.declared_type.to_knowledge())
    }

    pub(crate) fn resolve_field_contract(&self, owner: &DeclarationId, side: DispatchSide, name: &str) -> Option<(crate::identity::FieldId, TypeKnowledge)> {
        let field = crate::identity::FieldId::new(owner.clone(), name, side);
        let signature = self.field_signatures?.get(&field)?;
        if is_query_owned_module(&field.owner.module) {
            self.record_semantic_dependency(SemanticDependency::FieldSignature(field.clone()));
        }
        Some((field, signature.declared_type.to_knowledge()))
    }

    /// Resolves the canonical field signature for declaration-owned semantic
    /// elaboration while recording the same dependency as field reads.
    pub(crate) fn resolve_field_signature(&self, owner: &DeclarationId, side: DispatchSide, name: &str) -> Option<&crate::signature::FieldSemanticSignature> {
        let field = crate::identity::FieldId::new(owner.clone(), name, side);
        let signature = self.field_signatures?.get(&field)?;
        if is_query_owned_module(&field.owner.module) {
            self.record_semantic_dependency(SemanticDependency::FieldSignature(field));
        }
        Some(signature)
    }

    /// Resolves a canonical source callable signature while
    /// recording the signature query as a dependency of the current owner.
    /// Certified typed route of the module-function entry containing
    /// `callable`, when that entry has several typed arms.
    ///
    /// Formation diagnostics are reported once by module signature
    /// publication; call sites only consume the certified product.
    pub(crate) fn module_route_for(&mut self, callable: &CallableId) -> Option<std::sync::Arc<crate::routes::DeclaredRouteSet>> {
        if !callable.is_module_function() {
            return None;
        }
        let entry = callable.entry();
        if let Some(cached) = self.module_routes.get(&entry) {
            return cached.clone();
        }
        let mut arms = Vec::new();
        for local in 0u32.. {
            let probe = callable.with_local(crate::identity::CallableLocalId(local));
            let Some(signature) = self.resolve_callable_signature(&probe) else {
                // TD-QUERY-NEGATIVE: the entry's arm set ends here. The
                // entry's behavior-route fact carries its arm count, so
                // depending on it invalidates this caller when an arm is
                // added; removed arms also invalidate through the found
                // rows. An absent source callable has no signature product
                // and must not be demanded as one.
                if is_query_owned_module(probe.module())
                    && !matches!(
                        self.resolve_internal_module_route(probe.module(), &probe.selector),
                        ModuleRouteResolution::Unavailable
                    )
                {
                    self.record_semantic_dependency(SemanticDependency::ModuleBehaviorRoute(probe.module().clone(), probe.selector.clone()));
                }
                break;
            };
            arms.push(signature.clone());
        }
        let route = if arms.len() < 2 {
            None
        } else {
            let mark = self.diagnostics.len();
            let references = arms.iter().collect::<Vec<_>>();
            let route = crate::checker::route_formation::certify_route_group(self, entry.clone(), &references);
            self.diagnostics.truncate(mark);
            route
        };
        self.module_routes.insert(entry, route.clone());
        route
    }

    /// The callable-body query already depends on its admitted definition.
    pub(crate) fn current_callable_definition(&self) -> Option<&crate::impls::EffectiveCallableDefinition> {
        let key = crate::db::QueryKey::CallableDefinition(self.current_callable.clone()?);
        let db = self.observation_db?;
        if !db.is_dependency_current(&key) {
            return None;
        }
        db.product(&key)?.as_callable_definition().map(std::sync::Arc::as_ref)
    }

    pub(crate) fn resolve_callable_signature(&self, callable: &CallableId) -> Option<&crate::signature::CallableSemanticSignature> {
        let signature = self.callable_signatures.and_then(|table| table.get(callable)).or_else(|| {
            self.conformance_semantics
                .and_then(|view| view.callable_signatures)
                .and_then(|table| table.get(callable))
        })?;
        if is_query_owned_module(callable.module()) {
            self.record_semantic_dependency(SemanticDependency::CallableSignature(callable.clone()));
        }
        Some(signature)
    }

    /// Resolves the nearest declaration-owned field signature in the class
    /// hierarchy, preserving the declaring field's canonical `FieldId`.
    pub(crate) fn resolve_field_signature_in_hierarchy(
        &self,
        owner: &DeclarationId,
        side: DispatchSide,
        name: &str,
    ) -> Option<&crate::signature::FieldSemanticSignature> {
        let mut current = owner.clone();
        let mut visited = BTreeSet::new();
        while visited.insert(current.clone()) {
            if let Some(signature) = self.resolve_field_signature(&current, side, name) {
                return Some(signature);
            }
            let Some(parent) = self.hierarchy.superclass(&current) else {
                break;
            };
            current = parent.clone();
        }
        None
    }

    pub(crate) fn resolve_field_contract_in_hierarchy(
        &self,
        owner: &DeclarationId,
        side: DispatchSide,
        name: &str,
    ) -> Option<(crate::identity::FieldId, TypeKnowledge)> {
        let signature = self.resolve_field_signature_in_hierarchy(owner, side, name)?;
        Some((signature.field.clone(), signature.declared_type.to_knowledge()))
    }

    pub(crate) fn resolve_field_read(
        &self,
        owner: &DeclarationId,
        side: DispatchSide,
        name: &str,
    ) -> Option<(crate::identity::FieldId, TypeKnowledge, crate::checker::causal::CausalInvalidity)> {
        let (field, contract) = self.resolve_field_contract_in_hierarchy(owner, side, name)?;
        let checking_same_receiver_hierarchy = self.current_side == side
            && self
                .current_class
                .as_ref()
                .is_some_and(|current_class| self.hierarchy.is_subclass(current_class, &field.owner));
        if checking_same_receiver_hierarchy {
            if let Some(state) = self.flow.get_field(&field) {
                if matches!(&state.current, TypeKnowledge::Unknown(UnknownReason::MissingInitializer))
                    && std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some()
                {
                    eprintln!(
                        "missing current field: {field:?}; callable={:?}; initialization={:?}; validity={:?}",
                        self.current_callable, state.initialization, state.validity
                    );
                }
                return Some((field, state.current.clone(), state.causal_invalidity));
            }
        }
        if let Some(fact) = self.field_lifecycle.and_then(|t| t.fields.get(&field)) {
            if matches!(&fact.read_knowledge, TypeKnowledge::Unknown(UnknownReason::MissingInitializer))
                && std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some()
            {
                eprintln!(
                    "missing field lifecycle: {field:?}; callable={:?}; initialization={:?}; validity={:?}",
                    self.current_callable, fact.initialization, fact.validity
                );
            }
            return Some((field, fact.read_knowledge.clone(), fact.causal_invalidity));
        }
        Some((field, contract, crate::checker::causal::CausalInvalidity::Clean))
    }

    /// Resolves a field read on the current receiver, expressed in the
    /// coordinates of the body being checked.
    pub(crate) fn resolve_current_field(
        &mut self,
        owner: &DeclarationId,
        side: DispatchSide,
        name: &str,
    ) -> Option<(crate::identity::FieldId, TypeKnowledge, crate::checker::causal::CausalInvalidity)> {
        let (field, knowledge, causal) = self.resolve_field_read(owner, side, name)?;
        let knowledge = self.specialize_field_to_current_receiver(owner, &field, knowledge);
        Some((field, knowledge, causal))
    }

    /// Resolves the write contract of a field on the current receiver,
    /// expressed in the coordinates of the body being checked.
    pub(crate) fn resolve_current_field_contract(
        &mut self,
        owner: &DeclarationId,
        side: DispatchSide,
        name: &str,
    ) -> Option<(crate::identity::FieldId, TypeKnowledge)> {
        let (field, contract) = self.resolve_field_contract_in_hierarchy(owner, side, name)?;
        let contract = self.specialize_field_to_current_receiver(owner, &field, contract);
        Some((field, contract))
    }

    /// Projects a declared field type onto the current instance receiver.
    ///
    /// Field signatures use the parameters of the declaring class. An inherent
    /// impl body has its own binders (`impl<E> Crate<List<E>>`), and a subclass
    /// sees inherited fields through its supertype arguments, so both need the
    /// receiver's instantiation of the declaring class. Type parameters of the
    /// body itself are left alone, which keeps flow-narrowed types valid.
    fn specialize_field_to_current_receiver(
        &mut self,
        owner: &DeclarationId,
        field: &crate::identity::FieldId,
        knowledge: TypeKnowledge,
    ) -> TypeKnowledge {
        let Some(ty) = knowledge.ty() else { return knowledge };
        if field.side != DispatchSide::Instance || (self.receiver_value_override.is_none() && field.owner == *owner) {
            return knowledge;
        }
        let Some(receiver) = self.receiver_value_override.or_else(|| self.instance_type_of(owner)) else {
            return knowledge;
        };
        match self.specialize_type_to_receiver(receiver, &field.owner, ty) {
            Some(specialized) if specialized != ty => knowledge.map_type(|_| specialized),
            _ => knowledge,
        }
    }

    pub(crate) fn write_current_field(
        &mut self,
        field: crate::identity::FieldId,
        contract: TypeKnowledge,
        current: TypeKnowledge,
        validity: crate::checker::flow::FieldContractValidity,
        causal_invalidity: crate::checker::causal::CausalInvalidity,
    ) {
        if self.flow.get_field(&field).is_none() {
            self.flow.seed_field(crate::checker::flow::FieldState {
                field: field.clone(),
                contract,
                current: TypeKnowledge::Unknown(UnknownReason::MissingInitializer),
                initialization: crate::checker::flow::FieldInitialization::Uninitialized,
                validity: crate::checker::flow::FieldContractValidity::Unchecked,
                causal_invalidity: crate::checker::causal::CausalInvalidity::Clean,
                version: 0,
            });
        }
        self.flow.write_field(
            &field,
            current,
            crate::checker::flow::FieldInitialization::DefinitelyInitialized,
            validity,
            causal_invalidity,
        );
    }

    pub fn resolve_type_name(&self, name: &str) -> Option<DeclarationId> {
        self.resolver.resolve_type_name(&self.current_module, name, &[]).or_else(|| {
            let current = self.current_class.as_ref()?;
            (current.module == self.current_module && current.name.as_ref() == name && self.declarations.contains(current)).then(|| current.clone())
        })
    }

    pub fn resolve_type_name_with_path(&self, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.resolver.resolve_type_name(&self.current_module, root, members)
    }

    pub fn resolve_type_parameter(&self, name: &str) -> Option<TypeId> {
        self.resolver.resolve_type_parameter(name)
    }

    /// Returns whether a declaration-owned generic parameter (`owner_decl`) is
    /// lexically in scope at the current checking site.
    ///
    /// Used when inspecting underconstrained `ExactCase` values so that ONLY
    /// unbound enum-declaration parameters (never lexically in-scope generic
    /// parameters of an enclosing class, enum, impl, trait, or callable) may
    /// be specialized or instantiated as inference variables.
    pub(crate) fn is_declaration_type_parameter_in_scope(&self, param: crate::types::id::TypeParameterId, owner_decl: &DeclarationId) -> bool {
        if self.current_class.as_ref() == Some(owner_decl) {
            return true;
        }
        if self.current_callable.as_ref().and_then(|c| c.try_declaration_owner()) == Some(owner_decl) {
            return true;
        }
        let name = self.store.type_parameter(param).name.clone();
        self.resolver
            .resolve_type_parameter(&name)
            .is_some_and(|resolved_ty| matches!(self.store.get(resolved_ty), TypeData::Parameter(resolved) if *resolved == param))
    }

    pub fn nominal_type_of(&mut self, decl: &DeclarationId) -> Option<TypeId> {
        record_declaration_shell_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, decl);
        self.declarations.form(decl)
    }

    /// Returns the proper instance type for a declaration in its generic body.
    ///
    /// A declaration form is intentionally constructor-kinded while its generic
    /// parameters are unsaturated. An instance expression such as `self` must
    /// carry that declaration's canonical parameter forms instead of exposing
    /// the constructor as a value type.
    ///
    /// Proper and constructor-kinded parameters both have such a form. A
    /// declaration with row or pack parameters has no instance type here.
    pub fn instance_type_of(&mut self, decl: &DeclarationId) -> Option<TypeId> {
        record_declaration_shell_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, decl);
        let Some(info) = self.declarations.get(decl) else {
            return Some(self.store.nominal(decl.clone()));
        };
        let form = info.form;
        let Some(signature) = info.generic_signature.as_ref() else {
            return Some(form);
        };
        let parameters = signature.parameters.to_vec();
        let arguments = parameters
            .iter()
            .map(|&parameter| {
                let kind = self.store.type_parameter(parameter).kind;
                let denotes_term =
                    kind == crate::types::id::KindId::TYPE || matches!(self.store.get_kind(kind), crate::types::kind::KindData::Arrow { .. });
                denotes_term.then(|| self.store.parameter_form(parameter))
            })
            .collect::<Option<Vec<_>>>()?;
        self.store.apply_type_form(form, &arguments).ok()
    }

    /// Applies a declaration's canonical generic binders to its form.
    ///
    /// Unlike [`Self::instance_type_of`], this preserves every parameter kind,
    /// including record-row binders, for lexical type-form denotations.
    pub(crate) fn declaration_form_with_parameters(&mut self, decl: &DeclarationId) -> Option<TypeId> {
        record_declaration_shell_dependency(&self.semantic_dependencies, &self.semantic_observations, self.observation_db, decl);
        let info = self.declarations.get(decl)?;
        let Some(signature) = info.generic_signature.as_ref() else {
            return Some(info.form);
        };
        let arguments = signature
            .parameters
            .iter()
            .map(|&parameter| {
                if self.store.type_parameter(parameter).kind == crate::types::id::KindId::RECORD_ROW {
                    let row = self
                        .store
                        .record_row_checked(Vec::new(), crate::types::row::RecordRowTail::Parameter(parameter))
                        .ok()?;
                    Some(crate::types::store::StaticArgument::RecordRow(row))
                } else {
                    Some(crate::types::store::StaticArgument::Term(self.store.parameter_form(parameter)))
                }
            })
            .collect::<Option<Vec<_>>>()?;
        self.store.apply_static_form(info.form, &arguments).ok()
    }

    pub(crate) fn core_type(&mut self, decl: &DeclarationId) -> Option<TypeId> {
        self.declaration_info(decl).map(|info| info.form)
    }

    pub fn record_derivation(
        &mut self,
        step: crate::explain::ExplanationStep,
        rule: crate::explain::DerivationRule,
        status: crate::types::evidence::EvidenceStatus,
        origin: crate::types::evidence::EvidenceOrigin,
        evidence: Vec<crate::explain::EvidenceRef>,
        parents: Vec<crate::identity::ExplanationId>,
    ) -> crate::identity::ExplanationId {
        self.explanations
            .alloc_full(step, rule, status, origin, evidence, parents)
            .expect("checking context explanation arena is source mutable")
    }

    /// Legacy compatibility query. Suppression is now carried by the owning
    /// expression's [`AnalysisStatus`] and is never reconstructed from a
    /// context-side side table.
    pub fn suppression_cause(&self, _id: ExpressionId) -> Option<crate::checker::causal::SuppressionCause> {
        None
    }

    pub fn finalize(
        mut self,
        callable: CallableId,
        body_range: SourceRange,
        status: crate::checker::analysis::CallableAnalysisStatus,
    ) -> crate::checker::analysis::CallableAnalysis {
        let normal_returns = self.take_normal_return_exits();
        self.finalize_with_normal_returns(callable, body_range, status, normal_returns)
    }

    pub fn finalize_with_normal_returns(
        self,
        callable: CallableId,
        body_range: SourceRange,
        status: crate::checker::analysis::CallableAnalysisStatus,
        normal_returns: Vec<crate::checker::analysis::NormalReturnFact>,
    ) -> crate::checker::analysis::CallableAnalysis {
        self.finalize_with_normal_returns_and_control(callable, body_range, status, normal_returns).0
    }

    fn finalize_with_normal_returns_and_control(
        mut self,
        callable: CallableId,
        body_range: SourceRange,
        status: crate::checker::analysis::CallableAnalysisStatus,
        normal_returns: Vec<crate::checker::analysis::NormalReturnFact>,
    ) -> (crate::checker::analysis::CallableAnalysis, crate::checker::analysis::AnalysisControlTerminal) {
        let mut status = self.promote_callable_status(status).0;
        if self.relation_observation_conflict.borrow().is_some()
            && !matches!(
                status,
                super::analysis::CallableAnalysisStatus::Cancelled | super::analysis::CallableAnalysisStatus::BudgetExceeded
            )
        {
            status = super::analysis::CallableAnalysisStatus::Blocked;
        }
        if !self.ensure_sequence_publication_settled(body_range) && matches!(status, super::analysis::CallableAnalysisStatus::Complete) {
            status = match self.terminal_status {
                Some(AnalysisStatus::InternalFailure(incident)) => super::analysis::CallableAnalysisStatus::InternalFailure(incident),
                Some(AnalysisStatus::Cancelled) => super::analysis::CallableAnalysisStatus::Cancelled,
                Some(AnalysisStatus::BudgetExceeded(_)) => super::analysis::CallableAnalysisStatus::BudgetExceeded,
                _ => super::analysis::CallableAnalysisStatus::Blocked,
            };
        }
        if matches!(status, super::analysis::CallableAnalysisStatus::Complete) {
            let required = self.expressions.keys().copied().collect::<BTreeSet<_>>();
            self.finalize_unresolved_lexical_names(&required);
        }
        let mut return_validation = self.validate_return_contract(status, &normal_returns);
        let frozen_proofs = match crate::types::proof::freeze_callable_proofs(
            &self.rigids,
            self.store,
            &self.match_resolutions,
            &self.pattern_site_resolutions,
            &self.match_test_resolutions,
        ) {
            Ok(proofs) => proofs,
            Err(error) => {
                let incident = self.publish_analysis_incident(format!("callable proof publication failed: {error:?}"));
                status = super::analysis::CallableAnalysisStatus::InternalFailure(incident);
                crate::types::proof::FrozenCallableProofs {
                    graph: Default::default(),
                    matches: Default::default(),
                    sites: Default::default(),
                    match_tests: Default::default(),
                }
            }
        };
        if self.control.is_cancelled() {
            self.record_terminal_status(AnalysisStatus::Cancelled);
        }
        let (final_status, control) = self.promote_callable_status(status);
        status = final_status;
        if control.is_terminal() {
            return_validation = crate::signature::ReturnContractValidation::Blocked;
        }
        // A conflict is an authority failure, not an internal diagnostic
        // product that can be published as a Ready analysis.
        if self.relation_observation_conflict.borrow().is_some()
            && !matches!(
                status,
                super::analysis::CallableAnalysisStatus::Cancelled | super::analysis::CallableAnalysisStatus::BudgetExceeded
            )
        {
            status = super::analysis::CallableAnalysisStatus::Blocked;
            return_validation = crate::signature::ReturnContractValidation::Blocked;
        }
        self.observe_surface_reads();
        let semantic_dependencies = self.semantic_dependencies_snapshot();
        let entry_flow = self.current_flow_summary();
        let flow_graph = self
            .flow_graph
            .unwrap_or_else(|| std::sync::Arc::new(crate::checker::flow::graph::FlowGraph::default()));

        let return_summary = crate::checker::analysis::normal_return_summary(self.store, &normal_returns);
        let return_explanation = Some(
            self.explanations
                .alloc(
                    crate::explain::ExplanationStep::CallableReturnSummary {
                        callable: callable.clone(),
                        returns: normal_returns.iter().map(|exit| exit.knowledge.clone()).collect::<Vec<_>>().into_boxed_slice(),
                        result: return_summary.clone(),
                    },
                    return_summary.status().unwrap_or(crate::types::evidence::EvidenceStatus::Assumed),
                    return_summary.origin().unwrap_or(crate::types::evidence::EvidenceOrigin::Flow),
                    Vec::new(),
                )
                .expect("checking context explanation arena is source mutable"),
        );
        let exits = crate::checker::analysis::BodyExitFacts {
            normal_returns,
            throws: self.throw_exit_flows,
            unreachable: false,
        };
        let mut bindings: crate::checker::analysis::BindingAnalysisIndex = self.binding_history.into();
        bindings
            .extend_source(self.flow.bindings)
            .expect("checking context binding products are source mutable");
        let binding_origins = bindings
            .keys()
            .map(|binding| {
                (
                    *binding,
                    self.seeded_module_value_origins
                        .get(binding)
                        .cloned()
                        .unwrap_or(crate::checker::analysis::CallableBindingOrigin::BodyLocal),
                )
            })
            .collect::<crate::checker::analysis::CallableBindingOriginIndex>();

        (
            crate::checker::analysis::CallableAnalysis {
                callable,
                body_range,
                body_source_owner: None,
                expressions: self.expressions,
                for_iteration_lanes: std::sync::Arc::new(self.for_iteration_lanes),
                positional_expansions: std::sync::Arc::new(self.positional_expansions),
                known_invalid_positional_expansions: std::sync::Arc::new(self.known_invalid_positional_expansions),
                type_tests: std::sync::Arc::new(self.type_tests),
                existential_coercions: std::sync::Arc::new(self.existential_coercions),
                unreachable_statements: std::sync::Arc::new(self.skipped_unreachable_statements.difference(&self.reached_statements).copied().collect()),
                proof_predicates: std::sync::Arc::new(self.proof_predicates),
                static_applications: std::sync::Arc::new(self.checked_callable_static_applications.into()),
                sequence_literals: std::sync::Arc::new(self.sequence_literals),
                tuple_constructions: std::sync::Arc::new(self.tuple_constructions),
                bindings,
                checked_case_result_bindings: std::sync::Arc::new(crate::checker::analysis::CheckedCaseResultBindingIndex::from_source(
                    self.checked_case_result_bindings,
                )),
                binding_origins,
                associated_resolutions: std::sync::Arc::new(self.associated_resolutions),
                callable_reference_resolutions: std::sync::Arc::new(self.callable_reference_resolutions),
                family_applications: std::sync::Arc::new(self.family_applications),
                match_resolutions: std::sync::Arc::new(frozen_proofs.matches),
                pattern_site_resolutions: std::sync::Arc::new(frozen_proofs.sites),
                match_test_resolutions: std::sync::Arc::new(frozen_proofs.match_tests),
                local_proof_graph: std::sync::Arc::new(frozen_proofs.graph),
                flow_graph,
                entry_flow,
                exits,
                return_validation,
                diagnostics: std::sync::Arc::from(self.diagnostics.into_boxed_slice()),
                internal_incidents: std::sync::Arc::from(self.analysis_incidents.into_values().collect::<Vec<_>>().into_boxed_slice()),
                explanations: std::sync::Arc::new(self.explanations),
                return_explanation,
                dependencies: std::sync::Arc::from(self.dependencies.into_iter().collect::<Vec<_>>().into_boxed_slice()),
                semantic_dependencies: std::sync::Arc::from(semantic_dependencies.into_iter().collect::<Vec<_>>().into_boxed_slice()),
                constructor_super_initializer: self.constructor_super_initializer,
                dependency_fingerprint: crate::db::ProductFingerprint::new(0),
                status,
                observed_import_phases: std::sync::Arc::new(crate::checker::analysis_map::AnalysisMap::from_source(self.observed_import_phases)),
            },
            control,
        )
    }

    pub fn record_associated_resolution(&mut self, expr_id: ExpressionId, resolution: crate::checker::associated::AssociatedResolution) {
        self.associated_resolutions
            .insert_source(expr_id, resolution)
            .expect("checking context associated resolutions are source mutable");
    }

    pub fn record_callable_reference_resolution(&mut self, expr_id: ExpressionId, resolution: crate::checker::associated::CallableReferenceResolution) {
        self.callable_reference_resolutions
            .insert_source(expr_id, resolution)
            .expect("checking context callable references are source mutable");
    }

    pub fn record_family_application(&mut self, expr_id: ExpressionId, resolution: crate::checker::associated::FamilyApplicationResolution) {
        self.family_applications
            .insert_source(expr_id, resolution)
            .expect("checking context family applications are source mutable");
    }

    pub fn record_match_resolution(&mut self, expr_id: ExpressionId, resolution: crate::match_semantics::MatchResolution) {
        self.match_resolutions
            .insert_source(expr_id, resolution)
            .expect("checking context match resolutions are source mutable");
    }

    pub fn record_pattern_site_resolution(&mut self, resolution: crate::match_semantics::PatternSiteResolution) {
        let key = crate::match_semantics::PatternSiteKey::new(resolution.kind, resolution.range);
        self.pattern_site_resolutions
            .insert_source(key, resolution)
            .expect("checking context pattern resolutions are source mutable");
    }

    pub fn record_match_test_resolution(&mut self, expr_id: ExpressionId, resolution: crate::match_semantics::MatchTestResolution) {
        self.match_test_resolutions
            .insert_source(expr_id, resolution)
            .expect("checking context match test resolutions are source mutable");
    }

    pub(crate) fn record_type_test(&mut self, resolution: crate::checker::type_test::TypeTestAnalysis) {
        self.type_tests
            .insert_source(resolution.expression, resolution.clone())
            .expect("checking context type tests are source mutable");
        if let Some(products) = self.active_static_iteration_products_mut() {
            products
                .type_tests
                .insert_source(resolution.expression, resolution)
                .expect("scoped type tests are source mutable");
        }
    }

    pub fn record_proof_predicate(&mut self, resolution: crate::checker::proof_predicate::ProofPredicateResolution) {
        self.proof_predicates.insert(resolution.expression, resolution.clone());
        if let Some(products) = self.active_static_iteration_products_mut() {
            products.proof_predicates.insert(resolution.expression, resolution);
        }
    }

    pub(crate) fn record_static_iteration_lane(&mut self, resolution: crate::checker::static_iteration::StaticIterationLaneResolution) {
        self.static_iteration_lanes.insert(resolution.source_expression, resolution.clone());
        if let Some(products) = self.active_static_iteration_products_mut() {
            products.lanes.insert(resolution.source_expression, resolution);
        }
    }

    pub(crate) fn with_static_iteration_path_frame<R>(
        &mut self,
        frame: crate::checker::static_iteration::StaticIterationPathStep,
        run: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.static_iteration_path.push(frame);
        let result = run(self);
        self.static_iteration_path.pop();
        result
    }

    pub(crate) fn merge_static_iteration_products(&mut self, products: crate::checker::static_iteration::StaticIterationScopedProductIndex) {
        for (path, products) in products {
            let current = self.static_iteration_products.entry(path).or_default();
            current.expressions.extend(products.expressions);
            current.lanes.extend(products.lanes);
            current.proof_predicates.extend(products.proof_predicates);
            current
                .type_tests
                .extend_source(products.type_tests.iter().map(|(id, test)| (*id, test.clone())))
                .expect("scoped type tests are source mutable");
            current.unreachable_statements.extend(products.unreachable_statements);
        }
    }

    fn capture_static_iteration_expression(&mut self, expression: ExpressionId, analysis: ExpressionAnalysis) {
        if let Some(products) = self.active_static_iteration_products_mut() {
            products.expressions.insert(expression, analysis);
        }
    }

    fn active_static_iteration_products_mut(&mut self) -> Option<&mut crate::checker::static_iteration::StaticIterationScopedProducts> {
        if self.phase != EvaluationPhase::Static || self.current_static_body_owner.is_none() || self.static_iteration_path.is_empty() {
            return None;
        }
        Some(self.static_iteration_products.entry(self.static_iteration_path.clone()).or_default())
    }

    pub fn record_data_declaration_dependency(&self, decl: &DeclarationId) {
        self.semantic_dependencies
            .borrow_mut()
            .insert(crate::checker::analysis::SemanticDependency::DataDeclaration(decl.clone()));
    }

    pub fn record_enum_declaration_dependency(&self, decl: &DeclarationId) {
        self.semantic_dependencies
            .borrow_mut()
            .insert(crate::checker::analysis::SemanticDependency::EnumDeclaration(decl.clone()));
    }

    pub fn record_associated_surface_dependency(&self, decl: &DeclarationId) {
        self.semantic_dependencies
            .borrow_mut()
            .insert(crate::checker::analysis::SemanticDependency::AssociatedSurface(decl.clone()));
    }

    pub fn validate_return_contract(
        &mut self,
        status: crate::checker::analysis::CallableAnalysisStatus,
        normal_returns: &[crate::checker::analysis::NormalReturnFact],
    ) -> crate::signature::ReturnContractValidation {
        let Some(contract) = self.expected_return.clone() else {
            return crate::signature::ReturnContractValidation::NotApplicable;
        };
        if contract.basis != crate::declaration_type::DeclaredTypeBasis::SourceAnnotation {
            return crate::signature::ReturnContractValidation::NotApplicable;
        }
        if contract.is_dynamic {
            return crate::signature::ReturnContractValidation::DynamicBoundary;
        }
        if status != crate::checker::analysis::CallableAnalysisStatus::Complete {
            return crate::signature::ReturnContractValidation::Blocked;
        }
        if normal_returns.is_empty() {
            return crate::signature::ReturnContractValidation::Satisfied(crate::types::evidence::EvidenceStatus::Established);
        }

        let mut accumulated_status = crate::types::evidence::EvidenceStatus::Established;
        let mut has_dynamic = false;

        for exit in normal_returns {
            // 1. Raw relation check first when Known to detect genuine type refutation
            if let Some(_raw_ty) = exit.knowledge.ty() {
                let outcome = self.check_knowledge_against_type(&exit.knowledge, contract.ty);
                if outcome.is_definitively_refuted() {
                    return crate::signature::ReturnContractValidation::Refuted;
                }
                if outcome.is_cancelled() || outcome.is_budget_exceeded() || outcome.is_internal_failure() {
                    return crate::signature::ReturnContractValidation::Blocked;
                }
            }

            // 2. Causal / status admissibility check
            if exit.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean {
                return crate::signature::ReturnContractValidation::Blocked;
            }
            match &exit.status {
                AnalysisStatus::Ready => {}
                AnalysisStatus::DynamicBoundary(_) => {
                    has_dynamic = true;
                    continue;
                }
                AnalysisStatus::Blocked(_)
                | AnalysisStatus::Cancelled
                | AnalysisStatus::BudgetExceeded(_)
                | AnalysisStatus::InternalFailure(_)
                | AnalysisStatus::Invalid(_)
                | AnalysisStatus::Suppressed(_) => {
                    return crate::signature::ReturnContractValidation::Blocked;
                }
            }

            // 3. Admissible publication knowledge check
            let pub_k = exit.publication_knowledge();
            match &pub_k {
                TypeKnowledge::Dynamic(_) => {
                    has_dynamic = true;
                }
                TypeKnowledge::Unknown(_) => {
                    return crate::signature::ReturnContractValidation::Blocked;
                }
                TypeKnowledge::Known(evidence) => {
                    let outcome = self.check_knowledge_against_type(&pub_k, contract.ty);
                    match outcome.normalize_refutation() {
                        RelationOutcome::Proven { .. } => {
                            accumulated_status = accumulated_status.meet(evidence.status());
                        }
                        RelationOutcome::Refuted(_) => {
                            return crate::signature::ReturnContractValidation::Refuted;
                        }
                        RelationOutcome::Blocked(_) | RelationOutcome::Cancelled | RelationOutcome::BudgetExceeded(_) | RelationOutcome::InternalFailure(_) => {
                            return crate::signature::ReturnContractValidation::Blocked;
                        }
                        RelationOutcome::DynamicBoundary(_) => {
                            has_dynamic = true;
                        }
                    }
                }
            }
        }

        if has_dynamic {
            crate::signature::ReturnContractValidation::DynamicBoundary
        } else {
            crate::signature::ReturnContractValidation::Satisfied(accumulated_status)
        }
    }
}

/// Whether an obligation subject names the receiver type. A trait's own
/// obligations keep `Self` symbolic, while a receiver is always interned.
fn term_denotes(store: &TypeStore, term: &crate::types::parameter::TypeTerm, receiver: TypeId) -> bool {
    use crate::types::parameter::TypeTerm;
    match term {
        TypeTerm::Canonical(ty) => *ty == receiver,
        TypeTerm::SelfType(term) => matches!(store.get(receiver), TypeData::SelfType(own) if own == term),
        TypeTerm::Infer(_) => false,
    }
}

/// Keeps core type-test calls available to standalone semantic checking.
/// Workspace sessions normally publish these declarations from the embedded
/// core source; direct checker fixtures intentionally do not load that module.
pub(crate) fn ensure_core_object_type_tests(_store: &mut TypeStore, declarations: &DeclarationTypeTable, dispatch: &mut SurfaceDispatchResolver) {
    let class = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Class);
    let class_surface = dispatch
        .get_surface(&class)
        .cloned()
        .unwrap_or_else(|| DeclarationSurface::new(Some(class.clone())));
    if let Some(class_form) = declarations.form(&class) {
        dispatch.register_type(class_form, class.clone());
    }
    dispatch.register_surface(class, class_surface);

    // TDR-0103 §1: `Object.is` is a compiler-owned facade declared by Universe
    // source, and `is!` is retired. Standalone checking therefore injects no
    // `is` or `is!` runtime selector, so `value.is(target)` never becomes an
    // alternate spelling of the type-test operator.
    let object = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Object);
    let bool_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Bool);
    if declarations.form(&bool_decl).is_some() {
        let surface = dispatch
            .get_surface(&object)
            .cloned()
            .unwrap_or_else(|| DeclarationSurface::new(Some(object.clone())));
        if let Some(object_form) = declarations.form(&object) {
            dispatch.register_type(object_form, object.clone());
        }
        dispatch.register_surface(object, surface);
    }
}

fn local_type_is_soundly_widenable(ctx: &mut CheckingContext<'_>, local_type: &LocalType, expected: TypeId, constraints: &[LocalConstraint]) -> bool {
    let expected_local = LocalType::from_canonical(ctx.store, expected, &HashMap::new());
    for constraint in constraints {
        let LocalConstraint::Equivalent { left, right } = constraint else {
            continue;
        };
        let mut rigid_bindings = BTreeMap::new();
        collect_equivalent_rigid_bindings(left, right, &mut rigid_bindings);
        if rigid_bindings.is_empty() {
            continue;
        }
        let rewritten = rewrite_local_rigids(local_type, &rigid_bindings);
        if rewritten.alpha_equivalent(&expected_local) {
            return true;
        }
    }

    if let Some(upper) = constraints.iter().find_map(|constraint| match constraint {
        LocalConstraint::Subtype {
            lower,
            upper: LocalType::Canonical(upper),
        } if lower == local_type => Some(*upper),
        _ => None,
    }) {
        return upper == expected || ctx.check_subtype_with_control(upper, expected).is_proven();
    }

    match local_type {
        LocalType::Canonical(ty) => ctx.check_subtype_with_control(*ty, expected).is_proven(),
        LocalType::Applied { origin, .. } => match origin.as_ref() {
            LocalType::Canonical(origin) => ctx.check_subtype_with_control(*origin, expected).is_proven(),
            _ => false,
        },
        LocalType::Union(members) => members.iter().all(|member| local_type_is_soundly_widenable(ctx, member, expected, constraints)),
        LocalType::Intersection(members) => {
            // A & B <: T is sound when at least one factor is known below T.
            // Do not require all factors: that would reject valid intersection
            // narrowing and is stricter than the canonical relation.
            members.iter().any(|member| local_type_is_soundly_widenable(ctx, member, expected, constraints))
        }
        LocalType::Tuple(elements) => {
            let LocalType::Tuple(expected_elements) = LocalType::from_canonical(ctx.store, expected, &HashMap::new()) else {
                return false;
            };
            elements.len() == expected_elements.len()
                && elements.iter().zip(expected_elements.iter()).all(|(left, right)| {
                    let LocalType::Canonical(expected) = &right.ty else {
                        return false;
                    };
                    local_type_is_soundly_widenable(ctx, &left.ty, *expected, constraints)
                })
        }
        _ => false,
    }
}

fn collect_equivalent_rigid_bindings(left: &LocalType, right: &LocalType, bindings: &mut BTreeMap<crate::types::id::RigidTypeVariableId, LocalType>) {
    match (left, right) {
        (LocalType::Rigid(rigid), other) if other.free_rigids().is_empty() => {
            if bindings.get(rigid).is_none_or(|existing| existing == other) {
                bindings.insert(*rigid, other.clone());
            }
        }
        (other, LocalType::Rigid(rigid)) if other.free_rigids().is_empty() => {
            if bindings.get(rigid).is_none_or(|existing| existing == other) {
                bindings.insert(*rigid, other.clone());
            }
        }
        (
            LocalType::Applied {
                origin: left_origin,
                arguments: left_arguments,
            },
            LocalType::Applied {
                origin: right_origin,
                arguments: right_arguments,
            },
        ) if left_arguments.len() == right_arguments.len() => {
            collect_equivalent_rigid_bindings(left_origin, right_origin, bindings);
            for (left, right) in left_arguments.iter().zip(right_arguments.iter()) {
                collect_equivalent_rigid_bindings(left, right, bindings);
            }
        }
        (
            LocalType::ExactCase {
                variant: left_variant,
                enum_type: left_enum,
            },
            LocalType::ExactCase {
                variant: right_variant,
                enum_type: right_enum,
            },
        ) if left_variant == right_variant => collect_equivalent_rigid_bindings(left_enum, right_enum, bindings),
        (LocalType::Union(left), LocalType::Union(right)) | (LocalType::Intersection(left), LocalType::Intersection(right)) if left.len() == right.len() => {
            // This collector is opportunistic: canonicalized members normally
            // share order; a mismatch merely yields fewer bindings and later
            // proof logic remains authoritative.
            for (left, right) in left.iter().zip(right.iter()) {
                collect_equivalent_rigid_bindings(left, right, bindings);
            }
        }
        (LocalType::Tuple(left), LocalType::Tuple(right)) if left.len() == right.len() => {
            for (left, right) in left.iter().zip(right.iter()).filter(|(left, right)| left.label == right.label) {
                collect_equivalent_rigid_bindings(&left.ty, &right.ty, bindings);
            }
        }
        (LocalType::Record(left), LocalType::Record(right)) if left.len() == right.len() => {
            for (left, right) in left.iter().zip(right.iter()).filter(|(left, right)| left.key == right.key) {
                collect_equivalent_rigid_bindings(&left.ty, &right.ty, bindings);
            }
        }
        (
            LocalType::Callable {
                parameters: left_parameters,
                return_type: left_return,
            },
            LocalType::Callable {
                parameters: right_parameters,
                return_type: right_return,
            },
        ) if left_parameters.len() == right_parameters.len() => {
            for (left, right) in left_parameters
                .iter()
                .zip(right_parameters.iter())
                .filter(|(left, right)| left.label == right.label && left.rest == right.rest && left.rest_value == right.rest_value)
            {
                collect_equivalent_rigid_bindings(&left.ty, &right.ty, bindings);
            }
            collect_equivalent_rigid_bindings(left_return, right_return, bindings);
        }
        _ => {}
    }
}

fn rewrite_local_rigids(local: &LocalType, bindings: &BTreeMap<crate::types::id::RigidTypeVariableId, LocalType>) -> LocalType {
    match local {
        LocalType::Rigid(rigid) => bindings.get(rigid).cloned().unwrap_or_else(|| local.clone()),
        LocalType::Canonical(_) => local.clone(),
        LocalType::Applied { origin, arguments } => LocalType::Applied {
            origin: Box::new(rewrite_local_rigids(origin, bindings)),
            arguments: arguments.iter().map(|argument| rewrite_local_rigids(argument, bindings)).collect(),
        },
        LocalType::ExactCase { variant, enum_type } => LocalType::ExactCase {
            variant: variant.clone(),
            enum_type: Box::new(rewrite_local_rigids(enum_type, bindings)),
        },
        LocalType::Union(members) => LocalType::Union(members.iter().map(|member| rewrite_local_rigids(member, bindings)).collect()),
        LocalType::Intersection(members) => LocalType::Intersection(members.iter().map(|member| rewrite_local_rigids(member, bindings)).collect()),
        LocalType::Tuple(elements) => LocalType::Tuple(
            elements
                .iter()
                .map(|element| crate::types::rigid::LocalTupleElement {
                    label: element.label.clone(),
                    ty: rewrite_local_rigids(&element.ty, bindings),
                })
                .collect(),
        ),
        LocalType::Record(fields) => LocalType::Record(
            fields
                .iter()
                .map(|field| crate::types::rigid::LocalRecordField {
                    key: field.key.clone(),
                    ty: rewrite_local_rigids(&field.ty, bindings),
                })
                .collect(),
        ),
        LocalType::Callable { parameters, return_type } => LocalType::Callable {
            parameters: parameters
                .iter()
                .map(|parameter| crate::types::rigid::LocalCallableParameter {
                    label: parameter.label.clone(),
                    ty: rewrite_local_rigids(&parameter.ty, bindings),
                    rest: parameter.rest,
                    rest_value: parameter.rest_value,
                })
                .collect(),
            return_type: Box::new(rewrite_local_rigids(return_type, bindings)),
        },
    }
}

/// Proof-aware outcome of one conditional lookup. `Missing` means no candidate
/// can affect the selector. `Terminal` must block ordinary and trait fallback.
enum ConditionalLookup {
    Selected(Box<ResolvedDispatch>),
    Missing,
    Terminal(crate::trait_dispatch::TraitDispatchTerminal),
}

/// Precedence decision for one conditional candidate. Only `NotApplicable`
/// lets lower-precedence candidates or ordinary fallback continue.
enum ConditionalCandidateDecision {
    Selected(crate::impls::InherentImplSpecialization),
    NotApplicable,
    Terminal(crate::trait_dispatch::TraitDispatchTerminal),
}

fn decide_conditional_candidate(outcome: crate::impls::ImplApplicabilityResult) -> ConditionalCandidateDecision {
    match outcome {
        crate::impls::ImplApplicabilityResult::Applicable(spec) => ConditionalCandidateDecision::Selected(spec),
        crate::impls::ImplApplicabilityResult::NotApplicable => ConditionalCandidateDecision::NotApplicable,
        terminal => ConditionalCandidateDecision::Terminal(crate::trait_dispatch::TraitDispatchTerminal::from_inherent_applicability(terminal)),
    }
}

/// An applicable conditional candidate without complete conformance provenance
/// has no executable authority. That is an internal inconsistency, not absence.
fn incomplete_provenance_terminal() -> crate::trait_dispatch::TraitDispatchTerminal {
    crate::trait_dispatch::TraitDispatchTerminal::InternalFailure("applicable conditional candidate lacks complete conformance provenance".into())
}

/// Maps a failed receiver specialization to its terminal state. A candidate
/// whose owner cannot be specialized is unresolved, never absent.
fn receiver_specialization_terminal(failure: ReceiverSpecializationFailure) -> crate::trait_dispatch::TraitDispatchTerminal {
    use crate::trait_dispatch::TraitDispatchTerminal;
    match failure {
        ReceiverSpecializationFailure::Blocked(reason) => TraitDispatchTerminal::Blocked(reason),
        ReceiverSpecializationFailure::Cancelled => TraitDispatchTerminal::Cancelled,
        ReceiverSpecializationFailure::BudgetExceeded(report) => TraitDispatchTerminal::BudgetExceeded(report),
        other => TraitDispatchTerminal::InternalFailure(format!("conditional candidate owner specialization failed: {other:?}").into_boxed_str()),
    }
}

/// Collects the assumed-dispatch candidates one generic conformance bound
/// offers for `selector`.
///
/// Every requirement with the selector is a candidate, and a requirement
/// inherited through several distinct applications of one generic parent
/// contributes one candidate per application contract. More than one
/// candidate makes the unqualified send ambiguous; no candidate is preferred
/// by declaration or closure order.
fn push_assumed_trait_candidates(
    candidates: &mut Vec<(
        crate::generic_evidence::GenericConformanceKey,
        crate::traits::TraitSurfaceMember,
        std::sync::Arc<crate::traits::TraitSurface>,
        Option<crate::generic_evidence::HeaderWitnessCoordinate>,
    )>,
    key: &crate::generic_evidence::GenericConformanceKey,
    surface: &std::sync::Arc<crate::traits::TraitSurface>,
    selector: &Selector,
    side: DispatchSide,
) {
    for member in surface.members_for_selector(selector, side) {
        match member.origin.inherited().filter(|origin| !origin.additional.is_empty()) {
            Some(origin) => {
                let applications = std::iter::once((&origin.application, &member.signature))
                    .chain(origin.additional.iter().map(|contract| (&contract.application, &contract.signature)));
                for (application, signature) in applications {
                    let mut candidate = member.with_contract(signature.clone());
                    candidate.origin = crate::traits::TraitRequirementOrigin::Inherited(Box::new(crate::traits::InheritedRequirementOrigin {
                        application: application.clone(),
                        additional: Box::new([]),
                    }));
                    candidates.push((key.clone(), candidate, surface.clone(), None));
                }
            }
            None => candidates.push((key.clone(), member.clone(), surface.clone(), None)),
        }
    }
}

/// Returns the exact trait application whose requirement an assumed candidate
/// invokes: the bound itself for a declared requirement, or the inherited
/// application with the bound's arguments substituted.
fn assumed_requirement_application(
    store: &mut crate::types::store::TypeStore,
    key: &crate::generic_evidence::GenericConformanceKey,
    member: &crate::traits::TraitSurfaceMember,
    surface: &crate::traits::TraitSurface,
) -> crate::traits::TraitRef {
    let Some(origin) = member.origin.inherited() else {
        return key.trait_ref.clone();
    };
    let mut substitution = crate::types::substitution::TypeSubstitution::new();
    if let Some(signature) = &surface.generic_signature {
        for (&parameter, &argument) in signature.parameters.iter().zip(key.trait_ref.arguments.iter()) {
            substitution.bind(parameter, argument);
        }
    }
    crate::generic_evidence::substitute_trait_ref(&origin.application, &substitution, store)
}

#[cfg(test)]
mod tests {
    use super::{CheckingContext, TrackingTypeResolver};
    use crate::checker::binding::{BindingContract, BindingContractOrigin};
    use crate::checker::causal::CausalInvalidity;
    use crate::checker::flow::state::FlowInvariantFailure;
    use crate::checker::incident::{InternalSemanticIncidentDetails, InternalSemanticIncidentKind};
    use crate::declarations::bootstrap_universe_declarations;
    use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
    use crate::dispatch::{CallableSignature, ResolvedDispatchResult};
    use crate::identity::{CallableId, DeclarationId, DispatchSide, ModuleId};
    use crate::types::SimpleTypeResolver;
    use crate::types::annotation::{ModuleRouteResolution, TypeResolver};
    use crate::types::id::TypeId;
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::TypeStore;
    use crate::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::rc::Rc;
    use telos_common::range::SourceRange;

    fn relation_observation_module() -> ModuleId {
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("relation_evidence").unwrap()]),
        )
    }

    fn publish_relation_observation(db: &mut crate::db::SemanticDb, key: crate::db::QueryKey, fingerprint: crate::db::ProductFingerprint) {
        db.publish_observed_ready(
            key,
            db.revision(),
            crate::db::InputFingerprint::ZERO,
            fingerprint,
            crate::db::QueryValue::from_bytes(b"hierarchy evidence"),
            [],
        )
        .unwrap();
    }

    #[test]
    fn relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured() {
        use crate::checker::analysis::SemanticDependency;
        use crate::db::{ProductFingerprint, QueryKey, SemanticDb};
        use crate::declarations::DeclarationTypeTable;
        use crate::dispatch::SurfaceDispatchResolver;
        let module = relation_observation_module();
        let child = DeclarationId::new(module.clone(), "EvidenceChild".into());
        let middle = DeclarationId::new(module.clone(), "EvidenceMiddle".into());
        let parent = DeclarationId::new(module.clone(), "EvidenceParent".into());
        let unrelated = DeclarationId::new(module.clone(), "Unrelated".into());
        let first_key = QueryKey::HierarchyEdge(child.clone());
        let missing_key = QueryKey::HierarchyEdge(middle.clone());
        let unrelated_key = QueryKey::HierarchyEdge(unrelated);
        let fp = ProductFingerprint::new(71);
        let mut db = SemanticDb::new();
        publish_relation_observation(&mut db, first_key.clone(), fp);
        let mut hierarchy = MapTypeHierarchy::new();
        hierarchy.insert(child.clone(), middle.clone());
        hierarchy.insert(middle.clone(), parent.clone());
        let mut store = TypeStore::new();
        let sub = store.nominal(child.clone());
        let sup = store.nominal(parent);
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let resolver = SimpleTypeResolver::new();
        let control = super::CheckerControl::default();
        let mut ctx = CheckingContext::new_with_dispatch_ref_and_control(&mut store, &hierarchy, &resolver, &declarations, &dispatch, module, control.clone());
        ctx.attach_observation_db(&db);
        // Evidence outside the invocation must not be copied into its cache.
        ctx.semantic_observations
            .borrow_mut()
            .insert(unrelated_key.clone(), ProductFingerprint::new(99));
        assert!(ctx.check_subtype_with_control(sub, sup).is_proven());
        let authority = crate::types::relation::RelationAuthorityKey {
            store_id: ctx.store.id(),
            variance_epoch: ctx.store.variance_epoch(),
            hierarchy_token: ctx.hierarchy.relation_generation,
            assumptions_token: 0,
        };
        let key = crate::types::relation::DefinitiveRelationKey { authority, sub, sup };
        {
            let mut cache = control.relation_cache.borrow_mut();
            let extra = &cache.get(&key).unwrap().extra;
            assert!(extra.subjects.contains(&SemanticDependency::HierarchyEdge(child.clone())));
            assert!(extra.subjects.contains(&SemanticDependency::HierarchyEdge(middle.clone())));
            assert_eq!(
                extra.observations.as_ref(),
                &[crate::db::SemanticObservation {
                    dependency: first_key.clone(),
                    observed_fingerprint: fp,
                }]
            );
        }
        ctx.semantic_dependencies.borrow_mut().clear();
        ctx.semantic_observations.borrow_mut().clear();
        let hits = control.relation_cache.borrow().hits;
        assert!(ctx.check_subtype_with_control(sub, sup).is_proven());
        assert_eq!(control.relation_cache.borrow().hits, hits + 1);
        assert_eq!(ctx.semantic_observations.borrow().get(&first_key), Some(&fp));
        assert!(!ctx.semantic_observations.borrow().contains_key(&missing_key));
        assert!(!ctx.semantic_observations.borrow().contains_key(&unrelated_key));
        assert!(ctx.semantic_dependencies.borrow().contains(&SemanticDependency::HierarchyEdge(middle)));
        // The generic-aware entry point uses the same exact replay mechanism.
        assert!(ctx.check_subtype_with_generic_evidence(sub, sup).is_proven());
        ctx.semantic_dependencies.borrow_mut().clear();
        ctx.semantic_observations.borrow_mut().clear();
        let hits = control.relation_cache.borrow().hits;
        assert!(ctx.check_subtype_with_generic_evidence(sub, sup).is_proven());
        assert_eq!(control.relation_cache.borrow().hits, hits + 1);
        assert_eq!(ctx.semantic_observations.borrow().get(&first_key), Some(&fp));
        assert!(!ctx.semantic_observations.borrow().contains_key(&missing_key));
    }

    #[test]
    fn relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting() {
        use crate::checker::analysis::CallableAnalysisStatus;
        use crate::db::{ProductFingerprint, QueryKey, SemanticDb};
        use crate::declarations::DeclarationTypeTable;
        use crate::dispatch::SurfaceDispatchResolver;
        use crate::types::outcome::{BlockReason, RelationOutcome};
        let module = relation_observation_module();
        let child = DeclarationId::new(module.clone(), "ConflictChild".into());
        let parent = DeclarationId::new(module.clone(), "ConflictParent".into());
        let key = QueryKey::HierarchyEdge(child.clone());
        let old_fp = ProductFingerprint::new(81);
        let new_fp = ProductFingerprint::new(82);
        let mut old_db = SemanticDb::new();
        let mut new_db = SemanticDb::new();
        publish_relation_observation(&mut old_db, key.clone(), old_fp);
        publish_relation_observation(&mut new_db, key.clone(), new_fp);
        let mut hierarchy = MapTypeHierarchy::new();
        hierarchy.insert(child.clone(), parent.clone());
        let mut store = TypeStore::new();
        let sub = store.nominal(child.clone());
        let sup = store.nominal(parent);
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let resolver = SimpleTypeResolver::new();
        for replay in [false, true] {
            let control = super::CheckerControl::default();
            let mut ctx = CheckingContext::new_with_dispatch_ref_and_control(
                &mut store,
                &hierarchy,
                &resolver,
                &declarations,
                &dispatch,
                module.clone(),
                control.clone(),
            );
            ctx.attach_observation_db(&old_db);
            assert!(ctx.check_subtype_with_control(sub, sup).is_proven());
            if replay {
                // Simulate a different already-consumed fingerprint in the
                // enclosing attempt, then demand replay of the exact old one.
                ctx.semantic_observations.borrow_mut().insert(key.clone(), new_fp);
            } else {
                // A fresh generation must capture from the new read authority,
                // not silently reuse the enclosing first-read fingerprint.
                ctx.attach_observation_db(&new_db);
            }
            let hits = control.relation_cache.borrow().hits;
            assert_eq!(
                ctx.check_subtype_with_control(sub, sup),
                RelationOutcome::Blocked(BlockReason::SuppressedDependency)
            );
            assert_eq!(control.relation_cache.borrow().hits, hits + u64::from(replay));
            let (first, conflicting) = if replay { (new_fp, old_fp) } else { (old_fp, new_fp) };
            assert_eq!(ctx.semantic_observations.borrow().get(&key), Some(&first));
            assert_eq!(
                *ctx.relation_observation_conflict.borrow(),
                Some(super::RelationObservationConflict {
                    dependency: key.clone(),
                    first,
                    conflicting,
                })
            );
            // No later recovery can certify this attempt as a Ready body.
            assert_eq!(
                ctx.check_subtype_with_generic_evidence(sub, sup),
                RelationOutcome::Blocked(BlockReason::SuppressedDependency)
            );
            let callable = CallableId::new(
                child.clone(),
                telos_common::selector::Selector::method("work", []).unwrap(),
                DispatchSide::Instance,
            );
            let crate::checker::body::ObservedCallableAnalysis { analysis, observations, .. } =
                ctx.finalize_with_observations(callable, SourceRange { start: 0, end: 0 }, CallableAnalysisStatus::Complete);
            assert_eq!(analysis.status, CallableAnalysisStatus::Blocked);
            assert_eq!(analysis.return_validation, crate::signature::ReturnContractValidation::Blocked);
            assert_eq!(observations.get(&key), Some(&first));
        }
    }

    #[test]
    fn relation_observation_merge_is_atomic_on_conflicting_batch() {
        use crate::db::{ProductFingerprint, QueryKey};
        let module = relation_observation_module();
        let a = QueryKey::HierarchyEdge(DeclarationId::new(module.clone(), "A".into()));
        let b = QueryKey::HierarchyEdge(DeclarationId::new(module, "B".into()));
        let first = ProductFingerprint::new(1);
        let second = ProductFingerprint::new(2);
        let mut enclosing = std::collections::BTreeMap::from([(b.clone(), first)]);
        let incoming = [(&a, second), (&b, second)];
        let conflict = super::merge_relation_observations(&mut enclosing, incoming.into_iter()).unwrap();
        assert_eq!(conflict.dependency, b);
        assert_eq!(enclosing, std::collections::BTreeMap::from([(b, first)]));
    }

    #[test]
    fn finalization_resource_sidecar_reports_actual_return_check_terminal() {
        use crate::checker::analysis::{AnalysisControlTerminal, AnalysisStatus, CallableAnalysisStatus, NormalReturnFact};
        use crate::declarations::DeclarationTypeTable;
        use crate::dispatch::SurfaceDispatchResolver;
        use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
        use crate::types::outcome::{BudgetKind, BudgetReport, CancellationToken, QueryBudget};
        let module = relation_observation_module();
        let child = DeclarationId::new(module.clone(), "FinalChild".into());
        let parent = DeclarationId::new(module.clone(), "FinalParent".into());
        let mut hierarchy = MapTypeHierarchy::new();
        hierarchy.insert(child.clone(), parent.clone());
        let mut store = TypeStore::new();
        let sub = store.nominal(child.clone());
        let sup = store.nominal(parent);
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let resolver = SimpleTypeResolver::new();
        let token = CancellationToken::new();
        let control = super::CheckerControl::new(QueryBudget::new(0), &token);
        let mut ctx = CheckingContext::new_with_dispatch_ref_and_control(&mut store, &hierarchy, &resolver, &declarations, &dispatch, module, control);
        ctx.expected_return = Some(super::CallableReturnContract {
            ty: sup,
            basis: crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
            origin: EvidenceOrigin::DeveloperAnnotation,
            is_dynamic: false,
            source: None,
        });
        ctx.record_return_exit(NormalReturnFact {
            knowledge: TypeKnowledge::established(sub, EvidenceOrigin::Flow),
            flow: ctx.current_flow_summary(),
            status: AnalysisStatus::Ready,
            causal_invalidity: CausalInvalidity::Clean,
            direct_result_dependency: None,
        });
        assert_eq!(ctx.control.budget.borrow().steps_taken, 0);
        let callable = CallableId::new(child, telos_common::selector::Selector::method("work", []).unwrap(), DispatchSide::Instance);
        let observed = ctx.finalize_with_observations(callable, SourceRange { start: 0, end: 0 }, CallableAnalysisStatus::Complete);
        assert_eq!(observed.analysis.status, CallableAnalysisStatus::BudgetExceeded);
        assert_eq!(observed.analysis.return_validation, crate::signature::ReturnContractValidation::Blocked);
        assert_eq!(
            observed.control,
            AnalysisControlTerminal::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 0, 1))
        );
        assert_eq!(observed.remaining_budget.steps_taken, 1);
    }

    #[test]
    fn finalized_body_observations_include_return_contract_relation_reads() {
        use crate::checker::analysis::{AnalysisStatus, CallableAnalysisStatus, NormalReturnFact};
        use crate::db::{ProductFingerprint, QueryKey, SemanticDb};
        use crate::declarations::DeclarationTypeTable;
        use crate::dispatch::SurfaceDispatchResolver;
        use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
        let module = relation_observation_module();
        let child = DeclarationId::new(module.clone(), "ReturnChild".into());
        let parent = DeclarationId::new(module.clone(), "ReturnParent".into());
        let key = QueryKey::HierarchyEdge(child.clone());
        let fp = ProductFingerprint::new(91);
        let mut db = SemanticDb::new();
        publish_relation_observation(&mut db, key.clone(), fp);
        let mut hierarchy = MapTypeHierarchy::new();
        hierarchy.insert(child.clone(), parent.clone());
        let mut store = TypeStore::new();
        let sub = store.nominal(child.clone());
        let sup = store.nominal(parent);
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let resolver = SimpleTypeResolver::new();
        let mut ctx = CheckingContext::new_with_dispatch_ref_and_control(
            &mut store,
            &hierarchy,
            &resolver,
            &declarations,
            &dispatch,
            module,
            super::CheckerControl::default(),
        );
        ctx.attach_observation_db(&db);
        ctx.expected_return = Some(super::CallableReturnContract {
            ty: sup,
            basis: crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
            origin: EvidenceOrigin::DeveloperAnnotation,
            is_dynamic: false,
            source: None,
        });
        ctx.record_return_exit(NormalReturnFact {
            knowledge: TypeKnowledge::established(sub, EvidenceOrigin::Flow),
            flow: ctx.current_flow_summary(),
            status: AnalysisStatus::Ready,
            causal_invalidity: CausalInvalidity::Clean,
            direct_result_dependency: None,
        });
        assert!(!ctx.semantic_observations.borrow().contains_key(&key));
        let callable = CallableId::new(child, telos_common::selector::Selector::method("work", []).unwrap(), DispatchSide::Instance);
        let crate::checker::body::ObservedCallableAnalysis { analysis, observations, .. } =
            ctx.finalize_with_observations(callable, SourceRange { start: 0, end: 0 }, CallableAnalysisStatus::Complete);
        assert_eq!(analysis.status, CallableAnalysisStatus::Complete);
        assert_eq!(
            analysis.return_validation,
            crate::signature::ReturnContractValidation::Satisfied(crate::types::evidence::EvidenceStatus::Established)
        );
        assert_eq!(observations.get(&key), Some(&fp));
    }

    #[test]
    fn relation_authority_generations_isolate_shared_control_contexts_and_attachments() {
        use super::CheckerControl;
        use crate::declarations::DeclarationTypeTable;
        use crate::dispatch::SurfaceDispatchResolver;
        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let child = DeclarationId::new(module.clone(), "AuthorityChild".into());
        let parent = DeclarationId::new(module.clone(), "AuthorityParent".into());
        let sub = store.nominal(child.clone());
        let sup = store.nominal(parent.clone());
        let mut proven_hierarchy = MapTypeHierarchy::new();
        proven_hierarchy.insert(child, parent);
        let absent_hierarchy = MapTypeHierarchy::new();
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let resolver = SimpleTypeResolver::new();
        let control = CheckerControl::default();
        let db = crate::db::SemanticDb::new();
        let signatures = crate::signature::CallableSignatureTable::new();
        let first_generation;
        {
            let mut ctx = CheckingContext::new_with_dispatch_ref_and_control(
                &mut store,
                &proven_hierarchy,
                &resolver,
                &declarations,
                &dispatch,
                module.clone(),
                control.clone(),
            );
            first_generation = ctx.hierarchy.relation_generation;
            assert_ne!(ctx.hierarchy.clone().relation_generation, first_generation);
            assert!(ctx.check_subtype_with_control(sub, sup).is_proven());
            let hits = control.relation_cache.borrow().hits;
            assert!(ctx.check_subtype_with_control(sub, sup).is_proven());
            assert_eq!(control.relation_cache.borrow().hits, hits + 1);
            let before = ctx.hierarchy.relation_generation;
            ctx.attach_observation_db(&db);
            assert_ne!(ctx.hierarchy.relation_generation, before);
            assert!(ctx.check_subtype_with_control(sub, sup).is_proven());
            assert_eq!(control.relation_cache.borrow().hits, hits + 1);
            let before = ctx.hierarchy.relation_generation;
            ctx.attach_callable_signatures(&signatures);
            assert_ne!(ctx.hierarchy.relation_generation, before);
            let parent_generation = ctx.hierarchy.relation_generation;
            let child_generation = ctx.with_resolver(&resolver).hierarchy.relation_generation;
            let probe_generation = ctx
                .run_flow_probe(crate::checker::flow::FlowState::new(), |probe| probe.hierarchy.relation_generation)
                .value;
            assert_ne!(child_generation, parent_generation);
            assert_ne!(probe_generation, parent_generation);
            assert_ne!(child_generation, probe_generation);
        }
        let hits = control.relation_cache.borrow().hits;
        let mut ctx =
            CheckingContext::new_with_dispatch_ref_and_control(&mut store, &absent_hierarchy, &resolver, &declarations, &dispatch, module, control.clone());
        assert_ne!(ctx.hierarchy.relation_generation, first_generation);
        assert!(ctx.check_subtype_with_control(sub, sup).is_refuted());
        assert_eq!(control.relation_cache.borrow().hits, hits);
    }

    #[test]
    fn relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority() {
        use crate::declarations::DeclarationTypeTable;
        use crate::dispatch::SurfaceDispatchResolver;
        use crate::generic_evidence::{GenericEvidenceEnvironment, GenericEvidenceLayout};
        use crate::types::parameter::{GenericConstraint, TypeParameterData, TypeParameterOwner};
        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "AuthorityGeneric".into());
        let parameter = store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(owner),
            0,
            "T",
            crate::types::id::KindId::TYPE,
        ));
        let sub = store.parameter_form(parameter);
        let sup = store.nominal(DeclarationId::new(module.clone(), "AuthorityBound".into()));
        let other = store.nominal(DeclarationId::new(module.clone(), "AuthorityOther".into()));
        let first = GenericConstraint::Subtype {
            lower: sub.into(),
            upper: sup.into(),
        };
        let second = GenericConstraint::Subtype {
            lower: sub.into(),
            upper: other.into(),
        };
        let hierarchy = MapTypeHierarchy::new();
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let resolver = SimpleTypeResolver::new();
        let control = super::CheckerControl::default();
        let mut ctx = CheckingContext::new_with_dispatch_ref_and_control(&mut store, &hierarchy, &resolver, &declarations, &dispatch, module, control.clone());
        let empty = ctx.hierarchy.relation_assumptions_token(0, &[]);
        assert_ne!(empty, 0, "contextual empty environment is not bare authority");
        let a = ctx.hierarchy.relation_assumptions_token(42, std::slice::from_ref(&first));
        assert_eq!(a, ctx.hierarchy.relation_assumptions_token(42, std::slice::from_ref(&first)));
        let b = ctx.hierarchy.relation_assumptions_token(42, std::slice::from_ref(&second));
        assert_ne!(a, b, "a forced hash collision cannot alias constraint authority");
        assert_ne!(a, ctx.hierarchy.relation_assumptions_token(42, std::slice::from_ref(&first)));

        ctx.generic_evidence = GenericEvidenceEnvironment::new(Box::new([first]), Default::default(), GenericEvidenceLayout::empty());
        assert!(ctx.check_subtype_with_generic_evidence(sub, sup).is_proven());
        let hits = control.relation_cache.borrow().hits;
        assert!(ctx.check_subtype_with_generic_evidence(sub, sup).is_proven());
        assert_eq!(control.relation_cache.borrow().hits, hits + 1);
        assert!(ctx.check_subtype_with_control(sub, sup).is_refuted());
        ctx.generic_evidence = GenericEvidenceEnvironment::new(Box::new([second]), Default::default(), GenericEvidenceLayout::empty());
        assert!(ctx.check_subtype_with_generic_evidence(sub, sup).is_refuted());
        assert_eq!(control.relation_cache.borrow().hits, hits + 1);
    }

    #[test]
    fn native_availability_receipts_are_module_and_static_definition_scoped() {
        use super::{NativeCheckingContextCache, native_core_available};
        let baseline = crate::canonical_baseline::canonical_universe_semantic_baseline();
        let declarations = &baseline.base_declarations;
        let resolver = crate::resolver::LinkedTypeResolver::new(
            baseline.linked.clone(),
            declarations.iter().map(|(id, _)| id.clone()).collect(),
            ModuleId::universe_root(),
        );
        let module = ModuleId::universe_root();
        let mut cache = NativeCheckingContextCache::with_linked_resolver(declarations, &resolver);
        let expected = native_core_available(&resolver, declarations, &module);
        assert_eq!(cache.native_availability(&resolver, &module), (expected, false));
        assert_eq!(cache.native_availability(&resolver, &module), (expected, true));
        let another = baseline.linked.modules.keys().find(|&m| m != &module).unwrap();
        let other_expected = native_core_available(&resolver, declarations, another);
        assert_eq!(cache.native_availability(&resolver, another), (other_expected, false));
        assert_eq!(cache.native_availability(&resolver, another), (other_expected, true));
        resolver.update_static_definitions(&crate::static_definition::StaticDefinitionTable::default());
        assert_eq!(cache.native_availability(&resolver, &module), (expected, false));
        assert_eq!(cache.native_availability(&resolver, &module), (expected, true));
        let mut shadowed = SimpleTypeResolver::new();
        shadowed.insert(
            telos_native_surface::NATIVE_SURFACES[0].owner().name(),
            DeclarationId::new(module.clone(), "MissingNativeOwner".into()),
        );
        assert_eq!(cache.native_availability(&shadowed, &module), (false, false));
        assert_eq!(cache.native_availability(&resolver, &module), (expected, true));
    }

    #[test]
    fn native_signature_cache_restores_binders_and_isolates_incomplete_authority() {
        use super::{NativeCheckingContextCache, native_core_available};
        let module = ModuleId::universe_root();
        let baseline = crate::canonical_baseline::canonical_universe_semantic_baseline();
        let mut store = baseline.store.clone();
        let declarations = &baseline.base_declarations;
        let resolver = SimpleTypeResolver::new();
        let hierarchy = MapTypeHierarchy::new();
        assert!(native_core_available(&resolver, declarations, &module));
        let mut cache = NativeCheckingContextCache::new(declarations);
        let initial = cache.dispatch(&mut store, &resolver, &module).surfaces().clone();
        assert!(!initial.is_empty());
        let binders = cache.complete.as_ref().unwrap().binders.clone();
        eprintln!("native binder registrations: {}", binders.len());
        // Simulate an intervening source-owned binder replacing one native
        // currentness entry, then require native registration semantics back.
        for (id, data) in &binders {
            let mut altered = data.clone();
            altered.name = "changed_source_binder".into();
            let changed = store.intern_type_parameter(altered);
            assert_ne!(changed, *id);
        }
        {
            let context =
                CheckingContext::new_with_scoped_native_dispatch(&mut store, &hierarchy, &resolver, &resolver, declarations, module.clone(), Some(&mut cache));
            assert!(std::sync::Arc::ptr_eq(context.dispatch.surfaces(), &initial));
            for (id, data) in &binders {
                assert_eq!(context.store.find_type_parameter_id(&data.owner, data.index), Some(*id));
                assert_eq!(context.store.type_parameter(*id).source, None);
            }
        }
        let mut shadowed = SimpleTypeResolver::new();
        let owner = telos_native_surface::NATIVE_SURFACES[0].owner();
        shadowed.insert(owner.name(), DeclarationId::new(module.clone(), "MissingNativeOwner".into()));
        assert!(!native_core_available(&shadowed, declarations, &module));
        let incomplete = cache.dispatch(&mut store, &shadowed, &module).surfaces().clone();
        assert!(!std::sync::Arc::ptr_eq(&initial, &incomplete));
        let fresh = CheckingContext::new(&mut store, &hierarchy, &shadowed, declarations, module.clone());
        assert_eq!(
            incomplete
                .iter()
                .map(|(id, surface)| (
                    id.clone(),
                    crate::db::fingerprint::declaration_surface_product_fingerprint(surface, fresh.store)
                ))
                .collect::<Vec<_>>(),
            fresh
                .dispatch
                .surfaces()
                .iter()
                .map(|(id, surface)| (
                    id.clone(),
                    crate::db::fingerprint::declaration_surface_product_fingerprint(surface, fresh.store)
                ))
                .collect::<Vec<_>>()
        );
        drop(fresh);
        assert!(std::sync::Arc::ptr_eq(&initial, cache.dispatch(&mut store, &resolver, &module).surfaces()));
        let fresh = CheckingContext::new(&mut store, &hierarchy, &resolver, declarations, module);
        assert_eq!(
            initial
                .iter()
                .map(|(id, surface)| (
                    id.clone(),
                    crate::db::fingerprint::declaration_surface_product_fingerprint(surface, fresh.store)
                ))
                .collect::<Vec<_>>(),
            fresh
                .dispatch
                .surfaces()
                .iter()
                .map(|(id, surface)| (
                    id.clone(),
                    crate::db::fingerprint::declaration_surface_product_fingerprint(surface, fresh.store)
                ))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn scoped_native_dispatch_rebuilds_for_distinct_store_forks() {
        use super::NativeCheckingContextCache;
        let baseline = crate::canonical_baseline::canonical_universe_semantic_baseline();
        let declarations = &baseline.base_declarations;
        let module = ModuleId::universe_root();
        let resolver = SimpleTypeResolver::new();
        let mut a = baseline.store.fork_from_baseline();
        let mut b = baseline.store.fork_from_baseline();
        let mut cache = NativeCheckingContextCache::new(declarations);
        let first = cache.dispatch(&mut a, &resolver, &module).surfaces().clone();
        let second = cache.dispatch(&mut b, &resolver, &module).surfaces().clone();
        assert!(!std::sync::Arc::ptr_eq(&first, &second));
        assert_eq!(cache.complete.as_ref().unwrap().store_id, b.id());
    }

    struct IdentityOnlyTypeResolver(TypeMemberDeclarationId);

    impl TypeResolver for IdentityOnlyTypeResolver {
        fn resolve_type_name(&self, _current_module: &ModuleId, _root: &str, _members: &[String]) -> Option<DeclarationId> {
            None
        }

        fn resolve_associated_type_member_id(&self, _owner: &DeclarationId, _selector: &TypeMemberSelector) -> Option<TypeMemberDeclarationId> {
            Some(self.0.clone())
        }

        fn resolve_associated_type_member(
            &self,
            _owner: &DeclarationId,
            _selector: &TypeMemberSelector,
        ) -> Option<std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>> {
            // The surface selects the member, but its checked product has not
            // reached this resolver view yet.
            None
        }
    }

    #[test]
    fn tracking_resolver_demands_the_exact_unready_type_member_owner() {
        let module = ModuleId::universe_root();
        let owner = DeclarationId::new(module, "Owner".into());
        let id = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Item"));
        let key = crate::db::key::QueryKey::TypeMemberDeclaration(id.clone());
        let inner = IdentityOnlyTypeResolver(id);
        let dependencies = Rc::new(RefCell::new(BTreeSet::new()));
        let demands = Rc::new(RefCell::new(BTreeSet::new()));
        let resolver = TrackingTypeResolver {
            inner: &inner,
            dependencies,
            observations: Rc::new(RefCell::new(std::collections::BTreeMap::new())),
            observation_db: None,
            conformance_semantics: None,
            query_demands: demands.clone(),
            deferred_static_definitions: Rc::new(RefCell::new(BTreeSet::new())),
        };

        let product = resolver.resolve_associated_type_member(&owner, &TypeMemberSelector::named("Item"));

        assert!(product.is_none());
        assert_eq!(*demands.borrow(), BTreeSet::from([key]));
    }

    #[test]
    fn tracking_resolver_demands_only_a_known_deferred_static_definition() {
        let module = ModuleId::universe_root();
        let declaration = DeclarationId::new(module, "DeferredAlias".into());
        let inner = crate::types::SimpleTypeResolver::new();
        let dependencies = Rc::new(RefCell::new(BTreeSet::new()));
        let demands = Rc::new(RefCell::new(BTreeSet::new()));
        let resolver = TrackingTypeResolver {
            inner: &inner,
            dependencies,
            observations: Rc::new(RefCell::new(std::collections::BTreeMap::new())),
            observation_db: None,
            conformance_semantics: None,
            query_demands: demands.clone(),
            deferred_static_definitions: Rc::new(RefCell::new(BTreeSet::new())),
        };

        assert!(resolver.resolve_alias_form(&declaration).is_none());
        assert!(demands.borrow().is_empty(), "ordinary absent aliases are not scheduler demands");

        resolver.track_deferred_static_definition(declaration.clone());
        assert!(resolver.resolve_alias_form(&declaration).is_none());
        assert_eq!(*demands.borrow(), BTreeSet::from([crate::db::QueryKey::StaticDefinition(declaration)]));
    }

    #[test]
    fn expression_owner_stack_unwinds_in_all_build_profiles() {
        let module = ModuleId::universe_root();
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let resolver = SimpleTypeResolver::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, module);
        let outer = ctx.alloc_expression_id();
        let inner = ctx.alloc_expression_id();
        ctx.push_expression_owner(outer);
        ctx.push_expression_owner(inner);
        ctx.pop_expression_owner(inner);
        assert_eq!(ctx.current_expression_id(), Some(outer));
        ctx.pop_expression_owner(outer);
        assert_eq!(ctx.current_expression_id(), None);
    }

    #[test]
    fn late_blocked_relation_revokes_committed_tuple_construction() {
        use crate::checker::analysis::{AnalysisStatus, ExpressionAnalysis, TupleConstructionResolution};
        use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
        use crate::types::outcome::{BlockReason, RelationOutcome};
        let module = ModuleId::universe_root();
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let resolver = SimpleTypeResolver::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, module);
        let unit = ctx.store.unit();
        let range = SourceRange { start: 1, end: 3 };
        let blocked = ctx.alloc_expression_id();
        let independent = ctx.alloc_expression_id();
        for id in [blocked, independent] {
            ctx.expressions
                .insert_source(
                    id,
                    ExpressionAnalysis::ready(id, range, TypeKnowledge::established(unit, EvidenceOrigin::Syntax)),
                )
                .unwrap();
            ctx.stage_tuple_construction(
                TupleConstructionResolution {
                    source_expression: id,
                    source_range: range,
                    result_type: Some(unit),
                    contributions: Box::new([]),
                },
                Default::default(),
            );
        }
        assert_eq!(ctx.tuple_constructions.len(), 2);
        ctx.apply_relation_outcome(
            RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
            DiagnosticCode::TypeMismatch,
            "blocked contextual check",
            range,
            Some(blocked),
            None,
        );
        assert!(matches!(
            ctx.expressions.get(&blocked).unwrap().status,
            AnalysisStatus::Blocked(BlockReason::RecursiveFixpoint)
        ));
        assert!(!ctx.tuple_constructions.contains_key(&blocked));
        assert!(ctx.tuple_constructions.contains_key(&independent));
    }

    #[test]
    fn published_annotation_diagnostics_join_all_error_causes() {
        let module = ModuleId::universe_root();
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let resolver = SimpleTypeResolver::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, module.clone());

        let diagnostics = [
            SemanticDiagnostic::error_in(module.clone(), DiagnosticCode::AnnotationUnresolved, "first", SourceRange { start: 0, end: 1 }),
            SemanticDiagnostic::error_in(module, DiagnosticCode::AnnotationUnsupported, "second", SourceRange { start: 2, end: 3 }),
        ];
        let causal = ctx.publish_diagnostics(diagnostics);

        assert_eq!(causal, CausalInvalidity::Multiple);
        assert_eq!(ctx.diagnostics.len(), 2);
        assert!(ctx.diagnostics.iter().all(|diagnostic| diagnostic.root_cause.is_some()));
        assert_ne!(ctx.diagnostics[0].root_cause, ctx.diagnostics[1].root_cause);
    }

    #[test]
    fn flow_invariant_is_recorded_before_callable_containment() {
        let module = ModuleId::universe_root();
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let resolver = SimpleTypeResolver::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, module);
        let binding = crate::identity::BindingId(7);
        let left = BindingContract {
            ty: TypeId(1),
            origin: BindingContractOrigin::SourceAnnotation,
            source: Some(SourceRange { start: 1, end: 2 }),
        };
        let right = BindingContract {
            ty: TypeId(2),
            origin: BindingContractOrigin::SourceAnnotation,
            source: Some(SourceRange { start: 3, end: 4 }),
        };

        let status = ctx.publish_flow_join_failure(
            FlowInvariantFailure::DivergentBindingContract {
                binding,
                left: Some(left),
                right: Some(right),
            },
            SourceRange { start: 1, end: 4 },
        );

        let incident = ctx.analysis_incidents.values().next().expect("incident recorded");
        assert!(matches!(status, crate::checker::analysis::AnalysisStatus::InternalFailure(_)));
        assert!(ctx.flow.is_poisoned());
        assert!(matches!(incident.kind, InternalSemanticIncidentKind::FlowInvariantViolation));
        assert!(matches!(incident.details, InternalSemanticIncidentDetails::DivergentBindingContract { binding: id, .. } if id == binding));
        assert!(matches!(
            ctx.terminal_status,
            Some(crate::checker::analysis::AnalysisStatus::InternalFailure(_))
        ));
    }

    #[test]
    fn dispatch_target_preserves_callable_identity() {
        let module = ModuleId::universe_root();
        let mut store = TypeStore::new();
        let mut declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let owner = DeclarationId::new(module.clone(), "Owner".into());
        let owner_form = store.nominal_type(owner.clone());
        let owner_class_object = store.class_object_type(owner.clone());
        declarations.replace_authoritative(crate::declarations::DeclarationTypeInfo {
            declaration: owner.clone(),
            form: owner_form,
            class_object_type: Some(owner_class_object),
            kind: crate::types::id::KindId::TYPE,
            binding: crate::declarations::DeclarationTypeBinding::ordinary(),
            generic_binder_header: None,
            generic_signature: None,
            supertype_template: None,
        });
        let resolver = SimpleTypeResolver::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, module.clone());

        let selector = telos_common::selector::Selector::getter("value").unwrap();
        let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
        let int_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
        let int = ctx.nominal_type_of(&int_decl).expect("bootstrap Int form");
        let signature = CallableSignature::new(
            selector,
            Vec::new(),
            crate::types::evidence::TypeKnowledge::established(int, crate::types::evidence::EvidenceOrigin::CallableSignature),
        );
        let mut surface = crate::surface::DeclarationSurface::new(Some(owner.clone()));
        surface.add_callable(DispatchSide::Instance, signature);
        ctx.register_surface(owner.clone(), surface);

        let receiver = ctx.nominal_type_of(&owner).expect("owner declaration form");
        let selector = telos_common::selector::Selector::getter("value").unwrap();
        let result = ctx.resolve_dispatch_target(receiver, &selector, crate::dispatch::DispatchLookup::Normal);
        let ResolvedDispatchResult::Found(resolved) = result else {
            panic!("expected resolved target");
        };
        assert_eq!(resolved.callable, callable);
        assert_eq!(resolved.signature.return_type.ty(), Some(int));
    }

    #[derive(Default)]
    struct MockRouteTypeResolver {
        imported: std::collections::BTreeMap<(ModuleId, String, telos_common::selector::Selector), telos_modules::linker::SymbolicImportBinding>,
        routes: std::collections::BTreeMap<(ModuleId, telos_common::selector::Selector), telos_modules::interface::LinkedModuleRoute>,
        internal_surfaces: std::collections::BTreeMap<ModuleId, std::sync::Arc<crate::module_functions::ModuleBehaviorSurface>>,
        aliases: std::collections::BTreeMap<(ModuleId, String), ModuleId>,
    }

    impl TypeResolver for MockRouteTypeResolver {
        fn resolve_type_name(&self, _current_module: &ModuleId, _root: &str, _members: &[String]) -> Option<DeclarationId> {
            None
        }
        fn resolve_module_alias(&self, current_module: &ModuleId, alias: &str) -> Option<ModuleId> {
            self.aliases.get(&(current_module.clone(), alias.to_string())).cloned()
        }
        fn resolve_imported_capability(
            &self,
            current_module: &ModuleId,
            name: &str,
            selector: &telos_common::selector::Selector,
        ) -> Option<telos_modules::linker::SymbolicImportBinding> {
            self.imported.get(&(current_module.clone(), name.to_string(), selector.clone())).cloned()
        }
        fn resolve_module_route(
            &self,
            module: &ModuleId,
            selector: &telos_common::selector::Selector,
        ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
            self.routes
                .get(&(module.clone(), selector.clone()))
                .cloned()
                .map_or(ModuleRouteResolution::AvailableAbsent, ModuleRouteResolution::AvailablePresent)
        }
        fn resolve_internal_module_route(
            &self,
            module: &ModuleId,
            selector: &telos_common::selector::Selector,
        ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
            let Some(surface) = self.internal_surfaces.get(module) else {
                return ModuleRouteResolution::Unavailable;
            };
            surface
                .by_selector(selector)
                .cloned()
                .map_or(ModuleRouteResolution::AvailableAbsent, ModuleRouteResolution::AvailablePresent)
        }
    }

    #[test]
    fn tracking_resolver_records_imported_capability_and_route_dependencies() {
        let current_module = ModuleId::universe_root();
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        let provider = ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("math").unwrap()]),
        );
        let selector = telos_common::selector::Selector::method("sqrt", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let binding = telos_modules::linker::SymbolicImportBinding {
            id: telos_modules::identity::SourceImportBindingId {
                site: telos_modules::identity::ImportSiteId::new(current_module.clone(), telos_modules::identity::ImportSiteLocalId(0)),
                local: telos_modules::identity::ImportBindingLocalId(0),
            },
            local_name: "sqrt".into(),
            local_selector: selector.clone(),
            target: telos_modules::linker::SymbolicImportTarget::Function {
                provider: provider.clone(),
                selector: selector.clone(),
            },
            provider: provider.clone(),
            kind: telos_modules::ReferenceKind::SelectiveImport,
            range: SourceRange { start: 0, end: 10 },
        };
        let route = telos_modules::interface::LinkedModuleRoute {
            public_selector: selector.clone(),
            target: telos_modules::interface::LinkedModuleRouteTarget::Function {
                module: provider.clone(),
                selector: selector.clone(),
            },
            range: SourceRange { start: 0, end: 10 },
        };

        let mut mock = MockRouteTypeResolver::default();
        mock.imported
            .insert((current_module.clone(), "sqrt".to_string(), selector.clone()), binding.clone());
        mock.routes.insert((provider.clone(), selector.clone()), route.clone());

        let dependencies = Rc::new(RefCell::new(BTreeSet::new()));
        let tracking = TrackingTypeResolver::new(&mock, dependencies.clone());

        let resolved_cap = tracking.resolve_imported_capability(&current_module, "sqrt", &selector);
        assert_eq!(resolved_cap, Some(binding));
        assert!(dependencies.borrow().contains(&crate::checker::analysis::SemanticDependency::LinkedName(
            current_module.clone(),
            "sqrt".to_string()
        )));
        assert!(
            dependencies
                .borrow()
                .contains(&crate::checker::analysis::SemanticDependency::PublicExport(provider.clone(), selector.encode()))
        );

        let resolved_route = tracking.resolve_module_route(&provider, &selector);
        assert_eq!(resolved_route, ModuleRouteResolution::AvailablePresent(route));
        assert!(
            dependencies
                .borrow()
                .contains(&crate::checker::analysis::SemanticDependency::PublicExport(provider.clone(), selector.encode()))
        );
    }

    #[test]
    fn tracking_resolver_records_exact_missing_public_route_dependency() {
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        let provider = ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("math").unwrap()]),
        );
        let selector = telos_common::selector::Selector::method("unknown", []).unwrap();
        let mock = MockRouteTypeResolver::default();
        let dependencies = Rc::new(RefCell::new(BTreeSet::new()));
        let tracking = TrackingTypeResolver::new(&mock, dependencies.clone());

        let resolved_route = tracking.resolve_module_route(&provider, &selector);
        assert!(matches!(resolved_route, ModuleRouteResolution::AvailableAbsent));
        assert!(
            dependencies
                .borrow()
                .contains(&crate::checker::analysis::SemanticDependency::PublicExport(provider, selector.encode()))
        );
    }

    #[test]
    fn synthesize_method_call_resolves_exact_module_function_route() {
        let current_module = ModuleId::universe_root();
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        let provider = ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("math").unwrap()]),
        );
        let selector = telos_common::selector::Selector::method(
            "add",
            [
                telos_common::selector::SelectorSlot::Positional,
                telos_common::selector::SelectorSlot::Positional,
            ],
        )
        .unwrap();
        let route = telos_modules::interface::LinkedModuleRoute {
            public_selector: selector.clone(),
            target: telos_modules::interface::LinkedModuleRouteTarget::Function {
                module: provider.clone(),
                selector: selector.clone(),
            },
            range: SourceRange { start: 0, end: 10 },
        };

        let mut mock = MockRouteTypeResolver::default();
        mock.aliases.insert((current_module.clone(), "math".to_string()), provider.clone());
        mock.routes.insert((provider.clone(), selector.clone()), route);

        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &mock, &declarations, current_module.clone());

        let callable = CallableId::new(
            crate::identity::module_behavior_declaration(provider.clone()),
            selector.clone(),
            DispatchSide::Instance,
        );
        let int_decl = DeclarationId::new(current_module.clone(), "Int".into());
        let int_ty = ctx.store.nominal(int_decl);
        let param_fact = crate::declaration_type::DeclaredTypeFact::known(
            crate::types::parameter::TypeTerm::Canonical(int_ty),
            crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
        );
        let param0 = crate::signature::CallableParameterSemantic {
            id: crate::identity::CallableParameterId::new(callable.clone(), 0),
            local_name: "a".into(),
            external_label: None,
            rest: telos_ast::ast::RestMode::None,
            declared_type: param_fact.clone(),
            contract: crate::signature::ParameterContract::Fixed(param_fact.clone()),
            source: None,
        };
        let param1 = crate::signature::CallableParameterSemantic {
            id: crate::identity::CallableParameterId::new(callable.clone(), 1),
            local_name: "b".into(),
            external_label: None,
            rest: telos_ast::ast::RestMode::None,
            declared_type: param_fact.clone(),
            contract: crate::signature::ParameterContract::Fixed(param_fact),
            source: None,
        };
        let signature = crate::signature::CallableSemanticSignature {
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
            owner: callable.declaration_owner().clone(),
            side: callable.side,
            selector: callable.selector.clone(),
            callable: callable.clone(),
            generics: None,
            parameters: Box::new([param0, param1]),
            declared_return: crate::declaration_type::DeclaredTypeFact::known(
                crate::types::parameter::TypeTerm::Canonical(int_ty),
                crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
            ),
            return_validation: crate::signature::ReturnContractValidation::NotApplicable,
            inferred_return: None,
            source: None,
            implementation: telos_common::modifier::ImplementationKind::Telos,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
        };
        let mut signature_table = crate::signature::CallableSignatureTable::new();
        signature_table.insert(signature);
        ctx.callable_signatures = Some(&signature_table);

        let parsed = telos_ast::parse("math.add(1, 2)\n", 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let telos_ast::ast::Statement::Expr { expr, .. } = &parsed.program.statements[0] else {
            panic!()
        };
        let typed = crate::checker::expression::analyze_expression(&mut ctx, expr, &crate::checker::expected::ExpectedType::None);
        assert_eq!(typed.callable, Some(callable));
        assert_eq!(typed.knowledge.ty(), Some(int_ty));
        assert!(!ctx.diagnostics.iter().any(|d| d.severity == crate::diagnostic::DiagnosticSeverity::Error));
    }

    #[test]
    fn unsupported_call_publishes_bottom_intrinsic_and_stops_flow() {
        let current_module = ModuleId::universe_root();
        let resolver = MockRouteTypeResolver::default();
        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, current_module.clone());
        ctx.receiver_context = crate::checker::context::ReceiverContext::Module { module: current_module };
        let parsed = telos_ast::parse("unsupported()\n", 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let telos_ast::ast::Statement::Expr { expr, .. } = &parsed.program.statements[0] else {
            panic!()
        };
        let typed = crate::checker::expression::analyze_expression(&mut ctx, expr, &crate::checker::expected::ExpectedType::None);
        assert_eq!(typed.knowledge.ty(), Some(ctx.store.never()));
        assert_eq!(typed.bottom_intrinsic, Some(crate::bottom_intrinsic::BottomIntrinsic::Unsupported));
        assert!(typed.callable.is_none());
        assert!(!ctx.flow.is_reachable());
        assert_eq!(
            ctx.expressions.get(&typed.expression_id.unwrap()).unwrap().bottom_intrinsic,
            typed.bottom_intrinsic
        );
    }

    #[test]
    fn missing_module_method_records_exact_method_and_getter_routes() {
        let current_module = ModuleId::universe_root();
        let mut resolver = MockRouteTypeResolver::default();
        let empty_surface = crate::module_functions::ModuleBehaviorSurface::collect(current_module.clone(), &telos_ast::parse("", 0).program).table;
        resolver.internal_surfaces.insert(current_module.clone(), std::sync::Arc::new(empty_surface));
        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, current_module.clone());
        ctx.receiver_context = crate::checker::context::ReceiverContext::Module {
            module: current_module.clone(),
        };

        let parsed = telos_ast::parse("module.missing(1)\n", 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let telos_ast::ast::Statement::Expr { expr, .. } = &parsed.program.statements[0] else {
            panic!()
        };
        let _ = crate::checker::expression::analyze_expression(&mut ctx, expr, &crate::checker::expected::ExpectedType::None);

        let dependencies = ctx.semantic_dependencies_snapshot();
        let method_selector = telos_common::selector::Selector::method("missing", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let getter_selector = telos_common::selector::Selector::getter("missing").unwrap();
        assert!(dependencies.contains(&crate::checker::analysis::SemanticDependency::ModuleBehaviorRoute(
            current_module.clone(),
            method_selector,
        )));
        assert!(dependencies.contains(&crate::checker::analysis::SemanticDependency::ModuleBehaviorRoute(
            current_module.clone(),
            getter_selector,
        )));
        assert!(!dependencies.contains(&crate::checker::analysis::SemanticDependency::ModuleBehaviorCatalog(current_module)));
    }

    #[test]
    fn present_internal_surface_route_does_not_require_callable_signature() {
        let current_module = ModuleId::universe_root();
        let source = telos_ast::parse("fn present(_ value: Int) -> Int { value }\n", 0);
        assert!(source.errors.is_empty(), "parser errors: {:?}", source.errors);
        let surface = std::sync::Arc::new(crate::module_functions::ModuleBehaviorSurface::collect(current_module.clone(), &source.program).table);
        let selector = telos_common::selector::Selector::method("present", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let callable = surface
            .by_selector(&selector)
            .and_then(|route| route.callable())
            .cloned()
            .expect("internal callable route");
        let mut resolver = MockRouteTypeResolver::default();
        resolver.internal_surfaces.insert(current_module.clone(), surface);

        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, current_module.clone());
        ctx.receiver_context = crate::checker::context::ReceiverContext::Module {
            module: current_module.clone(),
        };
        assert!(
            ctx.resolve_callable_signature(&callable).is_none(),
            "the fixture deliberately has no callable signature table"
        );

        let parsed = telos_ast::parse("module.present(1)\n", 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let telos_ast::ast::Statement::Expr { expr, .. } = &parsed.program.statements[0] else {
            panic!()
        };
        let _ = crate::checker::expression::analyze_expression(&mut ctx, expr, &crate::checker::expected::ExpectedType::None);

        assert!(
            ctx.diagnostics.iter().all(|diagnostic| diagnostic.code != DiagnosticCode::ModuleExportMissing),
            "an available internal route with no callable signature is not a missing route: {:?}",
            ctx.diagnostics
        );
    }

    #[test]
    fn synthesize_method_call_emits_hint_when_only_getter_route_exists() {
        let current_module = ModuleId::universe_root();
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        let provider = ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("api").unwrap()]),
        );
        let getter_selector = telos_common::selector::Selector::getter("callback").unwrap();
        let route = telos_modules::interface::LinkedModuleRoute {
            public_selector: getter_selector.clone(),
            target: telos_modules::interface::LinkedModuleRouteTarget::Function {
                module: provider.clone(),
                selector: getter_selector.clone(),
            },
            range: SourceRange { start: 0, end: 10 },
        };

        let mut mock = MockRouteTypeResolver::default();
        mock.aliases.insert((current_module.clone(), "api".to_string()), provider.clone());
        mock.routes.insert((provider.clone(), getter_selector.clone()), route);

        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &mock, &declarations, current_module.clone());

        let parsed = telos_ast::parse("api.callback(1)\n", 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let telos_ast::ast::Statement::Expr { expr, .. } = &parsed.program.statements[0] else {
            panic!()
        };
        let _ = crate::checker::expression::analyze_expression(&mut ctx, expr, &crate::checker::expected::ExpectedType::None);
        assert!(ctx.diagnostics.iter().any(|d| d.code == DiagnosticCode::CallShapeMismatch));
    }

    #[test]
    fn synthesize_set_property_rejects_when_only_getter_route_exists() {
        let current_module = ModuleId::universe_root();
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        let provider = ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("settings").unwrap()]),
        );
        let getter_selector = telos_common::selector::Selector::getter("precision").unwrap();
        let route = telos_modules::interface::LinkedModuleRoute {
            public_selector: getter_selector.clone(),
            target: telos_modules::interface::LinkedModuleRouteTarget::Binding {
                symbol: telos_modules::linker::SymbolId {
                    module: provider.clone(),
                    name: "precision".into(),
                },
                semantics: telos_modules::interface::ModuleBindingSemantics::Runtime { mutable: false },
                access: telos_modules::interface::ModuleBindingAccess::Get,
            },
            range: SourceRange { start: 0, end: 10 },
        };

        let mut mock = MockRouteTypeResolver::default();
        mock.aliases.insert((current_module.clone(), "settings".to_string()), provider.clone());
        mock.routes.insert((provider.clone(), getter_selector), route);

        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &mock, &declarations, current_module.clone());

        let parsed = telos_ast::parse("settings.precision = 16\n", 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let telos_ast::ast::Statement::Expr { expr, .. } = &parsed.program.statements[0] else {
            panic!()
        };
        let _ = crate::checker::expression::analyze_expression(&mut ctx, expr, &crate::checker::expected::ExpectedType::None);
        assert!(ctx.diagnostics.iter().any(|d| d.code == DiagnosticCode::AssignmentToImmutable));
    }

    #[test]
    fn synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity() {
        let current_module = ModuleId::universe_root();
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        let provider = ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("codec").unwrap()]),
        );
        let canonical_parse_sel = telos_common::selector::Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let alias_decode_sel = telos_common::selector::Selector::method("decode", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let local_answer_sel = telos_common::selector::Selector::getter("answer").unwrap();

        let import_binding = telos_modules::linker::SymbolicImportBinding {
            id: telos_modules::identity::SourceImportBindingId {
                site: telos_modules::identity::ImportSiteId::new(current_module.clone(), telos_modules::identity::ImportSiteLocalId(0)),
                local: telos_modules::identity::ImportBindingLocalId(0),
            },
            local_name: "decode".into(),
            local_selector: alias_decode_sel.clone(),
            target: telos_modules::linker::SymbolicImportTarget::Function {
                provider: provider.clone(),
                selector: canonical_parse_sel.clone(),
            },
            provider: provider.clone(),
            kind: telos_modules::ReferenceKind::SelectiveImport,
            range: SourceRange { start: 0, end: 10 },
        };
        let route = telos_modules::interface::LinkedModuleRoute {
            public_selector: alias_decode_sel.clone(),
            target: telos_modules::interface::LinkedModuleRouteTarget::Function {
                module: provider.clone(),
                selector: canonical_parse_sel.clone(),
            },
            range: SourceRange { start: 0, end: 10 },
        };

        let mut mock = MockRouteTypeResolver::default();
        mock.aliases.insert((current_module.clone(), "codec".to_string()), provider.clone());
        mock.imported
            .insert((current_module.clone(), "decode".to_string(), alias_decode_sel.clone()), import_binding);
        mock.routes.insert((provider.clone(), alias_decode_sel), route);
        // `module.answer` resolves through the current module's internal behavior surface.
        let answer_source = telos_ast::parse("fn answer -> Int = 1\n", 0);
        assert!(answer_source.errors.is_empty(), "parser errors: {:?}", answer_source.errors);
        mock.internal_surfaces.insert(
            current_module.clone(),
            std::sync::Arc::new(crate::module_functions::ModuleBehaviorSurface::collect(current_module.clone(), &answer_source.program).table),
        );

        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &mock, &declarations, current_module.clone());
        ctx.receiver_context = crate::checker::context::ReceiverContext::Module {
            module: current_module.clone(),
        };

        let int_decl = DeclarationId::new(current_module.clone(), "Int".into());
        let int_ty = ctx.store.nominal(int_decl);
        let param_fact = crate::declaration_type::DeclaredTypeFact::known(
            crate::types::parameter::TypeTerm::Canonical(int_ty),
            crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
        );

        let parse_callable = CallableId::new(
            crate::identity::module_behavior_declaration(provider.clone()),
            canonical_parse_sel,
            DispatchSide::Instance,
        );
        let parse_param = crate::signature::CallableParameterSemantic {
            id: crate::identity::CallableParameterId::new(parse_callable.clone(), 0),
            local_name: "x".into(),
            external_label: None,
            rest: telos_ast::ast::RestMode::None,
            declared_type: param_fact.clone(),
            contract: crate::signature::ParameterContract::Fixed(param_fact.clone()),
            source: None,
        };
        let parse_sig = crate::signature::CallableSemanticSignature {
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
            owner: parse_callable.declaration_owner().clone(),
            side: parse_callable.side,
            selector: parse_callable.selector.clone(),
            callable: parse_callable.clone(),
            generics: None,
            parameters: Box::new([parse_param]),
            declared_return: param_fact.clone(),
            return_validation: crate::signature::ReturnContractValidation::NotApplicable,
            inferred_return: None,
            source: None,
            implementation: telos_common::modifier::ImplementationKind::Telos,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
        };

        let answer_callable = CallableId::new(
            crate::identity::module_behavior_declaration(current_module.clone()),
            local_answer_sel,
            DispatchSide::Instance,
        );
        let answer_sig = crate::signature::CallableSemanticSignature {
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
            owner: answer_callable.declaration_owner().clone(),
            side: answer_callable.side,
            selector: answer_callable.selector.clone(),
            callable: answer_callable.clone(),
            generics: None,
            parameters: Box::new([]),
            declared_return: param_fact,
            return_validation: crate::signature::ReturnContractValidation::NotApplicable,
            inferred_return: None,
            source: None,
            implementation: telos_common::modifier::ImplementationKind::Telos,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
        };

        let mut signature_table = crate::signature::CallableSignatureTable::new();
        signature_table.insert(parse_sig);
        signature_table.insert(answer_sig);
        ctx.callable_signatures = Some(&signature_table);

        // 1. Bare Getter in current module (`answer`) and `module.answer`
        let parsed_getter = telos_ast::parse("answer\n", 0);
        let telos_ast::ast::Statement::Expr { expr: expr_getter, .. } = &parsed_getter.program.statements[0] else {
            panic!()
        };
        let typed_getter = crate::checker::expression::analyze_expression(&mut ctx, expr_getter, &crate::checker::expected::ExpectedType::None);
        assert_eq!(typed_getter.callable, Some(answer_callable.clone()));
        assert_eq!(typed_getter.knowledge.ty(), Some(int_ty));

        let parsed_mod_getter = telos_ast::parse("module.answer\n", 0);
        let telos_ast::ast::Statement::Expr { expr: expr_mod_getter, .. } = &parsed_mod_getter.program.statements[0] else {
            panic!()
        };
        let typed_mod_getter = crate::checker::expression::analyze_expression(&mut ctx, expr_mod_getter, &crate::checker::expected::ExpectedType::None);
        assert_eq!(typed_mod_getter.callable, Some(answer_callable));

        // 2. Selective imported capability (`decode(1)`) and qualified (`codec.decode(1)`) preserve canonical `#parse(_)` CallableId
        let parsed_unqual = telos_ast::parse("decode(1)\n", 0);
        let telos_ast::ast::Statement::Expr { expr: expr_unqual, .. } = &parsed_unqual.program.statements[0] else {
            panic!()
        };
        let typed_unqual = crate::checker::expression::analyze_expression(&mut ctx, expr_unqual, &crate::checker::expected::ExpectedType::None);
        assert_eq!(typed_unqual.callable, Some(parse_callable.clone()));

        let parsed_qual = telos_ast::parse("codec.decode(1)\n", 0);
        let telos_ast::ast::Statement::Expr { expr: expr_qual, .. } = &parsed_qual.program.statements[0] else {
            panic!()
        };
        let typed_qual = crate::checker::expression::analyze_expression(&mut ctx, expr_qual, &crate::checker::expected::ExpectedType::None);
        assert_eq!(typed_qual.callable, Some(parse_callable));
        assert!(!ctx.diagnostics.iter().any(|d| d.severity == crate::diagnostic::DiagnosticSeverity::Error));
    }

    #[test]
    fn synthesize_setter_routes_and_selective_setter_only_import() {
        let current_module = ModuleId::universe_root();
        let mut alloc = telos_modules::identity::SyntheticProjectIdAllocator;
        let provider = ModuleId::synthetic(
            alloc.allocate(),
            telos_modules::identity::ModulePath::from_components(vec![telos_modules::identity::ModuleComponent::from_identifier("settings").unwrap()]),
        );
        let setter_sel = telos_common::selector::Selector::setter("precision").unwrap();
        let fn_setter_sel = telos_common::selector::Selector::setter("mode").unwrap();

        let setter_import = telos_modules::linker::SymbolicImportBinding {
            id: telos_modules::identity::SourceImportBindingId {
                site: telos_modules::identity::ImportSiteId::new(current_module.clone(), telos_modules::identity::ImportSiteLocalId(0)),
                local: telos_modules::identity::ImportBindingLocalId(0),
            },
            local_name: "precision".into(),
            local_selector: setter_sel.clone(),
            target: telos_modules::linker::SymbolicImportTarget::Binding {
                symbol: telos_modules::linker::SymbolId {
                    module: provider.clone(),
                    name: "precision".into(),
                },
                semantics: telos_modules::interface::ModuleBindingSemantics::Runtime { mutable: true },
                access: telos_modules::interface::ModuleBindingAccess::Set,
            },
            provider: provider.clone(),
            kind: telos_modules::ReferenceKind::SelectiveImport,
            range: SourceRange { start: 0, end: 10 },
        };

        let mut mock = MockRouteTypeResolver::default();
        mock.imported
            .insert((current_module.clone(), "precision".to_string(), setter_sel), setter_import);

        let mut store = TypeStore::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &mock, &declarations, current_module.clone());

        let int_decl = DeclarationId::new(current_module.clone(), "Int".into());
        let int_ty = ctx.store.nominal(int_decl);
        let param_fact = crate::declaration_type::DeclaredTypeFact::known(
            crate::types::parameter::TypeTerm::Canonical(int_ty),
            crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
        );
        let unit_ty = ctx.store.unit();
        let unit_fact = crate::declaration_type::DeclaredTypeFact::known(
            crate::types::parameter::TypeTerm::Canonical(unit_ty),
            crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
        );
        let mode_callable = CallableId::new(
            crate::identity::module_behavior_declaration(current_module.clone()),
            fn_setter_sel,
            DispatchSide::Instance,
        );
        let mode_param = crate::signature::CallableParameterSemantic {
            id: crate::identity::CallableParameterId::new(mode_callable.clone(), 0),
            local_name: "v".into(),
            external_label: None,
            rest: telos_ast::ast::RestMode::None,
            declared_type: param_fact.clone(),
            contract: crate::signature::ParameterContract::Fixed(param_fact),
            source: None,
        };
        let mode_sig = crate::signature::CallableSemanticSignature {
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
            owner: mode_callable.declaration_owner().clone(),
            side: mode_callable.side,
            selector: mode_callable.selector.clone(),
            callable: mode_callable.clone(),
            generics: None,
            parameters: Box::new([mode_param]),
            declared_return: unit_fact,
            return_validation: crate::signature::ReturnContractValidation::NotApplicable,
            inferred_return: None,
            source: None,
            implementation: telos_common::modifier::ImplementationKind::Telos,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
        };
        let mut signature_table = crate::signature::CallableSignatureTable::new();
        signature_table.insert(mode_sig);
        ctx.callable_signatures = Some(&signature_table);

        // Setter-only import `precision = 16` succeeds
        let parsed_set = telos_ast::parse("precision = 16\n", 0);
        let telos_ast::ast::Statement::Expr { expr: expr_set, .. } = &parsed_set.program.statements[0] else {
            panic!()
        };
        let _ = crate::checker::expression::analyze_expression(&mut ctx, expr_set, &crate::checker::expected::ExpectedType::None);
        assert!(!ctx.diagnostics.iter().any(|d| d.severity == crate::diagnostic::DiagnosticSeverity::Error));

        // Same-module authored setter function `mode = 1` resolves to `mode_callable`
        let parsed_fn_set = telos_ast::parse("mode = 1\n", 0);
        let telos_ast::ast::Statement::Expr { expr: expr_fn_set, .. } = &parsed_fn_set.program.statements[0] else {
            panic!()
        };
        let typed_fn_set = crate::checker::expression::analyze_expression(&mut ctx, expr_fn_set, &crate::checker::expected::ExpectedType::None);
        assert_eq!(typed_fn_set.callable, Some(mode_callable));
        assert!(!ctx.diagnostics.iter().any(|d| d.severity == crate::diagnostic::DiagnosticSeverity::Error));

        // Reading `precision` without Getter import fails
        let parsed_read = telos_ast::parse("precision\n", 0);
        let telos_ast::ast::Statement::Expr { expr: expr_read, .. } = &parsed_read.program.statements[0] else {
            panic!()
        };
        let typed_read = crate::checker::expression::analyze_expression(&mut ctx, expr_read, &crate::checker::expected::ExpectedType::None);
        assert!(matches!(
            typed_read.knowledge,
            crate::TypeKnowledge::Unknown(crate::UnknownReason::UnresolvedName(_))
        ));
    }
}
