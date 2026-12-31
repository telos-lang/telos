//! Explicit bounded relation outcomes, terminal states, and budgets.
//!
//! Architecture: `docs/spec/arch/semantic/foundations/relation-outcomes.md`.

use crate::diagnostic::DiagnosticCode;
use crate::identity::{DeclarationId, StableModuleKey};
use crate::types::evidence::UnknownReason;
use crate::types::id::TypeId;
use std::fmt;

/// Distinction of budget dimensions.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BudgetKind {
    Steps,
    RelationPairs,
    SccIterations,
    TypeDepth,
    DiagnosticNotes,
    /// Logical work performed by a static guest program.
    StaticFuel,
    /// Cumulative static allocations measured by semantic shape.
    StaticSemanticBytes,
    /// Nested static calls and applications.
    StaticCallDepth,
    ResidualNodes,
}

impl fmt::Display for BudgetKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Steps => write!(f, "steps"),
            Self::RelationPairs => write!(f, "relation_pairs"),
            Self::SccIterations => write!(f, "scc_iterations"),
            Self::TypeDepth => write!(f, "type_depth"),
            Self::DiagnosticNotes => write!(f, "diagnostic_notes"),
            Self::StaticFuel => write!(f, "static_fuel"),
            Self::StaticSemanticBytes => write!(f, "static_semantic_bytes"),
            Self::StaticCallDepth => write!(f, "static_call_depth"),
            Self::ResidualNodes => write!(f, "residual_nodes"),
        }
    }
}

/// A report indicating budget exhaustion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BudgetReport {
    pub kind: BudgetKind,
    pub limit: u64,
    pub used: u64,
}

impl BudgetReport {
    pub const fn new(kind: BudgetKind, limit: u64, used: u64) -> Self {
        Self { kind, limit, used }
    }

    pub const fn kind(&self) -> BudgetKind {
        self.kind
    }

    pub const fn limit(&self) -> u64 {
        self.limit
    }

    pub const fn used(&self) -> u64 {
        self.used
    }
}

/// Budget configuration for queries and relation checking.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QueryBudget {
    pub max_steps: u64,
    pub max_relation_pairs: u32,
    pub max_scc_iterations: u32,
    pub max_type_depth: u16,
    pub max_diagnostic_notes: u16,
    pub max_residual_nodes: u32,

    pub steps_taken: u64,
    pub pairs_checked: u32,
    pub scc_iterations_taken: u32,
    pub residual_nodes_created: u32,

    /// Monotonic activity serial for memo-scope purity checks.
    ///
    /// `u64::MAX` is reserved for saturation; use [`Self::activity_marker`]
    /// rather than reading this field when deciding whether a scope was pure.
    #[doc(hidden)]
    pub activity_epoch: u64,
}

/// Operational interruption of candidate discovery. A stopped traversal
/// has no completed inventory, even if some candidates were examined.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DiscoveryStop {
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}

/// Shared control for discovery scans. Compatibility callers can explicitly
/// opt out of metering; proof callers borrow their existing allowance.
pub(crate) struct DiscoveryControl<'a> {
    budget: Option<&'a mut QueryBudget>,
    cancellation: Option<&'a CancellationToken>,
}

impl<'a> DiscoveryControl<'a> {
    pub(crate) fn new(budget: &'a mut QueryBudget, cancellation: &'a CancellationToken) -> Self {
        Self {
            budget: Some(budget),
            cancellation: Some(cancellation),
        }
    }

    pub(crate) fn unbounded() -> Self {
        Self {
            budget: None,
            cancellation: None,
        }
    }

    /// Whether this traversal has explicit caller resource authority.
    pub(crate) fn is_metered(&self) -> bool {
        self.budget.is_some()
    }

    /// Borrow the existing allowance for a nested controlled semantic
    /// engine. Compatibility callers deliberately have no such authority.
    pub(crate) fn resources(&mut self) -> Option<(&mut QueryBudget, &CancellationToken)> {
        match (&mut self.budget, self.cancellation) {
            (Some(budget), Some(cancellation)) => Some((&mut **budget, cancellation)),
            _ => None,
        }
    }

