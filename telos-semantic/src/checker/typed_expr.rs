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
    /// Checker-local marker for fresh variant construction `ExactCase` types
    /// that widen to their enclosing sum at unannotated inference boundaries.
    /// Never enters `TypeStore` or persisted metadata.
    pub(crate) fresh_exact_case: bool,
}

impl TypedExpression {
    /// Marks this expression as owning `cause` while keeping independently
    /// available type knowledge intact.
    pub(crate) fn invalidate(&mut self, cause: DiagnosticCauseId) {
        self.status = AnalysisStatus::Invalid(cause);
        self.causal_invalidity = self.causal_invalidity.join(CausalInvalidity::One(cause));
    }

    /// Discharging a deferred child may add the first error after the
    /// enclosing expression has already accumulated its argument causes.
    pub(super) fn fail_publication(&mut self, failure: AnalysisStatus) {
        if let AnalysisStatus::Invalid(cause) = failure {
            self.invalidate(cause);
        } else {
            self.status = failure;
        }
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
            fresh_exact_case: false,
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
            fresh_exact_case: false,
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
            fresh_exact_case: false,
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
            fresh_exact_case: false,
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
            fresh_exact_case: false,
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

    pub(crate) fn with_fresh_exact_case(mut self, fresh: bool) -> Self {
        self.fresh_exact_case = fresh;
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

/// Returns whether `expected` explicitly preserves an `ExactCase` type
/// (directly, inside a union/intersection, or as a query-local
/// `InferenceTerm::ExactCase`).
pub(crate) fn expected_preserves_exact_case(store: &crate::types::store::TypeStore, expected: &crate::checker::expected::ExpectedType) -> bool {
    use crate::checker::expected::ExpectedType;
    use crate::types::store::TypeData;
    fn type_preserves(store: &crate::types::store::TypeStore, ty: TypeId) -> bool {
        match store.get(ty) {
            TypeData::ExactCase { .. } => true,
            TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&m| type_preserves(store, m)),
            _ => false,
        }
    }
    fn term_preserves(store: &crate::types::store::TypeStore, term: &InferenceTerm) -> bool {
        match term {
            InferenceTerm::ExactCase { .. } => true,
            InferenceTerm::Canonical(ty) => type_preserves(store, *ty),
            InferenceTerm::Union(members) => members.iter().any(|m| term_preserves(store, m)),
            _ => false,
        }
    }
    match expected {
        ExpectedType::None => false,
        ExpectedType::Proper { ty, .. } => type_preserves(store, *ty),
        ExpectedType::Inference { term, .. } => term_preserves(store, term),
    }
}

/// Returns whether `expected` asks for a callable or singleton-family getter
/// whose return/value type preserves `ExactCase` (used by `&Variant` callable
/// references).
pub(crate) fn expected_callable_or_family_preserves_exact_case(
    store: &crate::types::store::TypeStore,
    expected: &crate::checker::expected::ExpectedType,
) -> bool {
    use crate::checker::expected::ExpectedType;
    use crate::types::store::TypeData;
    fn type_preserves(store: &crate::types::store::TypeStore, ty: TypeId) -> bool {
        match store.get(ty) {
            TypeData::ExactCase { .. } => true,
            TypeData::Callable(callable) => type_preserves(store, callable.return_type),
            TypeData::Family(family_id) => store.get_family(*family_id).members.iter().any(|m| type_preserves(store, m.ty)),
            TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&m| type_preserves(store, m)),
            _ => false,
        }
    }
    fn term_preserves(store: &crate::types::store::TypeStore, term: &InferenceTerm) -> bool {
        match term {
            InferenceTerm::ExactCase { .. } => true,
            InferenceTerm::Canonical(ty) => type_preserves(store, *ty),
            InferenceTerm::Callable(callable) => term_preserves(store, &callable.return_type),
            InferenceTerm::Union(members) => members.iter().any(|m| term_preserves(store, m)),
            _ => false,
        }
    }
    match expected {
        ExpectedType::None => false,
        ExpectedType::Proper { ty, .. } => type_preserves(store, *ty),
        ExpectedType::Inference { term, .. } => term_preserves(store, term),
    }
}

/// Widens a `TypeData::ExactCase` to its enclosing sum type.
pub(crate) fn widen_exact_case_type(store: &mut crate::types::store::TypeStore, ty: TypeId) -> TypeId {
    use crate::types::store::TypeData;
    match store.get(ty).clone() {
        TypeData::ExactCase { mut enum_type, .. } => {
            while let TypeData::ExactCase { enum_type: inner, .. } = store.get(enum_type) {
                enum_type = *inner;
            }
            enum_type
        }
        _ => ty,
    }
}

/// Widens `ExactCase` in callable/family wrapper types produced by `&Variant`.
pub(crate) fn widen_exact_case_callable_or_family(store: &mut crate::types::store::TypeStore, ty: TypeId) -> TypeId {
    use crate::types::store::TypeData;
    match store.get(ty).clone() {
        TypeData::ExactCase { .. } => widen_exact_case_type(store, ty),
        TypeData::Callable(callable) => {
            let new_ret = widen_exact_case_type(store, callable.return_type);
            if new_ret == callable.return_type {
                ty
            } else {
                store.callable(crate::types::store::CallableType {
                    parameters: callable.parameters,
                    return_type: new_ret,
                })
            }
        }
        TypeData::Family(family_id) => {
            let family = store.get_family(family_id).clone();
            let mut changed = false;
            let members: Vec<_> = family
                .members
                .iter()
                .map(|m| {
                    let widened = widen_exact_case_callable_or_family(store, m.ty);
                    if widened != m.ty {
                        changed = true;
                    }
                    let mut next = m.clone();
                    next.ty = widened;
                    next
                })
                .collect();
            if changed { store.family_type(members).unwrap_or(ty) } else { ty }
        }
        _ => ty,
    }
}

/// Widens fresh `ExactCase` knowledge to its enclosing sum unless `expected`
/// explicitly preserves `ExactCase`.
pub(crate) fn widen_fresh_exact_case_knowledge(
    store: &mut crate::types::store::TypeStore,
    knowledge: &TypeKnowledge,
    fresh: bool,
    expected: &crate::checker::expected::ExpectedType,
) -> TypeKnowledge {
    if !fresh || expected_preserves_exact_case(store, expected) {
        return knowledge.clone();
    }
    knowledge.clone().map_type(|ty| widen_exact_case_type(store, ty))
}
