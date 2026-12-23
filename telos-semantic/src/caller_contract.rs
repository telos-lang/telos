//! Caller-side send contracts for sends the checker could not bind statically.
//!
//! `docs/buildwork/ratified/typed-dispatch.md` ("The send site") requires every
//! send that can reach the Dynamic boundary to record what its *caller* knows:
//! the argument pack type `A`, the expected result type `R`, and any route type
//! arguments `G` already fixed by static typing. A terminal miss reifies that
//! contract as a `Message<Selector, A, R>` (MSG-CALLER-TYPED), so the contract is the
//! exact instantiated message type rather than a parallel encoding of it.
//!
//! The checker is the only authority for these facts. Lowering projects the
//! published [`CallerSendContract`] and never re-derives `A` or `R` from
//! runtime values.

use crate::identity::{CallableId, DeclarationId, ExpressionId};
use crate::types::id::TypeId;

/// Source name of the canonical message declaration in `universe.message`.
const MESSAGE_DECLARATION_NAME: &str = "Message";

/// Returns the canonical `universe.message::Message` declaration identity.
///
/// `Message<Selector, A, R>` is a source-owned `data` declaration, not a Universe class
/// slot, so it has no `UniverseKey`.
pub fn message_declaration() -> DeclarationId {
    DeclarationId::new(crate::core_surface::identity::universe_module(&["message"]), MESSAGE_DECLARATION_NAME.into())
}

/// One caller argument in pack slot order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CallerArgumentSlot {
    /// Static label of a labeled slot; `None` for a positional slot.
    pub label: Option<Box<str>>,
    /// Caller-static type. `None` records a `Dynamic` or otherwise unknown
    /// argument, which contributes `Any` to `A`.
    pub ty: Option<TypeId>,
}

/// Caller argument facts staged while an unbound application is analyzed.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct CallerArgumentSlots {
    slots: Vec<CallerArgumentSlot>,
    /// Set when an expansion or computed label makes the pack shape dynamic.
    /// Such a site has no static `A`.
    dynamic_shape: bool,
}

impl CallerArgumentSlots {
    /// Records one statically shaped argument.
    pub fn push(&mut self, label: Option<&str>, ty: Option<TypeId>) {
        self.slots.push(CallerArgumentSlot {
            label: label.map(Box::from),
            ty,
        });
    }

    /// Records an argument whose slot identity is known only at runtime.
    pub fn mark_dynamic_shape(&mut self) {
        self.dynamic_shape = true;
    }

    /// Statically shaped slots, or `None` when the pack shape is dynamic.
    pub fn static_slots(&self) -> Option<&[CallerArgumentSlot]> {
        (!self.dynamic_shape).then_some(self.slots.as_slice())
    }
}

/// One actual scalar contribution in source evaluation order. Its type is
/// the checked producer's type, never the corresponding formal parameter.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ActualScalarArgument {
    pub producer: ExpressionId,
    pub label: Option<Box<str>>,
    /// None is explicitly unavailable authority, distinct from checked Any.
    pub ty: Option<TypeId>,
}

/// Checked semantic candidate for a directly resolved scalar rest call.
/// Relocation does not confer executable authority.
/// A solved module rest lane additionally requires specialization agreement.
/// Dynamic labels, expansions and replayed applications are excluded.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActualScalarArguments {
    pub target: CallableId,
    pub contributions: Box<[ActualScalarArgument]>,
}

impl ActualScalarArguments {
    /// Match each actual against the single solved lane, including label order.
    /// A bound on the formal element cannot establish these component types.
    pub fn matches_module_lane(
        &self,
        store: &crate::types::store::TypeStore,
        signature: &crate::signature::CallableSemanticSignature,
        specialization: Option<&crate::checker::analysis::CallSpecialization>,
    ) -> bool {
        use crate::signature::{ParameterContract, RestValueContract};
        use crate::types::store::TypeData;
        use telos_ast::ast::RestMode;

        if !self.target.is_module_function() || signature.generics.is_none() {
            return true;
        }
        let Some(spec) = specialization else { return false };
        let Some(header) = &signature.generics else { return false };
        let [formal] = signature.parameters.as_ref() else { return false };
        let ParameterContract::Rest {
            mode,
            contract: RestValueContract::Lane(lane),
        } = &formal.contract
        else {
            return false;
        };
        let [(parameter, argument)] = spec.bindings.as_ref() else { return false };
        let Some(pack) = argument.as_type_id() else { return false };
        if spec.callable != self.target
            || signature.callable != self.target
            || header.parameters.as_ref() != [*parameter]
            || !header.constraints.is_empty()
            || !spec.conformances.is_empty()
            || !matches!(store.get(*lane), TypeData::Parameter(p) if p == parameter)
        {
            return false;
        }
        let (pos, lab) = match (mode, store.get(pack)) {
            (RestMode::Positional, TypeData::TypePack(pos)) => (pos.as_ref(), &[][..]),
            (RestMode::Labeled, TypeData::LabeledTypePack(lab)) => (&[][..], lab.as_ref()),
            (RestMode::Complete, TypeData::CompleteTypePack { positionals, labeled }) => {
                let (TypeData::TypePack(pos), TypeData::LabeledTypePack(lab)) = (store.get(*positionals), store.get(*labeled)) else {
                    return false;
                };
                (pos.as_ref(), lab.as_ref())
            }
            _ => return false,
        };
        self.contributions.len() == pos.len() + lab.len()
            && self
                .contributions
                .iter()
                .zip(pos)
                .all(|(slot, ty)| slot.label.is_none() && slot.ty == Some(*ty))
            && self.contributions[pos.len()..]
                .iter()
                .zip(lab)
                .all(|(slot, entry)| slot.label.as_deref() == Some(entry.label.as_ref()) && slot.ty == Some(entry.element))
    }