    pub(crate) fn poll(&self) -> Result<(), DiscoveryStop> {
        if self.cancellation.is_some_and(CancellationToken::is_cancelled) {
            Err(DiscoveryStop::Cancelled)
        } else {
            Ok(())
        }
    }

    pub(crate) fn step(&mut self) -> Result<(), DiscoveryStop> {
        self.poll()?;
        if let Some(budget) = &mut self.budget {
            budget.charge_step().map_err(DiscoveryStop::BudgetExceeded)?;
        }
        Ok(())
    }

    pub(crate) fn enter(&mut self, depth: u64, peak: &mut u16) -> Result<(), DiscoveryStop> {
        self.poll()?;
        if let Some(budget) = &self.budget {
            if depth > u64::from(budget.max_type_depth) {
                return Err(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                    BudgetKind::TypeDepth,
                    budget.max_type_depth.into(),
                    depth,
                )));
            }
            *peak = (*peak).max(depth as u16);
        }
        self.step()
    }
}

/// Error returned when a cancellation token observes cancellation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CancellationError;

/// Canonical default step allowance for one semantic query or callable analysis.
///
/// Empirically calibrated across real Telos packages (`telos-semantic` max
/// 42,613 steps; `weave` 20,022; `corpus::iteration_protocols` 18,654; `cli` /
/// `toml` 13,126) to give >20x headroom on generic-heavy workloads while
/// keeping pathological queries bounded.
pub const DEFAULT_QUERY_MAX_STEPS: u64 = 1_000_000;
/// Canonical default relation-pair expansion cap for one subtype query.
pub const DEFAULT_QUERY_MAX_RELATION_PAIRS: u32 = 1_000;
/// Canonical default fixed-point iteration cap for one SCC / convergence round.
///
/// Real packages require up to ~254 SCC rounds (`telos-semantic`); 1,000 gives
/// ~4x headroom while bounding non-convergent fixed points.
pub const DEFAULT_QUERY_MAX_SCC_ITERATIONS: u32 = 1_000;
/// Canonical default structural recursion depth cap for types, proofs, and
/// projection normalization.
pub const DEFAULT_QUERY_MAX_TYPE_DEPTH: u16 = 128;
/// Canonical default cap on diagnostic explanation notes per relation failure.
pub const DEFAULT_QUERY_MAX_DIAGNOSTIC_NOTES: u16 = 32;
/// Canonical default cap on static residual nodes created per query.
pub const DEFAULT_QUERY_MAX_RESIDUAL_NODES: u32 = 10_000;

impl Default for QueryBudget {
    fn default() -> Self {
        Self::compiler_default()
    }
}

impl QueryBudget {
    /// Canonical default budget for ordinary compiler, package, and standalone
    /// semantic workspace analysis.
    pub const fn compiler_default() -> Self {
        Self::new(DEFAULT_QUERY_MAX_STEPS)
    }

    /// Canonical default budget for interactive editor / LSP workspace
    /// analysis. Interactive responsiveness is additionally governed by
    /// latest-wins [`CancellationToken`] polling.
    pub const fn interactive_default() -> Self {
        Self::compiler_default()
    }

    /// Canonical default budget for artifact validation and relocated-image
    /// verification over potentially untrusted inputs.
    pub const fn artifact_validation_default() -> Self {
        Self::new(DEFAULT_QUERY_MAX_STEPS)
    }

    pub const fn new(max_steps: u64) -> Self {
        Self {
            max_steps,
            max_relation_pairs: DEFAULT_QUERY_MAX_RELATION_PAIRS,
            max_scc_iterations: DEFAULT_QUERY_MAX_SCC_ITERATIONS,
            max_type_depth: DEFAULT_QUERY_MAX_TYPE_DEPTH,
            max_diagnostic_notes: DEFAULT_QUERY_MAX_DIAGNOSTIC_NOTES,
            max_residual_nodes: DEFAULT_QUERY_MAX_RESIDUAL_NODES,
            steps_taken: 0,
            pairs_checked: 0,
            scc_iterations_taken: 0,
            residual_nodes_created: 0,
            activity_epoch: 0,
        }
    }

