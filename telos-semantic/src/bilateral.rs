//! Semantic plans and operator registry for bilateral binary dispatch.
//!
//! The checker is the single semantic authority for how a binary operator
//! site may execute: which selector each orientation sends, which orientation
//! is preferred, how a reflected result is transformed, and what is known about
//! entry, result, and private candidate decline. Lowering consumes the
//! published [`BilateralDispatchPlan`] instead of rediscovering these rules.
//!
//! An orientation is [`OrientationPlan::Refuted`] only with proof: the operator
//! registry defines no such orientation, or the receiver is a closed nominal
//! (`data` or `enum`, which cannot be subclassed) and lookup found no route. A
//! route that is merely not found on an open hierarchy, `Dynamic`, or an
//! unresolved bound stays [`OrientationPlan::Residual`], because a subclass or run
//! time value can still supply it. Every plan carries [`PlanValidity`], the
//! semantic dependencies read while it was built (P3 D4); a stale proof must be
//! invalidated, never reused.

use crate::checker::analysis::SemanticDependency;
use crate::identity::{CallableId, DeclarationId};
use crate::types::id::TypeId;
use std::sync::Arc;
use telos_ast::ast::BinaryOp;
use telos_common::selector::{Selector, SelectorSlot};

/// Which orientation is preferred when both candidates can be entered.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CandidatePreference {
    /// Try the direct receiver orientation first.
    DirectFirst,
    /// Try the reflected receiver orientation first.
    ReflectedFirst,
}

/// Result transformation applied after a candidate returns.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BilateralResultTransform {
    /// Preserve the candidate result. Every reflected form is author-defined
    /// (`op(from:)`) and answers for the whole site, so none reverses its result.
    Identity,
}

/// How the reflected argument is passed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ReflectedSlotSpec {
    /// A single positional slot: `name(_)`.
    Positional,
    /// A single labeled slot: `name(label:)`.
    Labeled(&'static str),
}

/// Registry entry describing the reflected orientation of a binary operator.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ReflectedOrientationSpec {
    /// Selector name sent to the right operand.
    pub name: &'static str,
    /// Argument slot shape of the reflected selector.
    pub slot: ReflectedSlotSpec,
    /// Transform applied to the reflected candidate's result.
    pub transform: BilateralResultTransform,
}

/// Canonical semantic facts for one binary operator.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BinaryOperatorSpec {
    /// Operator spelling, also the direct selector name.
    pub name: &'static str,
    /// Reflected orientation, absent when the operator has none.
    pub reflected: Option<ReflectedOrientationSpec>,
}

const fn reflected_from(name: &'static str) -> Option<ReflectedOrientationSpec> {
    Some(ReflectedOrientationSpec {
        name,
        slot: ReflectedSlotSpec::Labeled("from"),
        transform: BilateralResultTransform::Identity,
    })
}

/// Returns the canonical registry entry for `op`.
///
/// Comparison follows the decided `<=>` rule: direct `<=>(_)` and reflected
/// `<=>(from:)`, with no `compare(_)` alias. `==`, `<`, `<=`, `>` and `>=` have no
/// reflected form here. The compiler's historical comparison-specific reflected
/// spellings (`<` reflected as `>`, `compare(_)` for both orientations) are removed
/// when lowering moves onto this registry (P3 WP8).
pub fn binary_operator_spec(op: &BinaryOp) -> BinaryOperatorSpec {
    let (name, reflected) = match op {
        BinaryOp::Add => ("+", reflected_from("+")),
        BinaryOp::Subtract => ("-", reflected_from("-")),
        BinaryOp::Multiply => ("*", reflected_from("*")),
        BinaryOp::Divide => ("/", reflected_from("/")),
        BinaryOp::IntegerDivide => ("~/", reflected_from("~/")),
        BinaryOp::Modulo => ("%", reflected_from("%")),
        BinaryOp::Power => ("**", reflected_from("**")),
        BinaryOp::ShiftLeft => ("<<", reflected_from("<<")),
        BinaryOp::ShiftRight => (">>", reflected_from(">>")),
        BinaryOp::BitAnd => ("&", reflected_from("&")),
        BinaryOp::BitOr => ("|", reflected_from("|")),
        BinaryOp::BitXor => ("^", reflected_from("^")),
        BinaryOp::Compare => ("<=>", reflected_from("<=>")),
        BinaryOp::Equal => ("==", None),
        BinaryOp::Same => ("===", None),
        BinaryOp::NotEqual => ("!=", None),
        BinaryOp::LessThan => ("<", None),
        BinaryOp::LessThanOrEqual => ("<=", None),
        BinaryOp::GreaterThan => (">", None),
        BinaryOp::GreaterThanOrEqual => (">=", None),
        BinaryOp::And => ("and", None),
        BinaryOp::Or => ("or", None),
    };
    BinaryOperatorSpec { name, reflected }
}

