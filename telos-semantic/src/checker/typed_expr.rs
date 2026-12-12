//! Semantic typing result representation for expressions.

use crate::checker::analysis::AnalysisStatus;
use crate::checker::causal::CausalInvalidity;
use crate::checker::inference::{InferenceContextId, InferenceTerm};
use crate::dispatch::DispatchLookup;
use crate::identity::{BindingId, CallableId, DiagnosticCauseId, ExplanationId, ExpressionId};
use crate::types::constraint::TypeConstraint;
use crate::types::denotation::{SemanticDenotation, ValueSemanticFact};
use crate::types::evidence::{EvidenceOrigin, EvidenceSet, TypeKnowledge, UnknownReason};
use crate::types::id::TypeId;
use crate::types::rigid::LocalType;
use std::sync::Arc;
use telos_common::range::SourceRange;

/// Solver-local result retained while one expression is checked inside a live
/// generic application. It never enters durable expression analysis products.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SymbolicInferenceResult {
    pub context: InferenceContextId,
    pub term: InferenceTerm,
}

/// Semantic typing result for an expression with type knowledge, constraints, and provenance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypedExpression {
    pub expression_id: Option<ExpressionId>,
    pub(crate) tuple_at_source_observation: Option<Arc<crate::core_surface::tuple_calls::TupleAtSourceObservation>>,
    pub bottom_intrinsic: Option<crate::bottom_intrinsic::BottomIntrinsic>,
    /// Semantic bilateral dispatch contract for this expression, when it is
    /// the result of a binary operator analysis.
    pub bilateral_dispatch: Option<Box<crate::bilateral::BilateralDispatchPlan>>,
    pub(crate) case_trait_dispatch: Option<Box<super::analysis::CaseTraitDispatch>>,
    pub callable: Option<CallableId>,
    pub explanation_parents: Vec<ExplanationId>,
    pub knowledge: TypeKnowledge,
    pub status: AnalysisStatus,
    pub denotation: Option<SemanticDenotation>,
    /// Checker-local kind of a selected control-flow result. Unlike an exact
    /// denotation, this does not identify the term before static evaluation.
    pub(crate) joined_static_kind: Option<crate::types::id::KindId>,
    /// Solver-local carrier for a canonical algebraic realization selected
    /// during bidirectional expression checking.
    pub contextual_realization: Option<Arc<crate::checker::analysis::ContextualRealization>>,
    pub dispatch_lookup: DispatchLookup,
    pub constraints: Vec<TypeConstraint>,
    pub provenance: EvidenceSet,
    pub causal_invalidity: CausalInvalidity,
    /// Exact lexical binding selected for a local variable read.
    pub binding_read: Option<BindingId>,
    /// Exact lexical binding selected as an assignment target.
    pub binding_write: Option<BindingId>,
    /// Query-local type view. Never copied into durable expression metadata.
    pub(crate) local_type: Option<LocalType>,
    /// Optional solver terms stay indirect so their growth does not enlarge
    /// the carrier used by every ordinary recursive expression.
    pub(crate) symbolic_result: Option<Box<SymbolicInferenceResult>>,
    /// Query-local premises for executable construction; never serialized.
    pub(crate) publication_dependencies: super::sequence_publication::PublicationDependencies,
    pub binding_read_safety: Option<crate::checker::flow::BindingReadSafety>,
    /// Branch proof facts consumed during analysis of this expression.
    pub proof_dependencies: crate::proof_fact::ProofDependencySet,
}

impl TypedExpression {
    /// Marks this expression as owning `cause` while keeping independently
    /// available type knowledge intact.
    pub(crate) fn invalidate(&mut self, cause: DiagnosticCauseId) {
        self.status = AnalysisStatus::Invalid(cause);
        self.causal_invalidity = self.causal_invalidity.join(CausalInvalidity::One(cause));
    }

    pub(crate) fn debug_assert_coherent(&self) {
        if let AnalysisStatus::Invalid(cause) = self.status {
            debug_assert!(
                self.causal_invalidity.contains(cause),
                "Invalid expression status must include its owning diagnostic cause"
            );
        }

        if matches!(self.status, AnalysisStatus::Suppressed(_)) {
            debug_assert!(
                !matches!(self.causal_invalidity, CausalInvalidity::Clean),
                "Suppressed expression must have non-clean causal invalidity"
            );
        }

        if self.bottom_intrinsic.is_some() {
            debug_assert!(
                self.callable.is_none() && self.binding_read.is_none() && self.binding_write.is_none(),
                "Bottom intrinsic expression must not publish callable or binding identities"
            );
        }
    }