    /// Returns a copy of this budget policy with its step cap replaced.
    pub const fn with_max_steps(mut self, max_steps: u64) -> Self {
        self.max_steps = max_steps;
        self
    }

    /// Returns the activity serial while it can still prove that no query
    /// budget action occurred between two snapshots.
    ///
    /// Once the serial saturates, this returns `None` permanently for the
    /// lifetime of this budget. Callers must treat `None` as impure.
    pub const fn activity_marker(&self) -> Option<u64> {
        if self.activity_epoch == u64::MAX { None } else { Some(self.activity_epoch) }
    }

    fn bump_activity(&mut self) {
        self.activity_epoch = self.activity_epoch.saturating_add(1);
    }

    pub fn charge_step(&mut self) -> Result<(), BudgetReport> {
        self.bump_activity();
        self.steps_taken += 1;
        if self.steps_taken > self.max_steps {
            Err(BudgetReport::new(BudgetKind::Steps, self.max_steps, self.steps_taken))
        } else {
            Ok(())
        }
    }

    /// Raises the step cap by `steps` for work whose extent is already known.
    ///
    /// Unrolling a finite static iteration costs a bounded number of steps per
    /// row. Granting that cost up front keeps the total finite (the extent is
    /// fixed by the iterated type) while stopping a large table from starving
    /// the checks that follow it of the shared step pool.
    pub fn grant_steps(&mut self, steps: u64) {
        self.bump_activity();
        self.max_steps = self.max_steps.saturating_add(steps);
    }

    /// Checked variant of [`Self::grant_steps`] that fails closed with a
    /// [`BudgetReport`] on `u64` overflow instead of saturating, leaving
    /// `self` unchanged on failure.
    pub fn checked_grant_steps(&mut self, steps: u64) -> Result<(), BudgetReport> {
        match self.max_steps.checked_add(steps) {
            Some(next) => {
                self.bump_activity();
                self.max_steps = next;
                Ok(())
            }
            None => Err(BudgetReport::new(BudgetKind::Steps, self.max_steps, self.steps_taken)),
        }
    }

    /// Starts a new relation query: forgets the pairs charged so far.
    ///
    /// The pair cap bounds the recursive expansion of one subtype query, not
    /// every relation a body ever asks. Without the reset, a body that unrolls
    /// a finite static iteration (one comparison per row pair) drew from a
    /// single pool of `max_relation_pairs`, so later comparisons lost their
    /// callable and degraded to dynamic. `max_steps` still bounds the total.
    pub fn begin_relation_query(&mut self) {
        self.bump_activity();
        self.pairs_checked = 0;
    }

    pub fn charge_pair(&mut self) -> Result<(), BudgetReport> {
        self.bump_activity();
        self.pairs_checked += 1;
        if self.pairs_checked > self.max_relation_pairs {
            Err(BudgetReport::new(
                BudgetKind::RelationPairs,
                self.max_relation_pairs as u64,
                self.pairs_checked as u64,
            ))
        } else {
            Ok(())
        }
    }

    /// Starts a new fixed-point round: forgets the iterations charged so far.
    ///
    /// The iteration cap bounds one fixed point, not a whole query. Without
    /// the reset, every constraint propagation in a body drew from one pool of
    /// `max_scc_iterations`, so a body with enough generic calls exhausted it
    /// and later calls silently lost their call specialization.
    pub fn begin_scc_round(&mut self) {
        self.bump_activity();
        self.scc_iterations_taken = 0;
    }

    /// Charges one shared fixed-point iteration used by inference and SCC queries.
    pub fn charge_scc_iteration(&mut self) -> Result<(), BudgetReport> {
        self.bump_activity();
        self.scc_iterations_taken += 1;
        if self.scc_iterations_taken > self.max_scc_iterations {
            Err(BudgetReport::new(
                BudgetKind::SccIterations,
                self.max_scc_iterations as u64,
                self.scc_iterations_taken as u64,
            ))
        } else {
            Ok(())
        }
    }