impl BinaryOperatorSpec {
    /// Direct selector `name(_)`, sent to the left operand.
    pub fn direct_selector(&self) -> Option<Selector> {
        Selector::method(self.name, vec![SelectorSlot::Positional]).ok()
    }

    /// Reflected selector, sent to the right operand, when the operator has one.
    pub fn reflected_selector(&self) -> Option<Selector> {
        let reflected = self.reflected?;
        let slot = match reflected.slot {
            ReflectedSlotSpec::Positional => SelectorSlot::Positional,
            ReflectedSlotSpec::Labeled(label) => SelectorSlot::Label(label.to_string()),
        };
        Selector::method(reflected.name, vec![slot]).ok()
    }

    /// Label attached to the reflected argument, if any.
    pub fn reflected_argument_label(&self) -> Option<&'static str> {
        match self.reflected?.slot {
            ReflectedSlotSpec::Positional => None,
            ReflectedSlotSpec::Labeled(label) => Some(label),
        }
    }

    /// Whether the operator is a bilateral send (has a reflected orientation).
    pub fn is_bilateral(&self) -> bool {
        self.reflected.is_some()
    }
}

/// Why an orientation is proven impossible.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RefutationEvidence {
    /// The operator registry defines no such orientation.
    NoOrientationInRegistry,
    /// The receiver is a closed nominal (`data` or `enum`: no subclass can add a
    /// route) and dispatch lookup on it found no applicable route.
    ClosedReceiverMiss {
        /// The closed declaration that was searched.
        receiver: DeclarationId,
    },
}

/// Why runtime information is still required for an orientation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ResidualReason {
    /// The receiver type is `Dynamic`.
    DynamicReceiver,
    /// The receiver type is not yet known.
    UnknownReceiver,
    /// No static route was found, but a subclass or runtime value may supply one.
    NoStaticRoute,
    /// Several static routes match; runtime selection is required.
    AmbiguousStaticRoute,
    /// A trait candidate did not produce an executable selection.
    TraitTerminal,
}

/// How a candidate implementation is identified.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CandidateBinding {
    /// The implementation is exactly this declaration: the receiver is closed or
    /// the member is final, so no override can intervene.
    Exact(CallableId),
    /// The statically selected declaration is only the dispatch root. Runtime
    /// selects the receiver class's override through normal virtual lookup.
    Virtual {
        /// Declaration found by static lookup on the receiver's static type.
        declared: CallableId,
    },
}

impl CandidateBinding {
    /// Declaration statically selected for the candidate, exact or virtual root.
    pub fn callable(&self) -> &CallableId {
        match self {
            Self::Exact(callable) | Self::Virtual { declared: callable } => callable,
        }
    }
}

/// What is known about candidate entry (argument admission).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum EntryEvidence {
    /// The operand is proven admitted by the candidate's parameter contract.
    Proven,
    /// Admission is checked at run time; failure declines the orientation.
    RuntimeGuard,
}

/// What is known about the candidate's result relative to the site's checked type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ResultEvidence {
    /// The candidate's result is statically proven to satisfy the site type.
    StaticallyProven(TypeId),
    /// The result must be checked against the site's expected type at run time
    /// (`OP-REFLECTED-CHECKED`). `expected` is absent when the site type is unknown.
    RuntimeChecked {
        /// Site result type the candidate result is checked against.
        expected: Option<TypeId>,
    },
}

/// What is known about private candidate decline.
///
/// Unknown behavior is [`DeclineEvidence::MayDecline`]. Absence of a syntactic
/// `unsupported()` is not a proof of [`DeclineEvidence::ProvenNever`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DeclineEvidence {
    /// The candidate provably cannot decline privately.
    ProvenNever,
    /// The candidate may decline at entry or in its body.
    MayDecline,
}