    pub fn new(knowledge: TypeKnowledge) -> Self {
        let provenance = match &knowledge {
            TypeKnowledge::Known(ev) => ev.provenance().clone(),
            _ => EvidenceSet::default(),
        };
        Self {
            expression_id: None,
            tuple_at_source_observation: None,
            bottom_intrinsic: None,
            bilateral_dispatch: None,
            case_trait_dispatch: None,
            callable: None,
            explanation_parents: Vec::new(),
            knowledge: knowledge.clone(),
            status: match &knowledge {
                TypeKnowledge::Dynamic(reason) => AnalysisStatus::DynamicBoundary(reason.clone()),
                _ => AnalysisStatus::Ready,
            },
            denotation: None,
            joined_static_kind: None,
            contextual_realization: None,
            dispatch_lookup: DispatchLookup::Normal,
            constraints: Vec::new(),
            provenance,
            causal_invalidity: CausalInvalidity::Clean,
            binding_read: None,
            binding_write: None,
            local_type: None,
            symbolic_result: None,
            publication_dependencies: Default::default(),
            binding_read_safety: None,
            proof_dependencies: Default::default(),
        }
    }

    pub fn established(ty: TypeId, origin: EvidenceOrigin, range: SourceRange) -> Self {
        let knowledge = TypeKnowledge::established(ty, origin).with_range(range);
        let mut provenance = EvidenceSet::default();
        provenance.ranges.push(range);
        Self {
            expression_id: None,
            tuple_at_source_observation: None,
            bottom_intrinsic: None,
            bilateral_dispatch: None,
            case_trait_dispatch: None,
            callable: None,
            explanation_parents: Vec::new(),
            knowledge,
            status: AnalysisStatus::Ready,
            denotation: None,
            joined_static_kind: None,
            contextual_realization: None,
            dispatch_lookup: DispatchLookup::Normal,
            constraints: Vec::new(),
            provenance,
            causal_invalidity: CausalInvalidity::Clean,
            binding_read: None,
            binding_write: None,
            local_type: None,
            symbolic_result: None,
            publication_dependencies: Default::default(),
            binding_read_safety: None,
            proof_dependencies: Default::default(),
        }
    }

    pub fn assumed(ty: TypeId, origin: EvidenceOrigin, range: SourceRange) -> Self {
        let knowledge = TypeKnowledge::assumed(ty, origin).with_range(range);
        let mut provenance = EvidenceSet::default();
        provenance.ranges.push(range);
        Self {
            expression_id: None,
            tuple_at_source_observation: None,
            bottom_intrinsic: None,
            bilateral_dispatch: None,
            case_trait_dispatch: None,
            callable: None,
            explanation_parents: Vec::new(),
            knowledge,
            status: AnalysisStatus::Ready,
            denotation: None,
            joined_static_kind: None,
            contextual_realization: None,
            dispatch_lookup: DispatchLookup::Normal,
            constraints: Vec::new(),
            provenance,
            causal_invalidity: CausalInvalidity::Clean,
            binding_read: None,
            binding_write: None,
            local_type: None,
            symbolic_result: None,
            publication_dependencies: Default::default(),
            binding_read_safety: None,
            proof_dependencies: Default::default(),
        }
    }

    pub fn unknown(reason: UnknownReason) -> Self {
        Self {
            expression_id: None,
            tuple_at_source_observation: None,
            bottom_intrinsic: None,
            bilateral_dispatch: None,
            case_trait_dispatch: None,
            callable: None,
            explanation_parents: Vec::new(),
            knowledge: TypeKnowledge::Unknown(reason),
            status: AnalysisStatus::Ready,
            denotation: None,
            joined_static_kind: None,
            contextual_realization: None,
            dispatch_lookup: DispatchLookup::Normal,
            constraints: Vec::new(),
            provenance: EvidenceSet::default(),
            causal_invalidity: CausalInvalidity::Clean,
            binding_read: None,
            binding_write: None,
            local_type: None,
            symbolic_result: None,
            publication_dependencies: Default::default(),
            binding_read_safety: None,
            proof_dependencies: Default::default(),
        }
    }