    /// Charges creation of one residual node.
    pub fn charge_residual_node(&mut self) -> Result<(), BudgetReport> {
        self.bump_activity();
        self.residual_nodes_created += 1;
        if self.residual_nodes_created > self.max_residual_nodes {
            Err(BudgetReport::new(
                BudgetKind::ResidualNodes,
                self.max_residual_nodes as u64,
                self.residual_nodes_created as u64,
            ))
        } else {
            Ok(())
        }
    }
}

/// Cooperative cancellation token.
#[derive(Clone, Debug, Default)]
pub struct CancellationToken {
    cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    epoch: Option<(std::sync::Arc<std::sync::atomic::AtomicU64>, u64)>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self {
            cancelled: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            epoch: None,
        }
    }

    /// Creates a token that is also cancelled when the shared editor epoch
    /// advances. This lets long semantic queries observe latest-wins changes
    /// at their existing cooperative safe points without coupling the
    /// semantic layer to LSP worker state.
    pub fn for_epoch(epoch: std::sync::Arc<std::sync::atomic::AtomicU64>, expected: u64) -> Self {
        Self {
            cancelled: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            epoch: Some((epoch, expected)),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Relaxed)
            || self
                .epoch
                .as_ref()
                .is_some_and(|(epoch, expected)| epoch.load(std::sync::atomic::Ordering::Acquire) != *expected)
    }

    pub fn check(&self) -> Result<(), CancellationError> {
        if self.is_cancelled() { Err(CancellationError) } else { Ok(()) }
    }
}

/// Reason why a relation or query is blocked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BlockReason {
    UnknownType(UnknownReason),
    UnresolvedDependency(StableModuleKey),
    InvalidAnnotation(DiagnosticCode),
    RecursiveFixpoint,
    InferenceDidNotConverge,
    OpaqueNative(Box<str>),
    ReflectionBoundary,
    /// A downstream semantic query cannot publish while this canonical owner
    /// product is unavailable. The exact owner lets the session report or
    /// schedule the missing prerequisite without reconstructing it locally.
    /// Keep the exceptional key indirect: this reason also inhabits every
    /// recursive expression status, including ordinary ready expressions.
    UnavailableSemanticOwner(Box<crate::db::key::QueryKey>),
    BudgetExceeded(BudgetReport),
    SuppressedDependency,
}

impl BlockReason {
    pub(crate) fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(match self {
            Self::UnknownType(reason) => Self::UnknownType(reason.clone_with_allocation_budget(allocations)?),
            Self::UnresolvedDependency(key) => {
                let project_str = allocations.string(key.project.source.0.to_str().unwrap_or(""))?;
                let comps = key.path.components();
                let mut components = allocations.vector::<telos_modules::ModuleComponent>(comps.len())?;
                for comp in comps {
                    let boxed_spelling = allocations.boxed_str(comp.as_str())?;
                    let comp = telos_modules::ModuleComponent::from_owned_identifier(boxed_spelling)
                        .map_err(|_| telos_type_meta::allocation::AllocationError::Failed)?;
                    components.push(comp);
                }
                let components = allocations.boxed_slice(components)?;
                Self::UnresolvedDependency(telos_modules::StableModuleKey::new(
                    telos_modules::StableProjectKey::from_path(std::path::PathBuf::from(project_str)),
                    telos_modules::ModulePath::from_components(components),
                ))
            }
            Self::InvalidAnnotation(code) => Self::InvalidAnnotation(*code),
            Self::RecursiveFixpoint => Self::RecursiveFixpoint,
            Self::InferenceDidNotConverge => Self::InferenceDidNotConverge,
            Self::OpaqueNative(message) => Self::OpaqueNative(allocations.boxed_str(message)?),
            Self::ReflectionBoundary => Self::ReflectionBoundary,
            Self::UnavailableSemanticOwner(owner) => Self::UnavailableSemanticOwner(Box::new(owner.clone_with_allocation_budget(allocations)?)),
            Self::BudgetExceeded(report) => Self::BudgetExceeded(report.clone()),
            Self::SuppressedDependency => Self::SuppressedDependency,
        })
    }

    /// Deterministically joins two reasons observed for one unresolved relation.
    ///
    /// Quantified relations (union members, generic arguments, callable
    /// parameters) keep evaluating past an unresolved branch, so several
    /// reasons can be observed for one judgment. The join is commutative and
    /// independent of observation order: the more severe reason wins, and
    /// equal-rank reasons are ordered by their canonical debug spelling so
    /// published analysis state never depends on member enumeration order.
    pub(crate) fn join(self, other: Self) -> Self {
        if let (Self::UnknownType(left), Self::UnknownType(right)) = (&self, &other) {
            return Self::UnknownType(crate::types::evidence::join_unknown_reason(left.clone(), right.clone()));
        }
        let (left_rank, right_rank) = (self.rank(), other.rank());
        if left_rank != right_rank {
            return if left_rank > right_rank { self } else { other };
        }
        if format!("{self:?}") >= format!("{other:?}") { self } else { other }
    }

    /// Severity rank used by [`BlockReason::join`]; higher ranks dominate.
    ///
    /// The match is exhaustive on purpose: a new reason must choose its rank.
    fn rank(&self) -> u8 {
        match self {
            Self::BudgetExceeded(_) => 100,
            Self::UnavailableSemanticOwner(_) => 90,
            Self::UnresolvedDependency(_) => 85,
            Self::InferenceDidNotConverge => 80,
            Self::RecursiveFixpoint => 70,
            Self::UnknownType(_) => 60,
            Self::InvalidAnnotation(_) => 50,
            Self::OpaqueNative(_) => 40,
            Self::ReflectionBoundary => 30,
            Self::SuppressedDependency => 10,
        }
    }
}

