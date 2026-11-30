//! Architectural draft: per-function collection optimization plan.
//!
//! This is intentionally a data-model draft, not fake bytecode lowering. It
//! mirrors `product_opt.rs`: semantic analysis supplies canonical BindingId and
//! invocation identity; a planner classifies safe candidates; codegen consumes
//! the resulting plan. Encoding of virtual List splice operands/proven reads is
//! deliberately left to the production compiler decision.

use std::collections::BTreeMap;

use telos_common::range::SourceRange;
use telos_semantic::identity::{BindingId, CallableId, DeclarationId};

/// Independent differential-testing seam for collection optimizations.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CollectionOptimizationMode {
    #[default]
    Enabled,
    Disabled,
}

/// Virtual contents of one compiler-owned short List temporary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VirtualListShape {
    Empty,
    /// One pushed value. `value_range` names the source expression compiled
    /// exactly once into the optimized splice path.
    One {
        value_range: SourceRange,
    },
}

/// Why a List-looking local must remain an ordinary heap List.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShortListRejection {
    OptimizationDisabled,
    NotCanonicalList,
    NotLocalBinding,
    Captured,
    Reassigned,
    UnknownUse,
    MultipleTerminalUses,
    TooManyPushes,
    PushInLoop,
    CrossesNestedBlock,
    ControlFlowDiverges,
    DynamicDispatch,
    ExplicitReservationOrResourceOperation,
}

/// Accepted short-List replacement candidate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VirtualListCandidate {
    pub binding: BindingId,
    pub declaration_range: SourceRange,
    /// Original canonical `List<T>()` send boundary.
    pub constructor_call: SourceRange,
    /// Original canonical rawPush boundary for the singleton shape.
    pub push_call: Option<SourceRange>,
    pub shape: VirtualListShape,
    /// Exact rawReplaceSlice send that consumes the virtual replacement.
    pub terminal_use: SourceRange,
}

/// Runtime representation requirement attached to a dispatch-erasing fast path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuardReceiverRequirement {
    /// The receiver is the canonical class object of this declaration.
    CanonicalClassObject(DeclarationId),
    /// The actual stack receiver must have this exact canonical runtime class,
    /// not merely inherit the expected method.
    ExactInstanceClass(DeclarationId),
    /// Receiver representation is already established by an earlier staged
    /// guard/materialization proof (for example a virtual canonical List).
    ProvenCanonicalRepresentation(DeclarationId),
}

/// One ordinary-send boundary erased by a compiler fast path.
///
/// Codegen/VM must resolve the current DispatchWorld exactly as the source send
/// would and take the fast path only when the selected binding is `expected`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchFastPathGuard {
    pub call_range: SourceRange,
    pub receiver: GuardReceiverRequirement,
    pub expected: CallableId,
    pub fallback: GuardFallback,
}

/// What codegen must reconstruct when an exact-binding guard fails.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuardFallback {
    /// Execute the original call normally; no virtual object exists yet.
    OrdinarySend,
    /// Materialize the currently virtual canonical List, then execute the
    /// original send in the current DispatchWorld.
    MaterializeVirtualListThenSend { binding: BindingId },
}

/// Stable logical-length authority used by a proven indexed access.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LengthAuthority {
    /// Receiver representation has immutable/fixed logical length.
    ImmutableReceiver,
    /// Mutable receiver whose length proof is valid only until an aliasing
    /// length mutation or unknown call.
    MutableReceiver { receiver: BindingId },
}

/// One compiler-certified canonical indexed read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProvenIndexSite {
    pub access_range: SourceRange,
    pub receiver: Option<BindingId>,
    pub normalized_index: BindingId,
    pub length_authority: LengthAuthority,
}

/// Semantic yield cardinality attached to an already-evaluated iteration source.
///
/// `SourceSize` is valid only when source length is immutable for the traversal
/// or a successful mutation aborts the traversal through fail-fast semantics.
/// Live mutable List/Buffer-style iteration must not use `ExactSourceSize`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CardinalityPlan {
    Unknown,
    ExactLiteral(u64),
    UpperBoundLiteral(u64),
    ExactSourceSize,
    UpperBoundSourceSize,
    /// Fixed-capacity live source such as Buffer: current initialized size may
    /// change, but successful yields cannot exceed the stable capacity.
    UpperBoundSourceCapacity,
}

/// Allocation-only reservation information.
///
/// Unlike `CardinalityPlan`, `CurrentSourceSizeHint` makes no claim about how
/// many elements the iterator will yield. It is suitable for live mutable List
/// or MutableBag source implementations whose size can change during traversal.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ReservationPlan {
    #[default]
    None,
    Semantic(CardinalityPlan),
    CurrentSourceSizeHint,
    SourceCapacityUpperBound,
}

impl CardinalityPlan {
    /// One-to-one map/inspect preserves yield count classification.
    pub const fn map_one_to_one(self) -> Self {
        self
    }

    /// Filter/filterMap cannot increase the number of yielded elements.
    pub const fn filtered(self) -> Self {
        match self {
            Self::ExactLiteral(n) => Self::UpperBoundLiteral(n),
            Self::ExactSourceSize => Self::UpperBoundSourceSize,
            other => other,
        }
    }

