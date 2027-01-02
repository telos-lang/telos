use super::{StaticEvalError, StaticEvalOutcome, StaticEvalTraceFrame};
use crate::checker::analysis::{
    BindingAnalysisIndex, ExpressionAnalysisIndex, SequenceConstructionPlan, SequenceExpansionResolution, SequenceLiteralFamily, SequenceLiteralResolution,
    SequenceLiteralResolutionIndex, TupleConstructionContribution, TupleConstructionLabelEvidence, TupleConstructionResolution,
    TupleConstructionResolutionIndex, TupleExpansionAdmission,
};
use crate::checker::associated::AssociatedResolutionIndex;
use crate::checker::proof_predicate::ProofPredicateGoal;
use crate::checker::static_iteration::StaticIterationMode;
use crate::db::{CancellationToken, QueryBudget};
use crate::field_key::FieldKey;
use crate::generic_evidence::{
    ConformanceProofContext, GenericConformanceEvidence, GenericConformanceKey, GenericConformanceProof, GenericEquivalenceProof, GenericObligationProof,
    StructuralConformanceContext, prove_conformance_with_context, prove_constraint,
};
use crate::identity::{BindingId, DeclarationId, ExpressionId};
use crate::match_semantics::{PatternSiteKey, PatternSiteKind};
use crate::member_projection::{MemberDeclarationIdentity, MemberProjection, MemberProjectionArgument, MemberProjectionSubject};
use crate::static_constant::{CheckedStaticConstantInitializer, CheckedStaticExpression, StaticConstantTable};
use crate::static_definition::{
    CheckedStaticApplication, CheckedStaticBody, CheckedStaticConstruction, OperationalNode, OperationalTarget, StaticApplicationId, StaticBinaryOp,
    StaticDefinitionTable, StaticUnaryOp,
};
use crate::static_domain::StaticValueDomain;
use crate::static_eval::application::{
    CanonicalStaticProofFact, StaticApplicationEnvironmentKey, StaticApplicationKey, StaticArgumentIdentity, StaticArgumentSummary, StaticCycle,
    StaticCycleFrame, StaticMemoResult, StaticSpecializationArgument, StaticSpecializationEnvironmentKey, StaticTrustedBranchContext,
};
use crate::static_eval::budget::{StaticEvalBudget, StaticEvalCost, StaticEvalLimits, StaticEvalUsage};
use crate::static_eval::pattern::{
    StaticPatternMatchOutcome, StaticPatternMembershipContext, match_pattern_against_value, match_pattern_against_value_with_membership,
};
use crate::static_eval::residual::{
    StaticEvalTerm, StaticResidualApplication, StaticResidualData, StaticResidualParameter, StaticResidualRef, StaticResidualStore, StaticResidualTupleEntry,
};
use crate::static_intrinsic::{StaticIntrinsicOperation, StaticOperationResolutionIndex};
use crate::static_value::testability::{StaticTestability, TestabilityError, static_declaration_is_type_only};
use crate::static_value::{
    StaticDataValueId, StaticPackId, StaticRecordId, StaticSequenceId, StaticTupleId, StaticValueData, StaticValueRef, StaticValueStore,
};
use crate::traits::TraitRef;
use crate::types::id::{KindId, TypeId};
use crate::types::outcome::RelationOutcome;
use crate::types::parameter::{GenericConstraint, TypeTerm};
use crate::types::proof::{
    FrozenBranchProof as BranchProofEnvironment, FrozenMatchResolutionIndex as MatchResolutionIndex,
    FrozenPatternSiteResolutionIndex as PatternSiteResolutionIndex,
};
use crate::types::relation::{TypeHierarchy, check_subtype_bounded};
use crate::types::substitution::TypeSubstitution;
use num_bigint::BigInt;
use std::collections::{BTreeMap, BTreeSet};
use telos_ast::ast::{
    BinaryOp, BracketLiteralElement, BracketLiteralExpr, Expr, ForIndexBinding, ForStatement, GenericArgumentSyntax, LexicalBlock, MatchArmBody, MatchExpr,
    Pattern, ProductLabel, RecordLiteralEntry, Statement, SymbolLiteralKind, TupleLiteralEntry, TypeAnnotationExpr,
};
use telos_common::range::SourceRange;

/// Condition evidence may refine a checked branch because escaped residuals
/// retain trusted context, memo/residual identities include it, and
/// specialization validates it after substitution. The context stays
/// evaluator-local; canonical programs retain the checked predicate itself.
const CONDITION_EVIDENCE_ESCAPE_CHECKED: bool = true;

/// One argument aligned with the checked static definition parameter order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StaticArgument {
    /// A canonical C3 static type/term argument for a kinded parameter.
    Kinded(TypeId),
    /// A semantic StaticValue for an ordinary value parameter.
    Value(StaticValueRef),
    /// A canonical semantic residual term.
    Residual(StaticResidualRef),
}

/// Inexpensive resource summary for diagnostics and workload calibration.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StaticEvalMetrics {
    pub usage: StaticEvalUsage,
    pub memo_hits: usize,
    pub memo_replayed_fuel: u64,
    pub const_native_fuel: u64,
}

/// Unified body reference for a static definition, constant initializer, or
/// independently checked static expression.
#[derive(Clone, Copy)]
pub enum EvaluatorBody<'a> {
    Definition(&'a CheckedStaticBody),
    /// A source-independent definition execution frame.
    CanonicalDefinition {
        definition: &'a crate::static_definition::StaticDefinition,
        program: &'a crate::static_definition::CanonicalStaticProgram,
    },
    Constant(&'a CheckedStaticConstantInitializer),
    Expression(&'a CheckedStaticExpression),
}

pub enum EvaluatorRootWork<'a> {
    Expression(&'a Expr),
    Block(&'a LexicalBlock),
    TypeForm(&'a telos_ast::ast::TypeAnnotation),
    Operational(&'a crate::static_definition::CanonicalStaticProgram),
}

impl<'a> EvaluatorBody<'a> {
    fn has_failed_proof_publication(&self) -> bool {
        let diagnostics = match self {
            Self::Definition(body) => body.diagnostics.as_ref(),
            Self::Constant(body) => body.diagnostics.as_ref(),
            Self::Expression(body) => body.diagnostics.as_ref(),
            Self::CanonicalDefinition { .. } => return false,
        };
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == crate::diagnostic::DiagnosticCode::AnalysisInternalFailure)
    }

    fn source_module(&self) -> Option<crate::identity::ModuleId> {
        match self {
            Self::Definition(body) => Some(body.owner.0.module.clone()),
            Self::CanonicalDefinition { definition, .. } => Some(definition.id.module.clone()),
            Self::Constant(body) => Some(body.id.module().clone()),
            Self::Expression(_) => None,
        }
    }

    pub fn expressions(&self) -> &'a ExpressionAnalysisIndex {
        match self {
            Self::Definition(d) => &d.expressions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<ExpressionAnalysisIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(ExpressionAnalysisIndex::default)
            }
            Self::Constant(c) => &c.expressions,
            Self::Expression(expression) => &expression.expressions,
        }
    }

    pub fn bindings(&self) -> &'a BindingAnalysisIndex {
        match self {
            Self::Definition(d) => &d.bindings,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<BindingAnalysisIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(BindingAnalysisIndex::default)
            }
            Self::Constant(c) => &c.bindings,
            Self::Expression(expression) => &expression.bindings,
        }
    }

    pub fn static_operations(&self) -> &'a StaticOperationResolutionIndex {
        match self {
            Self::Definition(d) => &d.static_operations,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<StaticOperationResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(StaticOperationResolutionIndex::default)
            }
            Self::Constant(c) => &c.static_operations,
            Self::Expression(expression) => &expression.static_operations,
        }
    }

    pub fn static_applications(&self) -> &'a [CheckedStaticApplication] {
        match self {
            Self::Definition(d) => &d.static_applications,
            Self::CanonicalDefinition { .. } => &[],
            Self::Constant(c) => &c.static_applications,
            Self::Expression(expression) => &expression.static_applications,
        }
    }

    pub fn static_constructions(&self) -> &'a BTreeMap<ExpressionId, CheckedStaticConstruction> {
        match self {
            Self::Definition(d) => &d.static_constructions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<BTreeMap<ExpressionId, CheckedStaticConstruction>> = std::sync::OnceLock::new();
                EMPTY.get_or_init(BTreeMap::new)
            }
            Self::Constant(c) => &c.static_constructions,
            Self::Expression(expression) => &expression.static_constructions,
        }
    }

    pub fn member_projections(&self) -> Option<&'a crate::static_definition::CheckedStaticMemberProjectionIndex> {
        match self {
            Self::Definition(d) => Some(&d.member_projections),
            Self::CanonicalDefinition { .. } | Self::Constant(_) | Self::Expression(_) => None,
        }
    }

    pub fn type_member_projections(&self) -> Option<&'a BTreeMap<ExpressionId, crate::static_definition::OperationalNode>> {
        match self {
            Self::Definition(d) => Some(&d.type_member_projections),
            Self::CanonicalDefinition { .. } | Self::Constant(_) | Self::Expression(_) => None,
        }
    }

    pub fn sequence_literals(&self) -> &'a SequenceLiteralResolutionIndex {
        match self {
            Self::Definition(d) => &d.sequence_literals,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<SequenceLiteralResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(SequenceLiteralResolutionIndex::default)
            }
            Self::Constant(c) => &c.sequence_literals,
            Self::Expression(expression) => &expression.sequence_literals,
        }
    }

    pub fn tuple_constructions(&self) -> &'a TupleConstructionResolutionIndex {
        match self {
            Self::Definition(d) => &d.tuple_constructions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<TupleConstructionResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(TupleConstructionResolutionIndex::default)
            }
            Self::Constant(c) => &c.tuple_constructions,
            Self::Expression(expression) => &expression.tuple_constructions,
        }
    }

    pub fn callable_reference_resolutions(&self) -> &'a crate::checker::associated::CallableReferenceResolutionIndex {
        match self {
            Self::Definition(body) => &body.callable_reference_resolutions,
            Self::Constant(body) => &body.callable_reference_resolutions,
            Self::Expression(body) => &body.callable_reference_resolutions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<crate::checker::associated::CallableReferenceResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(crate::checker::associated::CallableReferenceResolutionIndex::new)
            }
        }
    }

    pub fn family_applications(&self) -> &'a crate::checker::associated::FamilyApplicationResolutionIndex {
        match self {
            Self::Definition(body) => &body.family_applications,
            Self::Constant(body) => &body.family_applications,
            Self::Expression(body) => &body.family_applications,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<crate::checker::associated::FamilyApplicationResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(crate::checker::associated::FamilyApplicationResolutionIndex::new)
            }
        }
    }

    #[allow(dead_code)]
    pub fn associated_resolutions(&self) -> &'a AssociatedResolutionIndex {
        match self {
            Self::Definition(d) => &d.associated_resolutions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<AssociatedResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(AssociatedResolutionIndex::default)
            }
            Self::Constant(c) => &c.associated_resolutions,
            Self::Expression(expression) => &expression.associated_resolutions,
        }
    }

    #[allow(dead_code)]
    pub fn match_resolutions(&self) -> &'a MatchResolutionIndex {
        match self {
            Self::Definition(d) => &d.match_resolutions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<MatchResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(MatchResolutionIndex::default)
            }
            Self::Constant(c) => &c.match_resolutions,
            Self::Expression(expression) => &expression.match_resolutions,
        }
    }

    #[allow(dead_code)]
    pub fn pattern_site_resolutions(&self) -> &'a PatternSiteResolutionIndex {
        match self {
            Self::Definition(d) => &d.pattern_site_resolutions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<PatternSiteResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(PatternSiteResolutionIndex::default)
            }
            Self::Constant(c) => &c.pattern_site_resolutions,
            Self::Expression(expression) => &expression.pattern_site_resolutions,
        }
    }

    #[allow(dead_code)]
    pub fn match_test_resolutions(&self) -> &'a crate::types::proof::FrozenMatchTestResolutionIndex {
        match self {
            Self::Definition(d) => &d.match_test_resolutions,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<crate::types::proof::FrozenMatchTestResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(crate::types::proof::FrozenMatchTestResolutionIndex::default)
            }
            Self::Constant(c) => &c.match_test_resolutions,
            Self::Expression(expression) => &expression.match_test_resolutions,
        }
    }

    pub fn proof_predicates(&self) -> &'a crate::checker::proof_predicate::ProofPredicateResolutionIndex {
        match self {
            Self::Definition(d) => &d.proof_predicates,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<crate::checker::proof_predicate::ProofPredicateResolutionIndex> = std::sync::OnceLock::new();
                EMPTY.get_or_init(BTreeMap::new)
            }
            Self::Constant(c) => &c.proof_predicates,
            Self::Expression(expression) => &expression.proof_predicates,
        }
    }

    pub fn static_iteration_lanes(&self) -> Option<&'a crate::checker::static_iteration::StaticIterationLaneResolutionIndex> {
        match self {
            Self::Definition(d) => Some(&d.static_iteration_lanes),
            Self::CanonicalDefinition { .. } | Self::Constant(_) | Self::Expression(_) => None,
        }
    }

    pub fn static_iteration_products(&self) -> Option<&'a crate::checker::static_iteration::StaticIterationScopedProductIndex> {
        match self {
            Self::Definition(d) => Some(&d.static_iteration_products),
            Self::CanonicalDefinition { .. } | Self::Constant(_) | Self::Expression(_) => None,
        }
    }

    pub fn local_slots(&self) -> &'a BTreeMap<BindingId, u32> {
        match self {
            Self::Definition(d) => &d.local_slots,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<BTreeMap<BindingId, u32>> = std::sync::OnceLock::new();
                EMPTY.get_or_init(BTreeMap::new)
            }
            Self::Constant(c) => &c.local_slots,
            Self::Expression(expression) => &expression.local_slots,
        }
    }

    pub fn static_constant_bindings(&self) -> &'a BTreeMap<BindingId, telos_modules::linker::SymbolId> {
        match self {
            Self::Definition(d) => &d.static_constant_bindings,
            Self::CanonicalDefinition { .. } => {
                static EMPTY: std::sync::OnceLock<BTreeMap<BindingId, telos_modules::linker::SymbolId>> = std::sync::OnceLock::new();
                EMPTY.get_or_init(BTreeMap::new)
            }
            Self::Constant(c) => &c.static_constant_bindings,
            Self::Expression(expression) => &expression.static_constant_bindings,
        }
    }

    pub fn trace_frame(&self) -> StaticEvalTraceFrame {
        match self {
            Self::Definition(d) => StaticEvalTraceFrame::Definition(d.owner.0.clone()),
            Self::CanonicalDefinition { definition, .. } => StaticEvalTraceFrame::Definition(definition.id.clone()),
            Self::Constant(c) => StaticEvalTraceFrame::Constant(c.id.clone()),
            Self::Expression(expression) => StaticEvalTraceFrame::Expression(expression.root.range()),
        }
    }

    pub fn root_work(&self) -> EvaluatorRootWork<'a> {
        match self {
            Self::Definition(d) => match &d.root {
                crate::static_definition::StaticDefinitionBodyRepr::Expression(expression) => EvaluatorRootWork::Expression(expression),
                crate::static_definition::StaticDefinitionBodyRepr::Block(block) => EvaluatorRootWork::Block(block),
                crate::static_definition::StaticDefinitionBodyRepr::TypeForm(annotation) => EvaluatorRootWork::TypeForm(annotation),
                crate::static_definition::StaticDefinitionBodyRepr::Operational(program) => EvaluatorRootWork::Operational(program),
            },
            Self::CanonicalDefinition { program, .. } => EvaluatorRootWork::Operational(program),
            Self::Constant(c) => EvaluatorRootWork::Expression(&c.root),
            Self::Expression(expression) => EvaluatorRootWork::Expression(&expression.root),
        }
    }

    pub fn result_as_kind(&self) -> Option<crate::types::id::KindId> {
        match self {
            Self::Definition(d) => d.result.as_kind(),
            Self::CanonicalDefinition { definition, .. } => definition.signature.result_domain.as_kind(),
            Self::Constant(_) | Self::Expression(_) => None,
        }
    }

    pub fn is_value_result(&self) -> bool {
        match self {
            Self::Definition(d) => matches!(d.result, crate::static_domain::StaticValueDomain::ValueType(_)),
            Self::CanonicalDefinition { definition, .. } => {
                matches!(definition.signature.result_domain, crate::static_domain::StaticValueDomain::ValueType(_))
            }
            Self::Constant(_) | Self::Expression(_) => true,
        }
    }

    pub fn contains_kinded_parameter(&self, types: &crate::types::store::TypeStore, form: crate::types::id::TypeId) -> bool {
        match self {
            Self::Definition(d) => d.kinded_parameters.values().any(|param| types.contains_type_parameter(form, *param)),
            Self::CanonicalDefinition { definition, .. } => definition
                .signature
                .parameters
                .iter()
                .filter_map(|parameter| parameter.type_parameter_id)
                .any(|parameter| types.contains_type_parameter(form, parameter)),
            Self::Constant(_) | Self::Expression(_) => false,
        }
    }

    pub fn kinded_parameter_index(&self, parameter: crate::types::id::TypeParameterId) -> Option<u32> {
        match self {
            Self::Definition(d) => d.kinded_parameters.iter().find(|(_, candidate)| **candidate == parameter).map(|(idx, _)| *idx),
            Self::CanonicalDefinition { definition, .. } => definition
                .signature
                .parameters
                .iter()
                .find(|candidate| candidate.type_parameter_id == Some(parameter))
                .map(|candidate| candidate.index),
            Self::Constant(_) | Self::Expression(_) => None,
        }
    }

    fn canonical_definition(
        &self,
    ) -> Option<(
        &'a crate::static_definition::StaticDefinition,
        &'a crate::static_definition::CanonicalStaticProgram,
    )> {
        match self {
            Self::CanonicalDefinition { definition, program } => Some((*definition, *program)),
            _ => None,
        }
    }
}

/// Evaluates the currently supported, checker-authorized static expression subset.
///
/// Each guest expression is represented by a work item. The host call stack is
/// independent of guest expression nesting.
pub struct StaticEvaluator<'a> {
    body: EvaluatorBody<'a>,
    values: &'a mut StaticValueStore,
    budget: &'a mut QueryBudget,
    // SEB-QUERY-SEPARATION: guest execution and semantic queries have
    // independent limits. Nested evaluators transfer this same meter.
    static_budget: StaticEvalBudget,
    memo_query_markers: Vec<Option<u64>>,
    memo_allocation_markers: Vec<Option<u64>>,
    allocation_state: Option<crate::static_eval::StaticAllocationState>,
    cancellation: &'a CancellationToken,
    locals: Vec<Option<StaticValueRef>>,
    canonical_arguments: Vec<StaticArgument>,
    parameter_values: BTreeMap<BindingId, StaticValueRef>,
    residual_values: BTreeMap<BindingId, StaticResidualRef>,
    kinded_arguments: BTreeMap<u32, TypeId>,
    residual_kinded_arguments: BTreeMap<u32, StaticResidualRef>,
    argument_error: Option<StaticEvalError>,
    expression_sites: BTreeMap<(usize, usize), Vec<ExpressionId>>,
    definitions: Option<&'a StaticDefinitionTable>,
    constants: Option<&'a StaticConstantTable>,
    canonical_types: Option<EvaluatorTypeStore<'a>>,
    semantic_tables: Option<(&'a crate::data_semantics::DataSemanticTable, &'a crate::enum_semantics::EnumSemanticTable)>,
    active_applications: Vec<StaticApplicationKey>,
    active_application_ranges: Vec<Option<SourceRange>>,
    active_application_index: BTreeMap<StaticApplicationKey, usize>,
    application_memo: BTreeMap<StaticApplicationMemoKey, StaticMemoEntry<StaticMemoResult>>,
    memo_hits: usize,
    memo_replayed_fuel: u64,
    const_native_fuel: u64,
    current_application_key: Option<StaticApplicationKey>,
    root_result_domain: Option<StaticValueDomain>,
    root_application_key: Option<StaticApplicationKey>,
    inherited_specialization_environment: StaticSpecializationEnvironmentKey,
    inherited_trusted_branch_context: StaticTrustedBranchContext,
    active_branch_proofs: Vec<&'a BranchProofEnvironment>,
    // Real proofs observed while evaluating a condition, before its outcome
    // determines which facts may enter a branch.
    latest_predicate_proof: Option<(GenericConformanceKey, GenericConformanceEvidence)>,
    predicate_observations: Vec<BTreeMap<GenericConformanceKey, GenericConformanceEvidence>>,
    condition_proof_scopes: Vec<BTreeMap<GenericConformanceKey, GenericConformanceEvidence>>,
    hierarchy: Option<&'a dyn TypeHierarchy>,
    declarations: Option<&'a crate::declarations::DeclarationTypeTable>,
    conformance: Option<(
        &'a crate::impls::ConformanceIndex,
        &'a crate::impls::ConformanceWitnessPlans,
        &'a crate::traits::TraitSurfaceTable,
        &'a crate::declarations::DeclarationTypeTable,
    )>,
    derived_rules: Option<&'a crate::derived_conformance::DerivedConformanceRuleIndex>,
    saved_frames: Vec<SavedFrame<'a>>,
    pending_application_arguments: BTreeMap<StaticApplicationId, Vec<Option<StaticArgument>>>,
    completed_kinded_result: Option<TypeId>,
    completed_residual_result: Option<StaticResidualRef>,
    trace: Vec<StaticEvalTraceFrame>,
    residuals: Option<&'a mut StaticResidualStore>,
    owned_residuals: Option<StaticResidualStore>,
    callable_programs: Option<&'a crate::static_callable::StaticCallableProgramTable>,
    callable_definitions: Option<&'a dyn Fn(&crate::identity::CallableId) -> Option<&'a crate::impls::EffectiveCallableDefinition>>,
    static_call_authority: Option<(
        &'a crate::identity::ModuleId,
        &'a dyn Fn(&crate::identity::ModuleId, &crate::identity::CallableId) -> bool,
    )>,
    callable_frame: Option<CallableFrame<'a>>,
    active_calls: BTreeSet<StaticCallKey>,
    call_memo: BTreeMap<StaticCallKey, StaticMemoEntry<StaticValueRef>>,
    current_iteration_path: Vec<crate::checker::static_iteration::StaticIterationPathStep>,
    source_eval_lane: SourceEvalLane,
    // Staged attribute context effects (attribute_context.rs). When present,
    // call memoization is disabled so every effect is issued exactly once
    // per executed call.
    effect_host: Option<&'a mut (dyn crate::attribute_context::AttributeEffectHost + 'a)>,
    // A compiler-issued root call (privileged hook) that replaces the body's
    // root work.
    root_call: Option<StaticRootCall>,
    // The originating root call's certified generic specialization and
    // conformance proofs. Preserved for registration publication so helper
    // calls inside a hook cannot replace the hook's authority.
    root_call_environment: Option<StaticSpecializationEnvironmentKey>,
    root_call_evidence: Option<std::sync::Arc<BTreeMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>>>,
}

/// A compiler-issued root invocation of one Telos-bodied callable.
#[derive(Clone, Debug)]
pub struct StaticRootCall {
    /// The exact executing callable.
    pub callable: crate::identity::CallableId,
    /// The receiver value.
    pub receiver: StaticValueRef,
    /// Argument values in parameter order.
    pub arguments: Vec<StaticValueRef>,
    /// Closed type bindings of the callable's generic environment.
    pub type_bindings: Vec<(crate::types::id::TypeParameterId, TypeId)>,
    /// Discharged conformance proofs of the callable's generic environment.
    pub evidence: Vec<(
        crate::generic_evidence::GenericConformanceKey,
        crate::generic_evidence::GenericConformanceEvidence,
    )>,
    /// Span charged to the call frame.
    pub range: SourceRange,
}

#[derive(Clone, Copy, Debug)]
pub struct StaticMemoEntry<T> {
    pub result: T,
    pub cost: StaticEvalCost,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum StaticApplicationMemoAuthority {
    CheckedSource,
    Canonical,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct StaticApplicationMemoKey {
    pub application: StaticApplicationKey,
    pub authority: StaticApplicationMemoAuthority,
}

impl StaticApplicationMemoKey {
    pub fn new(application: &StaticApplicationKey, canonical: bool) -> Self {
        Self {
            application: application.clone(),
            authority: if canonical {
                StaticApplicationMemoAuthority::Canonical
            } else {
                StaticApplicationMemoAuthority::CheckedSource
            },
        }
    }
}

/// Execution frame of one static callable program.
#[derive(Clone)]
struct CallableFrame<'a> {
    program: &'a crate::static_callable::StaticCallableProgram,
    receiver: Option<StaticValueRef>,
    environment: StaticSpecializationEnvironmentKey,
    evidence: std::sync::Arc<BTreeMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>>,
}

/// Memo identity of one static call: the executing callable, its receiver and
/// arguments, its specialization, and the evidence it executes under.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct StaticCallKey {
    callable: crate::identity::CallableId,
    receiver: Option<StaticValueRef>,
    arguments: Vec<StaticValueRef>,
    type_bindings: Vec<(crate::types::id::TypeParameterId, TypeId)>,
    evidence: Vec<(crate::generic_evidence::GenericConformanceKey, crate::db::key::ProductFingerprint)>,
}

enum EvaluatorTypeStore<'a> {
    Snapshot(&'a crate::types::store::TypeStore),
    Session(&'a mut crate::types::store::TypeStore),
}

impl EvaluatorTypeStore<'_> {
    fn as_ref(&self) -> &crate::types::store::TypeStore {
        match self {
            Self::Snapshot(types) => types,
            Self::Session(types) => types,
        }
    }

    fn as_mut(&mut self) -> Option<&mut crate::types::store::TypeStore> {
        match self {
            Self::Snapshot(_) => None,
            Self::Session(types) => Some(types),
        }
    }
}

fn evaluator_type_store_ref<'s>(store: &'s Option<EvaluatorTypeStore<'_>>) -> Option<&'s crate::types::store::TypeStore> {
    store.as_ref().map(EvaluatorTypeStore::as_ref)
}

fn evaluator_type_store_mut<'s>(store: &'s mut Option<EvaluatorTypeStore<'_>>) -> Option<&'s mut crate::types::store::TypeStore> {
    store.as_mut().and_then(EvaluatorTypeStore::as_mut)
}

fn pattern_type_substitution(
    body: &EvaluatorBody<'_>,
    kinded_arguments: &BTreeMap<u32, TypeId>,
    callable_environment: Option<&StaticSpecializationEnvironmentKey>,
) -> TypeSubstitution {
    let mut substitution = TypeSubstitution::new();
    if let Some(environment) = callable_environment {
        for &(parameter, ty) in environment.type_bindings() {
            substitution.bind(parameter, ty);
        }
        return substitution;
    }
    match body {
        EvaluatorBody::Definition(definition) => {
            for (&index, &parameter) in definition.kinded_parameters.iter() {
                if let Some(&argument) = kinded_arguments.get(&index) {
                    substitution.bind(parameter, argument);
                }
            }
        }
        EvaluatorBody::CanonicalDefinition { definition, .. } => {
            for parameter in definition.signature.parameters.iter() {
                if let (Some(id), Some(&argument)) = (parameter.type_parameter_id, kinded_arguments.get(&parameter.index)) {
                    substitution.bind(id, argument);
                }
            }
        }
        EvaluatorBody::Constant(_) | EvaluatorBody::Expression(_) => {}
    }
    substitution
}

#[allow(clippy::too_many_arguments)]
fn match_static_pattern<R, S, K: crate::static_eval::pattern::StaticPatternRecordKey>(
    body: &EvaluatorBody<'_>,
    pattern: &crate::match_semantics::PatternResolution<R, S, K>,
    value: StaticValueRef,
    values: &mut StaticValueStore,
    canonical_types: &Option<EvaluatorTypeStore<'_>>,
    semantic_tables: Option<(&crate::data_semantics::DataSemanticTable, &crate::enum_semantics::EnumSemanticTable)>,
    hierarchy: Option<&dyn TypeHierarchy>,
    kinded_arguments: &BTreeMap<u32, TypeId>,
    callable_environment: Option<&StaticSpecializationEnvironmentKey>,
    budget: &mut StaticEvalBudget,
    query_budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> StaticPatternMatchOutcome {
    let (Some(types), Some((data, enums)), Some(hierarchy)) = (evaluator_type_store_ref(canonical_types), semantic_tables, hierarchy) else {
        return match_pattern_against_value(pattern, value, values, budget, cancellation);
    };
    // Static membership may intern derived classifier forms. Keep that work in
    // an evaluator-local scratch store so source-backed and artifact-backed
    // evaluation use identical membership semantics without mutating the
    // canonical snapshot.
    let mut scratch_types = types.clone();
    let substitution = pattern_type_substitution(body, kinded_arguments, callable_environment);
    let mut membership = Some(StaticPatternMembershipContext {
        types: &mut scratch_types,
        hierarchy,
        tables: crate::static_value::membership::StaticMembershipTables { data, enums },
        substitution: &substitution,
        query_budget,
    });
    match_pattern_against_value_with_membership(pattern, value, values, &mut membership, budget, cancellation)
}

/// Whether `ty` is a closed form whose canonical identity is its meaning:
/// nominal constructors applied to such forms, with no parameters,
/// projections, unions, or other forms that need normalization to compare.
fn is_rigid_closed_type(types: &crate::types::store::TypeStore, ty: TypeId) -> bool {
    use crate::types::store::{StaticArgument, TypeData};
    match types.get(ty) {
        TypeData::Never | TypeData::Unit | TypeData::ClassObject { .. } | TypeData::Nominal { .. } => true,
        TypeData::Applied { origin, arguments } => {
            is_rigid_closed_type(types, *origin)
                && arguments
                    .iter()
                    .all(|argument| matches!(argument, StaticArgument::Term(term) if is_rigid_closed_type(types, *term)))
        }
        _ => false,
    }
}

fn charge_variable_work(budget: &mut StaticEvalBudget, cancellation: &CancellationToken, work_units: usize) -> Result<(), Stop> {
    if cancellation.is_cancelled() {
        return Err(Stop::Cancelled);
    }
    // Charge logical work separately from host cancellation checkpoints.
    budget.charge_fuel(u64::try_from(work_units).unwrap_or(u64::MAX)).map_err(Stop::Budget)
}

fn charge_selector_slot_copy(
    values: &StaticValueStore,
    budget: &mut StaticEvalBudget,
    cancellation: &CancellationToken,
    owner: &DeclarationId,
    components: &[(crate::identity::DataComponentId, StaticValueRef)],
) -> Result<(), Stop> {
    if let Some((_, pack)) = values.selector_slots_to_flatten(owner, components).map_err(Stop::from)? {
        let count = values.pack_positionals(pack).map_err(Stop::from)?.len();
        charge_variable_work(budget, cancellation, count)?;
        let bytes = u64::try_from(count)
            .unwrap_or(u64::MAX)
            .saturating_mul(crate::static_eval::value_cost::REFERENCE_BYTES);
        budget.charge_semantic_bytes(bytes).map_err(Stop::Budget)?;
    }
    Ok(())
}

fn canonical_definition_layout_error(
    definition: &crate::static_definition::StaticDefinition,
    program: &crate::static_definition::CanonicalStaticProgram,
    arguments: &[StaticArgument],
) -> Option<StaticEvalError> {
    let signature = &definition.signature;
    if program.owner.0 != definition.id
        || usize::try_from(program.parameter_count).ok() != Some(signature.parameters.len())
        || program.result != signature.result_domain
    {
        return Some(StaticEvalError::UnsupportedExpression);
    }
    if arguments.len() != signature.parameters.len() {
        return Some(StaticEvalError::InvalidArgumentCount {
            expected: signature.parameters.len(),
            actual: arguments.len(),
        });
    }

    for (index, (parameter, argument)) in signature.parameters.iter().zip(arguments).enumerate() {
        if usize::try_from(parameter.index).ok() != Some(index) {
            return Some(StaticEvalError::UnsupportedExpression);
        }
        let argument_matches = match (parameter.domain, parameter.type_parameter_id, argument) {
            (StaticValueDomain::Kind(_), Some(_), StaticArgument::Kinded(_) | StaticArgument::Residual(_)) => true,
            (StaticValueDomain::ValueType(_), None, StaticArgument::Value(_) | StaticArgument::Residual(_)) => true,
            (StaticValueDomain::Kind(_), Some(_), _) | (StaticValueDomain::ValueType(_), None, _) => false,
            _ => return Some(StaticEvalError::UnsupportedExpression),
        };
        if !argument_matches {
            return Some(StaticEvalError::InvalidArgumentKind { index: parameter.index });
        }
    }

    let expected_kinded = signature
        .parameters
        .iter()
        .filter(|parameter| parameter.type_parameter_id.is_some())
        .map(|parameter| parameter.index);
    if program.kinded_parameters.iter().copied().ne(expected_kinded) || program.kinded_parameters.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Some(StaticEvalError::UnsupportedExpression);
    }

    for (index, application) in program.applications.iter().enumerate() {
        if application.id.body != program.owner
            || usize::try_from(application.id.ordinal).ok() != Some(index)
            || application.arguments.len() != application.signature.parameters.len()
        {
            return Some(StaticEvalError::UnsupportedExpression);
        }
        for (parameter_index, (parameter, argument)) in application.signature.parameters.iter().zip(&application.arguments).enumerate() {
            let index_matches = usize::try_from(parameter.index).ok() == Some(parameter_index);
            let category_matches = matches!(
                (parameter.domain, argument),
                (
                    StaticValueDomain::Kind(_),
                    crate::static_definition::CanonicalStaticApplicationArgument::KindedTerm { .. }
                        | crate::static_definition::CanonicalStaticApplicationArgument::KindedExpression { .. }
                ) | (
                    StaticValueDomain::ValueType(_),
                    crate::static_definition::CanonicalStaticApplicationArgument::Value { .. }
                )
            );
            if !index_matches || !category_matches {
                return Some(StaticEvalError::UnsupportedExpression);
            }
            if let crate::static_definition::CanonicalStaticApplicationArgument::KindedExpression { application_ordinal, .. } = argument {
                let Some(child) = program.applications.get(*application_ordinal as usize) else {
                    return Some(StaticEvalError::UnsupportedExpression);
                };
                if child.signature.result_domain.as_kind() != parameter.domain.as_kind() {
                    return Some(StaticEvalError::UnsupportedExpression);
                }
            }
        }
    }
    None
}

fn allocate_canonical_locals(program: &crate::static_definition::CanonicalStaticProgram) -> Result<Vec<Option<StaticValueRef>>, StaticEvalError> {
    let count = usize::try_from(program.local_count).map_err(|_| StaticEvalError::UnsupportedExpression)?;
    let mut locals = Vec::new();
    locals.try_reserve_exact(count).map_err(|_| StaticEvalError::UnsupportedExpression)?;
    locals.resize(count, None);
    Ok(locals)
}

struct SavedFrame<'a> {
    body: EvaluatorBody<'a>,
    locals: Vec<Option<StaticValueRef>>,
    canonical_arguments: Vec<StaticArgument>,
    parameter_values: BTreeMap<BindingId, StaticValueRef>,
    residual_values: BTreeMap<BindingId, StaticResidualRef>,
    kinded_arguments: BTreeMap<u32, TypeId>,
    residual_kinded_arguments: BTreeMap<u32, StaticResidualRef>,
    expression_sites: BTreeMap<(usize, usize), Vec<ExpressionId>>,
    definition: Option<crate::identity::DeclarationId>,
    active_branch_proofs: Vec<&'a BranchProofEnvironment>,
    latest_predicate_proof: Option<(GenericConformanceKey, GenericConformanceEvidence)>,
    predicate_observations: Vec<BTreeMap<GenericConformanceKey, GenericConformanceEvidence>>,
    condition_proof_scopes: Vec<BTreeMap<GenericConformanceKey, GenericConformanceEvidence>>,
    application_key: Option<StaticApplicationKey>,
    inherited_specialization_environment: StaticSpecializationEnvironmentKey,
    inherited_trusted_branch_context: StaticTrustedBranchContext,
    callable_frame: Option<CallableFrame<'a>>,
    current_iteration_path: Vec<crate::checker::static_iteration::StaticIterationPathStep>,
    source_eval_lane: SourceEvalLane,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SourceEvalLane {
    Value,
    Kinded,
}

#[derive(Clone, Copy)]
enum StatementContainer<'a> {
    Block(&'a LexicalBlock),
}

impl<'a> StatementContainer<'a> {
    fn statements(&self) -> &'a [Statement] {
        match self {
            Self::Block(b) => &b.body,
        }
    }
}

#[derive(Clone, Debug)]
pub enum StaticIterationCursor {
    Empty,
    Pack {
        pack_id: StaticPackId,
        pos_len: usize,
        total_len: usize,
        current_index: usize,
    },
    Tuple {
        tuple_id: StaticTupleId,
        len: usize,
        current_index: usize,
    },
    Sequence {
        seq_id: StaticSequenceId,
        len: usize,
        current_index: usize,
    },
    Record {
        rec_id: StaticRecordId,
        len: usize,
        current_index: usize,
    },
    Data {
        data_id: StaticDataValueId,
        projected_indices: Box<[usize]>,
        current_index: usize,
    },
    TypeTuple {
        ty: TypeId,
        len: usize,
        current_index: usize,
    },
    TypePack {
        ty: TypeId,
        len: usize,
        current_index: usize,
    },
    TypePackTerms {
        ty: TypeId,
        len: usize,
        current_index: usize,
    },
    TypeElements {
        elements: Box<[TypeId]>,
        current_index: usize,
    },
}

impl StaticIterationCursor {
    pub fn is_done(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Pack { total_len, current_index, .. } => *current_index >= *total_len,
            Self::Tuple { len, current_index, .. }
            | Self::Sequence { len, current_index, .. }
            | Self::Record { len, current_index, .. }
            | Self::TypeTuple { len, current_index, .. }
            | Self::TypePack { len, current_index, .. }
            | Self::TypePackTerms { len, current_index, .. } => *current_index >= *len,
            Self::Data {
                projected_indices,
                current_index,
                ..
            } => *current_index >= projected_indices.len(),
            Self::TypeElements { elements, current_index } => *current_index >= elements.len(),
        }
    }

    pub fn current_loop_index(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Pack { current_index, .. }
            | Self::Tuple { current_index, .. }
            | Self::Sequence { current_index, .. }
            | Self::Record { current_index, .. }
            | Self::Data { current_index, .. }
            | Self::TypeTuple { current_index, .. }
            | Self::TypePack { current_index, .. }
            | Self::TypePackTerms { current_index, .. }
            | Self::TypeElements { current_index, .. } => *current_index,
        }
    }

    pub fn advance(&mut self) {
        match self {
            Self::Empty => {}
            Self::Pack { current_index, .. }
            | Self::Tuple { current_index, .. }
            | Self::Sequence { current_index, .. }
            | Self::Record { current_index, .. }
            | Self::Data { current_index, .. }
            | Self::TypeTuple { current_index, .. }
            | Self::TypePack { current_index, .. }
            | Self::TypePackTerms { current_index, .. }
            | Self::TypeElements { current_index, .. } => *current_index += 1,
        }
    }
}

/// Static data is stored in declaration order. Validate the canonical component
/// mapping before constructing a cursor; never use projected ordinals as slots.
fn projected_static_data_indices(info: &crate::data_semantics::DataInfo, value: &crate::static_value::StaticDataValue) -> Option<Box<[usize]>> {
    if info.owner != value.owner || info.constructor.constructor != value.constructor || info.components.len() != value.components.len() {
        return None;
    }
    let mut indices = Vec::new();
    for (index, (declared, (stored, _))) in info.components.iter().zip(value.components.iter()).enumerate() {
        if &declared.id != stored {
            return None;
        }
        if declared.is_projectable() {
            indices.push(index);
        }
    }
    Some(indices.into_boxed_slice())
}

/// Borrowed view of an exact owner-local operational application row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct OperationalApplicationSite<'a> {
    ordinal: u32,
    source_range: SourceRange,
    target: &'a crate::identity::DeclarationId,
    signature: &'a crate::static_definition::StaticDefinitionSignature,
    arguments: &'a [crate::static_definition::CanonicalStaticApplicationArgument],
}

#[derive(Clone, Debug, Default)]
struct TupleEvalAccumulator {
    entries: Vec<StaticResidualTupleEntry>,
    positionals: Vec<StaticValueRef>,
    labeled: Vec<(Box<str>, StaticValueRef)>,
    seen_labels: Vec<Box<str>>,
    symbolic: bool,
}

enum Work<'a> {
    Evaluate(&'a Expr),
    EvaluateInLane(&'a Expr, SourceEvalLane),
    EvaluateTypeForm(&'a telos_ast::ast::TypeAnnotation),
    EvaluateTypeFormInLane(&'a telos_ast::ast::TypeAnnotation, SourceEvalLane),
    RestoreSourceEvalLane(SourceEvalLane),
    EvaluateBlock(&'a LexicalBlock),
    EvaluateOperational(&'a crate::static_definition::OperationalNode),
    ApplyOperationalBinary(crate::static_definition::StaticBinaryOp),
    ApplyOperationalUnary(crate::static_definition::StaticUnaryOp),
    ApplyOperationalMembership(TypeId, bool),
    AfterOperationalLogicalLeft(
        crate::static_definition::StaticBinaryOp,
        &'a crate::static_definition::OperationalNode,
        &'a crate::static_definition::OperationalNode,
    ),
    AfterOperationalCondition(
        &'a crate::static_definition::OperationalNode,
        &'a crate::static_definition::OperationalNode,
        &'a Option<Box<crate::static_definition::OperationalNode>>,
    ),
    StoreOperationalLocal(u32),
    PopOperationalStatement,
    PushUnit,
    FinishTuple(usize),
    FinishRange {
        has_lower: bool,
        has_upper: bool,
        inclusive: bool,
    },
    FinishStaticTupleSlice,
    FinishStaticTupleLookup {
        operation: crate::core_surface::tuple_calls::CanonicalTupleCallOperation,
        option_result: Option<TypeId>,
    },
    FinishOperationalSequence(crate::types::id::TypeId, usize),
    FinishOperationalConstruction(crate::static_definition::OperationalTarget, crate::types::id::TypeId, usize),
    FinishOperationalMemberProjection(Box<str>),
    AfterOperationalTypeMemberProjectionSubject {
        selector: crate::types::type_member::TypeMemberSelector,
        arguments: &'a [crate::static_definition::OperationalNode],
        stack_base: usize,
    },
    CollectOperationalTypeMemberProjectionArgument {
        subject_ty: TypeId,
        selector: crate::types::type_member::TypeMemberSelector,
        arguments: &'a [crate::static_definition::OperationalNode],
        next_index: usize,
        collected: Vec<crate::types::type_member::TypeMemberArgument>,
        stack_base: usize,
    },
    CollectOperationalArgument(
        OperationalApplicationSite<'a>,
        &'a [crate::static_definition::OperationalNode],
        usize,
        Vec<StaticArgument>,
    ),
    FinishRoot,
    StatementNext(StatementContainer<'a>, usize, Option<StaticValueRef>),
    StatementAfter(StatementContainer<'a>, usize),
    FinishReturn,
    StoreLocal(BindingId, StatementContainer<'a>, usize),
    /// Binds a `let` expression's initializer value, then evaluates its body.
    StoreLetBody(BindingId, &'a Expr),
    /// Matches a destructuring `let` statement's initializer value against its pattern.
    StoreLocalPattern(&'a Pattern, StatementContainer<'a>, usize),
    StoreAssignment(BindingId),
    AfterIf(&'a telos_ast::ast::IfExpr),
    AfterIfLet(&'a telos_ast::ast::IfLetExpr),
    AfterGetProperty(&'a telos_ast::ast::GetPropertyExpr),
    PopConditionProofs,
    AfterWhileCondition(&'a telos_ast::ast::WhileExpr),
    AfterWhileBody(&'a telos_ast::ast::WhileExpr),
    AfterTypeTest(ExpressionId),
    AfterMatchTest(ExpressionId),
    AfterMatchScrutinee(&'a MatchExpr, ExpressionId),
    TryMatchArm(&'a MatchExpr, ExpressionId, StaticValueRef, usize),
    AfterMatchGuard(&'a MatchExpr, ExpressionId, StaticValueRef, usize, Vec<(usize, Option<StaticValueRef>)>),
    FinishMatchArm(Vec<(usize, Option<StaticValueRef>)>),
    DiscardToUnit,
    AfterForSource(StatementContainer<'a>, usize, &'a ForStatement),
    ForNext(StatementContainer<'a>, usize, &'a ForStatement, StaticIterationCursor),
    AfterForBody(
        StatementContainer<'a>,
        usize,
        &'a ForStatement,
        StaticIterationCursor,
        Vec<(usize, Option<StaticValueRef>)>,
    ),
    TupleNext(
        &'a telos_ast::ast::TupleLiteralExpr,
        &'a TupleConstructionResolution,
        usize,
        TupleEvalAccumulator,
    ),
    TuplePositionalReady(
        &'a telos_ast::ast::TupleLiteralExpr,
        &'a TupleConstructionResolution,
        usize,
        TupleEvalAccumulator,
    ),
    TupleLabelKeyReady(
        &'a telos_ast::ast::TupleLiteralExpr,
        &'a TupleConstructionResolution,
        usize,
        TupleEvalAccumulator,
    ),
    TupleLabeledValueReady(
        &'a telos_ast::ast::TupleLiteralExpr,
        &'a TupleConstructionResolution,
        usize,
        TupleEvalAccumulator,
        Option<Box<str>>,
        Option<StaticEvalTerm>,
    ),
    TupleExpansionReady(
        &'a telos_ast::ast::TupleLiteralExpr,
        &'a TupleConstructionResolution,
        usize,
        TupleEvalAccumulator,
    ),
    SequenceNext(&'a BracketLiteralExpr, &'a SequenceLiteralResolution, usize, Vec<StaticValueRef>),
    SequenceElementReady(&'a BracketLiteralExpr, &'a SequenceLiteralResolution, usize, Vec<StaticValueRef>),
    SequenceExpansionReady(
        &'a BracketLiteralExpr,
        &'a SequenceLiteralResolution,
        usize,
        Vec<StaticValueRef>,
        SourceRange,
        SequenceExpansionResolution,
    ),
    RecordNext(
        ExpressionId,
        Vec<&'a telos_ast::ast::RecordLiteralField>,
        usize,
        Vec<(FieldKey, StaticEvalTerm)>,
    ),
    RecordKeyReady(
        ExpressionId,
        Vec<&'a telos_ast::ast::RecordLiteralField>,
        usize,
        Vec<(FieldKey, StaticEvalTerm)>,
        &'a Expr,
    ),
    RecordValueReady(
        ExpressionId,
        Vec<&'a telos_ast::ast::RecordLiteralField>,
        usize,
        Vec<(FieldKey, StaticEvalTerm)>,
        FieldKey,
    ),
    ConstructionNext(ExpressionId, Vec<&'a Expr>, usize, Vec<StaticEvalTerm>),
    PopTrace,
    ApplyBinary(ExpressionId),
    AfterLogicalLeft(&'a telos_ast::ast::BinaryExpr),
    FinishAnd,
    FinishOr,
    StartStaticApplication(&'a CheckedStaticApplication, &'a [GenericArgumentSyntax]),
    EvaluateBinding(ExpressionId),
    EvaluateStaticValueReference(ExpressionId),
    StoreStaticArgument(StaticApplicationId, u32),
    StoreStaticKindedArgument(StaticApplicationId, u32),
    EnterStaticApplication(&'a CheckedStaticApplication),
    FinishStaticApplication(Option<StaticApplicationId>, StaticApplicationMemoKey, usize),
    FinishReifyKindedResult,
    FinishDenoteTypeValue {
        stack_base: usize,
        expected_kind: KindId,
    },
    AbortStaticApplication(StaticApplicationId),
    /// Receiver (when present) and arguments are on the stack; enter the call.
    EnterStaticCall(std::borrow::Cow<'a, crate::static_callable::StaticCallSite>, bool, usize),
    EnterBoundFamilyCall {
        site: crate::static_callable::StaticCallSite,
        family_type: TypeId,
        operation: crate::types::family::FamilyOperationShape,
        target: crate::identity::CallableId,
        argc: usize,
    },
    FinishStaticCall(StaticCallKey, usize),
    FinishComponentProjection(u32),
    FinishDeclaredComponentProjection(crate::identity::DataComponentId),
    FinishBoundFamily {
        receiver_type: TypeId,
        family_type: TypeId,
        spec: crate::checker::associated::BehavioralFamilySpec,
        viewer: crate::identity::ModuleId,
        members: Box<[crate::identity::CallableId]>,
    },

    AfterOperationalWhileCondition(&'a OperationalNode, &'a OperationalNode, usize),
    AfterOperationalWhileBody(&'a OperationalNode, &'a OperationalNode, usize),
    AfterOperationalMatchScrutinee(&'a [crate::static_definition::OperationalMatchArm]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StaticEvalResult {
    Value(StaticValueRef),
    KindedTerm(TypeId),
    Residual(StaticResidualRef),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EvalControl {
    Return(StaticEvalResult),
    Break,
    Continue,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ControlBoundary {
    Root,
    StaticApplication,
    Loop,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ControlDisposition {
    ConsumeReturn(StaticEvalResult),
    ConsumeBreak,
    ConsumeContinue,
    Propagate(EvalControl),
    Invalid,
}

fn control_disposition(boundary: ControlBoundary, control: EvalControl) -> ControlDisposition {
    match (boundary, control) {
        (ControlBoundary::Root | ControlBoundary::StaticApplication, EvalControl::Return(result)) => ControlDisposition::ConsumeReturn(result),
        (ControlBoundary::Loop, EvalControl::Break) => ControlDisposition::ConsumeBreak,
        (ControlBoundary::Loop, EvalControl::Continue) => ControlDisposition::ConsumeContinue,
        (ControlBoundary::Loop, EvalControl::Return(result)) => ControlDisposition::Propagate(EvalControl::Return(result)),
        _ => ControlDisposition::Invalid,
    }
}

impl<'a> StaticEvaluator<'a> {
    pub(crate) fn values(&self) -> &StaticValueStore {
        self.values
    }

    pub fn new(
        body: &'a CheckedStaticBody,
        values: &'a mut StaticValueStore,
        budget: &'a mut QueryBudget,
        cancellation: &'a CancellationToken,
        arguments: &[StaticArgument],
    ) -> Self {
        let mut parameter_values = BTreeMap::new();
        let mut residual_values = BTreeMap::new();
        let mut kinded_arguments = BTreeMap::new();
        let mut residual_kinded_arguments = BTreeMap::new();
        let parameter_count = body
            .parameter_bindings
            .keys()
            .chain(body.kinded_parameters.keys())
            .max()
            .map_or(0, |index| *index as usize + 1);
        let mut argument_error = (arguments.len() != parameter_count).then_some(StaticEvalError::InvalidArgumentCount {
            expected: parameter_count,
            actual: arguments.len(),
        });
        for (index, binding) in body.parameter_bindings.iter() {
            match arguments.get(*index as usize) {
                Some(StaticArgument::Value(value)) => {
                    parameter_values.insert(*binding, *value);
                }
                Some(StaticArgument::Residual(residual)) => {
                    residual_values.insert(*binding, *residual);
                }
                _ => {
                    argument_error.get_or_insert(StaticEvalError::InvalidArgumentKind { index: *index });
                }
            };
        }
        for index in body.kinded_parameters.keys() {
            match arguments.get(*index as usize) {
                Some(StaticArgument::Kinded(ty)) => {
                    kinded_arguments.insert(*index, *ty);
                }
                Some(StaticArgument::Residual(residual)) => {
                    residual_kinded_arguments.insert(*index, *residual);
                }
                _ => {
                    argument_error.get_or_insert(StaticEvalError::InvalidArgumentKind { index: *index });
                }
            }
        }
        let mut expression_sites: BTreeMap<(usize, usize), Vec<ExpressionId>> = BTreeMap::new();
        for (id, expression) in body.expressions.iter() {
            expression_sites.entry((expression.range.start, expression.range.end)).or_default().push(*id);
        }
        for scoped in body.static_iteration_products.values() {
            for (id, expression) in scoped.expressions.iter() {
                let entry = expression_sites.entry((expression.range.start, expression.range.end)).or_default();
                if !entry.contains(id) {
                    entry.push(*id);
                }
            }
        }
        let locals = vec![None; body.local_slots.len()];
        let root_key = StaticApplicationKey::new(body.owner.0.clone(), arguments.iter().copied(), StaticApplicationEnvironmentKey::default());
        let mut active_application_index = BTreeMap::new();
        active_application_index.insert(root_key.clone(), 0);
        Self {
            body: EvaluatorBody::Definition(body),
            values,
            budget,
            static_budget: StaticEvalBudget::default(),
            memo_query_markers: Vec::new(),
            memo_allocation_markers: Vec::new(),
            allocation_state: Some(crate::static_eval::StaticAllocationState::new(
                crate::static_eval::StaticEvaluationRoot::checked_definition(body),
            )),
            cancellation,
            locals,
            canonical_arguments: arguments.to_vec(),
            parameter_values,
            residual_values,
            kinded_arguments,
            residual_kinded_arguments,
            argument_error,
            expression_sites,
            definitions: None,
            constants: None,
            canonical_types: None,
            semantic_tables: None,
            active_applications: vec![root_key.clone()],
            active_application_ranges: vec![None],
            active_application_index,
            application_memo: BTreeMap::new(),
            memo_hits: 0,
            memo_replayed_fuel: 0,
            const_native_fuel: 0,
            current_application_key: Some(root_key.clone()),
            root_result_domain: Some(body.result),
            root_application_key: Some(root_key.clone()),
            inherited_specialization_environment: StaticSpecializationEnvironmentKey::default(),
            inherited_trusted_branch_context: StaticTrustedBranchContext::default(),
            active_branch_proofs: Vec::new(),
            latest_predicate_proof: None,
            predicate_observations: Vec::new(),
            condition_proof_scopes: Vec::new(),
            hierarchy: None,
            declarations: None,
            conformance: None,
            derived_rules: None,
            saved_frames: Vec::new(),
            pending_application_arguments: BTreeMap::new(),
            completed_kinded_result: None,
            completed_residual_result: None,
            trace: Vec::new(),
            residuals: None,
            owned_residuals: None,
            callable_programs: None,
            callable_definitions: None,
            static_call_authority: None,
            callable_frame: None,
            active_calls: BTreeSet::new(),
            call_memo: BTreeMap::new(),
            current_iteration_path: Vec::new(),
            source_eval_lane: if EvaluatorBody::Definition(body).is_value_result() {
                SourceEvalLane::Value
            } else {
                SourceEvalLane::Kinded
            },
            effect_host: None,
            root_call: None,
            root_call_environment: None,
            root_call_evidence: None,
        }
    }

    /// Creates an evaluator directly from a source-independent canonical static program.
    pub fn for_canonical_definition(
        definition: &'a crate::static_definition::StaticDefinition,
        program: &'a crate::static_definition::CanonicalStaticProgram,
        values: &'a mut StaticValueStore,
        budget: &'a mut QueryBudget,
        cancellation: &'a CancellationToken,
        arguments: &[StaticArgument],
    ) -> Self {
        let mut argument_error = canonical_definition_layout_error(definition, program, arguments);
        let locals = match allocate_canonical_locals(program) {
            Ok(locals) => locals,
            Err(error) => {
                argument_error.get_or_insert(error);
                Vec::new()
            }
        };
        let mut kinded_arguments = BTreeMap::new();
        let mut residual_kinded_arguments = BTreeMap::new();
        for (parameter, argument) in definition.signature.parameters.iter().zip(arguments) {
            if parameter.type_parameter_id.is_some() {
                match argument {
                    StaticArgument::Kinded(ty) => {
                        kinded_arguments.insert(parameter.index, *ty);
                    }
                    StaticArgument::Residual(residual) => {
                        residual_kinded_arguments.insert(parameter.index, *residual);
                    }
                    StaticArgument::Value(_) => {}
                }
            }
        }
        let root_key = StaticApplicationKey::new(definition.id.clone(), arguments.iter().copied(), StaticApplicationEnvironmentKey::default());
        let mut active_application_index = BTreeMap::new();
        active_application_index.insert(root_key.clone(), 0);
        Self {
            body: EvaluatorBody::CanonicalDefinition { definition, program },
            values,
            budget,
            static_budget: StaticEvalBudget::default(),
            memo_query_markers: Vec::new(),
            memo_allocation_markers: Vec::new(),
            allocation_state: Some(crate::static_eval::StaticAllocationState::new(
                crate::static_eval::StaticEvaluationRoot::canonical_definition(program),
            )),
            cancellation,
            locals,
            canonical_arguments: arguments.to_vec(),
            parameter_values: BTreeMap::new(),
            residual_values: BTreeMap::new(),
            kinded_arguments,
            residual_kinded_arguments,
            argument_error,
            expression_sites: BTreeMap::new(),
            definitions: None,
            constants: None,
            canonical_types: None,
            semantic_tables: None,
            active_applications: vec![root_key.clone()],
            active_application_ranges: vec![None],
            active_application_index,
            application_memo: BTreeMap::new(),
            memo_hits: 0,
            memo_replayed_fuel: 0,
            const_native_fuel: 0,
            current_application_key: Some(root_key.clone()),
            root_result_domain: Some(definition.signature.result_domain),
            root_application_key: Some(root_key),
            inherited_specialization_environment: StaticSpecializationEnvironmentKey::default(),
            inherited_trusted_branch_context: StaticTrustedBranchContext::default(),
            active_branch_proofs: Vec::new(),
            latest_predicate_proof: None,
            predicate_observations: Vec::new(),
            condition_proof_scopes: Vec::new(),
            hierarchy: None,
            declarations: None,
            conformance: None,
            derived_rules: None,
            saved_frames: Vec::new(),
            pending_application_arguments: BTreeMap::new(),
            completed_kinded_result: None,
            completed_residual_result: None,
            trace: Vec::new(),
            residuals: None,
            owned_residuals: None,
            callable_programs: None,
            callable_definitions: None,
            static_call_authority: None,
            callable_frame: None,
            active_calls: BTreeSet::new(),
            call_memo: BTreeMap::new(),
            current_iteration_path: Vec::new(),
            source_eval_lane: if definition.signature.result_domain.is_kind() {
                SourceEvalLane::Kinded
            } else {
                SourceEvalLane::Value
            },
            effect_host: None,
            root_call: None,
            root_call_environment: None,
            root_call_evidence: None,
        }
    }

    /// Creates an evaluator for a module-owned static constant initializer.
    pub fn for_constant(
        body: &'a CheckedStaticConstantInitializer,
        values: &'a mut StaticValueStore,
        budget: &'a mut QueryBudget,
        cancellation: &'a CancellationToken,
    ) -> Self {
        let mut expression_sites: BTreeMap<(usize, usize), Vec<ExpressionId>> = BTreeMap::new();
        for (id, expression) in body.expressions.iter() {
            expression_sites.entry((expression.range.start, expression.range.end)).or_default().push(*id);
        }
        let locals = vec![None; body.local_slots.len()];
        Self {
            body: EvaluatorBody::Constant(body),
            values,
            budget,
            static_budget: StaticEvalBudget::default(),
            memo_query_markers: Vec::new(),
            memo_allocation_markers: Vec::new(),
            allocation_state: Some(crate::static_eval::StaticAllocationState::new(
                crate::static_eval::StaticEvaluationRoot::static_constant(body),
            )),
            cancellation,
            locals,
            canonical_arguments: Vec::new(),
            parameter_values: BTreeMap::new(),
            residual_values: BTreeMap::new(),
            kinded_arguments: BTreeMap::new(),
            residual_kinded_arguments: BTreeMap::new(),
            argument_error: None,
            expression_sites,
            definitions: None,
            constants: None,
            canonical_types: None,
            semantic_tables: None,
            active_applications: Vec::new(),
            active_application_ranges: Vec::new(),
            active_application_index: BTreeMap::new(),
            application_memo: BTreeMap::new(),
            memo_hits: 0,
            memo_replayed_fuel: 0,
            const_native_fuel: 0,
            current_application_key: None,
            root_result_domain: None,
            root_application_key: None,
            inherited_specialization_environment: StaticSpecializationEnvironmentKey::default(),
            inherited_trusted_branch_context: StaticTrustedBranchContext::default(),
            active_branch_proofs: Vec::new(),
            latest_predicate_proof: None,
            predicate_observations: Vec::new(),
            condition_proof_scopes: Vec::new(),
            hierarchy: None,
            declarations: None,
            conformance: None,
            derived_rules: None,
            saved_frames: Vec::new(),
            pending_application_arguments: BTreeMap::new(),
            completed_kinded_result: None,
            completed_residual_result: None,
            trace: Vec::new(),
            residuals: None,
            owned_residuals: None,
            callable_programs: None,
            callable_definitions: None,
            static_call_authority: None,
            callable_frame: None,
            active_calls: BTreeSet::new(),
            call_memo: BTreeMap::new(),
            current_iteration_path: Vec::new(),
            source_eval_lane: SourceEvalLane::Value,
            effect_host: None,
            root_call: None,
            root_call_environment: None,
            root_call_evidence: None,
        }
    }

    /// Creates an evaluator for one ordinary-checker-approved static
    /// expression, such as a computed Record key.
    pub fn for_checked_expression(
        body: &'a CheckedStaticExpression,
        values: &'a mut StaticValueStore,
        budget: &'a mut QueryBudget,
        cancellation: &'a CancellationToken,
    ) -> Self {
        let mut expression_sites: BTreeMap<(usize, usize), Vec<ExpressionId>> = BTreeMap::new();
        for (id, expression) in body.expressions.iter() {
            expression_sites.entry((expression.range.start, expression.range.end)).or_default().push(*id);
        }
        let locals = vec![None; body.local_slots.len()];
        Self {
            body: EvaluatorBody::Expression(body),
            values,
            budget,
            static_budget: StaticEvalBudget::default(),
            memo_query_markers: Vec::new(),
            memo_allocation_markers: Vec::new(),
            allocation_state: None,
            cancellation,
            locals,
            canonical_arguments: Vec::new(),
            parameter_values: BTreeMap::new(),
            residual_values: BTreeMap::new(),
            kinded_arguments: BTreeMap::new(),
            residual_kinded_arguments: BTreeMap::new(),
            argument_error: None,
            expression_sites,
            definitions: None,
            constants: None,
            canonical_types: None,
            semantic_tables: None,
            active_applications: Vec::new(),
            active_application_ranges: Vec::new(),
            active_application_index: BTreeMap::new(),
            application_memo: BTreeMap::new(),
            memo_hits: 0,
            memo_replayed_fuel: 0,
            const_native_fuel: 0,
            current_application_key: None,
            root_result_domain: None,
            root_application_key: None,
            inherited_specialization_environment: StaticSpecializationEnvironmentKey::default(),
            inherited_trusted_branch_context: StaticTrustedBranchContext::default(),
            active_branch_proofs: Vec::new(),
            latest_predicate_proof: None,
            predicate_observations: Vec::new(),
            condition_proof_scopes: Vec::new(),
            hierarchy: None,
            declarations: None,
            conformance: None,
            derived_rules: None,
            saved_frames: Vec::new(),
            pending_application_arguments: BTreeMap::new(),
            completed_kinded_result: None,
            completed_residual_result: None,
            trace: Vec::new(),
            residuals: None,
            owned_residuals: None,
            callable_programs: None,
            callable_definitions: None,
            static_call_authority: None,
            callable_frame: None,
            active_calls: BTreeSet::new(),
            call_memo: BTreeMap::new(),
            current_iteration_path: Vec::new(),
            source_eval_lane: SourceEvalLane::Value,
            effect_host: None,
            root_call: None,
            root_call_environment: None,
            root_call_evidence: None,
        }
    }

    /// Attaches an ambient specialization environment for residual evaluation.
    /// Sets the root static-execution limits independently of query limits.
    pub fn with_static_limits(mut self, limits: StaticEvalLimits) -> Self {
        self.static_budget = StaticEvalBudget::new(limits);
        self
    }

    /// Returns cumulative guest-execution usage for this evaluation.
    pub fn static_usage(&self) -> StaticEvalUsage {
        self.static_budget.usage()
    }

    /// Returns execution usage and selected cost attribution counters.
    pub fn static_metrics(&self) -> StaticEvalMetrics {
        StaticEvalMetrics {
            usage: self.static_budget.usage(),
            memo_hits: self.memo_hits,
            memo_replayed_fuel: self.memo_replayed_fuel,
            const_native_fuel: self.const_native_fuel,
        }
    }

    /// Attaches durable identity supplied by the owning evaluation query.
    /// Nested evaluators share this allocation sequence with their parent.
    pub fn with_evaluation_root(mut self, root: crate::static_eval::StaticEvaluationRoot) -> Self {
        self.allocation_state = Some(crate::static_eval::StaticAllocationState::new(root));
        self
    }

    pub fn with_specialization_environment(self, environment: StaticSpecializationEnvironmentKey) -> Self {
        self.with_specialization_context(environment, StaticTrustedBranchContext::default())
    }

    pub fn take_application_memo(&mut self) -> BTreeMap<StaticApplicationMemoKey, StaticMemoEntry<StaticMemoResult>> {
        std::mem::take(&mut self.application_memo)
    }

    pub fn with_application_memo(mut self, memo: BTreeMap<StaticApplicationMemoKey, StaticMemoEntry<StaticMemoResult>>) -> Self {
        self.application_memo = memo;
        self
    }

    pub(crate) fn with_specialization_context(mut self, environment: StaticSpecializationEnvironmentKey, trusted_context: StaticTrustedBranchContext) -> Self {
        let identity = environment
            .application_identity_projection()
            .with_trusted_branch_context(trusted_context.clone());
        if let Some(mut key) = self.current_application_key.take() {
            let old_key = key.clone();
            key.environment = identity.clone();
            if let Some(index) = self.active_application_index.remove(&old_key) {
                if let Some(active) = self.active_applications.get_mut(index) {
                    *active = key.clone();
                }
                self.active_application_index.insert(key.clone(), index);
            }
            self.current_application_key = Some(key);
        }
        if let Some(key) = &mut self.root_application_key {
            key.environment = identity;
        }
        self.inherited_specialization_environment = environment;
        self.inherited_trusted_branch_context = trusted_context;
        self
    }

    /// Supplies the snapshot's evaluated static constants for constant-read evaluation.
    /// Supplies the executable programs of static-callable bodies. Without
    /// them every call to a Telos-bodied callable blocks.
    /// Attaches the effect host of one privileged attribute hook. Context
    /// operations reached by this evaluation are staged on `host`; call
    /// memoization is disabled for the whole evaluation.
    pub fn with_attribute_effect_host(mut self, host: &'a mut (dyn crate::attribute_context::AttributeEffectHost + 'a)) -> Self {
        self.effect_host = Some(host);
        self
    }

    /// Replaces the body's root work by one compiler-issued call. The body
    /// still supplies the module scope; only `call` executes.
    pub fn with_root_call(mut self, call: StaticRootCall) -> Self {
        self.root_call = Some(call);
        self
    }

    pub fn with_callable_programs(mut self, programs: &'a crate::static_callable::StaticCallableProgramTable) -> Self {
        self.callable_programs = Some(programs);
        self
    }

    /// Supplies a definition lookup for callables to resolve covering substitutions.
    pub fn with_callable_definitions(
        mut self,
        definitions: &'a dyn Fn(&crate::identity::CallableId) -> Option<&'a crate::impls::EffectiveCallableDefinition>,
    ) -> Self {
        self.callable_definitions = Some(definitions);
        self
    }

    /// Applies the source package's authorization rule to each checked call
    /// target before static native or body execution.
    pub fn with_static_call_authority(
        mut self,
        origin: &'a crate::identity::ModuleId,
        authority: &'a dyn Fn(&crate::identity::ModuleId, &crate::identity::CallableId) -> bool,
    ) -> Self {
        self.static_call_authority = Some((origin, authority));
        self
    }

    pub fn with_static_constants(mut self, constants: &'a StaticConstantTable) -> Self {
        self.constants = Some(constants);
        self
    }

    /// Supplies the snapshot's checked static definitions for exact-target
    /// application evaluation. The default constructor remains useful for a
    /// single body that contains no static applications.
    pub fn with_static_definitions(mut self, definitions: &'a StaticDefinitionTable) -> Self {
        self.definitions = Some(definitions);
        self
    }

    /// Supplies canonical snapshot tables used by exact checked constructor
    /// products. The evaluator never resolves constructor names itself.
    pub fn with_semantic_tables(
        mut self,
        types: &'a crate::types::store::TypeStore,
        data: &'a crate::data_semantics::DataSemanticTable,
        enums: &'a crate::enum_semantics::EnumSemanticTable,
    ) -> Self {
        self.canonical_types = Some(EvaluatorTypeStore::Snapshot(types));
        self.semantic_tables = Some((data, enums));
        self
    }

    /// Supplies the mutable session-owned canonical TypeStore and semantic
    /// constructor tables for workspace evaluation. The caller must obtain the
    /// store through the session's copy-on-write boundary before evaluation.
    pub fn with_semantic_tables_mut(
        mut self,
        types: &'a mut crate::types::store::TypeStore,
        data: &'a crate::data_semantics::DataSemanticTable,
        enums: &'a crate::enum_semantics::EnumSemanticTable,
    ) -> Self {
        self.canonical_types = Some(EvaluatorTypeStore::Session(types));
        self.semantic_tables = Some((data, enums));
        self
    }

    /// Supplies the immutable canonical TypeStore needed for checked kinded
    /// application arguments and TypeForm results.
    pub fn with_type_store(mut self, types: &'a crate::types::store::TypeStore) -> Self {
        self.canonical_types = Some(EvaluatorTypeStore::Snapshot(types));
        self
    }

    /// Supplies the active session's canonical TypeStore for checked kinded
    /// application arguments and recursively specialized TypeForm results.
    /// Use only while holding the session's exclusive mutable/COW borrow.
    pub fn with_type_store_mut(mut self, types: &'a mut crate::types::store::TypeStore) -> Self {
        self.canonical_types = Some(EvaluatorTypeStore::Session(types));
        self
    }

    /// Supplies the type hierarchy for subtype relations and proof predicates.
    pub fn with_hierarchy(mut self, hierarchy: &'a dyn TypeHierarchy) -> Self {
        self.hierarchy = Some(hierarchy);
        self
    }

    /// Supplies declaration authority independently of conformance solving.
    /// Early static formation may use canonical type values before the
    /// workspace has published its conformance indexes.
    pub fn with_declarations(mut self, declarations: &'a crate::declarations::DeclarationTypeTable) -> Self {
        self.declarations = Some(declarations);
        self
    }

    /// Supplies conformance indexes and trait declarations for user-defined Conforms proof predicates.
    pub fn with_conformance(
        mut self,
        conformance_index: &'a crate::impls::ConformanceIndex,
        witness_plans: &'a crate::impls::ConformanceWitnessPlans,
        trait_surfaces: &'a crate::traits::TraitSurfaceTable,
        declarations: &'a crate::declarations::DeclarationTypeTable,
    ) -> Self {
        self.declarations = Some(declarations);
        self.conformance = Some((conformance_index, witness_plans, trait_surfaces, declarations));
        self
    }

    /// Supplies the guarded-rule discovery provider. An empty index is
    /// authoritative; omitting the provider is not an empty search.
    pub fn with_derived_rules(mut self, rules: &'a crate::derived_conformance::DerivedConformanceRuleIndex) -> Self {
        self.derived_rules = Some(rules);
        self
    }

    /// Supplies an external residual store for accumulating residual nodes.
    pub fn with_residuals(mut self, residuals: &'a mut StaticResidualStore) -> Self {
        self.residuals = Some(residuals);
        self
    }

    /// Returns a mutable reference to the residual store, creating an internal one if needed.
    pub fn residuals_mut(&mut self) -> &mut StaticResidualStore {
        if let Some(ref mut r) = self.residuals {
            r
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        }
    }

    /// Returns an immutable reference to the active residual store, if allocated.
    pub fn residuals(&self) -> Option<&StaticResidualStore> {
        if let Some(ref r) = self.residuals {
            Some(r)
        } else {
            self.owned_residuals.as_ref()
        }
    }

    pub fn take_residuals(&mut self) -> Option<StaticResidualStore> {
        self.owned_residuals.take()
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    pub(crate) fn charge_step(&mut self) -> Result<(), Stop> {
        self.budget.charge_step().map_err(Stop::Budget)
    }

    pub(crate) fn intern_bool(&mut self, value: bool) -> StaticValueRef {
        self.values.intern_bool(value)
    }

    pub(crate) fn inherited_specialization_environment(&self) -> &StaticSpecializationEnvironmentKey {
        &self.inherited_specialization_environment
    }

    pub(crate) fn is_open_type(&self, ty: TypeId) -> Result<bool, Stop> {
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        Ok(self.is_open_type_term(ty, types))
    }

    pub(crate) fn compose_specialization_environment(
        &mut self,
        base: &StaticSpecializationEnvironmentKey,
        supplied: &StaticSpecializationEnvironmentKey,
    ) -> Result<StaticSpecializationEnvironmentKey, Stop> {
        let base_formal_bindings = self.formal_type_bindings(base)?;
        let supplied_formal_bindings = self.formal_type_bindings(supplied)?;
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        for (parameter, ty, expected_kind) in base_formal_bindings.iter().chain(&supplied_formal_bindings) {
            if ty.index() >= types.len() || types.type_parameter(*parameter).kind != *expected_kind || types.kind_of(*ty) != *expected_kind {
                return Err(Stop::from(
                    crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                ));
            }
        }
        let base = base.with_additional_type_bindings(base_formal_bindings.into_iter().map(|(parameter, ty, _)| (parameter, ty)));
        let supplied = supplied.with_additional_type_bindings(supplied_formal_bindings.into_iter().map(|(parameter, ty, _)| (parameter, ty)));
        let composed = base
            .compose_with_supplied(&supplied, types, self.budget, self.cancellation)
            .map_err(Stop::from)?;
        let substitution = composed.substitution_closure(types).map_err(Stop::from)?;
        let trusted = self.inherited_trusted_branch_context.substitute(&substitution, types).map_err(Stop::from)?;
        self.inherited_trusted_branch_context = self.validate_trusted_branch_context(trusted, &composed)?;
        Ok(composed)
    }

    fn validate_trusted_branch_context(
        &mut self,
        context: StaticTrustedBranchContext,
        environment: &StaticSpecializationEnvironmentKey,
    ) -> Result<StaticTrustedBranchContext, Stop> {
        let old_environment = std::mem::replace(&mut self.inherited_specialization_environment, environment.clone());
        let old_context = std::mem::take(&mut self.inherited_trusted_branch_context);
        let old_active_proofs = std::mem::take(&mut self.active_branch_proofs);
        let result = (|| {
            let Some(mut types) = evaluator_type_store_ref(&self.canonical_types).cloned() else {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            };
            let mut retained = Vec::new();
            for fact in context.constraints() {
                match fact {
                    CanonicalStaticProofFact::Equal(left, right) => {
                        let left = self.resolve_type_term(*left, &types);
                        let right = self.resolve_type_term(*right, &types);
                        // Open equalities are retained symbolically. Closed equalities
                        // must still be proved before joining the trusted context.
                        if self.is_open_type_term(left, &types)
                            || self.is_open_type_term(right, &types)
                            || self.prove_closed_equivalence(left, right, &mut types)?
                        {
                            retained.push(fact.clone());
                        }
                    }
                    CanonicalStaticProofFact::Subtype { lower, upper } => {
                        let lower = self.resolve_type_term(*lower, &types);
                        let upper = self.resolve_type_term(*upper, &types);
                        if self.is_open_type_term(lower, &types) || self.is_open_type_term(upper, &types) {
                            retained.push(fact.clone());
                            continue;
                        }
                        let Some(hierarchy) = self.hierarchy else {
                            continue;
                        };
                        let mut local_types = types.clone();
                        match check_subtype_bounded(&mut local_types, hierarchy, lower, upper, self.budget, self.cancellation) {
                            RelationOutcome::Proven { .. } => retained.push(fact.clone()),
                            RelationOutcome::Cancelled => return Err(Stop::Cancelled),
                            RelationOutcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                            RelationOutcome::Blocked(_) | RelationOutcome::InternalFailure(_) => {}
                            RelationOutcome::Refuted(_) | RelationOutcome::DynamicBoundary(_) => {}
                        }
                    }
                    // Conformance refinements are currently not produced by
                    // branch matching. Keep them only while they remain open.
                    CanonicalStaticProofFact::Conforms { key } => {
                        let open_subject = match key.subject {
                            TypeTerm::Canonical(ty) => self.is_open_type_term(self.resolve_type_term(ty, &types), &types),
                            TypeTerm::Infer(_) => true,
                            TypeTerm::SelfType(_) => true,
                        };
                        let open_argument = key
                            .trait_ref
                            .arguments
                            .iter()
                            .any(|ty| self.is_open_type_term(self.resolve_type_term(*ty, &types), &types));
                        if open_subject || open_argument {
                            retained.push(fact.clone());
                        }
                    }
                }
            }
            Ok(StaticTrustedBranchContext::from_parts(context.type_bindings().to_vec(), retained))
        })();
        self.inherited_specialization_environment = old_environment;
        self.inherited_trusted_branch_context = old_context;
        self.active_branch_proofs = old_active_proofs;
        result
    }

    fn prove_closed_equivalence(&mut self, left: TypeId, right: TypeId, types: &mut crate::types::store::TypeStore) -> Result<bool, Stop> {
        let evidence = self.active_generic_evidence(types);
        let (conformance_index, witness_plans, trait_surfaces, declarations) = match self.conformance {
            Some((index, plans, surfaces, declarations)) => (Some(index), Some(plans), Some(surfaces), Some(declarations)),
            None => (None, None, None, None),
        };
        let mut proof_context = ConformanceProofContext::new(
            Some(&evidence),
            conformance_index,
            witness_plans,
            trait_surfaces,
            declarations,
            self.hierarchy,
            Some(types),
        )
        .with_derived_rules(self.derived_rules)
        .with_budget_and_cancellation(*self.budget, self.cancellation.clone());
        let proof = prove_constraint(
            &GenericConstraint::Equivalent {
                left: TypeTerm::from(left),
                right: TypeTerm::from(right),
            },
            &TypeSubstitution::new(),
            &mut proof_context,
        );
        *self.budget = proof_context.budget;
        match proof {
            GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven) => Ok(true),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::NotProven | GenericEquivalenceProof::Ambiguous) => Ok(false),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::Blocked(reason)) => Err(Stop::Blocked(reason)),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::Dynamic(obligation)) => Err(Stop::Dynamic(obligation)),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::Recursive) => Err(Stop::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint)),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::Cancelled) => Err(Stop::Cancelled),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::BudgetExceeded(report)) => Err(Stop::Budget(report)),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::InternalFailure(_)) => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn formal_type_bindings(&self, environment: &StaticSpecializationEnvironmentKey) -> Result<Vec<(crate::types::id::TypeParameterId, TypeId, KindId)>, Stop> {
        let mut bindings = Vec::new();
        for (formal, argument) in environment.argument_bindings() {
            if let Some(product) = self.definitions.and_then(|definitions| definitions.get(&formal.owner)) {
                let Some(parameter) = product.definition.signature.parameters.get(formal.index as usize) else {
                    return Err(Stop::from(
                        crate::static_eval::application::StaticSpecializationEnvironmentError::MalformedEnvironment,
                    ));
                };
                if parameter.index != formal.index || parameter.domain != formal.domain {
                    return Err(Stop::from(
                        crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                    ));
                }
                match (parameter.domain, parameter.type_parameter_id, *argument) {
                    (StaticValueDomain::Kind(kind), Some(type_parameter), StaticSpecializationArgument::Kinded(ty)) => {
                        bindings.push((type_parameter, ty, kind));
                    }
                    (StaticValueDomain::ValueType(_), None, StaticSpecializationArgument::Value(_)) => {}
                    _ => {
                        return Err(Stop::from(
                            crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                        ));
                    }
                }
                continue;
            }

            let EvaluatorBody::Definition(body) = self.body else {
                continue;
            };
            if body.owner.0 != formal.owner {
                continue;
            }
            match (body.kinded_parameters.get(&formal.index), formal.domain, *argument) {
                (Some(parameter), StaticValueDomain::Kind(kind), StaticSpecializationArgument::Kinded(ty)) => {
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if types.type_parameter(*parameter).kind != kind {
                        return Err(Stop::from(
                            crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                        ));
                    }
                    bindings.push((*parameter, ty, kind));
                }
                (None, StaticValueDomain::ValueType(_), StaticSpecializationArgument::Value(_)) => {}
                _ => {
                    return Err(Stop::from(
                        crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                    ));
                }
            }
        }
        Ok(bindings)
    }

    pub(crate) fn substitute_specialization_type(&mut self, ty: TypeId, environment: &StaticSpecializationEnvironmentKey) -> Result<TypeId, Stop> {
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if ty.index() >= types.len() {
            return Err(Stop::from(
                crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
            ));
        }
        let subst = environment.substitution_closure(types)?;
        let specialized = subst
            .try_apply(types, ty)
            .map_err(|_| Stop::from(crate::static_eval::application::StaticSpecializationEnvironmentError::UnsupportedCanonicalSubstitution))?;
        if specialized.index() >= types.len() {
            return Err(Stop::from(
                crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
            ));
        }
        Ok(specialized)
    }

    pub(crate) fn substitute_specialization_domain(
        &mut self,
        domain: StaticValueDomain,
        environment: &StaticSpecializationEnvironmentKey,
    ) -> Result<(StaticValueDomain, bool), Stop> {
        let specialized = match domain {
            StaticValueDomain::Kind(kind) => StaticValueDomain::Kind(kind),
            StaticValueDomain::ValueType(ty) => {
                let ty = self.substitute_specialization_type(ty, environment)?;
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if ty.index() >= types.len() || types.kind_of(ty) != KindId::TYPE {
                    return Err(Stop::from(
                        crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                    ));
                }
                StaticValueDomain::ValueType(ty)
            }
        };
        Ok((specialized, specialized != domain))
    }

    pub(crate) fn validate_specialization_argument(
        &mut self,
        domain: StaticValueDomain,
        argument: StaticSpecializationArgument,
    ) -> Result<StaticEvalTerm, Stop> {
        match (domain, argument) {
            (StaticValueDomain::Kind(expected), StaticSpecializationArgument::Kinded(ty)) => {
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if ty.index() >= types.len() || types.kind_of(ty) != expected {
                    return Err(Stop::from(
                        crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                    ));
                }
                Ok(StaticEvalTerm::Kinded(ty))
            }
            (StaticValueDomain::ValueType(_), StaticSpecializationArgument::Value(value)) => {
                if value.store_id() != self.values.id() {
                    return Err(Stop::from(
                        crate::static_eval::application::StaticSpecializationEnvironmentError::ForeignStaticValueStore,
                    ));
                }
                self.values.get(value).map_err(Stop::from)?;
                if let StaticValueDomain::ValueType(expected) = domain {
                    self.validate_specialization_value_type(value, expected)?;
                }
                Ok(StaticEvalTerm::Value(value))
            }
            _ => Err(Stop::from(
                crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
            )),
        }
    }

    fn validate_specialization_value_type(&mut self, value: StaticValueRef, expected: TypeId) -> Result<(), Stop> {
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let actual = if let Some((data, enums)) = self.semantic_tables {
            self.values.static_value_type(value, types, data, enums).map_err(Stop::from)?
        } else {
            match self.values.domain_of(value, types).map_err(Stop::from)? {
                StaticValueDomain::ValueType(actual) => actual,
                StaticValueDomain::Kind(_) => {
                    return Err(Stop::from(
                        crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                    ));
                }
            }
        };
        if actual == expected {
            return Ok(());
        }
        let Some(hierarchy) = self.hierarchy else {
            return Err(Stop::from(
                crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
            ));
        };
        let actual = crate::types::evidence::TypeKnowledge::established(actual, crate::types::evidence::EvidenceOrigin::ContextualDerivation);
        match crate::types::relation::check_knowledge_against_type_bounded(types, hierarchy, &actual, expected, self.budget, self.cancellation) {
            RelationOutcome::Proven { .. } => Ok(()),
            RelationOutcome::Refuted(_) => Err(Stop::from(
                crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
            )),
            RelationOutcome::Blocked(reason) => Err(Stop::Blocked(reason)),
            RelationOutcome::DynamicBoundary(obligation) => Err(Stop::Dynamic(obligation)),
            RelationOutcome::Cancelled => Err(Stop::Cancelled),
            RelationOutcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
            RelationOutcome::InternalFailure(_) => Err(Stop::from(
                crate::static_eval::application::StaticSpecializationEnvironmentError::UnsupportedCanonicalSubstitution,
            )),
        }
    }

    pub(crate) fn validate_specialized_result(&mut self, result: StaticEvalTerm, expected_domain: StaticValueDomain) -> Result<StaticEvalTerm, Stop> {
        let invalid_domain = || Stop::invalid(StaticEvalError::InvalidResultDomain);
        match result {
            StaticEvalTerm::Value(value) => {
                self.validate_static_value_reference(value)?;
                match expected_domain {
                    StaticValueDomain::Kind(expected) => {
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if self.values.domain_of(value, types).map_err(Stop::from)? != StaticValueDomain::Kind(expected) {
                            return Err(invalid_domain());
                        }
                    }
                    StaticValueDomain::ValueType(expected) => {
                        self.validate_specialization_value_type(value, expected).map_err(|error| match error {
                            Stop::Invalid(StaticEvalError::SpecializationEnvironment(
                                crate::static_eval::application::StaticSpecializationEnvironmentError::ArgumentDomainMismatch,
                            )) => invalid_domain(),
                            other => other,
                        })?;
                    }
                }
                Ok(StaticEvalTerm::Value(value))
            }
            StaticEvalTerm::Kinded(ty) => {
                let StaticValueDomain::Kind(expected) = expected_domain else {
                    return Err(invalid_domain());
                };
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if ty.index() >= types.len() || types.kind_of(ty) != expected {
                    return Err(invalid_domain());
                }
                Ok(StaticEvalTerm::Kinded(ty))
            }
            StaticEvalTerm::Residual(residual) => {
                if self.residual_result_domain(residual)? != expected_domain {
                    return Err(invalid_domain());
                }
                Ok(StaticEvalTerm::Residual(residual))
            }
        }
    }

    pub(crate) fn validate_static_value_reference(&self, value: StaticValueRef) -> Result<(), Stop> {
        if value.store_id() != self.values.id() {
            return Err(Stop::from(
                crate::static_eval::application::StaticSpecializationEnvironmentError::ForeignStaticValueStore,
            ));
        }
        self.values.get(value).map_err(Stop::from)?;
        Ok(())
    }

    pub(crate) fn static_symbol_spelling(&self, value: StaticValueRef) -> Result<Option<Box<str>>, Stop> {
        let StaticValueData::Symbol(symbol) = self.values.get(value).map_err(Stop::from)? else {
            return Ok(None);
        };
        Ok(self.values.get_symbol(*symbol).map(Into::into))
    }

    fn take_completed_term(&mut self, stack: &mut Vec<StaticValueRef>) -> Result<StaticEvalTerm, Stop> {
        if let Some(residual) = self.completed_residual_result.take() {
            return Ok(StaticEvalTerm::Residual(residual));
        }
        if let Some(ty) = self.completed_kinded_result.take() {
            return Ok(StaticEvalTerm::Value(self.intern_kinded_static_value(ty)?));
        }
        stack
            .pop()
            .map(StaticEvalTerm::Value)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))
    }

    fn reserve_tuple_label(accumulator: &TupleEvalAccumulator, label: Option<&str>) -> Result<(), Stop> {
        let Some(label) = label else {
            return Ok(());
        };
        if accumulator.seen_labels.iter().any(|existing| existing.as_ref() == label) {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(())
    }

    fn append_tuple_positional(accumulator: &mut TupleEvalAccumulator, term: StaticEvalTerm) {
        if let StaticEvalTerm::Value(value) = term {
            if !accumulator.symbolic {
                accumulator.positionals.push(value);
            }
        } else {
            accumulator.symbolic = true;
        }
        accumulator.entries.push(StaticResidualTupleEntry::Positional(term));
    }

    fn append_tuple_labeled_term(
        accumulator: &mut TupleEvalAccumulator,
        exact_label: Option<Box<str>>,
        dynamic_label: Option<StaticEvalTerm>,
        value: StaticEvalTerm,
    ) -> Result<(), Stop> {
        Self::reserve_tuple_label(accumulator, exact_label.as_deref())?;
        if let Some(label) = exact_label {
            accumulator.seen_labels.push(label.clone());
            if let StaticEvalTerm::Value(val) = value {
                if !accumulator.symbolic {
                    accumulator.labeled.push((label.clone(), val));
                }
            } else {
                accumulator.symbolic = true;
            }
            accumulator.entries.push(StaticResidualTupleEntry::FixedLabel { label, value });
        } else if let Some(label) = dynamic_label {
            accumulator.symbolic = true;
            accumulator.entries.push(StaticResidualTupleEntry::ComputedLabel { label, value });
        } else {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(())
    }

    fn append_tuple_expansion(
        &mut self,
        accumulator: &mut TupleEvalAccumulator,
        mode: telos_ast::ast::ExpansionMode,
        admission: &TupleExpansionAdmission,
        term: StaticEvalTerm,
    ) -> Result<(), Stop> {
        let include_pos = matches!(mode, telos_ast::ast::ExpansionMode::Positional | telos_ast::ast::ExpansionMode::Complete);
        let include_lab = matches!(mode, telos_ast::ast::ExpansionMode::Labeled | telos_ast::ast::ExpansionMode::Complete);

        match term {
            StaticEvalTerm::Kinded(_) => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
            StaticEvalTerm::Value(value) => {
                let data = self.values.get(value).map_err(Stop::from)?.clone();
                match (admission, data) {
                    (TupleExpansionAdmission::Tuple, StaticValueData::Tuple(tuple_id)) => {
                        if include_pos {
                            for v in self.values.tuple_positionals(tuple_id).map_err(Stop::from)? {
                                Self::append_tuple_positional(accumulator, StaticEvalTerm::Value(v));
                            }
                        }
                        if include_lab {
                            for (symbol, value) in self.values.tuple_labeled(tuple_id).map_err(Stop::from)? {
                                let spelling = self
                                    .values
                                    .get_symbol(symbol)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                Self::append_tuple_labeled_term(accumulator, Some(spelling.into()), None, StaticEvalTerm::Value(value))?;
                            }
                        }
                        Ok(())
                    }
                    (TupleExpansionAdmission::LegacyPack, StaticValueData::Pack(pack_id)) => {
                        if include_pos {
                            for v in self.values.pack_positionals(pack_id).map_err(Stop::from)?.iter().copied() {
                                Self::append_tuple_positional(accumulator, StaticEvalTerm::Value(v));
                            }
                        }
                        if include_lab {
                            for (symbol, value) in self.values.pack_labeled(pack_id).map_err(Stop::from)? {
                                let spelling = self
                                    .values
                                    .get_symbol(symbol)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                Self::append_tuple_labeled_term(accumulator, Some(spelling.into()), None, StaticEvalTerm::Value(value))?;
                            }
                        }
                        Ok(())
                    }
                    (TupleExpansionAdmission::Record, StaticValueData::Record(record_id)) => {
                        if !include_lab {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        let fields = self.values.get_record(record_id).map_err(Stop::from)?.to_vec();
                        for field in fields {
                            let FieldKey::Symbol(label) = field.key else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            Self::append_tuple_labeled_term(accumulator, Some(label.as_ref().into()), None, StaticEvalTerm::Value(field.value))?;
                        }
                        Ok(())
                    }
                    (TupleExpansionAdmission::Iteration { .. }, StaticValueData::Sequence(sequence_id)) if include_pos && !include_lab => {
                        let sequence = self.values.get_sequence(sequence_id).map_err(Stop::from)?;
                        for v in sequence.elements().iter().copied() {
                            Self::append_tuple_positional(accumulator, StaticEvalTerm::Value(v));
                        }
                        Ok(())
                    }
                    (TupleExpansionAdmission::Iteration { .. }, StaticValueData::Tuple(tuple_id)) if include_pos && !include_lab => {
                        let pos = self.values.tuple_positionals(tuple_id).map_err(Stop::from)?;
                        let lab = self.values.tuple_labeled_values(tuple_id).map_err(Stop::from)?;
                        for v in pos.into_iter().chain(lab) {
                            Self::append_tuple_positional(accumulator, StaticEvalTerm::Value(v));
                        }
                        Ok(())
                    }
                    (TupleExpansionAdmission::Iteration { .. }, StaticValueData::Pack(pack_id)) if include_pos && !include_lab => {
                        let positionals = self.values.pack_positionals(pack_id).map_err(Stop::from)?.to_vec();
                        let labeled_values = self
                            .values
                            .pack_labeled(pack_id)
                            .map_err(Stop::from)?
                            .into_iter()
                            .map(|(_, value)| value)
                            .collect::<Vec<_>>();
                        for v in positionals.into_iter().chain(labeled_values) {
                            Self::append_tuple_positional(accumulator, StaticEvalTerm::Value(v));
                        }
                        Ok(())
                    }
                    (TupleExpansionAdmission::Iteration { .. }, StaticValueData::Unit) if include_pos && !include_lab => Ok(()),
                    // Map values do not yet have a canonical static-value representation.
                    (TupleExpansionAdmission::Map, _) => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                }
            }
            StaticEvalTerm::Residual(reference) => {
                let residual = self
                    .residuals()
                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    .get(reference)
                    .map_err(Stop::from)?
                    .clone();
                match (admission, residual) {
                    (TupleExpansionAdmission::Tuple, StaticResidualData::Tuple { entries, .. }) => {
                        for entry in entries.into_vec() {
                            match entry {
                                StaticResidualTupleEntry::Positional(term) => {
                                    if include_pos {
                                        Self::append_tuple_positional(accumulator, term);
                                    }
                                }
                                StaticResidualTupleEntry::FixedLabel { label, value } => {
                                    if include_lab {
                                        Self::append_tuple_labeled_term(accumulator, Some(label), None, value)?;
                                    }
                                }
                                StaticResidualTupleEntry::ComputedLabel { label, value } => {
                                    if include_lab {
                                        Self::append_tuple_labeled_term(accumulator, None, Some(label), value)?;
                                    }
                                }
                                StaticResidualTupleEntry::Expand { mode: inner_mode, operand } => {
                                    let effective = match (mode, inner_mode) {
                                        (telos_ast::ast::ExpansionMode::Complete, m) => Some(m),
                                        (m, telos_ast::ast::ExpansionMode::Complete) => Some(m),
                                        (a, b) if a == b => Some(a),
                                        _ => None,
                                    };
                                    if let Some(effective_mode) = effective {
                                        accumulator.symbolic = true;
                                        accumulator.entries.push(StaticResidualTupleEntry::Expand { mode: effective_mode, operand });
                                    }
                                }
                            }
                        }
                        Ok(())
                    }
                    (
                        TupleExpansionAdmission::LegacyPack,
                        StaticResidualData::Pack {
                            positionals,
                            labels,
                            labeled_values,
                            ..
                        },
                    ) => {
                        if include_pos {
                            for term in positionals.into_vec() {
                                Self::append_tuple_positional(accumulator, term);
                            }
                        }
                        if include_lab {
                            for (label, value) in labels.into_vec().into_iter().zip(labeled_values.into_vec()) {
                                Self::append_tuple_labeled_term(accumulator, Some(label), None, value)?;
                            }
                        }
                        Ok(())
                    }
                    (TupleExpansionAdmission::Record, StaticResidualData::Record { fields, .. }) if include_lab => {
                        for (key, value) in fields.into_vec() {
                            let FieldKey::Symbol(label) = key else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            Self::append_tuple_labeled_term(accumulator, Some(label.as_ref().into()), None, value)?;
                        }
                        Ok(())
                    }
                    _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                }
            }
        }
    }

    pub(crate) fn substitute_proof_goal(
        &mut self,
        goal: &ProofPredicateGoal,
        env: &StaticSpecializationEnvironmentKey,
    ) -> Result<(ProofPredicateGoal, bool), Stop> {
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let subst = env.substitution_closure(types)?;
        crate::static_eval::specialize::substitute_proof_goal(goal, &subst, types).map_err(Stop::from)
    }

    pub(crate) fn substitute_member_projection(
        &mut self,
        projection: &MemberProjection,
        env: &StaticSpecializationEnvironmentKey,
    ) -> Result<(MemberProjection, bool), Stop> {
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let subst = env.substitution_closure(types)?;
        crate::static_eval::specialize::substitute_member_projection(projection, &subst, types).map_err(Stop::from)
    }

    pub(crate) fn evaluate_proof_predicate_with_environment(
        &mut self,
        goal: &ProofPredicateGoal,
        result_type: TypeId,
        environment: StaticSpecializationEnvironmentKey,
    ) -> Result<bool, Stop> {
        let prev_env = std::mem::replace(&mut self.inherited_specialization_environment, environment);
        let result = self.evaluate_proof_predicate(goal, result_type);
        self.inherited_specialization_environment = prev_env;
        result
    }

    pub(crate) fn project_member_with_environment(
        &mut self,
        projection: &MemberProjection,
        environment: StaticSpecializationEnvironmentKey,
    ) -> Result<crate::member_projection::StaticMemberProjectionOutcome, Stop> {
        let prev_env = std::mem::replace(&mut self.inherited_specialization_environment, environment);
        let result = self.project_checked_member(projection);
        self.inherited_specialization_environment = prev_env;
        result
    }

    pub(crate) fn intern_applied_residual(
        &mut self,
        application: StaticResidualApplication,
        result_domain: StaticValueDomain,
    ) -> Result<StaticResidualRef, Stop> {
        let trusted_context = self.capture_trusted_branch_context();
        self.intern_applied_residual_with_context(application, result_domain, trusted_context)
    }

    fn intern_applied_residual_with_context(
        &mut self,
        application: StaticResidualApplication,
        result_domain: StaticValueDomain,
        trusted_context: StaticTrustedBranchContext,
    ) -> Result<StaticResidualRef, Stop> {
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(StaticResidualData::Apply { application, result_domain }, trusted_context, budget)
            .map_err(Stop::from)
    }

    pub(crate) fn intern_parameter_residual_node(&mut self, parameter: StaticResidualParameter) -> Result<StaticResidualRef, Stop> {
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store.parameter(parameter, budget).map_err(Stop::from)
    }

    #[allow(dead_code)]
    pub(crate) fn intern_tuple_residual_node(&mut self, elements: Box<[StaticEvalTerm]>, result_type: TypeId) -> Result<StaticResidualRef, Stop> {
        let entries = elements
            .into_vec()
            .into_iter()
            .map(StaticResidualTupleEntry::Positional)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        self.intern_tuple_residual_entries(entries, result_type)
    }

    pub(crate) fn intern_tuple_residual_entries(&mut self, entries: Box<[StaticResidualTupleEntry]>, result_type: TypeId) -> Result<StaticResidualRef, Stop> {
        let trusted_context = self.capture_trusted_branch_context();
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(StaticResidualData::Tuple { entries, result_type }, trusted_context, budget)
            .map_err(Stop::from)
    }

    #[allow(dead_code)]
    pub(crate) fn intern_tuple_static_values(&mut self, elements: Vec<StaticValueRef>) -> Result<StaticValueRef, Stop> {
        self.intern_tuple_static_lanes(elements, Vec::new())
    }

    fn evaluate_static_tuple_call(
        &self,
        receiver: &'a Expr,
        arg: &'a Expr,
        obs: &crate::core_surface::tuple_calls::TupleAtSourceObservation,
        work: &mut Vec<Work<'a>>,
    ) -> Result<bool, Stop> {
        use crate::core_surface::tuple_calls::CanonicalTupleCallOperation as Op;
        let op = obs.contract().operation();
        match op {
            Op::RangeSlice => {
                work.push(Work::FinishStaticTupleSlice);
                work.push(Work::Evaluate(arg));
                work.push(Work::Evaluate(receiver));
                Ok(true)
            }
            Op::RaisingIntegerLookup | Op::RaisingSymbolLookup | Op::SafeIntegerLookup | Op::SafeSymbolLookup => {
                let option_result = match op {
                    Op::SafeIntegerLookup | Op::SafeSymbolLookup => obs.result().and_then(|o| match o {
                        crate::types::tuple_calculus::Observation::Resolved(r) => Some(r.result()),
                        _ => None,
                    }),
                    _ => None,
                };
                work.push(Work::FinishStaticTupleLookup { operation: op, option_result });
                work.push(Work::Evaluate(arg));
                work.push(Work::Evaluate(receiver));
                Ok(true)
            }
        }
    }

    fn build_static_tuple_option_result(&mut self, result_type: TypeId, payload: Option<StaticValueRef>) -> Result<StaticValueRef, Stop> {
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let Some((option_decl, arguments)) = types.applied_nominal_parts(result_type) else {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        };
        if option_decl != crate::core_surface::CoreDeclarationIds::default().option || arguments.len() != 1 {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let selector = telos_common::selector::Selector::try_decode_exact(if payload.is_some() { "Some(_)" } else { "None" })
            .map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let variant = crate::identity::VariantId::new(option_decl, selector);
        let fields = match payload {
            Some(value) => vec![(crate::identity::VariantFieldId::new(variant.clone(), 0), value)],
            None => Vec::new(),
        };
        // The observation determines Option<T>, while stored variant values
        // require the exact case of that same specialization.
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let exact_case = types
            .exact_case_type(&variant, result_type)
            .map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        self.intern_variant_static_value(&variant, exact_case, fields)
    }

    pub(crate) fn intern_tuple_static_lanes(
        &mut self,
        positionals: Vec<StaticValueRef>,
        labeled: Vec<(Box<str>, StaticValueRef)>,
    ) -> Result<StaticValueRef, Stop> {
        let arity = positionals.len().saturating_add(labeled.len());
        let label_work = labeled.iter().map(|(label, _)| label.len()).fold(0usize, usize::saturating_add);
        self.charge_variable_work(arity.saturating_add(label_work))?;
        self.charge_value_size(crate::static_eval::value_cost::tuple_shallow_bytes(arity))?;
        let labeled = labeled.into_iter().map(|(label, value)| (self.values.intern_symbol_id(label), value)).collect();
        self.values.intern_tuple_lanes(positionals, labeled).map_err(Stop::from)
    }

    pub(crate) fn intern_pack_static_values(
        &mut self,
        positionals: Vec<StaticValueRef>,
        labeled: Vec<(Box<str>, StaticValueRef)>,
    ) -> Result<StaticValueRef, Stop> {
        let work_units = positionals
            .len()
            .saturating_add(labeled.len())
            .saturating_add(labeled.iter().map(|(label, _)| label.len()).fold(0usize, usize::saturating_add));
        self.charge_variable_work(work_units)?;
        let bytes = crate::static_eval::value_cost::pack_shallow_bytes(positionals.len(), labeled.iter().map(|(label, _)| Ok(label.len())), self.cancellation);
        self.charge_value_size(bytes)?;
        let labeled = labeled.into_iter().map(|(label, value)| (self.values.intern_symbol_id(label), value)).collect();
        self.values.intern_pack(positionals, labeled).map_err(Stop::from)
    }

    pub(crate) fn intern_record_static_values(&mut self, fields: Vec<(FieldKey, StaticValueRef)>) -> Result<StaticValueRef, Stop> {
        self.charge_variable_work(fields.len())?;
        let bytes = crate::static_eval::value_cost::record_shallow_bytes(fields.iter().map(|(key, _)| key), self.cancellation);
        self.charge_value_size(bytes)?;
        self.values.intern_record(fields).map_err(Stop::from)
    }

    pub(crate) fn intern_record_residual_node(&mut self, mut fields: Vec<(FieldKey, StaticEvalTerm)>, result_type: TypeId) -> Result<StaticResidualRef, Stop> {
        let sort_fuel = fields
            .len()
            .saturating_mul((usize::BITS - fields.len().leading_zeros()) as usize)
            .max(fields.len());
        charge_variable_work(&mut self.static_budget, self.cancellation, sort_fuel)?;
        fields.sort_by(|(left, _), (right, _)| left.canonical_cmp(right));
        let trusted_context = self.capture_trusted_branch_context();
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(
                StaticResidualData::Record {
                    fields: fields.into_boxed_slice(),
                    result_type,
                },
                trusted_context,
                budget,
            )
            .map_err(Stop::from)
    }

    /// Produce a first-class, closed descriptor, independently of the
    /// enclosing definition's result category.
    fn evaluate_reified_type_value(&mut self, ty: TypeId, range: SourceRange) -> Result<StaticValueRef, Stop> {
        // A value-classified generic parameter is represented by a parameter
        // form until specialization. Its exact argument is the value itself,
        // whereas an ordinary type parameter still reifies to a descriptor.
        let value_parameter = {
            let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
            matches!(types.get(ty), crate::types::store::TypeData::Parameter(parameter) if types.type_parameter(*parameter).value_classifier.is_some())
        };
        let specialized = self.specialize_active_kinded_term(ty, range)?;
        let specialized = self.specialize_active_family_type(specialized)?;
        let specialized = self.normalize_condition_type(specialized)?;
        if value_parameter {
            let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
            let crate::types::store::TypeData::Exact(value) = types.get(specialized) else {
                return Err(Stop::Unknown(crate::types::evidence::UnknownReason::UnderconstrainedTypeVariable));
            };
            let source = types.values();
            let reference = StaticValueRef::new(source.id(), *value);
            let budget = &mut self.static_budget;
            let cancellation = self.cancellation;
            return self.values.import_value_metered(
                source,
                reference,
                |source, value| {
                    use crate::static_eval::value_cost::{StaticValueCostError, semantic_shallow_bytes, semantic_shallow_scan_fuel};
                    let limit = budget.limits().max_semantic_bytes;
                    let map_error = |error| match error {
                        StaticValueCostError::Cancelled => Stop::Cancelled,
                        StaticValueCostError::Store(error) => Stop::from(error),
                        StaticValueCostError::Overflow => Stop::Budget(crate::types::outcome::BudgetReport::new(
                            crate::types::outcome::BudgetKind::StaticSemanticBytes,
                            limit,
                            u64::MAX,
                        )),
                    };
                    let scan = semantic_shallow_scan_fuel(source, value).map_err(&map_error)?;
                    let children = match source.get(value).map_err(Stop::from)? {
                        StaticValueData::Tuple(id) => source.get_tuple(*id).map_err(Stop::from)?.len(),
                        StaticValueData::Data(id) => source.get_data(*id).map_err(Stop::from)?.components.len(),
                        StaticValueData::Variant(id) => source.get_variant(*id).map_err(Stop::from)?.fields.len(),
                        StaticValueData::Pack(id) => {
                            let (_, backing) = source.get_pack(*id).map_err(Stop::from)?;
                            backing.positionals.len().saturating_add(backing.labeled_values.len())
                        }
                        StaticValueData::BoundFamily(_) => 1,
                        _ => 0,
                    };
                    let work = u64::try_from(children).unwrap_or(u64::MAX).saturating_add(scan).saturating_add(1);
                    budget.charge_fuel(work).map_err(Stop::Budget)?;
                    let bytes = semantic_shallow_bytes(source, value, cancellation).map_err(&map_error)?;
                    budget.charge_semantic_bytes(bytes).map_err(Stop::Budget)
                },
                || if cancellation.is_cancelled() { Err(Stop::Cancelled) } else { Ok(()) },
            );
        }
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        match crate::static_value::membership::mentions_open_structure(types, specialized, self.budget, self.cancellation) {
            Ok(false) => {}
            Ok(true) => return Err(Stop::Unknown(crate::types::evidence::UnknownReason::UnderconstrainedTypeVariable)),
            Err(crate::static_value::membership::StaticMembership::Cancelled) => return Err(Stop::Cancelled),
            Err(crate::static_value::membership::StaticMembership::BudgetExceeded(report)) => return Err(Stop::Budget(report)),
            Err(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
        self.intern_kinded_static_value(specialized)
    }

    fn evaluate_source_type_value(&mut self, ty: TypeId, range: SourceRange) -> Result<StaticValueRef, Stop> {
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if matches!(types.get(ty), crate::types::store::TypeData::Parameter(parameter) if types.type_parameter(*parameter).value_classifier.is_some()) {
            return self.evaluate_reified_type_value(ty, range);
        }
        let specialized = self.specialize_active_kinded_term(ty, range)?;
        let specialized = self.normalize_condition_type(specialized)?;
        self.intern_kinded_static_value(specialized)
    }

    pub(crate) fn intern_kinded_static_value(&mut self, ty: TypeId) -> Result<StaticValueRef, Stop> {
        self.charge_value_size(crate::static_eval::value_cost::type_shallow_bytes())?;
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if types.kind_of(ty) == KindId::TYPE {
            self.values.intern_type(ty, types).map_err(Stop::from)
        } else {
            self.values.intern_static_term(ty, types).map_err(Stop::from)
        }
    }

    pub(crate) fn intern_data_static_value(
        &mut self,
        owner: &DeclarationId,
        constructor: &crate::identity::DataConstructorId,
        result_type: TypeId,
        components: Vec<(crate::identity::DataComponentId, StaticValueRef)>,
    ) -> Result<StaticValueRef, Stop> {
        self.charge_value_size(crate::static_eval::value_cost::data_shallow_bytes(components.len()))?;
        charge_selector_slot_copy(self.values, &mut self.static_budget, self.cancellation, owner, &components)?;
        let (data, _) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let info = data.get(owner).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if !info.is_static_capable() {
            return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(owner.clone())));
        }
        if info.constructor.constructor != *constructor {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        self.values.intern_data(info, result_type, components, types).map_err(Stop::from)
    }

    pub(crate) fn intern_variant_static_value(
        &mut self,
        variant: &crate::identity::VariantId,
        result_type: TypeId,
        fields: Vec<(crate::identity::VariantFieldId, StaticValueRef)>,
    ) -> Result<StaticValueRef, Stop> {
        self.charge_value_size(crate::static_eval::value_cost::variant_shallow_bytes(fields.len()))?;
        let (_, enums) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let enum_info = enums
            .enum_info(&variant.owner)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if !enum_info.is_static_capable() {
            return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(variant.owner.clone())));
        }
        let info = enums
            .variant_info(variant)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        self.values
            .intern_variant(info, enum_info.static_capability, result_type, fields, types)
            .map_err(Stop::from)
    }

    pub(crate) fn intern_structural_residual_node(&mut self, data: StaticResidualData) -> Result<StaticResidualRef, Stop> {
        let trusted_context = self.capture_trusted_branch_context();
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(data, trusted_context, &mut self.static_budget)
            .map_err(Stop::from)
    }

    fn finish_checked_construction(&mut self, id: ExpressionId, terms: Vec<StaticEvalTerm>) -> Result<StaticEvalTerm, Stop> {
        let construction = self
            .body
            .static_constructions()
            .get(&id)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
            .clone();
        if construction.arguments.len() != terms.len() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let symbolic = terms.iter().any(|term| matches!(term, StaticEvalTerm::Residual(_)));
        let is_data_or_variant = match &construction.target {
            crate::identity::InvocationTargetId::VariantConstructor(_) => true,
            crate::identity::InvocationTargetId::DataConstructor(constructor) => {
                constructor.owner != crate::core_surface::identity::CoreDeclarationIds::default().pack
            }
            _ => false,
        };
        if !symbolic && is_data_or_variant {
            self.charge_value_size(crate::static_eval::value_cost::data_shallow_bytes(terms.len()))?;
        }
        let (data, enums) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        match construction.target {
            crate::identity::InvocationTargetId::DataConstructor(constructor)
                if constructor.owner == crate::core_surface::identity::CoreDeclarationIds::default().pack =>
            {
                if types.kind_of(construction.result_type) != KindId::TYPE
                    || !matches!(
                        types.get(construction.result_type),
                        crate::types::store::TypeData::Pack(_) | crate::types::store::TypeData::PackFromPacks { .. }
                    )
                {
                    return Err(Stop::invalid(StaticEvalError::InvalidResultDomain));
                }
                let mut positionals = Vec::new();
                let mut labels = Vec::new();
                let mut labeled_values = Vec::new();
                for (argument, term) in construction.arguments.iter().zip(terms) {
                    match &argument.payload {
                        crate::static_definition::CheckedStaticPayloadId::PackPositional(_) if labels.is_empty() => positionals.push(term),
                        crate::static_definition::CheckedStaticPayloadId::PackLabeled(label) => {
                            labels.push(label.clone());
                            labeled_values.push(term);
                        }
                        crate::static_definition::CheckedStaticPayloadId::PackExpansion(mode) => {
                            let include_pos = matches!(mode, telos_ast::ast::ExpansionMode::Positional | telos_ast::ast::ExpansionMode::Complete);
                            let include_lab = matches!(mode, telos_ast::ast::ExpansionMode::Labeled | telos_ast::ast::ExpansionMode::Complete);
                            match term {
                                StaticEvalTerm::Value(value_ref) => match *self.values.get(value_ref).map_err(Stop::from)? {
                                    StaticValueData::Pack(pack_id) => {
                                        if include_pos {
                                            if !labels.is_empty() {
                                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                            }
                                            for &v in self.values.pack_positionals(pack_id).map_err(Stop::from)? {
                                                positionals.push(StaticEvalTerm::Value(v));
                                            }
                                        }
                                        if include_lab {
                                            for (sym, v) in self.values.pack_labeled(pack_id).map_err(Stop::from)? {
                                                let name = self
                                                    .values
                                                    .get_symbol(sym)
                                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                                labels.push(name.into());
                                                labeled_values.push(StaticEvalTerm::Value(v));
                                            }
                                        }
                                    }
                                    StaticValueData::Tuple(tuple_id) => {
                                        if include_pos {
                                            if !labels.is_empty() {
                                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                            }
                                            for v in self.values.tuple_positionals(tuple_id).map_err(Stop::from)?.iter().copied() {
                                                positionals.push(StaticEvalTerm::Value(v));
                                            }
                                        }
                                        if include_lab {
                                            for (symbol, value) in self.values.tuple_labeled(tuple_id).map_err(Stop::from)? {
                                                let name = self
                                                    .values
                                                    .get_symbol(symbol)
                                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                                labels.push(name.into());
                                                labeled_values.push(StaticEvalTerm::Value(value));
                                            }
                                        }
                                    }
                                    StaticValueData::Record(record_id) => {
                                        if include_lab {
                                            for field in self.values.get_record(record_id).map_err(Stop::from)? {
                                                if let crate::field_key::FieldKey::Symbol(name) = &field.key {
                                                    labels.push(name.as_ref().into());
                                                    labeled_values.push(StaticEvalTerm::Value(field.value));
                                                }
                                            }
                                        }
                                    }
                                    _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                                },
                                StaticEvalTerm::Residual(residual_ref) if symbolic => {
                                    let res_store = self.residuals().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                    let res_data = res_store.get(residual_ref).map_err(Stop::from)?.clone();
                                    match res_data {
                                        StaticResidualData::Pack {
                                            positionals: p,
                                            labels: l,
                                            labeled_values: lv,
                                            ..
                                        } => {
                                            if include_pos {
                                                if !labels.is_empty() {
                                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                                }
                                                for t in p.into_vec() {
                                                    positionals.push(t);
                                                }
                                            }
                                            if include_lab {
                                                for (lbl, t) in l.into_vec().into_iter().zip(lv.into_vec()) {
                                                    labels.push(lbl);
                                                    labeled_values.push(t);
                                                }
                                            }
                                        }
                                        StaticResidualData::Tuple { entries, .. } => {
                                            for entry in entries.into_vec() {
                                                match entry {
                                                    StaticResidualTupleEntry::Positional(term) => {
                                                        if include_pos {
                                                            if !labels.is_empty() {
                                                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                                            }
                                                            positionals.push(term);
                                                        }
                                                    }
                                                    StaticResidualTupleEntry::FixedLabel { label, value } => {
                                                        if include_lab {
                                                            labels.push(label);
                                                            labeled_values.push(value);
                                                        }
                                                    }
                                                    StaticResidualTupleEntry::ComputedLabel { .. } | StaticResidualTupleEntry::Expand { .. } => {
                                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                                    }
                                                }
                                            }
                                        }
                                        StaticResidualData::Record { fields, .. } => {
                                            if include_lab {
                                                for (k, t) in fields.into_vec() {
                                                    if let crate::field_key::FieldKey::Symbol(name) = k {
                                                        labels.push(name.as_ref().into());
                                                        labeled_values.push(t);
                                                    }
                                                }
                                            }
                                        }
                                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                                    }
                                }
                                _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                            }
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    }
                }
                if symbolic {
                    let residual = self.intern_structural_residual_node(StaticResidualData::Pack {
                        positionals: positionals.into_boxed_slice(),
                        labels: labels.into_boxed_slice(),
                        labeled_values: labeled_values.into_boxed_slice(),
                        result_type: construction.result_type,
                    })?;
                    Ok(StaticEvalTerm::Residual(residual))
                } else {
                    let positionals = positionals
                        .into_iter()
                        .map(|term| match term {
                            StaticEvalTerm::Value(value) => Ok(value),
                            _ => Err(Stop::invalid(StaticEvalError::InvalidResultDomain)),
                        })
                        .collect::<Result<Vec<_>, Stop>>()?;
                    let labeled = labels
                        .into_iter()
                        .zip(labeled_values)
                        .map(|(label, term)| match term {
                            StaticEvalTerm::Value(value) => Ok((label, value)),
                            _ => Err(Stop::invalid(StaticEvalError::InvalidResultDomain)),
                        })
                        .collect::<Result<Vec<_>, Stop>>()?;
                    self.intern_pack_static_values(positionals, labeled).map(StaticEvalTerm::Value)
                }
            }
            crate::identity::InvocationTargetId::DataConstructor(constructor) => {
                let info = data
                    .get(&constructor.owner)
                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if !info.is_static_capable() {
                    return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(constructor.owner.clone())));
                }
                if info.constructor.constructor != constructor {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                }
                let mut components = construction
                    .arguments
                    .iter()
                    .zip(terms)
                    .map(|(argument, term)| {
                        let crate::static_definition::CheckedStaticPayloadId::DataComponent(component) = &argument.payload else {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        };
                        Ok((component.clone(), term))
                    })
                    .collect::<Result<Vec<_>, Stop>>()?;
                if symbolic {
                    components.sort_by(|left, right| left.0.cmp(&right.0));
                    let trusted_context = self.capture_trusted_branch_context();
                    let store = if let Some(ref mut residuals) = self.residuals {
                        residuals
                    } else {
                        self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
                    };
                    let residual = store
                        .intern_with_trusted_context(
                            StaticResidualData::Data {
                                owner: constructor.owner.clone(),
                                constructor,
                                result_type: construction.result_type,
                                components: components.into_boxed_slice(),
                            },
                            trusted_context,
                            &mut self.static_budget,
                        )
                        .map_err(Stop::from)?;
                    Ok(StaticEvalTerm::Residual(residual))
                } else {
                    let values = components
                        .into_iter()
                        .map(|(id, term)| match term {
                            StaticEvalTerm::Value(value) => Ok((id, value)),
                            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                        })
                        .collect::<Result<Vec<_>, Stop>>()?;
                    charge_selector_slot_copy(self.values, &mut self.static_budget, self.cancellation, &constructor.owner, &values)?;
                    self.values
                        .intern_data(info, construction.result_type, values, types)
                        .map(StaticEvalTerm::Value)
                        .map_err(Stop::from)
                }
            }
            crate::identity::InvocationTargetId::VariantConstructor(constructor) => {
                let enum_info = enums
                    .enum_info(&constructor.variant.owner)
                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if !enum_info.is_static_capable() {
                    return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(constructor.variant.owner.clone())));
                }
                let info = enums
                    .variant_info(&constructor.variant)
                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                let mut fields = construction
                    .arguments
                    .iter()
                    .zip(terms)
                    .map(|(argument, term)| {
                        let crate::static_definition::CheckedStaticPayloadId::VariantField(field) = &argument.payload else {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        };
                        Ok((field.clone(), term))
                    })
                    .collect::<Result<Vec<_>, Stop>>()?;
                if symbolic {
                    fields.sort_by(|left, right| left.0.cmp(&right.0));
                    let trusted_context = self.capture_trusted_branch_context();
                    let store = if let Some(ref mut residuals) = self.residuals {
                        residuals
                    } else {
                        self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
                    };
                    let residual = store
                        .intern_with_trusted_context(
                            StaticResidualData::Variant {
                                variant: constructor.variant,
                                result_type: construction.result_type,
                                fields: fields.into_boxed_slice(),
                            },
                            trusted_context,
                            &mut self.static_budget,
                        )
                        .map_err(Stop::from)?;
                    Ok(StaticEvalTerm::Residual(residual))
                } else {
                    let values = fields
                        .into_iter()
                        .map(|(id, term)| match term {
                            StaticEvalTerm::Value(value) => Ok((id, value)),
                            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                        })
                        .collect::<Result<Vec<_>, Stop>>()?;
                    self.values
                        .intern_variant(info, enum_info.static_capability, construction.result_type, values, types)
                        .map(StaticEvalTerm::Value)
                        .map_err(Stop::from)
                }
            }
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    pub(crate) fn intern_proof_residual_node(
        &mut self,
        goal: ProofPredicateGoal,
        result_type: TypeId,
        environment: StaticSpecializationEnvironmentKey,
    ) -> Result<StaticResidualRef, Stop> {
        let trusted_context = self.capture_trusted_branch_context();
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(
                StaticResidualData::Proof {
                    goal,
                    result_type,
                    environment,
                },
                trusted_context,
                budget,
            )
            .map_err(Stop::from)
    }

    pub(crate) fn intern_member_projection_residual_node(
        &mut self,
        projection: MemberProjection,
        result_domain: StaticValueDomain,
        environment: StaticSpecializationEnvironmentKey,
    ) -> Result<StaticResidualRef, Stop> {
        let trusted_context = self.capture_trusted_branch_context();
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(
                StaticResidualData::MemberProjection {
                    projection,
                    result_domain,
                    environment,
                },
                trusted_context,
                budget,
            )
            .map_err(Stop::from)
    }

    pub(crate) fn evaluate_specialized_application(
        &mut self,
        target: DeclarationId,
        args: &[StaticArgument],
        environment: StaticSpecializationEnvironmentKey,
    ) -> Result<StaticEvalTerm, Stop> {
        let definitions = self
            .definitions
            .ok_or_else(|| Stop::invalid(StaticEvalError::MissingStaticDefinition(target.clone())))?;
        let product = definitions
            .get(&target)
            .ok_or_else(|| Stop::invalid(StaticEvalError::MissingStaticDefinition(target.clone())))?;
        let canonical_parent = self.body.canonical_definition().is_some();
        let (target_program, target_body) = if canonical_parent {
            (
                Some(
                    product
                        .canonical_program
                        .as_deref()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(target.clone())))?,
                ),
                None,
            )
        } else if let Some(body) = product.checked_body.as_deref() {
            (None, Some(body))
        } else if let Some(program) = product.canonical_program.as_deref() {
            (Some(program), None)
        } else {
            return Err(Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(target.clone())));
        };

        self.validate_application_arguments(&product.definition.signature, args)?;

        let trusted_context = self.capture_trusted_branch_context();
        let application_env = environment
            .application_identity_projection()
            .with_trusted_branch_context(trusted_context.clone());
        let key = StaticApplicationKey::new(target.clone(), args.iter().copied(), application_env);
        let memo_key = StaticApplicationMemoKey::new(&key, target_program.is_some());

        if let Some(&cycle_start) = self.active_application_index.get(&key) {
            return Err(Stop::Recursive(self.make_cycle(&key, None, cycle_start)));
        }
        if let Some(memoized) = self.application_memo.get(&memo_key).cloned() {
            if self.static_budget.can_charge_cost(memoized.cost).is_ok() {
                self.memo_hits = self.memo_hits.saturating_add(1);
                self.replay_memo_cost(memoized.cost)?;
                return match memoized.result {
                    StaticMemoResult::Reduced(term) => Ok(term),
                    StaticMemoResult::Symbolic(r) => Ok(StaticEvalTerm::Residual(r)),
                };
            }
        }

        self.begin_memo_scope()?;
        let mut sub_evaluator = match (target_program, target_body) {
            (Some(program), _) => StaticEvaluator::for_canonical_definition(&product.definition, program, self.values, self.budget, self.cancellation, args),
            (None, Some(body)) => StaticEvaluator::new(body, self.values, self.budget, self.cancellation, args),
            (None, None) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
        .with_specialization_context(environment, trusted_context);
        // SEB-SHARED-ROOT: specialization is a nested reduction, not a new
        // resource pool. Move the meter for the duration of the sub-evaluation.
        sub_evaluator.static_budget = std::mem::take(&mut self.static_budget);
        sub_evaluator.memo_query_markers = std::mem::take(&mut self.memo_query_markers);
        sub_evaluator.memo_allocation_markers = std::mem::take(&mut self.memo_allocation_markers);
        sub_evaluator.allocation_state = self.allocation_state.take();

        if let Some(defs) = self.definitions {
            sub_evaluator = sub_evaluator.with_static_definitions(defs);
        }
        if let Some(consts) = self.constants {
            sub_evaluator = sub_evaluator.with_static_constants(consts);
        }
        match &mut self.canonical_types {
            Some(EvaluatorTypeStore::Snapshot(s)) => {
                sub_evaluator = sub_evaluator.with_type_store(s);
            }
            Some(EvaluatorTypeStore::Session(s)) => {
                sub_evaluator = sub_evaluator.with_type_store_mut(s);
            }
            None => {}
        }
        if let Some(tables) = self.semantic_tables {
            sub_evaluator.semantic_tables = Some(tables);
        }
        if let Some(h) = self.hierarchy {
            sub_evaluator = sub_evaluator.with_hierarchy(h);
        }
        if let Some(declarations) = self.declarations {
            sub_evaluator = sub_evaluator.with_declarations(declarations);
        }
        if let Some((ci, wp, ts, d)) = self.conformance {
            sub_evaluator = sub_evaluator.with_conformance(ci, wp, ts, d);
        }
        if let Some(rules) = self.derived_rules {
            sub_evaluator = sub_evaluator.with_derived_rules(rules);
        }
        let res_store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        sub_evaluator = sub_evaluator.with_residuals(res_store);

        sub_evaluator.active_applications = std::mem::take(&mut self.active_applications);
        sub_evaluator.active_application_index = std::mem::take(&mut self.active_application_index);
        sub_evaluator.application_memo = std::mem::take(&mut self.application_memo);
        let active_idx = sub_evaluator.active_applications.len();
        sub_evaluator.active_applications.push(key.clone());
        sub_evaluator.active_application_index.insert(key.clone(), active_idx);

        let outcome = sub_evaluator.evaluate();

        sub_evaluator.active_application_index.remove(&key);
        sub_evaluator.active_applications.pop();
        self.active_applications = sub_evaluator.active_applications;
        self.active_application_index = sub_evaluator.active_application_index;

        self.static_budget = std::mem::take(&mut sub_evaluator.static_budget);
        self.memo_query_markers = std::mem::take(&mut sub_evaluator.memo_query_markers);
        self.memo_allocation_markers = std::mem::take(&mut sub_evaluator.memo_allocation_markers);
        self.allocation_state = sub_evaluator.allocation_state.take();
        self.application_memo = sub_evaluator.application_memo;
        self.memo_hits = self.memo_hits.saturating_add(sub_evaluator.memo_hits);
        self.memo_replayed_fuel = self.memo_replayed_fuel.saturating_add(sub_evaluator.memo_replayed_fuel);
        self.const_native_fuel = self.const_native_fuel.saturating_add(sub_evaluator.const_native_fuel);

        let cost = if matches!(
            outcome,
            StaticEvalOutcome::Reduced(_) | StaticEvalOutcome::ReducedKinded(_) | StaticEvalOutcome::Symbolic(_)
        ) {
            self.finish_memo_scope()?
        } else {
            return Err(match outcome {
                StaticEvalOutcome::Invalid(err) => Stop::invalid(err),
                StaticEvalOutcome::Unknown(reason) => Stop::Unknown(reason),
                StaticEvalOutcome::Blocked(reason) => Stop::Blocked(reason),
                StaticEvalOutcome::Dynamic(obligation) => Stop::Dynamic(obligation),
                StaticEvalOutcome::Cancelled => Stop::Cancelled,
                StaticEvalOutcome::BudgetExceeded(report) => Stop::Budget(report),
                StaticEvalOutcome::Recursive(cycle) => Stop::Recursive(cycle),
                _ => unreachable!(),
            });
        };

        match outcome {
            StaticEvalOutcome::Reduced(v) => {
                let term = StaticEvalTerm::Value(v);
                if let Some(cost) = cost {
                    self.application_memo.insert(
                        memo_key,
                        StaticMemoEntry {
                            result: StaticMemoResult::Reduced(term),
                            cost,
                        },
                    );
                }
                Ok(term)
            }
            StaticEvalOutcome::ReducedKinded(ty) => {
                let term = StaticEvalTerm::Kinded(ty);
                if let Some(cost) = cost {
                    self.application_memo.insert(
                        memo_key,
                        StaticMemoEntry {
                            result: StaticMemoResult::Reduced(term),
                            cost,
                        },
                    );
                }
                Ok(term)
            }
            StaticEvalOutcome::Symbolic(r) => {
                if let Some(cost) = cost {
                    self.application_memo.insert(
                        memo_key,
                        StaticMemoEntry {
                            result: StaticMemoResult::Symbolic(r),
                            cost,
                        },
                    );
                }
                Ok(StaticEvalTerm::Residual(r))
            }
            StaticEvalOutcome::Invalid(err) => Err(Stop::invalid(err)),
            StaticEvalOutcome::Unknown(reason) => Err(Stop::Unknown(reason)),
            StaticEvalOutcome::Blocked(reason) => Err(Stop::Blocked(reason)),
            StaticEvalOutcome::Dynamic(obligation) => Err(Stop::Dynamic(obligation)),
            StaticEvalOutcome::Cancelled => Err(Stop::Cancelled),
            StaticEvalOutcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
            StaticEvalOutcome::Recursive(cycle) => Err(Stop::Recursive(cycle)),
        }
    }

    /// Specializes a static residual using this evaluator's context.
    pub fn specialize_residual(&mut self, residual: StaticResidualRef, supplied: &StaticSpecializationEnvironmentKey) -> StaticEvalOutcome {
        match crate::static_eval::specialize::specialize_residual_term(self, residual, supplied) {
            Ok(StaticEvalTerm::Value(value)) => StaticEvalOutcome::Reduced(value),
            Ok(StaticEvalTerm::Kinded(term)) => {
                if let Some(parameter) = self.direct_parameter_of(term) {
                    match self.intern_parameter_residual(parameter) {
                        Ok(residual) => StaticEvalOutcome::Symbolic(residual),
                        Err(stop) => outcome_from_stop(stop),
                    }
                } else {
                    StaticEvalOutcome::ReducedKinded(term)
                }
            }
            Ok(StaticEvalTerm::Residual(r)) => StaticEvalOutcome::Symbolic(r),
            Err(stop) => outcome_from_stop(stop),
        }
    }

    fn intern_parameter_residual(&mut self, parameter: crate::types::id::TypeParameterId) -> Result<StaticResidualRef, Stop> {
        let parameter = {
            let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
            let data = types.type_parameter(parameter);
            let crate::types::parameter::TypeParameterOwner::Declaration(owner) = &data.owner else {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            };
            let static_parameter_index = self
                .definitions
                .and_then(|definitions| definitions.get(owner))
                .and_then(|product| {
                    product
                        .definition
                        .signature
                        .parameters
                        .iter()
                        .find(|candidate| candidate.type_parameter_id == Some(parameter))
                        .map(|candidate| candidate.index)
                })
                .or_else(|| {
                    self.current_application_key
                        .as_ref()
                        .filter(|key| key.definition == *owner)
                        .and_then(|_| self.body.kinded_parameter_index(parameter))
                })
                .unwrap_or(data.index);
            StaticResidualParameter {
                owner: owner.clone(),
                index: static_parameter_index,
                domain: StaticValueDomain::Kind(data.kind),
            }
        };
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store.parameter(parameter, budget).map_err(Stop::from)
    }

    fn member_projection_for_type(&self, form: TypeId, result_kind: KindId) -> Option<MemberProjection> {
        let types = evaluator_type_store_ref(&self.canonical_types)?;
        match types.get(form) {
            crate::types::store::TypeData::AssociatedProjection(projection) => Some(MemberProjection {
                subject: MemberProjectionSubject::Type(projection.subject),
                member: MemberDeclarationIdentity::TraitAssociated {
                    trait_ref: projection.trait_ref.clone(),
                    requirement: projection.requirement.clone(),
                },
                arguments: Box::new([]),
                evidence: None,
                result_domain: StaticValueDomain::Kind(result_kind),
            }),
            crate::types::store::TypeData::TypeMemberProjection(projection) => {
                let member = MemberDeclarationIdentity::TypeMember(projection.source_declaration.clone()?);
                let subject = match projection.subject {
                    crate::types::type_member::ProjectionSubject::Type(ty) => MemberProjectionSubject::Type(ty),
                    crate::types::type_member::ProjectionSubject::RecordRow(row) => MemberProjectionSubject::RecordRow(row),
                };
                let arguments = projection
                    .arguments
                    .iter()
                    .cloned()
                    .map(MemberProjectionArgument::Kinded)
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                Some(MemberProjection {
                    subject,
                    member,
                    arguments,
                    evidence: None,
                    result_domain: StaticValueDomain::Kind(result_kind),
                })
            }
            _ => None,
        }
    }

    fn intern_member_projection_residual(&mut self, projection: MemberProjection) -> Result<StaticResidualRef, Stop> {
        let environment = self.capture_residual_environment()?;
        let trusted_context = self.capture_trusted_branch_context();
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(
                StaticResidualData::MemberProjection {
                    projection: projection.clone(),
                    result_domain: projection.result_domain,
                    environment,
                },
                trusted_context,
                budget,
            )
            .map_err(Stop::from)
    }

    fn residual_result_domain(&self, residual: StaticResidualRef) -> Result<StaticValueDomain, Stop> {
        self.residuals()
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
            .get(residual)
            .map(|data| data.result_domain())
            .map_err(Stop::from)
    }

    fn direct_parameter_of(&self, form: TypeId) -> Option<crate::types::id::TypeParameterId> {
        let types = evaluator_type_store_ref(&self.canonical_types)?;
        match types.get(form) {
            crate::types::store::TypeData::Parameter(parameter) => Some(*parameter),
            _ => None,
        }
    }

    fn complete_residual_result(&mut self, residual: StaticResidualRef) -> Result<(), Stop> {
        if self.completed_residual_result.replace(residual).is_some() || self.completed_kinded_result.is_some() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(())
    }

    fn make_symbolic_residual(&mut self) -> Result<StaticResidualRef, Stop> {
        let owner = match self.body {
            EvaluatorBody::Definition(d) => d.owner.0.clone(),
            _ => DeclarationId::new(crate::identity::ModuleId::universe_root(), "".into()),
        };
        let parameter = StaticResidualParameter {
            owner,
            index: 0,
            domain: StaticValueDomain::Kind(KindId::TYPE),
        };
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut r) = self.residuals {
            r
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store.parameter(parameter, budget).map_err(Stop::from)
    }

    fn intern_proof_residual(&mut self, goal: ProofPredicateGoal, res_type: TypeId) -> Result<StaticResidualRef, Stop> {
        let environment = self.capture_residual_environment()?;
        let trusted_context = self.capture_trusted_branch_context();
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut r) = self.residuals {
            r
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store
            .intern_with_trusted_context(
                StaticResidualData::Proof {
                    goal,
                    result_type: res_type,
                    environment,
                },
                trusted_context,
                budget,
            )
            .map_err(Stop::from)
    }

    pub(crate) fn capture_residual_environment(&self) -> Result<StaticSpecializationEnvironmentKey, Stop> {
        let Some(key) = &self.current_application_key else {
            return Ok(self.inherited_specialization_environment.clone());
        };
        self.capture_residual_environment_for_key(key)
    }

    fn capture_residual_environment_for_key(&self, key: &StaticApplicationKey) -> Result<StaticSpecializationEnvironmentKey, Stop> {
        let mut environment = self.inherited_specialization_environment.clone();

        {
            let signature = self
                .definitions
                .and_then(|definitions| definitions.get(&key.definition))
                .map(|product| &product.definition.signature);

            let mut current_args = Vec::new();
            for (index, argument) in key.arguments.iter().enumerate() {
                let argument = match argument {
                    StaticArgumentIdentity::Kinded(ty) => StaticSpecializationArgument::Kinded(*ty),
                    StaticArgumentIdentity::Value(value) => StaticSpecializationArgument::Value(*value),
                    StaticArgumentIdentity::Residual(_) => continue,
                };
                let domain = if let Some(signature) = signature {
                    signature.parameters.get(index).map(|parameter| parameter.domain)
                } else if let EvaluatorBody::Definition(body) = self.body
                    && body.owner.0 == key.definition
                    && let Some(parameter) = body.kinded_parameters.get(&(index as u32))
                {
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    Some(StaticValueDomain::Kind(types.type_parameter(*parameter).kind))
                } else {
                    None
                }
                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;

                let formal = StaticResidualParameter {
                    owner: key.definition.clone(),
                    index: index as u32,
                    domain,
                };
                current_args.push((formal, argument));
            }
            environment = environment
                .overlay_arguments(current_args)
                .map_err(|err| Stop::invalid(StaticEvalError::SpecializationEnvironment(err)))?;
        }

        Ok(environment)
    }

    fn capture_trusted_branch_context(&self) -> StaticTrustedBranchContext {
        let context = self
            .inherited_trusted_branch_context
            .overlay_branch_proofs(self.active_branch_proofs.iter().copied());
        if CONDITION_EVIDENCE_ESCAPE_CHECKED {
            context.overlay_condition_conformances(self.condition_proof_scopes.iter().flat_map(|scope| scope.keys()))
        } else {
            context
        }
    }

    fn capture_root_trusted_branch_context(&self, root_key: &StaticApplicationKey) -> StaticTrustedBranchContext {
        let root_proofs = self
            .saved_frames
            .iter()
            .rev()
            .find(|frame| frame.application_key.as_ref() == Some(root_key))
            .map(|frame| frame.active_branch_proofs.as_slice())
            .unwrap_or_else(|| {
                if self.current_application_key.as_ref() == Some(root_key) {
                    self.active_branch_proofs.as_slice()
                } else {
                    &[]
                }
            });
        let root_condition_scopes = self
            .saved_frames
            .iter()
            .rev()
            .find(|frame| frame.application_key.as_ref() == Some(root_key))
            .map(|frame| frame.condition_proof_scopes.as_slice())
            .unwrap_or_else(|| {
                if self.current_application_key.as_ref() == Some(root_key) {
                    self.condition_proof_scopes.as_slice()
                } else {
                    &[]
                }
            });
        let context = self.inherited_trusted_branch_context.overlay_branch_proofs(root_proofs.iter().copied());
        if CONDITION_EVIDENCE_ESCAPE_CHECKED {
            context.overlay_condition_conformances(root_condition_scopes.iter().flat_map(|scope| scope.keys()))
        } else {
            context
        }
    }

    pub(crate) fn replace_trusted_branch_context(&mut self, context: StaticTrustedBranchContext) -> StaticTrustedBranchContext {
        std::mem::replace(&mut self.inherited_trusted_branch_context, context)
    }

    pub(crate) fn trusted_branch_context(&self) -> &StaticTrustedBranchContext {
        &self.inherited_trusted_branch_context
    }

    pub(crate) fn reintern_residual_with_trusted_context(
        &mut self,
        data: StaticResidualData,
        context: StaticTrustedBranchContext,
    ) -> Result<StaticResidualRef, Stop> {
        let budget = &mut self.static_budget;
        let store = if let Some(ref mut residuals) = self.residuals {
            residuals
        } else {
            self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
        };
        store.intern_with_trusted_context(data, context, budget).map_err(Stop::from)
    }

    fn make_cycle(&self, repeated: &StaticApplicationKey, range: Option<SourceRange>, cycle_start: usize) -> StaticCycle {
        let mut applications = self
            .active_applications
            .iter()
            .enumerate()
            .map(|(index, key)| self.cycle_frame(key, self.active_application_ranges.get(index).copied().flatten()))
            .collect::<Vec<_>>();
        applications.push(self.cycle_frame(repeated, range));
        StaticCycle::new(applications.into_boxed_slice(), cycle_start as u32)
    }

    fn cycle_frame(&self, key: &StaticApplicationKey, source_range: Option<SourceRange>) -> StaticCycleFrame {
        let arguments = key
            .arguments
            .iter()
            .map(|argument| match argument {
                StaticArgumentIdentity::Kinded(ty) => StaticArgumentSummary::Kinded(*ty),
                StaticArgumentIdentity::Value(value) => StaticArgumentSummary::Value(*value),
                StaticArgumentIdentity::Residual(residual) => StaticArgumentSummary::Residual(*residual),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        StaticCycleFrame {
            definition: key.definition.clone(),
            arguments,
            source_range,
        }
    }

    fn pop_active_application(&mut self, key: &StaticApplicationKey) -> Result<(), Stop> {
        let popped = self
            .active_applications
            .pop()
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let _ = self.active_application_ranges.pop();
        if popped != *key || self.active_application_index.remove(key).is_none() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(())
    }

    fn root_directly_returns_parameter(&self, candidate: &StaticResidualParameter, trusted_context: &StaticTrustedBranchContext) -> bool {
        let EvaluatorBody::Definition(body) = self.body else {
            return false;
        };
        let crate::static_definition::StaticDefinitionBodyRepr::TypeForm(annotation) = &body.root else {
            return false;
        };
        let Some(analysis) = body.expressions.values().find(|analysis| analysis.range == annotation.range) else {
            return false;
        };
        let Some(crate::types::denotation::SemanticDenotation::TypeForm(form) | crate::types::denotation::SemanticDenotation::StaticTerm(form)) =
            analysis.denotation.as_ref()
        else {
            return false;
        };
        let Some(parameter) = self.direct_parameter_of(*form) else {
            return false;
        };
        let Some(index) = body.kinded_parameters.iter().find_map(|(index, id)| (*id == parameter).then_some(*index)) else {
            return false;
        };
        candidate.owner == body.owner.0
            && candidate.index == index
            && candidate.domain == body.result
            && self.inherited_specialization_environment.is_empty()
            && trusted_context.is_empty()
    }

    fn root_directly_returns_residual(&self, residual: &StaticResidualData) -> bool {
        let EvaluatorBody::Definition(body) = self.body else {
            return false;
        };
        let range = match &body.root {
            crate::static_definition::StaticDefinitionBodyRepr::TypeForm(annotation) => annotation.range,
            crate::static_definition::StaticDefinitionBodyRepr::Expression(expression) => expression.range(),
            crate::static_definition::StaticDefinitionBodyRepr::Operational(_) => return false,
            crate::static_definition::StaticDefinitionBodyRepr::Block(block) => {
                let [Statement::Expr { expr, .. }] = block.body.as_slice() else {
                    return false;
                };
                if !matches!(
                    (residual, expr),
                    (StaticResidualData::Tuple { .. }, Expr::TupleLiteral(_))
                        | (StaticResidualData::Record { .. }, Expr::RecordLiteral(_))
                        | (StaticResidualData::Variant { .. }, Expr::AssociatedInvoke(_))
                        | (StaticResidualData::Data { .. }, Expr::RecordConstruction(_) | Expr::UnqualifiedCall(_))
                        | (StaticResidualData::Pack { .. }, Expr::UnqualifiedCall(_))
                ) || !self.inherited_specialization_environment.is_empty()
                    || !self.capture_trusted_branch_context().is_empty()
                {
                    return false;
                }
                expr.range()
            }
        };
        let Some((expression, analysis)) = body.expressions.iter().find(|(_, analysis)| analysis.range == range) else {
            return false;
        };
        match residual {
            StaticResidualData::Proof { .. } => body.proof_predicates.contains_key(expression),
            StaticResidualData::MemberProjection { .. } => {
                body.member_projections.contains_key(expression)
                    || matches!(
                        analysis.denotation.as_ref(),
                        Some(crate::types::denotation::SemanticDenotation::TypeForm(form)
                            | crate::types::denotation::SemanticDenotation::StaticTerm(form))
                            if self.direct_parameter_of(*form).is_some()
                    )
            }
            StaticResidualData::Apply { application, .. } => body
                .static_applications
                .iter()
                .any(|checked| checked.expression == *expression && checked.target == application.definition),
            StaticResidualData::Tuple { .. } | StaticResidualData::Record { .. } => {
                matches!(&body.root, crate::static_definition::StaticDefinitionBodyRepr::Block(_))
            }
            StaticResidualData::Variant { variant, result_type, .. } => body.static_constructions.get(expression).is_some_and(|construction| {
                construction.result_type == *result_type
                    && matches!(&construction.target, crate::identity::InvocationTargetId::VariantConstructor(target) if &target.variant == variant)
            }),
            StaticResidualData::Data { constructor, result_type, .. } => body.static_constructions.get(expression).is_some_and(|construction| {
                construction.result_type == *result_type
                    && matches!(&construction.target, crate::identity::InvocationTargetId::DataConstructor(target) if target == constructor)
            }),
            StaticResidualData::Pack { result_type, .. } => body.static_constructions.get(expression).is_some_and(|construction| {
                construction.result_type == *result_type
                    && matches!(&construction.target, crate::identity::InvocationTargetId::DataConstructor(target)
                            if target.owner == crate::core_surface::identity::CoreDeclarationIds::default().pack)
                    && construction.arguments.iter().all(|argument| {
                        matches!(
                            argument.payload,
                            crate::static_definition::CheckedStaticPayloadId::PackPositional(_)
                                | crate::static_definition::CheckedStaticPayloadId::PackLabeled(_)
                                | crate::static_definition::CheckedStaticPayloadId::PackExpansion(_)
                        )
                    })
            }),
            _ => false,
        }
    }

    fn residual_for_root(&mut self, residual: StaticResidualRef, validated_result: bool) -> Result<StaticResidualRef, Stop> {
        let (Some(result_domain), Some(key)) = (self.root_result_domain, self.root_application_key.clone()) else {
            return Ok(residual);
        };
        let root_definition = key.definition.clone();
        let root_arguments = key.arguments.iter().copied().map(StaticEvalTerm::from).collect::<Vec<_>>();
        let environment = self.capture_residual_environment_for_key(&key)?;
        let trusted_context = self.capture_root_trusted_branch_context(&key);
        let residual_data = self
            .residuals()
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
            .get(residual)
            .map_err(Stop::from)?
            .clone();
        if (residual_data.result_domain() == result_domain
            || (validated_result && matches!(residual_data, StaticResidualData::Variant { .. } | StaticResidualData::Pack { .. })))
            && self.root_directly_returns_residual(&residual_data)
        {
            return Ok(residual);
        }
        if let StaticResidualData::Parameter { parameter } = residual_data {
            if self.root_directly_returns_parameter(&parameter, &trusted_context) {
                return Ok(residual);
            }
        }

        self.intern_applied_residual_with_context(
            StaticResidualApplication {
                definition: root_definition,
                arguments: root_arguments.into_boxed_slice(),
                environment,
            },
            result_domain,
            trusted_context,
        )
    }

    pub fn evaluate(&mut self) -> StaticEvalOutcome {
        let saved_scopes = self.static_budget.scope_depth();
        let saved_depth = self.static_budget.usage().current_call_depth;
        let saved_markers = self.memo_query_markers.len();
        let saved_allocation_markers = self.memo_allocation_markers.len();
        let outcome = match self.run() {
            Ok(StaticEvalResult::Value(value)) => StaticEvalOutcome::Reduced(value),
            Ok(StaticEvalResult::KindedTerm(term)) => {
                if let Some(parameter) = self.direct_parameter_of(term) {
                    match self.intern_parameter_residual(parameter) {
                        Ok(residual) => match self.residual_for_root(residual, true) {
                            Ok(residual) => StaticEvalOutcome::Symbolic(residual),
                            Err(stop) => outcome_from_stop(stop),
                        },
                        Err(stop) => outcome_from_stop(stop),
                    }
                } else {
                    StaticEvalOutcome::ReducedKinded(term)
                }
            }
            Ok(StaticEvalResult::Residual(residual)) => match self.residual_for_root(residual, true) {
                Ok(residual) => StaticEvalOutcome::Symbolic(residual),
                Err(stop) => outcome_from_stop(stop),
            },
            Err(Stop::Symbolic(residual)) => match self.residual_for_root(residual, false) {
                Ok(residual) => StaticEvalOutcome::Symbolic(residual),
                Err(stop) => outcome_from_stop(stop),
            },
            Err(stop) => outcome_from_stop(stop),
        };
        self.static_budget.unwind_to(saved_scopes, saved_depth);
        self.memo_query_markers.truncate(saved_markers);
        self.memo_allocation_markers.truncate(saved_allocation_markers);
        outcome
    }

    /// Returns the active or most recent bounded diagnostic trace after evaluation.
    pub fn trace(&self) -> &[StaticEvalTraceFrame] {
        &self.trace
    }

    fn run(&mut self) -> Result<StaticEvalResult, Stop> {
        if self.body.has_failed_proof_publication() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        if let Some(error) = self.argument_error.take() {
            return Err(Stop::invalid(error));
        }
        if let Some((definition, _)) = self.body.canonical_definition() {
            self.validate_application_arguments(&definition.signature, &self.canonical_arguments)?;
        }
        self.push_trace(self.body.trace_frame())?;
        let mut work = vec![Work::FinishRoot];
        let canonical_program = match self.body {
            EvaluatorBody::Definition(body) => self.canonical_program_for_body(body),
            EvaluatorBody::CanonicalDefinition { program, .. } => Some(program),
            EvaluatorBody::Constant(_) | EvaluatorBody::Expression(_) => None,
        };
        let root_call = self.root_call.take();
        if root_call.is_none() {
            work.push(if let Some(program) = canonical_program {
                Work::EvaluateOperational(&program.root)
            } else {
                match self.body.root_work() {
                    EvaluatorRootWork::Expression(expression) => Work::Evaluate(expression),
                    EvaluatorRootWork::Block(block) => Work::EvaluateBlock(block),
                    EvaluatorRootWork::TypeForm(annotation) => Work::EvaluateTypeForm(annotation),
                    EvaluatorRootWork::Operational(program) => Work::EvaluateOperational(&program.root),
                }
            });
        }
        let mut stack = Vec::new();
        if let Some(call) = root_call {
            self.enter_root_call(call, &mut work, &mut stack)?;
        }
        let mut pending_control = None;
        let mut root_result = None;
        while let Some(item) = work.pop() {
            if self.cancellation.is_cancelled() {
                return Err(Stop::Cancelled);
            }
            if pending_control.is_some()
                && !matches!(
                    item,
                    Work::PopTrace
                        | Work::FinishRoot
                        | Work::FinishStaticApplication(..)
                        | Work::AbortStaticApplication(_)
                        | Work::FinishStaticCall(..)
                        | Work::AfterOperationalWhileBody(..)
                        | Work::AfterWhileBody(_)
                        | Work::FinishMatchArm(_)
                        | Work::PopConditionProofs
                        | Work::RestoreSourceEvalLane(_)
                        | Work::AfterForBody(..)
                )
            {
                continue;
            }
            // SEB-SEMANTIC-FUEL: continuation scheduling and diagnostic
            // bookkeeping are free; evaluating a guest node is not.
            if matches!(
                item,
                Work::EvaluateOperational(_) | Work::Evaluate(_) | Work::EvaluateBlock(_) | Work::EvaluateTypeForm(_)
            ) {
                self.static_budget.charge_fuel(1).map_err(Stop::Budget)?;
            }
            match item {
                Work::EvaluateInLane(expression, lane) => {
                    work.push(Work::RestoreSourceEvalLane(self.source_eval_lane));
                    self.source_eval_lane = lane;
                    work.push(Work::Evaluate(expression));
                }
                Work::EvaluateTypeFormInLane(annotation, lane) => {
                    work.push(Work::RestoreSourceEvalLane(self.source_eval_lane));
                    self.source_eval_lane = lane;
                    work.push(Work::EvaluateTypeForm(annotation));
                }
                Work::RestoreSourceEvalLane(lane) => {
                    self.source_eval_lane = lane;
                }
                Work::Evaluate(expression) => {
                    self.push_trace(StaticEvalTraceFrame::Expression(expression.range()))?;
                    work.push(Work::PopTrace);
                    if self.callable_frame.is_none() && self.bridge_checked_call(expression, &mut work)? {
                        continue;
                    }
                    match expression {
                        Expr::Int { digits, radix, .. } => {
                            self.charge_variable_work(digits.len())?;
                            let integer =
                                BigInt::parse_bytes(digits.as_bytes(), *radix).ok_or_else(|| Stop::invalid(StaticEvalError::InvalidIntegerLiteral))?;
                            self.charge_value_size(crate::static_eval::value_cost::bigint_shallow_bytes(&integer))?;
                            stack.push(self.values.intern_int(integer));
                        }
                        Expr::Float { value, .. } => {
                            self.charge_value_size(crate::static_eval::value_cost::scalar_shallow_bytes())?;
                            stack.push(self.values.intern_float(crate::static_value::StaticFloat::from_f64(*value)));
                        }
                        Expr::String { value, .. } => {
                            self.charge_value_size(crate::static_eval::value_cost::string_shallow_bytes(value.len()))?;
                            stack.push(self.values.intern_string(value));
                        }
                        Expr::Boolean { value, .. } => {
                            self.charge_value_size(crate::static_eval::value_cost::scalar_shallow_bytes())?;
                            stack.push(self.values.intern_bool(*value));
                        }
                        Expr::Char { value, .. } => {
                            self.charge_value_size(crate::static_eval::value_cost::scalar_shallow_bytes())?;
                            stack.push(self.values.intern_char(*value));
                        }
                        Expr::Symbol(symbol) => {
                            let id = self.expression_id(symbol.range)?;
                            let expects_selector_pattern = self
                                .find_expression_analysis(id)
                                .and_then(|analysis| analysis.knowledge.ty())
                                .is_some_and(|ty| evaluator_type_store_ref(&self.canonical_types).is_some_and(|types| types.is_selector_pattern_type(ty)));
                            if expects_selector_pattern {
                                let pattern =
                                    selector_pattern_from_symbol_kind(&symbol.kind).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let encoded_len = pattern.encode().len();
                                self.charge_variable_work(encoded_len)?;
                                self.charge_value_size(crate::static_eval::value_cost::symbol_shallow_bytes(encoded_len))?;
                                stack.push(self.values.intern_selector_pattern(pattern));
                            } else {
                                let spelling = canonical_symbol_spelling(&symbol.kind).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                self.charge_variable_work(spelling.len())?;
                                self.charge_value_size(crate::static_eval::value_cost::symbol_shallow_bytes(spelling.len()))?;
                                stack.push(self.values.intern_symbol(spelling));
                            }
                        }
                        Expr::CallableReference(reference) => {
                            use crate::checker::associated::CallableReferenceResolutionKind;
                            let telos_ast::ast::CallableReferenceTarget::Bound { receiver, .. } = &reference.target else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let id = self.expression_id(reference.range)?;
                            let Some(resolution) = self.body.callable_reference_resolutions().get(&id) else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let CallableReferenceResolutionKind::BoundFamily { family_type, spec, members } = &resolution.kind else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let Some(crate::types::denotation::SemanticDenotation::BehavioralFamily(denotation)) =
                                self.find_expression_analysis(id).and_then(|analysis| analysis.denotation.as_ref())
                            else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let mut callables = Vec::with_capacity(members.len());
                            for member in members.iter() {
                                if member.conditional.is_some() || member.conditional_capability.is_some() || member.trait_dispatch.is_some() {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                }
                                let crate::identity::InvocationTargetId::Behavioral(callable) = &member.target else {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                };
                                callables.push(callable.clone());
                            }
                            let viewer = self
                                .body
                                .source_module()
                                .or_else(|| self.static_call_authority.map(|(module, _)| module.clone()))
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            work.push(Work::FinishBoundFamily {
                                receiver_type: denotation.receiver_type,
                                family_type: *family_type,
                                spec: spec.clone(),
                                viewer,
                                members: callables.into_boxed_slice(),
                            });
                            work.push(Work::Evaluate(receiver));
                        }
                        Expr::Var { .. } => {
                            let id = self.expression_id(expression.range())?;
                            match self.find_expression_analysis(id).and_then(|analysis| analysis.denotation.as_ref()) {
                                Some(
                                    crate::types::denotation::SemanticDenotation::TypeForm(_) | crate::types::denotation::SemanticDenotation::StaticTerm(_),
                                ) if self.body.result_as_kind().is_some()
                                    || self.body.member_projections().is_some_and(|projections| projections.contains_key(&id)) =>
                                {
                                    self.complete_checked_type_form(id, &mut stack)?
                                }
                                Some(
                                    crate::types::denotation::SemanticDenotation::TypeForm(form)
                                    | crate::types::denotation::SemanticDenotation::StaticTerm(form),
                                ) if self
                                    .body
                                    .static_iteration_lanes()
                                    .is_some_and(|lanes| lanes.get(&id).is_some_and(|lane| matches!(lane.mode, StaticIterationMode::TypePackTerms))) =>
                                {
                                    // A type pack is a kinded representation, not a first-class
                                    // static value. Hand the term directly to the checked cursor.
                                    let term = self.specialize_active_kinded_term(*form, expression.range())?;
                                    if self.completed_kinded_result.replace(term).is_some() || self.completed_residual_result.is_some() {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                }
                                Some(
                                    crate::types::denotation::SemanticDenotation::TypeForm(form)
                                    | crate::types::denotation::SemanticDenotation::StaticTerm(form),
                                ) if self.body.static_iteration_lanes().is_some_and(|lanes| lanes.contains_key(&id)) => {
                                    let term = self.specialize_active_kinded_term(*form, expression.range())?;
                                    let types =
                                        evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                    let value = if types.kind_of(term) == KindId::TYPE {
                                        self.values.intern_type(term, types).map_err(Stop::from)?
                                    } else {
                                        self.values.intern_static_term(term, types).map_err(Stop::from)?
                                    };
                                    stack.push(value);
                                }
                                Some(crate::types::denotation::SemanticDenotation::TypeForm(form))
                                    if (self.body.is_value_result() || self.source_eval_lane == SourceEvalLane::Value)
                                        && self.find_expression_analysis(id).is_some_and(|analysis| analysis.binding_read.is_none()) =>
                                {
                                    // A checked type-form name becomes a first-class
                                    // descriptor whenever the enclosing operation
                                    // explicitly evaluates it in the value lane.
                                    // Requiring the whole body to return a value made
                                    // nested operands such as `Dog == Animal` fall
                                    // through to ordinary binding lookup instead.
                                    stack.push(self.evaluate_source_type_value(*form, expression.range())?);
                                }
                                _ => match self.read_binding_value(id)? {
                                    StaticEvalTerm::Value(value) => stack.push(value),
                                    StaticEvalTerm::Residual(residual) => self.complete_residual_result(residual)?,
                                    StaticEvalTerm::Kinded(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                                },
                            }
                        }
                        Expr::Index(index) => {
                            let id = self.expression_id(expression.range())?;
                            let analysis = self
                                .find_expression_analysis(id)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            match analysis.denotation.as_ref() {
                                Some(
                                    crate::types::denotation::SemanticDenotation::TypeForm(_) | crate::types::denotation::SemanticDenotation::StaticTerm(_),
                                ) if self.body.result_as_kind().is_some()
                                    || self.body.member_projections().is_some_and(|projections| projections.contains_key(&id)) =>
                                {
                                    self.complete_checked_type_form(id, &mut stack)?;
                                }
                                Some(
                                    crate::types::denotation::SemanticDenotation::TypeForm(form)
                                    | crate::types::denotation::SemanticDenotation::StaticTerm(form),
                                ) => {
                                    let term = self.specialize_active_kinded_term(*form, expression.range())?;
                                    let types =
                                        evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                    let value = if types.kind_of(term) == KindId::TYPE {
                                        self.values.intern_type(term, types).map_err(Stop::from)?
                                    } else {
                                        self.values.intern_static_term(term, types).map_err(Stop::from)?
                                    };
                                    stack.push(value);
                                }
                                _ => {
                                    if let (Some(obs), [telos_ast::ast::PackItem::Positional { expr: arg, .. }]) =
                                        (analysis.tuple_at_source_observation.clone(), index.args.as_slice())
                                        && self.evaluate_static_tuple_call(&index.object, arg, &obs, &mut work)?
                                    {
                                        continue;
                                    }
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                }
                            }
                        }
                        Expr::TypeForm(annotation) => {
                            let id = self.expression_id(expression.range())?;
                            if let Some(predicate) = self.find_proof_predicate(id) {
                                let result = self.evaluate_proof_predicate(&predicate.goal, predicate.result_type)?;
                                stack.push(self.values.intern_bool(result));
                            } else if let Some(projection) = self.body.type_member_projections().and_then(|projections| projections.get(&id)) {
                                work.push(Work::EvaluateOperational(projection));
                            } else if let Some(application) = self.body.static_applications().iter().find(|application| application.expression == id) {
                                let TypeAnnotationExpr::Application { arguments, .. } = &annotation.expr else {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                };
                                if application.signature.result_domain.is_kind() && self.source_eval_lane == SourceEvalLane::Value {
                                    work.push(Work::FinishReifyKindedResult);
                                }
                                work.push(Work::StartStaticApplication(application, arguments));
                            } else {
                                self.complete_checked_type_form(id, &mut stack)?;
                            }
                        }
                        Expr::Binary(binary) if matches!(&binary.op, BinaryOp::And | BinaryOp::Or) => {
                            work.push(Work::AfterLogicalLeft(binary));
                            work.push(Work::EvaluateInLane(&binary.left, SourceEvalLane::Value));
                        }
                        Expr::Binary(binary) if matches!(binary.op, BinaryOp::Same) => {
                            work.push(Work::ApplyOperationalBinary(StaticBinaryOp::Same));
                            work.push(Work::EvaluateInLane(&binary.right, SourceEvalLane::Value));
                            work.push(Work::EvaluateInLane(&binary.left, SourceEvalLane::Value));
                        }
                        Expr::Binary(binary) => {
                            let id = self.expression_id(binary.range)?;
                            work.push(Work::ApplyBinary(id));
                            work.push(Work::EvaluateInLane(&binary.right, SourceEvalLane::Value));
                            work.push(Work::EvaluateInLane(&binary.left, SourceEvalLane::Value));
                        }
                        Expr::If(if_expression) => {
                            self.predicate_observations.push(BTreeMap::new());
                            work.push(Work::AfterIf(if_expression));
                            work.push(Work::EvaluateInLane(&if_expression.condition, SourceEvalLane::Value));
                        }
                        Expr::IfLet(if_let) => {
                            work.push(Work::AfterIfLet(if_let));
                            work.push(Work::EvaluateInLane(&if_let.value, SourceEvalLane::Value));
                        }
                        Expr::GetProperty(get) if get.property.name().is_some() => {
                            work.push(Work::AfterGetProperty(get));
                            work.push(Work::EvaluateInLane(&get.object, SourceEvalLane::Value));
                        }
                        Expr::While(while_expression) => {
                            self.predicate_observations.push(BTreeMap::new());
                            work.push(Work::AfterWhileCondition(while_expression));
                            work.push(Work::EvaluateInLane(&while_expression.condition, SourceEvalLane::Value));
                        }
                        // Lexical block expressions share the statement-container
                        // evaluator with every other block body.
                        Expr::LexicalBlock(block) => work.push(Work::EvaluateBlock(block)),
                        Expr::Let(let_expression) => {
                            let binding = self.local_binding_for_pattern(&let_expression.pattern)?;
                            work.push(Work::StoreLetBody(binding, &let_expression.body));
                            work.push(Work::EvaluateInLane(&let_expression.initializer, SourceEvalLane::Value));
                        }
                        Expr::Assignment(assignment) => {
                            let id = self.expression_id(assignment.range)?;
                            let binding = self
                                .body
                                .expressions()
                                .get(&id)
                                .and_then(|entry| entry.binding_write)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if !self.body.local_slots().contains_key(&binding) || !self.body.bindings().get(&binding).is_some_and(|state| state.mutable) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            work.push(Work::StoreAssignment(binding));
                            work.push(Work::EvaluateInLane(&assignment.value, SourceEvalLane::Value));
                        }
                        Expr::Range(range_expr) => {
                            if range_expr.upper_inclusive && range_expr.upper.is_none() {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            work.push(Work::FinishRange {
                                has_lower: range_expr.lower.is_some(),
                                has_upper: range_expr.upper.is_some(),
                                inclusive: range_expr.upper_inclusive,
                            });
                            if let Some(upper) = &range_expr.upper {
                                work.push(Work::Evaluate(upper));
                            }
                            if let Some(lower) = &range_expr.lower {
                                work.push(Work::Evaluate(lower));
                            }
                        }
                        Expr::TupleLiteral(tuple) => {
                            let expression = self.expression_id(tuple.range)?;
                            let construction = self
                                .body
                                .tuple_constructions()
                                .get(&expression)
                                .filter(|construction| {
                                    construction.source_expression == expression
                                        && construction.source_range == tuple.range
                                        && construction.contributions.len() == tuple.entries.len()
                                })
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            self.charge_variable_work(tuple.entries.len())?;
                            work.push(Work::TupleNext(tuple, construction, 0, TupleEvalAccumulator::default()));
                        }
                        Expr::BracketLiteral(literal) => {
                            let id = self.expression_id(literal.range)?;
                            let resolution = self
                                .body
                                .sequence_literals()
                                .get(&id)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if resolution.source_expression != id || resolution.source_range != literal.range {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            if !matches!(resolution.family, SequenceLiteralFamily::Array | SequenceLiteralFamily::Vector) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            match resolution.construction {
                                SequenceConstructionPlan::Fixed { element_count } => {
                                    if element_count != literal.elements.len()
                                        || literal.elements.iter().any(|element| !matches!(element, BracketLiteralElement::Element { .. }))
                                    {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                }
                                SequenceConstructionPlan::Expanded => {
                                    if !literal
                                        .elements
                                        .iter()
                                        .any(|element| matches!(element, BracketLiteralElement::Expansion { .. }))
                                    {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                    for element in &literal.elements {
                                        if let BracketLiteralElement::Expansion { range, .. } = element
                                            && !resolution.exact_expansions.contains_key(range)
                                        {
                                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                        }
                                    }
                                }
                                SequenceConstructionPlan::VectorIdentitySpread { source_range, extent } => {
                                    if resolution.family != SequenceLiteralFamily::Vector
                                        || resolution.extent != Some(extent)
                                        || !matches!(
                                            literal.elements.as_slice(),
                                            [BracketLiteralElement::Expansion { range, .. }] if *range == source_range
                                        )
                                        || resolution.exact_expansions.get(&source_range) != Some(&SequenceExpansionResolution::VectorStorage { extent })
                                    {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                    let types =
                                        evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                    if !vector_has_extent(types, resolution.result_type, extent) {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                    if let Some(value) = types.exact_int_value(extent) {
                                        if value.to_bigint().sign() == num_bigint::Sign::Minus {
                                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                        }
                                    } else if matches!(types.get(extent), crate::types::store::TypeData::Parameter(p) if types.try_type_parameter(*p).is_some_and(|d| d.value_classifier.is_some()))
                                        || is_static_int_type(types, extent)
                                    {
                                        let r = self.make_symbolic_residual()?;
                                        return Err(Stop::Symbolic(r));
                                    } else {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                }
                            }
                            let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if canonical_sequence_family(types, resolution.result_type) != Some(resolution.family) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            self.charge_variable_work(literal.elements.len())?;
                            work.push(Work::SequenceNext(literal, resolution, 0, Vec::new()));
                        }
                        Expr::RecordLiteral(record) => {
                            let expression_id = self.expression_id(record.range)?;
                            let mut fields = Vec::with_capacity(record.entries.len());
                            for entry in &record.entries {
                                let RecordLiteralEntry::Field(field) = entry else {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                };
                                fields.push(field);
                            }
                            self.charge_variable_work(fields.len())?;
                            work.push(Work::RecordNext(expression_id, fields, 0, Vec::new()));
                        }
                        Expr::RecordConstruction(record) => {
                            let id = self.expression_id(expression.range())?;
                            let construction = self
                                .body
                                .static_constructions()
                                .get(&id)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if construction.arguments.len() != record.entries.len() {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            self.charge_variable_work(construction.arguments.len())?;
                            let mut expressions = Vec::with_capacity(construction.arguments.len());
                            for argument in construction.arguments.iter() {
                                let entry = record
                                    .entries
                                    .iter()
                                    .find(|entry| {
                                        self.body
                                            .expressions()
                                            .get(&argument.expression)
                                            .is_some_and(|analysis| analysis.range == entry.value.range())
                                    })
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                expressions.push(&entry.value);
                            }
                            work.push(Work::ConstructionNext(id, expressions, 0, Vec::new()));
                        }
                        Expr::MethodCall(call) => {
                            let id = self.expression_id(expression.range())?;
                            let Some(construction) = self.body.static_constructions().get(&id) else {
                                if let Some(analysis) = self.find_expression_analysis(id)
                                    && let (Some(obs), [telos_ast::ast::PackItem::Positional { expr: arg, .. }]) =
                                        (analysis.tuple_at_source_observation.clone(), call.args.as_slice())
                                    && self.evaluate_static_tuple_call(&call.object, arg, &obs, &mut work)?
                                {
                                    continue;
                                }
                                if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                                    eprintln!(
                                        "static method-shaped construction has no checked construction: id={id:?} range={:?} call={call:?}",
                                        expression.range()
                                    );
                                }
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            if !matches!(&construction.target, crate::identity::InvocationTargetId::DataConstructor(_))
                                || construction.arguments.len() != call.args.len()
                            {
                                if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                                    eprintln!("static method-shaped construction authority mismatch: id={id:?} construction={construction:?} call={call:?}");
                                }
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            self.charge_variable_work(construction.arguments.len())?;
                            let mut expressions = Vec::with_capacity(construction.arguments.len());
                            for argument in construction.arguments.iter() {
                                let value = call
                                    .args
                                    .iter()
                                    .find_map(|item| {
                                        let value = match item {
                                            telos_ast::ast::PackItem::Positional { expr, .. }
                                            | telos_ast::ast::PackItem::Labeled { value: expr, .. }
                                            | telos_ast::ast::PackItem::Expand { expr, .. } => expr,
                                        };
                                        self.body
                                            .expressions()
                                            .get(&argument.expression)
                                            .is_some_and(|analysis| analysis.range == value.range())
                                            .then_some(value)
                                    })
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                expressions.push(value);
                            }
                            work.push(Work::ConstructionNext(id, expressions, 0, Vec::new()));
                        }
                        Expr::UnqualifiedCall(call) => {
                            let id = self.expression_id(expression.range())?;
                            if self.body.expressions().get(&id).and_then(|analysis| analysis.bottom_intrinsic).is_some() {
                                let callable = self.callable_frame.as_ref().map(|frame| frame.program.callable.clone());
                                return Err(Stop::invalid(StaticEvalError::StaticRaise { callable }));
                            }
                            let construction = self
                                .body
                                .static_constructions()
                                .get(&id)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if !matches!(&construction.target, crate::identity::InvocationTargetId::DataConstructor(_))
                                || construction.arguments.len() != call.args.len()
                            {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            self.charge_variable_work(construction.arguments.len())?;
                            let mut expressions = Vec::with_capacity(construction.arguments.len());
                            for argument in construction.arguments.iter() {
                                let value = call
                                    .args
                                    .iter()
                                    .find_map(|item| {
                                        let value = match item {
                                            telos_ast::ast::PackItem::Positional { expr, .. }
                                            | telos_ast::ast::PackItem::Labeled { value: expr, .. }
                                            | telos_ast::ast::PackItem::Expand { expr, .. } => expr,
                                        };
                                        self.body
                                            .expressions()
                                            .get(&argument.expression)
                                            .is_some_and(|analysis| analysis.range == value.range())
                                            .then_some(value)
                                    })
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                expressions.push(value);
                            }
                            work.push(Work::ConstructionNext(id, expressions, 0, Vec::new()));
                        }
                        Expr::AssociatedInvoke(invoke) => {
                            let id = self.expression_id(expression.range())?;
                            let construction = self
                                .body
                                .static_constructions()
                                .get(&id)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if construction.arguments.len() != invoke.args.len() {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            self.charge_variable_work(construction.arguments.len())?;
                            let mut expressions = Vec::with_capacity(construction.arguments.len());
                            for argument in construction.arguments.iter() {
                                let item = invoke
                                    .args
                                    .iter()
                                    .find(|item| {
                                        let source = match item {
                                            telos_ast::ast::PackItem::Positional { expr, .. }
                                            | telos_ast::ast::PackItem::Labeled { value: expr, .. }
                                            | telos_ast::ast::PackItem::Expand { expr, .. } => expr,
                                        };
                                        self.body
                                            .expressions()
                                            .get(&argument.expression)
                                            .is_some_and(|analysis| analysis.range == source.range())
                                    })
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let source = match item {
                                    telos_ast::ast::PackItem::Positional { expr, .. }
                                    | telos_ast::ast::PackItem::Labeled { value: expr, .. }
                                    | telos_ast::ast::PackItem::Expand { expr, .. } => expr,
                                };
                                expressions.push(source);
                            }
                            work.push(Work::ConstructionNext(id, expressions, 0, Vec::new()));
                        }
                        Expr::AssociatedLookup(_) => {
                            let id = self.expression_id(expression.range())?;
                            let analysis = self
                                .body
                                .expressions()
                                .get(&id)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            let (Some(crate::types::denotation::SemanticDenotation::AssociatedValue(denotation)), Some(result_type)) =
                                (analysis.denotation.as_ref(), analysis.knowledge.ty())
                            else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            // A getter-shaped variant lookup names a payload-free variant of its enum.
                            let crate::types::denotation::AssociatedValueDenotation::Exact {
                                member: crate::associated::AssociatedMemberId::Variant(variant),
                                ..
                            } = denotation.as_ref()
                            else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let variant = variant.clone();
                            stack.push(self.intern_variant_static_value(&variant, result_type, Vec::new())?);
                        }
                        Expr::TypeTest(test) => {
                            let id = self.expression_id(test.range)?;
                            if self.find_type_test(id).is_none() {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            work.push(Work::AfterTypeTest(id));
                            work.push(Work::EvaluateInLane(&test.subject, SourceEvalLane::Value));
                        }
                        Expr::MatchTest(test) => {
                            let id = self.expression_id(test.range)?;
                            if !self.body.match_test_resolutions().contains_key(&id) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            work.push(Work::AfterMatchTest(id));
                            work.push(Work::EvaluateInLane(&test.subject, SourceEvalLane::Value));
                        }
                        Expr::Match(match_expr) => {
                            let expression_id = self.expression_id(match_expr.range)?;
                            if !self.body.match_resolutions().contains_key(&expression_id) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            work.push(Work::AfterMatchScrutinee(match_expr, expression_id));
                            work.push(Work::EvaluateInLane(&match_expr.value, SourceEvalLane::Value));
                        }
                        other => {
                            if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                                eprintln!("static evaluator unsupported expression: {other:?}");
                            }
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                    }
                }
                Work::EvaluateTypeForm(annotation) => {
                    let expression = self.expression_id(annotation.range)?;
                    if let Some(predicate) = self.body.proof_predicates().get(&expression) {
                        let result = self.evaluate_proof_predicate(&predicate.goal, predicate.result_type)?;
                        stack.push(self.values.intern_bool(result));
                    } else if let Some(application) = self.body.static_applications().iter().find(|item| item.expression == expression) {
                        let TypeAnnotationExpr::Application { arguments, .. } = &annotation.expr else {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        };
                        if application.signature.result_domain.is_kind() && self.source_eval_lane == SourceEvalLane::Value {
                            work.push(Work::FinishReifyKindedResult);
                        }
                        work.push(Work::StartStaticApplication(application, arguments));
                    } else {
                        self.complete_checked_type_form(expression, &mut stack)?;
                    }
                }
                Work::EvaluateBlock(block) => {
                    work.push(Work::StatementNext(StatementContainer::Block(block), 0, None));
                }
                Work::FinishRoot => {
                    if let Some(control) = pending_control.take() {
                        match control_disposition(ControlBoundary::Root, control) {
                            ControlDisposition::ConsumeReturn(result) => {
                                if root_result.replace(result).is_some() {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                }
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                        }
                    }
                }
                Work::StatementNext(container, index, last) => match container.statements().get(index) {
                    Some(Statement::Expr { expr, .. }) => {
                        let is_tail = index + 1 == container.statements().len();
                        work.push(Work::StatementAfter(container, index + 1));
                        if is_tail {
                            work.push(Work::Evaluate(expr));
                        } else {
                            work.push(Work::EvaluateInLane(expr, SourceEvalLane::Value));
                        }
                    }
                    Some(Statement::Let(binding)) => {
                        if matches!(binding.pattern, Pattern::Name { .. }) {
                            let binding_id = self.local_binding(binding)?;
                            if let Some(initializer) = &binding.value {
                                work.push(Work::StoreLocal(binding_id, container, index + 1));
                                work.push(Work::EvaluateInLane(initializer, SourceEvalLane::Value));
                            } else {
                                let slot = self.local_slot(binding_id)?;
                                self.locals[slot] = None;
                                work.push(Work::StatementNext(container, index + 1, Some(self.values.intern_unit())));
                            }
                        } else if let Some(initializer) = &binding.value {
                            work.push(Work::StoreLocalPattern(&binding.pattern, container, index + 1));
                            work.push(Work::EvaluateInLane(initializer, SourceEvalLane::Value));
                        } else {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                    }
                    Some(Statement::Return(statement)) => {
                        if let Some(expression) = &statement.value {
                            let return_lane = if self.body.is_value_result() {
                                SourceEvalLane::Value
                            } else {
                                SourceEvalLane::Kinded
                            };
                            work.push(Work::FinishReturn);
                            work.push(Work::EvaluateInLane(expression, return_lane));
                        } else {
                            pending_control = Some(EvalControl::Return(StaticEvalResult::Value(self.values.intern_unit())));
                        }
                    }
                    // Keep source-backed static evaluation aligned with
                    // canonical lowering, which represents `throw` as Raise.
                    Some(Statement::Throw { .. }) => {
                        return Err(Stop::invalid(StaticEvalError::StaticRaise { callable: None }));
                    }
                    Some(Statement::Break { .. }) => pending_control = Some(EvalControl::Break),
                    Some(Statement::Continue { .. }) => pending_control = Some(EvalControl::Continue),
                    Some(Statement::Semicolon { .. }) => {
                        work.push(Work::StatementNext(container, index + 1, Some(self.values.intern_unit())));
                    }
                    Some(Statement::For(for_stmt)) => {
                        let lane = for_stmt.lanes.first().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let source_expr_id = self.expression_id(lane.iter.range())?;
                        if let Some(lanes) = self.body.static_iteration_lanes() {
                            if !lanes.contains_key(&source_expr_id) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                        }
                        work.push(Work::AfterForSource(container, index, for_stmt));
                        work.push(Work::EvaluateInLane(&lane.iter, SourceEvalLane::Value));
                    }
                    Some(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    None => {
                        if self.completed_residual_result.is_none() && self.completed_kinded_result.is_none() {
                            stack.push(last.unwrap_or_else(|| self.values.intern_unit()));
                        }
                    }
                },
                Work::StatementAfter(container, next) => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        if container.statements().get(next).is_some() {
                            return Err(Stop::Symbolic(residual));
                        }
                        self.complete_residual_result(residual)?;
                        work.push(Work::StatementNext(container, next, None));
                        continue;
                    }
                    if self.completed_kinded_result.is_some() {
                        if container.statements().get(next).is_some() {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        work.push(Work::StatementNext(container, next, None));
                        continue;
                    }
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    work.push(Work::StatementNext(container, next, Some(value)));
                }
                Work::StoreLocal(binding, container, next) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let slot = self.local_slot(binding)?;
                    self.locals[slot] = Some(value);
                    work.push(Work::StatementNext(container, next, Some(self.values.intern_unit())));
                }
                Work::StoreLocalPattern(pattern, container, next) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let key = PatternSiteKey::new(PatternSiteKind::Declaration, pattern.range());
                    if let Some(site_res) = self.body.pattern_site_resolutions().get(&key) {
                        match match_static_pattern(
                            &self.body,
                            &site_res.pattern,
                            value,
                            self.values,
                            &self.canonical_types,
                            self.semantic_tables,
                            self.hierarchy,
                            &self.kinded_arguments,
                            self.callable_frame.as_ref().map(|frame| &frame.environment),
                            &mut self.static_budget,
                            self.budget,
                            self.cancellation,
                        ) {
                            StaticPatternMatchOutcome::Matched(bindings) => {
                                for (binding, bound_value) in bindings {
                                    let slot = self.local_slot(binding)?;
                                    self.locals[slot] = Some(bound_value);
                                }
                                work.push(Work::StatementNext(container, next, Some(self.values.intern_unit())));
                            }
                            StaticPatternMatchOutcome::NoMatch => {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            StaticPatternMatchOutcome::Symbolic => {
                                return Err(Stop::Symbolic(self.make_symbolic_residual()?));
                            }
                            StaticPatternMatchOutcome::Invalid(err) => return Err(Stop::invalid(err)),
                            StaticPatternMatchOutcome::Blocked(reason) => return Err(Stop::Blocked(reason)),
                            StaticPatternMatchOutcome::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                            StaticPatternMatchOutcome::Cancelled => return Err(Stop::Cancelled),
                            StaticPatternMatchOutcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                        }
                    } else {
                        self.bind_anonymous_let_pattern(pattern, value)?;
                        work.push(Work::StatementNext(container, next, Some(self.values.intern_unit())));
                    }
                }
                Work::AfterGetProperty(get) => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        return Err(Stop::Symbolic(residual));
                    }
                    let receiver = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let name = get.property.name().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    match self
                        .values
                        .get(receiver)
                        .map_err(|e| Stop::invalid(StaticEvalError::ValueStore(e.to_string())))?
                    {
                        StaticValueData::Record(rec_id) => {
                            let fields = self.values.get_record(*rec_id).map_err(Stop::from)?;
                            let key = crate::field_key::FieldKey::symbol(name);
                            let value = fields
                                .binary_search_by(|f| f.key.canonical_cmp(&key))
                                .ok()
                                .map(|idx| fields[idx].value)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            stack.push(value);
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    }
                }
                Work::AfterIfLet(if_let) => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        return Err(Stop::Symbolic(residual));
                    }
                    let value = if let Some(term) = self.completed_kinded_result.take() {
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if types.kind_of(term) == KindId::TYPE {
                            self.values.intern_type(term, types).map_err(Stop::from)?
                        } else {
                            self.values.intern_static_term(term, types).map_err(Stop::from)?
                        }
                    } else {
                        stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    };
                    let key = PatternSiteKey::new(PatternSiteKind::IfLet, if_let.pattern.range());
                    let site_res = self
                        .body
                        .pattern_site_resolutions()
                        .get(&key)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    match match_static_pattern(
                        &self.body,
                        &site_res.pattern,
                        value,
                        self.values,
                        &self.canonical_types,
                        self.semantic_tables,
                        self.hierarchy,
                        &self.kinded_arguments,
                        self.callable_frame.as_ref().map(|frame| &frame.environment),
                        &mut self.static_budget,
                        self.budget,
                        self.cancellation,
                    ) {
                        StaticPatternMatchOutcome::Matched(bindings) => {
                            let mut saved_locals = Vec::new();
                            for (binding, bound_value) in bindings {
                                if let Some(&slot) = self.body.local_slots().get(&binding) {
                                    let slot = slot as usize;
                                    if slot < self.locals.len() {
                                        saved_locals.push((slot, self.locals[slot]));
                                        self.locals[slot] = Some(bound_value);
                                    }
                                }
                            }
                            self.active_branch_proofs.push(&site_res.proof);
                            if if_let.else_branch.is_none() {
                                work.push(Work::DiscardToUnit);
                            }
                            work.push(Work::FinishMatchArm(saved_locals));
                            work.push(Work::Evaluate(&if_let.then_branch));
                        }
                        StaticPatternMatchOutcome::NoMatch => {
                            if let Some(else_branch) = &if_let.else_branch {
                                work.push(Work::Evaluate(else_branch));
                            } else {
                                stack.push(self.values.intern_unit());
                            }
                        }
                        StaticPatternMatchOutcome::Symbolic => {
                            return Err(Stop::Symbolic(self.make_symbolic_residual()?));
                        }
                        StaticPatternMatchOutcome::Invalid(err) => return Err(Stop::invalid(err)),
                        StaticPatternMatchOutcome::Blocked(reason) => return Err(Stop::Blocked(reason)),
                        StaticPatternMatchOutcome::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                        StaticPatternMatchOutcome::Cancelled => return Err(Stop::Cancelled),
                        StaticPatternMatchOutcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                    }
                }
                // `let P = E1 then E2`: the initializer's single value is bound,
                // then the body is the expression's value.
                Work::StoreLetBody(binding, body) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let slot = self.local_slot(binding)?;
                    self.locals[slot] = Some(value);
                    work.push(Work::Evaluate(body));
                }
                Work::AfterMatchTest(id) => {
                    let test = self
                        .body
                        .match_test_resolutions()
                        .get(&id)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if self.completed_residual_result.take().is_some() {
                        return Err(Stop::Symbolic(self.make_symbolic_residual()?));
                    }
                    let value = if let Some(term) = self.completed_kinded_result.take() {
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if types.kind_of(term) == KindId::TYPE {
                            self.values.intern_type(term, types).map_err(Stop::from)?
                        } else {
                            self.values.intern_static_term(term, types).map_err(Stop::from)?
                        }
                    } else {
                        stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    };
                    let result = if let Some(constant) = test.observed_constant_bool() {
                        constant
                    } else {
                        let outcome = match_static_pattern(
                            &self.body,
                            &test.pattern,
                            value,
                            self.values,
                            &self.canonical_types,
                            self.semantic_tables,
                            self.hierarchy,
                            &self.kinded_arguments,
                            self.callable_frame.as_ref().map(|frame| &frame.environment),
                            &mut self.static_budget,
                            self.budget,
                            self.cancellation,
                        );
                        match outcome {
                            StaticPatternMatchOutcome::Matched(_) => !test.negated,
                            StaticPatternMatchOutcome::NoMatch => test.negated,
                            StaticPatternMatchOutcome::Symbolic => {
                                let r = self.make_symbolic_residual()?;
                                return Err(Stop::Symbolic(r));
                            }
                            StaticPatternMatchOutcome::Invalid(err) => return Err(Stop::invalid(err)),
                            StaticPatternMatchOutcome::Blocked(reason) => return Err(Stop::Blocked(reason)),
                            StaticPatternMatchOutcome::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                            StaticPatternMatchOutcome::Cancelled => return Err(Stop::Cancelled),
                            StaticPatternMatchOutcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                        }
                    };
                    stack.push(self.values.intern_bool(result));
                }
                Work::AfterTypeTest(id) => {
                    use crate::checker::type_test::TypeTestClassification;
                    use crate::static_value::membership::{StaticMembership, StaticMembershipTables};
                    let test = self.find_type_test(id).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    // Even a statically decided test evaluates its subject once.
                    if self.completed_residual_result.take().is_some() {
                        return Err(Stop::Symbolic(self.make_symbolic_residual()?));
                    }
                    let value = if let Some(term) = self.completed_kinded_result.take() {
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if types.kind_of(term) == KindId::TYPE {
                            self.values.intern_type(term, types).map_err(Stop::from)?
                        } else {
                            self.values.intern_static_term(term, types).map_err(Stop::from)?
                        }
                    } else {
                        stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    };
                    let member = match &test.classification {
                        TypeTestClassification::ProvenTrue => true,
                        TypeTestClassification::ProvenFalse => false,
                        TypeTestClassification::Runtime(_) => {
                            let Some(target_type) = test.static_target_type() else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let (Some(types), Some((data, enums)), Some(hierarchy)) =
                                (evaluator_type_store_ref(&self.canonical_types), self.semantic_tables, self.hierarchy)
                            else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let mut scratch = types.clone();
                            let substitution =
                                pattern_type_substitution(&self.body, &self.kinded_arguments, self.callable_frame.as_ref().map(|frame| &frame.environment));
                            let mut context = StaticPatternMembershipContext {
                                types: &mut scratch,
                                hierarchy,
                                tables: StaticMembershipTables { data, enums },
                                substitution: &substitution,
                                query_budget: self.budget,
                            };
                            match super::pattern::checked_static_membership(self.values, value, target_type, &mut context, self.cancellation) {
                                StaticMembership::Member => true,
                                StaticMembership::NotMember => false,
                                StaticMembership::Unknown => return Err(Stop::Symbolic(self.make_symbolic_residual()?)),
                                StaticMembership::Blocked(reason) => return Err(Stop::Blocked(reason)),
                                StaticMembership::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                                StaticMembership::Cancelled => return Err(Stop::Cancelled),
                                StaticMembership::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                                StaticMembership::InternalFailure(message) => return Err(Stop::invalid(StaticEvalError::MembershipInternalFailure(message))),
                            }
                        }
                    };
                    stack.push(self.values.intern_bool(member != test.negated));
                }
                Work::AfterMatchScrutinee(match_expr, expression_id) => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        let scrutinee = self.expression_id(match_expr.value.range())?;
                        let expected = self.body.expressions().get(&scrutinee).and_then(|analysis| analysis.knowledge.ty());
                        if expected.map(StaticValueDomain::ValueType) != Some(self.residual_result_domain(residual)?) {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        // Preserve the enclosing application rather than evaluating
                        // arms speculatively or retaining a suspended match frame.
                        return Err(Stop::Symbolic(residual));
                    }
                    let scrutinee = if let Some(term) = self.completed_kinded_result.take() {
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let kind = types.kind_of(term);
                        if kind == crate::types::id::KindId::TYPE {
                            self.values.intern_type(term, types).map_err(Stop::from)?
                        } else {
                            self.values.intern_static_term(term, types).map_err(Stop::from)?
                        }
                    } else {
                        stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    };
                    work.push(Work::TryMatchArm(match_expr, expression_id, scrutinee, 0));
                }
                Work::TryMatchArm(match_expr, expression_id, scrutinee, arm_index) => {
                    if arm_index >= match_expr.arms.len() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    let resolution = self
                        .body
                        .match_resolutions()
                        .get(&expression_id)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let arm_res = resolution
                        .arms
                        .get(arm_index)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let ast_arm = match_expr
                        .arms
                        .get(arm_index)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;

                    match match_static_pattern(
                        &self.body,
                        &arm_res.pattern,
                        scrutinee,
                        self.values,
                        &self.canonical_types,
                        self.semantic_tables,
                        self.hierarchy,
                        &self.kinded_arguments,
                        self.callable_frame.as_ref().map(|frame| &frame.environment),
                        &mut self.static_budget,
                        self.budget,
                        self.cancellation,
                    ) {
                        StaticPatternMatchOutcome::Matched(bindings) => {
                            let mut saved_locals = Vec::new();
                            for (binding, value) in bindings {
                                if let Some(&slot) = self.body.local_slots().get(&binding) {
                                    let slot = slot as usize;
                                    if slot < self.locals.len() {
                                        saved_locals.push((slot, self.locals[slot]));
                                        self.locals[slot] = Some(value);
                                    }
                                }
                            }
                            self.active_branch_proofs.push(&arm_res.proof);
                            if let Some(guard) = &ast_arm.guard {
                                work.push(Work::AfterMatchGuard(match_expr, expression_id, scrutinee, arm_index, saved_locals));
                                work.push(Work::Evaluate(&guard.condition));
                            } else {
                                work.push(Work::FinishMatchArm(saved_locals));
                                match &ast_arm.branch {
                                    MatchArmBody::Expression(expr) => work.push(Work::Evaluate(expr)),
                                    MatchArmBody::Block(block) => work.push(Work::EvaluateBlock(block)),
                                }
                            }
                        }
                        StaticPatternMatchOutcome::NoMatch => {
                            work.push(Work::TryMatchArm(match_expr, expression_id, scrutinee, arm_index + 1));
                        }
                        StaticPatternMatchOutcome::Symbolic => {
                            let r = self.make_symbolic_residual()?;
                            return Err(Stop::Symbolic(r));
                        }
                        StaticPatternMatchOutcome::Invalid(err) => return Err(Stop::invalid(err)),
                        StaticPatternMatchOutcome::Blocked(reason) => return Err(Stop::Blocked(reason)),
                        StaticPatternMatchOutcome::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                        StaticPatternMatchOutcome::Cancelled => return Err(Stop::Cancelled),
                        StaticPatternMatchOutcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                    }
                }
                Work::AfterMatchGuard(match_expr, expression_id, scrutinee, arm_index, saved_locals) => {
                    if self.completed_residual_result.take().is_some() {
                        for (slot, prev) in saved_locals {
                            self.locals[slot] = prev;
                        }
                        self.active_branch_proofs.pop();
                        return Err(Stop::Symbolic(self.make_symbolic_residual()?));
                    }
                    let guard_val = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let passed = match self.values.get(guard_val) {
                        Ok(crate::static_value::store::StaticValueData::Bool(b)) => *b,
                        _ => {
                            for (slot, prev) in saved_locals {
                                self.locals[slot] = prev;
                            }
                            self.active_branch_proofs.pop();
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                    };
                    if passed {
                        let ast_arm = match_expr
                            .arms
                            .get(arm_index)
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        work.push(Work::FinishMatchArm(saved_locals));
                        match &ast_arm.branch {
                            MatchArmBody::Expression(expr) => work.push(Work::Evaluate(expr)),
                            MatchArmBody::Block(block) => work.push(Work::EvaluateBlock(block)),
                        }
                    } else {
                        for (slot, prev) in saved_locals {
                            self.locals[slot] = prev;
                        }
                        self.active_branch_proofs.pop();
                        work.push(Work::TryMatchArm(match_expr, expression_id, scrutinee, arm_index + 1));
                    }
                }
                Work::FinishMatchArm(saved_locals) => {
                    for (slot, prev) in saved_locals {
                        self.locals[slot] = prev;
                    }
                    self.active_branch_proofs.pop();
                }
                Work::DiscardToUnit => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        return Err(Stop::Symbolic(residual));
                    }
                    if self.completed_kinded_result.take().is_some() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    stack.push(self.values.intern_unit());
                }
                Work::AfterForSource(container, statement_index, for_stmt) => {
                    let lane = for_stmt.lanes.first().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let source_expr_id = self.expression_id(lane.iter.range())?;
                    let resolution = self
                        .body
                        .static_iteration_lanes()
                        .and_then(|lanes| lanes.get(&source_expr_id))
                        .filter(|resolution| resolution.source_expression == source_expr_id && resolution.source_range == lane.iter.range())
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let mode = &resolution.mode;
                    if let Some(residual) = self.completed_residual_result.take() {
                        let expected = match mode {
                            StaticIterationMode::PackValues
                            | StaticIterationMode::ReflectedPack
                            | StaticIterationMode::OrderedProductValues { .. }
                            | StaticIterationMode::UnorderedProductValues => StaticValueDomain::ValueType(resolution.source_type),
                            StaticIterationMode::TypePackTerms
                            | StaticIterationMode::OrderedProductTypes { .. }
                            | StaticIterationMode::UnorderedProductFields => {
                                let types =
                                    evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                StaticValueDomain::Kind(types.kind_of(resolution.source_type))
                            }
                        };
                        if self.residual_result_domain(residual)? != expected {
                            return Err(Stop::invalid(StaticEvalError::InvalidResultDomain));
                        }
                        // Iteration cannot inspect an open source's extent. Preserve
                        // the enclosing checked application until it becomes exact.
                        return Err(Stop::Symbolic(residual));
                    }
                    if matches!(mode, StaticIterationMode::TypePackTerms) {
                        let term = self
                            .completed_kinded_result
                            .take()
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if types.kind_of(term) != KindId::TYPE_PACK {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        let crate::types::store::TypeData::TypePack(elements) = types.get(term) else {
                            return Err(Stop::Symbolic(self.make_symbolic_residual()?));
                        };
                        let cursor = StaticIterationCursor::TypePackTerms {
                            ty: term,
                            len: elements.len(),
                            current_index: 0,
                        };
                        work.push(Work::ForNext(container, statement_index, for_stmt, cursor));
                        continue;
                    }
                    let source_val = if let Some(term) = self.completed_kinded_result.take() {
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let kind = types.kind_of(term);
                        if kind == crate::types::id::KindId::TYPE {
                            self.values.intern_type(term, types).map_err(Stop::from)?
                        } else {
                            self.values.intern_static_term(term, types).map_err(Stop::from)?
                        }
                    } else {
                        stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    };
                    let source = self.values.get(source_val).map_err(Stop::from)?;
                    if !matches!(
                        (mode, source),
                        (StaticIterationMode::PackValues | StaticIterationMode::ReflectedPack, StaticValueData::Pack(_))
                            | (
                                StaticIterationMode::OrderedProductValues { .. },
                                StaticValueData::Tuple(_) | StaticValueData::Sequence(_) | StaticValueData::Data(_) | StaticValueData::Unit
                            )
                            | (
                                StaticIterationMode::UnorderedProductValues,
                                StaticValueData::Record(_) | StaticValueData::Data(_)
                            )
                            | (
                                StaticIterationMode::TypePackTerms
                                    | StaticIterationMode::OrderedProductTypes { .. }
                                    | StaticIterationMode::UnorderedProductFields,
                                StaticValueData::Type(_)
                            )
                    ) {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    let cursor = match source {
                        StaticValueData::Pack(pack_id) => {
                            let pos = self.values.pack_positionals(*pack_id).map_err(Stop::from)?;
                            let (data, _) = self.values.get_pack(*pack_id).map_err(Stop::from)?;
                            StaticIterationCursor::Pack {
                                pack_id: *pack_id,
                                pos_len: pos.len(),
                                total_len: pos.len() + data.labeled_len as usize,
                                current_index: 0,
                            }
                        }
                        StaticValueData::Tuple(tuple_id) => {
                            let tuple = self.values.get_tuple_data(*tuple_id).map_err(Stop::from)?;
                            StaticIterationCursor::Tuple {
                                tuple_id: *tuple_id,
                                len: tuple.arity(),
                                current_index: 0,
                            }
                        }
                        StaticValueData::Sequence(seq_id) => {
                            let seq = self.values.get_sequence(*seq_id).map_err(Stop::from)?;
                            StaticIterationCursor::Sequence {
                                seq_id: *seq_id,
                                len: seq.elements().len(),
                                current_index: 0,
                            }
                        }
                        StaticValueData::Record(rec_id) => {
                            let rec = self.values.get_record(*rec_id).map_err(Stop::from)?;
                            StaticIterationCursor::Record {
                                rec_id: *rec_id,
                                len: rec.len(),
                                current_index: 0,
                            }
                        }
                        StaticValueData::Data(data_id) => {
                            let data = self.values.get_data(*data_id).map_err(Stop::from)?;
                            // Only the canonical Record facade may expose its fixed-field
                            // record representation. An arbitrary two-component data value
                            // must never be mistaken for that facade.
                            if matches!(mode, StaticIterationMode::UnorderedProductValues)
                                && data.owner == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Record)
                                && let [(_, fields), (_, tail)] = data.components.as_ref()
                                && let (Ok(StaticValueData::Record(rec_id)), Ok(StaticValueData::Variant(_))) =
                                    (self.values.get(*fields), self.values.get(*tail))
                            {
                                let rec = self.values.get_record(*rec_id).map_err(Stop::from)?;
                                StaticIterationCursor::Record {
                                    rec_id: *rec_id,
                                    len: rec.len(),
                                    current_index: 0,
                                }
                            } else {
                                let (table, _) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let info = table
                                    .data_info(&data.owner)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                charge_variable_work(&mut self.static_budget, self.cancellation, info.components.len())?;
                                let indices = projected_static_data_indices(info, data).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                StaticIterationCursor::Data {
                                    data_id: *data_id,
                                    projected_indices: indices,
                                    current_index: 0,
                                }
                            }
                        }
                        StaticValueData::Type(ty) => {
                            let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            let ty = *ty;
                            match types.get(ty) {
                                crate::types::store::TypeData::Tuple(tuple) => {
                                    if !tuple.is_closed() {
                                        let r = self.make_symbolic_residual()?;
                                        return Err(Stop::Symbolic(r));
                                    }
                                    StaticIterationCursor::TypeTuple {
                                        ty,
                                        len: tuple.elements.len(),
                                        current_index: 0,
                                    }
                                }
                                crate::types::store::TypeData::Pack(pack) => {
                                    if !pack.is_closed() {
                                        let r = self.make_symbolic_residual()?;
                                        return Err(Stop::Symbolic(r));
                                    }
                                    StaticIterationCursor::TypePack {
                                        ty,
                                        len: pack.elements.len(),
                                        current_index: 0,
                                    }
                                }
                                crate::types::store::TypeData::TypePack(elements) => StaticIterationCursor::TypeElements {
                                    elements: elements.clone(),
                                    current_index: 0,
                                },
                                crate::types::store::TypeData::LabeledTypePack(elements) => {
                                    let elem_types: Box<[TypeId]> = elements.iter().map(|e| e.element).collect();
                                    StaticIterationCursor::TypeElements {
                                        elements: elem_types,
                                        current_index: 0,
                                    }
                                }
                                _ => {
                                    if let Some((data_table, enum_table)) = self.semantic_tables {
                                        let classifier = crate::structural::StructuralClassifier::new(data_table, enum_table);
                                        let mut local_types = (*types).clone();
                                        if let Ok(Some(unordered)) = classifier.unordered_product(&mut local_types, ty) {
                                            let mut elem_types = Vec::new();
                                            for field in unordered.fields.iter() {
                                                elem_types.push(field.ty.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?);
                                            }
                                            StaticIterationCursor::TypeElements {
                                                elements: elem_types.into_boxed_slice(),
                                                current_index: 0,
                                            }
                                        } else if let Ok(Some(ordered)) = classifier.ordered_product(&mut local_types, ty) {
                                            if ordered.positional_remainder != crate::types::store::AnonymousTupleRemainder::None
                                                || ordered.labeled_remainder != crate::types::store::AnonymousTupleRemainder::None
                                            {
                                                let r = self.make_symbolic_residual()?;
                                                return Err(Stop::Symbolic(r));
                                            }
                                            let mut elem_types = Vec::new();
                                            for entry in ordered.positional_entries.iter().chain(ordered.labeled_entries.iter()) {
                                                if let Some(entry_ty) = entry.ty {
                                                    elem_types.push(entry_ty);
                                                }
                                            }
                                            StaticIterationCursor::TypeElements {
                                                elements: elem_types.into_boxed_slice(),
                                                current_index: 0,
                                            }
                                        } else {
                                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                        }
                                    } else {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                }
                            }
                        }
                        StaticValueData::Unit => StaticIterationCursor::Empty,
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    work.push(Work::ForNext(container, statement_index, for_stmt, cursor));
                }
                Work::ForNext(container, statement_index, for_stmt, cursor) => {
                    if cursor.is_done() {
                        work.push(Work::StatementNext(container, statement_index + 1, Some(self.values.intern_unit())));
                    } else {
                        self.charge_variable_work(1)?;
                        let current_item = self.fetch_cursor_item(&cursor)?;
                        let current_index = cursor.current_loop_index();
                        let lane = for_stmt.lanes.first().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let key = PatternSiteKey::new(PatternSiteKind::ForLane, lane.pattern.range());
                        let site_res = self
                            .body
                            .pattern_site_resolutions()
                            .get(&key)
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        match match_static_pattern(
                            &self.body,
                            &site_res.pattern,
                            current_item,
                            self.values,
                            &self.canonical_types,
                            self.semantic_tables,
                            self.hierarchy,
                            &self.kinded_arguments,
                            self.callable_frame.as_ref().map(|frame| &frame.environment),
                            &mut self.static_budget,
                            self.budget,
                            self.cancellation,
                        ) {
                            StaticPatternMatchOutcome::Matched(bindings) => {
                                let mut saved_locals = Vec::new();
                                for (binding, value) in bindings {
                                    if let Some(&slot) = self.body.local_slots().get(&binding) {
                                        let slot = slot as usize;
                                        if slot < self.locals.len() {
                                            saved_locals.push((slot, self.locals[slot]));
                                            self.locals[slot] = Some(value);
                                        }
                                    }
                                }
                                if let Some(index_binding) = &lane.index {
                                    let binding_id = self.for_index_binding(index_binding)?;
                                    if let Some(&slot) = self.body.local_slots().get(&binding_id) {
                                        let slot = slot as usize;
                                        if slot < self.locals.len() {
                                            saved_locals.push((slot, self.locals[slot]));
                                            let index = BigInt::from(current_index);
                                            self.charge_value_size(crate::static_eval::value_cost::bigint_shallow_bytes(&index))?;
                                            let int_val = self.values.intern_int(index);
                                            self.locals[slot] = Some(int_val);
                                        }
                                    }
                                }
                                let source_expr_id = self.expression_id(lane.iter.range())?;
                                self.current_iteration_path.push(crate::checker::static_iteration::StaticIterationPathStep {
                                    source_expression: source_expr_id,
                                    item_index: current_index,
                                });
                                work.push(Work::AfterForBody(container, statement_index, for_stmt, cursor, saved_locals));
                                // The body is an ordinary block or expression; a block
                                // body reaches the statement evaluator through `EvaluateBlock`.
                                work.push(Work::Evaluate(&for_stmt.body));
                            }
                            StaticPatternMatchOutcome::NoMatch => {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            StaticPatternMatchOutcome::Symbolic => {
                                let r = self.make_symbolic_residual()?;
                                return Err(Stop::Symbolic(r));
                            }
                            StaticPatternMatchOutcome::Invalid(err) => return Err(Stop::invalid(err)),
                            StaticPatternMatchOutcome::Blocked(reason) => return Err(Stop::Blocked(reason)),
                            StaticPatternMatchOutcome::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                            StaticPatternMatchOutcome::Cancelled => return Err(Stop::Cancelled),
                            StaticPatternMatchOutcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                        }
                    }
                }
                Work::AfterForBody(container, statement_index, for_stmt, mut cursor, saved_locals) => {
                    self.current_iteration_path.pop();
                    if pending_control.is_none() {
                        let _ = stack.pop();
                    }
                    for (slot, prev) in saved_locals {
                        self.locals[slot] = prev;
                    }
                    let control = pending_control.take();
                    match control.map(|c| control_disposition(ControlBoundary::Loop, c)) {
                        Some(ControlDisposition::ConsumeBreak) => {
                            work.push(Work::StatementNext(container, statement_index + 1, Some(self.values.intern_unit())));
                        }
                        Some(ControlDisposition::ConsumeContinue) | None => {
                            cursor.advance();
                            work.push(Work::ForNext(container, statement_index, for_stmt, cursor));
                        }
                        Some(ControlDisposition::Propagate(c)) => {
                            pending_control = Some(c);
                        }
                        Some(ControlDisposition::Invalid) | Some(ControlDisposition::ConsumeReturn(_)) => {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                    }
                }
                Work::FinishReturn => {
                    let result = if let Some(residual) = self.completed_residual_result.take() {
                        StaticEvalResult::Residual(residual)
                    } else if let Some(term) = self.completed_kinded_result.take() {
                        StaticEvalResult::KindedTerm(term)
                    } else {
                        StaticEvalResult::Value(stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?)
                    };
                    pending_control = Some(EvalControl::Return(result));
                }
                Work::StoreAssignment(binding) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let slot = self.local_slot(binding)?;
                    self.locals[slot] = Some(value);
                    stack.push(self.values.intern_unit());
                }
                Work::AfterIf(if_expression) => {
                    let observations = self
                        .predicate_observations
                        .pop()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if let Some(residual) = self.completed_residual_result.take() {
                        let condition = self.expression_id(if_expression.condition.range())?;
                        let expected = self.body.expressions().get(&condition).and_then(|analysis| analysis.knowledge.ty());
                        if expected.map(StaticValueDomain::ValueType) != Some(self.residual_result_domain(residual)?) {
                            return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                        }
                        // The branch bodies may mutate locals or return. Re-evaluate
                        // the enclosing application once its condition is exact.
                        return Err(Stop::Symbolic(residual));
                    }
                    let condition = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let StaticValueData::Bool(condition) = self.values.get(condition).map_err(Stop::from)? else {
                        return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                    };
                    let condition = *condition;
                    let proofs = self.source_condition_proofs(&if_expression.condition, condition, &observations);
                    self.condition_proof_scopes.push(proofs);
                    work.push(Work::PopConditionProofs);
                    if condition {
                        work.push(Work::Evaluate(&if_expression.then_branch));
                    } else {
                        match &if_expression.else_branch {
                            Some(branch) => work.push(Work::Evaluate(branch)),
                            None => stack.push(self.values.intern_unit()),
                        }
                    }
                }
                Work::PopConditionProofs => {
                    self.condition_proof_scopes
                        .pop()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                }
                Work::AfterWhileCondition(while_expression) => {
                    let observations = self
                        .predicate_observations
                        .pop()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if let Some(residual) = self.completed_residual_result.take() {
                        let condition = self.expression_id(while_expression.condition.range())?;
                        let expected = self.body.expressions().get(&condition).and_then(|analysis| analysis.knowledge.ty());
                        if expected.map(StaticValueDomain::ValueType) != Some(self.residual_result_domain(residual)?) {
                            return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                        }
                        return Err(Stop::Symbolic(residual));
                    }
                    let condition = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let StaticValueData::Bool(condition) = self.values.get(condition).map_err(Stop::from)? else {
                        return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                    };
                    let condition = *condition;
                    if condition {
                        let proofs = self.source_condition_proofs(&while_expression.condition, condition, &observations);
                        self.condition_proof_scopes.push(proofs);
                        work.push(Work::AfterWhileBody(while_expression));
                        work.push(Work::PopConditionProofs);
                        work.push(Work::Evaluate(&while_expression.body));
                    } else {
                        stack.push(self.values.intern_unit());
                    }
                }
                Work::AfterWhileBody(while_expression) => match pending_control.take().map(|control| control_disposition(ControlBoundary::Loop, control)) {
                    Some(ControlDisposition::ConsumeBreak) => stack.push(self.values.intern_unit()),
                    Some(ControlDisposition::ConsumeContinue) => {
                        self.predicate_observations.push(BTreeMap::new());
                        work.push(Work::AfterWhileCondition(while_expression));
                        work.push(Work::Evaluate(&while_expression.condition));
                    }
                    Some(ControlDisposition::Propagate(control)) => pending_control = Some(control),
                    Some(ControlDisposition::Invalid) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    Some(ControlDisposition::ConsumeReturn(_)) => {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    None => {
                        stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        self.predicate_observations.push(BTreeMap::new());
                        work.push(Work::AfterWhileCondition(while_expression));
                        work.push(Work::Evaluate(&while_expression.condition));
                    }
                },
                Work::FinishTuple(count) => {
                    self.charge_value_size(crate::static_eval::value_cost::tuple_shallow_bytes(count))?;
                    let Some(start) = stack.len().checked_sub(count) else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    let elements = stack.split_off(start);
                    stack.push(self.values.intern_tuple(elements).map_err(Stop::from)?);
                }
                Work::FinishRange {
                    has_lower,
                    has_upper,
                    inclusive,
                } => {
                    if inclusive && !has_upper {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    let upper = if has_upper {
                        Some(stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?)
                    } else {
                        None
                    };
                    let lower = if has_lower {
                        Some(stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?)
                    } else {
                        None
                    };
                    let range = telos_type_meta::range_value::StaticRange::try_new(
                        lower.map(|val| static_range_bound(self.values, val)).transpose()?,
                        upper.map(|val| static_range_bound(self.values, val)).transpose()?,
                        inclusive,
                    )
                    .map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    self.charge_value_size(crate::static_eval::value_cost::range_shallow_bytes(&range))?;
                    let val = self.values.intern_range(range);
                    stack.push(val);
                }
                Work::FinishStaticTupleSlice => {
                    let range_val = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let receiver = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let range = match self.values.get(range_val).map_err(Stop::from)? {
                        StaticValueData::Range(range) => (**range).clone(),
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    let (pos_len, lab_len) = match *self.values.get(receiver).map_err(Stop::from)? {
                        StaticValueData::Unit => (0usize, 0usize),
                        StaticValueData::Tuple(id) => {
                            let data = self.values.get_tuple_data(id).map_err(Stop::from)?;
                            (data.positional_len as usize, data.labeled_len as usize)
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    let size = pos_len + lab_len;
                    let (start, end) = range
                        .raw_slice_bounds(size)
                        .map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let end = end.max(start);
                    let pos_start = start.min(pos_len) as u32;
                    let pos_end = end.min(pos_len) as u32;
                    let lab_start = start.saturating_sub(pos_len) as u32;
                    let lab_end = end.saturating_sub(pos_len) as u32;
                    let sliced = self
                        .values
                        .intern_tuple_slice(receiver, pos_start, pos_end - pos_start, lab_start, lab_end - lab_start)
                        .map_err(Stop::from)?;
                    let slice_len = (pos_end - pos_start) as usize + (lab_end - lab_start) as usize;
                    self.charge_value_size(crate::static_eval::value_cost::tuple_shallow_bytes(slice_len))?;
                    stack.push(sliced);
                }
                Work::FinishStaticTupleLookup { operation, option_result } => {
                    use crate::core_surface::tuple_calls::CanonicalTupleCallOperation as Op;
                    let key = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let receiver = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let found = match (operation, self.values.get(receiver).map_err(Stop::from)?.clone()) {
                        (Op::RaisingIntegerLookup | Op::SafeIntegerLookup, StaticValueData::Unit) => None,
                        (Op::RaisingIntegerLookup | Op::SafeIntegerLookup, StaticValueData::Tuple(id)) => {
                            let StaticValueData::Int(idx) = self.values.get(key).map_err(Stop::from)? else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let data = self.values.get_tuple_data(id).map_err(Stop::from)?;
                            let size = data.arity();
                            let idx_bi = idx.to_bigint();
                            let resolved = if idx_bi.sign() == num_bigint::Sign::Minus {
                                let adjusted = num_bigint::BigInt::from(size) + &idx_bi;
                                if adjusted.sign() == num_bigint::Sign::Minus {
                                    None
                                } else {
                                    usize::try_from(&adjusted).ok().filter(|&i| i < size)
                                }
                            } else {
                                usize::try_from(&idx_bi).ok().filter(|&i| i < size)
                            };
                            match resolved {
                                Some(i) => Some(self.values.tuple_value_at(id, i).map_err(Stop::from)?),
                                None => None,
                            }
                        }
                        (Op::RaisingSymbolLookup | Op::SafeSymbolLookup, StaticValueData::Unit) => None,
                        (Op::RaisingSymbolLookup | Op::SafeSymbolLookup, StaticValueData::Tuple(id)) => {
                            let StaticValueData::Symbol(sym) = self.values.get(key).map_err(Stop::from)? else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                            let sym = *sym;
                            let idx = self.values.tuple_labels(id).map_err(Stop::from)?.iter().position(|&l| l == sym);
                            match idx {
                                Some(i) => {
                                    let vid = self.values.tuple_labeled_value_ids(id).map_err(Stop::from)?[i];
                                    Some(StaticValueRef::new(self.values.id(), vid))
                                }
                                None => None,
                            }
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    match operation {
                        Op::RaisingIntegerLookup | Op::RaisingSymbolLookup => {
                            let value = found.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            stack.push(value);
                        }
                        Op::SafeIntegerLookup | Op::SafeSymbolLookup => {
                            let result_type = option_result.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            let option_val = self.build_static_tuple_option_result(result_type, found)?;
                            stack.push(option_val);
                        }
                        Op::RangeSlice => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    }
                }
                Work::TupleNext(tuple, construction, index, accumulator) => {
                    if index == tuple.entries.len() {
                        if construction.contributions.len() != index {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        if !accumulator.symbolic {
                            stack.push(self.intern_tuple_static_lanes(accumulator.positionals, accumulator.labeled)?);
                        } else {
                            let result_type = construction.result_type.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            let residual = self.intern_tuple_residual_entries(accumulator.entries.into_boxed_slice(), result_type)?;
                            self.complete_residual_result(residual)?;
                        }
                        continue;
                    }

                    let entry = tuple.entries.get(index).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let contribution = construction
                        .contributions
                        .get(index)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    match (entry, contribution) {
                        (
                            TupleLiteralEntry::Positional { expr, .. },
                            TupleConstructionContribution::Positional {
                                source_range,
                                value_expression,
                                ..
                            },
                        ) if *source_range == expr.range() && *value_expression == self.expression_id(expr.range())? => {
                            work.push(Work::TuplePositionalReady(tuple, construction, index + 1, accumulator));
                            work.push(Work::Evaluate(expr));
                        }
                        (
                            TupleLiteralEntry::Labeled { label, value, range },
                            TupleConstructionContribution::Labeled {
                                source_range,
                                label: checked_label,
                                value_expression,
                                ..
                            },
                        ) if *source_range == *range && *value_expression == self.expression_id(value.range())? => match checked_label {
                            TupleConstructionLabelEvidence::Exact { symbol, key_expression: None } => {
                                Self::reserve_tuple_label(&accumulator, Some(symbol.as_ref()))?;
                                work.push(Work::TupleLabeledValueReady(
                                    tuple,
                                    construction,
                                    index + 1,
                                    accumulator,
                                    Some(symbol.clone()),
                                    None,
                                ));
                                work.push(Work::Evaluate(value));
                            }
                            TupleConstructionLabelEvidence::Exact {
                                key_expression: Some(expected_key),
                                ..
                            }
                            | TupleConstructionLabelEvidence::Runtime { key_expression: expected_key } => {
                                let ProductLabel::Computed { expr: key, .. } = label else {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                };
                                if self.expression_id(key.range())? != *expected_key {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                }
                                work.push(Work::TupleLabelKeyReady(tuple, construction, index, accumulator));
                                work.push(Work::Evaluate(key));
                            }
                        },
                        (
                            TupleLiteralEntry::Expand { mode, expr, range },
                            TupleConstructionContribution::Expand {
                                source_range,
                                mode: checked_mode,
                                value_expression,
                                ..
                            },
                        ) if *source_range == *range && *mode == *checked_mode && *value_expression == self.expression_id(expr.range())? => {
                            work.push(Work::TupleExpansionReady(tuple, construction, index + 1, accumulator));
                            work.push(Work::Evaluate(expr));
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    }
                }
                Work::TuplePositionalReady(tuple, construction, next, mut accumulator) => {
                    let term = self.take_completed_term(&mut stack)?;
                    Self::append_tuple_positional(&mut accumulator, term);
                    work.push(Work::TupleNext(tuple, construction, next, accumulator));
                }
                Work::TupleLabelKeyReady(tuple, construction, index, accumulator) => {
                    let key_term = self.take_completed_term(&mut stack)?;
                    let contribution = construction
                        .contributions
                        .get(index)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let TupleConstructionContribution::Labeled { label: checked_label, .. } = contribution else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    let (exact_label, dynamic_label) = match key_term {
                        StaticEvalTerm::Value(value) => {
                            let spelling = self
                                .static_symbol_spelling(value)?
                                .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidResultDomain))?;
                            if let TupleConstructionLabelEvidence::Exact { symbol, .. } = checked_label
                                && spelling.as_ref() != symbol.as_ref()
                            {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            (Some(spelling), None)
                        }
                        StaticEvalTerm::Residual(_) => (None, Some(key_term)),
                        StaticEvalTerm::Kinded(_) => return Err(Stop::invalid(StaticEvalError::InvalidResultDomain)),
                    };
                    Self::reserve_tuple_label(&accumulator, exact_label.as_deref())?;
                    let TupleLiteralEntry::Labeled { value, .. } =
                        tuple.entries.get(index).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    work.push(Work::TupleLabeledValueReady(
                        tuple,
                        construction,
                        index + 1,
                        accumulator,
                        exact_label,
                        dynamic_label,
                    ));
                    work.push(Work::Evaluate(value));
                }
                Work::TupleLabeledValueReady(tuple, construction, next, mut accumulator, exact_label, dynamic_label) => {
                    let value = self.take_completed_term(&mut stack)?;
                    Self::append_tuple_labeled_term(&mut accumulator, exact_label, dynamic_label, value)?;
                    work.push(Work::TupleNext(tuple, construction, next, accumulator));
                }
                Work::TupleExpansionReady(tuple, construction, next, mut accumulator) => {
                    let term = self.take_completed_term(&mut stack)?;
                    let index = next.checked_sub(1).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let contribution = construction
                        .contributions
                        .get(index)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let TupleConstructionContribution::Expand { mode, admission, .. } = contribution else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    self.append_tuple_expansion(&mut accumulator, *mode, admission, term)?;
                    work.push(Work::TupleNext(tuple, construction, next, accumulator));
                }
                Work::SequenceNext(literal, resolution, index, elements) => {
                    let Some(element) = literal.elements.get(index) else {
                        charge_variable_work(&mut self.static_budget, self.cancellation, elements.len())?;
                        self.charge_value_size(crate::static_eval::value_cost::sequence_shallow_bytes(elements.len()))?;
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let extent_holds = match resolution.construction {
                            SequenceConstructionPlan::Fixed { .. } => true,
                            SequenceConstructionPlan::VectorIdentitySpread { extent, .. } => static_extent_matches_count(types, extent, elements.len()),
                            SequenceConstructionPlan::Expanded if resolution.family == SequenceLiteralFamily::Vector => {
                                vector_extent_matches_count(types, resolution.result_type, elements.len())
                            }
                            SequenceConstructionPlan::Expanded => true,
                        };
                        if !extent_holds {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        stack.push(self.values.intern_sequence(resolution.result_type, elements, types).map_err(Stop::from)?);
                        continue;
                    };
                    match element {
                        BracketLiteralElement::Element { expr, .. } => {
                            work.push(Work::SequenceElementReady(literal, resolution, index + 1, elements));
                            work.push(Work::Evaluate(expr));
                        }
                        BracketLiteralElement::Expansion { expr, range } => {
                            let proof = *resolution
                                .exact_expansions
                                .get(range)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            work.push(Work::SequenceExpansionReady(literal, resolution, index + 1, elements, *range, proof));
                            work.push(Work::Evaluate(expr));
                        }
                    }
                }
                Work::SequenceElementReady(literal, resolution, next, mut elements) => {
                    elements.push(stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?);
                    work.push(Work::SequenceNext(literal, resolution, next, elements));
                }
                Work::SequenceExpansionReady(literal, resolution, next, mut elements, range, proof) => {
                    let source = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let source_owned: Vec<StaticValueRef>;
                    let source_slice: &[StaticValueRef] = match (proof, self.values.get(source).map_err(Stop::from)?) {
                        (SequenceExpansionResolution::TuplePositionals { extent }, StaticValueData::Unit) => {
                            if !static_extent_matches_count(types, extent, 0) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            &[]
                        }
                        (SequenceExpansionResolution::TuplePositionals { extent }, StaticValueData::Tuple(tuple)) => {
                            source_owned = self.values.get_tuple(*tuple).map_err(Stop::from)?;
                            if !static_extent_matches_count(types, extent, source_owned.len()) {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            &source_owned
                        }
                        (SequenceExpansionResolution::VectorStorage { extent }, StaticValueData::Sequence(sequence)) => {
                            let sequence = self.values.get_sequence(*sequence).map_err(Stop::from)?;
                            if !vector_has_extent(types, sequence.result_type(), extent)
                                || !static_extent_matches_count(types, extent, sequence.elements().len())
                            {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            sequence.elements()
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    // Expansion work is proportional to the number of copied
                    // children and is charged before growing the destination.
                    charge_variable_work(&mut self.static_budget, self.cancellation, source_slice.len())?;
                    elements.extend_from_slice(source_slice);
                    if let SequenceConstructionPlan::VectorIdentitySpread { source_range, extent } = resolution.construction {
                        if source_range != range
                            || resolution.extent != Some(extent)
                            || !vector_has_extent(types, resolution.result_type, extent)
                            || !static_extent_matches_count(types, extent, elements.len())
                        {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                    }
                    work.push(Work::SequenceNext(literal, resolution, next, elements));
                }
                Work::RecordNext(expression_id, fields, index, accumulated) => {
                    let Some(field) = fields.get(index).copied() else {
                        self.charge_variable_work(accumulated.len())?;
                        if accumulated.iter().all(|(_, term)| matches!(term, StaticEvalTerm::Value(_))) {
                            let bytes = crate::static_eval::value_cost::record_shallow_bytes(accumulated.iter().map(|(key, _)| key), self.cancellation);
                            self.charge_value_size(bytes)?;
                            let values = accumulated
                                .into_iter()
                                .map(|(key, term)| match term {
                                    StaticEvalTerm::Value(value) => (key, value),
                                    _ => unreachable!("all Record fields were reduced"),
                                })
                                .collect::<Vec<_>>();
                            stack.push(self.values.intern_record(values).map_err(Stop::from)?);
                        } else {
                            let result_type = self
                                .body
                                .expressions()
                                .get(&expression_id)
                                .and_then(|analysis| analysis.knowledge.ty())
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            let residual = self.intern_record_residual_node(accumulated, result_type)?;
                            self.complete_residual_result(residual)?;
                        }
                        continue;
                    };
                    match &field.label {
                        ProductLabel::Static { symbol, .. } => {
                            let name = canonical_symbol_spelling(symbol).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            work.push(Work::RecordValueReady(expression_id, fields, index + 1, accumulated, FieldKey::symbol(name)));
                            work.push(Work::Evaluate(&field.value));
                        }
                        ProductLabel::Computed { expr, .. } => {
                            work.push(Work::RecordKeyReady(expression_id, fields, index + 1, accumulated, &field.value));
                            work.push(Work::Evaluate(expr));
                        }
                    }
                }
                Work::RecordKeyReady(expression_id, fields, next_index, accumulated, value) => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        return Err(Stop::Symbolic(residual));
                    }
                    let key_value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let work_units = match self.values.get(key_value).map_err(Stop::from)? {
                        StaticValueData::String(id) => self
                            .values
                            .get_string(*id)
                            .ok_or_else(|| Stop::from(crate::static_value::StaticValueStoreError::UnknownValue(id.raw())))?
                            .len(),
                        StaticValueData::Symbol(id) => self
                            .values
                            .get_symbol(*id)
                            .ok_or_else(|| Stop::from(crate::static_value::StaticValueStoreError::UnknownValue(id.raw())))?
                            .len(),
                        _ => 1,
                    };
                    self.charge_variable_work(work_units)?;
                    let key = self.values.field_key_of(key_value).map_err(Stop::from)?;
                    work.push(Work::RecordValueReady(expression_id, fields, next_index, accumulated, key));
                    work.push(Work::Evaluate(value));
                }
                Work::RecordValueReady(expression_id, fields, next_index, mut accumulated, key) => {
                    let value = if let Some(residual) = self.completed_residual_result.take() {
                        StaticEvalTerm::Residual(residual)
                    } else {
                        StaticEvalTerm::Value(stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?)
                    };
                    accumulated.push((key, value));
                    work.push(Work::RecordNext(expression_id, fields, next_index, accumulated));
                }
                Work::ConstructionNext(id, expressions, index, mut terms) => {
                    if index > 0 {
                        let term = if let Some(residual) = self.completed_residual_result.take() {
                            StaticEvalTerm::Residual(residual)
                        } else if let Some(ty) = self.completed_kinded_result.take() {
                            StaticEvalTerm::Value(self.intern_kinded_static_value(ty)?)
                        } else {
                            StaticEvalTerm::Value(stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?)
                        };
                        terms.push(term);
                    }
                    if let Some(&expression) = expressions.get(index) {
                        work.push(Work::ConstructionNext(id, expressions, index + 1, terms));
                        work.push(Work::Evaluate(expression));
                    } else if index != expressions.len() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    } else {
                        self.charge_variable_work(terms.len())?;
                        match self.finish_checked_construction(id, terms)? {
                            StaticEvalTerm::Value(value) => stack.push(value),
                            StaticEvalTerm::Residual(residual) => self.complete_residual_result(residual)?,
                            StaticEvalTerm::Kinded(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                        }
                    }
                }
                Work::PopTrace => {
                    self.trace.pop();
                }
                Work::ApplyBinary(id) => {
                    let right = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let left = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let operation = self
                        .body
                        .static_operations()
                        .get(&id)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedOperation(id)))?;
                    if operation.operation != StaticIntrinsicOperation::NumberAdd {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedOperation(id)));
                    }
                    self.charge_binary_operation(StaticBinaryOp::Add, left, right)?;
                    let sum = match (self.values.get(left).map_err(Stop::from)?, self.values.get(right).map_err(Stop::from)?) {
                        (StaticValueData::Int(left), StaticValueData::Int(right)) => left.to_bigint() + right.to_bigint(),
                        _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                    };
                    stack.push(self.values.intern_int(sum));
                }
                Work::AfterLogicalLeft(binary) => {
                    let left = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let StaticValueData::Bool(condition) = self.values.get(left).map_err(Stop::from)? else {
                        return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                    };
                    match (&binary.op, condition) {
                        (BinaryOp::And, false) | (BinaryOp::Or, true) => stack.push(self.values.intern_bool(*condition)),
                        (BinaryOp::And, true) => {
                            let proofs = self
                                .predicate_observations
                                .last()
                                .map(|observations| self.source_condition_proofs(&binary.left, true, observations))
                                .unwrap_or_default();
                            self.condition_proof_scopes.push(proofs);
                            work.push(Work::FinishAnd);
                            work.push(Work::PopConditionProofs);
                            work.push(Work::Evaluate(&binary.right));
                        }
                        (BinaryOp::Or, false) => {
                            work.push(Work::FinishOr);
                            work.push(Work::Evaluate(&binary.right));
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    }
                }
                Work::FinishAnd | Work::FinishOr => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if !matches!(self.values.get(value).map_err(Stop::from)?, StaticValueData::Bool(_)) {
                        return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                    }
                    stack.push(value);
                }
                Work::StartStaticApplication(application, syntax_arguments) => {
                    self.push_trace(StaticEvalTraceFrame::Application {
                        target: application.target.clone(),
                        source_range: application.source_range,
                    })?;
                    if syntax_arguments.len() != application.arguments.len() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    if self.pending_application_arguments.contains_key(&application.id) {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    self.pending_application_arguments
                        .insert(application.id.clone(), vec![None; application.arguments.len()]);
                    work.push(Work::AbortStaticApplication(application.id.clone()));
                    work.push(Work::EnterStaticApplication(application));
                    for (checked, syntax) in application.arguments.iter().zip(syntax_arguments).rev() {
                        match checked {
                            crate::static_definition::CheckedStaticApplicationArgument::Kinded { parameter_index, term } => {
                                let arguments = self
                                    .pending_application_arguments
                                    .get_mut(&application.id)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let slot = arguments
                                    .get_mut(*parameter_index as usize)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                *slot = Some(StaticArgument::Kinded(*term));
                            }
                            crate::static_definition::CheckedStaticApplicationArgument::Value { parameter_index, expression } => {
                                work.push(Work::StoreStaticArgument(application.id.clone(), *parameter_index));
                                match syntax {
                                    GenericArgumentSyntax::Value(expression) => work.push(Work::EvaluateInLane(expression, SourceEvalLane::Value)),
                                    GenericArgumentSyntax::Single(annotation) => match &annotation.expr {
                                        TypeAnnotationExpr::Reference(reference) if reference.members.is_empty() => {
                                            work.push(Work::EvaluateStaticValueReference(*expression));
                                        }
                                        _ => work.push(Work::EvaluateTypeFormInLane(annotation, SourceEvalLane::Value)),
                                    },
                                    GenericArgumentSyntax::Labeled { .. }
                                    | GenericArgumentSyntax::Expansion(_)
                                    | GenericArgumentSyntax::Remainder(_)
                                    | GenericArgumentSyntax::InferenceHole { .. } => {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                }
                            }
                            crate::static_definition::CheckedStaticApplicationArgument::KindedExpression { parameter_index, expression } => {
                                let nested = self
                                    .body
                                    .static_applications()
                                    .iter()
                                    .find(|candidate| candidate.expression == *expression)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let annotation = match syntax {
                                    GenericArgumentSyntax::Single(annotation) => annotation,
                                    GenericArgumentSyntax::Value(expression) => match &**expression {
                                        Expr::TypeForm(annotation) => annotation.as_ref(),
                                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                                    },
                                    GenericArgumentSyntax::Labeled { .. }
                                    | GenericArgumentSyntax::Expansion(_)
                                    | GenericArgumentSyntax::Remainder(_)
                                    | GenericArgumentSyntax::InferenceHole { .. } => {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                };
                                let TypeAnnotationExpr::Application { arguments, .. } = &annotation.expr else {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                };
                                work.push(Work::StoreStaticKindedArgument(application.id.clone(), *parameter_index));
                                work.push(Work::StartStaticApplication(nested, arguments.as_slice()));
                            }
                        }
                    }
                }
                Work::EvaluateStaticValueReference(expression) => {
                    let analysis = self
                        .find_expression_analysis(expression)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if analysis.binding_read.is_some() {
                        work.push(Work::EvaluateBinding(expression));
                    } else if let Some(crate::types::denotation::SemanticDenotation::TypeForm(ty)) = analysis.denotation.as_ref() {
                        let (ty, range) = (*ty, analysis.range);
                        self.static_budget.charge_fuel(1).map_err(Stop::Budget)?;
                        let value = self.evaluate_reified_type_value(ty, range)?;
                        stack.push(value);
                    } else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                }
                Work::EvaluateBinding(expression) => match self.read_binding_value(expression)? {
                    StaticEvalTerm::Value(value) => stack.push(value),
                    StaticEvalTerm::Residual(residual) => self.complete_residual_result(residual)?,
                    StaticEvalTerm::Kinded(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                },
                Work::StoreStaticArgument(application, index) => {
                    let argument = if let Some(residual) = self.completed_residual_result.take() {
                        StaticArgument::Residual(residual)
                    } else if let Some(ty) = self.completed_kinded_result.take() {
                        let value = self.evaluate_reified_type_value(ty, SourceRange::default())?;
                        StaticArgument::Value(value)
                    } else {
                        let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        StaticArgument::Value(value)
                    };
                    let arguments = self
                        .pending_application_arguments
                        .get_mut(&application)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let slot = arguments
                        .get_mut(index as usize)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    *slot = Some(argument);
                }
                Work::StoreStaticKindedArgument(application, index) => {
                    let argument = if let Some(residual) = self.completed_residual_result.take() {
                        StaticArgument::Residual(residual)
                    } else {
                        let term = self
                            .completed_kinded_result
                            .take()
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        StaticArgument::Kinded(term)
                    };
                    let arguments = self
                        .pending_application_arguments
                        .get_mut(&application)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let slot = arguments
                        .get_mut(index as usize)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    *slot = Some(argument);
                }
                Work::EnterStaticApplication(application) => {
                    let definitions = self
                        .definitions
                        .ok_or_else(|| Stop::invalid(StaticEvalError::MissingStaticDefinition(application.target.clone())))?;
                    let product = definitions
                        .get(&application.target)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::MissingStaticDefinition(application.target.clone())))?;
                    if product.definition.signature != application.signature {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    let canonical_parent = self.body.canonical_definition().is_some();
                    let (target_program, target_body) = if canonical_parent {
                        (
                            Some(
                                product
                                    .canonical_program
                                    .as_deref()
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(application.target.clone())))?,
                            ),
                            None,
                        )
                    } else if let Some(body) = product.checked_body.as_deref() {
                        (None, Some(body))
                    } else if let Some(program) = product.canonical_program.as_deref() {
                        (Some(program), None)
                    } else {
                        return Err(Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(application.target.clone())));
                    };
                    let args = self
                        .pending_application_arguments
                        .remove(&application.id)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let args = args
                        .into_iter()
                        .map(|argument| argument.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression)))
                        .collect::<Result<Vec<_>, _>>()?;
                    let mut args = args;
                    for argument in &mut args {
                        if let StaticArgument::Kinded(term) = argument {
                            *term = self.specialize_active_kinded_term(*term, application.source_range)?;
                        }
                    }
                    self.residualize_open_type_arguments(&mut args)?;
                    self.validate_application_arguments(&product.definition.signature, &args)?;
                    if target_program.is_some_and(|program| canonical_definition_layout_error(&product.definition, program, &args).is_some())
                        || target_body.is_some_and(|body| body.result != product.definition.signature.result_domain)
                    {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }

                    let environment = self.capture_residual_environment()?;
                    let trusted_context = self.capture_trusted_branch_context();
                    let application_env = environment
                        .application_identity_projection()
                        .with_trusted_branch_context(trusted_context.clone());
                    let key = StaticApplicationKey::new(application.target.clone(), args.iter().copied(), application_env);
                    let memo_key = StaticApplicationMemoKey::new(&key, target_program.is_some());
                    if let Some(&cycle_start) = self.active_application_index.get(&key) {
                        return Err(Stop::Recursive(self.make_cycle(&key, Some(application.source_range), cycle_start)));
                    }
                    if let Some(memoized) = self.application_memo.get(&memo_key).cloned() {
                        if self.static_budget.can_charge_cost(memoized.cost).is_ok() {
                            self.memo_hits = self.memo_hits.saturating_add(1);
                            self.replay_memo_cost(memoized.cost)?;
                            self.trace.pop();
                            match memoized.result {
                                StaticMemoResult::Reduced(StaticEvalTerm::Value(value)) => stack.push(value),
                                StaticMemoResult::Reduced(StaticEvalTerm::Kinded(ty)) => {
                                    if self.completed_kinded_result.replace(ty).is_some() {
                                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                    }
                                }
                                StaticMemoResult::Reduced(StaticEvalTerm::Residual(residual)) | StaticMemoResult::Symbolic(residual) => {
                                    self.complete_residual_result(residual)?;
                                }
                            }
                            continue;
                        }
                    }

                    self.begin_memo_scope()?;
                    if args.iter().any(|argument| matches!(argument, StaticArgument::Residual(_))) {
                        let residual_arguments = args
                            .iter()
                            .map(|argument| match argument {
                                StaticArgument::Kinded(term) => StaticEvalTerm::Kinded(*term),
                                StaticArgument::Value(value) => StaticEvalTerm::Value(*value),
                                StaticArgument::Residual(residual) => StaticEvalTerm::Residual(*residual),
                            })
                            .collect::<Vec<_>>()
                            .into_boxed_slice();
                        let residual = {
                            let budget = &mut self.static_budget;
                            let store = if let Some(ref mut residuals) = self.residuals {
                                residuals
                            } else {
                                self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
                            };
                            store
                                .intern_with_trusted_context(
                                    StaticResidualData::Apply {
                                        application: StaticResidualApplication {
                                            definition: application.target.clone(),
                                            arguments: residual_arguments,
                                            environment: environment.clone(),
                                        },
                                        result_domain: product.definition.signature.result_domain,
                                    },
                                    trusted_context,
                                    budget,
                                )
                                .map_err(Stop::from)?
                        };
                        let cost = self.finish_memo_scope()?;
                        if let Some(cost) = cost {
                            self.application_memo.insert(
                                memo_key,
                                StaticMemoEntry {
                                    result: StaticMemoResult::Symbolic(residual),
                                    cost,
                                },
                            );
                        }
                        self.trace.pop();
                        self.complete_residual_result(residual)?;
                        continue;
                    }

                    let stack_base = stack.len();
                    self.save_current_frame();
                    let load_result = match (target_program, target_body) {
                        (Some(program), _) => self.load_canonical_frame(&product.definition, program, &args),
                        (None, Some(body)) => self.load_frame(body, &args),
                        (None, None) => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    if let Err(error) = load_result {
                        self.restore_frame()?;
                        return Err(error);
                    }
                    let active_index = self.active_applications.len();
                    self.active_application_index.insert(key.clone(), active_index);
                    self.active_applications.push(key.clone());
                    self.active_application_ranges.push(Some(application.source_range));
                    self.current_application_key = Some(key.clone());
                    self.inherited_specialization_environment = key.environment.to_specialization_key();
                    self.push_trace(StaticEvalTraceFrame::Definition(application.target.clone()))?;
                    work.push(Work::FinishStaticApplication(Some(application.id.clone()), memo_key, stack_base));
                    if let Some(program) = target_program {
                        work.push(Work::EvaluateOperational(&program.root));
                    } else if let Some(body) = target_body {
                        match &body.root {
                            crate::static_definition::StaticDefinitionBodyRepr::Expression(expression) => work.push(Work::Evaluate(expression)),
                            crate::static_definition::StaticDefinitionBodyRepr::Block(block) => work.push(Work::EvaluateBlock(block)),
                            crate::static_definition::StaticDefinitionBodyRepr::TypeForm(annotation) => work.push(Work::EvaluateTypeForm(annotation)),
                            crate::static_definition::StaticDefinitionBodyRepr::Operational(template) => work.push(Work::EvaluateOperational(&template.root)),
                        }
                    }
                }
                Work::FinishStaticApplication(application, memo_key, stack_base) => {
                    let key = memo_key.application.clone();
                    let pending_arguments = application.as_ref().is_some_and(|id| self.pending_application_arguments.contains_key(id));
                    let control = pending_control.take();
                    let disposition = control.map(|control| control_disposition(ControlBoundary::StaticApplication, control));
                    let returned = match disposition {
                        Some(ControlDisposition::ConsumeReturn(result)) => Some(result),
                        None => {
                            if let Some(residual) = self.completed_residual_result.take() {
                                Some(StaticEvalResult::Residual(residual))
                            } else if let Some(term) = self.completed_kinded_result.take() {
                                Some(StaticEvalResult::KindedTerm(term))
                            } else if stack.len() == stack_base.saturating_add(1) {
                                Some(StaticEvalResult::Value(stack[stack_base]))
                            } else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                        }
                        _ => None,
                    };
                    let validated_result = returned.map(|result| self.validate_result_domain(result));
                    let cost = self.finish_memo_scope()?;
                    self.pop_active_application(&key)?;
                    self.trace.pop();
                    if application.is_some() {
                        self.trace.pop();
                    }
                    self.restore_frame()?;
                    if pending_arguments {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    if let Some(result) = validated_result {
                        let result = result?;
                        stack.truncate(stack_base);
                        let memoized = match result {
                            StaticEvalResult::Value(value) => {
                                stack.push(value);
                                StaticMemoResult::Reduced(StaticEvalTerm::Value(value))
                            }
                            StaticEvalResult::KindedTerm(term) => {
                                if self.completed_kinded_result.replace(term).is_some() {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                }
                                StaticMemoResult::Reduced(StaticEvalTerm::Kinded(term))
                            }
                            StaticEvalResult::Residual(residual) => {
                                self.complete_residual_result(residual)?;
                                StaticMemoResult::Symbolic(residual)
                            }
                        };
                        if let Some(cost) = cost {
                            self.application_memo.insert(memo_key, StaticMemoEntry { result: memoized, cost });
                        }
                    }
                    if matches!(disposition, Some(ControlDisposition::Invalid)) {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                }
                Work::FinishReifyKindedResult => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        self.complete_residual_result(residual)?;
                    } else if let Some(ty) = self.completed_kinded_result.take() {
                        let value = self.evaluate_reified_type_value(ty, SourceRange::default())?;
                        stack.push(value);
                    } else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                }
                Work::FinishDenoteTypeValue { stack_base, expected_kind } => {
                    if let Some(residual) = self.completed_residual_result.take() {
                        if stack.len() != stack_base {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        self.complete_residual_result(residual)?;
                        continue;
                    }
                    if self.completed_kinded_result.is_some() || stack.len() != stack_base.saturating_add(1) {
                        return Err(Stop::invalid(StaticEvalError::InvalidResultDomain));
                    }
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::InvalidResultDomain))?;
                    let ty = match self.values.get(value).map_err(Stop::from)? {
                        StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => *ty,
                        _ => return Err(Stop::invalid(StaticEvalError::InvalidResultDomain)),
                    };
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if types.kind_of(ty) != expected_kind {
                        return Err(Stop::invalid(StaticEvalError::InvalidResultDomain));
                    }
                    if self.completed_kinded_result.replace(ty).is_some() || self.completed_residual_result.is_some() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                }
                Work::AbortStaticApplication(application) => {
                    if pending_control.is_some() {
                        self.pending_application_arguments.remove(&application);
                        self.trace.pop();
                    }
                }
                Work::EvaluateOperational(node) => match node {
                    OperationalNode::Constant(val) => {
                        self.charge_literal_value(*val)?;
                        stack.push(*val);
                    }
                    OperationalNode::ReadStaticConstant(symbol) => {
                        stack.push(self.read_static_constant_value(symbol)?);
                    }
                    OperationalNode::ReadParameter(index) if self.callable_frame.is_some() => {
                        let Some(StaticArgument::Value(value)) = self.canonical_arguments.get(*index as usize).copied() else {
                            return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: *index }));
                        };
                        stack.push(value);
                    }
                    OperationalNode::ReadParameter(index) => {
                        let mut found = false;
                        match self.body {
                            EvaluatorBody::CanonicalDefinition { definition, .. } => {
                                let Some(parameter) = definition.signature.parameters.get(*index as usize) else {
                                    return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: *index }));
                                };
                                if parameter.index != *index {
                                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                                }
                                match self.canonical_arguments.get(*index as usize).copied() {
                                    Some(StaticArgument::Value(value)) if matches!(parameter.domain, StaticValueDomain::ValueType(_)) => {
                                        stack.push(value);
                                        found = true;
                                    }
                                    Some(StaticArgument::Kinded(ty)) if matches!(parameter.domain, StaticValueDomain::Kind(_)) => {
                                        self.completed_kinded_result = Some(ty);
                                        found = true;
                                    }
                                    Some(StaticArgument::Residual(residual)) => {
                                        self.complete_residual_result(residual)?;
                                        found = true;
                                    }
                                    _ => return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: *index })),
                                }
                            }
                            EvaluatorBody::Definition(body) => {
                                if let Some(binding) = body.parameter_bindings.get(index) {
                                    if let Some(val) = self.parameter_values.get(binding) {
                                        stack.push(*val);
                                        found = true;
                                    } else if let Some(residual) = self.residual_values.get(binding) {
                                        self.complete_residual_result(*residual)?;
                                        found = true;
                                    }
                                }
                                if !found {
                                    if let Some(ty) = self.kinded_arguments.get(index) {
                                        self.completed_kinded_result = Some(*ty);
                                        found = true;
                                    } else if let Some(residual) = self.residual_kinded_arguments.get(index) {
                                        self.complete_residual_result(*residual)?;
                                        found = true;
                                    }
                                }
                            }
                            EvaluatorBody::Constant(_) | EvaluatorBody::Expression(_) => {}
                        }
                        if !found {
                            return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: *index }));
                        }
                    }
                    OperationalNode::ReadLocal(slot) => {
                        let Some(value) = self.locals.get(*slot as usize).copied() else {
                            let error = if self.body.canonical_definition().is_some() {
                                StaticEvalError::InvalidLocalSlot { slot: *slot }
                            } else {
                                StaticEvalError::UnboundBinding(crate::identity::BindingId(*slot))
                            };
                            return Err(Stop::invalid(error));
                        };
                        let Some(val) = value else {
                            let error = if self.body.canonical_definition().is_some() {
                                StaticEvalError::UninitializedLocalSlot { slot: *slot }
                            } else {
                                StaticEvalError::UninitializedBinding(crate::identity::BindingId(*slot))
                            };
                            return Err(Stop::invalid(error));
                        };
                        stack.push(val);
                    }
                    OperationalNode::WriteLocal(slot, val_node) => {
                        work.push(Work::StoreOperationalLocal(*slot));
                        work.push(Work::EvaluateOperational(val_node));
                    }
                    OperationalNode::TypeForm(type_id) => {
                        let specialized = self.specialize_active_kinded_term(*type_id, telos_common::range::SourceRange::default())?;
                        let specialized = self.specialize_active_family_type(specialized)?;
                        self.completed_kinded_result = Some(self.normalize_condition_type(specialized)?);
                    }
                    OperationalNode::TypeValue(type_id) => {
                        let value = self.evaluate_reified_type_value(*type_id, SourceRange::default())?;
                        stack.push(value);
                    }
                    OperationalNode::ReifyKindedResult(inner) => {
                        work.push(Work::FinishReifyKindedResult);
                        work.push(Work::EvaluateOperational(inner));
                    }
                    OperationalNode::DenoteTypeValue { inner, expected_kind } => {
                        if self.completed_kinded_result.is_some() || self.completed_residual_result.is_some() {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        work.push(Work::FinishDenoteTypeValue {
                            stack_base: stack.len(),
                            expected_kind: *expected_kind,
                        });
                        work.push(Work::EvaluateOperational(inner));
                    }
                    OperationalNode::Membership { subject, target, negated } => {
                        work.push(Work::ApplyOperationalMembership(*target, *negated));
                        work.push(Work::EvaluateOperational(subject));
                    }
                    OperationalNode::ProofPredicate { goal, result_type } => {
                        let result = self.evaluate_proof_predicate(goal, *result_type)?;
                        stack.push(self.values.intern_bool(result));
                    }
                    OperationalNode::Binary { op, left, right } => {
                        if matches!(op, StaticBinaryOp::And | StaticBinaryOp::Or) {
                            work.push(Work::AfterOperationalLogicalLeft(*op, left, right));
                            work.push(Work::EvaluateOperational(left));
                        } else {
                            work.push(Work::ApplyOperationalBinary(*op));
                            work.push(Work::EvaluateOperational(right));
                            work.push(Work::EvaluateOperational(left));
                        }
                    }
                    OperationalNode::Unary { op, operand } => {
                        work.push(Work::ApplyOperationalUnary(*op));
                        work.push(Work::EvaluateOperational(operand));
                    }
                    OperationalNode::If {
                        condition,
                        then_branch,
                        else_branch,
                    } => {
                        self.predicate_observations.push(BTreeMap::new());
                        work.push(Work::AfterOperationalCondition(condition, then_branch, else_branch));
                        work.push(Work::EvaluateOperational(condition));
                    }
                    OperationalNode::Tuple { elements } => {
                        self.charge_variable_work(elements.len())?;
                        work.push(Work::FinishTuple(elements.len()));
                        for el in elements.iter().rev() {
                            work.push(Work::EvaluateOperational(el));
                        }
                    }
                    OperationalNode::Sequence { result_type, elements } => {
                        self.charge_variable_work(elements.len())?;
                        work.push(Work::FinishOperationalSequence(*result_type, elements.len()));
                        for el in elements.iter().rev() {
                            work.push(Work::EvaluateOperational(el));
                        }
                    }
                    OperationalNode::StaticConstruction {
                        target,
                        result_type,
                        arguments,
                    } => {
                        self.charge_variable_work(arguments.len())?;
                        work.push(Work::FinishOperationalConstruction(target.clone(), *result_type, arguments.len()));
                        for arg in arguments.iter().rev() {
                            work.push(Work::EvaluateOperational(arg));
                        }
                    }
                    OperationalNode::MemberProjection { target, member } => {
                        work.push(Work::FinishOperationalMemberProjection(member.clone()));
                        work.push(Work::EvaluateOperational(target));
                    }
                    OperationalNode::TypeMemberProjection { subject, selector, arguments } => {
                        if self.completed_kinded_result.is_some() || self.completed_residual_result.is_some() {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        work.push(Work::AfterOperationalTypeMemberProjectionSubject {
                            selector: selector.clone(),
                            arguments: arguments.as_slice(),
                            stack_base: stack.len(),
                        });
                        work.push(Work::EvaluateOperational(subject));
                    }
                    OperationalNode::StaticApplication {
                        application_ordinal,
                        arguments,
                    } => {
                        let application = self.canonical_application_for_current_body(*application_ordinal)?;
                        if arguments.len() != application.arguments.len() {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        if arguments.is_empty() {
                            self.execute_operational_static_application(application, arguments, Vec::new(), &mut work, &mut stack)?;
                        } else {
                            work.push(Work::CollectOperationalArgument(
                                application,
                                arguments.as_slice(),
                                0,
                                Vec::with_capacity(arguments.len()),
                            ));
                            work.push(Work::EvaluateOperational(&arguments[0]));
                        }
                    }
                    OperationalNode::Block { statements, result, .. } => {
                        self.charge_variable_work(statements.len())?;
                        if let Some(res) = result {
                            work.push(Work::EvaluateOperational(res));
                        } else {
                            work.push(Work::PushUnit);
                        }
                        for stmt in statements.iter().rev() {
                            work.push(Work::PopOperationalStatement);
                            work.push(Work::EvaluateOperational(stmt));
                        }
                    }
                    OperationalNode::Return(val_opt) => {
                        if let Some(val) = val_opt {
                            work.push(Work::FinishReturn);
                            work.push(Work::EvaluateOperational(val));
                        } else {
                            pending_control = Some(EvalControl::Return(StaticEvalResult::Value(self.values.intern_unit())));
                        }
                    }
                    OperationalNode::ReadReceiver => {
                        let receiver = self
                            .callable_frame
                            .as_ref()
                            .and_then(|frame| frame.receiver)
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        stack.push(receiver);
                    }
                    OperationalNode::Call { site, receiver, arguments } => {
                        self.charge_variable_work(arguments.len())?;
                        let program = self
                            .callable_frame
                            .as_ref()
                            .map(|frame| frame.program)
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let call_site = program
                            .calls
                            .get(*site as usize)
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        work.push(Work::EnterStaticCall(
                            std::borrow::Cow::Borrowed(call_site),
                            receiver.is_some(),
                            arguments.len(),
                        ));
                        for argument in arguments.iter().rev() {
                            work.push(Work::EvaluateOperational(argument));
                        }
                        if let Some(receiver) = receiver {
                            work.push(Work::EvaluateOperational(receiver));
                        }
                    }
                    OperationalNode::BoundFamily {
                        receiver,
                        receiver_type,
                        family_type,
                        spec,
                        viewer,
                        members,
                        ..
                    } => {
                        self.charge_variable_work(members.len())?;
                        work.push(Work::FinishBoundFamily {
                            receiver_type: *receiver_type,
                            family_type: *family_type,
                            spec: spec.clone(),
                            viewer: viewer.clone(),
                            members: members.clone(),
                        });
                        work.push(Work::EvaluateOperational(receiver));
                    }
                    OperationalNode::FamilyCall {
                        site,
                        family,
                        family_type,
                        operation,
                        arguments,
                        ..
                    } => {
                        self.charge_variable_work(arguments.len())?;
                        let call_site = self
                            .callable_frame
                            .as_ref()
                            .and_then(|frame| frame.program.calls.get(*site as usize))
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        work.push(Work::EnterBoundFamilyCall {
                            site: call_site.clone(),
                            family_type: *family_type,
                            operation: operation.clone(),
                            target: call_site.target.clone(),
                            argc: arguments.len(),
                        });
                        for argument in arguments.iter().rev() {
                            work.push(Work::EvaluateOperational(argument));
                        }
                        work.push(Work::EvaluateOperational(family));
                    }
                    OperationalNode::VariantSlotRead(field) => {
                        let frame = self
                            .callable_frame
                            .as_ref()
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if frame.program.callable.side != crate::identity::DispatchSide::Instance
                            || frame.program.callable.owner != crate::identity::CallableOwnerId::Variant(field.variant.clone())
                        {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        let receiver = frame.receiver.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let StaticValueData::Variant(id) = *self.values.get(receiver).map_err(Stop::from)? else {
                            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                        };
                        let variant = self.values.get_variant(id).map_err(Stop::from)?;
                        let (_, enums) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let info = enums
                            .enum_info(&field.variant.owner)
                            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if !info.is_static_capable() {
                            return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(field.variant.owner.clone())));
                        }
                        let declared = enums.variant_info(&field.variant).and_then(|info| info.fields.get(field.index as usize));
                        let (actual, value) = variant
                            .fields
                            .get(field.index as usize)
                            .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
                        if variant.variant != field.variant || actual != field || declared.is_none_or(|entry| entry.id != *field) {
                            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                        }
                        stack.push(*value);
                    }
                    OperationalNode::ComponentProjection { target, index } => {
                        work.push(Work::FinishComponentProjection(*index));
                        work.push(Work::EvaluateOperational(target));
                    }
                    OperationalNode::While { condition, body } => {
                        self.predicate_observations.push(BTreeMap::new());
                        work.push(Work::AfterOperationalWhileCondition(condition, body, stack.len()));
                        work.push(Work::EvaluateOperational(condition));
                    }
                    OperationalNode::Break => pending_control = Some(EvalControl::Break),
                    OperationalNode::Continue => pending_control = Some(EvalControl::Continue),
                    OperationalNode::Match { scrutinee, arms } => {
                        work.push(Work::AfterOperationalMatchScrutinee(arms));
                        work.push(Work::EvaluateOperational(scrutinee));
                    }
                    OperationalNode::Raise => {
                        let callable = self.callable_frame.as_ref().map(|frame| frame.program.callable.clone());
                        return Err(Stop::invalid(StaticEvalError::StaticRaise { callable }));
                    }
                },
                Work::EnterStaticCall(site, has_receiver, argc) => {
                    if self.completed_kinded_result.is_some() || self.completed_residual_result.is_some() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    let operand_count = argc + usize::from(has_receiver);
                    let Some(start) = stack.len().checked_sub(operand_count) else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    let mut arguments = stack.split_off(start);
                    let receiver = if has_receiver { Some(arguments.remove(0)) } else { None };
                    self.enter_static_call(&site, receiver, arguments, &mut work, &mut stack)?;
                }
                Work::EnterBoundFamilyCall {
                    site,
                    family_type,
                    operation,
                    target,
                    argc,
                } => {
                    if self.completed_kinded_result.is_some() || self.completed_residual_result.is_some() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    let Some(start) = stack.len().checked_sub(argc.saturating_add(1)) else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    let mut operands = stack.split_off(start);
                    let family_value = operands.remove(0);
                    let family_type = self.specialize_active_family_type(family_type)?;
                    let (receiver, viewer) = match self.values.get(family_value).map_err(Stop::from)? {
                        StaticValueData::BoundFamily(family) => {
                            if family.family_type != family_type
                                || !family.members.iter().any(|member| member == &target)
                                || operation.kind != target.selector.kind
                                || operation.slots.as_ref() != target.selector.slots.as_ref()
                            {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            let admitted = match &family.spec {
                                crate::checker::associated::BehavioralFamilySpec::Exact(selector) => selector == &target.selector,
                                crate::checker::associated::BehavioralFamilySpec::Pattern(pattern) => pattern.matches(&target.selector),
                            };
                            if !admitted {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                            (family.receiver, family.viewer.clone())
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    self.enter_static_call_with_authority(&site, Some(receiver), operands, Some(&viewer), &mut work, &mut stack)?;
                }
                Work::FinishStaticCall(key, stack_base) => {
                    let result = match pending_control.take() {
                        Some(EvalControl::Return(StaticEvalResult::Value(value))) => value,
                        None if stack.len() == stack_base.saturating_add(1) => stack[stack_base],
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    };
                    if self.completed_kinded_result.is_some() || self.completed_residual_result.is_some() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    self.active_calls.remove(&key);
                    let cost = self.finish_memo_scope()?;
                    self.trace.pop();
                    self.restore_frame()?;
                    stack.truncate(stack_base);
                    stack.push(result);
                    if let Some(cost) = cost.filter(|_| self.effect_host.is_none()) {
                        self.call_memo.insert(key, StaticMemoEntry { result, cost });
                    }
                }
                Work::FinishComponentProjection(index) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let component = self.project_component(value, index, None)?;
                    stack.push(component);
                }
                Work::FinishBoundFamily {
                    receiver_type,
                    family_type,
                    spec,
                    viewer,
                    members,
                } => {
                    let receiver = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let receiver_type = self.specialize_active_family_type(receiver_type)?;
                    let family_type = self.specialize_active_family_type(family_type)?;
                    let allocation = self
                        .allocation_state
                        .as_mut()
                        .and_then(|state| state.allocate())
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    self.charge_value_size(crate::static_eval::value_cost::tuple_shallow_bytes(members.len().saturating_add(1)))?;
                    let family = crate::static_value::StaticBoundFamily {
                        allocation,
                        receiver,
                        receiver_type,
                        family_type,
                        spec,
                        viewer,
                        members,
                    };
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    family.validate_shape(types).map_err(Stop::from)?;
                    stack.push(self.values.intern_bound_family(family).map_err(Stop::from)?);
                }
                Work::FinishDeclaredComponentProjection(component) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    stack.push(self.project_component(value, component.index, Some(&component))?);
                }
                Work::AfterOperationalWhileCondition(condition, body, stack_base) => {
                    let observations = self
                        .predicate_observations
                        .pop()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let StaticValueData::Bool(proceed) = self.values.get(value).map_err(Stop::from)? else {
                        return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                    };
                    let proceed = *proceed;
                    if proceed {
                        self.static_budget.charge_fuel(1).map_err(Stop::Budget)?;
                        let proofs = self.operational_condition_proofs(condition, proceed, &observations);
                        self.condition_proof_scopes.push(proofs);
                        work.push(Work::AfterOperationalWhileBody(condition, body, stack_base));
                        work.push(Work::PopConditionProofs);
                        work.push(Work::EvaluateOperational(body));
                    } else {
                        stack.push(self.values.intern_unit());
                    }
                }
                Work::AfterOperationalWhileBody(condition, body, stack_base) => match pending_control.take() {
                    None | Some(EvalControl::Continue) => {
                        stack.truncate(stack_base);
                        self.predicate_observations.push(BTreeMap::new());
                        work.push(Work::AfterOperationalWhileCondition(condition, body, stack_base));
                        work.push(Work::EvaluateOperational(condition));
                    }
                    Some(EvalControl::Break) => {
                        stack.truncate(stack_base);
                        stack.push(self.values.intern_unit());
                    }
                    Some(control) => pending_control = Some(control),
                },
                Work::AfterOperationalMatchScrutinee(arms) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let mut selected = None;
                    for arm in arms {
                        self.charge_variable_work(1)?;
                        let (pattern_res, pattern_bindings): (&crate::types::proof::FrozenPatternResolution, &[(BindingId, u32)]) =
                            if let Some(frame) = self.callable_frame.as_ref() {
                                let row = frame
                                    .program
                                    .patterns
                                    .get(arm.pattern as usize)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                (&row.pattern, row.bindings.as_ref())
                            } else if let EvaluatorBody::CanonicalDefinition { program, .. } = self.body {
                                let row = program
                                    .patterns
                                    .get(arm.pattern as usize)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                (&row.pattern, row.bindings.as_ref())
                            } else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            };
                        match match_static_pattern(
                            &self.body,
                            pattern_res,
                            value,
                            self.values,
                            &self.canonical_types,
                            self.semantic_tables,
                            self.hierarchy,
                            &self.kinded_arguments,
                            self.callable_frame.as_ref().map(|frame| &frame.environment),
                            &mut self.static_budget,
                            self.budget,
                            self.cancellation,
                        ) {
                            StaticPatternMatchOutcome::Matched(bindings) => {
                                for (binding, slot) in pattern_bindings.iter() {
                                    let bound = bindings
                                        .get(binding)
                                        .copied()
                                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnboundBinding(*binding)))?;
                                    let local = self
                                        .locals
                                        .get_mut(*slot as usize)
                                        .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidLocalSlot { slot: *slot }))?;
                                    *local = Some(bound);
                                }
                                selected = Some(&arm.body);
                                break;
                            }
                            StaticPatternMatchOutcome::NoMatch => {}
                            StaticPatternMatchOutcome::Symbolic => return Err(Stop::Unknown(crate::types::evidence::UnknownReason::UncheckedExpression)),
                            StaticPatternMatchOutcome::Invalid(error) => return Err(Stop::invalid(error)),
                            StaticPatternMatchOutcome::Blocked(reason) => return Err(Stop::Blocked(reason)),
                            StaticPatternMatchOutcome::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                            StaticPatternMatchOutcome::Cancelled => return Err(Stop::Cancelled),
                            StaticPatternMatchOutcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                        }
                    }
                    let body = selected.ok_or_else(|| Stop::invalid(StaticEvalError::UnmatchedExhaustiveStaticMatch))?;
                    work.push(Work::EvaluateOperational(body));
                }
                Work::ApplyOperationalBinary(op) => {
                    let right = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let left = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let native = match op {
                        StaticBinaryOp::TypeSubtype => Some(crate::const_native::ConstNativeOperation::TypeSubtype),
                        StaticBinaryOp::TypeEquivalent => Some(crate::const_native::ConstNativeOperation::TypeEquivalent),
                        StaticBinaryOp::TypeFormEqual => Some(crate::const_native::ConstNativeOperation::TypeFormEqual),
                        _ => None,
                    };
                    if let Some(operation) = native {
                        self.charge_const_native_operation(operation, left, &[right])?;
                        let result = self.eval_const_native_type_relation(operation, left, &[right])?;
                        stack.push(result);
                        continue;
                    }
                    if matches!(op, StaticBinaryOp::TypeUnion | StaticBinaryOp::TypeIntersection) {
                        let operation = match op {
                            StaticBinaryOp::TypeUnion => crate::const_native::ConstNativeOperation::TypeUnion,
                            StaticBinaryOp::TypeIntersection => crate::const_native::ConstNativeOperation::TypeIntersection,
                            _ => unreachable!(),
                        };
                        self.charge_const_native_operation(operation, left, &[right])?;
                        let result = match op {
                            StaticBinaryOp::TypeUnion => self.eval_const_native_type_union(left, &[right])?,
                            StaticBinaryOp::TypeIntersection => self.eval_const_native_type_intersection(left, &[right])?,
                            _ => unreachable!(),
                        };
                        stack.push(result);
                        continue;
                    }
                    self.charge_binary_operation(op, left, right)?;
                    let l_data = self.values.get(left).map_err(Stop::from)?.clone();
                    let r_data = self.values.get(right).map_err(Stop::from)?.clone();
                    let result = match op {
                        StaticBinaryOp::Add => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_int(l.to_bigint() + r.to_bigint()),
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => {
                                self.values.intern_float(crate::static_value::StaticFloat::from_f64(l.to_f64() + r.to_f64()))
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Sub => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_int(l.to_bigint() - r.to_bigint()),
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => {
                                self.values.intern_float(crate::static_value::StaticFloat::from_f64(l.to_f64() - r.to_f64()))
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Mul => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_int(l.to_bigint() * r.to_bigint()),
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => {
                                self.values.intern_float(crate::static_value::StaticFloat::from_f64(l.to_f64() * r.to_f64()))
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Div => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => {
                                let r_bi = r.to_bigint();
                                if r_bi == BigInt::from(0) {
                                    return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                                }
                                self.values.intern_int(l.to_bigint() / r_bi)
                            }
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => {
                                self.values.intern_float(crate::static_value::StaticFloat::from_f64(l.to_f64() / r.to_f64()))
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Mod => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => {
                                let r_bi = r.to_bigint();
                                if r_bi == BigInt::from(0) {
                                    return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                                }
                                self.values.intern_int(l.to_bigint() % r_bi)
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::BitAnd => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_int(l.to_bigint() & r.to_bigint()),
                            (StaticValueData::Bool(l), StaticValueData::Bool(r)) => self.values.intern_bool(*l && *r),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::BitOr => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_int(l.to_bigint() | r.to_bigint()),
                            (StaticValueData::Bool(l), StaticValueData::Bool(r)) => self.values.intern_bool(*l || *r),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::BitXor => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_int(l.to_bigint() ^ r.to_bigint()),
                            (StaticValueData::Bool(l), StaticValueData::Bool(r)) => self.values.intern_bool(*l ^ *r),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Shl => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => {
                                let shift = r.try_to_i64().ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
                                if shift < 0 {
                                    return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                                }
                                self.values.intern_int(l.to_bigint() << (shift as usize))
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Shr => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => {
                                let shift = r.try_to_i64().ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
                                if shift < 0 {
                                    return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                                }
                                self.values.intern_int(l.to_bigint() >> (shift as usize))
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Same => {
                            let types = evaluator_type_store_ref(&self.canonical_types);
                            let same = crate::const_native::value_identified_same(self.values, types, left, right)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
                            self.values.intern_bool(same)
                        }
                        StaticBinaryOp::Eq => {
                            let eq = left == right;
                            self.values.intern_bool(eq)
                        }
                        StaticBinaryOp::NotEq => {
                            let ne = left != right;
                            self.values.intern_bool(ne)
                        }
                        StaticBinaryOp::Less => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_bool(l.to_bigint() < r.to_bigint()),
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => self.values.intern_bool(l.to_f64() < r.to_f64()),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::LessEq => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_bool(l.to_bigint() <= r.to_bigint()),
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => self.values.intern_bool(l.to_f64() <= r.to_f64()),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::Greater => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_bool(l.to_bigint() > r.to_bigint()),
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => self.values.intern_bool(l.to_f64() > r.to_f64()),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::GreaterEq => match (&l_data, &r_data) {
                            (StaticValueData::Int(l), StaticValueData::Int(r)) => self.values.intern_bool(l.to_bigint() >= r.to_bigint()),
                            (StaticValueData::Float(l), StaticValueData::Float(r)) => self.values.intern_bool(l.to_f64() >= r.to_f64()),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticBinaryOp::And
                        | StaticBinaryOp::Or
                        | StaticBinaryOp::TypeSubtype
                        | StaticBinaryOp::TypeEquivalent
                        | StaticBinaryOp::TypeUnion
                        | StaticBinaryOp::TypeIntersection
                        | StaticBinaryOp::TypeFormEqual => {
                            unreachable!("handled separately")
                        }
                    };
                    stack.push(result);
                }
                Work::ApplyOperationalMembership(target, negated) => {
                    use crate::static_value::membership::{StaticMembership, StaticMembershipTables};
                    if self.completed_residual_result.take().is_some() {
                        return Err(Stop::Symbolic(self.make_symbolic_residual()?));
                    }
                    let value = if let Some(term) = self.completed_kinded_result.take() {
                        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        if types.kind_of(term) == KindId::TYPE {
                            self.values.intern_type(term, types).map_err(Stop::from)?
                        } else {
                            self.values.intern_static_term(term, types).map_err(Stop::from)?
                        }
                    } else {
                        stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    };
                    let target = self.specialize_active_kinded_term(target, SourceRange::default())?;
                    let target = self.specialize_active_family_type(target)?;
                    let (Some(types), Some((data, enums)), Some(hierarchy)) =
                        (evaluator_type_store_ref(&self.canonical_types), self.semantic_tables, self.hierarchy)
                    else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    let mut scratch = types.clone();
                    let substitution = crate::types::substitution::TypeSubstitution::new();
                    let mut context = StaticPatternMembershipContext {
                        types: &mut scratch,
                        hierarchy,
                        tables: StaticMembershipTables { data, enums },
                        substitution: &substitution,
                        query_budget: self.budget,
                    };
                    let member = match super::pattern::checked_static_membership(self.values, value, target, &mut context, self.cancellation) {
                        StaticMembership::Member => true,
                        StaticMembership::NotMember => false,
                        StaticMembership::Unknown => return Err(Stop::Symbolic(self.make_symbolic_residual()?)),
                        StaticMembership::Blocked(reason) => return Err(Stop::Blocked(reason)),
                        StaticMembership::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                        StaticMembership::Cancelled => return Err(Stop::Cancelled),
                        StaticMembership::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                        StaticMembership::InternalFailure(message) => return Err(Stop::invalid(StaticEvalError::MembershipInternalFailure(message))),
                    };
                    stack.push(self.values.intern_bool(member != negated));
                }
                Work::ApplyOperationalUnary(op) => {
                    let val = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if op == StaticUnaryOp::TypeFormHash {
                        let operation = crate::const_native::ConstNativeOperation::TypeFormHash;
                        self.charge_const_native_operation(operation, val, &[])?;
                        let result = self.eval_const_native_type_form_hash(val, &[])?;
                        stack.push(result);
                        continue;
                    }
                    if let StaticValueData::Int(number) = self.values.get(val).map_err(Stop::from)? {
                        let bits = integer_bits(number) as u64;
                        self.static_budget
                            .charge_cost(StaticEvalCost {
                                fuel: bits.div_ceil(64).saturating_add(1),
                                semantic_bytes: bits.div_ceil(8).saturating_add(16),
                                ..Default::default()
                            })
                            .map_err(Stop::Budget)?;
                    }
                    let val_data = self.values.get(val).map_err(Stop::from)?.clone();
                    let result = match op {
                        StaticUnaryOp::Neg => match &val_data {
                            StaticValueData::Int(n) => self.values.intern_int(-n.to_bigint()),
                            StaticValueData::Float(f) => self.values.intern_float(crate::static_value::StaticFloat::from_f64(-f.to_f64())),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticUnaryOp::Not => match &val_data {
                            StaticValueData::Bool(b) => self.values.intern_bool(!b),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticUnaryOp::BitNot => match &val_data {
                            StaticValueData::Int(n) => self.values.intern_int(!n.to_bigint()),
                            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                        },
                        StaticUnaryOp::TypeFormHash => unreachable!("handled before ordinary unary evaluation"),
                    };
                    stack.push(result);
                }
                Work::AfterOperationalLogicalLeft(op, left_node, right) => {
                    let left = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let StaticValueData::Bool(condition) = self.values.get(left).map_err(Stop::from)? else {
                        return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                    };
                    match (op, condition) {
                        (StaticBinaryOp::And, false) | (StaticBinaryOp::Or, true) => {
                            stack.push(self.values.intern_bool(*condition));
                        }
                        (StaticBinaryOp::And, true) => {
                            let proofs = self
                                .predicate_observations
                                .last()
                                .map(|observations| self.operational_condition_proofs(left_node, true, observations))
                                .unwrap_or_default();
                            self.condition_proof_scopes.push(proofs);
                            work.push(Work::FinishAnd);
                            work.push(Work::PopConditionProofs);
                            work.push(Work::EvaluateOperational(right));
                        }
                        (StaticBinaryOp::Or, false) => {
                            work.push(Work::FinishOr);
                            work.push(Work::EvaluateOperational(right));
                        }
                        _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    }
                }
                Work::AfterOperationalCondition(condition_node, then_branch, else_branch) => {
                    let observations = self
                        .predicate_observations
                        .pop()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let condition = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let StaticValueData::Bool(condition) = self.values.get(condition).map_err(Stop::from)? else {
                        return Err(Stop::invalid(StaticEvalError::ExpectedBool));
                    };
                    let condition = *condition;
                    let proofs = self.operational_condition_proofs(condition_node, condition, &observations);
                    self.condition_proof_scopes.push(proofs);
                    work.push(Work::PopConditionProofs);
                    if condition {
                        work.push(Work::EvaluateOperational(then_branch));
                    } else if let Some(else_branch) = else_branch {
                        work.push(Work::EvaluateOperational(else_branch));
                    } else {
                        stack.push(self.values.intern_unit());
                    }
                }
                Work::StoreOperationalLocal(slot) => {
                    let value = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let slot = slot as usize;
                    if slot >= self.locals.len() {
                        if self.body.canonical_definition().is_some() {
                            return Err(Stop::invalid(StaticEvalError::InvalidLocalSlot { slot: slot as u32 }));
                        }
                        self.locals.resize(slot + 1, None);
                    }
                    self.locals[slot] = Some(value);
                    stack.push(self.values.intern_unit());
                }
                Work::PopOperationalStatement => {
                    let _ = stack.pop();
                }
                Work::PushUnit => {
                    self.charge_value_size(crate::static_eval::value_cost::scalar_shallow_bytes())?;
                    stack.push(self.values.intern_unit());
                }
                Work::FinishOperationalSequence(result_type, count) => {
                    self.charge_value_size(crate::static_eval::value_cost::sequence_shallow_bytes(count))?;
                    let Some(start) = stack.len().checked_sub(count) else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    let result_type = self.specialize_active_family_type(result_type)?;
                    let elements = stack.split_off(start);
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    stack.push(self.values.intern_sequence(result_type, elements, types).map_err(Stop::from)?);
                }
                Work::FinishOperationalConstruction(target, result_type, count) => {
                    match target {
                        OperationalTarget::VariantConstructor(_) => {
                            self.charge_value_size(crate::static_eval::value_cost::variant_shallow_bytes(count))?;
                        }
                        OperationalTarget::DataConstructor(_) => {
                            self.charge_value_size(crate::static_eval::value_cost::data_shallow_bytes(count))?;
                        }
                        OperationalTarget::Declaration(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                    }
                    let Some(start) = stack.len().checked_sub(count) else {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    };
                    let result_type = match self.callable_frame.as_ref().map(|frame| frame.environment.clone()) {
                        Some(environment) => {
                            let specialized = self.substitute_specialization_type(result_type, &environment)?;
                            self.normalize_specialized_type(specialized)?
                        }
                        None => result_type,
                    };
                    let values = stack.split_off(start);
                    let (data, enums) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let value = match target {
                        OperationalTarget::DataConstructor(owner) => {
                            let info = data.get(&owner).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if !info.is_static_capable() {
                                return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(owner)));
                            }
                            let components: Vec<_> = info.components.iter().zip(values).map(|(c, v)| (c.id.clone(), v)).collect();
                            charge_selector_slot_copy(self.values, &mut self.static_budget, self.cancellation, &owner, &components)?;
                            self.values.intern_data(info, result_type, components, types).map_err(Stop::from)?
                        }
                        OperationalTarget::VariantConstructor(variant_id) => {
                            let enum_info = enums
                                .enum_info(&variant_id.owner)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            if !enum_info.is_static_capable() {
                                return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(variant_id.owner.clone())));
                            }
                            let info = enums
                                .variant_info(&variant_id)
                                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                            let fields = info.fields.iter().zip(values).map(|(f, v)| (f.id.clone(), v)).collect();
                            self.values
                                .intern_variant(info, enum_info.static_capability, result_type, fields, types)
                                .map_err(Stop::from)?
                        }
                        OperationalTarget::Declaration(decl) => {
                            if let Some(info) = data.get(&decl) {
                                if !info.is_static_capable() {
                                    return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(decl)));
                                }
                                let components: Vec<_> = info.components.iter().zip(values).map(|(c, v)| (c.id.clone(), v)).collect();
                                charge_selector_slot_copy(self.values, &mut self.static_budget, self.cancellation, &decl, &components)?;
                                self.values.intern_data(info, result_type, components, types).map_err(Stop::from)?
                            } else {
                                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                            }
                        }
                    };
                    stack.push(value);
                }
                Work::FinishOperationalMemberProjection(member) => {
                    if let Some(ty) = self.completed_kinded_result.take() {
                        let (data, enums) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let (_, _, _, declarations) = self.conformance.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        static STRUCTURAL_IDS: std::sync::OnceLock<crate::core_surface::identity::StructuralUniverseIds> = std::sync::OnceLock::new();
                        let ids = STRUCTURAL_IDS.get_or_init(crate::core_surface::identity::StructuralUniverseIds::new);
                        let classifier = crate::structural::StructuralClassifier::new(data, enums);
                        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let mut projector =
                            crate::structural_reflection::StructuralReflectionProjector::new(classifier, ids, types, self.values, declarations, data, enums)
                                .with_budget(&mut self.static_budget, self.cancellation);
                        let outcome = projector
                            .project_ordered_product_member(ty, &member)
                            .or_else(|_| projector.project_unordered_product_member(ty, &member))
                            .map_err(|e| match e {
                                crate::structural_reflection::StructuralReflectionError::Cancelled => Stop::Cancelled,
                                crate::structural_reflection::StructuralReflectionError::BudgetExceeded(report) => Stop::Budget(report),
                                other => Stop::invalid(StaticEvalError::MemberProjection(other.to_string().into_boxed_str())),
                            })?;
                        match outcome {
                            crate::member_projection::StaticMemberProjectionOutcome::ReducedValue(val) => stack.push(val),
                            crate::member_projection::StaticMemberProjectionOutcome::ReducedKinded(ty) => self.completed_kinded_result = Some(ty),
                            _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                        }
                    } else {
                        let val = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        let data = self.values.get(val).map_err(Stop::from)?;
                        match data {
                            StaticValueData::Record(rid) => {
                                let rec = self
                                    .values
                                    .get_record(*rid)
                                    .map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let search_key = crate::field_key::FieldKey::symbol(&*member);
                                let search_steps = if rec.is_empty() {
                                    1
                                } else {
                                    (usize::BITS - rec.len().leading_zeros()) as u64
                                };
                                self.static_budget.charge_fuel(search_steps).map_err(Stop::Budget)?;
                                let found = match rec.binary_search_by(|f| f.key.canonical_cmp(&search_key)) {
                                    Ok(idx) => Some(&rec[idx]),
                                    Err(_) => None,
                                };
                                let field = found
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::MemberProjection(format!("field {} not found", member).into_boxed_str())))?;
                                stack.push(field.value);
                            }
                            StaticValueData::Data(did) => {
                                let (data_table, _) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let data_val = self.values.get_data(*did).map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                let info = data_table
                                    .get(&data_val.owner)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                if !info.is_static_capable() {
                                    return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(data_val.owner.clone())));
                                }
                                let idx = info.components.iter().position(|c| c.local_name.as_ref() == &*member).ok_or_else(|| {
                                    Stop::invalid(StaticEvalError::MemberProjection(format!("component {} not found", member).into_boxed_str()))
                                })?;
                                let component = data_val
                                    .components
                                    .get(idx)
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                stack.push(component.1);
                            }
                            _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                        }
                    }
                }
                Work::AfterOperationalTypeMemberProjectionSubject {
                    selector,
                    arguments,
                    stack_base,
                } => {
                    let subject_ty = self.take_operational_type_result(&mut stack, stack_base)?;
                    if arguments.is_empty() {
                        self.finish_operational_type_member_projection(subject_ty, selector, Vec::new())?;
                    } else {
                        work.push(Work::CollectOperationalTypeMemberProjectionArgument {
                            subject_ty,
                            selector,
                            arguments,
                            next_index: 0,
                            collected: Vec::with_capacity(arguments.len()),
                            stack_base: stack.len(),
                        });
                        work.push(Work::EvaluateOperational(&arguments[0]));
                    }
                }
                Work::CollectOperationalTypeMemberProjectionArgument {
                    subject_ty,
                    selector,
                    arguments,
                    next_index,
                    mut collected,
                    stack_base,
                } => {
                    let argument = self.take_operational_type_member_argument(&mut stack, stack_base)?;
                    collected.push(argument);
                    let next = next_index + 1;
                    if next < arguments.len() {
                        work.push(Work::CollectOperationalTypeMemberProjectionArgument {
                            subject_ty,
                            selector,
                            arguments,
                            next_index: next,
                            collected,
                            stack_base: stack.len(),
                        });
                        work.push(Work::EvaluateOperational(&arguments[next]));
                    } else {
                        self.finish_operational_type_member_projection(subject_ty, selector, collected)?;
                    }
                }
                Work::CollectOperationalArgument(application, arguments, index, mut args) => {
                    let expected = application
                        .arguments
                        .get(index)
                        .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    let arg = if let Some(res) = self.completed_residual_result.take() {
                        StaticArgument::Residual(res)
                    } else {
                        match expected {
                            crate::static_definition::CanonicalStaticApplicationArgument::KindedTerm { .. }
                            | crate::static_definition::CanonicalStaticApplicationArgument::KindedExpression { .. } => {
                                let ty = self
                                    .completed_kinded_result
                                    .take()
                                    .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidArgumentKind { index: index as u32 }))?;
                                StaticArgument::Kinded(ty)
                            }
                            crate::static_definition::CanonicalStaticApplicationArgument::Value { .. } => {
                                if self.completed_kinded_result.is_some() {
                                    return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: index as u32 }));
                                }
                                let val = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                                StaticArgument::Value(val)
                            }
                        }
                    };
                    args.push(arg);
                    if index + 1 < arguments.len() {
                        work.push(Work::CollectOperationalArgument(application, arguments, index + 1, args));
                        work.push(Work::EvaluateOperational(&arguments[index + 1]));
                    } else {
                        self.execute_operational_static_application(application, arguments, args, &mut work, &mut stack)?;
                    }
                }
            }
        }
        if let Some(result) = root_result {
            if !stack.is_empty() || self.completed_kinded_result.is_some() || self.completed_residual_result.is_some() {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            let result = self.validate_result_domain(result)?;
            if self.cancellation.is_cancelled() {
                return Err(Stop::Cancelled);
            }
            return Ok(result);
        }
        let result = if let Some(term) = self.completed_kinded_result.take() {
            if !stack.is_empty() || self.completed_residual_result.is_some() {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            StaticEvalResult::KindedTerm(term)
        } else if let Some(residual) = self.completed_residual_result.take() {
            if !stack.is_empty() || self.completed_kinded_result.is_some() {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            StaticEvalResult::Residual(residual)
        } else if stack.len() == 1 {
            StaticEvalResult::Value(stack[0])
        } else {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        };
        let result = self.validate_result_domain(result)?;
        if self.cancellation.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        Ok(result)
    }

    /// Bridges a call-shaped expression of an AST-evaluated body into the
    /// static call path when the checker recorded exact authority for it.
    /// Operands evaluate on the AST path; the call itself runs on the same
    /// work stack. Returns `false` when the expression is not such a call.
    fn bridge_checked_call(&mut self, expression: &'a Expr, work: &mut Vec<Work<'a>>) -> Result<bool, Stop> {
        enum Operand<'e> {
            Expression(&'e Expr),
            Binding(ExpressionId),
        }
        fn pack(items: &[telos_ast::ast::PackItem]) -> Option<Vec<&Expr>> {
            items
                .iter()
                .map(|item| match item {
                    telos_ast::ast::PackItem::Positional { expr, .. } => Some(expr),
                    telos_ast::ast::PackItem::Labeled { value, .. } => Some(value),
                    telos_ast::ast::PackItem::Expand { .. } => None,
                })
                .collect()
        }
        let range = expression.range();
        let (mut object, mut arguments): (Option<Operand<'a>>, Vec<&'a Expr>) = match expression {
            Expr::MethodCall(call) => (
                Some(Operand::Expression(&call.object)),
                pack(&call.args).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?,
            ),
            Expr::GetProperty(get) => (Some(Operand::Expression(&get.object)), Vec::new()),
            Expr::Binary(binary) if !matches!(binary.op, BinaryOp::And | BinaryOp::Or) => (Some(Operand::Expression(&binary.left)), vec![&binary.right]),
            Expr::Unary(unary) => (Some(Operand::Expression(&unary.expr)), Vec::new()),
            Expr::UnqualifiedCall(call) => {
                let Ok(id) = self.expression_id(range) else {
                    return Ok(false);
                };
                if self.body.static_constructions().contains_key(&id) {
                    return Ok(false);
                }
                let receiver = call
                    .name_range
                    .and_then(|name| self.expression_id(name).ok())
                    .filter(|name| self.body.expressions().get(name).is_some_and(|analysis| analysis.binding_read.is_some()))
                    .map(Operand::Binding);
                (receiver, pack(&call.args).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?)
            }
            _ => return Ok(false),
        };
        let Ok(id) = self.expression_id(range) else {
            return Ok(false);
        };
        let body = self.body;
        let Some(analysis) = body.expressions().get(&id) else {
            return Ok(false);
        };
        if let Expr::Binary(binary) = expression
            && !matches!(binary.op, BinaryOp::And | BinaryOp::Or)
            && let (Some(selected), Some(plan)) = (analysis.callable.as_ref(), analysis.bilateral_dispatch.as_deref())
        {
            let reflected_matches = match &plan.reflected {
                crate::bilateral::OrientationPlan::Admitted { binding, .. } => binding.callable() == selected,
                _ => false,
            };
            let direct_matches = match &plan.direct {
                crate::bilateral::OrientationPlan::Admitted { binding, .. } => binding.callable() == selected,
                _ => false,
            };
            let reflected_selected = reflected_matches && (!direct_matches || matches!(plan.preference, crate::bilateral::CandidatePreference::ReflectedFirst));
            if reflected_selected {
                object = Some(Operand::Expression(&binary.right));
                arguments = vec![&binary.left];
            }
        }
        if matches!(expression, Expr::Binary(binary) if !matches!(binary.op, BinaryOp::And | BinaryOp::Or))
            && let Some(resolution) = body.static_operations().get(&id)
            && resolution.expression == id
            && analysis.callable.as_ref() == Some(&resolution.callable)
        {
            // The checked static intrinsic path below validates this exact row
            // before execution. Do not divert it into ordinary callable
            // lowering, which may have no static callable body for the same
            // canonical operation.
            return Ok(false);
        }
        if matches!(expression, Expr::Binary(binary) if !matches!(binary.op, BinaryOp::And | BinaryOp::Or)) && self.definitions.is_none() {
            // Without a static-definition table there is no executable body
            // for a checked operator call. Let the intrinsic evaluator reject
            // the site unless its exact operation row authorized execution.
            return Ok(false);
        }
        if let (Some(obs), Some(Operand::Expression(receiver)), [arg]) = (analysis.tuple_at_source_observation.as_ref(), object.as_ref(), arguments.as_slice())
            && self.evaluate_static_tuple_call(receiver, arg, obs, work)?
        {
            return Ok(true);
        }
        if let Some(application) = body.family_applications().get(&id)
            && application.kind == crate::checker::associated::FamilyApplicationKind::Behavioral
        {
            let crate::checker::associated::FamilyApplicationSelection::Static {
                operation,
                target: Some(crate::identity::InvocationTargetId::Behavioral(target)),
                ..
            } = &application.selection
            else {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            };
            let Some(receiver_operand) = object.as_ref() else {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            };
            let crate::static_callable::CheckedCall::Site(site) = crate::static_callable::checked_call(analysis, range).map_err(|reason| {
                Stop::invalid(StaticEvalError::CallableBlocked(Box::new(crate::static_callable::StaticBlock {
                    callable: analysis.callable.clone().unwrap_or_else(|| target.clone()),
                    range,
                    reason,
                })))
            })?
            else {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            };
            if site.target != *target {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            work.push(Work::EnterBoundFamilyCall {
                site,
                family_type: application.family_type,
                operation: operation.clone(),
                target: target.clone(),
                argc: arguments.len(),
            });
            for argument in arguments.iter().rev() {
                work.push(Work::Evaluate(argument));
            }
            match receiver_operand {
                Operand::Expression(receiver) => work.push(Work::Evaluate(receiver)),
                Operand::Binding(binding) => work.push(Work::EvaluateBinding(*binding)),
            }
            return Ok(true);
        }
        if let Some(resolution) = body.associated_resolutions().get(&id)
            && let crate::checker::associated::AssociatedResolutionKind::ExactValue {
                member: crate::associated::AssociatedMemberId::DataComponent(component),
                ..
            } = &resolution.kind
            && let (Some(Operand::Expression(object)), true) = (&object, arguments.is_empty())
        {
            work.push(Work::FinishDeclaredComponentProjection(component.clone()));
            work.push(Work::Evaluate(object));
            return Ok(true);
        }
        if let Some(Operand::Expression(Expr::CallableReference(reference))) = object
            && let Ok(ref_id) = self.expression_id(reference.range)
            && let Some(ref_analysis) = body.expressions().get(&ref_id)
            && let Some(denotation) = &ref_analysis.denotation
        {
            match (expression, &reference.target, denotation) {
                (
                    Expr::GetProperty(get),
                    telos_ast::ast::CallableReferenceTarget::Bound { receiver, .. },
                    crate::types::denotation::SemanticDenotation::BehavioralFamily(family),
                ) if get.property == "value"
                    && arguments.is_empty()
                    && matches!(
                        family.members.as_ref(),
                        [member] if matches!(member.target, crate::identity::InvocationTargetId::DataComponent(_))
                    ) =>
                {
                    let crate::identity::InvocationTargetId::DataComponent(component) = &family.members[0].target else {
                        unreachable!()
                    };
                    work.push(Work::FinishDeclaredComponentProjection(component.clone()));
                    work.push(Work::Evaluate(receiver));
                    return Ok(true);
                }
                (
                    Expr::MethodCall(call),
                    telos_ast::ast::CallableReferenceTarget::Bound { receiver, .. },
                    crate::types::denotation::SemanticDenotation::BehavioralFamily(family),
                ) if call.method == "get"
                    && arguments.is_empty()
                    && matches!(
                        family.members.as_ref(),
                        [member] if matches!(member.target, crate::identity::InvocationTargetId::DataComponent(_))
                    ) =>
                {
                    let crate::identity::InvocationTargetId::DataComponent(component) = &family.members[0].target else {
                        unreachable!()
                    };
                    work.push(Work::FinishDeclaredComponentProjection(component.clone()));
                    work.push(Work::Evaluate(receiver));
                    return Ok(true);
                }
                (
                    Expr::MethodCall(call),
                    telos_ast::ast::CallableReferenceTarget::Associated { .. },
                    crate::types::denotation::SemanticDenotation::AssociatedValue(associated),
                ) if call.method == "call" && arguments.len() == 1 => {
                    if let crate::types::denotation::AssociatedValueDenotation::Exact { target, .. } = &**associated
                        && let Some(crate::identity::InvocationTargetId::DataComponent(component)) = target.as_ref()
                    {
                        work.push(Work::FinishDeclaredComponentProjection(component.clone()));
                        work.push(Work::Evaluate(arguments[0]));
                        return Ok(true);
                    }
                }
                _ => {}
            }
        }
        if analysis.callable.is_none() {
            return Ok(false);
        }
        let call = crate::static_callable::checked_call(analysis, range).map_err(|reason| {
            Stop::invalid(StaticEvalError::CallableBlocked(Box::new(crate::static_callable::StaticBlock {
                callable: analysis.callable.clone().unwrap_or_else(|| unreachable!("checked above")),
                range,
                reason,
            })))
        })?;
        let class_side = analysis
            .callable
            .as_ref()
            .is_some_and(|callable| callable.side == crate::identity::DispatchSide::Class);
        let receiver = if class_side { None } else { object };
        match call {
            crate::static_callable::CheckedCall::Component(component) => {
                let (Some(receiver), true) = (receiver, arguments.is_empty()) else {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                };
                work.push(Work::FinishDeclaredComponentProjection(component));
                match receiver {
                    Operand::Expression(object) => work.push(Work::Evaluate(object)),
                    Operand::Binding(binding) => work.push(Work::EvaluateBinding(binding)),
                }
            }
            crate::static_callable::CheckedCall::Site(site) => {
                let is_module_fn = site.target.is_module_function();
                if !class_side && !is_module_fn && receiver.is_none() {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                }
                work.push(Work::EnterStaticCall(std::borrow::Cow::Owned(site), receiver.is_some(), arguments.len()));
                for argument in arguments.iter().rev() {
                    work.push(Work::Evaluate(argument));
                }
                match receiver {
                    Some(Operand::Expression(object)) => work.push(Work::Evaluate(object)),
                    Some(Operand::Binding(binding)) => work.push(Work::EvaluateBinding(binding)),
                    None => {}
                }
            }
        }
        Ok(true)
    }

    /// Acquisition and activation both consume the executing frame's exact
    /// specialization, not the template TypeIds captured during lowering.
    fn specialize_active_family_type(&mut self, ty: TypeId) -> Result<TypeId, Stop> {
        let environment = self
            .callable_frame
            .as_ref()
            .map(|frame| frame.environment.clone())
            .unwrap_or_else(|| self.inherited_specialization_environment.clone());
        if environment.type_bindings().is_empty() && environment.argument_bindings().is_empty() {
            return Ok(ty);
        }
        let specialized = self.substitute_specialization_type(ty, &environment)?;
        self.normalize_specialized_type(specialized)
    }

    /// Normalizes the associated projections of a specialized type through
    /// published conformance evidence. Without conformance tables the type is
    /// returned unchanged and value interning validates it as before.
    fn normalize_specialized_type(&mut self, ty: TypeId) -> Result<TypeId, Stop> {
        use crate::types::ProjectionNormalizationResult as Normalization;
        match self.normalize_specialized_projection(ty, None)? {
            Normalization::Normalized(normalized) => Ok(normalized),
            Normalization::Cancelled => Err(Stop::Cancelled),
            Normalization::BudgetExceeded(report) => Err(Stop::Budget(report)),
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn normalize_specialized_projection(
        &mut self,
        ty: TypeId,
        method_evidence: Option<&crate::generic_evidence::GenericEvidenceEnvironment>,
    ) -> Result<crate::types::ProjectionNormalizationResult, Stop> {
        use crate::types::ProjectionNormalizationMode;
        let (Some((conformance_index, witness_plans, trait_surfaces, declarations)), Some(hierarchy)) = (self.conformance, self.hierarchy) else {
            return Ok(crate::types::ProjectionNormalizationResult::Normalized(ty));
        };
        let mode = match method_evidence {
            Some(evidence) => ProjectionNormalizationMode::Generic {
                evidence,
                conformance_index: Some(conformance_index),
                witness_plans: Some(witness_plans),
                trait_surfaces,
                derived_rules: self.derived_rules,
                declarations,
                hierarchy,
            },
            None => ProjectionNormalizationMode::Exact {
                conformance_index,
                witness_plans,
                trait_surfaces,
                derived_rules: self.derived_rules,
                declarations,
                hierarchy,
            },
        };
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        // Branch-local condition witnesses cannot strengthen a published contract.
        let mut context = crate::types::ProjectionNormalizationContext::new(mode, self.budget, self.cancellation);
        Ok(crate::types::normalize_type(types, ty, &mut context))
    }

    /// Uses condition witnesses where available while preserving unrelated
    /// symbolic projections for the enclosing static computation.
    fn normalize_condition_type(&mut self, ty: TypeId) -> Result<TypeId, Stop> {
        let (Some((conformance_index, witness_plans, trait_surfaces, declarations)), Some(hierarchy)) = (self.conformance, self.hierarchy) else {
            return Ok(ty);
        };
        let condition_proofs = self
            .condition_proof_scopes
            .iter()
            .flat_map(|scope| scope.iter().map(|(key, proof)| (key.clone(), proof.clone())))
            .collect::<BTreeMap<_, _>>();
        let proven_conformances = if CONDITION_EVIDENCE_ESCAPE_CHECKED {
            condition_proofs
        } else {
            // Keep branch-local witnesses out of projection normalization
            // until their result dependencies can be validated at escape.
            BTreeMap::new()
        };
        // A read-only store cannot intern normalized forms; leave the type as
        // checked, as before condition normalization existed.
        let Some(types) = evaluator_type_store_mut(&mut self.canonical_types) else {
            return Ok(ty);
        };
        let mut used_proof_goals = std::collections::BTreeSet::new();
        let mut context = crate::types::ProjectionNormalizationContext::new(
            crate::types::ProjectionNormalizationMode::Exact {
                conformance_index,
                witness_plans,
                trait_surfaces,
                derived_rules: self.derived_rules,
                declarations,
                hierarchy,
            },
            self.budget,
            self.cancellation,
        )
        .with_proven_conformances(&proven_conformances)
        .with_used_proof_goals(&mut used_proof_goals);
        let res = match crate::types::normalize_type(types, ty, &mut context) {
            crate::types::ProjectionNormalizationResult::Normalized(ty) | crate::types::ProjectionNormalizationResult::Symbolic(ty) => Ok(ty),
            crate::types::ProjectionNormalizationResult::Cancelled => Err(Stop::Cancelled),
            crate::types::ProjectionNormalizationResult::BudgetExceeded(report) => Err(Stop::Budget(report)),
            crate::types::ProjectionNormalizationResult::Blocked(reason) => Err(Stop::Blocked(reason)),
            crate::types::ProjectionNormalizationResult::Dynamic(obligation) => Err(Stop::Dynamic(obligation)),
            crate::types::ProjectionNormalizationResult::Unknown(reason) => Err(Stop::Unknown(reason)),
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }?;
        if CONDITION_EVIDENCE_ESCAPE_CHECKED && !used_proof_goals.is_empty() {
            self.inherited_trusted_branch_context = self.inherited_trusted_branch_context.overlay_condition_conformances(&used_proof_goals);
        }
        Ok(res)
    }

    /// Closes a conformance proposition over `environment` and normalizes its
    /// projections, giving the key a callee frame's evidence is stored under.
    fn canonical_conformance_key(
        &mut self,
        key: &crate::generic_evidence::GenericConformanceKey,
        environment: &StaticSpecializationEnvironmentKey,
    ) -> Result<crate::generic_evidence::GenericConformanceKey, Stop> {
        let subject = match &key.subject {
            crate::types::parameter::TypeTerm::Canonical(ty) => {
                let substituted = self.substitute_specialization_type(*ty, environment)?;
                crate::types::parameter::TypeTerm::Canonical(self.normalize_specialized_type(substituted)?)
            }
            other => other.clone(),
        };
        let mut arguments = Vec::with_capacity(key.trait_ref.arguments.len());
        for &argument in key.trait_ref.arguments.iter() {
            let substituted = self.substitute_specialization_type(argument, environment)?;
            arguments.push(self.normalize_specialized_type(substituted)?);
        }
        Ok(crate::generic_evidence::GenericConformanceKey::new(
            subject,
            crate::traits::TraitRef::new(key.trait_ref.declaration.clone(), arguments),
        ))
    }

    /// Projects the declared data component at `index` of a data value.
    fn project_component(&self, value: StaticValueRef, index: u32, expected: Option<&crate::identity::DataComponentId>) -> Result<StaticValueRef, Stop> {
        let StaticValueData::Data(data) = self.values.get(value).map_err(Stop::from)? else {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        };
        let data = self
            .values
            .get_data(*data)
            .map_err(|error| Stop::invalid(StaticEvalError::ValueStore(error.to_string())))?;
        let (data_table, _) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let info = data_table
            .get(&data.owner)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if !info.is_static_capable() {
            return Err(Stop::invalid(StaticEvalError::RuntimeOnlyData(data.owner.clone())));
        }
        let (component_id, component) = data
            .components
            .get(index as usize)
            .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
        if expected.is_some_and(|expected| expected != component_id) || info.components.get(index as usize).is_none_or(|declared| &declared.id != component_id)
        {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        }
        Ok(*component)
    }

    fn static_call_caller_module<'s>(&'s self, origin: &'s crate::identity::ModuleId) -> &'s crate::identity::ModuleId {
        if let Some(frame) = &self.callable_frame {
            return frame.program.callable.module();
        }
        match self.body {
            EvaluatorBody::Definition(body) => &body.owner.0.module,
            EvaluatorBody::CanonicalDefinition { definition, .. } => &definition.id.module,
            EvaluatorBody::Constant(_) | EvaluatorBody::Expression(_) => origin,
        }
    }

    /// Enters one checked static call. The executing callable is the site's
    /// exact target or, for an assumed trait dispatch, the witness named by
    /// the caller frame's conformance evidence. A registered `const native`
    /// target applies its static implementation; a Telos-bodied target runs
    /// its program in a new frame. Nothing is resolved by name.
    fn enter_static_call(
        &mut self,
        site: &crate::static_callable::StaticCallSite,
        receiver: Option<StaticValueRef>,
        arguments: Vec<StaticValueRef>,
        work: &mut Vec<Work<'a>>,
        stack: &mut Vec<StaticValueRef>,
    ) -> Result<(), Stop> {
        self.enter_static_call_with_authority(site, receiver, arguments, None, work, stack)
    }

    /// Same execution path as `enter_static_call`, but an already-acquired
    /// capability may supply its immutable acquisition viewer. The selected
    /// target must still be proven separately by the capability before this
    /// function is entered; this override only preserves the authority under
    /// which that operation was legitimately acquired.
    fn enter_static_call_with_authority(
        &mut self,
        site: &crate::static_callable::StaticCallSite,
        receiver: Option<StaticValueRef>,
        arguments: Vec<StaticValueRef>,
        authority_viewer: Option<&crate::identity::ModuleId>,
        work: &mut Vec<Work<'a>>,
        stack: &mut Vec<StaticValueRef>,
    ) -> Result<(), Stop> {
        use crate::impls::RequirementSelectionTemplate as Witness;
        use crate::static_callable::{StaticBlock, StaticBlockReason, StaticCallDispatch, StaticCallableLowering};

        let caller_evidence = self.callable_frame.as_ref().map(|frame| frame.evidence.clone()).unwrap_or_default();
        let caller_environment = self
            .callable_frame
            .as_ref()
            .map(|frame| frame.environment.clone())
            .unwrap_or_else(|| self.inherited_specialization_environment.clone());
        let mut selected_derived_bindings = Vec::new();
        let callable = match &site.dispatch {
            StaticCallDispatch::Exact => site.target.clone(),
            StaticCallDispatch::Assumed { conformance, requirement } => {
                let missing = || Stop::invalid(StaticEvalError::MissingConformanceEvidence(site.target.clone()));
                let conformance = self.canonical_conformance_key(conformance, &caller_environment)?;
                let evidence = caller_evidence.get(&conformance).ok_or_else(missing)?;
                let selection = match evidence {
                    crate::generic_evidence::GenericConformanceEvidence::Exact(evidence) => evidence.requirements.get(requirement),
                    crate::generic_evidence::GenericConformanceEvidence::Derived(evidence) => evidence.requirements().get(requirement),
                    crate::generic_evidence::GenericConformanceEvidence::Assumed(_)
                    | crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(_) => None,
                }
                .ok_or_else(missing)?;
                if let crate::generic_evidence::GenericConformanceEvidence::Derived(evidence) = evidence {
                    selected_derived_bindings.extend(evidence.impl_bindings.bindings().iter().map(|(parameter, ty)| (*parameter, *ty)));
                    if !evidence.impl_bindings.value_bindings().is_empty() {
                        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        for (&parameter, &value) in evidence.impl_bindings.value_bindings().iter() {
                            let exact = types.intern_with_kind(crate::types::store::TypeData::Exact(value), crate::types::id::KindId::TYPE);
                            selected_derived_bindings.push((parameter, exact));
                        }
                    }
                }
                match selection {
                    Witness::ConformanceCallable { callable } | Witness::TraitDefault { callable } => callable.clone(),
                    Witness::InherentCallable {
                        callable,
                        conditional_impl: None,
                        ..
                    } => callable.clone(),
                    Witness::DataComponent { component, .. } => {
                        let receiver = receiver.ok_or_else(missing)?;
                        stack.push(self.project_component(receiver, component.index, Some(component))?);
                        return Ok(());
                    }
                    Witness::InherentCallable { .. } | Witness::ConditionalInherent { .. } => return Err(missing()),
                }
            }
        };

        let blocked = |reason: StaticBlockReason| {
            Stop::invalid(StaticEvalError::CallableBlocked(Box::new(StaticBlock {
                callable: callable.clone(),
                range: site.source_range,
                reason,
            })))
        };
        if let Some(staged) = crate::attribute_context::context_operation(&callable) {
            let value = self.stage_context_operation(&callable, staged, site, receiver, &arguments, &caller_environment, caller_evidence.as_ref())?;
            stack.push(value);
            return Ok(());
        }
        if let Some((origin, authority)) = self.static_call_authority {
            let caller = authority_viewer.unwrap_or_else(|| self.static_call_caller_module(origin));
            if !authority(caller, &callable) {
                return Err(blocked(StaticBlockReason::CrossPackageNonConst));
            }
        }

        // A generated getter remains an ordinary callable. Its definition
        // supplies the exact structural projection used to execute it.
        if let Some(crate::impls::CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { component }) = self
            .callable_definitions
            .and_then(|lookup| lookup(&callable))
            .map(|definition| &definition.body_provenance)
        {
            if !arguments.is_empty() {
                return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
            }
            let receiver = receiver.ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
            stack.push(self.project_component(receiver, component.index, Some(component))?);
            return Ok(());
        }

        if let Some(operation) = crate::const_native::ConstNativeRegistry::canonical().operation(&callable) {
            let receiver = receiver.ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
            self.charge_const_native_operation(operation, receiver, &arguments)?;
            let result_type = match site.result_type {
                Some(ty) => Some(self.substitute_specialization_type(ty, &caller_environment)?),
                None => None,
            };
            if matches!(
                operation,
                crate::const_native::ConstNativeOperation::TypeSubtype
                    | crate::const_native::ConstNativeOperation::TypeEquivalent
                    | crate::const_native::ConstNativeOperation::TypeFormEqual
            ) {
                stack.push(self.eval_const_native_type_relation(operation, receiver, &arguments)?);
                return Ok(());
            }
            if operation == crate::const_native::ConstNativeOperation::TypeFormHash {
                stack.push(self.eval_const_native_type_form_hash(receiver, &arguments)?);
                return Ok(());
            }
            if operation == crate::const_native::ConstNativeOperation::TypeUnion {
                stack.push(self.eval_const_native_type_union(receiver, &arguments)?);
                return Ok(());
            }
            if operation == crate::const_native::ConstNativeOperation::TypeIntersection {
                stack.push(self.eval_const_native_type_intersection(receiver, &arguments)?);
                return Ok(());
            }
            if matches!(
                operation,
                crate::const_native::ConstNativeOperation::SubtypeOfAsTest
                    | crate::const_native::ConstNativeOperation::TestOfAdmits
                    | crate::const_native::ConstNativeOperation::TestOfNarrow
            ) {
                let value = self.eval_const_native_carrier(operation, receiver, &arguments, result_type, &callable)?;
                stack.push(value);
                return Ok(());
            }
            let value =
                crate::const_native::apply_with_variant_admission(operation, receiver, &arguments, result_type, self.values, |values, variant, ty, fields| {
                    let unsupported = || crate::const_native::ConstNativeFailure::UnsupportedOperands;
                    let (_, enums) = self.semantic_tables.ok_or_else(unsupported)?;
                    let capability = enums.enum_info(&variant.owner).ok_or_else(unsupported)?.static_capability;
                    let info = enums.variant_info(&variant).ok_or_else(unsupported)?;
                    let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(unsupported)?;
                    let exact_case = types.exact_case_type(&variant, ty).map_err(|_| unsupported())?;
                    values.intern_variant(info, capability, exact_case, fields, types).map_err(|_| unsupported())
                })
                .map_err(|failure| match failure {
                    crate::const_native::ConstNativeFailure::Raise(_) => Stop::invalid(StaticEvalError::StaticRaise {
                        callable: Some(callable.clone()),
                    }),
                    crate::const_native::ConstNativeFailure::UnsupportedOperands => Stop::invalid(StaticEvalError::InvalidOperationOperands),
                })?;
            stack.push(value);
            return Ok(());
        }

        let program = match self.callable_programs.and_then(|programs| programs.get(&callable)) {
            Some(StaticCallableLowering::Program(program)) => program.as_ref(),
            Some(StaticCallableLowering::Blocked(block)) => return Err(Stop::invalid(StaticEvalError::CallableBlocked(Box::new(block.clone())))),
            None => return Err(blocked(StaticBlockReason::NoBody)),
        };
        if arguments.len() != program.parameter_count as usize {
            return Err(Stop::invalid(StaticEvalError::InvalidArgumentCount {
                expected: program.parameter_count as usize,
                actual: arguments.len(),
            }));
        }

        // Bindings and evidence keys are closed over the caller's environment
        // and normalized, so the callee frame sees only concrete types. The
        // checker keys each binding by the callee constraint instantiated at
        // this site; the callee's assumed sites form the same key from the
        // frame environment.
        let mut type_bindings = Vec::new();
        let mut evidence = BTreeMap::new();
        let mut conformance_bindings = Vec::new();
        if let Some(capability) = &site.conditional {
            for (parameter, ty) in capability.applicability.bindings.iter() {
                type_bindings.push((*parameter, *ty));
            }
            conformance_bindings.extend(capability.applicability.conformance_provenance.iter().flatten());
        }
        if let Some(specialization) = &site.specialization {
            for (parameter, argument) in specialization.bindings.iter() {
                let ty = match argument {
                    crate::types::store::StaticArgument::Term(ty) => *ty,
                    crate::types::store::StaticArgument::Value(value) => {
                        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                        types.intern_with_kind(crate::types::store::TypeData::Exact(*value), crate::types::id::KindId::TYPE)
                    }
                    _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                };
                type_bindings.push((*parameter, ty));
            }
            conformance_bindings.extend(specialization.conformances.iter());
        }
        type_bindings.extend(selected_derived_bindings);
        for (_, ty) in type_bindings.iter_mut() {
            let substituted = self.substitute_specialization_type(*ty, &caller_environment)?;
            *ty = self.normalize_specialized_type(substituted)?;
        }
        if let Some(covering) = self
            .callable_definitions
            .and_then(|lookup| lookup(&callable))
            .and_then(|definition| definition.inherent_body_context.as_ref())
            .and_then(|context| context.covering.as_ref())
        {
            let mut extra_bindings = Vec::new();
            for (&impl_parameter, &declaration_parameter) in &covering.impl_to_decl {
                let impl_ty = type_bindings.iter().find(|(p, _)| *p == impl_parameter).map(|(_, ty)| *ty);
                let decl_ty = type_bindings.iter().find(|(p, _)| *p == declaration_parameter).map(|(_, ty)| *ty);
                match (impl_ty, decl_ty) {
                    (Some(i_ty), Some(d_ty)) if i_ty != d_ty => {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    (Some(ty), None) => {
                        extra_bindings.push((declaration_parameter, ty));
                    }
                    (None, Some(ty)) => {
                        extra_bindings.push((impl_parameter, ty));
                    }
                    _ => {}
                }
            }
            type_bindings.extend(extra_bindings);
        }
        for binding in conformance_bindings {
            let resolved = match &binding.source {
                crate::checker::analysis::GenericCallConformanceSource::Exact { evidence } => {
                    Some(crate::generic_evidence::GenericConformanceEvidence::Exact(evidence.clone()))
                }
                crate::checker::analysis::GenericCallConformanceSource::Forwarded { caller_conformance } => {
                    let caller_conformance = self.canonical_conformance_key(caller_conformance, &caller_environment)?;
                    caller_evidence.get(&caller_conformance).cloned()
                }
                crate::checker::analysis::GenericCallConformanceSource::Derived { evidence } => {
                    Some(crate::generic_evidence::GenericConformanceEvidence::Derived(evidence.clone()))
                }
                crate::checker::analysis::GenericCallConformanceSource::CompilerDerived { .. } => None,
            };
            if let Some(resolved) = resolved {
                let key = self.canonical_conformance_key(&binding.callee_conformance, &caller_environment)?;
                evidence.insert(key, resolved);
            }
        }
        let environment = StaticSpecializationEnvironmentKey::normalized(std::iter::empty(), type_bindings, std::iter::empty()).map_err(Stop::from)?;
        let type_store = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let evidence_fingerprints = evidence
            .iter()
            .map(|(conformance, proof)| {
                (
                    conformance.clone(),
                    crate::db::fingerprint::generic_conformance_evidence_fingerprint(proof, type_store),
                )
            })
            .collect();
        let key = StaticCallKey {
            callable: callable.clone(),
            receiver,
            arguments: arguments.clone(),
            type_bindings: environment.type_bindings().to_vec(),
            evidence: evidence_fingerprints,
        };
        if let Some(value) = self.call_memo.get(&key).copied().filter(|_| self.effect_host.is_none()) {
            if self.static_budget.can_charge_cost(value.cost).is_ok() {
                self.memo_hits = self.memo_hits.saturating_add(1);
                self.replay_memo_cost(value.cost)?;
                stack.push(value.result);
                return Ok(());
            }
        }
        if self.active_calls.contains(&key) {
            return Err(Stop::invalid(StaticEvalError::InfiniteRecursion(callable)));
        }

        self.begin_memo_scope()?;
        let stack_base = stack.len();
        self.save_current_frame();
        self.inherited_specialization_environment = StaticSpecializationEnvironmentKey::default();
        self.inherited_trusted_branch_context = StaticTrustedBranchContext::default();
        self.locals = vec![None; program.local_count as usize];
        self.canonical_arguments = arguments.into_iter().map(StaticArgument::Value).collect();
        self.callable_frame = Some(CallableFrame {
            program,
            receiver,
            environment,
            evidence: std::sync::Arc::new(evidence),
        });
        self.active_calls.insert(key.clone());
        self.push_trace(StaticEvalTraceFrame::Expression(site.source_range))?;
        work.push(Work::FinishStaticCall(key, stack_base));
        work.push(Work::EvaluateOperational(&program.root));
        Ok(())
    }

    /// The checked TypeForm union computes a conservative least-upper bound.
    ///
    /// Representation-exact identities and hierarchy-aware subtype absorption
    /// are both delegated to the shared bounded TypeForm kernel so static and
    /// runtime construction agree on the same semantic antichain.
    fn eval_const_native_type_union(&mut self, receiver: StaticValueRef, arguments: &[StaticValueRef]) -> Result<StaticValueRef, Stop> {
        let [right] = arguments else {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        };
        let target = |value| match self.values.get(value).map_err(Stop::from)? {
            StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => Ok(*ty),
            _ => Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
        };
        let left = target(receiver)?;
        let right = target(*right)?;
        let hierarchy = self.hierarchy.ok_or(Stop::Blocked(crate::types::outcome::BlockReason::SuppressedDependency))?;
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let result = decide_const_native_type_union(types, hierarchy, left, right, self.budget, self.cancellation)?;
        self.values.intern_type(result, types).map_err(Stop::from)
    }

    /// The checked TypeForm intersection computes a conservative greatest-lower
    /// bound. Representation-exact identities are applied first; hierarchy-aware
    /// subtype absorption is decided through the bounded relation kernel. An
    /// undecided relation never collapses the intersection to `Never`.
    fn eval_const_native_type_intersection(&mut self, receiver: StaticValueRef, arguments: &[StaticValueRef]) -> Result<StaticValueRef, Stop> {
        let [right] = arguments else {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        };
        let target = |value| match self.values.get(value).map_err(Stop::from)? {
            StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => Ok(*ty),
            _ => Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
        };
        let left = target(receiver)?;
        let right = target(*right)?;
        let hierarchy = self.hierarchy.ok_or(Stop::Blocked(crate::types::outcome::BlockReason::SuppressedDependency))?;
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let result = decide_const_native_type_intersection(types, hierarchy, left, right, self.budget, self.cancellation)?;
        self.values.intern_type(result, types).map_err(Stop::from)
    }

    /// Shared native metering for checked source calls and portable operations.
    fn charge_const_native_operation(
        &mut self,
        operation: crate::const_native::ConstNativeOperation,
        receiver: StaticValueRef,
        arguments: &[StaticValueRef],
    ) -> Result<(), Stop> {
        if std::env::var_os("TELOS_DEBUG_TYPEFORM").is_some()
            && matches!(
                operation,
                crate::const_native::ConstNativeOperation::TypeFormEqual | crate::const_native::ConstNativeOperation::TypeFormHash
            )
        {
            eprintln!(
                "type-form native preflight {operation:?}: receiver={:#?}, arguments={:#?}",
                self.values.get(receiver),
                arguments.iter().map(|argument| self.values.get(*argument)).collect::<Vec<_>>()
            );
        }
        let cost = crate::static_eval::const_native_cost::cost(operation, receiver, arguments, self.values).map_err(|error| match error {
            crate::static_eval::const_native_cost::ConstNativeCostError::UnsupportedOperands => Stop::invalid(StaticEvalError::InvalidOperationOperands),
            crate::static_eval::const_native_cost::ConstNativeCostError::Overflow => Stop::Budget(crate::types::outcome::BudgetReport::new(
                crate::types::outcome::BudgetKind::StaticFuel,
                self.static_budget.limits().max_fuel,
                u64::MAX,
            )),
        })?;
        self.static_budget
            .charge_cost(StaticEvalCost {
                fuel: cost.fuel,
                semantic_bytes: cost.semantic_bytes,
                ..Default::default()
            })
            .map_err(Stop::Budget)?;
        self.const_native_fuel = self.const_native_fuel.saturating_add(cost.fuel);
        Ok(())
    }

    /// Compare checked type-form denotations through the bounded canonical
    /// relation/identity kernels, rather than descriptor object identity.
    fn eval_const_native_type_relation(
        &mut self,
        operation: crate::const_native::ConstNativeOperation,
        receiver: StaticValueRef,
        arguments: &[StaticValueRef],
    ) -> Result<StaticValueRef, Stop> {
        let [right] = arguments else {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        };
        let denotation = |value| match self.values.get(value).map_err(Stop::from)? {
            StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => Ok(*ty),
            _ => Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
        };
        let (left, right) = (denotation(receiver)?, denotation(*right)?);
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let hierarchy = self.hierarchy.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let initial_steps = self.budget.steps_taken;
        let decision = if operation == crate::const_native::ConstNativeOperation::TypeFormEqual {
            use crate::types::type_form_identity::TypeFormIdentityOutcome as Outcome;
            match crate::types::type_form_identity::equal_bounded(types, hierarchy, left, right, self.budget, self.cancellation) {
                Outcome::Decided(value) => Ok(value),
                Outcome::Symbolic(reason) => Err(Stop::Unknown(reason)),
                Outcome::Blocked(reason) => Err(Stop::Blocked(reason)),
                Outcome::Dynamic(obligation) => Err(Stop::Dynamic(obligation)),
                Outcome::Cancelled => Err(Stop::Cancelled),
                Outcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
                Outcome::InternalFailure(_) => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
            }
        } else {
            decide_const_native_type_relation(operation, types, hierarchy, left, right, self.budget, self.cancellation)
        };
        // Meter graph and relation work as well as the native dispatch itself.
        // Preserve cancellation and proof-budget terminal outcomes.
        let work = self.budget.steps_taken.saturating_sub(initial_steps);
        let fuel = self.static_budget.charge_fuel(work).map_err(Stop::Budget);
        let decision = decision?;
        fuel?;
        Ok(self.values.intern_bool(decision))
    }

    fn eval_const_native_type_form_hash(&mut self, receiver: StaticValueRef, arguments: &[StaticValueRef]) -> Result<StaticValueRef, Stop> {
        if !arguments.is_empty() {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        }
        let ty = match self.values.get(receiver).map_err(Stop::from)? {
            StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => *ty,
            _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
        };
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let hierarchy = self.hierarchy.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let initial_steps = self.budget.steps_taken;
        use crate::types::type_form_identity::TypeFormIdentityOutcome as Outcome;
        let hash = match crate::types::type_form_identity::hash_bounded(types, hierarchy, ty, self.budget, self.cancellation) {
            Outcome::Decided(hash) => hash,
            Outcome::Symbolic(reason) => return Err(Stop::Unknown(reason)),
            Outcome::Blocked(reason) => return Err(Stop::Blocked(reason)),
            Outcome::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
            Outcome::Cancelled => return Err(Stop::Cancelled),
            Outcome::BudgetExceeded(report) => return Err(Stop::Budget(report)),
            Outcome::InternalFailure(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        };
        let work = self.budget.steps_taken.saturating_sub(initial_steps);
        self.static_budget.charge_fuel(work).map_err(Stop::Budget)?;
        // Match the runtime hash contract: hash values stay within the exact
        // 53-bit integer range used by primitive hash implementations.
        Ok(self.values.intern_int(BigInt::from(hash & 0x1F_FFFF_FFFF_FFFF)))
    }

    fn eval_const_native_carrier(
        &mut self,
        operation: crate::const_native::ConstNativeOperation,
        receiver: StaticValueRef,
        arguments: &[StaticValueRef],
        result_type: Option<TypeId>,
        callable: &crate::identity::CallableId,
    ) -> Result<StaticValueRef, Stop> {
        use crate::checker::type_test::is_runtime_class;
        use crate::const_native::ConstNativeOperation as Op;
        use crate::static_value::membership::{StaticMembership, StaticMembershipTables};
        use crate::types::TypeStore;
        use crate::types::store::TypeData;

        let receiver_data = self.values.get(receiver).map_err(Stop::from)?.clone();
        let (Some(types), Some((data, enums)), Some(hierarchy)) = (evaluator_type_store_mut(&mut self.canonical_types), self.semantic_tables, self.hierarchy)
        else {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        };
        let declarations = self.declarations;

        let admit_option = |values: &mut StaticValueStore,
                            types: &mut TypeStore,
                            selector: &str,
                            fields: Vec<(crate::identity::VariantFieldId, StaticValueRef)>,
                            result_type: Option<TypeId>|
         -> Result<StaticValueRef, Stop> {
            let ty = result_type.ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
            let selector =
                telos_common::selector::Selector::try_decode_exact(selector).map_err(|_| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
            let variant = crate::identity::VariantId::new(crate::core_surface::CoreDeclarationIds::default().option, selector);
            let capability = enums
                .enum_info(&variant.owner)
                .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?
                .static_capability;
            let info = enums
                .variant_info(&variant)
                .ok_or_else(|| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
            let exact_case = types
                .exact_case_type(&variant, ty)
                .map_err(|_| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
            values
                .intern_variant(info, capability, exact_case, fields, types)
                .map_err(|_| Stop::invalid(StaticEvalError::InvalidOperationOperands))
        };

        match operation {
            Op::SubtypeOfAsTest => {
                if !arguments.is_empty() {
                    return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                }
                let target_ty = match receiver_data {
                    StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => ty,
                    _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                };
                // Unknown denotation is not a refusal of testability. Preserve the
                // enclosing evaluation's terminal states before attempting admission.
                match crate::static_value::membership::mentions_open_structure(types, target_ty, self.budget, self.cancellation) {
                    Ok(false) => {}
                    Ok(true) => return Err(Stop::Unknown(crate::types::evidence::UnknownReason::UnderconstrainedTypeVariable)),
                    Err(StaticMembership::Cancelled) => return Err(Stop::Cancelled),
                    Err(StaticMembership::BudgetExceeded(report)) => return Err(Stop::Budget(report)),
                    Err(StaticMembership::InternalFailure(message)) => return Err(Stop::invalid(StaticEvalError::MembershipInternalFailure(message))),
                    Err(_) => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                }
                if !types.is_proper_type(target_ty) {
                    return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                }
                let mut admission = StaticTestability::new(types, hierarchy, declarations, enums, self.budget, self.cancellation);
                let Some(witness) = admission.certify_type(target_ty, 0)? else {
                    return admit_option(self.values, types, "None", Vec::new(), result_type);
                };
                let carrier = self.values.intern_test_carrier(witness, types).map_err(Stop::from)?;
                let option_decl = crate::core_surface::CoreDeclarationIds::default().option;
                let some_selector =
                    telos_common::selector::Selector::try_decode_exact("Some(_)").map_err(|_| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
                let some_variant = crate::identity::VariantId::new(option_decl, some_selector);
                let field_id = crate::identity::VariantFieldId::new(some_variant, 0);
                admit_option(self.values, types, "Some(_)", vec![(field_id, carrier)], result_type)
            }
            Op::TestOfAdmits | Op::TestOfNarrow => {
                let [subject] = arguments else {
                    return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                };
                let target_ty = match receiver_data {
                    StaticValueData::TestCarrier(ty) => ty,
                    StaticValueData::Type(ty) => {
                        let is_implicit_class_object = types.is_proper_type(ty)
                            && matches!(types.get(ty), TypeData::Nominal { declaration } if is_runtime_class(hierarchy, declaration))
                            && declarations.is_none_or(|d| {
                                !static_declaration_is_type_only(
                                    types,
                                    d,
                                    match types.get(ty) {
                                        TypeData::Nominal { declaration } => declaration,
                                        _ => unreachable!(),
                                    },
                                )
                            });
                        if !is_implicit_class_object {
                            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
                        }
                        ty
                    }
                    _ => return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
                };
                let mut scratch = types.clone();
                let substitution = crate::types::substitution::TypeSubstitution::new();
                let mut context = super::pattern::StaticPatternMembershipContext {
                    types: &mut scratch,
                    hierarchy,
                    tables: StaticMembershipTables { data, enums },
                    substitution: &substitution,
                    query_budget: self.budget,
                };
                let matched = match super::pattern::checked_static_membership(self.values, *subject, target_ty, &mut context, self.cancellation) {
                    StaticMembership::Member => true,
                    StaticMembership::NotMember => false,
                    StaticMembership::Cancelled => return Err(Stop::Cancelled),
                    StaticMembership::BudgetExceeded(report) => return Err(Stop::Budget(report)),
                    StaticMembership::Unknown => return Err(Stop::Unknown(crate::types::evidence::UnknownReason::UnderconstrainedTypeVariable)),
                    StaticMembership::Blocked(reason) => return Err(Stop::Blocked(reason)),
                    StaticMembership::Dynamic(obligation) => return Err(Stop::Dynamic(obligation)),
                    StaticMembership::InternalFailure(message) => return Err(Stop::invalid(StaticEvalError::MembershipInternalFailure(message))),
                };
                if operation == Op::TestOfAdmits {
                    Ok(self.values.intern_bool(matched))
                } else if matched {
                    let option_decl = crate::core_surface::CoreDeclarationIds::default().option;
                    let some_selector =
                        telos_common::selector::Selector::try_decode_exact("Some(_)").map_err(|_| Stop::invalid(StaticEvalError::InvalidOperationOperands))?;
                    let some_variant = crate::identity::VariantId::new(option_decl, some_selector);
                    let field_id = crate::identity::VariantFieldId::new(some_variant, 0);
                    admit_option(self.values, types, "Some(_)", vec![(field_id, *subject)], result_type)
                } else {
                    admit_option(self.values, types, "None", Vec::new(), result_type)
                }
            }
            _ => {
                let _ = callable;
                Err(Stop::invalid(StaticEvalError::InvalidOperationOperands))
            }
        }
    }

    /// Enters a compiler-issued root call. The compiler, not a source module,
    /// is the caller, so no cross-package static-call authority applies to
    /// this frame; calls made by the callee are checked as usual.
    #[allow(clippy::ptr_arg)]
    fn enter_root_call(&mut self, call: StaticRootCall, work: &mut Vec<Work<'a>>, stack: &mut Vec<StaticValueRef>) -> Result<(), Stop> {
        use crate::static_callable::{StaticBlock, StaticBlockReason, StaticCallableLowering};
        let program = match self.callable_programs.and_then(|programs| programs.get(&call.callable)) {
            Some(StaticCallableLowering::Program(program)) => program.as_ref(),
            Some(StaticCallableLowering::Blocked(block)) => return Err(Stop::invalid(StaticEvalError::CallableBlocked(Box::new(block.clone())))),
            None => {
                return Err(Stop::invalid(StaticEvalError::CallableBlocked(Box::new(StaticBlock {
                    callable: call.callable.clone(),
                    range: call.range,
                    reason: StaticBlockReason::NoBody,
                }))));
            }
        };
        if call.arguments.len() != program.parameter_count as usize {
            return Err(Stop::invalid(StaticEvalError::InvalidArgumentCount {
                expected: program.parameter_count as usize,
                actual: call.arguments.len(),
            }));
        }
        let mut type_bindings = call.type_bindings;
        for (_, ty) in type_bindings.iter_mut() {
            *ty = self.normalize_specialized_type(*ty)?;
        }
        let environment = StaticSpecializationEnvironmentKey::normalized(std::iter::empty(), type_bindings, std::iter::empty()).map_err(Stop::from)?;
        let evidence = std::sync::Arc::new(call.evidence.into_iter().collect::<BTreeMap<_, _>>());
        self.root_call_environment = Some(environment.clone());
        self.root_call_evidence = Some(evidence.clone());
        let key = StaticCallKey {
            callable: call.callable.clone(),
            receiver: Some(call.receiver),
            arguments: call.arguments.clone(),
            type_bindings: environment.type_bindings().to_vec(),
            evidence: Vec::new(),
        };
        self.begin_memo_scope()?;
        let stack_base = stack.len();
        self.save_current_frame();
        self.inherited_specialization_environment = StaticSpecializationEnvironmentKey::default();
        self.inherited_trusted_branch_context = StaticTrustedBranchContext::default();
        self.locals = vec![None; program.local_count as usize];
        self.canonical_arguments = call.arguments.into_iter().map(StaticArgument::Value).collect();
        self.callable_frame = Some(CallableFrame {
            program,
            receiver: Some(call.receiver),
            environment,
            evidence,
        });
        self.active_calls.insert(key.clone());
        self.push_trace(StaticEvalTraceFrame::Expression(call.range))?;
        work.push(Work::FinishStaticCall(key, stack_base));
        work.push(Work::EvaluateOperational(&program.root));
        Ok(())
    }

    /// Closes one compiler-issued context call over the active hook frame.
    ///
    /// This mirrors ordinary static-call specialization, but records the
    /// selected proof instead of entering the context method's Telos body.
    fn staged_context_call_evidence(
        &mut self,
        operation: crate::attribute_context::AttributeContextOperation,
        site: &crate::static_callable::StaticCallSite,
        caller_environment: &StaticSpecializationEnvironmentKey,
        caller_evidence: &BTreeMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>,
    ) -> Result<crate::attribute_context::StagedCallEvidence, Stop> {
        use crate::checker::analysis::GenericCallConformanceSource;
        use crate::generic_evidence::GenericConformanceEvidence;
        use crate::types::store::StaticArgument;

        let mut type_bindings = Vec::new();
        let mut conformance_bindings = Vec::new();
        if let Some(capability) = &site.conditional {
            type_bindings.extend(capability.applicability.bindings.iter().map(|(parameter, ty)| (*parameter, *ty)));
            conformance_bindings.extend(capability.applicability.conformance_provenance.iter().flatten());
        }
        if let Some(specialization) = &site.specialization {
            for (parameter, argument) in specialization.bindings.iter() {
                let StaticArgument::Term(ty) = argument else {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                };
                type_bindings.push((*parameter, *ty));
            }
            conformance_bindings.extend(specialization.conformances.iter());
        }

        for (_, ty) in type_bindings.iter_mut() {
            let substituted = self.substitute_specialization_type(*ty, caller_environment)?;
            *ty = self.normalize_specialized_type(substituted)?;
        }
        let mut conformances = BTreeMap::new();
        for binding in conformance_bindings {
            let evidence = match &binding.source {
                GenericCallConformanceSource::Exact { evidence } => {
                    self.substitute_staged_conformance_evidence(GenericConformanceEvidence::Exact(evidence.clone()), caller_environment)?
                }
                GenericCallConformanceSource::Forwarded { caller_conformance } => {
                    let caller_key = self.canonical_conformance_key(caller_conformance, caller_environment)?;
                    caller_evidence
                        .get(&caller_key)
                        .cloned()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::MissingConformanceEvidence(site.target.clone())))?
                }
                GenericCallConformanceSource::Derived { evidence } => {
                    self.substitute_staged_conformance_evidence(GenericConformanceEvidence::Derived(evidence.clone()), caller_environment)?
                }
                GenericCallConformanceSource::CompilerDerived { evidence } => GenericConformanceEvidence::CompilerDerived(evidence.clone()),
            };
            let key = self.canonical_conformance_key(&binding.callee_conformance, caller_environment)?;
            if let Some(previous) = conformances.insert(key.clone(), evidence.clone())
                && previous != evidence
            {
                return Err(Stop::invalid(StaticEvalError::AttributeContextMisuse {
                    callable: site.target.clone(),
                    reason: format!("conflicting checked conformance evidence for {key:?}").into(),
                }));
            }
        }

        if operation == crate::attribute_context::AttributeContextOperation::Publish {
            merge_publish_root_evidence(
                &site.target,
                self.root_call_environment.as_ref(),
                self.root_call_evidence.as_deref(),
                &mut type_bindings,
                &mut conformances,
            )?;
        }
        let normalized = StaticSpecializationEnvironmentKey::normalized(std::iter::empty(), type_bindings, std::iter::empty()).map_err(Stop::from)?;

        Ok(crate::attribute_context::StagedCallEvidence {
            type_bindings: normalized.type_bindings().to_vec().into_boxed_slice(),
            conformances: conformances.into_iter().collect::<Vec<_>>().into_boxed_slice(),
        })
    }

    /// A requirement's method quantifiers survive specialization of its
    /// enclosing hook. Normalize under those checked constraints so
    /// projections such as Arm::Result retain their symbolic contract.
    fn specialize_staged_contract_type(
        &mut self,
        ty: TypeId,
        caller_environment: &StaticSpecializationEnvironmentKey,
        method_evidence: Option<&crate::generic_evidence::GenericEvidenceEnvironment>,
    ) -> Result<TypeId, Stop> {
        use crate::types::ProjectionNormalizationResult as Normalization;

        let substituted = self.substitute_specialization_type(ty, caller_environment)?;
        match self.normalize_specialized_projection(substituted, method_evidence)? {
            Normalization::Normalized(ty) | Normalization::Symbolic(ty) => Ok(ty),
            Normalization::Cancelled => Err(Stop::Cancelled),
            Normalization::BudgetExceeded(report) => Err(Stop::Budget(report)),
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn substitute_staged_type_term(
        &mut self,
        term: &mut crate::types::parameter::TypeTerm,
        caller_environment: &StaticSpecializationEnvironmentKey,
    ) -> Result<(), Stop> {
        if let crate::types::parameter::TypeTerm::Canonical(ty) = term {
            let substituted = self.substitute_specialization_type(*ty, caller_environment)?;
            *ty = self.normalize_specialized_type(substituted)?;
        }
        Ok(())
    }

    fn substitute_staged_requirement_view(
        &mut self,
        view: &mut crate::traits::InstantiatedTraitRequirement,
        caller_environment: &StaticSpecializationEnvironmentKey,
    ) -> Result<(), Stop> {
        use crate::declaration_type::{DeclaredTypeFact, DeclaredTypeState};
        use crate::generic_evidence::GenericEvidenceEnvironment;
        use crate::signature::{ParameterContract, RestValueContract};
        use crate::types::parameter::{GenericConstraint, TypeTerm};

        let signature = &mut view.signature;
        let method_evidence = if let Some(generics) = &mut signature.generics {
            let substitute = |evaluator: &mut Self, term: &mut TypeTerm| -> Result<(), Stop> {
                if let TypeTerm::Canonical(ty) = term {
                    *ty = evaluator.substitute_specialization_type(*ty, caller_environment)?;
                }
                Ok(())
            };
            for constraint in generics.constraints.iter_mut() {
                match constraint {
                    GenericConstraint::Subtype { lower, upper } => {
                        substitute(self, lower)?;
                        substitute(self, upper)?;
                    }
                    GenericConstraint::Equivalent { left, right } => {
                        substitute(self, left)?;
                        substitute(self, right)?;
                    }
                    GenericConstraint::Conforms { subject, trait_ref } => {
                        substitute(self, subject)?;
                        for argument in trait_ref.arguments.iter_mut() {
                            *argument = self.substitute_specialization_type(*argument, caller_environment)?;
                        }
                    }
                }
            }
            let (_, _, trait_surfaces, _) = self.conformance.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
            Some(
                GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), trait_surfaces)
                    .map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?,
            )
        } else {
            None
        };

        let specialize_fact = |evaluator: &mut Self, fact: &mut DeclaredTypeFact| -> Result<(), Stop> {
            if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = &mut fact.state {
                *ty = evaluator.specialize_staged_contract_type(*ty, caller_environment, method_evidence.as_ref())?;
            }
            Ok(())
        };

        for parameter in signature.parameters.iter_mut() {
            specialize_fact(self, &mut parameter.declared_type)?;
            match &mut parameter.contract {
                ParameterContract::Fixed(fact) => specialize_fact(self, fact)?,
                ParameterContract::Rest { contract, .. } => match contract {
                    RestValueContract::Element(fact) => specialize_fact(self, fact)?,
                    RestValueContract::Lane(ty) => {
                        *ty = self.specialize_staged_contract_type(*ty, caller_environment, method_evidence.as_ref())?;
                    }
                    RestValueContract::Unconstrained | RestValueContract::Invalid(_) => {}
                },
            }
            parameter.rest = parameter.contract.rest_mode();
        }
        specialize_fact(self, &mut signature.declared_return)?;

        if let Some(inferred) = &mut signature.inferred_return
            && let Some(ty) = inferred.ty()
        {
            let specialized = self.specialize_staged_contract_type(ty, caller_environment, method_evidence.as_ref())?;
            let origin = inferred.origin().expect("known type evidence always has an origin");
            *inferred = inferred.derive_known_type(specialized, origin);
        }
        Ok(())
    }

    /// Stages one compiler-issued attribute context operation on the active
    /// effect host. With no host the operation is outside any hook and fails
    /// closed: its Telos body is never a substitute for the staged effect.
    fn substitute_staged_conformance_evidence(
        &mut self,
        evidence: crate::generic_evidence::GenericConformanceEvidence,
        caller_environment: &StaticSpecializationEnvironmentKey,
    ) -> Result<crate::generic_evidence::GenericConformanceEvidence, Stop> {
        use crate::generic_evidence::{DerivedConformanceEvidence, DerivedConformanceOrigin, GenericConformanceEvidence, NestedGenericEvidence};
        if caller_environment.type_bindings().is_empty() {
            return Ok(evidence);
        }
        match evidence {
            GenericConformanceEvidence::Exact(exact) => {
                let mut updated = (*exact).clone();

                let mut bindings = std::collections::HashMap::with_capacity(updated.impl_environment.bindings.len());
                for (parameter, ty) in updated.impl_environment.bindings.iter() {
                    let substituted = self.substitute_specialization_type(*ty, caller_environment)?;
                    let normalized = self.normalize_specialized_type(substituted)?;
                    bindings.insert(*parameter, normalized);
                }
                updated.impl_environment.bindings = bindings.into();

                let target_sub = self.substitute_specialization_type(updated.exact_target, caller_environment)?;
                updated.exact_target = self.normalize_specialized_type(target_sub)?;
                for ty in updated.exact_trait_ref.arguments.iter_mut() {
                    let substituted = self.substitute_specialization_type(*ty, caller_environment)?;
                    *ty = self.normalize_specialized_type(substituted)?;
                }

                // An exact proof is a closed semantic product, not merely a
                // conformance key plus an impl environment. Associated
                // bindings and instantiated requirement views may contain
                // parameters owned by the static hook implementation. Close
                // them over the same caller environment before the proof
                // escapes staging. This keeps Physical, initialize/read/write
                // contracts, and the exact conformance key in one canonical
                // parameter universe.
                let mut associated_types = std::collections::BTreeMap::new();
                for (requirement, binding) in updated.associated_types.iter() {
                    let mut binding = binding.clone();
                    if let crate::impls::AssociatedTypeBindingValue::Type(ty) = &mut binding.value {
                        let substituted = self.substitute_specialization_type(*ty, caller_environment)?;
                        *ty = self.normalize_specialized_type(substituted)?;
                    }
                    associated_types.insert(requirement.clone(), binding);
                }
                updated.associated_types = crate::checker::analysis_map::AnalysisMap::from_source(associated_types);

                let mut requirement_views = std::collections::BTreeMap::new();
                for (requirement, view) in updated.requirement_views.iter() {
                    let mut view = view.clone();
                    self.substitute_staged_requirement_view(&mut view, caller_environment)?;
                    requirement_views.insert(requirement.clone(), view);
                }
                updated.requirement_views = crate::checker::analysis_map::AnalysisMap::from_source(requirement_views);

                for constraint in updated.trait_header_contract.iter_mut() {
                    use crate::types::parameter::GenericConstraint;
                    match constraint {
                        GenericConstraint::Subtype { lower, upper } => {
                            self.substitute_staged_type_term(lower, caller_environment)?;
                            self.substitute_staged_type_term(upper, caller_environment)?;
                        }
                        GenericConstraint::Equivalent { left, right } => {
                            self.substitute_staged_type_term(left, caller_environment)?;
                            self.substitute_staged_type_term(right, caller_environment)?;
                        }
                        GenericConstraint::Conforms { subject, trait_ref } => {
                            self.substitute_staged_type_term(subject, caller_environment)?;
                            for argument in trait_ref.arguments.iter_mut() {
                                let substituted = self.substitute_specialization_type(*argument, caller_environment)?;
                                *argument = self.normalize_specialized_type(substituted)?;
                            }
                        }
                    }
                }

                if let Some(proofs) = &updated.trait_header_conformance_proofs {
                    let mut specialized = std::collections::BTreeMap::new();
                    for (key, proof) in proofs.iter() {
                        let key = self.canonical_conformance_key(key, caller_environment)?;
                        let proof = self.substitute_staged_conformance_evidence(proof.clone(), caller_environment)?;
                        specialized.insert(key, proof);
                    }
                    updated.trait_header_conformance_proofs = Some(crate::checker::analysis_map::AnalysisMap::from_source(specialized));
                }

                Ok(GenericConformanceEvidence::Exact(std::sync::Arc::new(updated)))
            }
            GenericConformanceEvidence::Derived(derived) => {
                let mut bindings = crate::types::substitution::TypeSubstitution::new();
                for (parameter, ty) in derived.impl_bindings.bindings() {
                    let substituted = self.substitute_specialization_type(*ty, caller_environment)?;
                    let normalized = self.normalize_specialized_type(substituted)?;
                    let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    bindings.bind_classified_term(types, *parameter, normalized);
                }
                for (&parameter, &value) in derived.impl_bindings.value_bindings().iter() {
                    bindings.bind_value(parameter, value);
                }
                let origin = match &derived.origin {
                    DerivedConformanceOrigin::ConditionalSource { exact_source } => DerivedConformanceOrigin::ConditionalSource {
                        exact_source: exact_source.clone(),
                    },
                    DerivedConformanceOrigin::GuardedRule {
                        rule,
                        exact_subject,
                        exact_trait_ref,
                    } => {
                        let sub = self.substitute_specialization_type(*exact_subject, caller_environment)?;
                        let exact_subject = self.normalize_specialized_type(sub)?;
                        let mut exact_trait_ref = exact_trait_ref.clone();
                        for ty in exact_trait_ref.arguments.iter_mut() {
                            let substituted = self.substitute_specialization_type(*ty, caller_environment)?;
                            *ty = self.normalize_specialized_type(substituted)?;
                        }
                        DerivedConformanceOrigin::GuardedRule {
                            rule: rule.clone(),
                            exact_subject,
                            exact_trait_ref,
                        }
                    }
                };
                let mut nested = Vec::with_capacity(derived.nested.len());
                for item in derived.nested.iter() {
                    match item {
                        NestedGenericEvidence::Conformance(inner) => {
                            nested.push(NestedGenericEvidence::Conformance(
                                self.substitute_staged_conformance_evidence(inner.clone(), caller_environment)?,
                            ));
                        }
                        other => nested.push(other.clone()),
                    }
                }
                Ok(GenericConformanceEvidence::Derived(std::sync::Arc::new(DerivedConformanceEvidence {
                    origin,
                    impl_bindings: bindings,
                    nested: nested.into_boxed_slice(),
                })))
            }
            other => Ok(other),
        }
    }

    fn stage_context_operation(
        &mut self,
        callable: &crate::identity::CallableId,
        staged: (
            crate::attribute_staging::PrivilegedProtocol,
            crate::attribute_context::AttributeContextOperation,
        ),
        site: &crate::static_callable::StaticCallSite,
        receiver: Option<StaticValueRef>,
        arguments: &[StaticValueRef],
        caller_environment: &StaticSpecializationEnvironmentKey,
        caller_evidence: &BTreeMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>,
    ) -> Result<StaticValueRef, Stop> {
        let misuse = |reason: &str| {
            Stop::invalid(StaticEvalError::AttributeContextMisuse {
                callable: callable.clone(),
                reason: reason.into(),
            })
        };
        if self.effect_host.is_none() {
            return Err(misuse("not inside a privileged attribute hook"));
        }
        let result_type = match site.result_type {
            Some(ty) => {
                let substituted = self.substitute_specialization_type(ty, caller_environment)?;
                Some(self.normalize_specialized_type(substituted)?)
            }
            None => None,
        };
        let evidence = self.staged_context_call_evidence(staged.1, site, caller_environment, caller_evidence)?;
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let host = self
            .effect_host
            .as_deref_mut()
            .ok_or_else(|| misuse("not inside a privileged attribute hook"))?;
        let call = crate::attribute_context::ContextCall {
            callable,
            protocol: staged.0,
            operation: staged.1,
            receiver,
            arguments,
            result_type,
            evidence: &evidence,
            range: site.source_range,
        };
        host.apply(call, &mut *self.values, types).map_err(|failure| match failure {
            crate::attribute_context::ContextCallFailure::Rejected(message) => Stop::invalid(StaticEvalError::AttributeRejected(message)),
            crate::attribute_context::ContextCallFailure::Misuse(reason) => misuse(&reason),
        })
    }

    fn canonical_program_for_body(&self, body: &'a CheckedStaticBody) -> Option<&'a crate::static_definition::CanonicalStaticProgram> {
        if let crate::static_definition::StaticDefinitionBodyRepr::Operational(program) = &body.root {
            return Some(program);
        }
        self.definitions
            .and_then(|definitions| definitions.get(&body.owner.0))
            .and_then(|product| product.canonical_program.as_deref())
    }

    fn canonical_application_for_current_body(&self, ordinal: u32) -> Result<OperationalApplicationSite<'a>, Stop> {
        if let Some(frame) = &self.callable_frame {
            let row = frame
                .program
                .applications
                .get(ordinal as usize)
                .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
            return Ok(OperationalApplicationSite {
                ordinal,
                source_range: row.source_range,
                target: &row.target,
                signature: &row.signature,
                arguments: &row.arguments,
            });
        }
        let (owner, program) = match self.body {
            EvaluatorBody::Definition(body) => (
                body.owner.clone(),
                self.canonical_program_for_body(body)
                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?,
            ),
            EvaluatorBody::CanonicalDefinition { program, .. } => (program.owner.clone(), program),
            EvaluatorBody::Constant(_) | EvaluatorBody::Expression(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        };
        if program.owner != owner {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let row = program
            .applications
            .get(ordinal as usize)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if row.id.body != owner || row.id.ordinal != ordinal {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(OperationalApplicationSite {
            ordinal,
            source_range: row.source_range,
            target: &row.target,
            signature: &row.signature,
            arguments: &row.arguments,
        })
    }

    fn validate_result_domain(&mut self, result: StaticEvalResult) -> Result<StaticEvalResult, Stop> {
        match result {
            StaticEvalResult::Value(_) if self.body.is_value_result() => Ok(result),
            StaticEvalResult::Residual(residual) => {
                let crate::static_eval::machine::EvaluatorBody::Definition(body) = self.body else {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                };
                let actual = self.residual_result_domain(residual)?;
                if actual == body.result {
                    return Ok(result);
                }
                let (StaticValueDomain::ValueType(actual), StaticValueDomain::ValueType(expected)) = (actual, body.result) else {
                    return Err(Stop::invalid(StaticEvalError::InvalidResultDomain));
                };
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                let is_checked_structural = self.residuals().and_then(|store| store.get(residual).ok()).is_some_and(|node| match node {
                    StaticResidualData::Variant { variant, result_type, .. } => {
                        *result_type == actual
                            && actual.index() < types.len()
                            && matches!(types.get(actual), crate::types::store::TypeData::ExactCase { variant: exact, .. }
                                if types.variant_identity(*exact) == variant)
                    }
                    StaticResidualData::Pack { result_type, .. } => {
                        *result_type == actual
                            && actual.index() < types.len()
                            && matches!(
                                types.get(actual),
                                crate::types::store::TypeData::Pack(_) | crate::types::store::TypeData::PackFromPacks { .. }
                            )
                            && self.root_directly_returns_residual(node)
                    }
                    _ => false,
                });
                if !is_checked_structural {
                    return Err(Stop::invalid(StaticEvalError::InvalidResultDomain));
                }
                let hierarchy = self.hierarchy.ok_or(Stop::Blocked(crate::types::outcome::BlockReason::SuppressedDependency))?;
                let mut types = evaluator_type_store_ref(&self.canonical_types)
                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
                    .clone();
                match check_subtype_bounded(&mut types, hierarchy, actual, expected, self.budget, self.cancellation) {
                    RelationOutcome::Proven { .. } => Ok(result),
                    RelationOutcome::Refuted(_) => Err(Stop::invalid(StaticEvalError::InvalidResultDomain)),
                    RelationOutcome::Blocked(reason) => Err(Stop::Blocked(reason)),
                    RelationOutcome::DynamicBoundary(obligation) => Err(Stop::Dynamic(obligation)),
                    RelationOutcome::Cancelled => Err(Stop::Cancelled),
                    RelationOutcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
                    RelationOutcome::InternalFailure(_) => Err(Stop::invalid(StaticEvalError::InvalidResultDomain)),
                }
            }
            StaticEvalResult::KindedTerm(term) => {
                let Some(expected_kind) = self.body.result_as_kind() else {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                };
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if types.kind_of(term) != expected_kind {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                }
                Ok(result)
            }
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn complete_checked_type_form(&mut self, expression: ExpressionId, stack: &mut Vec<StaticValueRef>) -> Result<(), Stop> {
        let analysis = self
            .find_expression_analysis(expression)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        // A neutral bare-name type form can resolve to an ordinary value
        // binding (e.g. `type Key: Symbol = token`). The checker-selected
        // binding read, not the parser's syntactic category, is the authority.
        // Preserve the kinded and projected paths below.
        if self.source_eval_lane == SourceEvalLane::Value && analysis.binding_read.is_some() && analysis.denotation.is_none() {
            return match self.read_binding_value(expression)? {
                StaticEvalTerm::Value(value) => {
                    stack.push(value);
                    Ok(())
                }
                StaticEvalTerm::Residual(residual) => self.complete_residual_result(residual),
                StaticEvalTerm::Kinded(_) => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
            };
        }
        let form = match analysis.denotation.as_ref() {
            Some(crate::types::denotation::SemanticDenotation::TypeForm(form) | crate::types::denotation::SemanticDenotation::StaticTerm(form)) => *form,
            _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        };
        if let Some(projection) = self.body.member_projections().and_then(|projections| projections.get(&expression)).cloned() {
            let projection = self.specialize_member_projection(projection, analysis.range)?;
            let outcome = self.project_checked_member(&projection)?;
            self.complete_member_projection_outcome(projection, outcome, stack)?;
            return Ok(());
        }
        // A checked type form can be a first-class static value, not only
        // the kinded result of a static definition. Preserve that distinction:
        // constants and value-lane expressions push a value onto the operand stack.
        if self.source_eval_lane == SourceEvalLane::Value {
            stack.push(self.evaluate_source_type_value(form, analysis.range)?);
            return Ok(());
        }
        let expected_kind = self
            .body
            .result_as_kind()
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let parameter = match evaluator_type_store_ref(&self.canonical_types)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?
            .get(form)
        {
            crate::types::store::TypeData::Parameter(parameter) => Some(*parameter),
            _ => None,
        };
        if let Some(index) = parameter.and_then(|parameter| self.body.kinded_parameter_index(parameter))
            && let Some(residual) = self.residual_kinded_arguments.get(&index).copied()
        {
            if self.residual_result_domain(residual)? != StaticValueDomain::Kind(expected_kind) {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            self.complete_residual_result(residual)?;
            return Ok(());
        }
        let specialized = self.specialize_active_kinded_term(form, analysis.range)?;
        let specialized = self.normalize_condition_type(specialized)?;
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if types.kind_of(specialized) != expected_kind {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        if let Some(projection) = self.member_projection_for_type(specialized, expected_kind) {
            let residual = self.intern_member_projection_residual(projection)?;
            self.complete_residual_result(residual)?;
            return Ok(());
        }
        self.completed_kinded_result = Some(specialized);
        Ok(())
    }

    fn take_operational_type_result(&mut self, stack: &mut Vec<StaticValueRef>, stack_base: usize) -> Result<TypeId, Stop> {
        if let Some(ty) = self.completed_kinded_result.take() {
            if stack.len() != stack_base {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            return Ok(ty);
        }
        if self.completed_residual_result.is_some() || stack.len() != stack_base.saturating_add(1) {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let val = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        match self.values.get(val).map_err(Stop::from)? {
            StaticValueData::Type(ty) => Ok(*ty),
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn take_operational_type_member_argument(
        &mut self,
        stack: &mut Vec<StaticValueRef>,
        stack_base: usize,
    ) -> Result<crate::types::type_member::TypeMemberArgument, Stop> {
        use crate::types::type_member::{ConstTerm, TypeMemberArgument};
        if let Some(ty) = self.completed_kinded_result.take() {
            if stack.len() != stack_base {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            return Ok(TypeMemberArgument::Type(ty));
        }
        if self.completed_residual_result.is_some() || stack.len() != stack_base.saturating_add(1) {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let val = stack.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        enum ExtractedArg {
            Pattern(telos_common::selector::SelectorPattern),
            Int(crate::scalar::StaticInt),
            Ty(TypeId),
        }
        let extracted = match self.values.get(val).map_err(Stop::from)? {
            StaticValueData::SelectorPattern(pattern) => ExtractedArg::Pattern(pattern.clone()),
            StaticValueData::Int(int_value) => ExtractedArg::Int(int_value.clone()),
            StaticValueData::Type(ty) => ExtractedArg::Ty(*ty),
            _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        };
        match extracted {
            ExtractedArg::Pattern(pattern) => Ok(TypeMemberArgument::Const(ConstTerm::SelectorPattern(pattern))),
            ExtractedArg::Int(int_value) => {
                let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                Ok(TypeMemberArgument::Type(types.exact_int(int_value)))
            }
            ExtractedArg::Ty(ty) => Ok(TypeMemberArgument::Type(ty)),
        }
    }

    fn finish_operational_type_member_projection(
        &mut self,
        subject_ty: TypeId,
        selector: crate::types::type_member::TypeMemberSelector,
        collected: Vec<crate::types::type_member::TypeMemberArgument>,
    ) -> Result<(), Stop> {
        use crate::types::type_member::{
            IntrinsicTypeOperation, ProjectionSubject, TypeLevelProjection, TypeMemberApplicationError, derived_surface_operation, intrinsic_owner_for_type,
            lookup_intrinsic_type_operation, resolve_intrinsic_projection_operation,
        };
        let is_behavioral = matches!(
            derived_surface_operation(&selector),
            Some(IntrinsicTypeOperation::BehavioralSurface | IntrinsicTypeOperation::BehavioralAssociated)
        );
        let viewer = if is_behavioral { self.body.source_module() } else { None };
        let declarations_opt = self.declarations;
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let projection_subject = ProjectionSubject::Type(subject_ty);
        let derived_or_intrinsic = intrinsic_owner_for_type(types, declarations_opt, subject_ty)
            .and_then(|owner| lookup_intrinsic_type_operation(owner, &selector))
            .or_else(|| derived_surface_operation(&selector));
        let result_kind = derived_or_intrinsic
            .map(|operation| operation.signature_kinds(types).1)
            .unwrap_or(crate::types::id::KindId::TYPE);
        match resolve_intrinsic_projection_operation(types, declarations_opt, &projection_subject, &selector, &collected, None, result_kind) {
            Ok(_) | Err(TypeMemberApplicationError::NotIntrinsic) => {}
            Err(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
        let raw_projection = types.type_member_projection(
            TypeLevelProjection {
                subject: projection_subject,
                selector,
                arguments: collected.into_boxed_slice(),
                source_declaration: None,
                viewer,
            },
            result_kind,
        );
        let normalized = self.normalize_condition_type(raw_projection)?;
        if self.completed_kinded_result.replace(normalized).is_some() || self.completed_residual_result.is_some() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(())
    }

    fn specialize_member_projection(&mut self, mut projection: MemberProjection, source_range: SourceRange) -> Result<MemberProjection, Stop> {
        projection.subject = match projection.subject {
            MemberProjectionSubject::Type(ty) => MemberProjectionSubject::Type(self.specialize_active_kinded_term(ty, source_range)?),
            MemberProjectionSubject::RecordRow(row) => MemberProjectionSubject::RecordRow(row),
            MemberProjectionSubject::Value(value) => MemberProjectionSubject::Value(value),
        };
        let mut arguments = Vec::with_capacity(projection.arguments.len());
        for argument in projection.arguments.iter() {
            let specialized = match argument {
                MemberProjectionArgument::Kinded(crate::types::type_member::TypeMemberArgument::Type(ty)) => MemberProjectionArgument::Kinded(
                    crate::types::type_member::TypeMemberArgument::Type(self.specialize_active_kinded_term(*ty, source_range)?),
                ),
                MemberProjectionArgument::Kinded(argument) => MemberProjectionArgument::Kinded(argument.clone()),
                MemberProjectionArgument::Value(value) => MemberProjectionArgument::Value(*value),
            };
            arguments.push(specialized);
        }
        projection.arguments = arguments.into_boxed_slice();
        projection.result_domain = match projection.result_domain {
            StaticValueDomain::Kind(kind) => StaticValueDomain::Kind(kind),
            StaticValueDomain::ValueType(ty) => StaticValueDomain::ValueType(self.specialize_active_kinded_term(ty, source_range)?),
        };
        if let Some(evidence) = projection.evidence.take() {
            let subject = match evidence.subject {
                TypeTerm::Canonical(ty) => TypeTerm::Canonical(self.specialize_active_kinded_term(ty, source_range)?),
                TypeTerm::SelfType(self_type) => TypeTerm::SelfType(self_type),
                TypeTerm::Infer(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
            };
            let mut trait_arguments = Vec::with_capacity(evidence.trait_ref.arguments.len());
            for argument in evidence.trait_ref.arguments.iter() {
                trait_arguments.push(self.specialize_active_kinded_term(*argument, source_range)?);
            }
            projection.evidence = Some(GenericConformanceKey::new(
                subject,
                TraitRef::new(evidence.trait_ref.declaration, trait_arguments),
            ));
        }
        Ok(projection)
    }

    fn project_checked_member(&mut self, projection: &MemberProjection) -> Result<crate::member_projection::StaticMemberProjectionOutcome, Stop> {
        let (data, enums) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let (_, _, _, declarations) = self.conformance.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        static STRUCTURAL_IDS: std::sync::OnceLock<crate::core_surface::identity::StructuralUniverseIds> = std::sync::OnceLock::new();
        let ids = STRUCTURAL_IDS.get_or_init(crate::core_surface::identity::StructuralUniverseIds::new);
        let classifier = crate::structural::StructuralClassifier::new(data, enums);
        let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let mut projector = crate::structural_reflection::StructuralReflectionProjector::new(classifier, ids, types, self.values, declarations, data, enums)
            .with_budget(&mut self.static_budget, self.cancellation);
        projector
            .project_member(&projection.subject, &projection.member, &projection.arguments, None)
            .map_err(|error| match error {
                crate::structural_reflection::StructuralReflectionError::Cancelled => Stop::Cancelled,
                crate::structural_reflection::StructuralReflectionError::BudgetExceeded(report) => Stop::Budget(report),
                other => Stop::invalid(StaticEvalError::MemberProjection(other.to_string().into_boxed_str())),
            })
    }

    fn complete_member_projection_outcome(
        &mut self,
        request: MemberProjection,
        outcome: crate::member_projection::StaticMemberProjectionOutcome,
        stack: &mut Vec<StaticValueRef>,
    ) -> Result<(), Stop> {
        use crate::member_projection::StaticMemberProjectionOutcome as ProjectionOutcome;
        match outcome {
            ProjectionOutcome::ReducedValue(value) => {
                self.validate_projected_value(value, request.result_domain)?;
                stack.push(value);
                Ok(())
            }
            ProjectionOutcome::ReducedKinded(ty) => {
                let StaticValueDomain::Kind(expected_kind) = request.result_domain else {
                    return Err(Stop::invalid(StaticEvalError::MemberProjection(
                        "projector returned a kinded result for a value-domain site".into(),
                    )));
                };
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if types.kind_of(ty) != expected_kind || !stack.is_empty() {
                    return Err(Stop::invalid(StaticEvalError::MemberProjection(
                        "reduced kinded result does not match the checked site".into(),
                    )));
                }
                if self.completed_kinded_result.replace(ty).is_some() || self.completed_residual_result.is_some() {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                }
                Ok(())
            }
            ProjectionOutcome::Stuck(projected) => {
                if projected.member != request.member || projected.arguments != request.arguments || projected.result_domain != request.result_domain {
                    return Err(Stop::invalid(StaticEvalError::MemberProjection(
                        "stuck projector result disagrees with the checked site".into(),
                    )));
                }
                let residual = self.intern_member_projection_residual(request)?;
                self.complete_residual_result(residual)
            }
            ProjectionOutcome::Invalid(reason) => Err(Stop::invalid(StaticEvalError::MemberProjection(reason))),
            ProjectionOutcome::Unknown(reason) => Err(Stop::Unknown(reason)),
            ProjectionOutcome::Blocked(reason) => Err(Stop::Blocked(reason)),
            ProjectionOutcome::Dynamic(obligation) => Err(Stop::Dynamic(obligation)),
            ProjectionOutcome::Cancelled => Err(Stop::Cancelled),
            ProjectionOutcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
            ProjectionOutcome::InternalFailure(message) => Err(Stop::invalid(StaticEvalError::MemberProjection(message))),
        }
    }

    fn validate_projected_value(&mut self, value: StaticValueRef, domain: StaticValueDomain) -> Result<(), Stop> {
        let (data, enums) = self.semantic_tables.ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let Some(types) = evaluator_type_store_mut(&mut self.canonical_types) else {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        };
        match domain {
            StaticValueDomain::Kind(expected) => {
                let actual = self.values.domain_of(value, types).map_err(Stop::from)?;
                if actual == StaticValueDomain::Kind(expected) {
                    Ok(())
                } else {
                    Err(Stop::invalid(StaticEvalError::MemberProjection(
                        "reduced value does not inhabit the checked kind domain".into(),
                    )))
                }
            }
            StaticValueDomain::ValueType(expected) => {
                let actual = self.values.static_value_type(value, types, data, enums).map_err(Stop::from)?;
                if actual == expected {
                    return Ok(());
                }
                let Some(hierarchy) = self.hierarchy else {
                    return Err(Stop::invalid(StaticEvalError::MemberProjection(
                        "reduced value type does not match the checked result domain".into(),
                    )));
                };
                let actual = crate::types::evidence::TypeKnowledge::established(actual, crate::types::evidence::EvidenceOrigin::ContextualDerivation);
                match crate::types::relation::check_knowledge_against_type_bounded(types, hierarchy, &actual, expected, self.budget, self.cancellation) {
                    RelationOutcome::Proven { .. } => Ok(()),
                    RelationOutcome::Refuted(_) => Err(Stop::invalid(StaticEvalError::MemberProjection(
                        "reduced value type does not satisfy the checked result domain".into(),
                    ))),
                    RelationOutcome::Blocked(reason) => Err(Stop::Blocked(reason)),
                    RelationOutcome::DynamicBoundary(obligation) => Err(Stop::Dynamic(obligation)),
                    RelationOutcome::Cancelled => Err(Stop::Cancelled),
                    RelationOutcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
                    RelationOutcome::InternalFailure(message) => Err(Stop::invalid(StaticEvalError::MemberProjection(message.into_boxed_str()))),
                }
            }
        }
    }

    fn specialize_active_kinded_term(&mut self, form: TypeId, source_range: SourceRange) -> Result<TypeId, Stop> {
        if self.callable_frame.is_some() {
            return Ok(form);
        }
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let expected_kind = types.kind_of(form);
        if let crate::types::store::TypeData::Parameter(parameter) = types.get(form) {
            if let Some(index) = self.body.kinded_parameter_index(*parameter) {
                let forwarded = *self
                    .kinded_arguments
                    .get(&index)
                    .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                if types.kind_of(forwarded) != expected_kind {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                }
                return Ok(forwarded);
            }
        }
        if !self.body.contains_kinded_parameter(types, form) {
            return Ok(form);
        }

        let mut substitution = TypeSubstitution::new();
        match &self.body {
            EvaluatorBody::Definition(definition) => {
                for (&index, &parameter) in definition.kinded_parameters.iter() {
                    if let Some(&argument) = self.kinded_arguments.get(&index) {
                        substitution.bind(parameter, argument);
                    }
                }
            }
            EvaluatorBody::CanonicalDefinition { definition, .. } => {
                for parameter in definition.signature.parameters.iter() {
                    if let (Some(id), Some(&argument)) = (parameter.type_parameter_id, self.kinded_arguments.get(&parameter.index)) {
                        substitution.bind(id, argument);
                    }
                }
            }
            EvaluatorBody::Constant(_) | EvaluatorBody::Expression(_) => {}
        }
        if self.cancellation.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        // TypeSubstitution recursively traverses and interns the checked
        // canonical form. Precharge work proportional to its checked source
        // span before entering it, and check cancellation on both sides of the
        // synchronous canonical substitution call.
        self.charge_variable_work(source_range.end.saturating_sub(source_range.start))?;
        let specialized = {
            let types = evaluator_type_store_mut(&mut self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
            substitution
                .try_apply(types, form)
                .map_err(|_| Stop::invalid(StaticEvalError::UnsupportedExpression))?
        };
        if self.cancellation.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if self.body.contains_kinded_parameter(types, specialized) || types.kind_of(specialized) != expected_kind {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(specialized)
    }

    fn validate_application_arguments(
        &self,
        signature: &crate::static_definition::StaticDefinitionSignature,
        arguments: &[StaticArgument],
    ) -> Result<(), Stop> {
        if arguments.len() != signature.parameters.len() {
            return Err(Stop::invalid(StaticEvalError::InvalidArgumentCount {
                expected: signature.parameters.len(),
                actual: arguments.len(),
            }));
        }
        for (parameter, argument) in signature.parameters.iter().zip(arguments) {
            match (parameter.domain, argument) {
                (crate::static_domain::StaticValueDomain::ValueType(_), StaticArgument::Value(value)) => {
                    self.validate_static_value_reference(*value)?;
                }
                (crate::static_domain::StaticValueDomain::Kind(expected), StaticArgument::Kinded(term)) => {
                    let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                    if types.kind_of(*term) != expected {
                        return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: parameter.index }));
                    }
                }
                (expected, StaticArgument::Residual(residual)) => {
                    if self.residual_result_domain(*residual)? != expected {
                        return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: parameter.index }));
                    }
                }
                _ => return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: parameter.index })),
            }
        }
        Ok(())
    }

    fn residualize_open_type_arguments(&mut self, arguments: &mut [StaticArgument]) -> Result<(), Stop> {
        for argument in arguments {
            let StaticArgument::Kinded(form) = *argument else {
                continue;
            };
            let Some(parameter) = self.direct_parameter_of(form) else {
                continue;
            };
            *argument = StaticArgument::Residual(self.intern_parameter_residual(parameter)?);
        }
        Ok(())
    }

    fn execute_operational_static_application(
        &mut self,
        application: OperationalApplicationSite<'a>,
        operational_arguments: &'a [OperationalNode],
        args: Vec<StaticArgument>,
        work: &mut Vec<Work<'a>>,
        stack: &mut Vec<StaticValueRef>,
    ) -> Result<(), Stop> {
        let definitions = self
            .definitions
            .ok_or_else(|| Stop::invalid(StaticEvalError::MissingStaticDefinition(application.target.clone())))?;
        let target = application.target;
        let product = definitions
            .get(target)
            .ok_or_else(|| Stop::invalid(StaticEvalError::MissingStaticDefinition(target.clone())))?;
        let canonical_parent = self.body.canonical_definition().is_some();
        let (target_program, target_body) = if canonical_parent {
            (
                Some(
                    product
                        .canonical_program
                        .as_deref()
                        .ok_or_else(|| Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(target.clone())))?,
                ),
                None,
            )
        } else if let Some(body) = product.checked_body.as_deref() {
            (None, Some(body))
        } else if let Some(program) = product.canonical_program.as_deref() {
            (Some(program), None)
        } else {
            return Err(Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(target.clone())));
        };
        let registered_application = self.canonical_application_for_current_body(application.ordinal)?;
        if registered_application != application
            || &product.definition.signature != application.signature
            || args.len() != application.arguments.len()
            || operational_arguments.len() != application.arguments.len()
        {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        for (index, ((expected, argument), operational_argument)) in application.arguments.iter().zip(&args).zip(operational_arguments).enumerate() {
            let parameter_index = match expected {
                crate::static_definition::CanonicalStaticApplicationArgument::KindedTerm { parameter_index, .. }
                | crate::static_definition::CanonicalStaticApplicationArgument::KindedExpression { parameter_index, .. }
                | crate::static_definition::CanonicalStaticApplicationArgument::Value { parameter_index } => *parameter_index,
            };
            let category_matches = match expected {
                crate::static_definition::CanonicalStaticApplicationArgument::KindedTerm { .. }
                | crate::static_definition::CanonicalStaticApplicationArgument::KindedExpression { .. } => {
                    matches!(argument, StaticArgument::Kinded(_) | StaticArgument::Residual(_))
                }
                crate::static_definition::CanonicalStaticApplicationArgument::Value { .. } => {
                    matches!(argument, StaticArgument::Value(_) | StaticArgument::Residual(_))
                }
            };
            let operational_matches = match (expected, operational_argument) {
                (crate::static_definition::CanonicalStaticApplicationArgument::KindedTerm { term, .. }, OperationalNode::TypeForm(op_term)) => {
                    *term == *op_term
                }
                (
                    crate::static_definition::CanonicalStaticApplicationArgument::KindedExpression { application_ordinal, .. },
                    OperationalNode::StaticApplication {
                        application_ordinal: operational_ordinal,
                        ..
                    },
                ) => application_ordinal == operational_ordinal,
                (crate::static_definition::CanonicalStaticApplicationArgument::Value { .. }, _) => true,
                _ => false,
            };
            if parameter_index as usize != index || !category_matches || !operational_matches {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
        }
        let mut args = args;
        for argument in &mut args {
            if let StaticArgument::Kinded(term) = argument {
                *term = self.specialize_active_kinded_term(*term, application.source_range)?;
            }
        }
        self.residualize_open_type_arguments(&mut args)?;
        self.validate_application_arguments(&product.definition.signature, &args)?;
        match (target_program, target_body) {
            (Some(program), _) if canonical_definition_layout_error(&product.definition, program, &args).is_some() => {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            (None, Some(body)) if body.result != product.definition.signature.result_domain => {
                return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
            }
            (Some(_), _) | (None, Some(_)) => {}
            (None, None) => return Err(Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(target.clone()))),
        }
        let environment = self.capture_residual_environment()?;
        let trusted_context = self.capture_trusted_branch_context();
        let application_env = environment
            .application_identity_projection()
            .with_trusted_branch_context(trusted_context.clone());
        let key = StaticApplicationKey::new(target.clone(), args.iter().copied(), application_env);
        let memo_key = StaticApplicationMemoKey::new(&key, target_program.is_some());
        if let Some(&cycle_start) = self.active_application_index.get(&key) {
            return Err(Stop::Recursive(self.make_cycle(&key, None, cycle_start)));
        }
        if let Some(memoized) = self.application_memo.get(&memo_key).cloned() {
            if self.static_budget.can_charge_cost(memoized.cost).is_ok() {
                self.memo_hits = self.memo_hits.saturating_add(1);
                self.replay_memo_cost(memoized.cost)?;
                match memoized.result {
                    StaticMemoResult::Reduced(StaticEvalTerm::Value(value)) => stack.push(value),
                    StaticMemoResult::Reduced(StaticEvalTerm::Kinded(ty)) => {
                        if self.completed_kinded_result.replace(ty).is_some() {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                    }
                    StaticMemoResult::Reduced(StaticEvalTerm::Residual(residual)) | StaticMemoResult::Symbolic(residual) => {
                        self.complete_residual_result(residual)?;
                    }
                }
                return Ok(());
            }
        }
        self.begin_memo_scope()?;
        if args.iter().any(|argument| matches!(argument, StaticArgument::Residual(_))) {
            let residual_arguments = args
                .iter()
                .map(|argument| match argument {
                    StaticArgument::Kinded(term) => StaticEvalTerm::Kinded(*term),
                    StaticArgument::Value(value) => StaticEvalTerm::Value(*value),
                    StaticArgument::Residual(residual) => StaticEvalTerm::Residual(*residual),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let residual = {
                let budget = &mut self.static_budget;
                let store = if let Some(ref mut residuals) = self.residuals {
                    residuals
                } else {
                    self.owned_residuals.get_or_insert_with(StaticResidualStore::new)
                };
                store
                    .intern_with_trusted_context(
                        StaticResidualData::Apply {
                            application: StaticResidualApplication {
                                definition: target.clone(),
                                arguments: residual_arguments,
                                environment: environment.clone(),
                            },
                            result_domain: product.definition.signature.result_domain,
                        },
                        trusted_context,
                        budget,
                    )
                    .map_err(Stop::from)?
            };
            let cost = self.finish_memo_scope()?;
            if let Some(cost) = cost {
                self.application_memo.insert(
                    memo_key,
                    StaticMemoEntry {
                        result: StaticMemoResult::Symbolic(residual),
                        cost,
                    },
                );
            }
            self.complete_residual_result(residual)?;
            return Ok(());
        }
        let stack_base = stack.len();
        self.save_current_frame();
        let nested_work = match (target_program, target_body) {
            (Some(program), _) => {
                if let Err(error) = self.load_canonical_frame(&product.definition, program, &args) {
                    self.restore_frame()?;
                    return Err(error);
                }
                Work::EvaluateOperational(&program.root)
            }
            (None, Some(body)) => {
                let root_work = match EvaluatorBody::Definition(body).root_work() {
                    EvaluatorRootWork::Expression(expression) => Work::Evaluate(expression),
                    EvaluatorRootWork::Block(block) => Work::EvaluateBlock(block),
                    EvaluatorRootWork::TypeForm(annotation) => Work::EvaluateTypeForm(annotation),
                    EvaluatorRootWork::Operational(program) => Work::EvaluateOperational(&program.root),
                };
                if let Err(error) = self.load_frame(body, &args) {
                    self.restore_frame()?;
                    return Err(error);
                }
                root_work
            }
            (None, None) => {
                self.restore_frame()?;
                return Err(Stop::invalid(StaticEvalError::MissingCanonicalStaticProgram(target.clone())));
            }
        };
        let active_index = self.active_applications.len();
        self.active_application_index.insert(key.clone(), active_index);
        self.active_applications.push(key.clone());
        self.active_application_ranges.push(None);
        self.current_application_key = Some(key.clone());
        self.inherited_specialization_environment = key.environment.to_specialization_key();
        self.push_trace(StaticEvalTraceFrame::Definition(target.clone()))?;
        work.push(Work::FinishStaticApplication(None, memo_key, stack_base));
        work.push(nested_work);
        Ok(())
    }

    fn expression_id(&self, range: SourceRange) -> Result<ExpressionId, Stop> {
        match self.expression_sites.get(&(range.start, range.end)).map(Vec::as_slice) {
            Some([id]) => Ok(*id),
            Some(_) => Err(Stop::invalid(StaticEvalError::AmbiguousExpressionSite {
                start: range.start,
                end: range.end,
            })),
            None => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn find_expression_analysis(&self, expression: ExpressionId) -> Option<&'a crate::checker::analysis::ExpressionAnalysis> {
        if let Some(products_map) = self.body.static_iteration_products() {
            let mut path = &self.current_iteration_path[..];
            while !path.is_empty() {
                if let Some(products) = products_map.get(path) {
                    if let Some(analysis) = products.expressions.get(&expression) {
                        return Some(analysis);
                    }
                }
                path = &path[..path.len() - 1];
            }
        }
        self.body.expressions().get(&expression)
    }

    fn find_type_test(&self, expression: ExpressionId) -> Option<&'a crate::checker::type_test::TypeTestAnalysis> {
        if let Some(products_map) = self.body.static_iteration_products() {
            let mut path = &self.current_iteration_path[..];
            while !path.is_empty() {
                if let Some(products) = products_map.get(path) {
                    if products.expressions.contains_key(&expression) {
                        // A checked iteration lane without a membership product
                        // must not borrow authority from a different iteration.
                        return products.type_tests.get(&expression);
                    }
                    if let Some(test) = products.type_tests.get(&expression) {
                        return Some(test);
                    }
                }
                path = &path[..path.len() - 1];
            }
        }
        match self.body {
            EvaluatorBody::Definition(body) => body.type_tests.get(&expression),
            EvaluatorBody::Constant(body) => body.type_tests.get(&expression),
            EvaluatorBody::Expression(body) => body.type_tests.get(&expression),
            EvaluatorBody::CanonicalDefinition { .. } => None,
        }
    }

    fn find_proof_predicate(&self, expression: ExpressionId) -> Option<&'a crate::checker::proof_predicate::ProofPredicateResolution> {
        if let Some(products_map) = self.body.static_iteration_products() {
            let mut path = &self.current_iteration_path[..];
            while !path.is_empty() {
                if let Some(products) = products_map.get(path) {
                    if let Some(predicate) = products.proof_predicates.get(&expression) {
                        return Some(predicate);
                    }
                }
                path = &path[..path.len() - 1];
            }
        }
        self.body.proof_predicates().get(&expression)
    }

    /// A checked static constant read is not a lexical binding lookup.
    /// Preserve the dependency's invalid outcome rather than disguising it
    /// as an unbound local; never use a last-known-good value for execution.
    fn read_static_constant_value(&self, symbol: &telos_modules::linker::SymbolId) -> Result<StaticValueRef, Stop> {
        let constant = self
            .constants
            .and_then(|constants| constants.get_by_symbol(symbol))
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if let StaticEvalOutcome::Reduced(value) = &constant.outcome
            && constant.value == Some(*value)
        {
            return Ok(*value);
        }
        match &constant.outcome {
            StaticEvalOutcome::Invalid(error) => Err(Stop::invalid(error.clone())),
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn read_binding_value(&self, id: ExpressionId) -> Result<StaticEvalTerm, Stop> {
        let binding = self
            .find_expression_analysis(id)
            .and_then(|entry| entry.binding_read)
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        if let Some(value) = self.parameter_values.get(&binding) {
            return Ok(StaticEvalTerm::Value(*value));
        }
        if let Some(residual) = self.residual_values.get(&binding) {
            return Ok(StaticEvalTerm::Residual(*residual));
        }
        if let Some(symbol) = self.body.static_constant_bindings().get(&binding) {
            return self.read_static_constant_value(symbol).map(StaticEvalTerm::Value);
        }
        if let Some(slot) = self.body.local_slots().get(&binding) {
            return self
                .locals
                .get(*slot as usize)
                .copied()
                .flatten()
                .map(StaticEvalTerm::Value)
                .ok_or_else(|| Stop::invalid(StaticEvalError::UninitializedBinding(binding)));
        }
        Err(Stop::invalid(StaticEvalError::UnboundBinding(binding)))
    }

    fn save_current_frame(&mut self) {
        let definition = match self.body {
            EvaluatorBody::Definition(d) => Some(d.owner.0.clone()),
            EvaluatorBody::CanonicalDefinition { definition, .. } => Some(definition.id.clone()),
            EvaluatorBody::Constant(_) | EvaluatorBody::Expression(_) => None,
        };
        self.saved_frames.push(SavedFrame {
            body: self.body,
            locals: std::mem::take(&mut self.locals),
            canonical_arguments: std::mem::take(&mut self.canonical_arguments),
            parameter_values: std::mem::take(&mut self.parameter_values),
            residual_values: std::mem::take(&mut self.residual_values),
            kinded_arguments: std::mem::take(&mut self.kinded_arguments),
            residual_kinded_arguments: std::mem::take(&mut self.residual_kinded_arguments),
            expression_sites: std::mem::take(&mut self.expression_sites),
            definition,
            active_branch_proofs: std::mem::take(&mut self.active_branch_proofs),
            latest_predicate_proof: self.latest_predicate_proof.take(),
            predicate_observations: std::mem::take(&mut self.predicate_observations),
            condition_proof_scopes: std::mem::take(&mut self.condition_proof_scopes),
            application_key: self.current_application_key.clone(),
            inherited_specialization_environment: self.inherited_specialization_environment.clone(),
            inherited_trusted_branch_context: self.inherited_trusted_branch_context.clone(),
            callable_frame: self.callable_frame.take(),
            current_iteration_path: std::mem::take(&mut self.current_iteration_path),
            source_eval_lane: self.source_eval_lane,
        });
    }

    fn load_frame(&mut self, body: &'a CheckedStaticBody, arguments: &[StaticArgument]) -> Result<(), Stop> {
        if EvaluatorBody::Definition(body).has_failed_proof_publication() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let parameter_count = body
            .parameter_bindings
            .keys()
            .chain(body.kinded_parameters.keys())
            .max()
            .map_or(0, |index| *index as usize + 1);
        if arguments.len() != parameter_count {
            return Err(Stop::invalid(StaticEvalError::InvalidArgumentCount {
                expected: parameter_count,
                actual: arguments.len(),
            }));
        }
        let mut parameter_values = BTreeMap::new();
        let mut residual_values = BTreeMap::new();
        let mut kinded_arguments = BTreeMap::new();
        let mut residual_kinded_arguments = BTreeMap::new();
        for (index, binding) in body.parameter_bindings.iter() {
            match arguments.get(*index as usize) {
                Some(StaticArgument::Value(value)) => {
                    parameter_values.insert(*binding, *value);
                }
                Some(StaticArgument::Residual(residual)) => {
                    residual_values.insert(*binding, *residual);
                }
                _ => return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: *index })),
            }
        }
        for index in body.kinded_parameters.keys() {
            match arguments.get(*index as usize) {
                Some(StaticArgument::Kinded(ty)) => {
                    kinded_arguments.insert(*index, *ty);
                }
                Some(StaticArgument::Residual(residual)) => {
                    residual_kinded_arguments.insert(*index, *residual);
                }
                _ => return Err(Stop::invalid(StaticEvalError::InvalidArgumentKind { index: *index })),
            }
        }
        let mut expression_sites: BTreeMap<(usize, usize), Vec<ExpressionId>> = BTreeMap::new();
        for (id, expression) in body.expressions.iter() {
            expression_sites.entry((expression.range.start, expression.range.end)).or_default().push(*id);
        }
        for scoped in body.static_iteration_products.values() {
            for (id, expression) in scoped.expressions.iter() {
                let entry = expression_sites.entry((expression.range.start, expression.range.end)).or_default();
                if !entry.contains(id) {
                    entry.push(*id);
                }
            }
        }
        self.body = EvaluatorBody::Definition(body);
        self.callable_frame = None;
        self.locals = vec![None; body.local_slots.len()];
        self.canonical_arguments = arguments.to_vec();
        self.parameter_values = parameter_values;
        self.residual_values = residual_values;
        self.kinded_arguments = kinded_arguments;
        self.residual_kinded_arguments = residual_kinded_arguments;
        self.expression_sites = expression_sites;
        self.active_branch_proofs = Vec::new();
        self.current_iteration_path = Vec::new();
        self.source_eval_lane = if self.body.is_value_result() {
            SourceEvalLane::Value
        } else {
            SourceEvalLane::Kinded
        };
        Ok(())
    }

    fn load_canonical_frame(
        &mut self,
        definition: &'a crate::static_definition::StaticDefinition,
        program: &'a crate::static_definition::CanonicalStaticProgram,
        arguments: &[StaticArgument],
    ) -> Result<(), Stop> {
        if let Some(error) = canonical_definition_layout_error(definition, program, arguments) {
            return Err(Stop::invalid(error));
        }
        let locals = allocate_canonical_locals(program).map_err(Stop::invalid)?;
        let mut kinded_arguments = BTreeMap::new();
        let mut residual_kinded_arguments = BTreeMap::new();
        for (parameter, argument) in definition.signature.parameters.iter().zip(arguments) {
            if parameter.type_parameter_id.is_some() {
                match argument {
                    StaticArgument::Kinded(ty) => {
                        kinded_arguments.insert(parameter.index, *ty);
                    }
                    StaticArgument::Residual(residual) => {
                        residual_kinded_arguments.insert(parameter.index, *residual);
                    }
                    StaticArgument::Value(_) => {}
                }
            }
        }
        self.body = EvaluatorBody::CanonicalDefinition { definition, program };
        self.callable_frame = None;
        self.locals = locals;
        self.canonical_arguments = arguments.to_vec();
        self.parameter_values.clear();
        self.residual_values.clear();
        self.kinded_arguments = kinded_arguments;
        self.residual_kinded_arguments = residual_kinded_arguments;
        self.argument_error = None;
        self.expression_sites.clear();
        self.active_branch_proofs.clear();
        self.current_iteration_path = Vec::new();
        self.source_eval_lane = if definition.signature.result_domain.is_kind() {
            SourceEvalLane::Kinded
        } else {
            SourceEvalLane::Value
        };
        Ok(())
    }

    fn restore_frame(&mut self) -> Result<(), Stop> {
        let frame = self.saved_frames.pop().ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        self.body = frame.body;
        self.locals = frame.locals;
        self.canonical_arguments = frame.canonical_arguments;
        self.parameter_values = frame.parameter_values;
        self.residual_values = frame.residual_values;
        self.kinded_arguments = frame.kinded_arguments;
        self.residual_kinded_arguments = frame.residual_kinded_arguments;
        self.expression_sites = frame.expression_sites;
        self.active_branch_proofs = frame.active_branch_proofs;
        self.latest_predicate_proof = frame.latest_predicate_proof;
        self.predicate_observations = frame.predicate_observations;
        self.condition_proof_scopes = frame.condition_proof_scopes;
        self.current_application_key = frame.application_key;
        self.inherited_specialization_environment = frame.inherited_specialization_environment;
        self.inherited_trusted_branch_context = frame.inherited_trusted_branch_context;
        self.callable_frame = frame.callable_frame;
        self.current_iteration_path = frame.current_iteration_path;
        self.source_eval_lane = frame.source_eval_lane;
        if let Some(def) = frame.definition {
            if let EvaluatorBody::Definition(current_def) = self.body {
                debug_assert_eq!(current_def.owner.0, def);
            }
        }
        Ok(())
    }

    fn local_binding(&self, binding: &telos_ast::ast::LetBinding) -> Result<BindingId, Stop> {
        self.local_binding_for_pattern(&binding.pattern)
    }

    /// Resolves the single local binding a `let` pattern declares. Both the
    /// statement and expression forms of `let` resolve through this path.
    fn bind_anonymous_let_pattern(&mut self, pattern: &Pattern, value: StaticValueRef) -> Result<(), Stop> {
        match pattern {
            Pattern::Wildcard { .. } => Ok(()),
            Pattern::Name { .. } => {
                let binding = self.local_binding_for_pattern(pattern)?;
                let slot = self.local_slot(binding)?;
                self.locals[slot] = Some(value);
                Ok(())
            }
            Pattern::Tuple {
                positionals,
                positional_rest: None,
                labeled,
                labeled_rest: None,
                complete_rest: None,
                ..
            } => match self.values.get(value).map_err(|e| Stop::invalid(StaticEvalError::ValueStore(e.to_string())))? {
                StaticValueData::Unit if positionals.is_empty() && labeled.is_empty() => Ok(()),
                StaticValueData::Tuple(tuple_id) => {
                    let tuple_id = *tuple_id;
                    let pos_vals = self
                        .values
                        .tuple_positionals(tuple_id)
                        .map_err(|e| Stop::invalid(StaticEvalError::ValueStore(e.to_string())))?;
                    let lab_vals = self
                        .values
                        .tuple_labeled(tuple_id)
                        .map_err(|e| Stop::invalid(StaticEvalError::ValueStore(e.to_string())))?;
                    if pos_vals.len() != positionals.len() || lab_vals.len() != labeled.len() {
                        return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                    }
                    for (sub_pat, sub_val) in positionals.iter().zip(pos_vals) {
                        self.bind_anonymous_let_pattern(sub_pat, sub_val)?;
                    }
                    for (entry, (sym_id, sub_val)) in labeled.iter().zip(lab_vals) {
                        if self.values.get_symbol(sym_id) != Some(entry.label.as_str()) {
                            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                        }
                        self.bind_anonymous_let_pattern(&entry.pattern, sub_val)?;
                    }
                    Ok(())
                }
                _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
            },
            _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }

    fn local_binding_for_pattern(&self, pattern: &Pattern) -> Result<BindingId, Stop> {
        let Pattern::Name { name, range } = pattern else {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        };
        let mut candidates = self
            .body
            .bindings()
            .iter()
            .filter(|(_, state)| state.name == *name && state.range == *range && self.body.local_slots().contains_key(&state.binding))
            .map(|(id, _)| *id);
        let Some(binding) = candidates.next() else {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        };
        if candidates.next().is_some() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(binding)
    }

    fn local_slot(&self, binding: BindingId) -> Result<usize, Stop> {
        let Some(slot) = self.body.local_slots().get(&binding).copied() else {
            return Err(Stop::invalid(StaticEvalError::UnboundBinding(binding)));
        };
        let slot = slot as usize;
        if slot >= self.locals.len() {
            return Err(Stop::invalid(StaticEvalError::UnboundBinding(binding)));
        }
        Ok(slot)
    }

    fn charge_variable_work(&mut self, work_units: usize) -> Result<(), Stop> {
        charge_variable_work(&mut self.static_budget, self.cancellation, work_units)
    }

    fn begin_memo_scope(&mut self) -> Result<(), Stop> {
        self.memo_query_markers.push(self.budget.activity_marker());
        self.memo_allocation_markers.push(self.allocation_state.as_ref().map(|state| state.marker()));
        self.static_budget.begin_cost_scope();
        if let Err(report) = self.static_budget.enter_call() {
            self.static_budget.finish_cost_scope();
            self.memo_query_markers.pop();
            self.memo_allocation_markers.pop();
            return Err(Stop::Budget(report));
        }
        Ok(())
    }

    fn replay_memo_cost(&mut self, cost: StaticEvalCost) -> Result<(), Stop> {
        self.static_budget.charge_cost(cost).map_err(Stop::Budget)?;
        self.memo_replayed_fuel = self.memo_replayed_fuel.saturating_add(cost.fuel);
        Ok(())
    }

    fn finish_memo_scope(&mut self) -> Result<Option<StaticEvalCost>, Stop> {
        if !self.static_budget.leave_call() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        let cost = self
            .static_budget
            .finish_cost_scope()
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let before = self
            .memo_query_markers
            .pop()
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let allocation_before = self
            .memo_allocation_markers
            .pop()
            .ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let allocation_after = self.allocation_state.as_ref().map(|state| state.marker());
        // Memo replay cannot reuse the result of a generative acquisition.
        // Query costs also have independent policies, including SCC rounds.
        Ok(match (before, self.budget.activity_marker()) {
            (Some(before), Some(after)) if before == after && allocation_before == allocation_after => Some(cost),
            _ => None,
        })
    }

    fn charge_value_size(&mut self, size: Result<u64, crate::static_eval::value_cost::StaticValueCostError>) -> Result<(), Stop> {
        use crate::static_eval::value_cost::StaticValueCostError;
        let bytes = size.map_err(|error| match error {
            StaticValueCostError::Cancelled => Stop::Cancelled,
            StaticValueCostError::Store(error) => Stop::from(error),
            StaticValueCostError::Overflow => Stop::Budget(crate::types::outcome::BudgetReport::new(
                crate::types::outcome::BudgetKind::StaticSemanticBytes,
                self.static_budget.limits().max_semantic_bytes,
                u64::MAX,
            )),
        })?;
        self.static_budget.charge_semantic_bytes(bytes).map_err(Stop::Budget)
    }

    fn charge_literal_value(&mut self, value: StaticValueRef) -> Result<(), Stop> {
        use crate::static_eval::value_cost::{StaticValueCostError, semantic_shallow_bytes, semantic_shallow_scan_fuel};
        let memory_limit = self.static_budget.limits().max_semantic_bytes;
        let map_error = |error| match error {
            StaticValueCostError::Cancelled => Stop::Cancelled,
            StaticValueCostError::Store(error) => Stop::from(error),
            StaticValueCostError::Overflow => Stop::Budget(crate::types::outcome::BudgetReport::new(
                crate::types::outcome::BudgetKind::StaticSemanticBytes,
                memory_limit,
                u64::MAX,
            )),
        };
        let scan = semantic_shallow_scan_fuel(self.values, value).map_err(map_error)?;
        self.static_budget.charge_fuel(scan).map_err(Stop::Budget)?;
        let bytes = semantic_shallow_bytes(self.values, value, self.cancellation).map_err(map_error)?;
        self.static_budget.charge_semantic_bytes(bytes).map_err(Stop::Budget)
    }

    fn charge_binary_operation(&mut self, op: StaticBinaryOp, left: StaticValueRef, right: StaticValueRef) -> Result<(), Stop> {
        let left_data = self.values.get(left).map_err(Stop::from)?;
        let right_data = self.values.get(right).map_err(Stop::from)?;
        let cost = match (left_data, right_data) {
            (StaticValueData::Int(left), StaticValueData::Int(right)) => {
                let a = integer_bits(left) as u64;
                let b = integer_bits(right) as u64;
                let limbs_a = a.div_ceil(64).max(1);
                let limbs_b = b.div_ceil(64).max(1);
                let mut result_bits = a.max(b).saturating_add(1);
                let fuel = match op {
                    StaticBinaryOp::Mul | StaticBinaryOp::Div | StaticBinaryOp::Mod => {
                        result_bits = a.saturating_add(b).saturating_add(1);
                        limbs_a.saturating_mul(limbs_b)
                    }
                    StaticBinaryOp::Shl => {
                        if let Some(shift) = right.try_to_i64().filter(|shift| *shift >= 0) {
                            result_bits = a.saturating_add(shift as u64);
                        }
                        result_bits.div_ceil(64)
                    }
                    StaticBinaryOp::Shr => limbs_a,
                    _ => limbs_a.saturating_add(limbs_b),
                };
                let produces_integer = !matches!(
                    op,
                    StaticBinaryOp::Eq
                        | StaticBinaryOp::Same
                        | StaticBinaryOp::NotEq
                        | StaticBinaryOp::Less
                        | StaticBinaryOp::LessEq
                        | StaticBinaryOp::Greater
                        | StaticBinaryOp::GreaterEq
                        | StaticBinaryOp::And
                        | StaticBinaryOp::Or
                );
                let payload_bytes = if produces_integer && result_bits > 64 {
                    result_bits.div_ceil(64).saturating_mul(8).saturating_add(1)
                } else {
                    0
                };
                StaticEvalCost {
                    fuel: fuel.saturating_add(1),
                    semantic_bytes: crate::static_eval::value_cost::NODE_BYTES.saturating_add(payload_bytes),
                    ..Default::default()
                }
            }
            (StaticValueData::Float(_), StaticValueData::Float(_)) => StaticEvalCost {
                fuel: 1,
                semantic_bytes: crate::static_eval::value_cost::NODE_BYTES,
                ..Default::default()
            },
            (StaticValueData::Bool(_), StaticValueData::Bool(_)) => StaticEvalCost {
                fuel: 1,
                semantic_bytes: crate::static_eval::value_cost::NODE_BYTES,
                ..Default::default()
            },
            _ => StaticEvalCost {
                fuel: 1,
                semantic_bytes: crate::static_eval::value_cost::NODE_BYTES,
                ..Default::default()
            },
        };
        self.static_budget.charge_cost(cost).map_err(Stop::Budget)
    }

    fn push_trace(&mut self, frame: StaticEvalTraceFrame) -> Result<(), Stop> {
        if self.cancellation.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        self.trace.push(frame);
        Ok(())
    }

    fn for_index_binding(&self, index: &ForIndexBinding) -> Result<BindingId, Stop> {
        let mut candidates = self
            .body
            .bindings()
            .iter()
            .filter(|(_, state)| state.name == index.name && state.range == index.range && self.body.local_slots().contains_key(&state.binding))
            .map(|(id, _)| *id);
        let Some(binding) = candidates.next() else {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        };
        if candidates.next().is_some() {
            return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
        }
        Ok(binding)
    }

    fn resolve_type_term(&self, ty: TypeId, types: &crate::types::store::TypeStore) -> TypeId {
        self.resolve_type_term_bounded(ty, types, 0)
    }

    fn is_open_type_term(&self, ty: TypeId, types: &crate::types::store::TypeStore) -> bool {
        matches!(types.get(ty), crate::types::store::TypeData::Parameter(_)) || self.body.contains_kinded_parameter(types, ty)
    }

    /// Selects only witnesses established by the evaluated leaves of a source
    /// condition. Opaque Boolean expressions and structural classifiers do
    /// not grant conformance evidence.
    fn source_condition_proofs(
        &self,
        expression: &Expr,
        truth: bool,
        observations: &BTreeMap<GenericConformanceKey, GenericConformanceEvidence>,
    ) -> BTreeMap<GenericConformanceKey, GenericConformanceEvidence> {
        match expression {
            Expr::Unary(unary) if matches!(unary.op, telos_ast::ast::UnaryOp::Not) => self.source_condition_proofs(&unary.expr, !truth, observations),
            Expr::Binary(binary) if matches!(binary.op, BinaryOp::And) && truth => {
                let mut proofs = self.source_condition_proofs(&binary.left, true, observations);
                proofs.extend(self.source_condition_proofs(&binary.right, true, observations));
                proofs
            }
            Expr::Binary(_) => BTreeMap::new(),
            Expr::TypeForm(_) if truth => {
                let mut predicates = self.body.proof_predicates().values().filter(|predicate| predicate.range == expression.range());
                let Some(predicate) = predicates.next() else { return BTreeMap::new() };
                if predicates.next().is_some() {
                    return BTreeMap::new();
                }
                let ProofPredicateGoal::Conforms { key } = &predicate.goal else {
                    return BTreeMap::new();
                };
                self.observed_nominal_conformance(key, observations).into_iter().collect()
            }
            _ => BTreeMap::new(),
        }
    }

    fn operational_condition_proofs(
        &self,
        expression: &OperationalNode,
        truth: bool,
        observations: &BTreeMap<GenericConformanceKey, GenericConformanceEvidence>,
    ) -> BTreeMap<GenericConformanceKey, GenericConformanceEvidence> {
        match expression {
            OperationalNode::Unary {
                op: StaticUnaryOp::Not,
                operand,
            } => self.operational_condition_proofs(operand, !truth, observations),
            OperationalNode::Binary {
                op: StaticBinaryOp::And,
                left,
                right,
            } if truth => {
                let mut proofs = self.operational_condition_proofs(left, true, observations);
                proofs.extend(self.operational_condition_proofs(right, true, observations));
                proofs
            }
            OperationalNode::ProofPredicate {
                goal: ProofPredicateGoal::Conforms { key },
                ..
            } if truth => self.observed_nominal_conformance(key, observations).into_iter().collect(),
            _ => BTreeMap::new(),
        }
    }

    fn observed_nominal_conformance(
        &self,
        key: &GenericConformanceKey,
        observations: &BTreeMap<GenericConformanceKey, GenericConformanceEvidence>,
    ) -> Option<(GenericConformanceKey, GenericConformanceEvidence)> {
        let types = evaluator_type_store_ref(&self.canonical_types)?;
        let (_, _, surfaces, _) = self.conformance?;
        let structural = crate::core_surface::identity::StructuralUniverseIds::new();
        let declaration = &key.trait_ref.declaration;
        if declaration == &structural.product
            || declaration == &structural.ordered_product
            || declaration == &structural.unordered_product
            || declaration == &structural.sum
            || !surfaces.contains(declaration)
        {
            return None;
        }
        let TypeTerm::Canonical(subject) = &key.subject else { return None };
        let subject = self.resolve_type_term(*subject, types);
        let arguments = key.trait_ref.arguments.iter().map(|ty| self.resolve_type_term(*ty, types)).collect::<Vec<_>>();
        let resolved = GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(declaration.clone(), arguments));
        let proof = observations.get(&resolved)?;
        match proof {
            GenericConformanceEvidence::Exact(_) | GenericConformanceEvidence::Derived(_) => Some((resolved, proof.clone())),
            GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => None,
        }
    }

    fn active_generic_evidence(&self, types: &mut crate::types::store::TypeStore) -> crate::generic_evidence::GenericEvidenceEnvironment {
        let mut constraints = BTreeSet::new();
        let active_bindings = self
            .callable_frame
            .as_ref()
            .map(|frame| frame.environment.type_bindings())
            .unwrap_or_else(|| self.inherited_specialization_environment.type_bindings());
        for (parameter, ty) in active_bindings {
            if types.type_parameter(*parameter).kind == KindId::TYPE {
                let parameter_type = types.parameter_form(*parameter);
                constraints.insert(GenericConstraint::Equivalent {
                    left: TypeTerm::from(parameter_type),
                    right: TypeTerm::from(*ty),
                });
            }
        }
        for (parameter, ty) in self.inherited_trusted_branch_context.type_bindings() {
            if types.type_parameter(*parameter).kind == KindId::TYPE {
                let parameter_type = types.parameter_form(*parameter);
                constraints.insert(GenericConstraint::Equivalent {
                    left: TypeTerm::from(parameter_type),
                    right: TypeTerm::from(*ty),
                });
            }
        }
        for proof in &self.active_branch_proofs {
            for (parameter, ty) in &proof.bindings {
                if types.type_parameter(*parameter).kind == KindId::TYPE {
                    let parameter_type = types.parameter_form(*parameter);
                    constraints.insert(GenericConstraint::Equivalent {
                        left: TypeTerm::from(parameter_type),
                        right: TypeTerm::from(*ty),
                    });
                }
            }
            for equality in proof.equalities.iter() {
                match equality {
                    crate::types::constraint::TypeConstraint::Equal(left, right) => {
                        constraints.insert(GenericConstraint::Equivalent {
                            left: TypeTerm::from(*left),
                            right: TypeTerm::from(*right),
                        });
                    }
                    crate::types::constraint::TypeConstraint::Subtype(lower, upper) => {
                        constraints.insert(GenericConstraint::Subtype {
                            lower: TypeTerm::from(*lower),
                            upper: TypeTerm::from(*upper),
                        });
                    }
                    crate::types::constraint::TypeConstraint::HasMember(_, _) => {}
                }
            }
        }
        for fact in self.inherited_trusted_branch_context.constraints() {
            match fact {
                CanonicalStaticProofFact::Equal(left, right) => {
                    constraints.insert(GenericConstraint::Equivalent {
                        left: TypeTerm::from(*left),
                        right: TypeTerm::from(*right),
                    });
                }
                CanonicalStaticProofFact::Subtype { lower, upper } => {
                    constraints.insert(GenericConstraint::Subtype {
                        lower: TypeTerm::from(*lower),
                        upper: TypeTerm::from(*upper),
                    });
                }
                CanonicalStaticProofFact::Conforms { .. } => {}
            }
        }
        crate::generic_evidence::GenericEvidenceEnvironment::new(
            constraints.into_iter().collect::<Vec<_>>().into_boxed_slice(),
            BTreeMap::new(),
            crate::generic_evidence::GenericEvidenceLayout::empty(),
        )
    }

    fn resolve_type_term_bounded(&self, ty: TypeId, types: &crate::types::store::TypeStore, depth: usize) -> TypeId {
        if depth > 16 || ty.index() >= types.len() {
            return ty;
        }

        if let crate::types::store::TypeData::Parameter(param) = types.get(ty) {
            if let Some(frame) = self.callable_frame.as_ref() {
                for (bound_param, resolved) in frame.environment.type_bindings() {
                    if bound_param == param {
                        return self.resolve_type_term_bounded(*resolved, types, depth + 1);
                    }
                }
            } else {
                if let Some(idx) = self.body.kinded_parameter_index(*param) {
                    if let Some(&arg_ty) = self.kinded_arguments.get(&idx) {
                        return self.resolve_type_term_bounded(arg_ty, types, depth + 1);
                    }
                }
                for proof in self.active_branch_proofs.iter().rev() {
                    if let Some(&resolved) = proof.bindings.get(param) {
                        return self.resolve_type_term_bounded(resolved, types, depth + 1);
                    }
                }
                for (inherited_param, resolved) in self.inherited_trusted_branch_context.type_bindings() {
                    if inherited_param == param {
                        return self.resolve_type_term_bounded(*resolved, types, depth + 1);
                    }
                }
                for (inherited_param, resolved) in self.inherited_specialization_environment.type_bindings() {
                    if inherited_param == param {
                        return self.resolve_type_term_bounded(*resolved, types, depth + 1);
                    }
                }
            }
        }

        for proof in self.active_branch_proofs.iter().rev() {
            for eq in proof.equalities.iter() {
                if let crate::types::constraint::TypeConstraint::Equal(lhs, rhs) = eq {
                    if *lhs == ty {
                        return self.resolve_type_term_bounded(*rhs, types, depth + 1);
                    }
                    if *rhs == ty {
                        return self.resolve_type_term_bounded(*lhs, types, depth + 1);
                    }
                }
            }
        }

        for fact in self.inherited_trusted_branch_context.constraints() {
            if let CanonicalStaticProofFact::Equal(lhs, rhs) = fact {
                if *lhs == ty {
                    return self.resolve_type_term_bounded(*rhs, types, depth + 1);
                }
                if *rhs == ty {
                    return self.resolve_type_term_bounded(*lhs, types, depth + 1);
                }
            }
        }

        ty
    }

    fn evaluate_proof_predicate(&mut self, goal: &ProofPredicateGoal, res_type: TypeId) -> Result<bool, Stop> {
        self.latest_predicate_proof = None;
        let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
        let goal_for_res = goal.clone();
        let is_open = |term: TypeId| self.is_open_type_term(term, types);
        let goal_has_open_terms = match goal {
            ProofPredicateGoal::Equivalent { left, right } => is_open(self.resolve_type_term(*left, types)) || is_open(self.resolve_type_term(*right, types)),
            ProofPredicateGoal::Subtype { lower, upper } => is_open(self.resolve_type_term(*lower, types)) || is_open(self.resolve_type_term(*upper, types)),
            ProofPredicateGoal::Conforms { key } => {
                let open_subject = match &key.subject {
                    TypeTerm::Canonical(ty) => is_open(self.resolve_type_term(*ty, types)),
                    TypeTerm::SelfType(_) => true,
                    TypeTerm::Infer(_) => true,
                };
                open_subject || key.trait_ref.arguments.iter().any(|ty| is_open(self.resolve_type_term(*ty, types)))
            }
        };
        if goal_has_open_terms {
            let residual = self.intern_proof_residual(goal_for_res, res_type)?;
            return Err(Stop::Symbolic(residual));
        }
        match goal {
            ProofPredicateGoal::Equivalent { left, right } => {
                let left = self.resolve_type_term(*left, types);
                let right = self.resolve_type_term(*right, types);
                if left == right {
                    return Ok(true);
                }
                let mut local_types = (*types).clone();
                let lexical_evidence = self.active_generic_evidence(&mut local_types);
                let (conf_idx, witness_plans, trait_surfs, decls) = match self.conformance {
                    Some((ci, wp, ts, d)) => (Some(ci), Some(wp), Some(ts), Some(d)),
                    None => (None, None, None, None),
                };
                let mut proof_context = ConformanceProofContext::new(
                    Some(&lexical_evidence),
                    conf_idx,
                    witness_plans,
                    trait_surfs,
                    decls,
                    self.hierarchy,
                    Some(&mut local_types),
                )
                .with_derived_rules(self.derived_rules)
                .with_budget_and_cancellation(*self.budget, self.cancellation.clone());
                let constraint = GenericConstraint::Equivalent {
                    left: TypeTerm::from(left),
                    right: TypeTerm::from(right),
                };
                let proof = prove_constraint(&constraint, &TypeSubstitution::new(), &mut proof_context);
                *self.budget = proof_context.budget;
                match proof {
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven) => Ok(true),
                    // Distinct canonical forms built only from nominal
                    // constructors cannot become equal under any later
                    // specialization, so a closed goal over them is false.
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::NotProven)
                        if is_rigid_closed_type(types, left) && is_rigid_closed_type(types, right) =>
                    {
                        Ok(false)
                    }
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::NotProven) => {
                        let r = self.intern_proof_residual(goal_for_res, res_type)?;
                        Err(Stop::Symbolic(r))
                    }
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::Ambiguous) => Err(Stop::Blocked(
                        crate::types::outcome::BlockReason::UnknownType(crate::types::evidence::UnknownReason::InferenceAmbiguous),
                    )),
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::Blocked(reason)) => Err(Stop::Blocked(reason)),
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::Dynamic(obligation)) => Err(Stop::Dynamic(obligation)),
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::Recursive) => {
                        Err(Stop::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint))
                    }
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::Cancelled) => Err(Stop::Cancelled),
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::BudgetExceeded(report)) => Err(Stop::Budget(report)),
                    GenericObligationProof::Equivalent(GenericEquivalenceProof::InternalFailure(message)) => {
                        Err(Stop::invalid(StaticEvalError::ProofInternalFailure(message)))
                    }
                    _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                }
            }
            ProofPredicateGoal::Subtype { lower, upper } => {
                let lower = self.resolve_type_term(*lower, types);
                let upper = self.resolve_type_term(*upper, types);
                let Some(hierarchy) = self.hierarchy else {
                    return Err(Stop::invalid(StaticEvalError::UnsupportedExpression));
                };
                let mut local_types = (*types).clone();
                decide_static_subtype_outcome(check_subtype_bounded(&mut local_types, hierarchy, lower, upper, self.budget, self.cancellation))
            }
            ProofPredicateGoal::Conforms { key } => {
                let subject_term = match &key.subject {
                    TypeTerm::Canonical(ty) => {
                        let resolved = self.resolve_type_term(*ty, types);
                        TypeTerm::from(resolved)
                    }
                    other => other.clone(),
                };
                let mut resolved_args = Vec::with_capacity(key.trait_ref.arguments.len());
                for &arg_ty in key.trait_ref.arguments.iter() {
                    let resolved = self.resolve_type_term(arg_ty, types);
                    resolved_args.push(resolved);
                }
                let resolved_trait_ref = TraitRef::new(key.trait_ref.declaration.clone(), resolved_args);
                let resolved_key = GenericConformanceKey::new(subject_term, resolved_trait_ref);

                let mut local_types = (*types).clone();
                let (conf_idx, witness_plans, trait_surfs, decls) = match self.conformance {
                    Some((ci, wp, ts, d)) => (Some(ci), Some(wp), Some(ts), Some(d)),
                    None => (None, None, None, None),
                };
                let mut proof_context = ConformanceProofContext::new(None, conf_idx, witness_plans, trait_surfs, decls, self.hierarchy, Some(&mut local_types))
                    .with_derived_rules(self.derived_rules)
                    .with_budget_and_cancellation(*self.budget, self.cancellation.clone());
                if let Some((data_table, enum_table)) = self.semantic_tables {
                    let classifier = crate::structural::StructuralClassifier::new(data_table, enum_table);
                    static IDS: std::sync::OnceLock<crate::core_surface::identity::StructuralUniverseIds> = std::sync::OnceLock::new();
                    let ids = IDS.get_or_init(crate::core_surface::identity::StructuralUniverseIds::new);
                    proof_context.structural = Some(StructuralConformanceContext { classifier, ids });
                }
                let proof = prove_conformance_with_context(&resolved_key, &mut proof_context);
                *self.budget = proof_context.budget;
                match proof {
                    GenericConformanceProof::Proven(evidence) => {
                        if let Some(observations) = self.predicate_observations.last_mut() {
                            observations.insert(resolved_key.clone(), evidence.clone());
                        }
                        self.latest_predicate_proof = Some((resolved_key, evidence));
                        Ok(true)
                    }
                    GenericConformanceProof::Missing => {
                        // Compiler-derived structural predicates do not require
                        // a nominal witness plan. Their negative classification
                        // instead requires the structural provider tables.
                        let trait_decl = &resolved_key.trait_ref.declaration;
                        static STRUCTURAL_IDS: std::sync::OnceLock<crate::core_surface::identity::StructuralUniverseIds> = std::sync::OnceLock::new();
                        let ids = STRUCTURAL_IDS.get_or_init(crate::core_surface::identity::StructuralUniverseIds::new);
                        let structural =
                            trait_decl == &ids.product || trait_decl == &ids.ordered_product || trait_decl == &ids.unordered_product || trait_decl == &ids.sum;
                        static DISPATCH_IDS: std::sync::OnceLock<crate::core_surface::identity::DispatchUniverseIds> = std::sync::OnceLock::new();
                        let dispatch_ids = DISPATCH_IDS.get_or_init(crate::core_surface::identity::DispatchUniverseIds::new);
                        let dispatch = trait_decl == &dispatch_ids.behavioral || trait_decl == &dispatch_ids.protocol;
                        let has_authority = if structural {
                            self.semantic_tables.is_some()
                        } else if dispatch {
                            // These predicates classify the canonical subject
                            // directly, without consulting nominal indexes.
                            true
                        } else {
                            self.hierarchy.is_some() && self.conformance.is_some_and(|(_, _, surfaces, _)| surfaces.contains(trait_decl))
                        };
                        if !has_authority {
                            return Err(Stop::Blocked(crate::types::outcome::BlockReason::SuppressedDependency));
                        }
                        Ok(false)
                    }
                    GenericConformanceProof::Ambiguous(_) | GenericConformanceProof::CoherenceConflict(_) => Err(Stop::Blocked(
                        crate::types::outcome::BlockReason::UnknownType(crate::types::evidence::UnknownReason::InferenceAmbiguous),
                    )),
                    GenericConformanceProof::Incomplete(_) => Err(Stop::Blocked(crate::types::outcome::BlockReason::SuppressedDependency)),
                    GenericConformanceProof::Unknown(reason) => Err(Stop::Unknown(reason)),
                    GenericConformanceProof::Blocked(reason) => Err(Stop::Blocked(reason)),
                    GenericConformanceProof::Dynamic(obligation) => Err(Stop::Dynamic(obligation)),
                    GenericConformanceProof::Cancelled => Err(Stop::Cancelled),
                    GenericConformanceProof::BudgetExceeded(report) => Err(Stop::Budget(report)),
                    GenericConformanceProof::InternalFailure(message) => Err(Stop::invalid(StaticEvalError::ProofInternalFailure(message))),
                }
            }
        }
    }

    fn fetch_cursor_item(&mut self, cursor: &StaticIterationCursor) -> Result<StaticValueRef, Stop> {
        match cursor {
            StaticIterationCursor::Empty => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
            StaticIterationCursor::Pack {
                pack_id,
                pos_len,
                current_index,
                ..
            } => {
                if *current_index < *pos_len {
                    let pos = self.values.pack_positionals(*pack_id).map_err(Stop::from)?;
                    Ok(pos[*current_index])
                } else {
                    self.values.pack_labeled_value_at(*pack_id, *current_index - *pos_len).map_err(Stop::from)
                }
            }
            StaticIterationCursor::Tuple { tuple_id, current_index, .. } => self.values.tuple_value_at(*tuple_id, *current_index).map_err(Stop::from),
            StaticIterationCursor::Sequence { seq_id, current_index, .. } => {
                let seq = self.values.get_sequence(*seq_id).map_err(Stop::from)?;
                Ok(seq.elements()[*current_index])
            }
            StaticIterationCursor::Record { rec_id, current_index, .. } => {
                let rec = self.values.get_record(*rec_id).map_err(Stop::from)?;
                Ok(rec[*current_index].value)
            }
            StaticIterationCursor::Data {
                data_id,
                projected_indices,
                current_index,
            } => {
                let data = self.values.get_data(*data_id).map_err(Stop::from)?;
                Ok(data.components[projected_indices[*current_index]].1)
            }
            StaticIterationCursor::TypeTuple { ty, current_index, .. } => {
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                let elem_ty = match types.get(*ty) {
                    crate::types::store::TypeData::Tuple(t) => t.elements[*current_index].ty,
                    _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                };
                self.intern_kinded_static_value(elem_ty)
            }
            StaticIterationCursor::TypePack { ty, current_index, .. } => {
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                let elem_ty = match types.get(*ty) {
                    crate::types::store::TypeData::Pack(p) => p.elements[*current_index].ty,
                    _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                };
                self.intern_kinded_static_value(elem_ty)
            }
            StaticIterationCursor::TypePackTerms { ty, current_index, .. } => {
                let types = evaluator_type_store_ref(&self.canonical_types).ok_or_else(|| Stop::invalid(StaticEvalError::UnsupportedExpression))?;
                let elem_ty = match types.get(*ty) {
                    crate::types::store::TypeData::TypePack(elements) => elements[*current_index],
                    _ => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
                };
                self.intern_kinded_static_value(elem_ty)
            }
            StaticIterationCursor::TypeElements { elements, current_index } => {
                let elem_ty = elements[*current_index];
                self.intern_kinded_static_value(elem_ty)
            }
        }
    }
}

fn integer_bits(value: &crate::static_value::StaticInt) -> usize {
    match value {
        crate::static_value::StaticInt::Small(value) => (i64::BITS - value.unsigned_abs().leading_zeros()) as usize,
        crate::static_value::StaticInt::Large(value) => value.bits() as usize,
    }
}

pub(crate) fn canonical_symbol_spelling(kind: &SymbolLiteralKind) -> Option<String> {
    telos_ast::selector::exact_symbol_spelling(kind).ok()
}

pub(crate) fn selector_pattern_from_symbol_kind(kind: &SymbolLiteralKind) -> Option<telos_common::selector::SelectorPattern> {
    use telos_common::selector::{Selector, SelectorPattern};
    match kind {
        SymbolLiteralKind::Pattern(pattern) => pattern.normalize().ok(),
        SymbolLiteralKind::Name(text) => Selector::try_decode_exact(text).ok().map(|selector| SelectorPattern::exact(&selector)),
        _ => {
            let spelling = telos_ast::selector::exact_symbol_spelling(kind).ok()?;
            Selector::try_decode_exact(&spelling).ok().map(|selector| SelectorPattern::exact(&selector))
        }
    }
}

fn canonical_sequence_family(types: &crate::types::store::TypeStore, ty: TypeId) -> Option<SequenceLiteralFamily> {
    if ty.index() >= types.len() {
        return None;
    }
    let crate::types::store::TypeData::Applied { origin, arguments } = types.get(ty) else {
        return None;
    };
    if origin.index() >= types.len() {
        return None;
    }
    let crate::types::store::TypeData::Nominal { declaration } = types.get(*origin) else {
        return None;
    };
    let core = crate::core_surface::CoreDeclarationIds::default();
    match declaration {
        declaration if *declaration == core.array => {
            (arguments.len() == 1 && matches!(arguments.first(), Some(crate::types::store::StaticArgument::Term(_)))).then_some(SequenceLiteralFamily::Array)
        }
        declaration if *declaration == core.vector => (arguments.len() == 2
            && matches!(arguments.first(), Some(crate::types::store::StaticArgument::Term(_)))
            && matches!(
                arguments.get(1),
                Some(crate::types::store::StaticArgument::Term(_) | crate::types::store::StaticArgument::Value(_))
            ))
        .then_some(SequenceLiteralFamily::Vector),
        _ => None,
    }
}

/// Returns the extent argument (as a `StaticArgument`) for a canonical `Vector<E, N>` type.
fn canonical_vector_extent_argument(types: &crate::types::store::TypeStore, ty: TypeId) -> Option<crate::types::store::StaticArgument> {
    if canonical_sequence_family(types, ty) != Some(SequenceLiteralFamily::Vector) {
        return None;
    }
    let crate::types::store::TypeData::Applied { arguments, .. } = types.get(ty) else {
        return None;
    };
    arguments.get(1).cloned()
}

/// Returns whether a canonical `Vector<E, N>` type has this published extent.
///
/// Sequence analysis publishes extents as type nodes, while a concrete `Vector`
/// carries its extent as a value argument, so one value has two spellings here.
fn vector_has_extent(types: &crate::types::store::TypeStore, ty: TypeId, extent: TypeId) -> bool {
    match canonical_vector_extent_argument(types, ty) {
        Some(crate::types::store::StaticArgument::Term(term)) => term == extent,
        Some(crate::types::store::StaticArgument::Value(value)) => {
            matches!(types.get(extent), crate::types::store::TypeData::Exact(exact) if *exact == value)
        }
        _ => false,
    }
}

/// Returns whether a canonical `Vector<E, N>` type's extent equals `count`.
fn vector_extent_matches_count(types: &crate::types::store::TypeStore, ty: TypeId, count: usize) -> bool {
    match canonical_vector_extent_argument(types, ty) {
        Some(crate::types::store::StaticArgument::Term(extent)) => static_extent_matches_count(types, extent, count),
        Some(argument @ crate::types::store::StaticArgument::Value(_)) => {
            types.int_argument_value(argument).is_some_and(|value| value.to_bigint() == BigInt::from(count))
        }
        _ => false,
    }
}

fn static_extent_matches_count(types: &crate::types::store::TypeStore, extent: TypeId, count: usize) -> bool {
    types.exact_int_value(extent).is_some_and(|value| value.to_bigint() == BigInt::from(count))
}

fn is_static_int_type(types: &crate::types::store::TypeStore, ty: TypeId) -> bool {
    if ty.index() >= types.len() {
        return false;
    }
    // Check for exact int values, legacy ConstInt, or parameters with Int value classifiers.
    match types.get(ty) {
        crate::types::store::TypeData::Exact(val) => {
            matches!(types.value_data(*val), Some(crate::static_value::StaticValueData::Int(_)))
        }
        crate::types::store::TypeData::ConstInt(_) => true,
        crate::types::store::TypeData::Parameter(param_id) => {
            if let Some(data) = types.try_type_parameter(*param_id) {
                data.value_classifier.is_some_and(|cls| {
                    let int_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
                    matches!(types.get(cls), crate::types::store::TypeData::Nominal { declaration } if *declaration == int_decl)
                })
            } else {
                false
            }
        }
        _ => {
            let kind = types.kind_of(ty);
            matches!(
                types.get_kind(kind),
                crate::types::KindData::StaticDomain(domain) if *domain == types.const_int_domain()
            )
        }
    }
}

pub(crate) enum Stop {
    Cancelled,
    Recursive(StaticCycle),
    Symbolic(StaticResidualRef),
    Budget(crate::types::outcome::BudgetReport),
    Invalid(StaticEvalError),
    Unknown(crate::types::evidence::UnknownReason),
    Blocked(crate::types::outcome::BlockReason),
    Dynamic(crate::types::outcome::DynamicBoundaryObligation),
}

pub(crate) fn outcome_from_stop(stop: Stop) -> StaticEvalOutcome {
    match stop {
        Stop::Cancelled => StaticEvalOutcome::Cancelled,
        Stop::Recursive(cycle) => StaticEvalOutcome::Recursive(cycle),
        Stop::Symbolic(residual) => StaticEvalOutcome::Symbolic(residual),
        Stop::Budget(report) => StaticEvalOutcome::BudgetExceeded(report),
        Stop::Invalid(error) => StaticEvalOutcome::Invalid(error),
        Stop::Unknown(reason) => StaticEvalOutcome::Unknown(reason),
        Stop::Blocked(reason) => StaticEvalOutcome::Blocked(reason),
        Stop::Dynamic(obligation) => StaticEvalOutcome::Dynamic(obligation),
    }
}

impl Stop {
    pub(crate) fn invalid(error: StaticEvalError) -> Self {
        Self::Invalid(error)
    }
}

impl From<TestabilityError> for Stop {
    fn from(error: TestabilityError) -> Self {
        match error {
            TestabilityError::Cancelled => Self::Cancelled,
            TestabilityError::Budget(report) => Self::Budget(report),
            TestabilityError::Store(error) => Self::from(error),
            TestabilityError::MissingType => Self::invalid(StaticEvalError::MembershipInternalFailure("test carrier references an unavailable type".into())),
        }
    }
}

impl From<crate::static_value::StaticValueStoreError> for Stop {
    fn from(error: crate::static_value::StaticValueStoreError) -> Self {
        Self::invalid(StaticEvalError::ValueStore(error.to_string()))
    }
}

impl From<crate::static_eval::residual::StaticResidualStoreError> for Stop {
    fn from(error: crate::static_eval::residual::StaticResidualStoreError) -> Self {
        match error {
            crate::static_eval::residual::StaticResidualStoreError::BudgetExceeded(report) => Self::Budget(report),
            other => Self::invalid(StaticEvalError::ValueStore(other.to_string())),
        }
    }
}

impl From<crate::static_eval::application::StaticSpecializationEnvironmentError> for Stop {
    fn from(error: crate::static_eval::application::StaticSpecializationEnvironmentError) -> Self {
        match error {
            crate::static_eval::application::StaticSpecializationEnvironmentError::Cancelled => Self::Cancelled,
            crate::static_eval::application::StaticSpecializationEnvironmentError::BudgetExceeded(report) => Self::Budget(report),
            error => Self::invalid(StaticEvalError::SpecializationEnvironment(error)),
        }
    }
}

/// Compute the checked union of two closed proper types without converting
/// incomplete relation evidence into a false negative subtype conclusion.
fn decide_const_native_type_union(
    types: &mut crate::types::TypeStore,
    hierarchy: &dyn TypeHierarchy,
    left: TypeId,
    right: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> Result<TypeId, Stop> {
    use crate::types::type_form_identity::{TypeFormIdentityOutcome as Outcome, union_bounded};

    match union_bounded(types, hierarchy, left, right, budget, cancellation) {
        Outcome::Decided(ty) => Ok(ty),
        Outcome::Symbolic(reason) => Err(Stop::Unknown(reason)),
        Outcome::Blocked(reason) => Err(Stop::Blocked(reason)),
        Outcome::Dynamic(obligation) => Err(Stop::Dynamic(obligation)),
        Outcome::Cancelled => Err(Stop::Cancelled),
        Outcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
        Outcome::InternalFailure(_) => Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
    }
}

/// Compute the checked intersection of two closed proper types without
/// converting incomplete relation evidence into a false disjointness claim.
fn decide_const_native_type_intersection(
    types: &mut crate::types::TypeStore,
    hierarchy: &dyn TypeHierarchy,
    left: TypeId,
    right: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> Result<TypeId, Stop> {
    use crate::types::type_form_identity::{TypeFormIdentityOutcome as Outcome, intersection_bounded};

    match intersection_bounded(types, hierarchy, left, right, budget, cancellation) {
        Outcome::Decided(ty) => Ok(ty),
        Outcome::Symbolic(reason) => Err(Stop::Unknown(reason)),
        Outcome::Blocked(reason) => Err(Stop::Blocked(reason)),
        Outcome::Dynamic(obligation) => Err(Stop::Dynamic(obligation)),
        Outcome::Cancelled => Err(Stop::Cancelled),
        Outcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
        Outcome::InternalFailure(_) => Err(Stop::invalid(StaticEvalError::InvalidOperationOperands)),
    }
}

/// Project a subtype judgment into a static Boolean only when decisive.
fn decide_static_subtype_outcome(outcome: RelationOutcome) -> Result<bool, Stop> {
    use crate::types::outcome::BlockReason;
    match outcome.normalize_refutation() {
        RelationOutcome::Proven { .. } => Ok(true),
        RelationOutcome::Refuted(_) => Ok(false),
        RelationOutcome::Blocked(BlockReason::BudgetExceeded(report)) | RelationOutcome::BudgetExceeded(report) => Err(Stop::Budget(report)),
        RelationOutcome::Blocked(reason) => Err(Stop::Blocked(reason)),
        RelationOutcome::DynamicBoundary(obligation) => Err(Stop::Dynamic(obligation)),
        RelationOutcome::Cancelled => Err(Stop::Cancelled),
        RelationOutcome::InternalFailure(message) => Err(Stop::invalid(StaticEvalError::ProofInternalFailure(message.into_boxed_str()))),
    }
}

/// Decide a checked proper-type comparison without conflating incomplete
/// relation evidence with a definitive negative answer.
fn decide_const_native_type_relation(
    operation: crate::const_native::ConstNativeOperation,
    types: &mut crate::types::TypeStore,
    hierarchy: &dyn TypeHierarchy,
    left: TypeId,
    right: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> Result<bool, Stop> {
    use crate::const_native::ConstNativeOperation as Op;
    use crate::static_value::membership::{StaticMembership, mentions_open_structure};
    for ty in [left, right] {
        if types.try_get(ty).is_none() || !types.is_proper_type(ty) {
            return Err(Stop::invalid(StaticEvalError::InvalidOperationOperands));
        }
        match mentions_open_structure(types, ty, budget, cancellation) {
            Ok(false) => {}
            Ok(true) => return Err(Stop::Unknown(crate::types::evidence::UnknownReason::UnderconstrainedTypeVariable)),
            Err(StaticMembership::Cancelled) => return Err(Stop::Cancelled),
            Err(StaticMembership::BudgetExceeded(report)) => return Err(Stop::Budget(report)),
            Err(StaticMembership::Blocked(reason)) => return Err(Stop::Blocked(reason)),
            Err(StaticMembership::Dynamic(obligation)) => return Err(Stop::Dynamic(obligation)),
            Err(_) => return Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
        }
    }
    let mut subtype = |sub, sup| decide_static_subtype_outcome(check_subtype_bounded(types, hierarchy, sub, sup, budget, cancellation));
    match operation {
        Op::TypeSubtype => subtype(left, right),
        Op::TypeEquivalent => {
            if !subtype(left, right)? {
                return Ok(false);
            }
            subtype(right, left)
        }
        _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
    }
}

/// Preserve the evaluated numeric endpoint's representation. Slice validity
/// is established separately by the canonical Range payload.
fn static_range_bound(store: &StaticValueStore, value: StaticValueRef) -> Result<telos_type_meta::range_value::StaticRangeBound, Stop> {
    use telos_type_meta::range_value::StaticRangeBound;
    match store.get(value).map_err(Stop::from)? {
        StaticValueData::Int(int) => Ok(StaticRangeBound::Int(int.clone())),
        StaticValueData::Float(float) => Ok(StaticRangeBound::FloatBits(float.bits())),
        _ => Err(Stop::invalid(StaticEvalError::UnsupportedExpression)),
    }
}

fn merge_publish_root_evidence(
    target: &crate::identity::CallableId,
    root_environment: Option<&StaticSpecializationEnvironmentKey>,
    root_evidence: Option<&BTreeMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>>,
    type_bindings: &mut Vec<(crate::types::id::TypeParameterId, TypeId)>,
    conformances: &mut BTreeMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>,
) -> Result<(), Stop> {
    if let Some(root_environment) = root_environment {
        for &(parameter, ty) in root_environment.type_bindings() {
            if let Some((_, existing)) = type_bindings.iter().find(|(existing_param, _)| *existing_param == parameter) {
                if *existing != ty {
                    return Err(Stop::invalid(StaticEvalError::AttributeContextMisuse {
                        callable: target.clone(),
                        reason: format!("conflicting hook specialization binding for {parameter:?}").into(),
                    }));
                }
            } else {
                type_bindings.push((parameter, ty));
            }
        }
    }
    if let Some(root_evidence) = root_evidence {
        for (key, evidence) in root_evidence.iter() {
            if let Some(previous) = conformances.insert(key.clone(), evidence.clone())
                && previous != *evidence
            {
                return Err(Stop::invalid(StaticEvalError::AttributeContextMisuse {
                    callable: target.clone(),
                    reason: format!("conflicting hook conformance evidence for {key:?}").into(),
                }));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod terminal_outcome_tests {
    use super::*;

    #[test]
    fn value_and_type_parameters_reify_distinctly_with_the_same_exact_binding() {
        use crate::identity::{DeclarationId, ModuleId};
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use std::sync::Arc;

        let mut types = crate::types::TypeStore::new();
        let mut original_values = StaticValueStore::new();
        let original = original_values.intern_int(42);
        let exact = types.exact(&original_values, original).unwrap();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "Policy".into()));
        let ordinary = types.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
        let classifier = types.any();
        let value_parameter = types.intern_type_parameter(TypeParameterData::new(owner, 1, "V", KindId::TYPE).with_value_classifier(classifier));
        let ordinary_form = types.parameter_form(ordinary);
        let value_form = types.parameter_form(value_parameter);
        let environment = StaticSpecializationEnvironmentKey::normalized([], [(ordinary, exact), (value_parameter, exact)], []).unwrap();
        let body = CheckedStaticExpression {
            root: Expr::Boolean {
                value: true,
                range: SourceRange::default(),
            },
            expressions: Default::default(),
            bindings: Default::default(),
            static_operations: Default::default(),
            static_applications: Arc::from([]),
            static_constructions: Default::default(),
            associated_resolutions: Default::default(),
            callable_reference_resolutions: Default::default(),
            family_applications: Default::default(),
            sequence_literals: Default::default(),
            tuple_constructions: Default::default(),
            type_tests: Default::default(),
            match_resolutions: Default::default(),
            pattern_site_resolutions: Default::default(),
            match_test_resolutions: Default::default(),
            local_proof_graph: Default::default(),
            proof_predicates: Default::default(),
            local_slots: Default::default(),
            static_constant_bindings: Default::default(),
            static_constant_reads: Arc::from([]),
            dependencies: Arc::from([]),
            result_type: None,
            diagnostics: Arc::from([]),
        };
        let mut values = StaticValueStore::new();
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut evaluator = StaticEvaluator::for_checked_expression(&body, &mut values, &mut budget, &cancellation)
            .with_type_store_mut(&mut types)
            .with_specialization_environment(environment);
        let Ok(type_descriptor) = evaluator.evaluate_reified_type_value(ordinary_form, SourceRange::default()) else {
            panic!("type parameter reification failed")
        };
        let Ok(value) = evaluator.evaluate_reified_type_value(value_form, SourceRange::default()) else {
            panic!("value parameter reification failed")
        };
        assert!(matches!(evaluator.values.get(type_descriptor), Ok(StaticValueData::Type(ty)) if *ty == exact));
        assert_eq!(evaluator.values.get(value).unwrap(), original_values.get(original).unwrap());

        // The source value lane historically retains an open ordinary form.
        let Ok(source_descriptor) = evaluator.evaluate_source_type_value(ordinary_form, SourceRange::default()) else {
            panic!("source type form failed")
        };
        assert!(matches!(evaluator.values.get(source_descriptor), Ok(StaticValueData::Type(ty)) if *ty == ordinary_form));
    }

    #[test]
    fn static_subtype_predicate_requires_definitive_refutation() {
        use crate::types::outcome::{BlockReason, RelationFailure};
        let types = crate::types::TypeStore::new();
        let sub = types.unit();
        let sup = types.never();
        assert!(matches!(
            decide_static_subtype_outcome(RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })),
            Ok(false)
        ));
        for failure in [RelationFailure::CycleDetected { sub, sup }, RelationFailure::DepthExceeded] {
            assert!(matches!(
                decide_static_subtype_outcome(RelationOutcome::Refuted(failure)),
                Err(Stop::Blocked(BlockReason::RecursiveFixpoint))
            ));
        }
        assert!(matches!(
            decide_static_subtype_outcome(RelationOutcome::Refuted(RelationFailure::Custom("unresolved".into()))),
            Err(Stop::Blocked(BlockReason::OpaqueNative(_)))
        ));
        assert!(matches!(decide_static_subtype_outcome(RelationOutcome::Cancelled), Err(Stop::Cancelled)));
        assert!(matches!(
            decide_static_subtype_outcome(RelationOutcome::InternalFailure("proof failure".into())),
            Err(Stop::Invalid(StaticEvalError::ProofInternalFailure(message))) if message.as_ref() == "proof failure"
        ));
    }

    #[test]
    fn native_proper_type_relation_preserves_direction_and_terminal_outcomes() {
        use crate::const_native::ConstNativeOperation as Op;
        use crate::types::relation::MapTypeHierarchy;

        let mut types = crate::types::TypeStore::new();
        let any = types.any();
        let never = types.never();
        let cancellation = CancellationToken::new();
        let hierarchy = MapTypeHierarchy::default();
        let mut budget = QueryBudget::default();

        for (operation, left, right, expected) in [
            (Op::TypeSubtype, never, any, true),
            (Op::TypeSubtype, any, never, false),
            (Op::TypeEquivalent, any, any, true),
            (Op::TypeEquivalent, never, any, false),
        ] {
            assert!(matches!(
                decide_const_native_type_relation(operation, &mut types, &hierarchy, left, right, &mut budget, &cancellation),
                Ok(result) if result == expected
            ));
        }
        assert!(budget.steps_taken > 0);
        let mut exhausted = QueryBudget::new(0);
        assert!(matches!(
            decide_const_native_type_relation(Op::TypeSubtype, &mut types, &hierarchy, never, any, &mut exhausted, &cancellation),
            Err(Stop::Budget(_))
        ));
        cancellation.cancel();
        assert!(matches!(
            decide_const_native_type_relation(Op::TypeEquivalent, &mut types, &hierarchy, any, any, &mut budget, &cancellation),
            Err(Stop::Cancelled)
        ));
    }

    #[test]
    fn static_testability_uses_paired_exact_values_and_shared_budget() {
        use crate::types::outcome::BudgetKind;
        use crate::types::relation::MapTypeHierarchy;
        let mut types = crate::types::TypeStore::new();
        let mut evaluator_values = StaticValueStore::new();
        let value = evaluator_values.intern_int(42);
        let exact = types.exact(&evaluator_values, value).unwrap();
        let hierarchy = MapTypeHierarchy::default();
        let enums = crate::enum_semantics::EnumSemanticTable::default();
        let cancellation = CancellationToken::new();
        let mut budget = QueryBudget::new(2);
        let mut admission = StaticTestability::new(&types, &hierarchy, None, &enums, &mut budget, &cancellation);
        assert!(matches!(admission.check_type(exact, 0), Ok(true)));
        assert_eq!(budget.steps_taken, 2);

        let mut budget = QueryBudget::new(1);
        let mut admission = StaticTestability::new(&types, &hierarchy, None, &enums, &mut budget, &cancellation);
        assert!(matches!(admission.check_type(exact, 0), Err(TestabilityError::Budget(report)) if report.kind() == BudgetKind::Steps));

        let mut budget = QueryBudget {
            max_type_depth: 0,
            ..QueryBudget::default()
        };
        let mut admission = StaticTestability::new(&types, &hierarchy, None, &enums, &mut budget, &cancellation);
        assert!(matches!(admission.check_type(exact, 0), Err(TestabilityError::Budget(report)) if report.kind() == BudgetKind::TypeDepth));

        cancellation.cancel();
        let mut budget = QueryBudget::default();
        let mut admission = StaticTestability::new(&types, &hierarchy, None, &enums, &mut budget, &cancellation);
        assert!(matches!(admission.check_type(exact, 0), Err(TestabilityError::Cancelled)));
    }

    #[test]
    fn selector_slot_copy_is_charged_only_for_a_view() {
        let owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector);
        let mut values = StaticValueStore::new();
        let item = values.intern_int(1);
        let flat = values.intern_pack(vec![item], vec![]).unwrap();
        let backing = values.intern_pack(vec![item, item], vec![]).unwrap();
        let view = values.intern_pack_slice(backing, 1, 1, 0, 0).unwrap();
        let components = |slots| {
            (0..3)
                .map(|index| {
                    (
                        crate::identity::DataComponentId::new(owner.clone(), index),
                        if index == 2 { slots } else { item },
                    )
                })
                .collect::<Vec<_>>()
        };
        let cancel = CancellationToken::new();
        let mut budget = StaticEvalBudget::default();
        assert!(charge_selector_slot_copy(&values, &mut budget, &cancel, &owner, &components(flat)).is_ok());
        assert_eq!(budget.usage().semantic_bytes, 0);
        assert!(charge_selector_slot_copy(&values, &mut budget, &cancel, &owner, &components(view)).is_ok());
        assert_eq!(budget.usage().semantic_bytes, crate::static_eval::value_cost::REFERENCE_BYTES);
        assert_eq!(budget.usage().fuel, 1);
        let mut bounded = StaticEvalBudget::new(StaticEvalLimits {
            max_semantic_bytes: 0,
            ..StaticEvalLimits::default()
        });
        assert!(matches!(
            charge_selector_slot_copy(&values, &mut bounded, &cancel, &owner, &components(view)),
            Err(Stop::Budget(_))
        ));
    }

    #[test]
    fn unknown_blocked_and_dynamic_projection_states_remain_distinct() {
        assert_eq!(
            outcome_from_stop(Stop::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence)),
            StaticEvalOutcome::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
        );
        assert_eq!(
            outcome_from_stop(Stop::Blocked(crate::types::outcome::BlockReason::ReflectionBoundary)),
            StaticEvalOutcome::Blocked(crate::types::outcome::BlockReason::ReflectionBoundary),
        );
        let obligation = crate::types::outcome::DynamicBoundaryObligation {
            reason: "dynamic projection boundary".into(),
        };
        assert_eq!(outcome_from_stop(Stop::Dynamic(obligation.clone())), StaticEvalOutcome::Dynamic(obligation),);
    }

    #[test]
    fn publish_merges_root_hook_specialization_and_conformance_evidence_and_rejects_conflicts() {
        use crate::generic_evidence::{AssumedConformanceEvidence, AssumedConformanceOrigin, GenericConformanceEvidence, GenericConformanceKey};
        use crate::identity::{CallableId, CallableLocalId, CallableOwnerId, DeclarationId, DispatchSide, ModuleId};
        use crate::traits::TraitRef;
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner, TypeTerm};
        use telos_common::selector::Selector;

        let module = ModuleId::universe_root();
        let decl = DeclarationId::new(module.clone(), "command".into());
        let target = CallableId {
            owner: CallableOwnerId::Declaration(decl.clone()),
            side: DispatchSide::Instance,
            selector: Selector::getter("publish").unwrap(),
            local: CallableLocalId::PRIMARY,
        };
        let param_owner = TypeParameterOwner::Declaration(decl.clone());
        let mut store = crate::types::TypeStore::new();
        let param_a = store.intern_type_parameter(TypeParameterData::new(param_owner.clone(), 0, "A", KindId::TYPE));
        let ty_args = store.nominal(DeclarationId::new(module.clone(), "Args".into()));
        let ty_other = store.nominal(DeclarationId::new(module.clone(), "Other".into()));

        let trait_ref = TraitRef::new(DeclarationId::new(module, "CliArguments".into()), Vec::<TypeId>::new());
        let key = GenericConformanceKey::new(TypeTerm::Canonical(ty_args), trait_ref);
        let evidence_a = GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
            key: key.clone(),
            origin: AssumedConformanceOrigin::GenericParameter { owner: param_owner.clone() },
        });
        let evidence_b = GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
            key: key.clone(),
            origin: AssumedConformanceOrigin::GenericParameter {
                owner: TypeParameterOwner::Callable(target.clone()),
            },
        });

        let root_env = StaticSpecializationEnvironmentKey::normalized(std::iter::empty(), [(param_a, ty_args)], std::iter::empty()).unwrap();
        let mut root_ev = BTreeMap::new();
        root_ev.insert(key.clone(), evidence_a.clone());

        // Helper-call publish with empty local bindings inherits hook bindings & evidence.
        let mut type_bindings = Vec::new();
        let mut conformances = BTreeMap::new();
        assert!(super::merge_publish_root_evidence(&target, Some(&root_env), Some(&root_ev), &mut type_bindings, &mut conformances).is_ok());
        assert_eq!(type_bindings, vec![(param_a, ty_args)]);
        assert_eq!(conformances.get(&key), Some(&evidence_a));

        // Duplicate identical binding & evidence deduplicates cleanly.
        assert!(super::merge_publish_root_evidence(&target, Some(&root_env), Some(&root_ev), &mut type_bindings, &mut conformances).is_ok());
        assert_eq!(type_bindings.len(), 1);
        assert_eq!(conformances.len(), 1);

        // Conflicting type binding fails closed with AttributeContextMisuse.
        let mut conflict_types = vec![(param_a, ty_other)];
        let mut empty_conf = BTreeMap::new();
        assert!(matches!(
            super::merge_publish_root_evidence(&target, Some(&root_env), None, &mut conflict_types, &mut empty_conf),
            Err(Stop::Invalid(StaticEvalError::AttributeContextMisuse { .. }))
        ));

        // Conflicting conformance evidence fails closed with AttributeContextMisuse.
        let mut empty_types = Vec::new();
        let mut conflict_conf = BTreeMap::new();
        conflict_conf.insert(key, evidence_b);
        assert!(matches!(
            super::merge_publish_root_evidence(&target, None, Some(&root_ev), &mut empty_types, &mut conflict_conf),
            Err(Stop::Invalid(StaticEvalError::AttributeContextMisuse { .. }))
        ));
    }
}