/// Evidence supporting a proven relation judgment; notes, not a complete
/// independently checkable proof term.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RelationEvidence {
    pub notes: Vec<String>,
}

/// Cause refuting a relation judgment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RelationFailure {
    TypeMismatch { actual: TypeId, expected: TypeId },
    IncompatibleNominal { actual: DeclarationId, expected: DeclarationId },
    UnionMemberMismatch { actual: TypeId, expected: TypeId },
    CycleDetected { sub: TypeId, sup: TypeId },
    DepthExceeded,
    Custom(String),
}

impl RelationFailure {
    /// Whether this failure establishes a negative subtype judgment.
    pub fn is_definitive_mismatch(&self) -> bool {
        matches!(
            self,
            Self::TypeMismatch { .. } | Self::IncompatibleNominal { .. } | Self::UnionMemberMismatch { .. }
        )
    }

    /// Legacy failure payloads can describe an unresolved computation rather
    /// than a negative judgment. Preserve that distinction at proof boundaries.
    pub fn unresolved_reason(&self) -> Option<BlockReason> {
        match self {
            Self::TypeMismatch { .. } | Self::IncompatibleNominal { .. } | Self::UnionMemberMismatch { .. } => None,
            Self::CycleDetected { .. } | Self::DepthExceeded => Some(BlockReason::RecursiveFixpoint),
            Self::Custom(message) => Some(BlockReason::OpaqueNative(message.clone().into_boxed_str())),
        }
    }
}

/// Obligation attached to a dynamic boundary outcome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DynamicBoundaryObligation {
    pub reason: String,
}

/// Explicit bounded relation outcome. Refuted includes legacy nondefinitive
/// failure payloads; variant tests alone do not prove a definitive negative.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RelationOutcome<T = ()> {
    Proven { value: T, evidence: RelationEvidence },
    Refuted(RelationFailure),
    DynamicBoundary(DynamicBoundaryObligation),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}

impl<T> RelationOutcome<T> {
    pub fn is_proven(&self) -> bool {
        matches!(self, Self::Proven { .. })
    }

    /// Tests the raw variant, including legacy nondefinitive failures.
    pub fn is_refuted(&self) -> bool {
        matches!(self, Self::Refuted(_))
    }

    /// Tests whether the relation actually establishes a negative judgment.
    pub fn is_definitively_refuted(&self) -> bool {
        matches!(self, Self::Refuted(failure) if failure.is_definitive_mismatch())
    }

    /// Projects legacy unresolved refutations to blocked outcomes before
    /// semantic consumers interpret a negative judgment. Raw explanation
    /// payloads and their portable encodings are unchanged.
    pub fn normalize_refutation(self) -> Self {
        match self {
            Self::Refuted(failure) => match failure.unresolved_reason() {
                Some(reason) => Self::Blocked(reason),
                None => Self::Refuted(failure),
            },
            other => other,
        }
    }