    pub fn dynamic(reason: crate::types::evidence::DynamicReason) -> Self {
        Self {
            expression_id: None,
            tuple_at_source_observation: None,
            bottom_intrinsic: None,
            bilateral_dispatch: None,
            case_trait_dispatch: None,
            callable: None,
            explanation_parents: Vec::new(),
            knowledge: TypeKnowledge::Dynamic(reason.clone()),
            status: AnalysisStatus::DynamicBoundary(reason),
            denotation: None,
            joined_static_kind: None,
            contextual_realization: None,
            dispatch_lookup: DispatchLookup::Normal,
            constraints: Vec::new(),
            provenance: EvidenceSet::default(),
            causal_invalidity: CausalInvalidity::Clean,
            binding_read: None,
            binding_write: None,
            local_type: None,
            symbolic_result: None,
            publication_dependencies: Default::default(),
            binding_read_safety: None,
            proof_dependencies: Default::default(),
        }
    }

    pub fn with_proof_dependency(mut self, fact: crate::proof_fact::ProofFact) -> Self {
        self.proof_dependencies.insert(fact);
        self
    }

    pub fn with_proof_dependencies(mut self, deps: crate::proof_fact::ProofDependencySet) -> Self {
        self.proof_dependencies.extend(&deps);
        self
    }

    pub fn with_denotation(mut self, denotation: SemanticDenotation) -> Self {
        self.denotation = Some(denotation);
        self
    }

    pub(crate) fn with_symbolic_result(mut self, result: SymbolicInferenceResult) -> Self {
        self.symbolic_result = Some(Box::new(result));
        self
    }

    pub fn with_status(mut self, status: AnalysisStatus) -> Self {
        self.status = status;
        self
    }

    pub fn with_dispatch_lookup(mut self, lookup: DispatchLookup) -> Self {
        self.dispatch_lookup = lookup;
        self
    }

    pub fn fact(&self) -> ValueSemanticFact {
        ValueSemanticFact {
            knowledge: self.knowledge.clone(),
            denotation: self.denotation.clone(),
        }
    }

    pub fn with_constraint(mut self, constraint: TypeConstraint) -> Self {
        self.constraints.push(constraint);
        self
    }

    pub fn with_constraints(mut self, constraints: impl IntoIterator<Item = TypeConstraint>) -> Self {
        self.constraints.extend(constraints);
        self
    }

    pub fn with_binding_read_safety(mut self, safety: crate::checker::flow::BindingReadSafety) -> Self {
        self.binding_read_safety = Some(safety);
        self
    }

    pub fn ty(&self) -> Option<TypeId> {
        self.knowledge.ty()
    }
}

impl From<TypeKnowledge> for TypedExpression {
    fn from(knowledge: TypeKnowledge) -> Self {
        Self::new(knowledge)
    }
}

impl From<crate::checker::call::CallCheckResult> for TypedExpression {
    fn from(result: crate::checker::call::CallCheckResult) -> Self {
        let mut typed = Self::new(result.knowledge);
        typed.status = result.status;
        typed.causal_invalidity = result.causal_invalidity;
        typed.explanation_parents = result.explanation_parents;
        typed.callable = result.callable;
        typed.local_type = result.local_type;
        typed.symbolic_result = result.symbolic_result.map(Box::new);
        typed.tuple_at_source_observation = result.tuple_at_source_observation;
        typed.debug_assert_coherent();
        typed
    }
}

impl From<crate::checker::analysis::ExpressionAnalysis> for TypedExpression {
    fn from(analysis: crate::checker::analysis::ExpressionAnalysis) -> Self {
        let mut expr = Self::new(analysis.knowledge);
        expr.expression_id = Some(analysis.id);
        expr.bottom_intrinsic = analysis.bottom_intrinsic;
        expr.callable = analysis.callable;
        expr.binding_read = analysis.binding_read;
        expr.binding_write = analysis.binding_write;
        expr.explanation_parents = analysis.explanation.into_iter().collect();
        expr.denotation = analysis.denotation;
        expr.contextual_realization = analysis.contextual_realization;
        expr.status = analysis.status;
        expr.causal_invalidity = analysis.causal_invalidity;
        expr.binding_read_safety = analysis.binding_read_safety;
        expr
    }
}