    /// Applies a statically-known `take(n)` bound.
    pub const fn take_literal(self, n: u64) -> Self {
        match self {
            Self::ExactLiteral(m) => Self::ExactLiteral(if m < n { m } else { n }),
            Self::UpperBoundLiteral(m) => Self::UpperBoundLiteral(if m < n { m } else { n }),
            Self::ExactSourceSize | Self::UpperBoundSourceSize | Self::UpperBoundSourceCapacity | Self::Unknown => Self::UpperBoundLiteral(n),
        }
    }

    /// Applies a statically-known `skip(n)` when the exact source size is a
    /// literal. Runtime source-size plans remain symbolic and are intentionally
    /// not duplicated here; codegen may form `max(size-n,0)` from the stored
    /// source local once a guarded iterator fast path exists.
    pub const fn skip_literal(self, n: u64) -> Self {
        match self {
            Self::ExactLiteral(m) => Self::ExactLiteral(m.saturating_sub(n)),
            Self::UpperBoundLiteral(m) => Self::UpperBoundLiteral(m.saturating_sub(n)),
            other => other,
        }
    }
}

/// Complete collection-optimization decision table for one compiled body.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CollectionFunctionPlan {
    /// Accepted virtual List candidates keyed by declaration range.
    pub virtual_lists: BTreeMap<SourceRange, VirtualListCandidate>,
    /// Rejections retained for diagnostics/perf attribution in debug builds.
    pub short_list_rejections: BTreeMap<SourceRange, ShortListRejection>,
    /// Exact-binding guards for ordinary Method sends erased by fast paths.
    pub dispatch_guards: BTreeMap<SourceRange, DispatchFastPathGuard>,
    /// Proven canonical indexed reads keyed by the exact access expression.
    pub proven_indexes: BTreeMap<SourceRange, ProvenIndexSite>,
    /// Guarded collection/iteration sites with semantic yield cardinality.
    pub cardinality: BTreeMap<SourceRange, CardinalityPlan>,
    /// Allocation-only hints kept separate so live iteration cannot be
    /// accidentally rewritten as snapshot-length iteration.
    pub reservation: BTreeMap<SourceRange, ReservationPlan>,
}

impl CollectionFunctionPlan {
    pub fn record_virtual_list(&mut self, candidate: VirtualListCandidate) {
        self.virtual_lists.insert(candidate.declaration_range, candidate);
    }

    pub fn reject_short_list(&mut self, range: SourceRange, reason: ShortListRejection) {
        self.short_list_rejections.insert(range, reason);
    }

    pub fn record_dispatch_guard(&mut self, guard: DispatchFastPathGuard) {
        self.dispatch_guards.insert(guard.call_range, guard);
    }

    pub fn record_proven_index(&mut self, site: ProvenIndexSite) {
        self.proven_indexes.insert(site.access_range, site);
    }
}

#[cfg(test)]
mod tests {
    use super::{CardinalityPlan, ReservationPlan};

    #[test]
    fn map_preserves_exact_count() {
        assert_eq!(CardinalityPlan::ExactLiteral(12).map_one_to_one(), CardinalityPlan::ExactLiteral(12));
    }

    #[test]
    fn filter_downgrades_exact_to_upper_bound() {
        assert_eq!(CardinalityPlan::ExactLiteral(12).filtered(), CardinalityPlan::UpperBoundLiteral(12));
        assert_eq!(CardinalityPlan::ExactSourceSize.filtered(), CardinalityPlan::UpperBoundSourceSize);
    }

    #[test]
    fn take_caps_literal_bounds() {
        assert_eq!(CardinalityPlan::ExactLiteral(100).take_literal(7), CardinalityPlan::ExactLiteral(7));
        assert_eq!(CardinalityPlan::Unknown.take_literal(7), CardinalityPlan::UpperBoundLiteral(7));
    }

    #[test]
    fn skip_only_folds_literal_sizes_in_this_data_model() {
        assert_eq!(CardinalityPlan::ExactLiteral(5).skip_literal(9), CardinalityPlan::ExactLiteral(0));
        assert_eq!(CardinalityPlan::ExactSourceSize.skip_literal(2), CardinalityPlan::ExactSourceSize);
    }

    #[test]
    fn live_source_size_hint_is_not_semantic_cardinality() {
        let semantic = CardinalityPlan::Unknown;
        let reservation = ReservationPlan::CurrentSourceSizeHint;
        assert_eq!(semantic, CardinalityPlan::Unknown);
        assert_ne!(reservation, ReservationPlan::Semantic(CardinalityPlan::ExactSourceSize));
    }

    #[test]
    fn buffer_capacity_is_a_bound_without_freezing_current_size() {
        assert_eq!(CardinalityPlan::UpperBoundSourceCapacity.filtered(), CardinalityPlan::UpperBoundSourceCapacity);
        assert_eq!(ReservationPlan::SourceCapacityUpperBound, ReservationPlan::SourceCapacityUpperBound);
    }
}