    pub fn is_dynamic_boundary(&self) -> bool {
        matches!(self, Self::DynamicBoundary(_))
    }

    pub fn is_blocked(&self) -> bool {
        matches!(self, Self::Blocked(_))
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled)
    }

    pub fn is_budget_exceeded(&self) -> bool {
        matches!(self, Self::BudgetExceeded(_))
    }

    pub fn is_internal_failure(&self) -> bool {
        matches!(self, Self::InternalFailure(_))
    }

    pub fn proven(value: T) -> Self {
        Self::Proven {
            value,
            evidence: RelationEvidence::default(),
        }
    }
}

#[cfg(test)]
mod scc_round_tests {
    use super::*;

    /// The iteration cap bounds one fixed point; a new round starts from zero.
    #[test]
    fn a_new_scc_round_restores_the_iteration_allowance() {
        let mut budget = QueryBudget::default();
        for _ in 0..budget.max_scc_iterations {
            budget.charge_scc_iteration().expect("within one round");
        }
        assert!(budget.charge_scc_iteration().is_err(), "one round is capped");
        budget.begin_scc_round();
        assert!(budget.charge_scc_iteration().is_ok(), "the next round starts fresh");
    }
}

#[cfg(test)]
mod budget_activity_tests {
    use super::*;

    #[test]
    fn each_query_budget_charge_and_scc_reset_advances_activity() {
        let mut budget = QueryBudget::default();
        assert_eq!(budget.activity_marker(), Some(0));

        budget.charge_step().unwrap();
        assert_eq!(budget.activity_marker(), Some(1));
        budget.charge_pair().unwrap();
        assert_eq!(budget.activity_marker(), Some(2));
        budget.charge_scc_iteration().unwrap();
        assert_eq!(budget.activity_marker(), Some(3));
        budget.begin_scc_round();
        assert_eq!(budget.activity_marker(), Some(4));
        budget.charge_residual_node().unwrap();
        assert_eq!(budget.activity_marker(), Some(5));
    }

    #[test]
    fn saturated_activity_never_proves_a_scope_pure() {
        let mut budget = QueryBudget {
            activity_epoch: u64::MAX - 1,
            ..QueryBudget::default()
        };
        assert_eq!(budget.activity_marker(), Some(u64::MAX - 1));

        budget.begin_scc_round();
        assert_eq!(budget.activity_marker(), None);
        budget.charge_step().unwrap();
        assert_eq!(budget.activity_marker(), None);
    }

    #[test]
    fn canonical_query_budget_profiles_share_verified_defaults() {
        let default = QueryBudget::default();
        assert_eq!(default, QueryBudget::compiler_default());
        assert_eq!(default, QueryBudget::interactive_default());
        assert_eq!(default, QueryBudget::artifact_validation_default());
        assert_eq!(default.max_steps, DEFAULT_QUERY_MAX_STEPS);
        assert_eq!(default.max_steps, 1_000_000);
        assert_eq!(default.max_relation_pairs, DEFAULT_QUERY_MAX_RELATION_PAIRS);
        assert_eq!(default.max_scc_iterations, DEFAULT_QUERY_MAX_SCC_ITERATIONS);
        assert_eq!(default.max_scc_iterations, 1_000);
        assert_eq!(default.max_type_depth, DEFAULT_QUERY_MAX_TYPE_DEPTH);
        assert_eq!(default.max_diagnostic_notes, DEFAULT_QUERY_MAX_DIAGNOSTIC_NOTES);
        assert_eq!(default.max_residual_nodes, DEFAULT_QUERY_MAX_RESIDUAL_NODES);

        let custom = QueryBudget::compiler_default().with_max_steps(42);
        assert_eq!(custom.max_steps, 42);
        assert_eq!(custom.max_scc_iterations, DEFAULT_QUERY_MAX_SCC_ITERATIONS);
        assert_eq!(custom.max_relation_pairs, DEFAULT_QUERY_MAX_RELATION_PAIRS);
        assert_eq!(QueryBudget::new(42), custom);
    }
}