    /// Revalidate against the owning expression table before any lowering.
    /// A stale producer, changed type, or different owner invalidates the row.
    pub fn matches_producers(
        &self,
        call: ExpressionId,
        range: telos_common::range::SourceRange,
        expressions: &crate::checker::analysis::ExpressionAnalysisIndex,
    ) -> bool {
        use crate::checker::causal::CausalInvalidity;
        let mut seen = std::collections::HashSet::new();
        let mut previous_end = range.start;
        let mut labels = std::collections::BTreeSet::new();
        let mut saw_label = false;
        self.contributions.iter().all(|slot| {
            if slot.producer.owner != call.owner || slot.producer == call || !seen.insert(slot.producer) {
                return false;
            }
            let Some(producer) = expressions.get(&slot.producer) else { return false };
            if !range.contains_range(&producer.range) || producer.range.start < previous_end || producer.range.is_empty() || producer.range == range {
                return false;
            }
            previous_end = producer.range.end;
            if let Some(label) = &slot.label {
                saw_label = true;
                if label.is_empty() || !labels.insert(label.as_ref()) {
                    return false;
                }
            } else if saw_label {
                return false;
            }
            producer.status.is_ready() && producer.causal_invalidity == CausalInvalidity::Clean && slot.ty.is_none_or(|ty| producer.knowledge.ty() == Some(ty))
        })
    }
}

/// Checked source contribution, in evaluation order. Expansion mode is
/// syntax authority, not inferred from the eventual physical pack shape.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CheckedPackContributionKind {
    Positional,
    Labeled(Box<str>),
    ExpandPositionals,
    ExpandLabels,
    ExpandComplete,
}
/// Exact primitive syntax value; not the broad type of the expression.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CheckedPackLiteral {
    Bool(bool),
    Int(Box<str>),
    Float(u64),
    Char(u32),
    String(Box<str>),
    Symbol(Box<str>),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CheckedPackProjectionKind {
    Positionals,
    Labeled,
    RangeSlice,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CheckedPackProjection {
    pub expression: ExpressionId,
    pub kind: CheckedPackProjectionKind,
}

/// A bounded, inside-out chain rooted in a checked lexical read. The
/// executable verifier must independently establish every edge.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CheckedPackProducerProof {
    Literal(CheckedPackLiteral),
    Projection {
        root: ExpressionId,
        steps: Box<[CheckedPackProjection]>,
    },
    /// The actual initializer is a checked read of an immutable entry formal.
    LocalAlias {
        initializer: ExpressionId,
    },
}