/// Semantic state of one direct/reflected orientation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum OrientationPlan {
    /// The orientation is impossible for the analyzed operands.
    Refuted {
        /// Why the orientation cannot be entered.
        proof: RefutationEvidence,
    },
    /// A candidate is statically known; runtime entry and override selection may remain.
    Admitted {
        /// Selector sent for this orientation.
        selector: Selector,
        /// The statically selected declaration.
        binding: CandidateBinding,
        /// Argument admission evidence.
        entry: EntryEvidence,
        /// Result contract evidence.
        result: ResultEvidence,
        /// Private decline evidence.
        decline: DeclineEvidence,
    },
    /// Runtime information is required to determine the candidate.
    Residual {
        /// Selector sent for this orientation.
        selector: Selector,
        /// Why a static candidate is not available.
        reason: ResidualReason,
        /// Result contract evidence.
        result: ResultEvidence,
        /// Private decline evidence.
        decline: DeclineEvidence,
    },
}

impl OrientationPlan {
    /// Whether lowering must still be able to execute this orientation.
    pub fn is_executable(&self) -> bool {
        !matches!(self, Self::Refuted { .. })
    }

    /// Whether the orientation may decline privately.
    pub fn may_decline(&self) -> bool {
        match self {
            Self::Refuted { .. } => false,
            Self::Admitted { decline, .. } | Self::Residual { decline, .. } => *decline == DeclineEvidence::MayDecline,
        }
    }
}

/// Semantic dependencies that justified a plan's admission, refutation, order and
/// result facts. Any change to one of them invalidates the plan (P3 D4).
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct PlanValidity {
    /// Dependencies read while the plan was built, sorted and deduplicated.
    pub dependencies: Arc<[SemanticDependency]>,
}

impl PlanValidity {
    /// Builds validity from a captured dependency set.
    pub fn from_dependencies(dependencies: impl IntoIterator<Item = SemanticDependency>) -> Self {
        let mut dependencies = dependencies.into_iter().collect::<Vec<_>>();
        dependencies.sort();
        dependencies.dedup();
        Self {
            dependencies: dependencies.into(),
        }
    }
}

/// Complete semantic contract for a binary operator site.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BilateralDispatchPlan {
    /// Operator spelling used to identify the operation family.
    pub operator: &'static str,
    /// Left operand type when known.
    pub left_type: Option<TypeId>,
    /// Right operand type when known.
    pub right_type: Option<TypeId>,
    /// Checked static result type of the whole site, when known.
    pub result_type: Option<TypeId>,
    /// Direct orientation (left receiver, right argument).
    pub direct: OrientationPlan,
    /// Reflected orientation (right receiver, left argument).
    pub reflected: OrientationPlan,
    /// Orientation tried first.
    pub preference: CandidatePreference,
    /// Result transform for the reflected candidate.
    pub reflected_transform: BilateralResultTransform,
    /// Compiler-established call boundary for the direct orientation, when executable.
    pub direct_boundary: Option<crate::caller_contract::CallBoundaryAnalysis>,
    /// Compiler-established call boundary for the reflected orientation, when executable.
    pub reflected_boundary: Option<crate::caller_contract::CallBoundaryAnalysis>,
    /// Dependencies whose change invalidates this plan.
    pub validity: PlanValidity,
}

impl BilateralDispatchPlan {
    /// Whether either executable orientation may decline privately.
    pub fn may_decline(&self) -> bool {
        self.direct.may_decline() || self.reflected.may_decline()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_distinguishes_bilateral_and_unilateral_operators() {
        assert!(binary_operator_spec(&BinaryOp::Add).is_bilateral());
        assert!(binary_operator_spec(&BinaryOp::Compare).is_bilateral());
        assert!(!binary_operator_spec(&BinaryOp::Equal).is_bilateral());
        assert!(!binary_operator_spec(&BinaryOp::And).is_bilateral());
    }

    #[test]
    fn reflected_selector_is_labeled_from_for_arithmetic_and_comparison() {
        let add = binary_operator_spec(&BinaryOp::Add);
        assert_eq!(
            add.reflected_selector(),
            Selector::method("+", vec![SelectorSlot::Label("from".to_string())]).ok()
        );
        assert_eq!(add.reflected_argument_label(), Some("from"));
        let compare = binary_operator_spec(&BinaryOp::Compare);
        assert_eq!(compare.direct_selector(), Selector::method("<=>", vec![SelectorSlot::Positional]).ok());
        assert_eq!(
            compare.reflected_selector(),
            Selector::method("<=>", vec![SelectorSlot::Label("from".to_string())]).ok()
        );
        assert_eq!(compare.reflected.unwrap().transform, BilateralResultTransform::Identity);
    }
}