pub const MAX_CHECKED_PACK_PROJECTION_DEPTH: usize = 16;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CheckedPackContribution {
    pub producer: ExpressionId,
    pub kind: CheckedPackContributionKind,
    pub proof: Option<CheckedPackProducerProof>,
}
/// Mandatory executable environment for a resolved local generic pack call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedPackArguments {
    pub target: CallableId,
    pub contributions: Box<[CheckedPackContribution]>,
}
impl CheckedPackArguments {
    pub fn matches_producers(
        &self,
        call: ExpressionId,
        range: telos_common::range::SourceRange,
        expressions: &crate::checker::analysis::ExpressionAnalysisIndex,
    ) -> bool {
        use CheckedPackContributionKind as K;
        let mut previous_end = range.start;
        let mut labels = std::collections::BTreeSet::new();
        let mut has_expansion = false;
        for slot in &self.contributions {
            let Some(producer) = expressions.get(&slot.producer) else {
                return false;
            };
            if slot.producer.owner != call.owner
                || slot.producer == call
                || producer.range.start < previous_end
                || producer.range.is_empty()
                || !range.contains_range(&producer.range)
                || producer.range == range
                || !producer.status.is_ready()
                || producer.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                || producer.knowledge.ty().is_none()
            {
                return false;
            }
            previous_end = producer.range.end;
            if let Some(CheckedPackProducerProof::Projection { root, steps }) = &slot.proof {
                if steps.is_empty() || steps.len() > MAX_CHECKED_PACK_PROJECTION_DEPTH || steps.last().map(|step| step.expression) != Some(slot.producer) {
                    return false;
                }
                let mut child = *root;
                for step in steps {
                    let (Some(inner), Some(outer)) = (expressions.get(&child), expressions.get(&step.expression)) else {
                        return false;
                    };
                    if child.owner != call.owner
                        || step.expression.owner != call.owner
                        || inner.range == outer.range
                        || !outer.range.contains_range(&inner.range)
                        || !inner.status.is_ready()
                        || !outer.status.is_ready()
                        || inner.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                        || outer.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                        || inner.knowledge.ty().is_none()
                        || outer.knowledge.ty().is_none()
                    {
                        return false;
                    }
                    child = step.expression;
                }
            }
            if let Some(CheckedPackProducerProof::LocalAlias { initializer }) = &slot.proof {
                let Some(init) = expressions.get(initializer) else {
                    return false;
                };
                if initializer.owner != call.owner
                    || init.range.end > producer.range.start
                    || !init.status.is_ready()
                    || init.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                    || init.knowledge.ty() != producer.knowledge.ty()
                    || init.binding_read.is_none()
                    || producer.binding_read.is_none()
                    || init.binding_read == producer.binding_read
                {
                    return false;
                }
            }
            match &slot.kind {
                K::Labeled(label) if label.is_empty() || !labels.insert(label.as_ref()) => return false,
                K::ExpandPositionals | K::ExpandLabels | K::ExpandComplete => has_expansion = true,
                _ => {}
            }
        }
        has_expansion
    }
}

/// Shared semantic admission profile. No executable row can broaden it.
pub fn checked_complete_rest_parameter(
    store: &crate::types::store::TypeStore,
    signature: &crate::signature::CallableSemanticSignature,
) -> Option<crate::types::id::TypeParameterId> {
    use crate::signature::{ParameterContract, RestValueContract};
    use crate::types::{id::KindId, store::TypeData};
    use telos_ast::ast::RestMode;
    let [formal] = signature.parameters.as_ref() else {
        return None;
    };
    let ParameterContract::Rest {
        mode: RestMode::Complete,
        contract: RestValueContract::Lane(lane),
    } = &formal.contract
    else {
        return None;
    };
    let generics = signature.generics.as_ref()?;
    let [parameter] = generics.parameters.as_ref() else {
        return None;
    };
    (signature.callable.is_module_function()
        && signature.selector.slots.is_empty()
        && generics.constraints.is_empty()
        && matches!(store.get(*lane), TypeData::Parameter(p) if p == parameter)
        && store.type_parameter(*parameter).kind == KindId::COMPLETE_TYPE_PACK)
        .then_some(*parameter)
}

/// Compiler-proven site contract established against the static receiver surface `S`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ProvenSendContract {
    /// Compiler-proven site argument pack type `Site::Arguments` on `S`.
    pub arguments: Option<TypeId>,
    /// Compiler-proven site result type `Site::Result` on `S`.
    pub result: Option<TypeId>,
}

/// Explicit static-versus-checked boundary classification for one send site.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CallBoundaryAnalysis {
    /// Every receiver path for this site is statically proven against `S`.
    Proven(ProvenSendContract),
    /// Dynamic or unbound send site whose runtime dispatch and return boundary
    /// must enforce `CallerSendContract`.
    Checked(CallerSendContract),
}

impl CallBoundaryAnalysis {
    pub fn proven(&self) -> Option<&ProvenSendContract> {
        match self {
            Self::Proven(contract) => Some(contract),
            Self::Checked(_) => None,
        }
    }

    pub fn checked(&self) -> Option<&CallerSendContract> {
        match self {
            Self::Proven(_) => None,
            Self::Checked(contract) => Some(contract),
        }
    }
}

/// The caller contract of one send site, published by the checker.
///
/// The message specialization, argument pack, and result type are canonical in the snapshot's type store and may mention
/// the enclosing callable's type parameters; lowering instantiates them against
/// the reified frame (REIFY-FRAME).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct CallerSendContract {
    /// `Message<Selector, A, R>` for this site. The selector index is the erased transport type;
    /// exact selector identity remains in the send-site/call-key metadata.
    pub message_type: TypeId,
    /// Caller argument pack type `A`, a complete type pack in slot order.
    pub arguments: TypeId,
    /// Expected result type `R`; `Any` when no typed consumer constrains it.
    pub result: TypeId,
}
