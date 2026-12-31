//! Solver-local type inference session and term calculus (Spec 04.5).
//!
//! Law: InferVarId != TypeId. Inference variables are session-local reasoning entities,
//! never interned into canonical TypeStore or published in snapshots.

use super::context::CheckerControl;
use super::row_inference::{InferenceRecord, InferenceRecordField, InferenceRecordTail};
use crate::generic_evidence::GenericEquivalenceProof;
use crate::identity::{CallableId, DeclarationId, ExplanationId, ExpressionId, InferVarId};
use crate::traits::AssociatedTypeRequirementId;
use crate::types::application::TypeApplicationError;
use crate::types::evidence::{DynamicReason, EvidenceStatus, TypeKnowledge, UnknownReason};
use crate::types::id::{AlgebraicStaticConstructorId, KindId, RigidTypeVariableId, StaticDomainId, TypeId, TypeParameterId, VariantTypeId};
use crate::types::kind::KindData;
use crate::types::outcome::{BlockReason, BudgetReport, CancellationToken, QueryBudget, RelationOutcome};
use crate::types::relation::{TypeHierarchy, check_subtype_bounded};
use crate::types::row::RecordRowField;
use crate::types::row_solver::{
    RecordRowShapeSolveResult, RecordRowSolution, RecordRowSolveResult, RecordRowSolver, RecordRowTerm, RecordRowTermTail, RecordRowVarId,
};
use crate::types::store::{AnonymousTupleRemainder, CallableParameterType, CallableType, TypeData, TypeStore};
use crate::types::type_lambda::{ScopedRecordRowTail, ScopedRecordTail, ScopedTypeData};
use crate::types::type_member::{ConstTerm, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector};
use crate::types::variance::Variance;
use crate::types::{FamilyMemberType, FamilyMemberTypeKind, FamilyOperationShape, RecordRowTail, TupleTypeElement};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::{Deref, DerefMut};
use std::rc::{Rc, Weak};
use telos_common::range::SourceRange;

/// Solver-local representation of a trait application in an associated projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceTraitRef {
    pub declaration: DeclarationId,
    pub arguments: Box<[InferenceTerm]>,
}

/// A local inference term representing a canonical type, a solver variable, or a compound inference form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceTerm {
    Canonical(TypeId),
    Var(InferVarId),
    /// Opaque branch-local rigid. Flexible variables may be solved to this
    /// term, but no solver path may assign the rigid itself.
    Rigid(RigidTypeVariableId),
    Applied {
        origin: Box<InferenceTerm>,
        arguments: Box<[InferenceStaticArgument]>,
    },
    StaticApplication {
        definition: DeclarationId,
        arguments: Box<[InferenceStaticArgument]>,
        result_kind: KindId,
    },
    /// Structural static-data constructor term. Concrete terms may remain
    /// canonical, but symbolic children must stay visible to first-order
    /// inference until they are materialized through `TypeStore`.
    StaticData {
        domain: StaticDomainId,
        constructor: AlgebraicStaticConstructorId,
        arguments: Box<[InferenceStaticArgument]>,
    },
    ExactCase {
        variant: VariantTypeId,
        enum_type: Box<InferenceTerm>,
    },
    Union(Box<[InferenceTerm]>),
    Intersection(Box<[InferenceTerm]>),
    Tuple(InferenceTupleShape),
    Callable(InferenceCallable),
    Record(InferenceRecord),
    Family(InferenceFamily),
    AssociatedProjection {
        subject: Box<InferenceTerm>,
        trait_ref: InferenceTraitRef,
        requirement: AssociatedTypeRequirementId,
    },
    /// A source/domain-owned type-member operation whose symbolic children
    /// must remain visible until query-local substitutions are applied.
    /// Projection equality is never used to infer its subject or arguments.
    TypeMemberProjection {
        subject: InferenceProjectionSubject,
        selector: TypeMemberSelector,
        arguments: Box<[InferenceTypeMemberArgument]>,
        source_declaration: Option<TypeMemberDeclarationId>,
        result_kind: KindId,
    },
    TypePack(Box<[InferenceTerm]>),
    OpenTypePack {
        fixed: Box<[InferenceTerm]>,
        remainder: InferenceTupleRemainder,
    },
    LabeledTypePack(Box<[InferenceLabeledTypePackElement]>),
    OpenLabeledTypePack {
        fixed: Box<[InferenceLabeledTypePackElement]>,
        remainder: InferenceTupleRemainder,
    },
    CompleteTypePack {
        positionals: Box<InferenceTerm>,
        labeled: Box<InferenceTerm>,
    },
    TypePackConcat(Box<[InferenceTerm]>),
    LabeledTypePackConcat(Box<[InferenceTerm]>),
    /// Proper Pack identity with solver-visible lane terms.
    PackFromPacks {
        positionals: Box<InferenceTerm>,
        labeled: Box<InferenceTerm>,
    },
    TupleFromPacks {
        positionals: Box<InferenceTerm>,
        labeled: Box<InferenceTerm>,
    },
    CallableFromPacks {
        positionals: Box<InferenceTerm>,
        labeled: Box<InferenceTerm>,
        return_type: Box<InferenceTerm>,
    },
    PackProjection {
        subject: Box<InferenceTerm>,
        lane: InferencePackProjectionLane,
    },
}

/// One heterogeneous static argument in a solver-local applied term. Row
/// arguments retain their own identity space and are routed by the query
/// inference coordinator instead of being coerced into ordinary type terms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceStaticArgument {
    Term(InferenceTerm),
    RecordRow(InferenceRecord),
    DynamicType,
    /// A static value argument of the paired value store; a closed leaf for inference.
    Value(crate::static_value::StaticValueId),
}

/// Subject lane for a solver-local type-member projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceProjectionSubject {
    Type(Box<InferenceTerm>),
    RecordRow(InferenceRecord),
}

/// Argument lane for a solver-local type-member projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceTypeMemberArgument {
    Type(InferenceTerm),
    Const(ConstTerm),
    RecordRow(InferenceRecord),
}

impl InferenceStaticArgument {
    pub fn term(&self) -> Option<&InferenceTerm> {
        match self {
            Self::Term(term) => Some(term),
            Self::RecordRow(_) | Self::DynamicType | Self::Value(_) => None,
        }
    }
}

fn static_terms(arguments: &[InferenceStaticArgument]) -> Option<Vec<InferenceTerm>> {
    arguments.iter().map(|argument| argument.term().cloned()).collect()
}

fn inference_arguments_from_terms(arguments: &[InferenceTerm]) -> Box<[InferenceStaticArgument]> {
    arguments
        .iter()
        .cloned()
        .map(InferenceStaticArgument::Term)
        .collect::<Vec<_>>()
        .into_boxed_slice()
}

/// A labeled element inside a solver-local labeled type pack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceLabeledTypePackElement {
    pub label: Box<str>,
    pub term: InferenceTerm,
}

/// Lane selector for a solver-local pack projection.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum InferencePackProjectionLane {
    Positionals,
    Labeled,
    Complete,
}

/// Query-local owner for solver variables shared by nested generic applications.
///
/// This identity is intentionally not part of durable semantic products.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InferenceContextId(pub(crate) u32);

/// Application frame inside one query-local inference context.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InferenceFrameId(pub u32);

#[derive(Clone, Debug)]
struct InferenceFrame {
    parent: Option<InferenceFrameId>,
    closed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceTupleElement {
    pub label: Option<Box<str>>,
    pub term: InferenceTerm,
}

/// Declared tail state is distinct from its admission bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceTupleRemainder {
    Closed,
    Unconstrained,
    Typed(Box<InferenceTerm>),
}

impl InferenceTupleRemainder {
    fn from_canonical(remainder: AnonymousTupleRemainder, mut convert: impl FnMut(TypeId) -> InferenceTerm) -> Self {
        match remainder {
            AnonymousTupleRemainder::None => Self::Closed,
            AnonymousTupleRemainder::Unconstrained => Self::Unconstrained,
            AnonymousTupleRemainder::Typed(ty) => Self::Typed(Box::new(convert(ty))),
        }
    }

    pub fn term(&self) -> Option<&InferenceTerm> {
        match self {
            Self::Typed(term) => Some(term),
            _ => None,
        }
    }

    fn map(&self, mut convert: impl FnMut(&InferenceTerm) -> InferenceTerm) -> Self {
        match self {
            Self::Closed => Self::Closed,
            Self::Unconstrained => Self::Unconstrained,
            Self::Typed(term) => Self::Typed(Box::new(convert(term))),
        }
    }

    fn materialize<E>(&self, mut convert: impl FnMut(&InferenceTerm) -> Result<TypeId, E>) -> Result<AnonymousTupleRemainder, E> {
        Ok(match self {
            Self::Closed => AnonymousTupleRemainder::None,
            Self::Unconstrained => AnonymousTupleRemainder::Unconstrained,
            Self::Typed(term) => AnonymousTupleRemainder::Typed(convert(term)?),
        })
    }
}

/// Solver-local proper Tuple shape, including independently typed tails.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceTupleShape {
    pub elements: Box<[InferenceTupleElement]>,
    pub positional_remainder: InferenceTupleRemainder,
    pub labeled_remainder: InferenceTupleRemainder,
}

impl InferenceTupleShape {
    pub fn closed(elements: Box<[InferenceTupleElement]>) -> Self {
        Self {
            elements,
            positional_remainder: InferenceTupleRemainder::Closed,
            labeled_remainder: InferenceTupleRemainder::Closed,
        }
    }

    fn from_canonical(shape: &crate::types::store::TupleType, mut convert: impl FnMut(TypeId) -> InferenceTerm) -> Self {
        Self {
            elements: shape
                .elements
                .iter()
                .map(|element| InferenceTupleElement {
                    label: element.label.clone(),
                    term: convert(element.ty),
                })
                .collect(),
            positional_remainder: InferenceTupleRemainder::from_canonical(shape.positional_remainder, &mut convert),
            labeled_remainder: InferenceTupleRemainder::from_canonical(shape.labeled_remainder, convert),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &InferenceTupleElement> {
        self.elements.iter()
    }

    pub fn terms(&self) -> impl Iterator<Item = &InferenceTerm> {
        self.elements
            .iter()
            .map(|element| &element.term)
            .chain(self.positional_remainder.term())
            .chain(self.labeled_remainder.term())
    }

    pub fn is_closed(&self) -> bool {
        matches!(self.positional_remainder, InferenceTupleRemainder::Closed) && matches!(self.labeled_remainder, InferenceTupleRemainder::Closed)
    }

    fn map(&self, mut convert: impl FnMut(&InferenceTerm) -> InferenceTerm) -> Self {
        Self {
            elements: self
                .elements
                .iter()
                .map(|element| InferenceTupleElement {
                    label: element.label.clone(),
                    term: convert(&element.term),
                })
                .collect(),
            positional_remainder: self.positional_remainder.map(&mut convert),
            labeled_remainder: self.labeled_remainder.map(convert),
        }
    }
}

use telos_ast::ast::RestMode;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceCallableParameter {
    pub label: Option<Box<str>>,
    pub term: InferenceTerm,
    pub rest: RestMode,
    pub rest_value: Option<telos_type_meta::declaration::RestValueKindRef>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceCallable {
    pub parameters: Box<[InferenceCallableParameter]>,
    pub return_type: Box<InferenceTerm>,
}

/// Solver-local associated-family member with a recursively lifted type term.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceFamilyMember {
    pub operation: FamilyOperationShape,
    pub member_kind: FamilyMemberTypeKind,
    pub term: InferenceTerm,
}

pub type InferenceFamily = Box<[InferenceFamilyMember]>;

/// State of an inference variable in a session.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferVarState {
    Unsolved,
    Solved(TypeId),
    Failed(InferenceFailureReason),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceFailureReason {
    OccursCheck { var: InferVarId },
    KindMismatch { var: InferVarId, expected: KindId, actual: KindId },
    ConflictingBounds { var: InferVarId, lower: TypeId, upper: TypeId },
    MissingVariableMetadata { var: InferVarId },
    StructuralMismatch { left: Box<InferenceTerm>, right: Box<InferenceTerm> },
    RowRejected(crate::types::row_solver::RecordRowFailure<InferenceTerm>),
    UnresolvedSelf,
    InternalRowSolverFailure { incident: u64 },
    InternalRelationFailure { message: String },
}

/// Description of an inference variable.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceVariable {
    pub id: InferVarId,
    pub(crate) frame: InferenceFrameId,
    pub kind: KindId,
    pub state: InferVarState,
    pub support: Option<InferenceSupport>,
    /// Complete proof state for value premises that can influence this variable.
    pub proof: Option<InferenceProofState>,
}

/// Dense slot storing all per-variable solver state indexed by `InferVarId::index()`.
#[derive(Clone, Debug)]
struct VarSlot {
    id: InferVarId,
    frame: InferenceFrameId,
    kind: KindId,
    state: InferVarState,
    support: Option<InferenceSupport>,
    proof: Option<InferenceProofState>,
    parent: InferVarId,
    substitution: Option<TypeId>,
    value_substitution: Option<crate::static_value::StaticValueId>,
    lower_bounds: Vec<TypeId>,
    upper_bounds: Vec<TypeId>,
    deferred_term: Option<InferenceTerm>,
    watchers: Vec<u32>,
    term_watchers: Vec<InferVarId>,
    constraint_indices: Vec<u32>,
    bound_origins: HashMap<TypeId, (u32, ConstraintOrigin)>,
    bound_roles: HashMap<TypeId, Vec<InferenceConstraintRole>>,
}

impl VarSlot {
    fn new(id: InferVarId, frame: InferenceFrameId, kind: KindId, support: Option<InferenceSupport>) -> Self {
        Self {
            id,
            frame,
            kind,
            state: InferVarState::Unsolved,
            support,
            proof: None,
            parent: id,
            substitution: None,
            value_substitution: None,
            lower_bounds: Vec::new(),
            upper_bounds: Vec::new(),
            deferred_term: None,
            watchers: Vec::new(),
            term_watchers: Vec::new(),
            constraint_indices: Vec::new(),
            bound_origins: HashMap::new(),
            bound_roles: HashMap::new(),
        }
    }
}

/// Value evidence supporting an inferred generic variable.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum InferenceSupport {
    Established,
    Assumed,
}

impl InferenceSupport {
    fn join(self, other: Self) -> Self {
        if matches!(self, Self::Assumed) || matches!(other, Self::Assumed) {
            Self::Assumed
        } else {
            Self::Established
        }
    }
}

/// Proof state for required value premises participating in generic inference.
///
/// This domain is intentionally separate from solver support: a solved
/// substitution can still depend on an unavailable or dynamic source value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceProofState {
    Established,
    Assumed,
    Unknown(UnknownReason),
    Dynamic(DynamicReason),
}

impl InferenceProofState {
    /// Converts complete expression knowledge into solver-local proof state.
    pub fn from_knowledge(knowledge: &TypeKnowledge) -> Self {
        match knowledge {
            TypeKnowledge::Known(evidence) => match evidence.status() {
                EvidenceStatus::Established => Self::Established,
                EvidenceStatus::Assumed => Self::Assumed,
            },
            TypeKnowledge::Unknown(reason) => Self::Unknown(reason.clone()),
            TypeKnowledge::Dynamic(reason) => Self::Dynamic(reason.clone()),
        }
    }

    /// Meets required premises without discarding the weakest epistemic state.
    pub fn meet(self, other: Self) -> Self {
        use InferenceProofState::{Assumed, Dynamic, Established, Unknown};

        match (self, other) {
            (Unknown(left), Unknown(right)) => Unknown(crate::types::evidence::join_unknown_reason(left, right)),
            (Unknown(reason), _) | (_, Unknown(reason)) => Unknown(reason),
            (Dynamic(left), Dynamic(right)) => Dynamic(crate::types::evidence::join_dynamic_reason(left, right)),
            (Dynamic(reason), _) | (_, Dynamic(reason)) => Dynamic(reason),
            (Assumed, _) | (_, Assumed) => Assumed,
            (Established, Established) => Established,
        }
    }
}

/// A required generic value premise, retained even when no canonical type can
/// be extracted from its expression knowledge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequiredInferencePremise {
    pub term: InferenceTerm,
    pub origin: ConstraintOrigin,
    pub proof: InferenceProofState,
    pub explanation: Option<ExplanationId>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct EdgeId(u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct InferenceSubtypeEdge {
    sub: InferVarId,
    sup: InferVarId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PendingInferenceRowEquation {
    left: InferenceRecord,
    right: InferenceRecord,
    diagnostic_left: InferenceTerm,
    diagnostic_right: InferenceTerm,
}

fn record_term_for_row_solver(record: &InferenceRecord) -> RecordRowTerm<InferenceTerm> {
    RecordRowTerm {
        fields: record
            .fields
            .iter()
            .map(|field| RecordRowField {
                key: field.key.clone(),
                ty: field.term.clone(),
                presence: crate::types::row::StructuralMemberPresence::Required,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        tail: match record.tail.clone() {
            InferenceRecordTail::Closed => RecordRowTermTail::Closed,
            InferenceRecordTail::Parameter(parameter) => RecordRowTermTail::Parameter(parameter),
            InferenceRecordTail::Projection(projection) => RecordRowTermTail::Projection(projection),
            InferenceRecordTail::Var(variable) => RecordRowTermTail::Var(variable),
            InferenceRecordTail::Anonymous(rem) => RecordRowTermTail::Anonymous(rem.as_ref().clone()),
        },
    }
}

fn inference_term_contains_row_variable(
    term: &InferenceTerm,
    target: RecordRowVarId,
    row_solver: &RecordRowSolver<InferenceTerm>,
    slots: &[VarSlot],
    visiting: &mut HashSet<InferVarId>,
) -> bool {
    macro_rules! visit {
        ($nested:expr) => {
            inference_term_contains_row_variable($nested, target, row_solver, slots, visiting)
        };
    }
    match term {
        InferenceTerm::Var(variable) => {
            let mut representative = *variable;
            while let Some(slot) = slots.get(representative.index()) {
                if slot.parent == representative {
                    break;
                }
                representative = slot.parent;
            }
            if !visiting.insert(representative) {
                return false;
            }
            let contains = slots
                .get(representative.index())
                .and_then(|slot| slot.deferred_term.as_ref())
                .or_else(|| slots.get(variable.index()).and_then(|slot| slot.deferred_term.as_ref()))
                .is_some_and(|nested| visit!(nested));
            visiting.remove(&representative);
            contains
        }
        InferenceTerm::Applied { origin, arguments } => {
            visit!(origin)
                || arguments
                    .iter()
                    .any(|argument| inference_static_argument_contains_row_variable(argument, target, row_solver, slots, visiting))
        }
        InferenceTerm::StaticData { arguments, .. } => arguments
            .iter()
            .any(|argument| inference_static_argument_contains_row_variable(argument, target, row_solver, slots, visiting)),
        InferenceTerm::StaticApplication { arguments, .. } => arguments
            .iter()
            .any(|argument| inference_static_argument_contains_row_variable(argument, target, row_solver, slots, visiting)),
        InferenceTerm::ExactCase { enum_type, .. } => visit!(enum_type),
        InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => members.iter().any(|nested| visit!(nested)),
        InferenceTerm::Tuple(elements) => elements.terms().any(|term| visit!(term)),
        InferenceTerm::Callable(callable) => callable.parameters.iter().any(|parameter| visit!(&parameter.term)) || visit!(&callable.return_type),
        InferenceTerm::Record(record) => inference_record_contains_row_variable(record, target, row_solver, slots, visiting),
        InferenceTerm::Family(family) => family.iter().any(|member| visit!(&member.term)),
        InferenceTerm::AssociatedProjection { subject, trait_ref, .. } => visit!(subject) || trait_ref.arguments.iter().any(|nested| visit!(nested)),
        InferenceTerm::TypeMemberProjection { subject, arguments, .. } => {
            let subject_contains = match subject {
                InferenceProjectionSubject::Type(term) => visit!(term),
                InferenceProjectionSubject::RecordRow(row) => inference_record_contains_row_variable(row, target, row_solver, slots, visiting),
            };
            subject_contains
                || arguments.iter().any(|argument| match argument {
                    InferenceTypeMemberArgument::Type(term) => visit!(term),
                    InferenceTypeMemberArgument::Const(_) => false,
                    InferenceTypeMemberArgument::RecordRow(row) => inference_record_contains_row_variable(row, target, row_solver, slots, visiting),
                })
        }
        InferenceTerm::TypePack(elements) => elements.iter().any(|nested| visit!(nested)),
        InferenceTerm::OpenTypePack { fixed, remainder } => fixed.iter().any(|nested| visit!(nested)) || remainder.term().is_some_and(|nested| visit!(nested)),
        InferenceTerm::LabeledTypePack(elements) => elements.iter().any(|element| visit!(&element.term)),
        InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
            fixed.iter().any(|element| visit!(&element.term)) || remainder.term().is_some_and(|nested| visit!(nested))
        }
        InferenceTerm::CompleteTypePack { positionals, labeled } => visit!(positionals) || visit!(labeled),
        InferenceTerm::TypePackConcat(segments) | InferenceTerm::LabeledTypePackConcat(segments) => segments.iter().any(|nested| visit!(nested)),
        InferenceTerm::TupleFromPacks { positionals, labeled } => visit!(positionals) || visit!(labeled),
        InferenceTerm::PackFromPacks { positionals, labeled } => visit!(positionals) || visit!(labeled),
        InferenceTerm::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => visit!(positionals) || visit!(labeled) || visit!(return_type),
        InferenceTerm::PackProjection { subject, .. } => visit!(subject),
        InferenceTerm::Canonical(_) | InferenceTerm::Rigid(_) => false,
    }
}

fn inference_static_argument_contains_row_variable(
    argument: &InferenceStaticArgument,
    target: RecordRowVarId,
    row_solver: &RecordRowSolver<InferenceTerm>,
    slots: &[VarSlot],
    visiting: &mut HashSet<InferVarId>,
) -> bool {
    match argument {
        InferenceStaticArgument::Term(term) => inference_term_contains_row_variable(term, target, row_solver, slots, visiting),
        InferenceStaticArgument::RecordRow(record) => inference_record_contains_row_variable(record, target, row_solver, slots, visiting),
        InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => false,
    }
}

fn inference_record_contains_row_variable(
    record: &InferenceRecord,
    target: RecordRowVarId,
    row_solver: &RecordRowSolver<InferenceTerm>,
    slots: &[VarSlot],
    visiting: &mut HashSet<InferVarId>,
) -> bool {
    let normalized = row_solver.normalize_term(&record_term_for_row_solver(record));
    matches!(normalized.tail, RecordRowTermTail::Var(variable) if variable == target)
        || normalized
            .fields
            .iter()
            .any(|field| inference_term_contains_row_variable(&field.ty, target, row_solver, slots, visiting))
}

/// Kind of constraint relation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceRelation {
    Equivalent(InferenceTerm, InferenceTerm),
    Subtype(InferenceTerm, InferenceTerm),
}

/// The origin of an inference constraint for causality and explanation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConstraintOrigin {
    DataExpansionArgument {
        call: ExpressionId,
        argument: SourceRange,
        parameter: TypeParameterId,
    },
    Argument {
        call: ExpressionId,
        argument: ExpressionId,
        parameter_index: u16,
    },
    RestLane {
        call: ExpressionId,
        parameter_index: u16,
    },
    ExpectedResult {
        expression: ExpressionId,
    },
    BlockParameter {
        block: ExpressionId,
        parameter_index: u16,
    },
    BlockResult {
        block: ExpressionId,
    },
    CollectionElement {
        literal: ExpressionId,
    },
    GenericWhere {
        callable: CallableId,
        constraint_index: u16,
    },
    Explicit,
}

/// Semantic role of a constraint. Selection narrows candidates; admissibility
/// and declaration restrictions validate a selected candidate without creating
/// value evidence by themselves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InferenceConstraintRole {
    ValueSelection,
    ContextSelection,
    ExactSemanticSelection,
    DeclarationRestriction,
}

/// Structured constraint tracked in an inference session.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceConstraint {
    pub relation: InferenceRelation,
    pub origin: ConstraintOrigin,
    pub explanation: Option<ExplanationId>,
    pub support: Option<InferenceSupport>,
    pub role: InferenceConstraintRole,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceSolution {
    pub substitutions: HashMap<InferVarId, TypeId>,
    pub value_substitutions: HashMap<InferVarId, crate::static_value::StaticValueId>,
    pub support: HashMap<InferVarId, InferenceSupport>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnderconstrainedInference {
    pub unsolved_vars: Vec<InferVarId>,
}

/// Structured failure while turning a solver term into a canonical type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceMaterializationFailure {
    Unsolved(UnderconstrainedInference),
    Rigid(RigidTypeVariableId),
    TypeApplication(TypeApplicationError),
    InvalidExactCase,
    UnsupportedDomain,
    Pack(crate::types::store::PackFormationError),
    InternalInvariant,
}

impl From<UnderconstrainedInference> for InferenceMaterializationFailure {
    fn from(value: UnderconstrainedInference) -> Self {
        Self::Unsolved(value)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceConflict {
    /// Deterministic bounded causal constraint set. The legacy single index is
    /// retained during v1 migration for callers that only need the failing edge.
    pub constraint_indices: Box<[u32]>,
    pub constraint_index: Option<u32>,
    pub origin: Option<ConstraintOrigin>,
    pub failure: InferenceFailureReason,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SolveEffect {
    Unchanged,
    Changed,
}

enum SubtypeTermError {
    Failure(InferenceFailureReason),
    Outcome(Box<InferenceOutcome>),
}

impl From<InferenceFailureReason> for SubtypeTermError {
    fn from(failure: InferenceFailureReason) -> Self {
        Self::Failure(failure)
    }
}

/// A required relation that could not yet be proved or refuted because a
/// non-injective projection remained symbolic.
///
/// Residual obligations are retried by the existing inference fixed point
/// after substitutions and projection normalization. They are never used to
/// infer projection subjects backwards.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidualInferenceObligation {
    pub constraint_index: u32,
    pub relation: InferenceRelation,
    pub origin: ConstraintOrigin,
}

impl SolveEffect {
    fn is_changed(self) -> bool {
        matches!(self, Self::Changed)
    }
}

/// Outcome of solving an inference session.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceOutcome {
    Solved(InferenceSolution),
    Underconstrained(UnderconstrainedInference),
    Ambiguous(AmbiguousInference),
    Conflicting(InferenceConflict),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(InferenceFailureReason),
}

/// One admissible substitution in a finite ambiguity product.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceCandidate {
    pub variable: InferVarId,
    pub ty: TypeId,
}

/// A finite set of incomparable substitutions that all satisfy inference constraints.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmbiguousInference {
    pub variables: Box<[InferVarId]>,
    pub candidates: Box<[InferenceCandidate]>,
    pub constraint_indices: Box<[u32]>,
}

impl InferenceOutcome {
    pub fn is_solved(&self) -> bool {
        matches!(self, Self::Solved(_))
    }
}

use crate::types::parameter::{GenericSignature, TypeTerm};

/// Solver-local inference session.
#[derive(Clone, Debug)]
pub struct InferenceSession {
    slots: Vec<VarSlot>,
    constraints: Vec<InferenceConstraint>,
    required_premises: Vec<RequiredInferencePremise>,
    subtype_edges: Vec<InferenceSubtypeEdge>,
    next_var_index: u32,
    frames: Vec<InferenceFrame>,
    root_frame: Option<InferenceFrameId>,
    next_frame_index: u32,
    /// Non-owning access for structural term traversal and materialization.
    /// `InferenceCoordinator` owns the row solver alongside this session.
    row_solver: Weak<RefCell<RecordRowSolver<InferenceTerm>>>,
    pending_row_equations: Vec<PendingInferenceRowEquation>,
    queued_row_equations: Vec<PendingInferenceRowEquation>,
    /// Mandatory constraints that are currently neither proven nor refuted.
    /// The key is the stable index in `constraints`.
    residual_obligations: HashMap<u32, ResidualInferenceObligation>,
    /// Declaration equalities discharged by exact lexical generic evidence.
    /// These remain in the stable constraint list but must not be re-deferred
    /// when a shared inference session propagates again.
    lexically_proven_constraints: HashMap<u32, GenericEquivalenceProof>,
    /// Constraint currently being evaluated. Projection unification uses this
    /// only to attach a residual proof obligation to its owning relation.
    active_constraint_index: Option<u32>,
    /// Dirty-constraint worklist (`SCO-001`) and watcher indices.
    dirty_constraints: VecDeque<u32>,
    in_dirty_queue: Vec<bool>,
    dirty_var_terms: BTreeSet<InferVarId>,
    dirty_bound_vars: BTreeSet<InferVarId>,
    edges_out: HashMap<InferVarId, Vec<EdgeId>>,
    edges_in: HashMap<InferVarId, Vec<EdgeId>>,
    edge_pairs: HashSet<(InferVarId, InferVarId)>,
    dirty_edges: BTreeSet<EdgeId>,
}

impl Default for InferenceSession {
    fn default() -> Self {
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericInferenceSessions, 1);
        Self {
            slots: Vec::new(),
            constraints: Vec::new(),
            required_premises: Vec::new(),
            subtype_edges: Vec::new(),
            next_var_index: 0,
            frames: Vec::new(),
            root_frame: None,
            next_frame_index: 0,
            row_solver: Weak::new(),
            pending_row_equations: Vec::new(),
            queued_row_equations: Vec::new(),
            residual_obligations: HashMap::new(),
            lexically_proven_constraints: HashMap::new(),
            active_constraint_index: None,
            dirty_constraints: VecDeque::new(),
            in_dirty_queue: Vec::new(),
            dirty_var_terms: BTreeSet::new(),
            dirty_bound_vars: BTreeSet::new(),
            edges_out: HashMap::new(),
            edges_in: HashMap::new(),
            edge_pairs: HashSet::new(),
            dirty_edges: BTreeSet::new(),
        }
    }
}

#[derive(Clone, Debug)]
struct CanonicalConstructorView {
    actual: TypeId,
    origin: TypeId,
    arguments: Box<[TypeId]>,
    origin_kind: KindId,
}

impl InferenceSession {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the currently unresolved mandatory inference obligations.
    ///
    /// This is primarily useful for diagnostics and law-level solver tests;
    /// callers must not treat a residual as a solved relation.
    pub fn residual_obligations(&self) -> Vec<ResidualInferenceObligation> {
        let mut obligations = self.residual_obligations.values().cloned().collect::<Vec<_>>();
        obligations.sort_by_key(|obligation| obligation.constraint_index);
        obligations
    }

    /// Discharges one residual generic equality only after its owner has
    /// proved the exact materialized relation from lexical generic evidence.
    /// The proof is retained so later propagation cannot re-defer it.
    pub(crate) fn discharge_residual_equivalence_with_lexical_proof(
        &mut self,
        constraint_index: u32,
        expected_relation: &InferenceRelation,
        proof: GenericEquivalenceProof,
    ) -> bool {
        if !proof.is_proven() || !matches!(expected_relation, InferenceRelation::Equivalent(_, _)) {
            return false;
        }
        let Some(obligation) = self.residual_obligations.get(&constraint_index) else {
            return false;
        };
        if obligation.relation != *expected_relation || !matches!(obligation.origin, ConstraintOrigin::GenericWhere { .. }) {
            return false;
        }
        let Some(constraint) = self.constraints.get(constraint_index as usize) else {
            return false;
        };
        if constraint.relation != *expected_relation || constraint.origin != obligation.origin {
            return false;
        }

        self.lexically_proven_constraints.insert(constraint_index, proof);
        self.residual_obligations.remove(&constraint_index);
        true
    }

    /// Stable append-only constraint position for application-local readiness.
    pub(crate) fn constraint_count(&self) -> u32 {
        self.constraints.len() as u32
    }

    fn defer_active_constraint(&mut self) {
        let Some(index) = self.active_constraint_index else {
            return;
        };
        let Some(constraint) = self.constraints.get(index as usize).cloned() else {
            return;
        };
        self.residual_obligations.insert(
            index,
            ResidualInferenceObligation {
                constraint_index: index,
                relation: constraint.relation,
                origin: constraint.origin,
            },
        );
    }

    fn residual_blocks_frame(&self, frame: InferenceFrameId) -> bool {
        self.residual_obligations.values().any(|obligation| {
            let terms = match &obligation.relation {
                InferenceRelation::Equivalent(left, right) | InferenceRelation::Subtype(left, right) => [left, right],
            };
            let mut contains_variable = false;
            for term in terms {
                for variable in self.term_variables(term) {
                    contains_variable = true;
                    if self.slot(variable).is_some_and(|slot| slot.frame == frame) {
                        return true;
                    }
                }
            }
            // A closed symbolic projection relation has no inference variable
            // to attribute to a child frame. It is owned by the root proof.
            !contains_variable && self.root_frame == Some(frame)
        })
    }

    fn enqueue_row_equation(
        &mut self,
        left: &InferenceRecord,
        right: &InferenceRecord,
        diagnostic_left: &InferenceTerm,
        diagnostic_right: &InferenceTerm,
    ) -> SolveEffect {
        let equation = PendingInferenceRowEquation {
            left: left.clone(),
            right: right.clone(),
            diagnostic_left: diagnostic_left.clone(),
            diagnostic_right: diagnostic_right.clone(),
        };
        if self
            .queued_row_equations
            .iter()
            .any(|queued| queued.left == equation.left && queued.right == equation.right)
        {
            return SolveEffect::Unchanged;
        }
        self.queued_row_equations.push(equation.clone());
        self.pending_row_equations.push(equation);
        SolveEffect::Changed
    }

    pub(crate) fn enqueue_record_row_equation(&mut self, left: &InferenceRecord, right: &InferenceRecord) -> SolveEffect {
        let diagnostic_left = InferenceTerm::Record(left.clone());
        let diagnostic_right = InferenceTerm::Record(right.clone());
        self.enqueue_row_equation(left, right, &diagnostic_left, &diagnostic_right)
    }

    fn take_pending_row_equations(&mut self) -> Vec<PendingInferenceRowEquation> {
        std::mem::take(&mut self.pending_row_equations)
    }

    /// Returns the root application frame, creating it for standalone callers
    /// that use an inference session without a [`super::context::CheckingContext`].
    pub fn root_frame(&mut self) -> InferenceFrameId {
        if let Some(frame) = self.root_frame {
            return frame;
        }
        let frame = self.begin_frame(None);
        self.root_frame = Some(frame);
        frame
    }

    /// Begins a nested application frame in this session's variable space.
    pub fn begin_frame(&mut self, parent: Option<InferenceFrameId>) -> InferenceFrameId {
        let frame = InferenceFrameId(self.next_frame_index);
        self.next_frame_index = self.next_frame_index.saturating_add(1);
        self.frames.push(InferenceFrame { parent, closed: false });
        frame
    }

    /// Marks an application frame closed after its result has been consumed.
    /// Variables remain in the graph until the owning query context is dropped.
    pub(crate) fn close_frame(&mut self, frame: InferenceFrameId) {
        let index = frame.0 as usize;
        if let Some(metadata) = self.frames.get_mut(index) {
            metadata.closed = true;
        }
    }

    pub(crate) fn frame_is_closed(&self, frame: InferenceFrameId) -> bool {
        self.frames.get(frame.0 as usize).is_some_and(|metadata| metadata.closed)
    }

    pub(crate) fn frame_parent(&self, frame: InferenceFrameId) -> Option<InferenceFrameId> {
        self.frames.get(frame.0 as usize).and_then(|metadata| metadata.parent)
    }

    /// Allocates a fresh inference variable with the given kind.
    pub fn fresh_variable(&mut self, kind: KindId) -> InferVarId {
        let frame = self.root_frame();
        self.fresh_variable_in_frame(frame, kind)
    }

    /// Allocates an inference variable with explicit value support.
    pub fn fresh_variable_with_support(&mut self, kind: KindId, support: Option<InferenceSupport>) -> InferVarId {
        let frame = self.root_frame();
        self.fresh_variable_with_support_in_frame(frame, kind, support)
    }

    pub fn fresh_variable_in_frame(&mut self, frame: InferenceFrameId, kind: KindId) -> InferVarId {
        self.fresh_variable_with_support_in_frame(frame, kind, None)
    }

    #[inline]
    fn slot(&self, id: InferVarId) -> Option<&VarSlot> {
        self.slots.get(id.index())
    }

    #[inline]
    fn slot_mut(&mut self, id: InferVarId) -> Option<&mut VarSlot> {
        self.slots.get_mut(id.index())
    }

    pub(crate) fn fresh_variable_with_support_in_frame(&mut self, frame: InferenceFrameId, kind: KindId, support: Option<InferenceSupport>) -> InferVarId {
        let var = InferVarId::from_index(self.next_var_index as usize);
        self.next_var_index += 1;
        self.slots.push(VarSlot::new(var, frame, kind, support));
        var
    }

    /// Finds the canonical representative variable for `v`.
    pub fn find_var(&self, mut v: InferVarId) -> InferVarId {
        while let Some(slot) = self.slot(v) {
            if slot.parent == v {
                break;
            }
            v = slot.parent;
        }
        v
    }

    /// Returns whether `variable` is the unsolved representative of `kind`.
    /// Lane matching uses this to distinguish a whole-lane target from a
    /// structured lane that merely contains ordinary generic variables.
    pub fn variable_has_kind(&self, variable: InferVarId, kind: KindId) -> bool {
        self.slot_by_representative(variable)
            .is_some_and(|slot| slot.kind == kind && matches!(slot.state, InferVarState::Unsolved))
    }

    pub fn solved_type_for(&self, solution: &InferenceSolution, variable: InferVarId) -> Option<TypeId> {
        solution.substitutions.get(&self.find_var(variable)).copied()
    }

    pub fn solved_value_for(&self, solution: &InferenceSolution, variable: InferVarId) -> Option<crate::static_value::StaticValueId> {
        solution.value_substitutions.get(&self.find_var(variable)).copied()
    }

    pub fn solved_value_for_var(&self, variable: InferVarId) -> Option<crate::static_value::StaticValueId> {
        self.slot(self.find_var(variable)).and_then(|slot| slot.value_substitution)
    }

    fn enqueue_constraint(&mut self, index: u32) {
        let idx = index as usize;
        if idx >= self.in_dirty_queue.len() {
            self.in_dirty_queue.resize(idx + 1, false);
        }
        if !self.in_dirty_queue[idx] {
            self.in_dirty_queue[idx] = true;
            self.dirty_constraints.push_back(index);
        }
    }

    fn push_constraint(&mut self, constraint: InferenceConstraint) {
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericInferenceConstraintsGenerated, 1);
        let index = self.constraints.len() as u32;
        let terms = match &constraint.relation {
            InferenceRelation::Equivalent(left, right) | InferenceRelation::Subtype(left, right) => [left, right],
        };
        for term in terms {
            for variable in self.term_variables(term) {
                let rep = self.find_var(variable);
                if let Some(slot) = self.slot_mut(rep) {
                    if slot.watchers.last() != Some(&index) && !slot.watchers.contains(&index) {
                        slot.watchers.push(index);
                    }
                }
            }
        }
        self.constraints.push(constraint);
        self.enqueue_constraint(index);
    }

    fn enqueue_edge(&mut self, edge_id: EdgeId) {
        if self.dirty_edges.insert(edge_id) {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceEdgeQueuePushes, 1);
        } else {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceEdgeDedupSkips, 1);
        }
    }

    fn enqueue_outgoing_edges(&mut self, rep: InferVarId) {
        if let Some(list) = self.edges_out.get(&rep) {
            for &edge_id in list {
                if self.dirty_edges.insert(edge_id) {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceEdgeQueuePushes, 1);
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceEdgeDedupSkips, 1);
                }
            }
        }
    }

    fn enqueue_incoming_edges(&mut self, rep: InferVarId) {
        if let Some(list) = self.edges_in.get(&rep) {
            for &edge_id in list {
                if self.dirty_edges.insert(edge_id) {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceEdgeQueuePushes, 1);
                } else {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceEdgeDedupSkips, 1);
                }
            }
        }
    }

    fn enqueue_incident_edges(&mut self, rep: InferVarId) {
        self.enqueue_outgoing_edges(rep);
        self.enqueue_incoming_edges(rep);
    }

    fn wake_variable(&mut self, var: InferVarId) {
        let rep = self.find_var(var);
        self.dirty_bound_vars.insert(rep);
        self.enqueue_incident_edges(rep);
        if let Some(watchers) = self.slot(rep).map(|slot| slot.watchers.clone()) {
            for idx in watchers {
                let was_queued = self.in_dirty_queue.get(idx as usize).copied().unwrap_or(false);
                if !was_queued {
                    #[cfg(feature = "perf-observability")]
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericInferenceConstraintsRequeued, 1);
                    self.enqueue_constraint(idx);
                }
            }
        }
        if let Some(term_owners) = self.slot(rep).map(|slot| slot.term_watchers.clone()) {
            for owner in term_owners {
                let owner_rep = self.find_var(owner);
                self.dirty_var_terms.insert(owner_rep);
            }
        }
    }

    /// Adds a constraint to the session.
    pub fn add_constraint(&mut self, relation: InferenceRelation, origin: ConstraintOrigin, explanation: Option<ExplanationId>) {
        let role = Self::role_for_origin(&origin);
        self.push_constraint(InferenceConstraint {
            relation,
            origin,
            explanation,
            support: None,
            role,
        });
    }

    /// Adds a relation with explicit selection/admissibility provenance.
    pub fn add_constraint_with_role(
        &mut self,
        relation: InferenceRelation,
        origin: ConstraintOrigin,
        explanation: Option<ExplanationId>,
        role: InferenceConstraintRole,
    ) {
        self.push_constraint(InferenceConstraint {
            relation,
            origin,
            explanation,
            support: None,
            role,
        });
    }

    /// Adds a constraint and records value support for any variables it reaches.
    pub fn add_constraint_with_support(
        &mut self,
        relation: InferenceRelation,
        origin: ConstraintOrigin,
        explanation: Option<ExplanationId>,
        support: InferenceSupport,
    ) {
        let role = Self::role_for_origin(&origin);
        self.record_relation_support(&relation, support);
        self.push_constraint(InferenceConstraint {
            relation,
            origin,
            explanation,
            support: Some(support),
            role,
        });
    }

    fn role_for_origin(origin: &ConstraintOrigin) -> InferenceConstraintRole {
        match origin {
            ConstraintOrigin::ExpectedResult { .. } => InferenceConstraintRole::ContextSelection,
            ConstraintOrigin::GenericWhere { .. } => InferenceConstraintRole::DeclarationRestriction,
            ConstraintOrigin::Explicit => InferenceConstraintRole::ExactSemanticSelection,
            ConstraintOrigin::Argument { .. }
            | ConstraintOrigin::RestLane { .. }
            | ConstraintOrigin::DataExpansionArgument { .. }
            | ConstraintOrigin::BlockParameter { .. }
            | ConstraintOrigin::BlockResult { .. }
            | ConstraintOrigin::CollectionElement { .. } => InferenceConstraintRole::ValueSelection,
        }
    }

    /// Records one generic argument as a proof premise before any type-id
    /// filtering occurs.
    pub fn record_required_premise(&mut self, term: &InferenceTerm, origin: ConstraintOrigin, knowledge: &TypeKnowledge, explanation: Option<ExplanationId>) {
        let proof = InferenceProofState::from_knowledge(knowledge);
        self.record_term_proof_state(term, proof.clone());
        self.required_premises.push(RequiredInferencePremise {
            term: term.clone(),
            origin,
            proof,
            explanation,
        });
    }

    /// Records that an expected type selected the variables in `term`.
    /// Contextual selection is weaker than value evidence, but it must still
    /// make an otherwise solvable result publishable. Existing unknown or
    /// dynamic premises remain weakest through the proof-state meet.
    pub fn record_context_selection(&mut self, term: &InferenceTerm) {
        self.record_term_proof_state(term, InferenceProofState::Assumed);
    }

    /// Records that `term` was selected by a derivation from other inference
    /// premises (for example the unique conformance contribution matching an
    /// already-proven subject). The selection is exactly as strong as `proof`,
    /// the proof state of the premises it was derived from.
    pub fn record_derived_selection(&mut self, term: &InferenceTerm, proof: InferenceProofState) {
        self.record_term_proof_state(term, proof);
    }

    /// Returns proof state for all inference variables occurring in a term.
    pub fn proof_state_for_term(&self, term: &InferenceTerm) -> InferenceProofState {
        let mut variables = self.term_variables(term).into_iter();
        let Some(first) = variables.next() else {
            return InferenceProofState::Established;
        };
        let mut proof = self
            .slot_by_representative(first)
            .and_then(|variable| variable.proof.clone())
            .unwrap_or(InferenceProofState::Unknown(UnknownReason::UnderconstrainedTypeVariable));
        for variable in variables {
            let current = self
                .slot_by_representative(variable)
                .and_then(|candidate| candidate.proof.clone())
                .unwrap_or(InferenceProofState::Unknown(UnknownReason::UnderconstrainedTypeVariable));
            proof = proof.meet(current);
        }
        proof
    }

    pub fn projected_parameters_for_term(
        &self,
        store: &TypeStore,
        term: &InferenceTerm,
        parameters: &HashMap<TypeParameterId, InferenceTerm>,
    ) -> Vec<TypeParameterId> {
        let variables = self.term_variables(term);
        let mut result: Vec<_> = parameters
            .iter()
            .filter_map(|(parameter, mapped)| match mapped {
                InferenceTerm::Var(variable) if variables.contains(&self.find_var(*variable)) => Some(*parameter),
                _ => None,
            })
            .collect();
        // Sort by canonical owner + declaration index, not session-local
        // arena order, so cold and incremental explanation graphs stay identical.
        result.sort_by_key(|parameter| {
            let data = store.type_parameter(*parameter);
            (&data.owner, data.index)
        });
        result
    }

    pub fn constraint_explanation_roots(&self, indices: &[u32]) -> Vec<ExplanationId> {
        let mut roots = indices
            .iter()
            .filter_map(|index| self.constraints.get(*index as usize).and_then(|constraint| constraint.explanation))
            .collect::<Vec<_>>();
        roots.sort_by_key(|id| id.0);
        roots.dedup();
        roots
    }

    pub fn constraint_origin(&self, index: u32) -> Option<&ConstraintOrigin> {
        self.constraints.get(index as usize).map(|constraint| &constraint.origin)
    }

    pub fn constraint_role(&self, index: u32) -> Option<InferenceConstraintRole> {
        self.constraints.get(index as usize).map(|constraint| constraint.role)
    }

    pub fn parameter_for_variable(&self, variable: InferVarId, parameters: &HashMap<TypeParameterId, InferenceTerm>) -> Option<TypeParameterId> {
        let representative = self.find_var(variable);
        let mut candidates = parameters
            .iter()
            .filter_map(|(parameter, term)| match term {
                InferenceTerm::Var(candidate) if self.find_var(*candidate) == representative => Some(*parameter),
                _ => None,
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|parameter| parameter.index());
        candidates.into_iter().next()
    }

    pub fn all_constraint_explanation_roots(&self) -> Vec<ExplanationId> {
        let mut roots = self.constraints.iter().filter_map(|constraint| constraint.explanation).collect::<Vec<_>>();
        roots.sort_by_key(|id| id.0);
        roots.dedup();
        roots
    }

    pub fn projected_solution(
        &mut self,
        parameter: TypeParameterId,
        parameters: &HashMap<TypeParameterId, InferenceTerm>,
        store: &mut TypeStore,
    ) -> Option<TypeId> {
        let term = parameters.get(&parameter)?;
        self.materialize(term, store).ok()
    }

    pub fn projected_static_argument(
        &mut self,
        parameter: TypeParameterId,
        parameters: &HashMap<TypeParameterId, InferenceTerm>,
        store: &mut TypeStore,
    ) -> Option<crate::types::store::StaticArgument> {
        let term = parameters.get(&parameter)?;
        self.materialize_static_argument(&InferenceStaticArgument::Term(term.clone()), store).ok()
    }

    fn slot_by_representative(&self, variable: InferVarId) -> Option<&VarSlot> {
        let representative = self.find_var(variable);
        self.slot(representative)
    }

    /// Instantiates fresh inference variables for each generic parameter in `generic_sig`.
    pub fn instantiate_generic_signature(&mut self, generic_sig: &GenericSignature, store: &TypeStore) -> HashMap<TypeParameterId, InferenceTerm> {
        let frame = self.root_frame();
        self.instantiate_generic_signature_in_frame(generic_sig, store, frame)
    }

    pub(crate) fn instantiate_generic_signature_in_frame(
        &mut self,
        generic_sig: &GenericSignature,
        store: &TypeStore,
        frame: InferenceFrameId,
    ) -> HashMap<TypeParameterId, InferenceTerm> {
        self.instantiate_generic_signature_in_frame_excluding(generic_sig, store, frame, &HashSet::new())
    }

    pub(crate) fn instantiate_generic_signature_in_frame_excluding(
        &mut self,
        generic_sig: &GenericSignature,
        store: &TypeStore,
        frame: InferenceFrameId,
        excluded: &HashSet<TypeParameterId>,
    ) -> HashMap<TypeParameterId, InferenceTerm> {
        let mut map = HashMap::new();
        for &param in &generic_sig.parameters {
            if !excluded.contains(&param) && store.type_parameter(param).kind != KindId::RECORD_ROW {
                let var = self.fresh_variable_in_frame(frame, store.type_parameter(param).kind);
                map.insert(param, InferenceTerm::Var(var));
            }
        }
        map
    }

    /// Converts a canonical `TypeId` to an `InferenceTerm`, replacing generic parameters with their instantiated inference terms.
    pub fn type_id_to_inference(&self, ty: TypeId, subst: &HashMap<TypeParameterId, InferenceTerm>, store: &TypeStore) -> InferenceTerm {
        match store.get(ty) {
            TypeData::Parameter(p) => {
                if let Some(t) = subst.get(p) {
                    t.clone()
                } else {
                    InferenceTerm::Canonical(ty)
                }
            }
            TypeData::Applied { origin, arguments } => {
                let orig_term = self.type_id_to_inference(*origin, subst, store);
                let row_subst = HashMap::new();
                let arg_terms = arguments
                    .iter()
                    .map(|argument| self.static_argument_to_inference_with_rows(argument, subst, &row_subst, store))
                    .collect::<Vec<_>>();
                InferenceTerm::Applied {
                    origin: Box::new(orig_term),
                    arguments: arg_terms.into_boxed_slice(),
                }
            }
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                let row_subst = HashMap::new();
                let argument_terms = arguments
                    .iter()
                    .map(|argument| self.static_argument_to_inference_with_rows(argument, subst, &row_subst, store))
                    .collect::<Vec<_>>();
                InferenceTerm::StaticApplication {
                    definition: definition.clone(),
                    arguments: argument_terms.into_boxed_slice(),
                    result_kind: *result_kind,
                }
            }
            TypeData::StaticData(term) => {
                let arguments = term
                    .arguments
                    .iter()
                    .map(|argument| self.static_argument_to_inference_with_rows(argument, subst, &HashMap::new(), store))
                    .collect::<Vec<_>>();
                InferenceTerm::StaticData {
                    domain: term.domain,
                    constructor: term.constructor,
                    arguments: arguments.into_boxed_slice(),
                }
            }
            TypeData::ExactCase { variant, enum_type } => {
                let enum_term = self.type_id_to_inference(*enum_type, subst, store);
                InferenceTerm::ExactCase {
                    variant: *variant,
                    enum_type: Box::new(enum_term),
                }
            }
            TypeData::Union(members) => {
                let member_terms: Vec<InferenceTerm> = members.iter().map(|&m| self.type_id_to_inference(m, subst, store)).collect();
                InferenceTerm::Union(member_terms.into_boxed_slice())
            }
            TypeData::Intersection(members) => {
                let member_terms: Vec<InferenceTerm> = members.iter().map(|&m| self.type_id_to_inference(m, subst, store)).collect();
                InferenceTerm::Intersection(member_terms.into_boxed_slice())
            }
            TypeData::Unit => InferenceTerm::Tuple(InferenceTupleShape::closed(Box::new([]))),
            TypeData::Tuple(shape) => InferenceTerm::Tuple(InferenceTupleShape::from_canonical(shape, |ty| self.type_id_to_inference(ty, subst, store))),
            TypeData::Callable(c) => {
                let param_terms: Vec<InferenceCallableParameter> = c
                    .parameters
                    .iter()
                    .map(|p| InferenceCallableParameter {
                        label: p.label.clone(),
                        term: self.type_id_to_inference(p.ty, subst, store),
                        rest: p.rest,
                        rest_value: p.rest_value,
                    })
                    .collect();
                let ret_term = self.type_id_to_inference(c.return_type, subst, store);
                InferenceTerm::Callable(InferenceCallable {
                    parameters: param_terms.into_boxed_slice(),
                    return_type: Box::new(ret_term),
                })
            }
            TypeData::Record(row_id) => {
                let row = store.record_row(*row_id);
                InferenceTerm::Record(InferenceRecord {
                    fields: row
                        .fields
                        .iter()
                        .map(|field| InferenceRecordField {
                            key: field.key.clone(),
                            term: self.type_id_to_inference(field.ty, subst, store),
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    tail: match row.tail {
                        RecordRowTail::Closed => InferenceRecordTail::Closed,
                        RecordRowTail::Parameter(parameter) => InferenceRecordTail::Parameter(parameter),
                        RecordRowTail::Projection(proj) => InferenceRecordTail::Projection(proj),
                        RecordRowTail::Anonymous(rem) => InferenceRecordTail::Anonymous(Box::new(rem.map(InferenceTerm::Canonical))),
                    },
                })
            }
            TypeData::Family(family_id) => InferenceTerm::Family(
                store
                    .get_family(*family_id)
                    .members
                    .iter()
                    .map(|member| InferenceFamilyMember {
                        operation: member.operation.clone(),
                        member_kind: member.member_kind,
                        term: self.type_id_to_inference(member.ty, subst, store),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::AssociatedProjection(proj) => InferenceTerm::AssociatedProjection {
                subject: Box::new(self.type_id_to_inference(proj.subject, subst, store)),
                trait_ref: InferenceTraitRef {
                    declaration: proj.trait_ref.declaration.clone(),
                    arguments: proj
                        .trait_ref
                        .arguments
                        .iter()
                        .map(|&arg| self.type_id_to_inference(arg, subst, store))
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                },
                requirement: proj.requirement.clone(),
            },
            TypeData::TypePack(elements) => InferenceTerm::TypePack(
                elements
                    .iter()
                    .map(|&elem| self.type_id_to_inference(elem, subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::OpenTypePack { fixed, remainder } => InferenceTerm::OpenTypePack {
                fixed: fixed
                    .iter()
                    .map(|&elem| self.type_id_to_inference(elem, subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                remainder: InferenceTupleRemainder::from_canonical(*remainder, |ty| self.type_id_to_inference(ty, subst, store)),
            },
            TypeData::LabeledTypePack(elements) => InferenceTerm::LabeledTypePack(
                elements
                    .iter()
                    .map(|elem| InferenceLabeledTypePackElement {
                        label: elem.label.clone(),
                        term: self.type_id_to_inference(elem.element, subst, store),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::OpenLabeledTypePack { fixed, remainder } => InferenceTerm::OpenLabeledTypePack {
                fixed: fixed
                    .iter()
                    .map(|elem| InferenceLabeledTypePackElement {
                        label: elem.label.clone(),
                        term: self.type_id_to_inference(elem.element, subst, store),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                remainder: InferenceTupleRemainder::from_canonical(*remainder, |ty| self.type_id_to_inference(ty, subst, store)),
            },
            TypeData::CompleteTypePack { positionals, labeled } => InferenceTerm::CompleteTypePack {
                positionals: Box::new(self.type_id_to_inference(*positionals, subst, store)),
                labeled: Box::new(self.type_id_to_inference(*labeled, subst, store)),
            },
            TypeData::TypePackConcat(segments) => InferenceTerm::TypePackConcat(
                segments
                    .iter()
                    .map(|&seg| self.type_id_to_inference(seg, subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::LabeledTypePackConcat(segments) => InferenceTerm::LabeledTypePackConcat(
                segments
                    .iter()
                    .map(|&seg| self.type_id_to_inference(seg, subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::TupleFromPacks { positionals, labeled } => InferenceTerm::TupleFromPacks {
                positionals: Box::new(self.type_id_to_inference(*positionals, subst, store)),
                labeled: Box::new(self.type_id_to_inference(*labeled, subst, store)),
            },
            TypeData::PackFromPacks { positionals, labeled } => InferenceTerm::PackFromPacks {
                positionals: Box::new(self.type_id_to_inference(*positionals, subst, store)),
                labeled: Box::new(self.type_id_to_inference(*labeled, subst, store)),
            },
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => InferenceTerm::CallableFromPacks {
                positionals: Box::new(self.type_id_to_inference(*positionals, subst, store)),
                labeled: Box::new(self.type_id_to_inference(*labeled, subst, store)),
                return_type: Box::new(self.type_id_to_inference(*return_type, subst, store)),
            },
            TypeData::TypeMemberProjection(proj) => {
                if let ProjectionSubject::Type(subj_ty) = &proj.subject {
                    if store.kind_of(*subj_ty) == KindId::COMPLETE_TYPE_PACK && proj.arguments.is_empty() {
                        let lane = match proj.selector.name() {
                            "Positionals" => Some(InferencePackProjectionLane::Positionals),
                            "Labeled" => Some(InferencePackProjectionLane::Labeled),
                            "Complete" => Some(InferencePackProjectionLane::Complete),
                            _ => None,
                        };
                        if let Some(lane) = lane
                            && crate::types::store::is_complete_pack_lane_projection(proj, &proj.selector)
                        {
                            return InferenceTerm::PackProjection {
                                subject: Box::new(self.type_id_to_inference(*subj_ty, subst, store)),
                                lane,
                            };
                        }
                    }
                }
                self.type_member_projection_to_inference(proj, store.kind_of(ty), subst, &HashMap::new(), store)
            }
            _ => InferenceTerm::Canonical(ty),
        }
    }

    /// Converts a canonical type while mapping only row parameters owned by
    /// the current generic application into row-domain variables.
    pub fn type_id_to_inference_with_rows(
        &self,
        ty: TypeId,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        row_subst: &HashMap<TypeParameterId, crate::types::row_solver::RecordRowVarId>,
        store: &TypeStore,
    ) -> InferenceTerm {
        match store.get(ty) {
            TypeData::Parameter(parameter) => subst.get(parameter).cloned().unwrap_or(InferenceTerm::Canonical(ty)),
            TypeData::Applied { origin, arguments } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.static_argument_to_inference_with_rows(argument, subst, row_subst, store))
                    .collect::<Vec<_>>();
                InferenceTerm::Applied {
                    origin: Box::new(self.type_id_to_inference_with_rows(*origin, subst, row_subst, store)),
                    arguments: arguments.into_boxed_slice(),
                }
            }
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                let argument_terms = arguments
                    .iter()
                    .map(|argument| self.static_argument_to_inference_with_rows(argument, subst, row_subst, store))
                    .collect::<Vec<_>>();
                InferenceTerm::StaticApplication {
                    definition: definition.clone(),
                    arguments: argument_terms.into_boxed_slice(),
                    result_kind: *result_kind,
                }
            }
            TypeData::StaticData(term) => {
                let arguments = term
                    .arguments
                    .iter()
                    .map(|argument| self.static_argument_to_inference_with_rows(argument, subst, row_subst, store))
                    .collect::<Vec<_>>();
                InferenceTerm::StaticData {
                    domain: term.domain,
                    constructor: term.constructor,
                    arguments: arguments.into_boxed_slice(),
                }
            }
            TypeData::ExactCase { variant, enum_type } => InferenceTerm::ExactCase {
                variant: *variant,
                enum_type: Box::new(self.type_id_to_inference_with_rows(*enum_type, subst, row_subst, store)),
            },
            TypeData::Union(members) => InferenceTerm::Union(
                members
                    .iter()
                    .map(|&member| self.type_id_to_inference_with_rows(member, subst, row_subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::Intersection(members) => InferenceTerm::Intersection(
                members
                    .iter()
                    .map(|&member| self.type_id_to_inference_with_rows(member, subst, row_subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::Unit => InferenceTerm::Tuple(InferenceTupleShape::closed(Box::new([]))),
            TypeData::Tuple(shape) => InferenceTerm::Tuple(InferenceTupleShape::from_canonical(shape, |ty| {
                self.type_id_to_inference_with_rows(ty, subst, row_subst, store)
            })),
            TypeData::Callable(callable) => InferenceTerm::Callable(InferenceCallable {
                parameters: callable
                    .parameters
                    .iter()
                    .map(|parameter| InferenceCallableParameter {
                        label: parameter.label.clone(),
                        term: self.type_id_to_inference_with_rows(parameter.ty, subst, row_subst, store),
                        rest: parameter.rest,
                        rest_value: parameter.rest_value,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                return_type: Box::new(self.type_id_to_inference_with_rows(callable.return_type, subst, row_subst, store)),
            }),
            TypeData::Record(row_id) => {
                let row = store.record_row(*row_id);
                InferenceTerm::Record(InferenceRecord {
                    fields: row
                        .fields
                        .iter()
                        .map(|field| InferenceRecordField {
                            key: field.key.clone(),
                            term: self.type_id_to_inference_with_rows(field.ty, subst, row_subst, store),
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    tail: match row.tail {
                        RecordRowTail::Closed => InferenceRecordTail::Closed,
                        RecordRowTail::Parameter(parameter) => row_subst
                            .get(&parameter)
                            .copied()
                            .map_or(InferenceRecordTail::Parameter(parameter), InferenceRecordTail::Var),
                        RecordRowTail::Projection(proj) => InferenceRecordTail::Projection(proj),
                        RecordRowTail::Anonymous(rem) => {
                            InferenceRecordTail::Anonymous(Box::new(rem.map(|ty| self.type_id_to_inference_with_rows(ty, subst, row_subst, store))))
                        }
                    },
                })
            }
            TypeData::Family(family_id) => InferenceTerm::Family(
                store
                    .get_family(*family_id)
                    .members
                    .iter()
                    .map(|member| InferenceFamilyMember {
                        operation: member.operation.clone(),
                        member_kind: member.member_kind,
                        term: self.type_id_to_inference_with_rows(member.ty, subst, row_subst, store),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::AssociatedProjection(proj) => InferenceTerm::AssociatedProjection {
                subject: Box::new(self.type_id_to_inference_with_rows(proj.subject, subst, row_subst, store)),
                trait_ref: InferenceTraitRef {
                    declaration: proj.trait_ref.declaration.clone(),
                    arguments: proj
                        .trait_ref
                        .arguments
                        .iter()
                        .map(|&arg| self.type_id_to_inference_with_rows(arg, subst, row_subst, store))
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                },
                requirement: proj.requirement.clone(),
            },
            TypeData::TypePack(elements) => InferenceTerm::TypePack(
                elements
                    .iter()
                    .map(|&elem| self.type_id_to_inference_with_rows(elem, subst, row_subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::OpenTypePack { fixed, remainder } => InferenceTerm::OpenTypePack {
                fixed: fixed
                    .iter()
                    .map(|&elem| self.type_id_to_inference_with_rows(elem, subst, row_subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                remainder: InferenceTupleRemainder::from_canonical(*remainder, |ty| self.type_id_to_inference_with_rows(ty, subst, row_subst, store)),
            },
            TypeData::LabeledTypePack(elements) => InferenceTerm::LabeledTypePack(
                elements
                    .iter()
                    .map(|elem| InferenceLabeledTypePackElement {
                        label: elem.label.clone(),
                        term: self.type_id_to_inference_with_rows(elem.element, subst, row_subst, store),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::OpenLabeledTypePack { fixed, remainder } => InferenceTerm::OpenLabeledTypePack {
                fixed: fixed
                    .iter()
                    .map(|elem| InferenceLabeledTypePackElement {
                        label: elem.label.clone(),
                        term: self.type_id_to_inference_with_rows(elem.element, subst, row_subst, store),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                remainder: InferenceTupleRemainder::from_canonical(*remainder, |ty| self.type_id_to_inference_with_rows(ty, subst, row_subst, store)),
            },
            TypeData::CompleteTypePack { positionals, labeled } => InferenceTerm::CompleteTypePack {
                positionals: Box::new(self.type_id_to_inference_with_rows(*positionals, subst, row_subst, store)),
                labeled: Box::new(self.type_id_to_inference_with_rows(*labeled, subst, row_subst, store)),
            },
            TypeData::TypePackConcat(segments) => InferenceTerm::TypePackConcat(
                segments
                    .iter()
                    .map(|&seg| self.type_id_to_inference_with_rows(seg, subst, row_subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::LabeledTypePackConcat(segments) => InferenceTerm::LabeledTypePackConcat(
                segments
                    .iter()
                    .map(|&seg| self.type_id_to_inference_with_rows(seg, subst, row_subst, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::TupleFromPacks { positionals, labeled } => InferenceTerm::TupleFromPacks {
                positionals: Box::new(self.type_id_to_inference_with_rows(*positionals, subst, row_subst, store)),
                labeled: Box::new(self.type_id_to_inference_with_rows(*labeled, subst, row_subst, store)),
            },
            TypeData::PackFromPacks { positionals, labeled } => InferenceTerm::PackFromPacks {
                positionals: Box::new(self.type_id_to_inference_with_rows(*positionals, subst, row_subst, store)),
                labeled: Box::new(self.type_id_to_inference_with_rows(*labeled, subst, row_subst, store)),
            },
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => InferenceTerm::CallableFromPacks {
                positionals: Box::new(self.type_id_to_inference_with_rows(*positionals, subst, row_subst, store)),
                labeled: Box::new(self.type_id_to_inference_with_rows(*labeled, subst, row_subst, store)),
                return_type: Box::new(self.type_id_to_inference_with_rows(*return_type, subst, row_subst, store)),
            },
            TypeData::TypeMemberProjection(proj) => {
                if let ProjectionSubject::Type(subj_ty) = &proj.subject {
                    if store.kind_of(*subj_ty) == KindId::COMPLETE_TYPE_PACK && proj.arguments.is_empty() {
                        let lane = match proj.selector.name() {
                            "Positionals" => Some(InferencePackProjectionLane::Positionals),
                            "Labeled" => Some(InferencePackProjectionLane::Labeled),
                            "Complete" => Some(InferencePackProjectionLane::Complete),
                            _ => None,
                        };
                        if let Some(lane) = lane
                            && crate::types::store::is_complete_pack_lane_projection(proj, &proj.selector)
                        {
                            return InferenceTerm::PackProjection {
                                subject: Box::new(self.type_id_to_inference_with_rows(*subj_ty, subst, row_subst, store)),
                                lane,
                            };
                        }
                    }
                }
                self.type_member_projection_to_inference(proj, store.kind_of(ty), subst, row_subst, store)
            }
            _ => InferenceTerm::Canonical(ty),
        }
    }

    /// Converts a canonical argument `TypeId` into an `InferenceTerm`,
    /// instantiating any unbound declaration-owned generic parameters carried
    /// by an underconstrained `ExactCase` as fresh inference variables in
    /// `frame`.
    ///
    /// Soundness invariant: lexically in-scope generic parameters (from any
    /// enclosing callable, class, impl, trait, or enum declaration) are NEVER
    /// replaced with inference variables.
    pub fn type_id_to_inference_for_argument(
        &mut self,
        ty: TypeId,
        frame: InferenceFrameId,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        is_decl_param_in_scope: &impl Fn(TypeParameterId, &DeclarationId) -> bool,
        store: &TypeStore,
    ) -> InferenceTerm {
        self.type_id_to_inference_for_argument_with_rows(ty, frame, subst, &HashMap::new(), is_decl_param_in_scope, store)
    }

    /// Row-aware counterpart to [`Self::type_id_to_inference_for_argument`].
    pub fn type_id_to_inference_for_argument_with_rows(
        &mut self,
        ty: TypeId,
        frame: InferenceFrameId,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        row_subst: &HashMap<TypeParameterId, RecordRowVarId>,
        is_decl_param_in_scope: &impl Fn(TypeParameterId, &DeclarationId) -> bool,
        store: &TypeStore,
    ) -> InferenceTerm {
        if !Self::type_has_unbound_exact_case(ty, subst, row_subst, is_decl_param_in_scope, store) {
            return self.type_id_to_inference_with_rows(ty, subst, row_subst, store);
        }
        match store.get(ty) {
            TypeData::ExactCase { variant, enum_type } => {
                let enum_decl = store.variant_identity(*variant).owner.clone();
                let owner_params = store.type_parameters_for_owner(&crate::types::parameter::TypeParameterOwner::Declaration(enum_decl.clone()));
                let mut local_subst: Option<HashMap<TypeParameterId, InferenceTerm>> = None;
                for param in owner_params {
                    if subst.contains_key(&param)
                        || row_subst.contains_key(&param)
                        || is_decl_param_in_scope(param, &enum_decl)
                        || !super::associated::type_contains_parameter_matching(store, *enum_type, &|p| p == param)
                    {
                        continue;
                    }
                    let kind = store.type_parameter(param).kind;
                    if kind == KindId::RECORD_ROW {
                        continue;
                    }
                    let var = self.fresh_variable_in_frame(frame, kind);
                    local_subst.get_or_insert_with(|| subst.clone()).insert(param, InferenceTerm::Var(var));
                }
                let active_subst = local_subst.as_ref().unwrap_or(subst);
                let enum_term = self.type_id_to_inference_for_argument_with_rows(*enum_type, frame, active_subst, row_subst, is_decl_param_in_scope, store);
                InferenceTerm::ExactCase {
                    variant: *variant,
                    enum_type: Box::new(enum_term),
                }
            }
            TypeData::Applied { origin, arguments } => {
                let orig_term = self.type_id_to_inference_for_argument_with_rows(*origin, frame, subst, row_subst, is_decl_param_in_scope, store);
                let arg_terms = arguments
                    .iter()
                    .map(|argument| self.static_argument_to_inference_for_argument(argument, frame, subst, row_subst, is_decl_param_in_scope, store))
                    .collect::<Vec<_>>();
                InferenceTerm::Applied {
                    origin: Box::new(orig_term),
                    arguments: arg_terms.into_boxed_slice(),
                }
            }
            TypeData::Union(members) => InferenceTerm::Union(
                members
                    .iter()
                    .map(|&m| self.type_id_to_inference_for_argument_with_rows(m, frame, subst, row_subst, is_decl_param_in_scope, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::Intersection(members) => InferenceTerm::Intersection(
                members
                    .iter()
                    .map(|&m| self.type_id_to_inference_for_argument_with_rows(m, frame, subst, row_subst, is_decl_param_in_scope, store))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            TypeData::Tuple(shape) => InferenceTerm::Tuple(InferenceTupleShape::from_canonical(shape, |inner| {
                self.type_id_to_inference_for_argument_with_rows(inner, frame, subst, row_subst, is_decl_param_in_scope, store)
            })),
            TypeData::Callable(callable) => InferenceTerm::Callable(InferenceCallable {
                parameters: callable
                    .parameters
                    .iter()
                    .map(|p| InferenceCallableParameter {
                        label: p.label.clone(),
                        term: self.type_id_to_inference_for_argument_with_rows(p.ty, frame, subst, row_subst, is_decl_param_in_scope, store),
                        rest: p.rest,
                        rest_value: p.rest_value,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                return_type: Box::new(self.type_id_to_inference_for_argument_with_rows(
                    callable.return_type,
                    frame,
                    subst,
                    row_subst,
                    is_decl_param_in_scope,
                    store,
                )),
            }),
            TypeData::Record(row_id) => {
                let row = store.record_row(*row_id);
                InferenceTerm::Record(InferenceRecord {
                    fields: row
                        .fields
                        .iter()
                        .map(|field| InferenceRecordField {
                            key: field.key.clone(),
                            term: self.type_id_to_inference_for_argument_with_rows(field.ty, frame, subst, row_subst, is_decl_param_in_scope, store),
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    tail: match row.tail {
                        RecordRowTail::Closed => InferenceRecordTail::Closed,
                        RecordRowTail::Parameter(parameter) => row_subst
                            .get(&parameter)
                            .copied()
                            .map_or(InferenceRecordTail::Parameter(parameter), InferenceRecordTail::Var),
                        RecordRowTail::Projection(proj) => InferenceRecordTail::Projection(proj),
                        RecordRowTail::Anonymous(rem) => {
                            InferenceRecordTail::Anonymous(Box::new(rem.map(|inner| {
                                self.type_id_to_inference_for_argument_with_rows(inner, frame, subst, row_subst, is_decl_param_in_scope, store)
                            })))
                        }
                    },
                })
            }
            TypeData::Family(family_id) => InferenceTerm::Family(
                store
                    .get_family(*family_id)
                    .members
                    .iter()
                    .map(|member| InferenceFamilyMember {
                        operation: member.operation.clone(),
                        member_kind: member.member_kind,
                        term: self.type_id_to_inference_for_argument_with_rows(member.ty, frame, subst, row_subst, is_decl_param_in_scope, store),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            _ => self.type_id_to_inference_with_rows(ty, subst, row_subst, store),
        }
    }

    fn static_argument_to_inference_for_argument(
        &mut self,
        argument: &crate::types::store::StaticArgument,
        frame: InferenceFrameId,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        row_subst: &HashMap<TypeParameterId, RecordRowVarId>,
        is_decl_param_in_scope: &impl Fn(TypeParameterId, &DeclarationId) -> bool,
        store: &TypeStore,
    ) -> InferenceStaticArgument {
        match argument {
            crate::types::store::StaticArgument::Term(ty) => {
                InferenceStaticArgument::Term(self.type_id_to_inference_for_argument_with_rows(*ty, frame, subst, row_subst, is_decl_param_in_scope, store))
            }
            crate::types::store::StaticArgument::RecordRow(row_id) => {
                let row = store.record_row(*row_id);
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: row
                        .fields
                        .iter()
                        .map(|field| InferenceRecordField {
                            key: field.key.clone(),
                            term: self.type_id_to_inference_for_argument_with_rows(field.ty, frame, subst, row_subst, is_decl_param_in_scope, store),
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    tail: match row.tail {
                        RecordRowTail::Closed => InferenceRecordTail::Closed,
                        RecordRowTail::Parameter(parameter) => row_subst
                            .get(&parameter)
                            .copied()
                            .map_or(InferenceRecordTail::Parameter(parameter), InferenceRecordTail::Var),
                        RecordRowTail::Projection(proj) => InferenceRecordTail::Projection(proj),
                        RecordRowTail::Anonymous(rem) => {
                            InferenceRecordTail::Anonymous(Box::new(rem.map(|inner| {
                                self.type_id_to_inference_for_argument_with_rows(inner, frame, subst, row_subst, is_decl_param_in_scope, store)
                            })))
                        }
                    },
                })
            }
            crate::types::store::StaticArgument::DynamicType => InferenceStaticArgument::DynamicType,
            crate::types::store::StaticArgument::Value(value) => InferenceStaticArgument::Value(*value),
        }
    }

    pub(crate) fn type_has_unbound_exact_case(
        ty: TypeId,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        row_subst: &HashMap<TypeParameterId, RecordRowVarId>,
        is_decl_param_in_scope: &impl Fn(TypeParameterId, &DeclarationId) -> bool,
        store: &TypeStore,
    ) -> bool {
        fn static_arg_has(
            arg: &crate::types::store::StaticArgument,
            subst: &HashMap<TypeParameterId, InferenceTerm>,
            row_subst: &HashMap<TypeParameterId, RecordRowVarId>,
            is_decl_param_in_scope: &impl Fn(TypeParameterId, &DeclarationId) -> bool,
            store: &TypeStore,
        ) -> bool {
            match arg {
                crate::types::store::StaticArgument::Term(t) => {
                    InferenceSession::type_has_unbound_exact_case(*t, subst, row_subst, is_decl_param_in_scope, store)
                }
                crate::types::store::StaticArgument::RecordRow(row_id) => store
                    .record_row(*row_id)
                    .fields
                    .iter()
                    .any(|f| InferenceSession::type_has_unbound_exact_case(f.ty, subst, row_subst, is_decl_param_in_scope, store)),
                crate::types::store::StaticArgument::DynamicType | crate::types::store::StaticArgument::Value(_) => false,
            }
        }
        match store.get(ty) {
            TypeData::ExactCase { variant, enum_type } => {
                let enum_decl = store.variant_identity(*variant).owner.clone();
                let owner_params = store.type_parameters_for_owner(&crate::types::parameter::TypeParameterOwner::Declaration(enum_decl.clone()));
                owner_params.iter().any(|&param| {
                    !subst.contains_key(&param)
                        && !row_subst.contains_key(&param)
                        && !is_decl_param_in_scope(param, &enum_decl)
                        && super::associated::type_contains_parameter_matching(store, *enum_type, &|p| p == param)
                }) || Self::type_has_unbound_exact_case(*enum_type, subst, row_subst, is_decl_param_in_scope, store)
            }
            TypeData::Applied { origin, arguments } => {
                Self::type_has_unbound_exact_case(*origin, subst, row_subst, is_decl_param_in_scope, store)
                    || arguments.iter().any(|arg| static_arg_has(arg, subst, row_subst, is_decl_param_in_scope, store))
            }
            TypeData::Union(members) | TypeData::Intersection(members) => members
                .iter()
                .any(|&m| Self::type_has_unbound_exact_case(m, subst, row_subst, is_decl_param_in_scope, store)),
            TypeData::Tuple(shape) => shape
                .elements
                .iter()
                .any(|elem| Self::type_has_unbound_exact_case(elem.ty, subst, row_subst, is_decl_param_in_scope, store)),
            TypeData::Callable(callable) => {
                callable
                    .parameters
                    .iter()
                    .any(|p| Self::type_has_unbound_exact_case(p.ty, subst, row_subst, is_decl_param_in_scope, store))
                    || Self::type_has_unbound_exact_case(callable.return_type, subst, row_subst, is_decl_param_in_scope, store)
            }
            TypeData::Record(row_id) => static_arg_has(
                &crate::types::store::StaticArgument::RecordRow(*row_id),
                subst,
                row_subst,
                is_decl_param_in_scope,
                store,
            ),
            TypeData::Family(family_id) => store
                .get_family(*family_id)
                .members
                .iter()
                .any(|m| Self::type_has_unbound_exact_case(m.ty, subst, row_subst, is_decl_param_in_scope, store)),
            _ => false,
        }
    }

    fn type_member_projection_to_inference(
        &self,
        projection: &TypeLevelProjection,
        result_kind: KindId,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        row_subst: &HashMap<TypeParameterId, RecordRowVarId>,
        store: &TypeStore,
    ) -> InferenceTerm {
        let subject = match &projection.subject {
            ProjectionSubject::Type(ty) => InferenceProjectionSubject::Type(Box::new(self.type_id_to_inference_with_rows(*ty, subst, row_subst, store))),
            ProjectionSubject::RecordRow(row) => InferenceProjectionSubject::RecordRow(self.record_row_to_inference(*row, subst, row_subst, store)),
        };
        if result_kind == KindId::TYPE
            && projection.arguments.is_empty()
            && matches!(projection.selector, crate::types::type_member::TypeMemberSelector::Named(ref name) if name.as_ref() == "Surface")
            && let InferenceProjectionSubject::Type(ref subject_term) = subject
        {
            let is_protocol = match subject_term.as_ref() {
                InferenceTerm::Canonical(ty) => crate::types::projection::is_protocol_form(store, *ty),
                InferenceTerm::TypeMemberProjection { selector, .. } => crate::types::projection::is_protocol_form_selector(selector),
                _ => false,
            };
            if is_protocol {
                return (**subject_term).clone();
            }
        }
        let arguments = projection
            .arguments
            .iter()
            .map(|argument| match argument {
                TypeMemberArgument::Type(ty) => InferenceTypeMemberArgument::Type(self.type_id_to_inference_with_rows(*ty, subst, row_subst, store)),
                TypeMemberArgument::Const(value) => InferenceTypeMemberArgument::Const(value.clone()),
                TypeMemberArgument::RecordRow(row) => InferenceTypeMemberArgument::RecordRow(self.record_row_to_inference(*row, subst, row_subst, store)),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        InferenceTerm::TypeMemberProjection {
            subject,
            selector: projection.selector.clone(),
            arguments,
            source_declaration: projection.source_declaration.clone(),
            result_kind,
        }
    }

    fn record_row_to_inference(
        &self,
        row: crate::types::id::RecordRowId,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        row_subst: &HashMap<TypeParameterId, RecordRowVarId>,
        store: &TypeStore,
    ) -> InferenceRecord {
        let canonical = store.record_row(row);
        InferenceRecord {
            fields: canonical
                .fields
                .iter()
                .map(|field| InferenceRecordField {
                    key: field.key.clone(),
                    term: self.type_id_to_inference_with_rows(field.ty, subst, row_subst, store),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            tail: match canonical.tail {
                RecordRowTail::Closed => InferenceRecordTail::Closed,
                RecordRowTail::Parameter(parameter) => row_subst
                    .get(&parameter)
                    .copied()
                    .map_or(InferenceRecordTail::Parameter(parameter), InferenceRecordTail::Var),
                RecordRowTail::Projection(projection) => InferenceRecordTail::Projection(projection),
                RecordRowTail::Anonymous(rem) => {
                    InferenceRecordTail::Anonymous(Box::new(rem.map(|ty| self.type_id_to_inference_with_rows(ty, subst, row_subst, store))))
                }
            },
        }
    }

    fn static_argument_to_inference_with_rows(
        &self,
        argument: &crate::types::store::StaticArgument,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        row_subst: &HashMap<TypeParameterId, crate::types::row_solver::RecordRowVarId>,
        store: &TypeStore,
    ) -> InferenceStaticArgument {
        match argument {
            crate::types::store::StaticArgument::Term(ty) => InferenceStaticArgument::Term(self.type_id_to_inference_with_rows(*ty, subst, row_subst, store)),
            crate::types::store::StaticArgument::RecordRow(row) => {
                let canonical = store.record_row(*row);
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: canonical
                        .fields
                        .iter()
                        .map(|field| InferenceRecordField {
                            key: field.key.clone(),
                            term: self.type_id_to_inference_with_rows(field.ty, subst, row_subst, store),
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    tail: match canonical.tail {
                        RecordRowTail::Closed => InferenceRecordTail::Closed,
                        RecordRowTail::Parameter(parameter) => row_subst
                            .get(&parameter)
                            .copied()
                            .map_or(InferenceRecordTail::Parameter(parameter), InferenceRecordTail::Var),
                        RecordRowTail::Projection(projection) => InferenceRecordTail::Projection(projection),
                        RecordRowTail::Anonymous(rem) => {
                            InferenceRecordTail::Anonymous(Box::new(rem.map(|ty| self.type_id_to_inference_with_rows(ty, subst, row_subst, store))))
                        }
                    },
                })
            }
            crate::types::store::StaticArgument::DynamicType => InferenceStaticArgument::DynamicType,
            crate::types::store::StaticArgument::Value(value) => InferenceStaticArgument::Value(*value),
        }
    }

    /// Materializes an inference term for bidirectional checking while
    /// retaining unresolved generic variables as inference terms. Solved
    /// variables become canonical types; unresolved ones stay solver-local so
    /// nested callable expectations can continue constraining one session.
    pub fn materialize_for_expected(&self, term: &InferenceTerm, store: &mut TypeStore) -> Option<TypeId> {
        match term {
            InferenceTerm::Canonical(ty) => Some(*ty),
            InferenceTerm::Var(variable) => {
                let representative = self.find_var(*variable);
                self.slot(representative).and_then(|slot| slot.substitution)
            }
            InferenceTerm::Rigid(_) => None,
            InferenceTerm::Applied { origin, arguments } => {
                let origin = self.materialize_for_expected(origin, store)?;
                let arguments = arguments
                    .iter()
                    .map(|argument| self.materialize_static_argument_for_expected(argument, store))
                    .collect::<Option<Vec<_>>>()?;
                store.apply_static_form(origin, &arguments).ok()
            }
            InferenceTerm::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.materialize_static_argument_for_expected(argument, store))
                    .collect::<Option<Vec<_>>>()?;
                Some(store.intern_with_kind(
                    TypeData::StaticApplication {
                        definition: definition.clone(),
                        arguments: arguments.into_boxed_slice(),
                        result_kind: *result_kind,
                    },
                    *result_kind,
                ))
            }
            InferenceTerm::StaticData {
                domain,
                constructor,
                arguments,
            } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.materialize_static_argument_for_expected(argument, store))
                    .collect::<Option<Vec<_>>>()?;
                store.static_data(*domain, *constructor, arguments.into_boxed_slice()).ok()
            }
            InferenceTerm::ExactCase { variant, enum_type } => {
                let enum_type = self.materialize_for_expected(enum_type, store)?;
                let variant_id = store.variant_identity(*variant).clone();
                store.exact_case_type(&variant_id, enum_type).ok()
            }
            InferenceTerm::Union(members) => {
                let members = members
                    .iter()
                    .map(|member| self.materialize_for_expected(member, store))
                    .collect::<Option<Vec<_>>>()?;
                Some(store.union(&members))
            }
            InferenceTerm::Intersection(members) => {
                let members = members
                    .iter()
                    .map(|member| self.materialize_for_expected(member, store))
                    .collect::<Option<Vec<_>>>()?;
                Some(store.intersection(&members))
            }
            InferenceTerm::Tuple(shape) => {
                let elements = shape
                    .iter()
                    .map(|element| {
                        Some(TupleTypeElement {
                            label: element.label.clone(),
                            ty: self.materialize_for_expected(&element.term, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                let positional = shape
                    .positional_remainder
                    .materialize(|term| self.materialize_for_expected(term, store).ok_or(()))
                    .ok()?;
                let labeled = shape
                    .labeled_remainder
                    .materialize(|term| self.materialize_for_expected(term, store).ok_or(()))
                    .ok()?;
                store.try_open_tuple(elements.into_boxed_slice(), positional, labeled).ok()
            }
            InferenceTerm::Callable(callable) => {
                let callable_parameters = callable
                    .parameters
                    .iter()
                    .map(|parameter| {
                        Some(CallableParameterType {
                            label: parameter.label.clone(),
                            ty: self.materialize_for_expected(&parameter.term, store)?,
                            rest: parameter.rest,
                            rest_value: parameter.rest_value,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                let return_type = self.materialize_for_expected(&callable.return_type, store)?;
                Some(store.callable(CallableType {
                    parameters: callable_parameters.into_boxed_slice(),
                    return_type,
                }))
            }
            InferenceTerm::Record(record) => {
                let fields = record
                    .fields
                    .iter()
                    .map(|field| {
                        Some(crate::types::row::RecordRowField {
                            key: field.key.clone(),
                            ty: self.materialize_for_expected(&field.term, store)?,
                            presence: crate::types::row::StructuralMemberPresence::Required,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                let tail = match record.tail.clone() {
                    InferenceRecordTail::Closed => RecordRowTail::Closed,
                    InferenceRecordTail::Parameter(parameter) => RecordRowTail::Parameter(parameter),
                    InferenceRecordTail::Projection(proj) => RecordRowTail::Projection(proj),
                    InferenceRecordTail::Anonymous(rem) => {
                        RecordRowTail::Anonymous((*rem).try_map(|ty| self.materialize_for_expected(&ty, store).ok_or(())).ok()?)
                    }
                    InferenceRecordTail::Var(_) => return None,
                };
                store.record_row_type_checked(fields, tail).ok()
            }
            InferenceTerm::Family(family) => {
                let members = family
                    .iter()
                    .map(|member| {
                        Some(FamilyMemberType {
                            operation: member.operation.clone(),
                            member_kind: member.member_kind,
                            ty: self.materialize_for_expected(&member.term, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                store.family_type(members).ok()
            }
            InferenceTerm::AssociatedProjection {
                subject,
                trait_ref,
                requirement,
            } => {
                let subject_ty = self.materialize_for_expected(subject, store)?;
                let mut args = Vec::with_capacity(trait_ref.arguments.len());
                for arg in trait_ref.arguments.iter() {
                    args.push(self.materialize_for_expected(arg, store)?);
                }
                let trait_ref = crate::traits::TraitRef::new(trait_ref.declaration.clone(), args);
                Some(store.associated_projection(subject_ty, trait_ref, requirement.clone()))
            }
            InferenceTerm::TypeMemberProjection {
                subject,
                selector,
                arguments,
                source_declaration,
                result_kind,
            } => {
                let projection = self
                    .materialize_type_member_projection(subject, selector, arguments, source_declaration.as_ref(), store)
                    .ok()?;
                Some(store.type_member_projection(projection, *result_kind))
            }
            InferenceTerm::TypePack(elements) => {
                let elements = elements
                    .iter()
                    .map(|elem| self.materialize_for_expected(elem, store))
                    .collect::<Option<Vec<_>>>()?;
                store.type_pack(elements.into_boxed_slice()).ok()
            }
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                let fixed = fixed
                    .iter()
                    .map(|elem| self.materialize_for_expected(elem, store))
                    .collect::<Option<Vec<_>>>()?;
                let remainder = remainder.materialize(|term| self.materialize_for_expected(term, store).ok_or(())).ok()?;
                store.open_type_pack(fixed.into_boxed_slice(), remainder).ok()
            }
            InferenceTerm::LabeledTypePack(elements) => {
                let elements = elements
                    .iter()
                    .map(|elem| {
                        Some(crate::types::store::LabeledTypePackElement {
                            label: elem.label.clone(),
                            element: self.materialize_for_expected(&elem.term, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                store.labeled_type_pack(elements.into_boxed_slice()).ok()
            }
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                let fixed = fixed
                    .iter()
                    .map(|elem| {
                        Some(crate::types::store::LabeledTypePackElement {
                            label: elem.label.clone(),
                            element: self.materialize_for_expected(&elem.term, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                let remainder = remainder.materialize(|term| self.materialize_for_expected(term, store).ok_or(())).ok()?;
                store.open_labeled_type_pack(fixed.into_boxed_slice(), remainder).ok()
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => {
                let pos = self.materialize_for_expected(positionals, store)?;
                let lab = self.materialize_for_expected(labeled, store)?;
                store.complete_type_pack(pos, lab).ok()
            }
            InferenceTerm::TypePackConcat(segments) => {
                let segments = segments
                    .iter()
                    .map(|seg| self.materialize_for_expected(seg, store))
                    .collect::<Option<Vec<_>>>()?;
                store.type_pack_concat(&segments).ok()
            }
            InferenceTerm::LabeledTypePackConcat(segments) => {
                let segments = segments
                    .iter()
                    .map(|seg| self.materialize_for_expected(seg, store))
                    .collect::<Option<Vec<_>>>()?;
                store.labeled_type_pack_concat(&segments).ok()
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => {
                let pos = self.materialize_for_expected(positionals, store)?;
                let lab = self.materialize_for_expected(labeled, store)?;
                store.tuple_from_packs(pos, lab).ok()
            }
            InferenceTerm::PackFromPacks { positionals, labeled } => {
                let pos = self.materialize_for_expected(positionals, store)?;
                let lab = self.materialize_for_expected(labeled, store)?;
                store.pack_from_packs(pos, lab).ok()
            }
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                let pos = self.materialize_for_expected(positionals, store)?;
                let lab = self.materialize_for_expected(labeled, store)?;
                let ret = self.materialize_for_expected(return_type, store)?;
                store.callable_from_packs(pos, lab, ret).ok()
            }
            InferenceTerm::PackProjection { subject, lane } => {
                let subj = self.materialize_for_expected(subject, store)?;
                match lane {
                    InferencePackProjectionLane::Positionals => store.project_positionals(subj),
                    InferencePackProjectionLane::Labeled => store.project_labeled(subj),
                    InferencePackProjectionLane::Complete => store.project_complete(subj),
                }
                .ok()
            }
        }
    }

    fn materialize_static_argument_for_expected(
        &self,
        argument: &InferenceStaticArgument,
        store: &mut TypeStore,
    ) -> Option<crate::types::store::StaticArgument> {
        match argument {
            InferenceStaticArgument::Term(term) => {
                if let InferenceTerm::Var(variable) = term
                    && let Some(value) = self.solved_value_for_var(*variable)
                {
                    return Some(crate::types::store::StaticArgument::Value(value));
                }
                self.materialize_for_expected(term, store).map(crate::types::store::StaticArgument::Term)
            }
            InferenceStaticArgument::RecordRow(row) => {
                let fields = row
                    .fields
                    .iter()
                    .map(|field| {
                        Some(crate::types::row::RecordRowField {
                            key: field.key.clone(),
                            ty: self.materialize_for_expected(&field.term, store)?,
                            presence: crate::types::row::StructuralMemberPresence::Required,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                let tail = match row.tail.clone() {
                    InferenceRecordTail::Closed => RecordRowTail::Closed,
                    InferenceRecordTail::Parameter(parameter) => RecordRowTail::Parameter(parameter),
                    InferenceRecordTail::Projection(projection) => RecordRowTail::Projection(projection),
                    InferenceRecordTail::Anonymous(rem) => {
                        RecordRowTail::Anonymous((*rem).try_map(|ty| self.materialize_for_expected(&ty, store).ok_or(())).ok()?)
                    }
                    InferenceRecordTail::Var(_) => return None,
                };
                store.record_row_checked(fields, tail).ok().map(crate::types::store::StaticArgument::RecordRow)
            }
            InferenceStaticArgument::DynamicType => Some(crate::types::store::StaticArgument::DynamicType),
            InferenceStaticArgument::Value(value) => Some(crate::types::store::StaticArgument::Value(*value)),
        }
    }

    /// Lowers an application of a canonical type lambda into an inference term.
    ///
    /// Ordinary beta reduction requires canonical arguments. During generic
    /// application, however, the argument may still be a solver variable. The
    /// symbolic form must survive until that variable receives its value so
    /// fixed constructors such as `Either<E, X>` can still constrain `X`.
    pub fn symbolic_beta_reduce(&self, term: &InferenceTerm, store: &TypeStore) -> Option<InferenceTerm> {
        let InferenceTerm::Applied { origin, arguments } = term else { return None };
        let InferenceTerm::Canonical(origin_ty) = origin.as_ref() else { return None };
        let TypeData::Lambda(lambda_id) = store.get(*origin_ty) else { return None };
        let lambda = store.arena().get_lambda(*lambda_id);
        if arguments.len() > lambda.parameter_kinds.len() {
            return None;
        }

        let arguments = arguments.iter().map(|argument| argument.term().cloned()).collect::<Option<Vec<_>>>()?;
        self.scoped_to_inference(lambda.body, 0, &arguments, store)
    }

    fn scoped_remainder_to_inference(
        &self,
        remainder: crate::types::type_lambda::ScopedAnonymousRecordRemainder,
        depth: u32,
        arguments: &[InferenceTerm],
        store: &TypeStore,
    ) -> Option<crate::types::row::AnonymousRecordRemainder<InferenceTerm>> {
        use crate::types::row::AnonymousRecordRemainder as Remainder;
        use crate::types::type_lambda::ScopedAnonymousRecordRemainder as ScopedRemainder;

        Some(match remainder {
            ScopedRemainder::Unconstrained { key_type } => Remainder::Unconstrained {
                key_type: self.scoped_to_inference(key_type, depth, arguments, store)?,
            },
            ScopedRemainder::Typed { key_type, value_type } => Remainder::Typed {
                key_type: self.scoped_to_inference(key_type, depth, arguments, store)?,
                value_type: self.scoped_to_inference(value_type, depth, arguments, store)?,
            },
        })
    }

    fn scoped_to_inference(&self, scoped: crate::types::id::ScopedTypeId, depth: u32, arguments: &[InferenceTerm], store: &TypeStore) -> Option<InferenceTerm> {
        match store.arena().get_scoped(scoped).clone() {
            ScopedTypeData::Bound { depth: bound_depth, index } => (bound_depth == depth).then(|| arguments.get(index as usize).cloned()).flatten(),
            ScopedTypeData::Free(ty) => Some(self.type_id_to_inference(ty, &HashMap::new(), store)),
            ScopedTypeData::ExactCase { variant, enum_type } => Some(InferenceTerm::ExactCase {
                variant,
                enum_type: Box::new(self.scoped_to_inference(enum_type, depth, arguments, store)?),
            }),
            ScopedTypeData::Applied {
                origin,
                arguments: nested_arguments,
            } => Some(InferenceTerm::Applied {
                origin: Box::new(self.scoped_to_inference(origin, depth, arguments, store)?),
                arguments: nested_arguments
                    .iter()
                    .map(|&argument| match store.arena().get_scoped(argument).clone() {
                        ScopedTypeData::RecordRow(row) => {
                            let tail = match row.tail {
                                ScopedRecordRowTail::Closed => InferenceRecordTail::Closed,
                                ScopedRecordRowTail::Bound { .. } => return None,
                                ScopedRecordRowTail::FreeParameter(parameter) => InferenceRecordTail::Parameter(parameter),
                                ScopedRecordRowTail::Projection(projection) => InferenceRecordTail::Projection(projection),
                                ScopedRecordRowTail::Anonymous(rem) => {
                                    InferenceRecordTail::Anonymous(Box::new(self.scoped_remainder_to_inference(rem, depth, arguments, store)?))
                                }
                            };
                            Some(InferenceStaticArgument::RecordRow(InferenceRecord {
                                fields: row
                                    .fields
                                    .iter()
                                    .map(|field| {
                                        Some(InferenceRecordField {
                                            key: field.key.clone(),
                                            term: self.scoped_to_inference(field.ty, depth, arguments, store)?,
                                        })
                                    })
                                    .collect::<Option<Vec<_>>>()?
                                    .into_boxed_slice(),
                                tail,
                            }))
                        }
                        _ => self.scoped_to_inference(argument, depth, arguments, store).map(InferenceStaticArgument::Term),
                    })
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
            }),
            ScopedTypeData::Union(members) => Some(InferenceTerm::Union(
                members
                    .iter()
                    .map(|&member| self.scoped_to_inference(member, depth, arguments, store))
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
            )),
            ScopedTypeData::Tuple(elements) => Some(InferenceTerm::Tuple(InferenceTupleShape::closed(
                elements
                    .iter()
                    .map(|element| {
                        Some(InferenceTupleElement {
                            label: element.label.clone(),
                            term: self.scoped_to_inference(element.ty, depth, arguments, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
            ))),
            ScopedTypeData::OpenTuple(shape) => {
                use crate::types::type_lambda::ScopedPackRemainder as R;
                let convert_remainder = |remainder| {
                    Some(match remainder {
                        R::None => InferenceTupleRemainder::Closed,
                        R::Unconstrained => InferenceTupleRemainder::Unconstrained,
                        R::Typed(ty) => InferenceTupleRemainder::Typed(Box::new(self.scoped_to_inference(ty, depth, arguments, store)?)),
                    })
                };
                Some(InferenceTerm::Tuple(InferenceTupleShape {
                    elements: shape
                        .elements
                        .iter()
                        .map(|element| {
                            Some(InferenceTupleElement {
                                label: element.label.clone(),
                                term: self.scoped_to_inference(element.ty, depth, arguments, store)?,
                            })
                        })
                        .collect::<Option<Vec<_>>>()?
                        .into_boxed_slice(),
                    positional_remainder: convert_remainder(shape.positional_remainder)?,
                    labeled_remainder: convert_remainder(shape.labeled_remainder)?,
                }))
            }
            ScopedTypeData::Record(fields) => Some(InferenceTerm::Record(InferenceRecord {
                fields: fields
                    .iter()
                    .map(|field| {
                        Some(InferenceRecordField {
                            key: field.key.clone(),
                            term: self.scoped_to_inference(field.ty, depth, arguments, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
                tail: InferenceRecordTail::Closed,
            })),
            ScopedTypeData::OpenRecord(record) => {
                let tail = match record.tail {
                    ScopedRecordTail::FreeParameter(parameter) => InferenceRecordTail::Parameter(parameter),
                    ScopedRecordTail::Bound { .. } => return None,
                    ScopedRecordTail::Anonymous(rem) => {
                        InferenceRecordTail::Anonymous(Box::new(self.scoped_remainder_to_inference(rem, depth, arguments, store)?))
                    }
                };
                Some(InferenceTerm::Record(InferenceRecord {
                    fields: record
                        .fields
                        .iter()
                        .map(|field| {
                            Some(InferenceRecordField {
                                key: field.key.clone(),
                                term: self.scoped_to_inference(field.ty, depth, arguments, store)?,
                            })
                        })
                        .collect::<Option<Vec<_>>>()?
                        .into_boxed_slice(),
                    tail,
                }))
            }
            ScopedTypeData::RecordRow(row) => {
                let tail = match row.tail {
                    ScopedRecordRowTail::Closed => InferenceRecordTail::Closed,
                    ScopedRecordRowTail::Bound { .. } => return None,
                    ScopedRecordRowTail::FreeParameter(parameter) => InferenceRecordTail::Parameter(parameter),
                    ScopedRecordRowTail::Projection(projection) => InferenceRecordTail::Projection(projection),
                    ScopedRecordRowTail::Anonymous(rem) => {
                        InferenceRecordTail::Anonymous(Box::new(self.scoped_remainder_to_inference(rem, depth, arguments, store)?))
                    }
                };
                Some(InferenceTerm::Record(InferenceRecord {
                    fields: row
                        .fields
                        .iter()
                        .map(|field| {
                            Some(InferenceRecordField {
                                key: field.key.clone(),
                                term: self.scoped_to_inference(field.ty, depth, arguments, store)?,
                            })
                        })
                        .collect::<Option<Vec<_>>>()?
                        .into_boxed_slice(),
                    tail,
                }))
            }
            ScopedTypeData::Callable(callable) => Some(InferenceTerm::Callable(InferenceCallable {
                parameters: callable
                    .parameters
                    .iter()
                    .map(|parameter| {
                        Some(InferenceCallableParameter {
                            label: parameter.label.clone(),
                            term: self.scoped_to_inference(parameter.ty, depth, arguments, store)?,
                            rest: parameter.rest,
                            rest_value: parameter.rest_value,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
                return_type: Box::new(self.scoped_to_inference(callable.return_type, depth, arguments, store)?),
            })),
            ScopedTypeData::TypePack(elements) => Some(InferenceTerm::TypePack(
                elements
                    .iter()
                    .map(|&elem| self.scoped_to_inference(elem, depth, arguments, store))
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
            )),
            ScopedTypeData::OpenTypePack { fixed, remainder } => Some(InferenceTerm::OpenTypePack {
                fixed: fixed
                    .iter()
                    .map(|&elem| self.scoped_to_inference(elem, depth, arguments, store))
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
                remainder: match remainder {
                    crate::types::type_lambda::ScopedPackRemainder::None => InferenceTupleRemainder::Closed,
                    crate::types::type_lambda::ScopedPackRemainder::Unconstrained => InferenceTupleRemainder::Unconstrained,
                    crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => {
                        InferenceTupleRemainder::Typed(Box::new(self.scoped_to_inference(ty, depth, arguments, store)?))
                    }
                },
            }),
            ScopedTypeData::LabeledTypePack(elements) => Some(InferenceTerm::LabeledTypePack(
                elements
                    .iter()
                    .map(|elem| {
                        Some(InferenceLabeledTypePackElement {
                            label: elem.label.clone(),
                            term: self.scoped_to_inference(elem.element, depth, arguments, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
            )),
            ScopedTypeData::OpenLabeledTypePack { fixed, remainder } => Some(InferenceTerm::OpenLabeledTypePack {
                fixed: fixed
                    .iter()
                    .map(|elem| {
                        Some(InferenceLabeledTypePackElement {
                            label: elem.label.clone(),
                            term: self.scoped_to_inference(elem.element, depth, arguments, store)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
                remainder: match remainder {
                    crate::types::type_lambda::ScopedPackRemainder::None => InferenceTupleRemainder::Closed,
                    crate::types::type_lambda::ScopedPackRemainder::Unconstrained => InferenceTupleRemainder::Unconstrained,
                    crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => {
                        InferenceTupleRemainder::Typed(Box::new(self.scoped_to_inference(ty, depth, arguments, store)?))
                    }
                },
            }),
            ScopedTypeData::CompleteTypePack { positionals, labeled } => Some(InferenceTerm::CompleteTypePack {
                positionals: Box::new(self.scoped_to_inference(positionals, depth, arguments, store)?),
                labeled: Box::new(self.scoped_to_inference(labeled, depth, arguments, store)?),
            }),
            ScopedTypeData::TypePackConcat(segments) => Some(InferenceTerm::TypePackConcat(
                segments
                    .iter()
                    .map(|&seg| self.scoped_to_inference(seg, depth, arguments, store))
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
            )),
            ScopedTypeData::LabeledTypePackConcat(segments) => Some(InferenceTerm::LabeledTypePackConcat(
                segments
                    .iter()
                    .map(|&seg| self.scoped_to_inference(seg, depth, arguments, store))
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
            )),
            ScopedTypeData::TupleFromPacks { positionals, labeled } => Some(InferenceTerm::TupleFromPacks {
                positionals: Box::new(self.scoped_to_inference(positionals, depth, arguments, store)?),
                labeled: Box::new(self.scoped_to_inference(labeled, depth, arguments, store)?),
            }),
            // Open proper Pack remainders still require their own solver representation.
            ScopedTypeData::Pack(_) => None,
            ScopedTypeData::PackFromPacks { positionals, labeled } => Some(InferenceTerm::PackFromPacks {
                positionals: Box::new(self.scoped_to_inference(positionals, depth, arguments, store)?),
                labeled: Box::new(self.scoped_to_inference(labeled, depth, arguments, store)?),
            }),
            ScopedTypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => Some(InferenceTerm::CallableFromPacks {
                positionals: Box::new(self.scoped_to_inference(positionals, depth, arguments, store)?),
                labeled: Box::new(self.scoped_to_inference(labeled, depth, arguments, store)?),
                return_type: Box::new(self.scoped_to_inference(return_type, depth, arguments, store)?),
            }),
            ScopedTypeData::PackProjection { subject, lane } => Some(InferenceTerm::PackProjection {
                subject: Box::new(self.scoped_to_inference(subject, depth, arguments, store)?),
                lane: match lane {
                    crate::types::type_lambda::ScopedPackProjectionLane::Positionals => InferencePackProjectionLane::Positionals,
                    crate::types::type_lambda::ScopedPackProjectionLane::Labeled => InferencePackProjectionLane::Labeled,
                    crate::types::type_lambda::ScopedPackProjectionLane::Complete => InferencePackProjectionLane::Complete,
                },
            }),
            // Nested lambdas need their own bound-depth shifting. No current
            // generic-call boundary requires lowering one, so retain it as an
            // unavailable symbolic form rather than inventing a canonical type.
            ScopedTypeData::Lambda(_) => None,
            // Static type applications remain represented by canonical type
            // nodes. This scoped-to-inference boundary cannot intern a new
            // canonical node while holding only an immutable TypeStore.
            ScopedTypeData::StaticApplication { .. }
            | ScopedTypeData::TypeMemberProjection(_)
            | ScopedTypeData::Surface(_)
            | ScopedTypeData::SurfaceRow(_)
            | ScopedTypeData::RecursiveSurface(_)
            | ScopedTypeData::SurfaceSelf(_) => None,
        }
    }

    /// Decomposes one canonical application without choosing an abstraction.
    fn canonical_constructor_view(&self, actual: TypeId, store: &TypeStore) -> Option<CanonicalConstructorView> {
        match store.get(actual) {
            TypeData::Applied { origin, arguments } => Some(CanonicalConstructorView {
                actual,
                origin: *origin,
                arguments: arguments
                    .iter()
                    .map(|argument| argument.as_type_id())
                    .collect::<Option<Vec<_>>>()?
                    .into_boxed_slice(),
                origin_kind: store.kind_of(*origin),
            }),
            TypeData::Nominal { .. } => Some(CanonicalConstructorView {
                actual,
                origin: actual,
                arguments: Box::new([]),
                origin_kind: store.kind_of(actual),
            }),
            _ => None,
        }
    }

    /// Matches an applied term whose constructor is a solver variable against
    /// one canonical constructor view. Formal arguments select actual
    /// positions; no suffix-only correspondence is assumed.
    fn match_applied_constructor_shapes(
        &mut self,
        left_origin: &InferenceTerm,
        left_arguments: &[InferenceTerm],
        right_origin: &InferenceTerm,
        right_arguments: &[InferenceTerm],
        store: &mut TypeStore,
    ) -> Result<Option<SolveEffect>, InferenceFailureReason> {
        let (variable, concrete_origin, concrete_arguments, variable_arguments) = match (left_origin, right_origin) {
            (InferenceTerm::Var(variable), InferenceTerm::Canonical(concrete_origin)) => (*variable, *concrete_origin, right_arguments, left_arguments),
            (InferenceTerm::Canonical(concrete_origin), InferenceTerm::Var(variable)) => (*variable, *concrete_origin, left_arguments, right_arguments),
            _ => return Ok(None),
        };

        if variable_arguments.len() > concrete_arguments.len() {
            return Ok(None);
        }

        // Concrete constructor arguments may themselves be applied types
        // (for example `List<Int>`). Materialize only when fully resolved;
        // unresolved arguments still defer this candidate without inventing
        // a constructor shape.
        let canonical_arguments = concrete_arguments
            .iter()
            .map(|argument| self.materialize(argument, store).ok())
            .collect::<Option<Vec<_>>>();
        let Some(canonical_arguments) = canonical_arguments else {
            return Ok(None);
        };
        let actual = store
            .apply_type_form(concrete_origin, &canonical_arguments)
            .map_err(|_| InferenceFailureReason::StructuralMismatch {
                left: Box::new(InferenceTerm::Applied {
                    origin: Box::new(left_origin.clone()),
                    arguments: inference_arguments_from_terms(left_arguments),
                }),
                right: Box::new(InferenceTerm::Applied {
                    origin: Box::new(right_origin.clone()),
                    arguments: inference_arguments_from_terms(right_arguments),
                }),
            })?;
        let Some(view) = self.canonical_constructor_view(actual, store) else {
            return Ok(None);
        };
        let variable_kind = self
            .slot_by_representative(variable)
            .map(|candidate| candidate.kind)
            .ok_or(InferenceFailureReason::MissingVariableMetadata { var: variable })?;
        let positions = self.select_constructor_positions(variable_arguments, &view.arguments, store);
        let Some(positions) = positions else {
            return Ok(None);
        };
        let constructor = if positions.iter().copied().eq(0..view.arguments.len()) && view.origin_kind == variable_kind {
            view.origin
        } else {
            self.synthesize_constructor_candidate(&view, variable_kind, &positions, store)
                .ok_or_else(|| InferenceFailureReason::StructuralMismatch {
                    left: Box::new(InferenceTerm::Applied {
                        origin: Box::new(left_origin.clone()),
                        arguments: inference_arguments_from_terms(left_arguments),
                    }),
                    right: Box::new(InferenceTerm::Applied {
                        origin: Box::new(right_origin.clone()),
                        arguments: inference_arguments_from_terms(right_arguments),
                    }),
                })?
        };

        let mut changed = self
            .unify_terms(&InferenceTerm::Var(variable), &InferenceTerm::Canonical(constructor), store)?
            .is_changed();
        for (variable_argument, &position) in variable_arguments.iter().zip(positions.iter()) {
            let concrete_argument = InferenceTerm::Canonical(view.arguments[position]);
            changed |= self.unify_terms(variable_argument, &concrete_argument, store)?.is_changed();
        }
        Ok(Some(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged }))
    }

    fn select_constructor_positions(&self, formal_arguments: &[InferenceTerm], actual_arguments: &[TypeId], store: &mut TypeStore) -> Option<Vec<usize>> {
        #[cfg(feature = "perf-observability")]
        let perf_context = telos_observability::PerfContext::current_thread();
        #[cfg(feature = "perf-observability")]
        {
            perf_context.record_counter(telos_observability::PerfCounter::GenericInferenceConstructorPositionCalls, 1);
            perf_context.record_distribution_sample("generic_inference_constructor_position_formal_width", formal_arguments.len() as u64);
            perf_context.record_distribution_sample("generic_inference_constructor_position_actual_width", actual_arguments.len() as u64);
        }
        if formal_arguments.len() > actual_arguments.len() {
            #[cfg(feature = "perf-observability")]
            perf_context.record_counter(telos_observability::PerfCounter::GenericInferenceConstructorPositionNoMatchSelections, 1);
            return None;
        }
        let known_types = formal_arguments
            .iter()
            .map(|formal| self.known_type_for_term(formal, store))
            .collect::<Vec<_>>();
        if known_types.iter().all(Option::is_none) {
            #[cfg(feature = "perf-observability")]
            perf_context.record_counter(telos_observability::PerfCounter::GenericInferenceConstructorPositionNoEvidenceSelections, 1);
            // Preserve established HKT application convention when no formal
            // argument carries position evidence: unspecialized arguments
            // occupy the trailing actual slots.
            Some((actual_arguments.len() - formal_arguments.len()..actual_arguments.len()).collect())
        } else {
            // For independent ordered predicates, greedily selecting the
            // earliest and latest viable embeddings gives the two extrema.
            // Equal extrema mean there is exactly one viable embedding.
            let mut leftmost = Vec::with_capacity(formal_arguments.len());
            let mut next_actual = 0;
            for known in &known_types {
                let Some(position) = (next_actual..actual_arguments.len()).find(|&position| known.is_none_or(|known| known == actual_arguments[position]))
                else {
                    #[cfg(feature = "perf-observability")]
                    perf_context.record_counter(telos_observability::PerfCounter::GenericInferenceConstructorPositionNoMatchSelections, 1);
                    return None;
                };
                leftmost.push(position);
                next_actual = position + 1;
            }

            let mut rightmost = vec![0; formal_arguments.len()];
            let mut next_actual = actual_arguments.len();
            for (formal_index, known) in known_types.iter().enumerate().rev() {
                let Some(position) = (0..next_actual)
                    .rev()
                    .find(|&position| known.is_none_or(|known| known == actual_arguments[position]))
                else {
                    #[cfg(feature = "perf-observability")]
                    perf_context.record_counter(telos_observability::PerfCounter::GenericInferenceConstructorPositionNoMatchSelections, 1);
                    return None;
                };
                rightmost[formal_index] = position;
                next_actual = position;
            }

            if leftmost == rightmost {
                #[cfg(feature = "perf-observability")]
                perf_context.record_counter(telos_observability::PerfCounter::GenericInferenceConstructorPositionUniqueSelections, 1);
                Some(leftmost)
            } else {
                #[cfg(feature = "perf-observability")]
                perf_context.record_counter(telos_observability::PerfCounter::GenericInferenceConstructorPositionAmbiguousSelections, 1);
                None
            }
        }
    }

    fn known_type_for_term(&self, term: &InferenceTerm, store: &mut TypeStore) -> Option<TypeId> {
        if let Ok(ty) = self.materialize(term, store) {
            return Some(ty);
        }
        let InferenceTerm::Var(variable) = term else { return None };
        let representative = self.find_var(*variable);
        self.constraints.iter().find_map(|constraint| {
            let InferenceRelation::Equivalent(left, right) = &constraint.relation else {
                return None;
            };
            match (left, right) {
                (InferenceTerm::Var(left), InferenceTerm::Canonical(ty)) if self.find_var(*left) == representative => Some(*ty),
                (InferenceTerm::Canonical(ty), InferenceTerm::Var(right)) if self.find_var(*right) == representative => Some(*ty),
                _ => None,
            }
        })
    }

    fn synthesize_constructor_candidate(
        &mut self,
        view: &CanonicalConstructorView,
        variable_kind: KindId,
        positions: &[usize],
        store: &mut TypeStore,
    ) -> Option<TypeId> {
        if store.kind_of(view.actual) != KindId::TYPE {
            return None;
        }
        let KindData::Arrow { parameters, result } = store.get_kind(variable_kind).clone() else {
            return None;
        };
        if parameters.len() != positions.len() {
            return None;
        }
        let actual_kinds = view.arguments.iter().map(|argument| store.kind_of(*argument)).collect::<Vec<_>>();
        if store.apply_kind(view.origin_kind, &actual_kinds).ok()? != KindId::TYPE {
            return None;
        }
        let param_kinds: Box<[KindId]> = parameters
            .iter()
            .map(|p| match store.get(p.element) {
                TypeData::TypeForm(k) => *k,
                _ => KindId::TYPE,
            })
            .collect();
        let res_kind = match store.get(result) {
            TypeData::TypeForm(k) => *k,
            _ => KindId::TYPE,
        };
        let arena = store.arena_mut();
        let scoped_origin = arena.intern_scoped(ScopedTypeData::Free(view.origin));
        let mut scoped_arguments = Vec::with_capacity(view.arguments.len());
        for (actual_index, _argument) in view.arguments.iter().enumerate() {
            if let Some(formal_index) = positions.iter().position(|position| *position == actual_index) {
                scoped_arguments.push(arena.intern_scoped(ScopedTypeData::Bound {
                    depth: 0,
                    index: formal_index as u32,
                }));
            } else {
                scoped_arguments.push(arena.intern_scoped(ScopedTypeData::Free(view.arguments[actual_index])));
            }
        }
        let scoped_body = arena.intern_scoped(ScopedTypeData::Applied {
            origin: scoped_origin,
            arguments: scoped_arguments.into_boxed_slice(),
        });
        let lambda_id = arena.intern_lambda(param_kinds, scoped_body, res_kind, None);
        let lambda = store.type_lambda(lambda_id);
        (store.kind_of(lambda) == variable_kind).then_some(lambda)
    }

    /// Rewrites solved inference variables inside a contextual expectation
    /// while retaining unresolved variables for later constraints. This is
    /// intentionally term-preserving: a callable can have a known parameter
    /// type while its return type is still being inferred.
    pub fn term_for_expected(&self, term: &InferenceTerm) -> InferenceTerm {
        match term {
            InferenceTerm::Canonical(ty) => InferenceTerm::Canonical(*ty),
            InferenceTerm::Rigid(rigid) => InferenceTerm::Rigid(*rigid),
            InferenceTerm::Var(variable) => self
                .slot_by_representative(*variable)
                .and_then(|slot| slot.substitution)
                .map(InferenceTerm::Canonical)
                .unwrap_or_else(|| InferenceTerm::Var(self.find_var(*variable))),
            InferenceTerm::Applied { origin, arguments } => InferenceTerm::Applied {
                origin: Box::new(self.term_for_expected(origin)),
                arguments: arguments
                    .iter()
                    .map(|argument| self.static_argument_for_expected(argument))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            },
            InferenceTerm::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => InferenceTerm::StaticApplication {
                definition: definition.clone(),
                arguments: arguments
                    .iter()
                    .map(|argument| self.static_argument_for_expected(argument))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                result_kind: *result_kind,
            },
            InferenceTerm::StaticData {
                domain,
                constructor,
                arguments,
            } => InferenceTerm::StaticData {
                domain: *domain,
                constructor: *constructor,
                arguments: arguments
                    .iter()
                    .map(|argument| self.static_argument_for_expected(argument))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            },
            InferenceTerm::ExactCase { variant, enum_type } => InferenceTerm::ExactCase {
                variant: *variant,
                enum_type: Box::new(self.term_for_expected(enum_type)),
            },
            InferenceTerm::Union(members) => InferenceTerm::Union(
                members
                    .iter()
                    .map(|member| self.term_for_expected(member))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::Intersection(members) => InferenceTerm::Intersection(
                members
                    .iter()
                    .map(|member| self.term_for_expected(member))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::Tuple(shape) => InferenceTerm::Tuple(shape.map(|term| self.term_for_expected(term))),
            InferenceTerm::Callable(callable) => InferenceTerm::Callable(InferenceCallable {
                parameters: callable
                    .parameters
                    .iter()
                    .map(|parameter| InferenceCallableParameter {
                        label: parameter.label.clone(),
                        term: self.term_for_expected(&parameter.term),
                        rest: parameter.rest,
                        rest_value: parameter.rest_value,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                return_type: Box::new(self.term_for_expected(&callable.return_type)),
            }),
            InferenceTerm::Record(record) => InferenceTerm::Record(InferenceRecord {
                fields: record
                    .fields
                    .iter()
                    .map(|field| InferenceRecordField {
                        key: field.key.clone(),
                        term: self.term_for_expected(&field.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                tail: record.tail.clone(),
            }),
            InferenceTerm::Family(family) => InferenceTerm::Family(
                family
                    .iter()
                    .map(|member| InferenceFamilyMember {
                        operation: member.operation.clone(),
                        member_kind: member.member_kind,
                        term: self.term_for_expected(&member.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::AssociatedProjection {
                subject,
                trait_ref,
                requirement,
            } => InferenceTerm::AssociatedProjection {
                subject: Box::new(self.term_for_expected(subject)),
                trait_ref: InferenceTraitRef {
                    declaration: trait_ref.declaration.clone(),
                    arguments: trait_ref
                        .arguments
                        .iter()
                        .map(|arg| self.term_for_expected(arg))
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                },
                requirement: requirement.clone(),
            },
            InferenceTerm::TypeMemberProjection {
                subject,
                selector,
                arguments,
                source_declaration,
                result_kind,
            } => InferenceTerm::TypeMemberProjection {
                subject: match subject {
                    InferenceProjectionSubject::Type(term) => InferenceProjectionSubject::Type(Box::new(self.term_for_expected(term))),
                    InferenceProjectionSubject::RecordRow(row) => InferenceProjectionSubject::RecordRow(self.record_for_expected(row)),
                },
                selector: selector.clone(),
                arguments: arguments
                    .iter()
                    .map(|argument| match argument {
                        InferenceTypeMemberArgument::Type(term) => InferenceTypeMemberArgument::Type(self.term_for_expected(term)),
                        InferenceTypeMemberArgument::Const(value) => InferenceTypeMemberArgument::Const(value.clone()),
                        InferenceTypeMemberArgument::RecordRow(row) => InferenceTypeMemberArgument::RecordRow(self.record_for_expected(row)),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                source_declaration: source_declaration.clone(),
                result_kind: *result_kind,
            },
            InferenceTerm::TypePack(elements) => {
                InferenceTerm::TypePack(elements.iter().map(|elem| self.term_for_expected(elem)).collect::<Vec<_>>().into_boxed_slice())
            }
            InferenceTerm::OpenTypePack { fixed, remainder } => InferenceTerm::OpenTypePack {
                fixed: fixed.iter().map(|elem| self.term_for_expected(elem)).collect::<Vec<_>>().into_boxed_slice(),
                remainder: remainder.map(|term| self.term_for_expected(term)),
            },
            InferenceTerm::LabeledTypePack(elements) => InferenceTerm::LabeledTypePack(
                elements
                    .iter()
                    .map(|elem| InferenceLabeledTypePackElement {
                        label: elem.label.clone(),
                        term: self.term_for_expected(&elem.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => InferenceTerm::OpenLabeledTypePack {
                fixed: fixed
                    .iter()
                    .map(|elem| InferenceLabeledTypePackElement {
                        label: elem.label.clone(),
                        term: self.term_for_expected(&elem.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                remainder: remainder.map(|term| self.term_for_expected(term)),
            },
            InferenceTerm::CompleteTypePack { positionals, labeled } => InferenceTerm::CompleteTypePack {
                positionals: Box::new(self.term_for_expected(positionals)),
                labeled: Box::new(self.term_for_expected(labeled)),
            },
            InferenceTerm::TypePackConcat(segments) => {
                InferenceTerm::TypePackConcat(segments.iter().map(|seg| self.term_for_expected(seg)).collect::<Vec<_>>().into_boxed_slice())
            }
            InferenceTerm::LabeledTypePackConcat(segments) => {
                InferenceTerm::LabeledTypePackConcat(segments.iter().map(|seg| self.term_for_expected(seg)).collect::<Vec<_>>().into_boxed_slice())
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => InferenceTerm::TupleFromPacks {
                positionals: Box::new(self.term_for_expected(positionals)),
                labeled: Box::new(self.term_for_expected(labeled)),
            },
            InferenceTerm::PackFromPacks { positionals, labeled } => InferenceTerm::PackFromPacks {
                positionals: Box::new(self.term_for_expected(positionals)),
                labeled: Box::new(self.term_for_expected(labeled)),
            },
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => InferenceTerm::CallableFromPacks {
                positionals: Box::new(self.term_for_expected(positionals)),
                labeled: Box::new(self.term_for_expected(labeled)),
                return_type: Box::new(self.term_for_expected(return_type)),
            },
            InferenceTerm::PackProjection { subject, lane } => InferenceTerm::PackProjection {
                subject: Box::new(self.term_for_expected(subject)),
                lane: *lane,
            },
        }
    }

    fn record_for_expected(&self, record: &InferenceRecord) -> InferenceRecord {
        let normalized = self.normalized_record_row(record);
        InferenceRecord {
            fields: normalized
                .fields
                .iter()
                .map(|field| InferenceRecordField {
                    key: field.key.clone(),
                    term: self.term_for_expected(&field.ty),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            tail: match normalized.tail {
                RecordRowTermTail::Closed => InferenceRecordTail::Closed,
                RecordRowTermTail::Parameter(parameter) => InferenceRecordTail::Parameter(parameter),
                RecordRowTermTail::Projection(projection) => InferenceRecordTail::Projection(projection),
                RecordRowTermTail::Var(variable) => InferenceRecordTail::Var(variable),
                RecordRowTermTail::Anonymous(rem) => InferenceRecordTail::Anonymous(Box::new(rem)),
            },
        }
    }

    fn static_argument_for_expected(&self, argument: &InferenceStaticArgument) -> InferenceStaticArgument {
        match argument {
            InferenceStaticArgument::Term(term) => {
                if let InferenceTerm::Var(variable) = term
                    && let Some(value) = self.solved_value_for_var(*variable)
                {
                    return InferenceStaticArgument::Value(value);
                }
                InferenceStaticArgument::Term(self.term_for_expected(term))
            }
            InferenceStaticArgument::RecordRow(row) => InferenceStaticArgument::RecordRow(InferenceRecord {
                fields: row
                    .fields
                    .iter()
                    .map(|field| InferenceRecordField {
                        key: field.key.clone(),
                        term: self.term_for_expected(&field.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                tail: row.tail.clone(),
            }),
            InferenceStaticArgument::DynamicType => InferenceStaticArgument::DynamicType,
            InferenceStaticArgument::Value(value) => InferenceStaticArgument::Value(*value),
        }
    }

    /// Converts a `TypeTerm` to an `InferenceTerm`.
    pub fn type_term_to_inference(
        &self,
        term: &TypeTerm,
        subst: &HashMap<TypeParameterId, InferenceTerm>,
        store: &TypeStore,
    ) -> Result<InferenceTerm, InferenceFailureReason> {
        match term {
            TypeTerm::Canonical(ty) => Ok(self.type_id_to_inference(*ty, subst, store)),
            TypeTerm::SelfType(_) => Err(InferenceFailureReason::UnresolvedSelf),
            TypeTerm::Infer(v) => Ok(InferenceTerm::Var(*v)),
        }
    }

    /// Solves all accumulated constraints.
    pub fn solve(&mut self, store: &mut TypeStore, hierarchy: &dyn TypeHierarchy) -> InferenceOutcome {
        let control = CheckerControl::default();
        self.solve_with_control(store, hierarchy, &control)
    }

    /// Propagates constraints until a fixed point is reached without terminalizing frame/root underconstraint.
    pub fn propagate_with_control(
        &mut self,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        control: &CheckerControl,
    ) -> Result<bool, Box<InferenceOutcome>> {
        #[cfg(feature = "perf-observability")]
        {
            let context = telos_observability::PerfContext::current_thread();
            context.record_counter(telos_observability::PerfCounter::GenericInferenceSolveCalls, 1);
            context.record_distribution_sample("generic_inference_constraints_per_solve", self.constraints.len() as u64);
        }
        let mut any_changed = false;
        control.begin_scc_round();
        loop {
            if control.is_cancelled() {
                return Err(Box::new(InferenceOutcome::Cancelled));
            }
            if let Err(report) = control.charge_scc_iteration() {
                return Err(Box::new(InferenceOutcome::BudgetExceeded(report)));
            }
            let mut changed = false;
            let wave_len = self.dirty_constraints.len();
            for _ in 0..wave_len {
                let Some(constraint_index) = self.dirty_constraints.pop_front() else {
                    break;
                };
                if let Some(slot) = self.in_dirty_queue.get_mut(constraint_index as usize) {
                    *slot = false;
                }
                #[cfg(feature = "perf-observability")]
                telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericInferenceConstraintsVisited, 1);
                if control.is_cancelled() {
                    return Err(Box::new(InferenceOutcome::Cancelled));
                }
                if let Err(report) = control.charge_step() {
                    return Err(Box::new(InferenceOutcome::BudgetExceeded(report)));
                }
                if self
                    .lexically_proven_constraints
                    .get(&constraint_index)
                    .is_some_and(GenericEquivalenceProof::is_proven)
                {
                    self.residual_obligations.remove(&constraint_index);
                    continue;
                }
                // Retrying a constraint invalidates its previous residual
                // state. If it is still unresolved, the projection branch
                // records it again during this evaluation.
                self.residual_obligations.remove(&constraint_index);
                self.active_constraint_index = Some(constraint_index);
                let constraint = self.constraints[constraint_index as usize].clone();
                let effect = match &constraint.relation {
                    InferenceRelation::Equivalent(left, right) => self.unify_terms(left, right, store),
                    InferenceRelation::Subtype(sub, sup) => match self.subtype_terms(sub, sup, store, hierarchy, control) {
                        Ok(effect) => Ok(effect),
                        Err(SubtypeTermError::Failure(failure)) => Err(failure),
                        Err(SubtypeTermError::Outcome(outcome)) => {
                            self.active_constraint_index = None;
                            return Err(outcome);
                        }
                    },
                };
                self.active_constraint_index = None;
                match effect {
                    Ok(effect) => {
                        changed |= effect.is_changed();
                        self.record_bound_origin(&constraint.relation, constraint.origin.clone(), constraint_index, store);
                        self.record_variable_constraint_indices(&constraint.relation, constraint_index);
                    }
                    Err(failure) => {
                        let related = self.related_constraint_indices(&constraint.relation);
                        return Err(Box::new(self.failure_outcome_with_related(
                            failure,
                            Some(constraint_index),
                            Some(constraint.origin.clone()),
                            &related,
                        )));
                    }
                }
            }

            if !self.dirty_edges.is_empty() {
                let effect = self.propagate_subtype_edges(store, hierarchy, control)?;
                changed |= effect.is_changed();
            }

            // Try to resolve remaining dirty var_terms
            let dirty_var_terms = std::mem::take(&mut self.dirty_var_terms);
            for var in dirty_var_terms {
                if control.is_cancelled() {
                    return Err(Box::new(InferenceOutcome::Cancelled));
                }
                if let Err(report) = control.charge_step() {
                    return Err(Box::new(InferenceOutcome::BudgetExceeded(report)));
                }
                let rep = self.find_var(var);
                let Some(term) = self.slot(rep).and_then(|slot| slot.deferred_term.clone()) else {
                    continue;
                };
                if self.slot(rep).is_some_and(|slot| slot.substitution.is_none()) && !self.term_has_projection(&term, store) {
                    if let Ok(ty) = self.materialize(&term, store) {
                        match self.bind(rep, ty, store) {
                            Ok(effect) => changed |= effect.is_changed(),
                            Err(failure) => {
                                return Err(Box::new(self.failure_outcome(failure, None, None)));
                            }
                        }
                    }
                }
            }

            // Try to resolve from lower/upper bounds for variables whose bounds or bindings changed
            let dirty_bounds = std::mem::take(&mut self.dirty_bound_vars);
            let vars_to_check: BTreeSet<InferVarId> = dirty_bounds.into_iter().map(|v| self.find_var(v)).collect();
            let mut validation_vars: BTreeSet<InferVarId> = vars_to_check.clone();
            for rep in vars_to_check {
                if control.is_cancelled() {
                    return Err(Box::new(InferenceOutcome::Cancelled));
                }
                if let Err(report) = control.charge_step() {
                    return Err(Box::new(InferenceOutcome::BudgetExceeded(report)));
                }
                if self.slot(rep).is_some_and(|slot| slot.substitution.is_none() && slot.deferred_term.is_none()) {
                    let lowers = self.slot(rep).map(|slot| slot.lower_bounds.clone()).unwrap_or_default();
                    if !lowers.is_empty() {
                        let candidate = store.union(&lowers);
                        let uppers = self.slot(rep).map(|slot| slot.upper_bounds.clone()).unwrap_or_default();
                        if !uppers.is_empty() {
                            let mut ok = true;
                            let mut failed_upper = None;
                            for upper in uppers {
                                if !Self::check_subtype_with_control(store, hierarchy, candidate, upper, control)? {
                                    ok = false;
                                    failed_upper = Some(upper);
                                    break;
                                }
                            }
                            if !ok {
                                let failure = InferenceFailureReason::ConflictingBounds {
                                    var: rep,
                                    lower: candidate,
                                    upper: failed_upper.expect("failed upper recorded with non-empty failure"),
                                };
                                let upper = match &failure {
                                    InferenceFailureReason::ConflictingBounds { upper, .. } => *upper,
                                    _ => unreachable!("bound reconciliation creates ConflictingBounds"),
                                };
                                let (constraint_index, origin) = self.bound_origin(rep, upper);
                                return Err(Box::new(self.failure_outcome(failure, constraint_index, origin)));
                            }
                        }
                        match self.bind(rep, candidate, store) {
                            Ok(effect) => {
                                changed |= effect.is_changed();
                                validation_vars.insert(rep);
                            }
                            Err(failure) => {
                                return Err(Box::new(self.failure_outcome(failure, None, None)));
                            }
                        }
                    } else {
                        let uppers = self.slot(rep).map(|slot| slot.upper_bounds.clone()).unwrap_or_default();
                        if !uppers.is_empty() {
                            if let Some(candidate) = self.context_selection_candidate(rep, &uppers) {
                                let mut failed_upper = None;
                                for &upper in &uppers {
                                    if upper != candidate && !Self::check_subtype_with_control(store, hierarchy, candidate, upper, control)? {
                                        failed_upper = Some(upper);
                                        break;
                                    }
                                }
                                if let Some(failed_upper) = failed_upper {
                                    let failure = InferenceFailureReason::ConflictingBounds {
                                        var: rep,
                                        lower: candidate,
                                        upper: failed_upper,
                                    };
                                    let (constraint_index, origin) = self.bound_origin(rep, failed_upper);
                                    return Err(Box::new(self.failure_outcome(failure, constraint_index, origin)));
                                }
                                match self.bind(rep, candidate, store) {
                                    Ok(effect) => {
                                        changed |= effect.is_changed();
                                        validation_vars.insert(rep);
                                    }
                                    Err(failure) => {
                                        return Err(Box::new(self.failure_outcome(failure, None, None)));
                                    }
                                }
                            } else if uppers.len() == 1 && !self.is_declaration_restriction_only(rep, uppers[0]) {
                                match self.bind(rep, uppers[0], store) {
                                    Ok(effect) => {
                                        changed |= effect.is_changed();
                                        validation_vars.insert(rep);
                                    }
                                    Err(failure) => {
                                        return Err(Box::new(self.failure_outcome(failure, None, None)));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // A value/equivalence constraint may bind a variable before a
            // declaration restriction is revisited. Validate both directions
            // after every reconciliation pass so source lower bounds such as
            // `Number <: T` cannot be silently bypassed by an argument-derived
            // substitution.
            for rep in validation_vars {
                let Some(candidate) = self.slot(rep).and_then(|slot| slot.substitution) else {
                    continue;
                };
                let lowers = self.slot(rep).map(|slot| slot.lower_bounds.clone()).unwrap_or_default();
                for lower in lowers {
                    if !Self::check_subtype_with_control(store, hierarchy, lower, candidate, control)? {
                        let (constraint_index, origin) = self.bound_origin(rep, lower);
                        return Err(Box::new(self.failure_outcome(
                            InferenceFailureReason::ConflictingBounds {
                                var: rep,
                                lower,
                                upper: candidate,
                            },
                            constraint_index,
                            origin,
                        )));
                    }
                }
                let uppers = self.slot(rep).map(|slot| slot.upper_bounds.clone()).unwrap_or_default();
                for upper in uppers {
                    if !Self::check_subtype_with_control(store, hierarchy, candidate, upper, control)? {
                        let (constraint_index, origin) = self.bound_origin(rep, upper);
                        return Err(Box::new(self.failure_outcome(
                            InferenceFailureReason::ConflictingBounds {
                                var: rep,
                                lower: candidate,
                                upper,
                            },
                            constraint_index,
                            origin,
                        )));
                    }
                }
            }

            any_changed |= changed;
            if !changed
                && self.dirty_constraints.is_empty()
                && self.dirty_var_terms.is_empty()
                && self.dirty_bound_vars.is_empty()
                && self.dirty_edges.is_empty()
            {
                break;
            }
        }

        Ok(any_changed)
    }

    fn build_solution(&self, frame_filter: Option<InferenceFrameId>) -> InferenceSolution {
        let mut substitutions = HashMap::new();
        let mut value_substitutions = HashMap::new();
        let mut support = HashMap::new();
        for slot in &self.slots {
            let rep = self.find_var(slot.id);
            if let Some(rep_slot) = self.slot(rep) {
                if let Some(ty) = rep_slot.substitution {
                    substitutions.insert(slot.id, ty);
                }
                if let Some(value) = rep_slot.value_substitution {
                    value_substitutions.insert(slot.id, value);
                }
            }
            if frame_filter.is_none_or(|frame| slot.frame == frame) {
                if let Some(slot_support) = slot.support {
                    support.insert(slot.id, slot_support);
                }
            }
        }
        InferenceSolution {
            substitutions,
            value_substitutions,
            support,
        }
    }

    /// Classifies the completion outcome for variables owned by a specific frame.
    pub fn finish_frame(&self, frame: InferenceFrameId) -> InferenceOutcome {
        let mut unsolved = Vec::new();
        for slot in &self.slots {
            if slot.frame == frame {
                let rep = self.find_var(slot.id);
                let is_solved = self
                    .slot(rep)
                    .is_some_and(|rep_slot| rep_slot.substitution.is_some() || rep_slot.value_substitution.is_some());
                if !is_solved {
                    unsolved.push(slot.id);
                }
            }
        }

        if !unsolved.is_empty() || self.residual_blocks_frame(frame) {
            InferenceOutcome::Underconstrained(UnderconstrainedInference { unsolved_vars: unsolved })
        } else {
            InferenceOutcome::Solved(self.build_solution(Some(frame)))
        }
    }

    /// Classifies the completion outcome across all variables in the graph.
    pub fn finish_root(&self) -> InferenceOutcome {
        let mut unsolved = Vec::new();
        for slot in &self.slots {
            let rep = self.find_var(slot.id);
            let is_solved = self
                .slot(rep)
                .is_some_and(|rep_slot| rep_slot.substitution.is_some() || rep_slot.value_substitution.is_some());
            if !is_solved {
                unsolved.push(slot.id);
            }
        }

        if !unsolved.is_empty() || !self.residual_obligations.is_empty() {
            InferenceOutcome::Underconstrained(UnderconstrainedInference { unsolved_vars: unsolved })
        } else {
            InferenceOutcome::Solved(self.build_solution(None))
        }
    }

    pub fn term_substitute_variables(&self, term: &InferenceTerm) -> InferenceTerm {
        match term {
            InferenceTerm::Canonical(ty) => InferenceTerm::Canonical(*ty),
            InferenceTerm::Rigid(rigid) => InferenceTerm::Rigid(*rigid),
            InferenceTerm::Var(v) => {
                let rep = self.find_var(*v);
                if let Some(ty) = self.slot(rep).and_then(|slot| slot.substitution) {
                    InferenceTerm::Canonical(ty)
                } else if rep != *v {
                    InferenceTerm::Var(rep)
                } else {
                    InferenceTerm::Var(*v)
                }
            }
            InferenceTerm::ExactCase { variant, enum_type } => InferenceTerm::ExactCase {
                variant: *variant,
                enum_type: Box::new(self.term_substitute_variables(enum_type)),
            },
            InferenceTerm::Applied { origin, arguments } => InferenceTerm::Applied {
                origin: Box::new(self.term_substitute_variables(origin)),
                arguments: arguments
                    .iter()
                    .map(|arg| match arg {
                        InferenceStaticArgument::Term(t) => {
                            if let InferenceTerm::Var(v) = t
                                && let Some(value) = self.solved_value_for_var(*v)
                            {
                                return InferenceStaticArgument::Value(value);
                            }
                            InferenceStaticArgument::Term(self.term_substitute_variables(t))
                        }
                        InferenceStaticArgument::RecordRow(r) => InferenceStaticArgument::RecordRow(r.clone()),
                        InferenceStaticArgument::DynamicType => InferenceStaticArgument::DynamicType,
                        InferenceStaticArgument::Value(value) => InferenceStaticArgument::Value(*value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            },
            InferenceTerm::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => InferenceTerm::StaticApplication {
                definition: definition.clone(),
                arguments: arguments
                    .iter()
                    .map(|arg| match arg {
                        InferenceStaticArgument::Term(t) => {
                            if let InferenceTerm::Var(v) = t
                                && let Some(value) = self.solved_value_for_var(*v)
                            {
                                return InferenceStaticArgument::Value(value);
                            }
                            InferenceStaticArgument::Term(self.term_substitute_variables(t))
                        }
                        InferenceStaticArgument::RecordRow(r) => InferenceStaticArgument::RecordRow(r.clone()),
                        InferenceStaticArgument::DynamicType => InferenceStaticArgument::DynamicType,
                        InferenceStaticArgument::Value(value) => InferenceStaticArgument::Value(*value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                result_kind: *result_kind,
            },
            InferenceTerm::StaticData {
                domain,
                constructor,
                arguments,
            } => InferenceTerm::StaticData {
                domain: *domain,
                constructor: *constructor,
                arguments: arguments
                    .iter()
                    .map(|arg| match arg {
                        InferenceStaticArgument::Term(t) => InferenceStaticArgument::Term(self.term_substitute_variables(t)),
                        InferenceStaticArgument::RecordRow(r) => InferenceStaticArgument::RecordRow(r.clone()),
                        InferenceStaticArgument::DynamicType => InferenceStaticArgument::DynamicType,
                        InferenceStaticArgument::Value(value) => InferenceStaticArgument::Value(*value),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            },
            InferenceTerm::Union(members) => {
                InferenceTerm::Union(members.iter().map(|m| self.term_substitute_variables(m)).collect::<Vec<_>>().into_boxed_slice())
            }
            InferenceTerm::Intersection(members) => {
                InferenceTerm::Intersection(members.iter().map(|m| self.term_substitute_variables(m)).collect::<Vec<_>>().into_boxed_slice())
            }
            InferenceTerm::Tuple(shape) => InferenceTerm::Tuple(shape.map(|term| self.term_substitute_variables(term))),
            InferenceTerm::Callable(c) => InferenceTerm::Callable(InferenceCallable {
                parameters: c
                    .parameters
                    .iter()
                    .map(|p| InferenceCallableParameter {
                        label: p.label.clone(),
                        term: self.term_substitute_variables(&p.term),
                        rest: p.rest,
                        rest_value: p.rest_value,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                return_type: Box::new(self.term_substitute_variables(&c.return_type)),
            }),
            InferenceTerm::Record(r) => InferenceTerm::Record(InferenceRecord {
                fields: r
                    .fields
                    .iter()
                    .map(|f| InferenceRecordField {
                        key: f.key.clone(),
                        term: self.term_substitute_variables(&f.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                tail: r.tail.clone(),
            }),
            InferenceTerm::Family(family) => InferenceTerm::Family(
                family
                    .iter()
                    .map(|m| InferenceFamilyMember {
                        operation: m.operation.clone(),
                        member_kind: m.member_kind,
                        term: self.term_substitute_variables(&m.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::AssociatedProjection {
                subject,
                trait_ref,
                requirement,
            } => InferenceTerm::AssociatedProjection {
                subject: Box::new(self.term_substitute_variables(subject)),
                trait_ref: InferenceTraitRef {
                    declaration: trait_ref.declaration.clone(),
                    arguments: trait_ref
                        .arguments
                        .iter()
                        .map(|arg| self.term_substitute_variables(arg))
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                },
                requirement: requirement.clone(),
            },
            InferenceTerm::TypeMemberProjection {
                subject,
                selector,
                arguments,
                source_declaration,
                result_kind,
            } => {
                let subject = match subject {
                    InferenceProjectionSubject::Type(term) => InferenceProjectionSubject::Type(Box::new(self.term_substitute_variables(term))),
                    InferenceProjectionSubject::RecordRow(row) => InferenceProjectionSubject::RecordRow(row.clone()),
                };
                let arguments = arguments
                    .iter()
                    .map(|arg| match arg {
                        InferenceTypeMemberArgument::Type(term) => InferenceTypeMemberArgument::Type(self.term_substitute_variables(term)),
                        InferenceTypeMemberArgument::Const(c) => InferenceTypeMemberArgument::Const(c.clone()),
                        InferenceTypeMemberArgument::RecordRow(row) => InferenceTypeMemberArgument::RecordRow(row.clone()),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                InferenceTerm::TypeMemberProjection {
                    subject,
                    selector: selector.clone(),
                    arguments,
                    source_declaration: source_declaration.clone(),
                    result_kind: *result_kind,
                }
            }
            InferenceTerm::TypePack(elements) => InferenceTerm::TypePack(
                elements
                    .iter()
                    .map(|e| self.term_substitute_variables(e))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::OpenTypePack { fixed, remainder } => InferenceTerm::OpenTypePack {
                fixed: fixed.iter().map(|e| self.term_substitute_variables(e)).collect::<Vec<_>>().into_boxed_slice(),
                remainder: remainder.map(|term| self.term_substitute_variables(term)),
            },
            InferenceTerm::LabeledTypePack(elements) => InferenceTerm::LabeledTypePack(
                elements
                    .iter()
                    .map(|e| InferenceLabeledTypePackElement {
                        label: e.label.clone(),
                        term: self.term_substitute_variables(&e.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => InferenceTerm::OpenLabeledTypePack {
                fixed: fixed
                    .iter()
                    .map(|e| InferenceLabeledTypePackElement {
                        label: e.label.clone(),
                        term: self.term_substitute_variables(&e.term),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                remainder: remainder.map(|term| self.term_substitute_variables(term)),
            },
            InferenceTerm::CompleteTypePack { positionals, labeled } => InferenceTerm::CompleteTypePack {
                positionals: Box::new(self.term_substitute_variables(positionals)),
                labeled: Box::new(self.term_substitute_variables(labeled)),
            },
            InferenceTerm::TypePackConcat(segments) => InferenceTerm::TypePackConcat(
                segments
                    .iter()
                    .map(|s| self.term_substitute_variables(s))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::LabeledTypePackConcat(segments) => InferenceTerm::LabeledTypePackConcat(
                segments
                    .iter()
                    .map(|s| self.term_substitute_variables(s))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            InferenceTerm::TupleFromPacks { positionals, labeled } => InferenceTerm::TupleFromPacks {
                positionals: Box::new(self.term_substitute_variables(positionals)),
                labeled: Box::new(self.term_substitute_variables(labeled)),
            },
            InferenceTerm::PackFromPacks { positionals, labeled } => InferenceTerm::PackFromPacks {
                positionals: Box::new(self.term_substitute_variables(positionals)),
                labeled: Box::new(self.term_substitute_variables(labeled)),
            },
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => InferenceTerm::CallableFromPacks {
                positionals: Box::new(self.term_substitute_variables(positionals)),
                labeled: Box::new(self.term_substitute_variables(labeled)),
                return_type: Box::new(self.term_substitute_variables(return_type)),
            },
            InferenceTerm::PackProjection { subject, lane } => InferenceTerm::PackProjection {
                subject: Box::new(self.term_substitute_variables(subject)),
                lane: *lane,
            },
        }
    }

    pub fn term_contains_projection(&self, term: &InferenceTerm) -> bool {
        match term {
            InferenceTerm::AssociatedProjection { .. } | InferenceTerm::TypeMemberProjection { .. } | InferenceTerm::PackProjection { .. } => true,
            InferenceTerm::ExactCase { enum_type, .. } => self.term_contains_projection(enum_type),
            InferenceTerm::Applied { origin, arguments } => {
                self.term_contains_projection(origin)
                    || arguments.iter().any(|arg| match arg {
                        InferenceStaticArgument::Term(t) => self.term_contains_projection(t),
                        InferenceStaticArgument::RecordRow(_) | InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => false,
                    })
            }
            InferenceTerm::StaticData { arguments, .. } => arguments.iter().any(|arg| match arg {
                InferenceStaticArgument::Term(t) => self.term_contains_projection(t),
                InferenceStaticArgument::RecordRow(_) | InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => false,
            }),
            InferenceTerm::StaticApplication { arguments, .. } => arguments.iter().any(|arg| match arg {
                InferenceStaticArgument::Term(t) => self.term_contains_projection(t),
                InferenceStaticArgument::RecordRow(_) | InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => false,
            }),
            InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => members.iter().any(|m| self.term_contains_projection(m)),
            InferenceTerm::Tuple(elems) => elems.terms().any(|term| self.term_contains_projection(term)),
            InferenceTerm::Callable(c) => c.parameters.iter().any(|p| self.term_contains_projection(&p.term)) || self.term_contains_projection(&c.return_type),
            InferenceTerm::Record(r) => r.fields.iter().any(|f| self.term_contains_projection(&f.term)),
            InferenceTerm::Family(members) => members.iter().any(|m| self.term_contains_projection(&m.term)),
            InferenceTerm::TypePack(elements) => elements.iter().any(|e| self.term_contains_projection(e)),
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                fixed.iter().any(|e| self.term_contains_projection(e)) || remainder.term().is_some_and(|term| self.term_contains_projection(term))
            }
            InferenceTerm::LabeledTypePack(elements) => elements.iter().any(|e| self.term_contains_projection(&e.term)),
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|e| self.term_contains_projection(&e.term)) || remainder.term().is_some_and(|term| self.term_contains_projection(term))
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => self.term_contains_projection(positionals) || self.term_contains_projection(labeled),
            InferenceTerm::TypePackConcat(segments) => segments.iter().any(|s| self.term_contains_projection(s)),
            InferenceTerm::LabeledTypePackConcat(segments) => segments.iter().any(|s| self.term_contains_projection(s)),
            InferenceTerm::TupleFromPacks { positionals, labeled } => self.term_contains_projection(positionals) || self.term_contains_projection(labeled),
            InferenceTerm::PackFromPacks { positionals, labeled } => self.term_contains_projection(positionals) || self.term_contains_projection(labeled),
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => self.term_contains_projection(positionals) || self.term_contains_projection(labeled) || self.term_contains_projection(return_type),
            _ => false,
        }
    }

    /// Solves all accumulated constraints while consuming the caller's shared
    /// cancellation token and query budget.
    pub fn solve_with_control(&mut self, store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, control: &CheckerControl) -> InferenceOutcome {
        match self.propagate_with_control(store, hierarchy, control) {
            Ok(_) => self.finish_root(),
            Err(outcome) => *outcome,
        }
    }

    pub(crate) fn failure_outcome(
        &mut self,
        failure: InferenceFailureReason,
        constraint_index: Option<u32>,
        origin: Option<ConstraintOrigin>,
    ) -> InferenceOutcome {
        self.failure_outcome_with_related(failure, constraint_index, origin, &[])
    }

    fn failure_outcome_with_related(
        &mut self,
        failure: InferenceFailureReason,
        constraint_index: Option<u32>,
        origin: Option<ConstraintOrigin>,
        related_constraint_indices: &[u32],
    ) -> InferenceOutcome {
        self.mark_failure(&failure);
        if matches!(failure, InferenceFailureReason::MissingVariableMetadata { .. }) {
            InferenceOutcome::InternalFailure(failure)
        } else {
            let mut constraint_indices = related_constraint_indices.to_vec();
            if let Some(index) = constraint_index {
                constraint_indices.push(index);
            }
            if let InferenceFailureReason::ConflictingBounds { var, lower, upper } = &failure {
                let rep = self.find_var(*var);
                for bound in [*lower, *upper] {
                    if let Some((index, _)) = self.slot(rep).and_then(|slot| slot.bound_origins.get(&bound)) {
                        constraint_indices.push(*index);
                    }
                }
            }
            constraint_indices.sort_unstable();
            constraint_indices.dedup();
            constraint_indices.truncate(4);
            InferenceOutcome::Conflicting(InferenceConflict {
                constraint_indices: constraint_indices.into_boxed_slice(),
                constraint_index,
                origin,
                failure,
            })
        }
    }

    fn record_variable_constraint_indices(&mut self, relation: &InferenceRelation, constraint_index: u32) {
        let terms = match relation {
            InferenceRelation::Equivalent(left, right) | InferenceRelation::Subtype(left, right) => [left, right],
        };
        for term in terms {
            for variable in self.term_variables(term) {
                let representative = self.find_var(variable);
                if let Some(slot) = self.slot_mut(representative) {
                    if !slot.constraint_indices.contains(&constraint_index) {
                        slot.constraint_indices.push(constraint_index);
                    }
                }
            }
        }
    }

    fn related_constraint_indices(&self, relation: &InferenceRelation) -> Vec<u32> {
        let terms = match relation {
            InferenceRelation::Equivalent(left, right) | InferenceRelation::Subtype(left, right) => [left, right],
        };
        let mut indices = Vec::new();
        for term in terms {
            for variable in self.term_variables(term) {
                let representative = self.find_var(variable);
                if let Some(slot) = self.slot(representative) {
                    indices.extend(slot.constraint_indices.iter().copied());
                }
            }
        }
        indices.sort_unstable();
        indices.dedup();
        indices
    }

    fn bound_origin(&self, rep: InferVarId, ty: TypeId) -> (Option<u32>, Option<ConstraintOrigin>) {
        self.slot(rep)
            .and_then(|slot| slot.bound_origins.get(&ty))
            .map(|(index, origin)| (Some(*index), Some(origin.clone())))
            .unwrap_or((None, None))
    }

    fn record_bound_origin(&mut self, relation: &InferenceRelation, origin: ConstraintOrigin, constraint_index: u32, store: &mut TypeStore) {
        let role = Self::role_for_origin(&origin);
        match relation {
            InferenceRelation::Subtype(InferenceTerm::Var(variable), term) => {
                let representative = self.find_var(*variable);
                if let Ok(ty) = self.materialize(term, store) {
                    if let Some(slot) = self.slot_mut(representative) {
                        slot.bound_origins.entry(ty).or_insert((constraint_index, origin));
                    }
                    self.record_bound_role(representative, ty, role);
                }
            }
            InferenceRelation::Subtype(term, InferenceTerm::Var(variable)) => {
                let representative = self.find_var(*variable);
                if let Ok(ty) = self.materialize(term, store) {
                    if let Some(slot) = self.slot_mut(representative) {
                        slot.bound_origins.entry(ty).or_insert((constraint_index, origin));
                    }
                    self.record_bound_role(representative, ty, role);
                }
            }
            _ => {}
        }
    }

    fn record_bound_role(&mut self, variable: InferVarId, ty: TypeId, role: InferenceConstraintRole) {
        if let Some(slot) = self.slot_mut(variable) {
            let roles = slot.bound_roles.entry(ty).or_default();
            if !roles.contains(&role) {
                roles.push(role);
            }
        }
    }

    fn is_declaration_restriction_only(&self, variable: InferVarId, ty: TypeId) -> bool {
        let representative = self.find_var(variable);
        self.slot(representative)
            .and_then(|slot| slot.bound_roles.get(&ty))
            .is_some_and(|roles| !roles.is_empty() && roles.iter().all(|role| *role == InferenceConstraintRole::DeclarationRestriction))
    }

    fn context_selection_candidate(&self, variable: InferVarId, bounds: &[TypeId]) -> Option<TypeId> {
        let representative = self.find_var(variable);
        let roles_for_rep = &self.slot(representative)?.bound_roles;
        bounds.iter().copied().find(|ty| {
            roles_for_rep
                .get(ty)
                .is_some_and(|roles| roles.contains(&InferenceConstraintRole::ContextSelection))
        })
    }

    /// Refutes settled relations from a proper `Pack` to a symbolic lane.
    ///
    /// Propagation keeps a relation that mentions a projection pending, because
    /// normalization may still reduce it. A proper `Pack` is atomic in the
    /// solver, so nothing revisits such a relation once its variables are
    /// solved, and it would otherwise be accepted without ever being decided.
    ///
    /// Callers run this after projection normalization reaches its fixpoint. A
    /// `PackFromPacks` that survives normalization has a lane of unknown length,
    /// which the canonical relation refutes for every proper `Pack`.
    pub(crate) fn refute_settled_pack_lane_relations(
        &mut self,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        control: &CheckerControl,
    ) -> Result<(), Box<InferenceOutcome>> {
        for (constraint_index, constraint) in self.constraints.clone().iter().enumerate() {
            let InferenceRelation::Subtype(sub, sup) = &constraint.relation else {
                continue;
            };
            if self.term_has_unresolved_variables(sub) || self.term_has_unresolved_variables(sup) || !self.term_has_projection(sup, store) {
                continue;
            }
            let (Ok(sub_ty), Ok(sup_ty)) = (self.materialize(sub, store), self.materialize(sup, store)) else {
                continue;
            };
            if !matches!((store.get(sub_ty), store.get(sup_ty)), (TypeData::Pack(_), TypeData::PackFromPacks { .. }))
                || Self::check_subtype_with_control(store, hierarchy, sub_ty, sup_ty, control)?
            {
                continue;
            }
            let failure = InferenceFailureReason::StructuralMismatch {
                left: Box::new(sub.clone()),
                right: Box::new(sup.clone()),
            };
            let related = self.related_constraint_indices(&constraint.relation);
            return Err(Box::new(self.failure_outcome_with_related(
                failure,
                Some(constraint_index as u32),
                Some(constraint.origin.clone()),
                &related,
            )));
        }
        Ok(())
    }

    #[allow(clippy::result_large_err)]
    fn propagate_subtype_edges(
        &mut self,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        control: &CheckerControl,
    ) -> Result<SolveEffect, Box<InferenceOutcome>> {
        let dirty = std::mem::take(&mut self.dirty_edges);
        let mut changed = false;
        for edge_id in dirty {
            if control.is_cancelled() {
                return Err(Box::new(InferenceOutcome::Cancelled));
            }
            if let Err(report) = control.charge_step() {
                return Err(Box::new(InferenceOutcome::BudgetExceeded(report)));
            }
            let edge = self.subtype_edges[edge_id.0 as usize];
            let sub = self.find_var(edge.sub);
            let sup = self.find_var(edge.sup);
            if sub == sup {
                continue;
            }
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceEdgeEvaluations, 1);

            let sub_ty = self.slot(sub).and_then(|slot| slot.substitution);
            let sup_ty = self.slot(sup).and_then(|slot| slot.substitution);
            match (sub_ty, sup_ty) {
                (Some(sub_ty), Some(sup_ty)) => {
                    if !Self::check_subtype_with_control(store, hierarchy, sub_ty, sup_ty, control)? {
                        let failure = InferenceFailureReason::StructuralMismatch {
                            left: Box::new(InferenceTerm::Var(sub)),
                            right: Box::new(InferenceTerm::Var(sup)),
                        };
                        return Err(Box::new(self.failure_outcome(failure, None, None)));
                    }
                }
                (Some(sub_ty), None) => {
                    let added = self.add_lower_bound(sup, sub_ty);
                    changed |= added;
                    if added {
                        self.propagate_variable_evidence(sub, sup);
                    }
                }
                (None, Some(sup_ty)) => {
                    changed |= self.add_upper_bound(sub, sup_ty);
                }
                (None, None) => {
                    let lower_count = self.slot(sub).map_or(0, |slot| slot.lower_bounds.len());
                    for i in 0..lower_count {
                        let Some(lower) = self.slot(sub).and_then(|slot| slot.lower_bounds.get(i).copied()) else {
                            break;
                        };
                        #[cfg(feature = "perf-observability")]
                        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceBoundElementsCopied, 1);
                        let added = self.add_lower_bound(sup, lower);
                        changed |= added;
                        if added {
                            self.propagate_variable_evidence(sub, sup);
                        }
                    }
                    let upper_count = self.slot(sup).map_or(0, |slot| slot.upper_bounds.len());
                    for i in 0..upper_count {
                        let Some(upper) = self.slot(sup).and_then(|slot| slot.upper_bounds.get(i).copied()) else {
                            break;
                        };
                        #[cfg(feature = "perf-observability")]
                        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::InferenceBoundElementsCopied, 1);
                        changed |= self.add_upper_bound(sub, upper);
                    }
                }
            }
        }
        Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
    }

    #[cfg(test)]
    #[allow(clippy::result_large_err)]
    fn propagate_subtype_edges_reference(
        &mut self,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        control: &CheckerControl,
    ) -> Result<SolveEffect, Box<InferenceOutcome>> {
        let edges = self.subtype_edges.clone();
        let mut changed = false;
        for edge in edges {
            if control.is_cancelled() {
                return Err(Box::new(InferenceOutcome::Cancelled));
            }
            if let Err(report) = control.charge_step() {
                return Err(Box::new(InferenceOutcome::BudgetExceeded(report)));
            }
            let sub = self.find_var(edge.sub);
            let sup = self.find_var(edge.sup);
            if sub == sup {
                continue;
            }

            let sub_ty = self.slot(sub).and_then(|slot| slot.substitution);
            let sup_ty = self.slot(sup).and_then(|slot| slot.substitution);
            match (sub_ty, sup_ty) {
                (Some(sub_ty), Some(sup_ty)) => {
                    if !Self::check_subtype_with_control(store, hierarchy, sub_ty, sup_ty, control)? {
                        let failure = InferenceFailureReason::StructuralMismatch {
                            left: Box::new(InferenceTerm::Var(sub)),
                            right: Box::new(InferenceTerm::Var(sup)),
                        };
                        return Err(Box::new(self.failure_outcome(failure, None, None)));
                    }
                }
                (Some(sub_ty), None) => {
                    let added = self.add_lower_bound(sup, sub_ty);
                    changed |= added;
                    if added {
                        self.propagate_variable_evidence(sub, sup);
                    }
                }
                (None, Some(sup_ty)) => {
                    changed |= self.add_upper_bound(sub, sup_ty);
                }
                (None, None) => {
                    let lower_bounds = self.slot(sub).map(|slot| slot.lower_bounds.clone()).unwrap_or_default();
                    for lower in lower_bounds {
                        let added = self.add_lower_bound(sup, lower);
                        changed |= added;
                        if added {
                            self.propagate_variable_evidence(sub, sup);
                        }
                    }
                    let upper_bounds = self.slot(sup).map(|slot| slot.upper_bounds.clone()).unwrap_or_default();
                    for upper in upper_bounds {
                        changed |= self.add_upper_bound(sub, upper);
                    }
                }
            }
        }
        Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
    }

    fn add_lower_bound(&mut self, variable: InferVarId, ty: TypeId) -> bool {
        let representative = self.find_var(variable);
        let Some(slot) = self.slot_mut(representative) else {
            return false;
        };
        if slot.lower_bounds.contains(&ty) {
            false
        } else {
            slot.lower_bounds.push(ty);
            self.dirty_bound_vars.insert(representative);
            self.enqueue_outgoing_edges(representative);
            true
        }
    }

    fn add_upper_bound(&mut self, variable: InferVarId, ty: TypeId) -> bool {
        let representative = self.find_var(variable);
        let Some(slot) = self.slot_mut(representative) else {
            return false;
        };
        if slot.upper_bounds.contains(&ty) {
            false
        } else {
            slot.upper_bounds.push(ty);
            self.dirty_bound_vars.insert(representative);
            self.enqueue_incoming_edges(representative);
            true
        }
    }

    fn propagate_variable_evidence(&mut self, from: InferVarId, to: InferVarId) {
        let from_rep = self.find_var(from);
        let support = self.slot_by_representative(from_rep).and_then(|slot| slot.support);
        let proof = self.slot_by_representative(from_rep).and_then(|slot| slot.proof.clone());
        if let Some(support) = support {
            self.record_variable_support(to, support);
        }
        if let Some(proof) = proof {
            self.record_variable_proof(to, proof);
        }
    }

    /// Returns whether an inference term contains a generic variable.
    pub fn term_has_variables(&self, term: &InferenceTerm) -> bool {
        !self.term_variables(term).is_empty()
    }

    /// Solved variables remain in original terms for support/proof publication,
    /// but must not prevent materialized recursive bounds from reaching the
    /// canonical relation engine.
    fn term_has_unresolved_variables(&self, term: &InferenceTerm) -> bool {
        match term {
            InferenceTerm::Var(variable) => {
                let representative = self.find_var(*variable);
                self.slot(representative)
                    .is_some_and(|slot| slot.substitution.is_none() && slot.value_substitution.is_none())
            }
            InferenceTerm::Applied { origin, arguments } => {
                self.term_has_unresolved_variables(origin) || arguments.iter().any(|argument| self.static_argument_has_unresolved_variables(argument))
            }
            InferenceTerm::StaticData { arguments, .. } => arguments.iter().any(|argument| self.static_argument_has_unresolved_variables(argument)),
            InferenceTerm::StaticApplication { arguments, .. } => arguments.iter().any(|argument| self.static_argument_has_unresolved_variables(argument)),
            InferenceTerm::ExactCase { enum_type, .. } => self.term_has_unresolved_variables(enum_type),
            InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => members.iter().any(|member| self.term_has_unresolved_variables(member)),
            InferenceTerm::Tuple(elements) => elements.terms().any(|term| self.term_has_unresolved_variables(term)),
            InferenceTerm::Callable(callable) => {
                callable.parameters.iter().any(|parameter| self.term_has_unresolved_variables(&parameter.term))
                    || self.term_has_unresolved_variables(&callable.return_type)
            }
            InferenceTerm::Record(record) => self.record_row_has_unresolved_variables(record),
            InferenceTerm::Family(family) => family.iter().any(|member| self.term_has_unresolved_variables(&member.term)),
            InferenceTerm::AssociatedProjection { subject, trait_ref, .. } => {
                self.term_has_unresolved_variables(subject) || trait_ref.arguments.iter().any(|arg| self.term_has_unresolved_variables(arg))
            }
            InferenceTerm::TypeMemberProjection { subject, arguments, .. } => {
                let subject_unresolved = match subject {
                    InferenceProjectionSubject::Type(term) => self.term_has_unresolved_variables(term),
                    InferenceProjectionSubject::RecordRow(row) => self.record_row_has_unresolved_variables(row),
                };
                subject_unresolved
                    || arguments.iter().any(|argument| match argument {
                        InferenceTypeMemberArgument::Type(term) => self.term_has_unresolved_variables(term),
                        InferenceTypeMemberArgument::Const(_) => false,
                        InferenceTypeMemberArgument::RecordRow(row) => self.record_row_has_unresolved_variables(row),
                    })
            }
            InferenceTerm::TypePack(elements) => elements.iter().any(|elem| self.term_has_unresolved_variables(elem)),
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                fixed.iter().any(|elem| self.term_has_unresolved_variables(elem))
                    || remainder.term().is_some_and(|term| self.term_has_unresolved_variables(term))
            }
            InferenceTerm::LabeledTypePack(elements) => elements.iter().any(|elem| self.term_has_unresolved_variables(&elem.term)),
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|elem| self.term_has_unresolved_variables(&elem.term))
                    || remainder.term().is_some_and(|term| self.term_has_unresolved_variables(term))
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => {
                self.term_has_unresolved_variables(positionals) || self.term_has_unresolved_variables(labeled)
            }
            InferenceTerm::TypePackConcat(segments) | InferenceTerm::LabeledTypePackConcat(segments) => {
                segments.iter().any(|seg| self.term_has_unresolved_variables(seg))
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => {
                self.term_has_unresolved_variables(positionals) || self.term_has_unresolved_variables(labeled)
            }
            InferenceTerm::PackFromPacks { positionals, labeled } => {
                self.term_has_unresolved_variables(positionals) || self.term_has_unresolved_variables(labeled)
            }
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                self.term_has_unresolved_variables(positionals)
                    || self.term_has_unresolved_variables(labeled)
                    || self.term_has_unresolved_variables(return_type)
            }
            InferenceTerm::PackProjection { subject, .. } => self.term_has_unresolved_variables(subject),
            InferenceTerm::Canonical(_) | InferenceTerm::Rigid(_) => false,
        }
    }

    fn static_argument_has_unresolved_variables(&self, argument: &InferenceStaticArgument) -> bool {
        match argument {
            InferenceStaticArgument::Term(term) => self.term_has_unresolved_variables(term),
            InferenceStaticArgument::RecordRow(row) => self.record_row_has_unresolved_variables(row),
            InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => false,
        }
    }

    fn normalized_record_row(&self, record: &InferenceRecord) -> RecordRowTerm<InferenceTerm> {
        let term = record_term_for_row_solver(record);
        self.row_solver.upgrade().map(|solver| solver.borrow().normalize_term(&term)).unwrap_or(term)
    }

    pub(crate) fn term_contains_row_variable(&self, term: &InferenceTerm, target: RecordRowVarId) -> bool {
        let Some(row_solver) = self.row_solver.upgrade() else {
            return false;
        };
        inference_term_contains_row_variable(term, target, &row_solver.borrow(), &self.slots, &mut HashSet::new())
    }

    fn record_row_has_unresolved_variables(&self, record: &InferenceRecord) -> bool {
        let normalized = self.normalized_record_row(record);
        matches!(normalized.tail, RecordRowTermTail::Var(_)) || normalized.fields.iter().any(|field| self.term_has_unresolved_variables(&field.ty))
    }

    /// Returns aggregate value support for all variables influencing a term.
    /// `None` means at least one influencing variable has no value support.
    pub fn term_support(&self, term: &InferenceTerm) -> Option<InferenceSupport> {
        let variables = self.term_variables(term);
        let mut support: Option<InferenceSupport> = None;
        for variable in variables {
            let rep = self.find_var(variable);
            let current = self.slot(rep).and_then(|slot| slot.support)?;
            support = Some(match support {
                Some(previous) => previous.join(current),
                None => current,
            });
        }
        support.or(Some(InferenceSupport::Established))
    }

    fn term_variables(&self, term: &InferenceTerm) -> HashSet<InferVarId> {
        let mut variables = HashSet::new();
        self.collect_term_variables(term, &mut variables);
        variables
    }

    fn collect_term_variables(&self, term: &InferenceTerm, variables: &mut HashSet<InferVarId>) {
        match term {
            InferenceTerm::Var(variable) => {
                variables.insert(self.find_var(*variable));
            }
            InferenceTerm::Applied { origin, arguments } => {
                self.collect_term_variables(origin, variables);
                for argument in arguments.iter() {
                    self.collect_static_argument_variables(argument, variables);
                }
            }
            InferenceTerm::StaticData { arguments, .. } => {
                for argument in arguments.iter() {
                    self.collect_static_argument_variables(argument, variables);
                }
            }
            InferenceTerm::StaticApplication { arguments, .. } => {
                for argument in arguments.iter() {
                    self.collect_static_argument_variables(argument, variables);
                }
            }
            InferenceTerm::ExactCase { enum_type, .. } => {
                self.collect_term_variables(enum_type, variables);
            }
            InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => {
                for member in members.iter() {
                    self.collect_term_variables(member, variables);
                }
            }
            InferenceTerm::Tuple(shape) => {
                for term in shape.terms() {
                    self.collect_term_variables(term, variables);
                }
            }
            InferenceTerm::Callable(callable) => {
                for parameter in callable.parameters.iter() {
                    self.collect_term_variables(&parameter.term, variables);
                }
                self.collect_term_variables(&callable.return_type, variables);
            }
            InferenceTerm::Record(record) => {
                for field in self.normalized_record_row(record).fields.iter() {
                    self.collect_term_variables(&field.ty, variables);
                }
            }
            InferenceTerm::Family(family) => {
                for member in family.iter() {
                    self.collect_term_variables(&member.term, variables);
                }
            }
            InferenceTerm::AssociatedProjection { subject, trait_ref, .. } => {
                self.collect_term_variables(subject, variables);
                for arg in trait_ref.arguments.iter() {
                    self.collect_term_variables(arg, variables);
                }
            }
            InferenceTerm::TypeMemberProjection { subject, arguments, .. } => {
                match subject {
                    InferenceProjectionSubject::Type(term) => self.collect_term_variables(term, variables),
                    InferenceProjectionSubject::RecordRow(row) => self.collect_record_variables(row, variables),
                }
                for argument in arguments.iter() {
                    match argument {
                        InferenceTypeMemberArgument::Type(term) => self.collect_term_variables(term, variables),
                        InferenceTypeMemberArgument::Const(_) => {}
                        InferenceTypeMemberArgument::RecordRow(row) => self.collect_record_variables(row, variables),
                    }
                }
            }
            InferenceTerm::TypePack(elements) => {
                for elem in elements.iter() {
                    self.collect_term_variables(elem, variables);
                }
            }
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                for elem in fixed.iter() {
                    self.collect_term_variables(elem, variables);
                }
                if let Some(term) = remainder.term() {
                    self.collect_term_variables(term, variables);
                }
            }
            InferenceTerm::LabeledTypePack(elements) => {
                for elem in elements.iter() {
                    self.collect_term_variables(&elem.term, variables);
                }
            }
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                for elem in fixed.iter() {
                    self.collect_term_variables(&elem.term, variables);
                }
                if let Some(term) = remainder.term() {
                    self.collect_term_variables(term, variables);
                }
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => {
                self.collect_term_variables(positionals, variables);
                self.collect_term_variables(labeled, variables);
            }
            InferenceTerm::TypePackConcat(segments) | InferenceTerm::LabeledTypePackConcat(segments) => {
                for seg in segments.iter() {
                    self.collect_term_variables(seg, variables);
                }
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => {
                self.collect_term_variables(positionals, variables);
                self.collect_term_variables(labeled, variables);
            }
            InferenceTerm::PackFromPacks { positionals, labeled } => {
                self.collect_term_variables(positionals, variables);
                self.collect_term_variables(labeled, variables);
            }
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                self.collect_term_variables(positionals, variables);
                self.collect_term_variables(labeled, variables);
                self.collect_term_variables(return_type, variables);
            }
            InferenceTerm::PackProjection { subject, .. } => {
                self.collect_term_variables(subject, variables);
            }
            InferenceTerm::Canonical(_) | InferenceTerm::Rigid(_) => {}
        }
    }

    fn collect_static_argument_variables(&self, argument: &InferenceStaticArgument, variables: &mut HashSet<InferVarId>) {
        match argument {
            InferenceStaticArgument::Term(term) => self.collect_term_variables(term, variables),
            InferenceStaticArgument::RecordRow(row) => self.collect_record_variables(row, variables),
            InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => {}
        }
    }

    fn collect_record_variables(&self, row: &InferenceRecord, variables: &mut HashSet<InferVarId>) {
        for field in self.normalized_record_row(row).fields.iter() {
            self.collect_term_variables(&field.ty, variables);
        }
    }

    fn record_relation_support(&mut self, relation: &InferenceRelation, support: InferenceSupport) {
        match relation {
            InferenceRelation::Equivalent(left, right) | InferenceRelation::Subtype(left, right) => {
                self.record_term_support(left, support);
                self.record_term_support(right, support);
            }
        }
    }

    fn record_term_proof_state(&mut self, term: &InferenceTerm, proof: InferenceProofState) {
        match term {
            InferenceTerm::Var(variable) => self.record_variable_proof(*variable, proof),
            InferenceTerm::Applied { origin, arguments } => {
                self.record_term_proof_state(origin, proof.clone());
                for argument in arguments.iter() {
                    self.record_static_argument_proof_state(argument, proof.clone());
                }
            }
            InferenceTerm::StaticData { arguments, .. } => {
                for argument in arguments.iter() {
                    self.record_static_argument_proof_state(argument, proof.clone());
                }
            }
            InferenceTerm::StaticApplication { arguments, .. } => {
                for argument in arguments.iter() {
                    self.record_static_argument_proof_state(argument, proof.clone());
                }
            }
            InferenceTerm::ExactCase { enum_type, .. } => {
                self.record_term_proof_state(enum_type, proof);
            }
            InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => {
                for member in members.iter() {
                    self.record_term_proof_state(member, proof.clone());
                }
            }
            InferenceTerm::Tuple(shape) => {
                for term in shape.terms() {
                    self.record_term_proof_state(term, proof.clone());
                }
            }
            InferenceTerm::Callable(callable) => {
                for parameter in callable.parameters.iter() {
                    self.record_term_proof_state(&parameter.term, proof.clone());
                }
                self.record_term_proof_state(&callable.return_type, proof);
            }
            InferenceTerm::Record(record) => {
                for field in self.normalized_record_row(record).fields.iter() {
                    self.record_term_proof_state(&field.ty, proof.clone());
                }
            }
            InferenceTerm::Family(family) => {
                for member in family.iter() {
                    self.record_term_proof_state(&member.term, proof.clone());
                }
            }
            InferenceTerm::AssociatedProjection { subject, trait_ref, .. } => {
                self.record_term_proof_state(subject, proof.clone());
                for arg in trait_ref.arguments.iter() {
                    self.record_term_proof_state(arg, proof.clone());
                }
            }
            InferenceTerm::TypeMemberProjection { subject, arguments, .. } => {
                match subject {
                    InferenceProjectionSubject::Type(term) => self.record_term_proof_state(term, proof.clone()),
                    InferenceProjectionSubject::RecordRow(row) => self.record_record_proof_state(row, proof.clone()),
                }
                for argument in arguments.iter() {
                    match argument {
                        InferenceTypeMemberArgument::Type(term) => self.record_term_proof_state(term, proof.clone()),
                        InferenceTypeMemberArgument::Const(_) => {}
                        InferenceTypeMemberArgument::RecordRow(row) => self.record_record_proof_state(row, proof.clone()),
                    }
                }
            }
            InferenceTerm::TypePack(elements) => {
                for elem in elements.iter() {
                    self.record_term_proof_state(elem, proof.clone());
                }
            }
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                for elem in fixed.iter() {
                    self.record_term_proof_state(elem, proof.clone());
                }
                if let Some(term) = remainder.term() {
                    self.record_term_proof_state(term, proof.clone());
                }
            }
            InferenceTerm::LabeledTypePack(elements) => {
                for elem in elements.iter() {
                    self.record_term_proof_state(&elem.term, proof.clone());
                }
            }
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                for elem in fixed.iter() {
                    self.record_term_proof_state(&elem.term, proof.clone());
                }
                if let Some(term) = remainder.term() {
                    self.record_term_proof_state(term, proof.clone());
                }
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => {
                self.record_term_proof_state(positionals, proof.clone());
                self.record_term_proof_state(labeled, proof);
            }
            InferenceTerm::TypePackConcat(segments) | InferenceTerm::LabeledTypePackConcat(segments) => {
                for seg in segments.iter() {
                    self.record_term_proof_state(seg, proof.clone());
                }
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => {
                self.record_term_proof_state(positionals, proof.clone());
                self.record_term_proof_state(labeled, proof);
            }
            InferenceTerm::PackFromPacks { positionals, labeled } => {
                self.record_term_proof_state(positionals, proof.clone());
                self.record_term_proof_state(labeled, proof);
            }
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                self.record_term_proof_state(positionals, proof.clone());
                self.record_term_proof_state(labeled, proof.clone());
                self.record_term_proof_state(return_type, proof);
            }
            InferenceTerm::PackProjection { subject, .. } => {
                self.record_term_proof_state(subject, proof);
            }
            InferenceTerm::Canonical(_) | InferenceTerm::Rigid(_) => {}
        }
    }

    fn record_static_argument_proof_state(&mut self, argument: &InferenceStaticArgument, proof: InferenceProofState) {
        match argument {
            InferenceStaticArgument::Term(term) => self.record_term_proof_state(term, proof),
            InferenceStaticArgument::RecordRow(row) => self.record_record_proof_state(row, proof),
            InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => {}
        }
    }

    fn record_record_proof_state(&mut self, row: &InferenceRecord, proof: InferenceProofState) {
        for field in self.normalized_record_row(row).fields.iter() {
            self.record_term_proof_state(&field.ty, proof.clone());
        }
    }

    fn record_term_support(&mut self, term: &InferenceTerm, support: InferenceSupport) {
        match term {
            InferenceTerm::Var(variable) => self.record_variable_support(*variable, support),
            InferenceTerm::Applied { origin, arguments } => {
                self.record_term_support(origin, support);
                for argument in arguments.iter() {
                    self.record_static_argument_support(argument, support);
                }
            }
            InferenceTerm::StaticData { arguments, .. } => {
                for argument in arguments.iter() {
                    self.record_static_argument_support(argument, support);
                }
            }
            InferenceTerm::StaticApplication { arguments, .. } => {
                for argument in arguments.iter() {
                    self.record_static_argument_support(argument, support);
                }
            }
            InferenceTerm::ExactCase { enum_type, .. } => {
                self.record_term_support(enum_type, support);
            }
            InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => {
                for member in members.iter() {
                    self.record_term_support(member, support);
                }
            }
            InferenceTerm::Tuple(shape) => {
                for term in shape.terms() {
                    self.record_term_support(term, support);
                }
            }
            InferenceTerm::Callable(callable) => {
                for parameter in callable.parameters.iter() {
                    self.record_term_support(&parameter.term, support);
                }
                self.record_term_support(&callable.return_type, support);
            }
            InferenceTerm::Record(record) => {
                for field in self.normalized_record_row(record).fields.iter() {
                    self.record_term_support(&field.ty, support);
                }
            }
            InferenceTerm::Family(family) => {
                for member in family.iter() {
                    self.record_term_support(&member.term, support);
                }
            }
            InferenceTerm::AssociatedProjection { subject, trait_ref, .. } => {
                self.record_term_support(subject, support);
                for arg in trait_ref.arguments.iter() {
                    self.record_term_support(arg, support);
                }
            }
            InferenceTerm::TypeMemberProjection { subject, arguments, .. } => {
                match subject {
                    InferenceProjectionSubject::Type(term) => self.record_term_support(term, support),
                    InferenceProjectionSubject::RecordRow(row) => self.record_record_support(row, support),
                }
                for argument in arguments.iter() {
                    match argument {
                        InferenceTypeMemberArgument::Type(term) => self.record_term_support(term, support),
                        InferenceTypeMemberArgument::Const(_) => {}
                        InferenceTypeMemberArgument::RecordRow(row) => self.record_record_support(row, support),
                    }
                }
            }
            InferenceTerm::TypePack(elements) => {
                for elem in elements.iter() {
                    self.record_term_support(elem, support);
                }
            }
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                for elem in fixed.iter() {
                    self.record_term_support(elem, support);
                }
                if let Some(term) = remainder.term() {
                    self.record_term_support(term, support);
                }
            }
            InferenceTerm::LabeledTypePack(elements) => {
                for elem in elements.iter() {
                    self.record_term_support(&elem.term, support);
                }
            }
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                for elem in fixed.iter() {
                    self.record_term_support(&elem.term, support);
                }
                if let Some(term) = remainder.term() {
                    self.record_term_support(term, support);
                }
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => {
                self.record_term_support(positionals, support);
                self.record_term_support(labeled, support);
            }
            InferenceTerm::TypePackConcat(segments) | InferenceTerm::LabeledTypePackConcat(segments) => {
                for seg in segments.iter() {
                    self.record_term_support(seg, support);
                }
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => {
                self.record_term_support(positionals, support);
                self.record_term_support(labeled, support);
            }
            InferenceTerm::PackFromPacks { positionals, labeled } => {
                self.record_term_support(positionals, support);
                self.record_term_support(labeled, support);
            }
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                self.record_term_support(positionals, support);
                self.record_term_support(labeled, support);
                self.record_term_support(return_type, support);
            }
            InferenceTerm::PackProjection { subject, .. } => {
                self.record_term_support(subject, support);
            }
            InferenceTerm::Canonical(_) | InferenceTerm::Rigid(_) => {}
        }
    }

    fn record_static_argument_support(&mut self, argument: &InferenceStaticArgument, support: InferenceSupport) {
        match argument {
            InferenceStaticArgument::Term(term) => self.record_term_support(term, support),
            InferenceStaticArgument::RecordRow(row) => self.record_record_support(row, support),
            InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => {}
        }
    }

    fn record_record_support(&mut self, row: &InferenceRecord, support: InferenceSupport) {
        for field in self.normalized_record_row(row).fields.iter() {
            self.record_term_support(&field.ty, support);
        }
    }

    fn record_variable_support(&mut self, variable: InferVarId, support: InferenceSupport) {
        let representative = self.find_var(variable);
        if let Some(slot) = self.slot_mut(representative) {
            slot.support = Some(match slot.support {
                Some(previous) => previous.join(support),
                None => support,
            });
        }
    }

    fn record_variable_proof(&mut self, variable: InferVarId, proof: InferenceProofState) {
        let representative = self.find_var(variable);
        if let Some(slot) = self.slot_mut(representative) {
            slot.proof = Some(match slot.proof.take() {
                Some(previous) => previous.meet(proof),
                None => proof,
            });
        }
    }

    fn mark_failure(&mut self, failure: &InferenceFailureReason) {
        let var = match failure {
            InferenceFailureReason::OccursCheck { var }
            | InferenceFailureReason::KindMismatch { var, .. }
            | InferenceFailureReason::ConflictingBounds { var, .. }
            | InferenceFailureReason::MissingVariableMetadata { var } => Some(*var),
            InferenceFailureReason::StructuralMismatch { .. }
            | InferenceFailureReason::RowRejected(_)
            | InferenceFailureReason::UnresolvedSelf
            | InferenceFailureReason::InternalRowSolverFailure { .. }
            | InferenceFailureReason::InternalRelationFailure { .. } => None,
        };
        if let Some(var) = var {
            let rep = self.find_var(var);
            if let Some(slot) = self.slot_mut(rep) {
                slot.state = InferVarState::Failed(failure.clone());
            }
        }
    }

    /// Binds an inference variable to a canonical type, with occurs and kind checks.
    pub fn bind(&mut self, var: InferVarId, ty: TypeId, store: &TypeStore) -> Result<SolveEffect, InferenceFailureReason> {
        let rep = self.find_var(var);
        if self.occurs_in_type(rep, ty, store) {
            return Err(InferenceFailureReason::OccursCheck { var: rep });
        }
        let expected_kind = self
            .slot(rep)
            .map(|slot| slot.kind)
            .ok_or(InferenceFailureReason::MissingVariableMetadata { var: rep })?;
        let actual_kind = store.kind_of(ty);
        if expected_kind != actual_kind {
            return Err(InferenceFailureReason::KindMismatch {
                var: rep,
                expected: expected_kind,
                actual: actual_kind,
            });
        }
        if self.slot(rep).and_then(|slot| slot.substitution) == Some(ty) {
            return Ok(SolveEffect::Unchanged);
        }
        if let Some(slot) = self.slot_mut(rep) {
            slot.substitution = Some(ty);
            slot.state = InferVarState::Solved(ty);
        }
        self.wake_variable(rep);
        Ok(SolveEffect::Changed)
    }

    /// Checks if `var` occurs in `ty`.
    #[allow(clippy::only_used_in_recursion)]
    pub fn occurs_in_type(&self, var: InferVarId, ty: TypeId, store: &TypeStore) -> bool {
        match store.get(ty) {
            TypeData::Applied { origin, arguments } => {
                self.occurs_in_type(var, *origin, store)
                    || arguments
                        .iter()
                        .any(|argument| argument.as_type_id().is_some_and(|a| self.occurs_in_type(var, a, store)))
            }
            TypeData::ExactCase { enum_type, .. } => self.occurs_in_type(var, *enum_type, store),
            TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&m| self.occurs_in_type(var, m, store)),
            TypeData::Tuple(shape) => {
                shape.elements.iter().any(|e| self.occurs_in_type(var, e.ty, store))
                    || [shape.positional_remainder, shape.labeled_remainder]
                        .iter()
                        .any(|tail| matches!(tail, AnonymousTupleRemainder::Typed(ty) if self.occurs_in_type(var, *ty, store)))
            }
            TypeData::Record(row_id) => store.record_row(*row_id).fields.iter().any(|f| self.occurs_in_type(var, f.ty, store)),
            TypeData::Callable(c) => c.parameters.iter().any(|p| self.occurs_in_type(var, p.ty, store)) || self.occurs_in_type(var, c.return_type, store),
            TypeData::Family(fid) => store.get_family(*fid).members.iter().any(|m| self.occurs_in_type(var, m.ty, store)),
            TypeData::AssociatedProjection(proj) => {
                self.occurs_in_type(var, proj.subject, store) || proj.trait_ref.arguments.iter().any(|&a| self.occurs_in_type(var, a, store))
            }
            _ => false,
        }
    }

    /// Checks if `var` occurs in an `InferenceTerm`.
    pub fn occurs_in_term(&self, var: InferVarId, term: &InferenceTerm) -> bool {
        let rep = self.find_var(var);
        match term {
            InferenceTerm::Canonical(_) => false,
            InferenceTerm::Rigid(_) => false,
            InferenceTerm::Var(v) => self.find_var(*v) == rep,
            InferenceTerm::Applied { origin, arguments } => {
                self.occurs_in_term(rep, origin) || arguments.iter().any(|argument| self.occurs_in_static_argument(rep, argument))
            }
            InferenceTerm::StaticData { arguments, .. } => arguments.iter().any(|argument| self.occurs_in_static_argument(rep, argument)),
            InferenceTerm::StaticApplication { arguments, .. } => arguments.iter().any(|arg| self.occurs_in_static_argument(rep, arg)),
            InferenceTerm::ExactCase { enum_type, .. } => self.occurs_in_term(rep, enum_type),
            InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => members.iter().any(|m| self.occurs_in_term(rep, m)),
            InferenceTerm::Tuple(elems) => elems.terms().any(|term| self.occurs_in_term(rep, term)),
            InferenceTerm::Callable(c) => c.parameters.iter().any(|p| self.occurs_in_term(rep, &p.term)) || self.occurs_in_term(rep, &c.return_type),
            InferenceTerm::Record(record) => self
                .normalized_record_row(record)
                .fields
                .iter()
                .any(|field| self.occurs_in_term(rep, &field.ty)),
            InferenceTerm::Family(family) => family.iter().any(|member| self.occurs_in_term(rep, &member.term)),
            InferenceTerm::AssociatedProjection { subject, trait_ref, .. } => {
                self.occurs_in_term(rep, subject) || trait_ref.arguments.iter().any(|arg| self.occurs_in_term(rep, arg))
            }
            InferenceTerm::TypeMemberProjection { subject, arguments, .. } => {
                let in_subject = match subject {
                    InferenceProjectionSubject::Type(term) => self.occurs_in_term(rep, term),
                    InferenceProjectionSubject::RecordRow(row) => self.occurs_in_record(rep, row),
                };
                in_subject
                    || arguments.iter().any(|argument| match argument {
                        InferenceTypeMemberArgument::Type(term) => self.occurs_in_term(rep, term),
                        InferenceTypeMemberArgument::Const(_) => false,
                        InferenceTypeMemberArgument::RecordRow(row) => self.occurs_in_record(rep, row),
                    })
            }
            InferenceTerm::TypePack(elements) => elements.iter().any(|elem| self.occurs_in_term(rep, elem)),
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                fixed.iter().any(|elem| self.occurs_in_term(rep, elem)) || remainder.term().is_some_and(|term| self.occurs_in_term(rep, term))
            }
            InferenceTerm::LabeledTypePack(elements) => elements.iter().any(|elem| self.occurs_in_term(rep, &elem.term)),
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|elem| self.occurs_in_term(rep, &elem.term)) || remainder.term().is_some_and(|term| self.occurs_in_term(rep, term))
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => self.occurs_in_term(rep, positionals) || self.occurs_in_term(rep, labeled),
            InferenceTerm::TypePackConcat(segments) | InferenceTerm::LabeledTypePackConcat(segments) => {
                segments.iter().any(|seg| self.occurs_in_term(rep, seg))
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => self.occurs_in_term(rep, positionals) || self.occurs_in_term(rep, labeled),
            InferenceTerm::PackFromPacks { positionals, labeled } => self.occurs_in_term(rep, positionals) || self.occurs_in_term(rep, labeled),
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => self.occurs_in_term(rep, positionals) || self.occurs_in_term(rep, labeled) || self.occurs_in_term(rep, return_type),
            InferenceTerm::PackProjection { subject, .. } => self.occurs_in_term(rep, subject),
        }
    }

    fn occurs_in_static_argument(&self, variable: InferVarId, argument: &InferenceStaticArgument) -> bool {
        match argument {
            InferenceStaticArgument::Term(term) => self.occurs_in_term(variable, term),
            InferenceStaticArgument::RecordRow(row) => self.occurs_in_record(variable, row),
            InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => false,
        }
    }

    fn occurs_in_record(&self, variable: InferVarId, row: &InferenceRecord) -> bool {
        self.normalized_record_row(row)
            .fields
            .iter()
            .any(|field| self.occurs_in_term(variable, &field.ty))
    }

    /// Checks if `term` contains an associated type projection.
    pub fn term_has_projection(&self, term: &InferenceTerm, store: &TypeStore) -> bool {
        match term {
            InferenceTerm::AssociatedProjection { .. } | InferenceTerm::TypeMemberProjection { .. } => true,
            InferenceTerm::Canonical(ty) => matches!(store.get(*ty), TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)),
            InferenceTerm::Var(v) => {
                let rep = self.find_var(*v);
                if let Some(ty) = self.slot(rep).and_then(|slot| slot.substitution) {
                    matches!(store.get(ty), TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_))
                } else if let Some(t) = self.slot(rep).and_then(|slot| slot.deferred_term.as_ref()) {
                    self.term_has_projection(t, store)
                } else {
                    false
                }
            }
            InferenceTerm::Applied { origin, arguments } => {
                self.term_has_projection(origin, store) || arguments.iter().any(|argument| self.static_argument_has_projection(argument, store))
            }
            InferenceTerm::StaticData { arguments, .. } => arguments.iter().any(|argument| self.static_argument_has_projection(argument, store)),
            InferenceTerm::StaticApplication { arguments, .. } => arguments.iter().any(|arg| self.static_argument_has_projection(arg, store)),
            InferenceTerm::ExactCase { enum_type, .. } => self.term_has_projection(enum_type, store),
            InferenceTerm::Union(members) | InferenceTerm::Intersection(members) => members.iter().any(|m| self.term_has_projection(m, store)),
            InferenceTerm::Tuple(elems) => elems.terms().any(|term| self.term_has_projection(term, store)),
            InferenceTerm::Callable(c) => {
                c.parameters.iter().any(|p| self.term_has_projection(&p.term, store)) || self.term_has_projection(&c.return_type, store)
            }
            InferenceTerm::Record(record) => self
                .normalized_record_row(record)
                .fields
                .iter()
                .any(|field| self.term_has_projection(&field.ty, store)),
            InferenceTerm::Family(family) => family.iter().any(|member| self.term_has_projection(&member.term, store)),
            InferenceTerm::TypePack(elements) => elements.iter().any(|elem| self.term_has_projection(elem, store)),
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                fixed.iter().any(|elem| self.term_has_projection(elem, store)) || remainder.term().is_some_and(|term| self.term_has_projection(term, store))
            }
            InferenceTerm::LabeledTypePack(elements) => elements.iter().any(|elem| self.term_has_projection(&elem.term, store)),
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|elem| self.term_has_projection(&elem.term, store))
                    || remainder.term().is_some_and(|term| self.term_has_projection(term, store))
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => {
                self.term_has_projection(positionals, store) || self.term_has_projection(labeled, store)
            }
            InferenceTerm::TypePackConcat(segments) | InferenceTerm::LabeledTypePackConcat(segments) => {
                segments.iter().any(|seg| self.term_has_projection(seg, store))
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => self.term_has_projection(positionals, store) || self.term_has_projection(labeled, store),
            InferenceTerm::PackFromPacks { positionals, labeled } => self.term_has_projection(positionals, store) || self.term_has_projection(labeled, store),
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => self.term_has_projection(positionals, store) || self.term_has_projection(labeled, store) || self.term_has_projection(return_type, store),
            InferenceTerm::PackProjection { subject, .. } => self.term_has_projection(subject, store),
            InferenceTerm::Rigid(_) => false,
        }
    }

    fn static_argument_has_projection(&self, argument: &InferenceStaticArgument, store: &TypeStore) -> bool {
        match argument {
            InferenceStaticArgument::Term(term) => self.term_has_projection(term, store),
            InferenceStaticArgument::RecordRow(row) => self
                .normalized_record_row(row)
                .fields
                .iter()
                .any(|field| self.term_has_projection(&field.ty, store)),
            InferenceStaticArgument::DynamicType | InferenceStaticArgument::Value(_) => false,
        }
    }

    /// The two canonical lanes of the same complete pack jointly determine
    /// that pack. Neither projection is injective by itself. The conversion
    /// to PackProjection authenticates the intrinsic lane source.
    fn complete_pack_projection_subject<'a>(positionals: &'a InferenceTerm, labeled: &'a InferenceTerm) -> Option<&'a InferenceTerm> {
        match (positionals, labeled) {
            (
                InferenceTerm::PackProjection {
                    subject: pos,
                    lane: InferencePackProjectionLane::Positionals,
                },
                InferenceTerm::PackProjection {
                    subject: lab,
                    lane: InferencePackProjectionLane::Labeled,
                },
            ) if pos == lab => Some(pos),
            _ => None,
        }
    }

    fn unify_tuple_pack_lanes(
        &mut self,
        positionals: &InferenceTerm,
        labeled: &InferenceTerm,
        tuple_pos: InferenceTerm,
        tuple_lab: InferenceTerm,
        store: &mut TypeStore,
    ) -> Result<SolveEffect, InferenceFailureReason> {
        if let Some(subject) = Self::complete_pack_projection_subject(positionals, labeled) {
            return self.unify_terms(
                subject,
                &InferenceTerm::CompleteTypePack {
                    positionals: Box::new(tuple_pos),
                    labeled: Box::new(tuple_lab),
                },
                store,
            );
        }
        let mut changed = self.unify_terms(positionals, &tuple_pos, store)?.is_changed();
        changed |= self.unify_terms(labeled, &tuple_lab, store)?.is_changed();
        Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
    }

    fn inference_tuple_lanes(shape: &InferenceTupleShape) -> Option<(InferenceTerm, InferenceTerm)> {
        let mut pos = Vec::new();
        let mut lab = Vec::new();
        for elem in shape.iter() {
            if let Some(label) = &elem.label {
                lab.push(InferenceLabeledTypePackElement {
                    label: label.clone(),
                    term: elem.term.clone(),
                });
            } else {
                pos.push(elem.term.clone());
            }
        }
        let positionals = if matches!(shape.positional_remainder, InferenceTupleRemainder::Closed) {
            InferenceTerm::TypePack(pos.into_boxed_slice())
        } else {
            InferenceTerm::OpenTypePack {
                fixed: pos.into_boxed_slice(),
                remainder: shape.positional_remainder.clone(),
            }
        };
        let labeled = if matches!(shape.labeled_remainder, InferenceTupleRemainder::Closed) {
            InferenceTerm::LabeledTypePack(lab.into_boxed_slice())
        } else {
            InferenceTerm::OpenLabeledTypePack {
                fixed: lab.into_boxed_slice(),
                remainder: shape.labeled_remainder.clone(),
            }
        };
        Some((positionals, labeled))
    }

    fn inference_callable_lanes(callable: &InferenceCallable) -> Option<(InferenceTerm, InferenceTerm)> {
        let mut pos = Vec::new();
        let mut lab = Vec::new();
        for param in callable.parameters.iter() {
            if param.rest != RestMode::None {
                return None;
            }
            if let Some(label) = &param.label {
                lab.push(InferenceLabeledTypePackElement {
                    label: label.clone(),
                    term: param.term.clone(),
                });
            } else {
                pos.push(param.term.clone());
            }
        }
        Some((
            InferenceTerm::TypePack(pos.into_boxed_slice()),
            InferenceTerm::LabeledTypePack(lab.into_boxed_slice()),
        ))
    }

    fn unify_static_arguments(
        &mut self,
        left: &InferenceStaticArgument,
        right: &InferenceStaticArgument,
        outer_left: &InferenceTerm,
        outer_right: &InferenceTerm,
        store: &mut TypeStore,
    ) -> Result<SolveEffect, InferenceFailureReason> {
        match (left, right) {
            (InferenceStaticArgument::Term(left), InferenceStaticArgument::Term(right)) => self.unify_terms(left, right, store),
            (InferenceStaticArgument::Value(left), InferenceStaticArgument::Value(right)) => {
                if left == right {
                    Ok(SolveEffect::Unchanged)
                } else {
                    Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(outer_left.clone()),
                        right: Box::new(outer_right.clone()),
                    })
                }
            }
            (InferenceStaticArgument::Term(InferenceTerm::Var(variable)), InferenceStaticArgument::Value(value))
            | (InferenceStaticArgument::Value(value), InferenceStaticArgument::Term(InferenceTerm::Var(variable))) => {
                let rep = self.find_var(*variable);
                let Some(slot) = self.slot_mut(rep) else {
                    return Err(InferenceFailureReason::MissingVariableMetadata { var: rep });
                };
                if slot.substitution.is_some() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(outer_left.clone()),
                        right: Box::new(outer_right.clone()),
                    });
                }
                if let Some(existing) = slot.value_substitution {
                    if existing == *value {
                        Ok(SolveEffect::Unchanged)
                    } else {
                        Err(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(outer_left.clone()),
                            right: Box::new(outer_right.clone()),
                        })
                    }
                } else {
                    slot.value_substitution = Some(*value);
                    Ok(SolveEffect::Changed)
                }
            }
            (InferenceStaticArgument::RecordRow(left), InferenceStaticArgument::RecordRow(right)) => {
                Ok(self.enqueue_row_equation(left, right, outer_left, outer_right))
            }
            _ => Err(InferenceFailureReason::StructuralMismatch {
                left: Box::new(outer_left.clone()),
                right: Box::new(outer_right.clone()),
            }),
        }
    }

    fn unify_terms(&mut self, left: &InferenceTerm, right: &InferenceTerm, store: &mut TypeStore) -> Result<SolveEffect, InferenceFailureReason> {
        if let Some(reduced) = self.symbolic_beta_reduce(left, store) {
            return self.unify_terms(&reduced, right, store);
        }
        if let Some(reduced) = self.symbolic_beta_reduce(right, store) {
            return self.unify_terms(left, &reduced, store);
        }
        match (left, right) {
            (InferenceTerm::Canonical(ty), inferred @ InferenceTerm::Applied { .. })
            | (inferred @ InferenceTerm::Applied { .. }, InferenceTerm::Canonical(ty))
                if matches!(store.get(*ty), TypeData::Applied { .. }) =>
            {
                let canonical = self.type_id_to_inference(*ty, &HashMap::new(), store);
                self.unify_terms(&canonical, inferred, store)
            }
            (InferenceTerm::Canonical(ty), inferred @ InferenceTerm::StaticData { .. })
            | (inferred @ InferenceTerm::StaticData { .. }, InferenceTerm::Canonical(ty))
                if matches!(store.get(*ty), TypeData::StaticData(_)) =>
            {
                let canonical = self.type_id_to_inference(*ty, &HashMap::new(), store);
                self.unify_terms(&canonical, inferred, store)
            }
            (InferenceTerm::Canonical(ty), inferred @ InferenceTerm::StaticApplication { .. })
            | (inferred @ InferenceTerm::StaticApplication { .. }, InferenceTerm::Canonical(ty))
                if matches!(store.get(*ty), TypeData::StaticApplication { .. }) =>
            {
                let canonical = self.type_id_to_inference(*ty, &HashMap::new(), store);
                self.unify_terms(&canonical, inferred, store)
            }
            (InferenceTerm::Rigid(left), InferenceTerm::Rigid(right)) => {
                if left == right {
                    Ok(SolveEffect::Unchanged)
                } else {
                    Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(InferenceTerm::Rigid(*left)),
                        right: Box::new(InferenceTerm::Rigid(*right)),
                    })
                }
            }
            (InferenceTerm::Var(v1), InferenceTerm::Var(v2)) => {
                let rep1 = self.find_var(*v1);
                let rep2 = self.find_var(*v2);
                if rep1 == rep2 {
                    return Ok(SolveEffect::Unchanged);
                }
                if let Some(ty1) = self.slot(rep1).and_then(|slot| slot.substitution) {
                    let canon = InferenceTerm::Canonical(ty1);
                    return self.unify_terms(&canon, right, store);
                }
                if let Some(ty2) = self.slot(rep2).and_then(|slot| slot.substitution) {
                    let canon = InferenceTerm::Canonical(ty2);
                    return self.unify_terms(left, &canon, store);
                }
                if let (Some(val1), Some(val2)) = (
                    self.slot(rep1).and_then(|slot| slot.value_substitution),
                    self.slot(rep2).and_then(|slot| slot.value_substitution),
                ) {
                    if val1 == val2 {
                        return Ok(SolveEffect::Unchanged);
                    }
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let kind1 = self
                    .slot(rep1)
                    .map(|slot| slot.kind)
                    .ok_or(InferenceFailureReason::MissingVariableMetadata { var: rep1 })?;
                let kind2 = self
                    .slot(rep2)
                    .map(|slot| slot.kind)
                    .ok_or(InferenceFailureReason::MissingVariableMetadata { var: rep2 })?;
                if kind1 != kind2 {
                    return Err(InferenceFailureReason::KindMismatch {
                        var: rep1,
                        expected: kind1,
                        actual: kind2,
                    });
                }
                let support = self
                    .slot(rep1)
                    .and_then(|slot| slot.support)
                    .into_iter()
                    .chain(self.slot(rep2).and_then(|slot| slot.support))
                    .reduce(InferenceSupport::join);
                let proof = self
                    .slot(rep1)
                    .and_then(|slot| slot.proof.clone())
                    .into_iter()
                    .chain(self.slot(rep2).and_then(|slot| slot.proof.clone()))
                    .reduce(InferenceProofState::meet);

                let (val1, term1, lowers1, uppers1, origins1, roles1, indices1, watchers1, term_watchers1) = {
                    let slot1 = self.slot_mut(rep1).ok_or(InferenceFailureReason::MissingVariableMetadata { var: rep1 })?;
                    slot1.parent = rep2;
                    (
                        slot1.value_substitution.take(),
                        slot1.deferred_term.take(),
                        std::mem::take(&mut slot1.lower_bounds),
                        std::mem::take(&mut slot1.upper_bounds),
                        std::mem::take(&mut slot1.bound_origins),
                        std::mem::take(&mut slot1.bound_roles),
                        std::mem::take(&mut slot1.constraint_indices),
                        std::mem::take(&mut slot1.watchers),
                        std::mem::take(&mut slot1.term_watchers),
                    )
                };
                #[cfg(feature = "perf-observability")]
                telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericInferenceAliasMerges, 1);

                if let Some(slot2) = self.slot_mut(rep2) {
                    if let Some(val1) = val1 {
                        slot2.value_substitution.get_or_insert(val1);
                    }
                    if let Some(term1) = term1 {
                        slot2.deferred_term.get_or_insert(term1);
                    }
                    if let Some(proof) = proof {
                        slot2.proof = Some(proof);
                    }
                    slot2.lower_bounds.extend(lowers1);
                    slot2.upper_bounds.extend(uppers1);
                    for (ty, origin) in origins1 {
                        slot2.bound_origins.entry(ty).or_insert(origin);
                    }
                    for (ty, roles_for_bound) in roles1 {
                        let dst = slot2.bound_roles.entry(ty).or_default();
                        for role in roles_for_bound {
                            if !dst.contains(&role) {
                                dst.push(role);
                            }
                        }
                    }
                    if !indices1.is_empty() {
                        slot2.constraint_indices.extend(indices1);
                        slot2.constraint_indices.sort_unstable();
                        slot2.constraint_indices.dedup();
                    }
                    for idx in watchers1 {
                        if !slot2.watchers.contains(&idx) {
                            slot2.watchers.push(idx);
                        }
                    }
                    for owner in term_watchers1 {
                        if !slot2.term_watchers.contains(&owner) {
                            slot2.term_watchers.push(owner);
                        }
                    }
                }
                if let Some(support) = support {
                    self.record_variable_support(rep2, support);
                }
                if let Some(out1) = self.edges_out.remove(&rep1) {
                    for edge_id in out1 {
                        let edge = self.subtype_edges[edge_id.0 as usize];
                        let s = self.find_var(edge.sub);
                        let p = self.find_var(edge.sup);
                        self.edge_pairs.remove(&(rep1, p));
                        if s != p {
                            self.edge_pairs.insert((s, p));
                            let list = self.edges_out.entry(rep2).or_default();
                            if !list.contains(&edge_id) {
                                list.push(edge_id);
                            }
                            self.enqueue_edge(edge_id);
                        }
                    }
                }
                if let Some(in1) = self.edges_in.remove(&rep1) {
                    for edge_id in in1 {
                        let edge = self.subtype_edges[edge_id.0 as usize];
                        let s = self.find_var(edge.sub);
                        let p = self.find_var(edge.sup);
                        self.edge_pairs.remove(&(s, rep1));
                        if s != p {
                            self.edge_pairs.insert((s, p));
                            let list = self.edges_in.entry(rep2).or_default();
                            if !list.contains(&edge_id) {
                                list.push(edge_id);
                            }
                            self.enqueue_edge(edge_id);
                        }
                    }
                }
                self.wake_variable(rep2);
                Ok(SolveEffect::Changed)
            }
            (InferenceTerm::Var(v), term) | (term, InferenceTerm::Var(v)) => {
                let rep = self.find_var(*v);
                if let Some(ty) = self.slot(rep).and_then(|slot| slot.substitution) {
                    let canon = InferenceTerm::Canonical(ty);
                    self.unify_terms(&canon, term, store)
                } else if self.occurs_in_term(rep, term) {
                    Err(InferenceFailureReason::OccursCheck { var: rep })
                } else if !self.term_has_projection(term, store)
                    && let Ok(ty) = self.materialize(term, store)
                {
                    if let TypeData::Exact(value) = store.get(ty) {
                        let value = *value;
                        let Some(slot) = self.slot_mut(rep) else {
                            return Err(InferenceFailureReason::MissingVariableMetadata { var: rep });
                        };
                        if let Some(existing) = slot.value_substitution {
                            if existing == value {
                                return Ok(SolveEffect::Unchanged);
                            }
                            return Err(InferenceFailureReason::StructuralMismatch {
                                left: Box::new(left.clone()),
                                right: Box::new(right.clone()),
                            });
                        }
                        slot.value_substitution = Some(value);
                        self.wake_variable(rep);
                        return Ok(SolveEffect::Changed);
                    }
                    self.bind(rep, ty, store)
                } else {
                    // Constraint replay is expected to revisit the same
                    // deferred term. Only publish progress for a new term.
                    if self.slot(rep).and_then(|slot| slot.deferred_term.as_ref()) == Some(term) {
                        Ok(SolveEffect::Unchanged)
                    } else {
                        if let Some(slot) = self.slot_mut(rep) {
                            slot.deferred_term = Some(term.clone());
                        }
                        for v in self.term_variables(term) {
                            let dep_rep = self.find_var(v);
                            if let Some(dep_slot) = self.slot_mut(dep_rep) {
                                if !dep_slot.term_watchers.contains(&rep) {
                                    dep_slot.term_watchers.push(rep);
                                }
                            }
                        }
                        self.dirty_var_terms.insert(rep);
                        Ok(SolveEffect::Changed)
                    }
                }
            }
            (InferenceTerm::Canonical(t1), InferenceTerm::Canonical(t2)) => {
                if t1 == t2 {
                    Ok(SolveEffect::Unchanged)
                } else {
                    Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    })
                }
            }
            (InferenceTerm::ExactCase { variant: v1, enum_type: e1 }, InferenceTerm::ExactCase { variant: v2, enum_type: e2 }) => {
                if v1 != v2 {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                self.unify_terms(e1, e2, store)
            }
            (InferenceTerm::Canonical(ty), InferenceTerm::ExactCase { variant, enum_type })
            | (InferenceTerm::ExactCase { variant, enum_type }, InferenceTerm::Canonical(ty)) => {
                if let TypeData::ExactCase {
                    variant: canon_var,
                    enum_type: canon_enum,
                } = store.get(*ty).clone()
                {
                    if canon_var != *variant {
                        return Err(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(left.clone()),
                            right: Box::new(right.clone()),
                        });
                    }
                    let canon_enum_term = InferenceTerm::Canonical(canon_enum);
                    self.unify_terms(enum_type, &canon_enum_term, store)
                } else {
                    Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    })
                }
            }
            (InferenceTerm::Applied { origin: o1, arguments: a1 }, InferenceTerm::Applied { origin: o2, arguments: a2 }) => {
                if let (Some(left_terms), Some(right_terms)) = (static_terms(a1), static_terms(a2)) {
                    if let Some(effect) = self.match_applied_constructor_shapes(o1, &left_terms, o2, &right_terms, store)? {
                        return Ok(effect);
                    }
                }
                if a1.len() != a2.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = self.unify_terms(o1, o2, store)?.is_changed();
                for (arg1, arg2) in a1.iter().zip(a2.iter()) {
                    changed |= self.unify_static_arguments(arg1, arg2, left, right, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::StaticData {
                    domain: d1,
                    constructor: c1,
                    arguments: a1,
                },
                InferenceTerm::StaticData {
                    domain: d2,
                    constructor: c2,
                    arguments: a2,
                },
            ) => {
                if d1 != d2 || c1 != c2 || a1.len() != a2.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_argument, right_argument) in a1.iter().zip(a2.iter()) {
                    changed |= self.unify_static_arguments(left_argument, right_argument, left, right, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::StaticApplication {
                    definition: d1,
                    arguments: a1,
                    result_kind: r1,
                },
                InferenceTerm::StaticApplication {
                    definition: d2,
                    arguments: a2,
                    result_kind: r2,
                },
            ) => {
                if d1 != d2 || r1 != r2 || a1.len() != a2.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_arg, right_arg) in a1.iter().zip(a2.iter()) {
                    changed |= self.unify_static_arguments(left_arg, right_arg, left, right, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::Canonical(ty), InferenceTerm::Applied { origin, arguments })
            | (InferenceTerm::Applied { origin, arguments }, InferenceTerm::Canonical(ty)) => {
                if let TypeData::ExactCase { enum_type, .. } = store.get(*ty).clone() {
                    let applied = InferenceTerm::Applied {
                        origin: origin.clone(),
                        arguments: arguments.clone(),
                    };
                    return self.unify_terms(&InferenceTerm::Canonical(enum_type), &applied, store);
                }
                Err(InferenceFailureReason::StructuralMismatch {
                    left: Box::new(left.clone()),
                    right: Box::new(right.clone()),
                })
            }
            (InferenceTerm::Canonical(ty), InferenceTerm::Callable(callable)) | (InferenceTerm::Callable(callable), InferenceTerm::Canonical(ty)) => {
                let TypeData::Callable(canonical) = store.get(*ty).clone() else {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                };
                let canonical_term = InferenceTerm::Callable(InferenceCallable {
                    parameters: canonical
                        .parameters
                        .iter()
                        .map(|parameter| InferenceCallableParameter {
                            label: parameter.label.clone(),
                            term: InferenceTerm::Canonical(parameter.ty),
                            rest: parameter.rest,
                            rest_value: parameter.rest_value,
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    return_type: Box::new(InferenceTerm::Canonical(canonical.return_type)),
                });
                self.unify_terms(&canonical_term, &InferenceTerm::Callable(callable.clone()), store)
            }
            (InferenceTerm::Canonical(ty), InferenceTerm::Tuple(tuple)) | (InferenceTerm::Tuple(tuple), InferenceTerm::Canonical(ty)) => {
                let canonical = match store.get(*ty) {
                    TypeData::Unit => InferenceTupleShape::closed(Box::new([])),
                    TypeData::Tuple(shape) => InferenceTupleShape::from_canonical(shape, InferenceTerm::Canonical),
                    _ => {
                        return Err(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(left.clone()),
                            right: Box::new(right.clone()),
                        });
                    }
                };
                self.unify_terms(&InferenceTerm::Tuple(canonical), &InferenceTerm::Tuple(tuple.clone()), store)
            }
            (InferenceTerm::Tuple(a), InferenceTerm::Tuple(b)) => {
                let mismatch = || InferenceFailureReason::StructuralMismatch {
                    left: Box::new(left.clone()),
                    right: Box::new(right.clone()),
                };
                use InferenceTupleRemainder as R;
                if a.elements.len() != b.elements.len() || a.iter().zip(b.iter()).any(|(a, b)| a.label != b.label) {
                    return Err(mismatch());
                }
                for (a, b) in [(&a.positional_remainder, &b.positional_remainder), (&a.labeled_remainder, &b.labeled_remainder)] {
                    if !matches!(
                        (a, b),
                        (R::Closed, R::Closed) | (R::Unconstrained, R::Unconstrained) | (R::Typed(_), R::Typed(_))
                    ) {
                        return Err(mismatch());
                    }
                }
                let mut changed = false;
                for (a, b) in a.terms().zip(b.terms()) {
                    changed |= self.unify_terms(a, b, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::ExactCase { .. }, _) | (_, InferenceTerm::ExactCase { .. }) => Err(InferenceFailureReason::StructuralMismatch {
                left: Box::new(left.clone()),
                right: Box::new(right.clone()),
            }),
            (InferenceTerm::Callable(left_callable), InferenceTerm::Callable(right_callable)) => {
                if left_callable.parameters.len() != right_callable.parameters.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_parameter, right_parameter) in left_callable.parameters.iter().zip(right_callable.parameters.iter()) {
                    if left_parameter.label != right_parameter.label
                        || left_parameter.rest != right_parameter.rest
                        || left_parameter.rest_value != right_parameter.rest_value
                    {
                        return Err(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(left.clone()),
                            right: Box::new(right.clone()),
                        });
                    }
                    changed |= self.unify_terms(&left_parameter.term, &right_parameter.term, store)?.is_changed();
                }
                changed |= self.unify_terms(&left_callable.return_type, &right_callable.return_type, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::Record(left_record), InferenceTerm::Record(right_record)) => {
                if left_record.tail != right_record.tail || left_record.fields.len() != right_record.fields.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_field, right_field) in left_record.fields.iter().zip(right_record.fields.iter()) {
                    if left_field.key != right_field.key {
                        return Err(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(left.clone()),
                            right: Box::new(right.clone()),
                        });
                    }
                    changed |= self.unify_terms(&left_field.term, &right_field.term, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::Family(left_family), InferenceTerm::Family(right_family)) => {
                if left_family.len() != right_family.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_member, right_member) in left_family.iter().zip(right_family.iter()) {
                    if left_member.operation != right_member.operation || left_member.member_kind != right_member.member_kind {
                        return Err(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(left.clone()),
                            right: Box::new(right.clone()),
                        });
                    }
                    changed |= self.unify_terms(&left_member.term, &right_member.term, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::AssociatedProjection { .. }, InferenceTerm::AssociatedProjection { .. }) => {
                if left == right {
                    return Ok(SolveEffect::Unchanged);
                }
                // Associated projections are non-injective by default. Do not
                // unify subjects or arguments backwards; preserve the required
                // equality as a residual proof obligation until normalization
                // can prove or refute it.
                self.defer_active_constraint();
                Ok(SolveEffect::Unchanged)
            }
            (
                InferenceTerm::Canonical(ty),
                other @ (InferenceTerm::Record(_)
                | InferenceTerm::Family(_)
                | InferenceTerm::AssociatedProjection { .. }
                | InferenceTerm::TypeMemberProjection { .. }
                | InferenceTerm::TypePack(_)
                | InferenceTerm::OpenTypePack { .. }
                | InferenceTerm::LabeledTypePack(_)
                | InferenceTerm::OpenLabeledTypePack { .. }
                | InferenceTerm::CompleteTypePack { .. }
                | InferenceTerm::TypePackConcat(_)
                | InferenceTerm::LabeledTypePackConcat(_)
                | InferenceTerm::TupleFromPacks { .. }
                | InferenceTerm::PackFromPacks { .. }
                | InferenceTerm::CallableFromPacks { .. }
                | InferenceTerm::PackProjection { .. }),
            )
            | (
                other @ (InferenceTerm::Record(_)
                | InferenceTerm::Family(_)
                | InferenceTerm::AssociatedProjection { .. }
                | InferenceTerm::TypeMemberProjection { .. }
                | InferenceTerm::TypePack(_)
                | InferenceTerm::OpenTypePack { .. }
                | InferenceTerm::LabeledTypePack(_)
                | InferenceTerm::OpenLabeledTypePack { .. }
                | InferenceTerm::CompleteTypePack { .. }
                | InferenceTerm::TypePackConcat(_)
                | InferenceTerm::LabeledTypePackConcat(_)
                | InferenceTerm::TupleFromPacks { .. }
                | InferenceTerm::PackFromPacks { .. }
                | InferenceTerm::CallableFromPacks { .. }
                | InferenceTerm::PackProjection { .. }),
                InferenceTerm::Canonical(ty),
            ) => {
                let canonical = self.type_id_to_inference(*ty, &HashMap::new(), store);
                if canonical == InferenceTerm::Canonical(*ty) {
                    if matches!(
                        other,
                        InferenceTerm::AssociatedProjection { .. } | InferenceTerm::TypeMemberProjection { .. } | InferenceTerm::PackProjection { .. }
                    ) {
                        self.defer_active_constraint();
                        return Ok(SolveEffect::Unchanged);
                    }
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                self.unify_terms(&canonical, other, store)
            }
            (InferenceTerm::TypePack(left_elems), InferenceTerm::TypePack(right_elems)) => {
                if left_elems.len() != right_elems.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_elem, right_elem) in left_elems.iter().zip(right_elems.iter()) {
                    changed |= self.unify_terms(left_elem, right_elem, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::OpenTypePack {
                    fixed: left_fixed,
                    remainder: left_remainder,
                },
                InferenceTerm::OpenTypePack {
                    fixed: right_fixed,
                    remainder: right_remainder,
                },
            ) => {
                if left_fixed.len() != right_fixed.len()
                    || !matches!(
                        (left_remainder, right_remainder),
                        (InferenceTupleRemainder::Unconstrained, InferenceTupleRemainder::Unconstrained)
                            | (InferenceTupleRemainder::Typed(_), InferenceTupleRemainder::Typed(_))
                    )
                {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_elem, right_elem) in left_fixed.iter().zip(right_fixed.iter()) {
                    changed |= self.unify_terms(left_elem, right_elem, store)?.is_changed();
                }
                if let (InferenceTupleRemainder::Typed(left_tail), InferenceTupleRemainder::Typed(right_tail)) = (left_remainder, right_remainder) {
                    changed |= self.unify_terms(left_tail, right_tail, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::LabeledTypePack(left_elems), InferenceTerm::LabeledTypePack(right_elems)) => {
                if left_elems.len() != right_elems.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_elem, right_elem) in left_elems.iter().zip(right_elems.iter()) {
                    if left_elem.label != right_elem.label {
                        return Err(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(left.clone()),
                            right: Box::new(right.clone()),
                        });
                    }
                    changed |= self.unify_terms(&left_elem.term, &right_elem.term, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::OpenLabeledTypePack {
                    fixed: left_fixed,
                    remainder: left_remainder,
                },
                InferenceTerm::OpenLabeledTypePack {
                    fixed: right_fixed,
                    remainder: right_remainder,
                },
            ) => {
                if left_fixed.len() != right_fixed.len()
                    || left_fixed.iter().zip(right_fixed.iter()).any(|(left, right)| left.label != right.label)
                    || !matches!(
                        (left_remainder, right_remainder),
                        (InferenceTupleRemainder::Unconstrained, InferenceTupleRemainder::Unconstrained)
                            | (InferenceTupleRemainder::Typed(_), InferenceTupleRemainder::Typed(_))
                    )
                {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_elem, right_elem) in left_fixed.iter().zip(right_fixed.iter()) {
                    changed |= self.unify_terms(&left_elem.term, &right_elem.term, store)?.is_changed();
                }
                if let (InferenceTupleRemainder::Typed(left_tail), InferenceTupleRemainder::Typed(right_tail)) = (left_remainder, right_remainder) {
                    changed |= self.unify_terms(left_tail, right_tail, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::CompleteTypePack {
                    positionals: left_pos,
                    labeled: left_lab,
                },
                InferenceTerm::CompleteTypePack {
                    positionals: right_pos,
                    labeled: right_lab,
                },
            ) => {
                let mut changed = self.unify_terms(left_pos, right_pos, store)?.is_changed();
                changed |= self.unify_terms(left_lab, right_lab, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::TypePackConcat(left_segs), InferenceTerm::TypePackConcat(right_segs)) => {
                if left_segs.len() != right_segs.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_seg, right_seg) in left_segs.iter().zip(right_segs.iter()) {
                    changed |= self.unify_terms(left_seg, right_seg, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::LabeledTypePackConcat(left_segs), InferenceTerm::LabeledTypePackConcat(right_segs)) => {
                if left_segs.len() != right_segs.len() {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                let mut changed = false;
                for (left_seg, right_seg) in left_segs.iter().zip(right_segs.iter()) {
                    changed |= self.unify_terms(left_seg, right_seg, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::TupleFromPacks {
                    positionals: left_pos,
                    labeled: left_lab,
                },
                InferenceTerm::TupleFromPacks {
                    positionals: right_pos,
                    labeled: right_lab,
                },
            ) => {
                if let (Some(a), Some(b)) = (
                    Self::complete_pack_projection_subject(left_pos, left_lab),
                    Self::complete_pack_projection_subject(right_pos, right_lab),
                ) {
                    return self.unify_terms(a, b, store);
                }
                let mut changed = self.unify_terms(left_pos, right_pos, store)?.is_changed();
                changed |= self.unify_terms(left_lab, right_lab, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::PackFromPacks {
                    positionals: left_pos,
                    labeled: left_lab,
                },
                InferenceTerm::PackFromPacks {
                    positionals: right_pos,
                    labeled: right_lab,
                },
            ) => {
                let mut changed = self.unify_terms(left_pos, right_pos, store)?.is_changed();
                changed |= self.unify_terms(left_lab, right_lab, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::TupleFromPacks { positionals, labeled }, InferenceTerm::Tuple(elements))
            | (InferenceTerm::Tuple(elements), InferenceTerm::TupleFromPacks { positionals, labeled }) => {
                let Some((tuple_pos, tuple_lab)) = Self::inference_tuple_lanes(elements) else {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                };
                self.unify_tuple_pack_lanes(positionals, labeled, tuple_pos, tuple_lab, store)
            }
            (
                InferenceTerm::CallableFromPacks {
                    positionals: left_pos,
                    labeled: left_lab,
                    return_type: left_ret,
                },
                InferenceTerm::CallableFromPacks {
                    positionals: right_pos,
                    labeled: right_lab,
                    return_type: right_ret,
                },
            ) => {
                let mut changed = self.unify_terms(left_pos, right_pos, store)?.is_changed();
                changed |= self.unify_terms(left_lab, right_lab, store)?.is_changed();
                changed |= self.unify_terms(left_ret, right_ret, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::CallableFromPacks {
                    positionals,
                    labeled,
                    return_type,
                },
                InferenceTerm::Callable(callable),
            )
            | (
                InferenceTerm::Callable(callable),
                InferenceTerm::CallableFromPacks {
                    positionals,
                    labeled,
                    return_type,
                },
            ) => {
                let Some((call_pos, call_lab)) = Self::inference_callable_lanes(callable) else {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                };
                let mut changed = self.unify_terms(positionals, &call_pos, store)?.is_changed();
                changed |= self.unify_terms(labeled, &call_lab, store)?.is_changed();
                changed |= self.unify_terms(return_type, &callable.return_type, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::PackProjection {
                    subject: left_subject,
                    lane: left_lane,
                },
                InferenceTerm::PackProjection {
                    subject: right_subject,
                    lane: right_lane,
                },
            ) => {
                if left_lane != right_lane {
                    return Err(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    });
                }
                if left_subject == right_subject {
                    return Ok(SolveEffect::Unchanged);
                }
                if *left_lane == InferencePackProjectionLane::Complete {
                    // Complete is the identity lane. Reduce it forward rather
                    // than treating generic projections as injective.
                    return self.unify_terms(left_subject, right_subject, store);
                }
                if let (Ok(left_ty), Ok(right_ty)) = (self.materialize(left_subject, store), self.materialize(right_subject, store)) {
                    let left_projected = match left_lane {
                        InferencePackProjectionLane::Positionals => store.project_positionals(left_ty),
                        InferencePackProjectionLane::Labeled => store.project_labeled(left_ty),
                        InferencePackProjectionLane::Complete => store.project_complete(left_ty),
                    }
                    .map_err(|_| InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    })?;
                    let right_projected = match right_lane {
                        InferencePackProjectionLane::Positionals => store.project_positionals(right_ty),
                        InferencePackProjectionLane::Labeled => store.project_labeled(right_ty),
                        InferencePackProjectionLane::Complete => store.project_complete(right_ty),
                    }
                    .map_err(|_| InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    })?;
                    return self.unify_terms(&InferenceTerm::Canonical(left_projected), &InferenceTerm::Canonical(right_projected), store);
                }
                // Positionals(P) == Positionals(Q) or Labeled(P) == Labeled(Q)
                // does NOT imply P == Q. Keep the equality mandatory and retry
                // after independent constraints solve the subjects.
                self.defer_active_constraint();
                Ok(SolveEffect::Unchanged)
            }
            (InferenceTerm::PackProjection { subject, lane }, other) | (other, InferenceTerm::PackProjection { subject, lane }) => {
                if *lane == InferencePackProjectionLane::Complete {
                    self.unify_terms(subject, other, store)
                } else if let Ok(subj_ty) = self.materialize(subject, store) {
                    let projected = match lane {
                        InferencePackProjectionLane::Positionals => store.project_positionals(subj_ty),
                        InferencePackProjectionLane::Labeled => store.project_labeled(subj_ty),
                        InferencePackProjectionLane::Complete => store.project_complete(subj_ty),
                    }
                    .map_err(InferenceMaterializationFailure::Pack)
                    .map_err(|_| InferenceFailureReason::StructuralMismatch {
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    })?;
                    self.unify_terms(&InferenceTerm::Canonical(projected), other, store)
                } else {
                    self.defer_active_constraint();
                    Ok(SolveEffect::Unchanged)
                }
            }
            (InferenceTerm::AssociatedProjection { .. }, _) | (_, InferenceTerm::AssociatedProjection { .. }) => {
                // An associated projection may be equal to a compound type
                // established by lexical generic evidence. Its subject must
                // not be solved backwards from that equality; preserve the
                // obligation for the generic proof layer instead.
                self.defer_active_constraint();
                Ok(SolveEffect::Unchanged)
            }
            // Type-member operations are not injective. Their subjects and
            // arguments may become canonical after other constraints solve,
            // but projection equality must not solve those children backwards.
            (InferenceTerm::TypeMemberProjection { .. }, InferenceTerm::TypeMemberProjection { .. })
                if self.term_for_expected(left) == self.term_for_expected(right) =>
            {
                // Apply established substitutions forward. Congruence proves
                // identical projections; it never infers their children.
                Ok(SolveEffect::Unchanged)
            }
            (InferenceTerm::TypeMemberProjection { .. }, _) | (_, InferenceTerm::TypeMemberProjection { .. }) => {
                self.defer_active_constraint();
                Ok(SolveEffect::Unchanged)
            }
            _ => Err(InferenceFailureReason::StructuralMismatch {
                left: Box::new(left.clone()),
                right: Box::new(right.clone()),
            }),
        }
    }

    fn project_supertype_term(
        &self,
        origin: &InferenceTerm,
        arguments: &[InferenceTerm],
        store: &TypeStore,
        hier: &dyn TypeHierarchy,
    ) -> Option<InferenceTerm> {
        let InferenceTerm::Canonical(origin_ty) = origin else { return None };
        let TypeData::Nominal { declaration } = store.get(*origin_ty) else {
            return None;
        };
        let template = hier.supertype_template(declaration)?;
        let mut substitution = HashMap::new();
        for (index, argument) in arguments.iter().enumerate() {
            if let Some(parameter) = store.find_type_parameter_id(&crate::types::parameter::TypeParameterOwner::Declaration(declaration.clone()), index as u32)
            {
                substitution.insert(parameter, argument.clone());
            }
        }
        Some(self.type_id_to_inference(template.supertype, &substitution, store))
    }

    fn check_subtype_with_control(
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        sub: TypeId,
        sup: TypeId,
        control: &CheckerControl,
    ) -> Result<bool, Box<InferenceOutcome>> {
        Self::classify_subtype_outcome(control.relation(|budget, cancel| check_subtype_bounded(store, hierarchy, sub, sup, budget, cancel)))
    }

    // Inference requires a static proof. Runtime obligations do not establish
    // a negative relation and must not eliminate a candidate substitution.
    fn classify_subtype_outcome(outcome: RelationOutcome) -> Result<bool, Box<InferenceOutcome>> {
        match outcome.normalize_refutation() {
            RelationOutcome::Proven { .. } => Ok(true),
            RelationOutcome::Refuted(_) => Ok(false),
            RelationOutcome::DynamicBoundary(_) => Err(Box::new(InferenceOutcome::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked)))),
            RelationOutcome::Blocked(BlockReason::BudgetExceeded(report)) => Err(Box::new(InferenceOutcome::BudgetExceeded(report))),
            RelationOutcome::Blocked(reason) => Err(Box::new(InferenceOutcome::Blocked(reason))),
            RelationOutcome::Cancelled => Err(Box::new(InferenceOutcome::Cancelled)),
            RelationOutcome::BudgetExceeded(report) => Err(Box::new(InferenceOutcome::BudgetExceeded(report))),
            RelationOutcome::InternalFailure(message) => Err(Box::new(InferenceOutcome::InternalFailure(InferenceFailureReason::InternalRelationFailure {
                message,
            }))),
        }
    }

    #[allow(clippy::result_large_err)]
    fn subtype_terms(
        &mut self,
        sub: &InferenceTerm,
        sup: &InferenceTerm,
        store: &mut TypeStore,
        hier: &dyn TypeHierarchy,
        control: &CheckerControl,
    ) -> Result<SolveEffect, SubtypeTermError> {
        if let Some(reduced) = self.symbolic_beta_reduce(sub, store) {
            return self.subtype_terms(&reduced, sup, store, hier, control);
        }
        if let Some(reduced) = self.symbolic_beta_reduce(sup, store) {
            return self.subtype_terms(sub, &reduced, store, hier, control);
        }
        // Once both terms are canonical, use the single bounded relation
        // semantics. This keeps solver-local inference from inventing a second
        // subtype algebra for nominal, union, and structural types.
        if !self.term_has_unresolved_variables(sub)
            && !self.term_has_unresolved_variables(sup)
            && !self.term_has_projection(sub, store)
            && !self.term_has_projection(sup, store)
            && let (Ok(sub_ty), Ok(sup_ty)) = (self.materialize(sub, store), self.materialize(sup, store))
        {
            return match Self::check_subtype_with_control(store, hier, sub_ty, sup_ty, control) {
                Ok(true) => Ok(SolveEffect::Unchanged),
                Ok(false) => Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                    left: Box::new(sub.clone()),
                    right: Box::new(sup.clone()),
                })),
                Err(outcome) => Err(SubtypeTermError::Outcome(outcome)),
            };
        }

        match (sub, sup) {
            (InferenceTerm::Canonical(ty), InferenceTerm::TupleFromPacks { .. }) if matches!(store.get(*ty), TypeData::Tuple(_) | TypeData::Unit) => {
                let term = self.type_id_to_inference(*ty, &HashMap::new(), store);
                self.subtype_terms(&term, sup, store, hier, control)
            }
            (InferenceTerm::TupleFromPacks { .. }, InferenceTerm::Canonical(ty)) if matches!(store.get(*ty), TypeData::Tuple(_) | TypeData::Unit) => {
                let term = self.type_id_to_inference(*ty, &HashMap::new(), store);
                self.subtype_terms(sub, &term, store, hier, control)
            }
            (InferenceTerm::ExactCase { variant: v1, enum_type: e1 }, InferenceTerm::ExactCase { variant: v2, enum_type: e2 }) => {
                if v1 != v2 {
                    return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }));
                }
                self.subtype_terms(e1, e2, store, hier, control)
            }
            (InferenceTerm::Canonical(sub_ty), InferenceTerm::ExactCase { variant, enum_type }) => match store.get(*sub_ty).clone() {
                TypeData::Never => Ok(SolveEffect::Unchanged),
                TypeData::ExactCase {
                    variant: sub_var,
                    enum_type: sub_enum,
                } if sub_var == *variant => self.subtype_terms(&InferenceTerm::Canonical(sub_enum), enum_type, store, hier, control),
                _ => Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                    left: Box::new(sub.clone()),
                    right: Box::new(sup.clone()),
                })),
            },
            (InferenceTerm::ExactCase { variant, enum_type }, InferenceTerm::Canonical(sup_ty)) => match store.get(*sup_ty).clone() {
                TypeData::ExactCase {
                    variant: sup_var,
                    enum_type: sup_enum,
                } => {
                    if *variant != sup_var {
                        return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(sub.clone()),
                            right: Box::new(sup.clone()),
                        }));
                    }
                    self.subtype_terms(enum_type, &InferenceTerm::Canonical(sup_enum), store, hier, control)
                }
                _ => self.subtype_terms(enum_type, sup, store, hier, control),
            },
            (InferenceTerm::ExactCase { enum_type, .. }, sup) if !matches!(sup, InferenceTerm::Var(_)) => {
                self.subtype_terms(enum_type, sup, store, hier, control)
            }
            (
                InferenceTerm::Applied { .. }
                | InferenceTerm::Callable(_)
                | InferenceTerm::Tuple(_)
                | InferenceTerm::Record(_)
                | InferenceTerm::StaticData { .. }
                | InferenceTerm::StaticApplication { .. },
                InferenceTerm::ExactCase { .. },
            ) => Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                left: Box::new(sub.clone()),
                right: Box::new(sup.clone()),
            })),
            (InferenceTerm::Var(sub_var), InferenceTerm::Var(sup_var)) => {
                let sub_rep = self.find_var(*sub_var);
                let sup_rep = self.find_var(*sup_var);
                if sub_rep == sup_rep {
                    return Ok(SolveEffect::Unchanged);
                }
                if let Some(sub_ty) = self.slot(sub_rep).and_then(|slot| slot.substitution) {
                    return self.subtype_terms(&InferenceTerm::Canonical(sub_ty), sup, store, hier, control);
                }
                if let Some(sup_ty) = self.slot(sup_rep).and_then(|slot| slot.substitution) {
                    return self.subtype_terms(sub, &InferenceTerm::Canonical(sup_ty), store, hier, control);
                }
                if self.edge_pairs.contains(&(sub_rep, sup_rep)) {
                    Ok(SolveEffect::Unchanged)
                } else {
                    let edge_id = EdgeId(self.subtype_edges.len() as u32);
                    self.subtype_edges.push(InferenceSubtypeEdge { sub: sub_rep, sup: sup_rep });
                    self.edge_pairs.insert((sub_rep, sup_rep));
                    self.edges_out.entry(sub_rep).or_default().push(edge_id);
                    self.edges_in.entry(sup_rep).or_default().push(edge_id);
                    self.enqueue_edge(edge_id);
                    Ok(SolveEffect::Changed)
                }
            }
            (InferenceTerm::Var(v), term) => {
                let rep = self.find_var(*v);
                if let Some(ty) = self.slot(rep).and_then(|slot| slot.substitution) {
                    self.subtype_terms(&InferenceTerm::Canonical(ty), term, store, hier, control)
                } else if let Ok(ty) = self.materialize(term, store) {
                    Ok(if self.add_upper_bound(rep, ty) {
                        SolveEffect::Changed
                    } else {
                        SolveEffect::Unchanged
                    })
                } else {
                    // A compound upper term with unresolved variables is a
                    // relation obligation, not an equality fallback. It will
                    // be revisited when its nested variables become concrete.
                    Ok(SolveEffect::Unchanged)
                }
            }
            (term, InferenceTerm::Var(v)) => {
                let rep = self.find_var(*v);
                if let Some(ty) = self.slot(rep).and_then(|slot| slot.substitution) {
                    self.subtype_terms(term, &InferenceTerm::Canonical(ty), store, hier, control)
                } else if let Ok(ty) = self.materialize(term, store) {
                    Ok(if self.add_lower_bound(rep, ty) {
                        SolveEffect::Changed
                    } else {
                        SolveEffect::Unchanged
                    })
                } else {
                    Ok(SolveEffect::Unchanged)
                }
            }
            (InferenceTerm::Union(members), sup) => {
                let mut changed = false;
                for member in members.iter() {
                    changed |= self.subtype_terms(member, sup, store, hier, control)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (_sub, InferenceTerm::Union(_)) => {
                // A non-materializable right union has alternatives. Do not
                // choose an arm speculatively; canonical relation handles the
                // finite arm rule once the left term is materializable.
                Ok(SolveEffect::Unchanged)
            }
            (sub, InferenceTerm::Intersection(members)) => {
                // Target intersection is conjunction: T <: A & B requires
                // both T <: A and T <: B.
                let mut changed = false;
                for member in members.iter() {
                    changed |= self.subtype_terms(sub, member, store, hier, control)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::Intersection(_), _sup) => {
                // Source intersection is disjunctive as a proof rule: one
                // factor below the target suffices. With unresolved local
                // terms, selecting a factor would be speculative. Defer until
                // materialization lets the canonical relation decide.
                Ok(SolveEffect::Unchanged)
            }
            (InferenceTerm::StaticData { .. }, InferenceTerm::StaticData { .. }) => Ok(self.unify_terms(sub, sup, store)?),
            (InferenceTerm::StaticApplication { .. }, InferenceTerm::StaticApplication { .. }) => Ok(self.unify_terms(sub, sup, store)?),
            (
                InferenceTerm::Applied {
                    origin: left_origin,
                    arguments: left_arguments,
                },
                InferenceTerm::Applied {
                    origin: right_origin,
                    arguments: right_arguments,
                },
            ) => {
                if let (Some(left_terms), Some(right_terms)) = (static_terms(left_arguments), static_terms(right_arguments)) {
                    if let Some(effect) = self.match_applied_constructor_shapes(left_origin, &left_terms, right_origin, &right_terms, store)? {
                        return Ok(effect);
                    }
                }
                if left_origin == right_origin {
                    if left_arguments.len() != right_arguments.len() {
                        return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(sub.clone()),
                            right: Box::new(sup.clone()),
                        }));
                    }
                    let declaration = match left_origin.as_ref() {
                        InferenceTerm::Canonical(ty) => store.nominal_origin_declaration(*ty).cloned(),
                        _ => None,
                    };
                    let mut changed = false;
                    for (index, (left, right)) in left_arguments.iter().zip(right_arguments.iter()).enumerate() {
                        if matches!((left, right), (InferenceStaticArgument::RecordRow(_), InferenceStaticArgument::RecordRow(_))) {
                            changed |= self.unify_static_arguments(left, right, sub, sup, store)?.is_changed();
                            continue;
                        }
                        let variance = declaration
                            .as_ref()
                            .and_then(|decl| store.get_parameter_variance(decl, index as u32))
                            .unwrap_or(Variance::Invariant);
                        changed |= match variance {
                            Variance::Covariant => match (left, right) {
                                (InferenceStaticArgument::Term(left), InferenceStaticArgument::Term(right)) => {
                                    self.subtype_terms(left, right, store, hier, control)?.is_changed()
                                }
                                _ => self.unify_static_arguments(left, right, sub, sup, store)?.is_changed(),
                            },
                            Variance::Contravariant => match (left, right) {
                                (InferenceStaticArgument::Term(left), InferenceStaticArgument::Term(right)) => {
                                    self.subtype_terms(right, left, store, hier, control)?.is_changed()
                                }
                                _ => self.unify_static_arguments(left, right, sub, sup, store)?.is_changed(),
                            },
                            Variance::Invariant => self.unify_static_arguments(left, right, sub, sup, store)?.is_changed(),
                        };
                    }
                    Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
                } else if let Some(left_terms) = static_terms(left_arguments)
                    && let Some(projected) = self.project_supertype_term(left_origin, &left_terms, store, hier)
                {
                    if projected == *sub {
                        return Ok(SolveEffect::Unchanged);
                    }
                    self.subtype_terms(&projected, sup, store, hier, control)
                } else {
                    Ok(SolveEffect::Unchanged)
                }
            }
            (InferenceTerm::Canonical(ty), other) => {
                let expanded = self.type_id_to_inference(*ty, &HashMap::new(), store);
                // Caller-owned parameters are rigid. If canonical expansion
                // leaves this type atomic, this relation is pending until
                // the other side becomes materializable; re-entering with
                // the same terms would never make structural progress.
                if expanded == InferenceTerm::Canonical(*ty) {
                    return Ok(SolveEffect::Unchanged);
                }
                if expanded == *other {
                    return Ok(SolveEffect::Unchanged);
                }
                self.subtype_terms(&expanded, other, store, hier, control)
            }
            (other, InferenceTerm::Canonical(ty)) => {
                let expanded = self.type_id_to_inference(*ty, &HashMap::new(), store);
                // Keep subtype direction intact when expanding the right
                // canonical term. Rigid canonical types cannot be solved by
                // the opposite compound term.
                if expanded == InferenceTerm::Canonical(*ty) {
                    return Ok(SolveEffect::Unchanged);
                }
                if expanded == *other {
                    return Ok(SolveEffect::Unchanged);
                }
                self.subtype_terms(other, &expanded, store, hier, control)
            }
            (InferenceTerm::Callable(left), InferenceTerm::Callable(right)) => {
                if left.parameters.len() != right.parameters.len() {
                    return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }));
                }
                let mut changed = false;
                for (left_parameter, right_parameter) in left.parameters.iter().zip(right.parameters.iter()) {
                    if left_parameter.label != right_parameter.label
                        || left_parameter.rest != right_parameter.rest
                        || left_parameter.rest_value != right_parameter.rest_value
                    {
                        return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(sub.clone()),
                            right: Box::new(sup.clone()),
                        }));
                    }
                    changed |= self
                        .subtype_terms(&right_parameter.term, &left_parameter.term, store, hier, control)?
                        .is_changed();
                }
                changed |= self.subtype_terms(&left.return_type, &right.return_type, store, hier, control)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::Tuple(left), InferenceTerm::Tuple(right)) => {
                use InferenceTupleRemainder as R;
                let mismatch = || {
                    SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    })
                };
                let split = |shape: &InferenceTupleShape| shape.elements.iter().position(|e| e.label.is_some()).unwrap_or(shape.elements.len());
                let (lp, ll) = left.elements.split_at(split(left));
                let (rp, rl) = right.elements.split_at(split(right));
                let lanes = [
                    (lp, rp, &left.positional_remainder, &right.positional_remainder),
                    (ll, rl, &left.labeled_remainder, &right.labeled_remainder),
                ];
                // Shape refutation precedes any payload constraint.
                for (source, target, st, tt) in lanes {
                    if source.len() < target.len()
                        || source.iter().zip(target).any(|(a, b)| a.label != b.label)
                        || (source.len() > target.len() && matches!(tt, R::Closed))
                        || !matches!((st, tt), (R::Closed, _) | (_, R::Unconstrained) | (R::Typed(_), R::Typed(_)))
                    {
                        return Err(mismatch());
                    }
                }
                let mut changed = false;
                for (source, target, st, tt) in lanes {
                    for (a, b) in source.iter().zip(target) {
                        changed |= self.subtype_terms(&a.term, &b.term, store, hier, control)?.is_changed();
                    }
                    if let R::Typed(bound) = tt {
                        for entry in &source[target.len()..] {
                            changed |= self.subtype_terms(&entry.term, bound, store, hier, control)?.is_changed();
                        }
                        if let R::Typed(source_bound) = st {
                            changed |= self.subtype_terms(source_bound, bound, store, hier, control)?.is_changed();
                        }
                    }
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::Record(left), InferenceTerm::Record(right)) => {
                let mut changed = false;
                for right_field in right.fields.iter() {
                    let Some(left_field) = left.fields.iter().find(|field| field.key == right_field.key) else {
                        return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(sub.clone()),
                            right: Box::new(sup.clone()),
                        }));
                    };
                    changed |= self.subtype_terms(&left_field.term, &right_field.term, store, hier, control)?.is_changed();
                }
                // A whole-row inference hole such as Record<_> is represented
                // as an otherwise-empty Record whose tail is a row variable.
                // Width subtyping alone would accept every concrete Record
                // without ever solving that variable. Preserve the subtype
                // checks above, but additionally equate the row hole with the
                // exact concrete row so the annotation materializes to the
                // initializer's shape.
                if right.fields.is_empty() && matches!(right.tail, crate::checker::row_inference::InferenceRecordTail::Var(_)) {
                    changed |= self.enqueue_record_row_equation(right, left).is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (InferenceTerm::Family(left), InferenceTerm::Family(right)) => {
                let mut changed = false;
                for right_member in right.iter() {
                    let Some(left_member) = left.iter().find(|member| member.operation == right_member.operation) else {
                        return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(sub.clone()),
                            right: Box::new(sup.clone()),
                        }));
                    };
                    if left_member.member_kind != right_member.member_kind {
                        return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                            left: Box::new(sub.clone()),
                            right: Box::new(sup.clone()),
                        }));
                    }
                    changed |= self.subtype_terms(&left_member.term, &right_member.term, store, hier, control)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::AssociatedProjection {
                    subject: left_subject,
                    trait_ref: left_trait_ref,
                    requirement: left_requirement,
                },
                InferenceTerm::AssociatedProjection {
                    subject: right_subject,
                    trait_ref: right_trait_ref,
                    requirement: right_requirement,
                },
            ) => {
                if left_requirement != right_requirement
                    || left_trait_ref.declaration != right_trait_ref.declaration
                    || left_trait_ref.arguments.len() != right_trait_ref.arguments.len()
                {
                    return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }));
                }
                let mut changed = self.unify_terms(left_subject, right_subject, store)?.is_changed();
                for (left_arg, right_arg) in left_trait_ref.arguments.iter().zip(right_trait_ref.arguments.iter()) {
                    changed |= self.unify_terms(left_arg, right_arg, store)?.is_changed();
                }
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::TupleFromPacks {
                    positionals: sub_pos,
                    labeled: sub_lab,
                },
                InferenceTerm::Tuple(elements),
            ) => {
                let Some((tuple_pos, tuple_lab)) = Self::inference_tuple_lanes(elements) else {
                    return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }));
                };
                Ok(self.unify_tuple_pack_lanes(sub_pos, sub_lab, tuple_pos, tuple_lab, store)?)
            }
            (
                InferenceTerm::Tuple(sub_elements),
                InferenceTerm::TupleFromPacks {
                    positionals: sup_pos,
                    labeled: sup_lab,
                },
            ) => {
                let Some((tuple_pos, tuple_lab)) = Self::inference_tuple_lanes(sub_elements) else {
                    return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }));
                };
                Ok(self.unify_tuple_pack_lanes(sup_pos, sup_lab, tuple_pos, tuple_lab, store)?)
            }
            (
                InferenceTerm::CallableFromPacks {
                    positionals: sub_pos,
                    labeled: sub_lab,
                    return_type: sub_ret,
                },
                InferenceTerm::Callable(sup_callable),
            ) => {
                let Some((call_pos, call_lab)) = Self::inference_callable_lanes(sup_callable) else {
                    return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }));
                };
                let mut changed = self.unify_terms(sub_pos, &call_pos, store)?.is_changed();
                changed |= self.unify_terms(sub_lab, &call_lab, store)?.is_changed();
                changed |= self.subtype_terms(sub_ret, &sup_callable.return_type, store, hier, control)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::Callable(sub_callable),
                InferenceTerm::CallableFromPacks {
                    positionals: sup_pos,
                    labeled: sup_lab,
                    return_type: sup_ret,
                },
            ) => {
                let Some((call_pos, call_lab)) = Self::inference_callable_lanes(sub_callable) else {
                    return Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }));
                };
                let mut changed = self.unify_terms(&call_pos, sup_pos, store)?.is_changed();
                changed |= self.unify_terms(&call_lab, sup_lab, store)?.is_changed();
                changed |= self.subtype_terms(&sub_callable.return_type, sup_ret, store, hier, control)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::TupleFromPacks {
                    positionals: sub_pos,
                    labeled: sub_lab,
                },
                InferenceTerm::TupleFromPacks {
                    positionals: sup_pos,
                    labeled: sup_lab,
                },
            ) => {
                if let (Some(a), Some(b)) = (
                    Self::complete_pack_projection_subject(sub_pos, sub_lab),
                    Self::complete_pack_projection_subject(sup_pos, sup_lab),
                ) {
                    return Ok(self.unify_terms(a, b, store)?);
                }
                let mut changed = self.unify_terms(sub_pos, sup_pos, store)?.is_changed();
                changed |= self.unify_terms(sub_lab, sup_lab, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::PackFromPacks {
                    positionals: sub_pos,
                    labeled: sub_lab,
                },
                InferenceTerm::PackFromPacks {
                    positionals: sup_pos,
                    labeled: sup_lab,
                },
            ) => {
                let mut changed = self.unify_terms(sub_pos, sup_pos, store)?.is_changed();
                changed |= self.unify_terms(sub_lab, sup_lab, store)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            (
                InferenceTerm::CallableFromPacks {
                    positionals: sub_pos,
                    labeled: sub_lab,
                    return_type: sub_ret,
                },
                InferenceTerm::CallableFromPacks {
                    positionals: sup_pos,
                    labeled: sup_lab,
                    return_type: sup_ret,
                },
            ) => {
                let mut changed = self.unify_terms(sub_pos, sup_pos, store)?.is_changed();
                changed |= self.unify_terms(sub_lab, sup_lab, store)?.is_changed();
                changed |= self.subtype_terms(sub_ret, sup_ret, store, hier, control)?.is_changed();
                Ok(if changed { SolveEffect::Changed } else { SolveEffect::Unchanged })
            }
            _ => {
                if self.term_has_projection(sub, store) || self.term_has_projection(sup, store) {
                    Ok(SolveEffect::Unchanged)
                } else {
                    Err(SubtypeTermError::Failure(InferenceFailureReason::StructuralMismatch {
                        left: Box::new(sub.clone()),
                        right: Box::new(sup.clone()),
                    }))
                }
            }
        }
    }

    /// Materializes an `InferenceTerm` into a canonical `TypeId`, preserving
    /// whether failure came from an unsolved variable or invalid application.
    pub fn materialize(&self, term: &InferenceTerm, store: &mut TypeStore) -> Result<TypeId, InferenceMaterializationFailure> {
        match term {
            InferenceTerm::Canonical(ty) => Ok(*ty),
            InferenceTerm::Rigid(rigid) => Err(InferenceMaterializationFailure::Rigid(*rigid)),
            InferenceTerm::Var(v) => {
                let rep = self.find_var(*v);
                if let Some(ty) = self.slot(rep).and_then(|slot| slot.substitution) {
                    Ok(ty)
                } else {
                    Err(InferenceMaterializationFailure::Unsolved(UnderconstrainedInference { unsolved_vars: vec![*v] }))
                }
            }
            InferenceTerm::ExactCase { variant, enum_type } => {
                let enum_ty = self.materialize(enum_type, store)?;
                let variant_id = store.variant_identity(*variant).clone();
                store
                    .exact_case_type(&variant_id, enum_ty)
                    .map_err(|_| InferenceMaterializationFailure::InvalidExactCase)
            }
            InferenceTerm::Applied { origin, arguments } => {
                let orig_ty = self.materialize(origin, store)?;
                let mut static_arguments = Vec::with_capacity(arguments.len());
                for argument in arguments.iter() {
                    static_arguments.push(self.materialize_static_argument(argument, store)?);
                }
                store
                    .apply_static_form(orig_ty, &static_arguments)
                    .map_err(InferenceMaterializationFailure::TypeApplication)
            }
            InferenceTerm::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.materialize_static_argument(argument, store))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(store.intern_with_kind(
                    TypeData::StaticApplication {
                        definition: definition.clone(),
                        arguments: arguments.into_boxed_slice(),
                        result_kind: *result_kind,
                    },
                    *result_kind,
                ))
            }
            InferenceTerm::StaticData {
                domain,
                constructor,
                arguments,
            } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.materialize_static_argument(argument, store))
                    .collect::<Result<Vec<_>, _>>()?;
                store
                    .static_data(*domain, *constructor, arguments.into_boxed_slice())
                    .map_err(|_| InferenceMaterializationFailure::InternalInvariant)
            }
            InferenceTerm::Union(members) => {
                let mut member_tys = Vec::with_capacity(members.len());
                for m in members.iter() {
                    member_tys.push(self.materialize(m, store)?);
                }
                Ok(store.union(&member_tys))
            }
            InferenceTerm::Intersection(members) => {
                let mut member_tys = Vec::with_capacity(members.len());
                for m in members.iter() {
                    member_tys.push(self.materialize(m, store)?);
                }
                Ok(store.intersection(&member_tys))
            }
            InferenceTerm::Tuple(shape) => {
                let mut elements = Vec::with_capacity(shape.elements.len());
                for element in shape.iter() {
                    elements.push(TupleTypeElement {
                        label: element.label.clone(),
                        ty: self.materialize(&element.term, store)?,
                    });
                }
                let positional = shape.positional_remainder.materialize(|term| self.materialize(term, store))?;
                let labeled = shape.labeled_remainder.materialize(|term| self.materialize(term, store))?;
                store
                    .try_open_tuple(elements.into_boxed_slice(), positional, labeled)
                    .map_err(|_| InferenceMaterializationFailure::InternalInvariant)
            }
            InferenceTerm::Callable(c) => {
                let mut params = Vec::with_capacity(c.parameters.len());
                for p in c.parameters.iter() {
                    params.push(CallableParameterType {
                        label: p.label.clone(),
                        ty: self.materialize(&p.term, store)?,
                        rest: p.rest,
                        rest_value: p.rest_value,
                    });
                }
                let ret = self.materialize(&c.return_type, store)?;
                Ok(store.callable(CallableType {
                    parameters: params.into_boxed_slice(),
                    return_type: ret,
                }))
            }
            InferenceTerm::Record(record) => {
                let normalized = self.normalized_record_row(record);
                let fields = normalized
                    .fields
                    .iter()
                    .map(|field| {
                        Ok(crate::types::row::RecordRowField {
                            key: field.key.clone(),
                            ty: self.materialize(&field.ty, store)?,
                            presence: field.presence,
                        })
                    })
                    .collect::<Result<Vec<_>, InferenceMaterializationFailure>>()?;
                let tail = match normalized.tail {
                    RecordRowTermTail::Closed => RecordRowTail::Closed,
                    RecordRowTermTail::Parameter(parameter) => RecordRowTail::Parameter(parameter),
                    RecordRowTermTail::Projection(proj) => RecordRowTail::Projection(proj),
                    RecordRowTermTail::Anonymous(rem) => RecordRowTail::Anonymous(rem.try_map(|ty| self.materialize(&ty, store))?),
                    RecordRowTermTail::Var(_) => return Err(InferenceMaterializationFailure::UnsupportedDomain),
                };
                store
                    .record_row_type_checked(fields, tail)
                    .map_err(|_| InferenceMaterializationFailure::InternalInvariant)
            }
            InferenceTerm::Family(family) => {
                let members = family
                    .iter()
                    .map(|member| {
                        Ok(FamilyMemberType {
                            operation: member.operation.clone(),
                            member_kind: member.member_kind,
                            ty: self.materialize(&member.term, store)?,
                        })
                    })
                    .collect::<Result<Vec<_>, InferenceMaterializationFailure>>()?;
                store.family_type(members).map_err(|_| InferenceMaterializationFailure::InternalInvariant)
            }
            InferenceTerm::AssociatedProjection {
                subject,
                trait_ref,
                requirement,
            } => {
                let subject_ty = self.materialize(subject, store)?;
                let mut arg_tys = Vec::with_capacity(trait_ref.arguments.len());
                for arg in trait_ref.arguments.iter() {
                    arg_tys.push(self.materialize(arg, store)?);
                }
                let trait_ref = crate::traits::TraitRef::new(trait_ref.declaration.clone(), arg_tys);
                Ok(store.associated_projection(subject_ty, trait_ref, requirement.clone()))
            }
            InferenceTerm::TypeMemberProjection {
                subject,
                selector,
                arguments,
                source_declaration,
                result_kind,
            } => {
                let projection = self.materialize_type_member_projection(subject, selector, arguments, source_declaration.as_ref(), store)?;
                Ok(store.type_member_projection(projection, *result_kind))
            }
            InferenceTerm::TypePack(elements) => {
                let mut elem_tys = Vec::with_capacity(elements.len());
                for e in elements.iter() {
                    elem_tys.push(self.materialize(e, store)?);
                }
                store.type_pack(elem_tys.into_boxed_slice()).map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::OpenTypePack { fixed, remainder } => {
                let mut fixed_tys = Vec::with_capacity(fixed.len());
                for e in fixed.iter() {
                    fixed_tys.push(self.materialize(e, store)?);
                }
                let remainder = remainder.materialize(|term| self.materialize(term, store))?;
                store
                    .open_type_pack(fixed_tys.into_boxed_slice(), remainder)
                    .map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::LabeledTypePack(elements) => {
                let mut elem_tys = Vec::with_capacity(elements.len());
                for e in elements.iter() {
                    elem_tys.push(crate::types::store::LabeledTypePackElement {
                        label: e.label.clone(),
                        element: self.materialize(&e.term, store)?,
                    });
                }
                store
                    .labeled_type_pack(elem_tys.into_boxed_slice())
                    .map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::OpenLabeledTypePack { fixed, remainder } => {
                let mut fixed_tys = Vec::with_capacity(fixed.len());
                for e in fixed.iter() {
                    fixed_tys.push(crate::types::store::LabeledTypePackElement {
                        label: e.label.clone(),
                        element: self.materialize(&e.term, store)?,
                    });
                }
                let remainder = remainder.materialize(|term| self.materialize(term, store))?;
                store
                    .open_labeled_type_pack(fixed_tys.into_boxed_slice(), remainder)
                    .map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::CompleteTypePack { positionals, labeled } => {
                let pos = self.materialize(positionals, store)?;
                let lab = self.materialize(labeled, store)?;
                store.complete_type_pack(pos, lab).map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::TypePackConcat(segments) => {
                let mut seg_tys = Vec::with_capacity(segments.len());
                for s in segments.iter() {
                    seg_tys.push(self.materialize(s, store)?);
                }
                store.type_pack_concat(&seg_tys).map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::LabeledTypePackConcat(segments) => {
                let mut seg_tys = Vec::with_capacity(segments.len());
                for s in segments.iter() {
                    seg_tys.push(self.materialize(s, store)?);
                }
                store.labeled_type_pack_concat(&seg_tys).map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::TupleFromPacks { positionals, labeled } => {
                let pos = self.materialize(positionals, store)?;
                let lab = self.materialize(labeled, store)?;
                store.tuple_from_packs(pos, lab).map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::PackFromPacks { positionals, labeled } => {
                let pos = self.materialize(positionals, store)?;
                let lab = self.materialize(labeled, store)?;
                store.pack_from_packs(pos, lab).map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                let pos = self.materialize(positionals, store)?;
                let lab = self.materialize(labeled, store)?;
                let ret = self.materialize(return_type, store)?;
                store.callable_from_packs(pos, lab, ret).map_err(InferenceMaterializationFailure::Pack)
            }
            InferenceTerm::PackProjection { subject, lane } => {
                let subj = self.materialize(subject, store)?;
                match lane {
                    InferencePackProjectionLane::Positionals => store.project_positionals(subj),
                    InferencePackProjectionLane::Labeled => store.project_labeled(subj),
                    InferencePackProjectionLane::Complete => store.project_complete(subj),
                }
                .map_err(InferenceMaterializationFailure::Pack)
            }
        }
    }

    fn materialize_static_argument(
        &self,
        argument: &InferenceStaticArgument,
        store: &mut TypeStore,
    ) -> Result<crate::types::store::StaticArgument, InferenceMaterializationFailure> {
        match argument {
            InferenceStaticArgument::Term(term) => {
                if let InferenceTerm::Var(variable) = term
                    && let Some(value) = self.solved_value_for_var(*variable)
                {
                    return Ok(crate::types::store::StaticArgument::Value(value));
                }
                self.materialize(term, store).map(crate::types::store::StaticArgument::Term)
            }
            InferenceStaticArgument::RecordRow(row) => {
                let normalized = self.normalized_record_row(row);
                let fields = normalized
                    .fields
                    .iter()
                    .map(|field| {
                        Ok(crate::types::row::RecordRowField {
                            key: field.key.clone(),
                            ty: self.materialize(&field.ty, store)?,
                            presence: field.presence,
                        })
                    })
                    .collect::<Result<Vec<_>, InferenceMaterializationFailure>>()?;
                let tail = match normalized.tail {
                    RecordRowTermTail::Closed => RecordRowTail::Closed,
                    RecordRowTermTail::Parameter(parameter) => RecordRowTail::Parameter(parameter),
                    RecordRowTermTail::Projection(projection) => RecordRowTail::Projection(projection),
                    RecordRowTermTail::Anonymous(rem) => RecordRowTail::Anonymous(rem.try_map(|ty| self.materialize(&ty, store))?),
                    RecordRowTermTail::Var(_) => return Err(InferenceMaterializationFailure::UnsupportedDomain),
                };
                store
                    .record_row_checked(fields, tail)
                    .map(crate::types::store::StaticArgument::RecordRow)
                    .map_err(|_| InferenceMaterializationFailure::UnsupportedDomain)
            }
            InferenceStaticArgument::DynamicType => Ok(crate::types::store::StaticArgument::DynamicType),
            InferenceStaticArgument::Value(value) => Ok(crate::types::store::StaticArgument::Value(*value)),
        }
    }

    fn materialize_type_member_projection(
        &self,
        subject: &InferenceProjectionSubject,
        selector: &TypeMemberSelector,
        arguments: &[InferenceTypeMemberArgument],
        source_declaration: Option<&TypeMemberDeclarationId>,
        store: &mut TypeStore,
    ) -> Result<TypeLevelProjection, InferenceMaterializationFailure> {
        let subject = match subject {
            InferenceProjectionSubject::Type(term) => ProjectionSubject::Type(self.materialize(term, store)?),
            InferenceProjectionSubject::RecordRow(row) => match self.materialize_static_argument(&InferenceStaticArgument::RecordRow(row.clone()), store)? {
                crate::types::store::StaticArgument::RecordRow(row) => ProjectionSubject::RecordRow(row),
                crate::types::store::StaticArgument::Term(_)
                | crate::types::store::StaticArgument::DynamicType
                | crate::types::store::StaticArgument::Value(_) => {
                    return Err(InferenceMaterializationFailure::InternalInvariant);
                }
            },
        };
        let arguments = arguments
            .iter()
            .map(|argument| match argument {
                InferenceTypeMemberArgument::Type(term) => self.materialize(term, store).map(TypeMemberArgument::Type),
                InferenceTypeMemberArgument::Const(value) => Ok(TypeMemberArgument::Const(value.clone())),
                InferenceTypeMemberArgument::RecordRow(row) => {
                    match self.materialize_static_argument(&InferenceStaticArgument::RecordRow(row.clone()), store)? {
                        crate::types::store::StaticArgument::RecordRow(row) => Ok(TypeMemberArgument::RecordRow(row)),
                        crate::types::store::StaticArgument::Term(_)
                        | crate::types::store::StaticArgument::DynamicType
                        | crate::types::store::StaticArgument::Value(_) => Err(InferenceMaterializationFailure::InternalInvariant),
                    }
                }
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();
        Ok(TypeLevelProjection {
            subject,
            selector: selector.clone(),
            arguments,
            source_declaration: source_declaration.cloned(),
            viewer: None,
        })
    }

    /// Normalizes materialized projections in deferred variable terms and constraints.
    /// A constraint rewrite counts as progress even without a new substitution.
    /// Ordinary propagation must retry rewritten relations to discharge or
    /// re-establish their residual obligations and retain failure provenance.
    pub fn extract_and_normalize_projections<F>(&mut self, store: &mut TypeStore, mut normalizer: F) -> Result<bool, InferenceFailureReason>
    where
        F: FnMut(&mut TypeStore, TypeId) -> Option<TypeId>,
    {
        let mut progress = false;

        // Check deferred_term slots for materialized projections
        for idx in 0..self.slots.len() {
            let var = self.slots[idx].id;
            let Some(term) = self.slots[idx].deferred_term.clone() else {
                continue;
            };
            let rep = self.find_var(var);
            if self.slot(rep).is_some_and(|slot| slot.substitution.is_none()) {
                if let Ok(ty) = self.materialize(&term, store) {
                    let normalized = normalizer(store, ty);
                    if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                        eprintln!("inference var {:?}: term={term:?} materialized={ty:?} normalized={normalized:?}", var);
                    }
                    if let Some(norm_ty) = normalized {
                        if norm_ty != ty || !self.term_has_unresolved_variables(&term) {
                            let effect = self.bind(rep, norm_ty, store)?;
                            progress |= effect.is_changed();
                        }
                    }
                }
            }
        }

        // Check constraints for projections where one side is materialized & normalizable
        let mut constraints = self.constraints.clone();
        let mut rewritten_indices = Vec::new();
        for (constraint_index, constraint) in constraints.iter_mut().enumerate() {
            let mut constraint_rewritten = false;
            match &mut constraint.relation {
                InferenceRelation::Equivalent(left, right) => {
                    let mut new_left = None;
                    let mut new_right = None;
                    if let Ok(left_ty) = self.materialize(left, store) {
                        let normalized = normalizer(store, left_ty);
                        if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                            eprintln!("inference constraint left={left:?} materialized={left_ty:?} normalized={normalized:?}");
                        }
                        if let Some(norm_ty) = normalized {
                            if norm_ty != left_ty {
                                new_left = Some(InferenceTerm::Canonical(norm_ty));
                            }
                        }
                    }
                    if let Ok(right_ty) = self.materialize(right, store) {
                        let normalized = normalizer(store, right_ty);
                        if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                            eprintln!("inference constraint right={right:?} materialized={right_ty:?} normalized={normalized:?}");
                        }
                        if let Some(norm_ty) = normalized {
                            if norm_ty != right_ty {
                                new_right = Some(InferenceTerm::Canonical(norm_ty));
                            }
                        }
                    }
                    if let Some(nl) = new_left {
                        *left = nl;
                        progress = true;
                        constraint_rewritten = true;
                    }
                    if let Some(nr) = new_right {
                        *right = nr;
                        progress = true;
                        constraint_rewritten = true;
                    }
                }
                InferenceRelation::Subtype(sub, sup) => {
                    let mut new_sub = None;
                    let mut new_sup = None;
                    if let Ok(sub_ty) = self.materialize(sub, store) {
                        let normalized = normalizer(store, sub_ty);
                        if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                            eprintln!("inference subtype sub={sub:?} materialized={sub_ty:?} normalized={normalized:?}");
                        }
                        if let Some(norm_ty) = normalized {
                            if norm_ty != sub_ty {
                                new_sub = Some(InferenceTerm::Canonical(norm_ty));
                            }
                        }
                    }
                    if let Ok(sup_ty) = self.materialize(sup, store) {
                        let normalized = normalizer(store, sup_ty);
                        if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                            eprintln!("inference subtype sup={sup:?} materialized={sup_ty:?} normalized={normalized:?}");
                        }
                        if let Some(norm_ty) = normalized {
                            if norm_ty != sup_ty {
                                new_sup = Some(InferenceTerm::Canonical(norm_ty));
                            }
                        }
                    }
                    if let Some(ns) = new_sub {
                        *sub = ns;
                        progress = true;
                        constraint_rewritten = true;
                    }
                    if let Some(ns) = new_sup {
                        *sup = ns;
                        progress = true;
                        constraint_rewritten = true;
                    }
                }
            }
            if constraint_rewritten {
                rewritten_indices.push(constraint_index as u32);
            }
        }
        self.constraints = constraints;
        for index in rewritten_indices {
            self.enqueue_constraint(index);
        }

        Ok(progress)
    }
}

/// Query-context owner for the ordinary type solver and the distinct record
/// row solver. It coordinates their fixed point without merging identities.
pub(crate) struct InferenceCoordinator {
    types: InferenceSession,
    rows: Rc<RefCell<RecordRowSolver<InferenceTerm>>>,
    row_variable_frames: HashMap<RecordRowVarId, InferenceFrameId>,
    row_parameter_bindings: HashMap<InferenceFrameId, HashMap<TypeParameterId, RecordRowVarId>>,
}

impl InferenceCoordinator {
    /// Forks solver state for speculative checking, preserving local identities
    /// while detaching type and row constraints from the live session.
    pub(crate) fn fork(&self) -> Self {
        let rows = Rc::new(RefCell::new(self.rows.borrow().clone()));
        let mut types = self.types.clone();
        types.row_solver = Rc::downgrade(&rows);
        Self {
            types,
            rows,
            row_variable_frames: self.row_variable_frames.clone(),
            row_parameter_bindings: self.row_parameter_bindings.clone(),
        }
    }

    pub(crate) fn new() -> Self {
        let rows = Rc::new(RefCell::new(RecordRowSolver::new()));
        let types = InferenceSession {
            row_solver: Rc::downgrade(&rows),
            ..InferenceSession::default()
        };
        Self {
            types,
            rows,
            row_variable_frames: HashMap::new(),
            row_parameter_bindings: HashMap::new(),
        }
    }

    pub(crate) fn fresh_record_row_variable_in_frame(&mut self, frame: InferenceFrameId) -> RecordRowVarId {
        let variable = self.rows.borrow_mut().fresh_var();
        self.row_variable_frames.insert(variable, frame);
        variable
    }

    pub(crate) fn bind_record_row_parameter(&mut self, frame: InferenceFrameId, parameter: TypeParameterId, variable: RecordRowVarId) {
        self.row_parameter_bindings.entry(frame).or_default().insert(parameter, variable);
    }

    pub(crate) fn row_parameter_terms_for_frame(&self, frame: InferenceFrameId) -> HashMap<TypeParameterId, RecordRowVarId> {
        let mut chain = Vec::new();
        let mut current = Some(frame);
        while let Some(candidate) = current {
            chain.push(candidate);
            current = self.types.frame_parent(candidate);
        }
        let mut bindings = HashMap::new();
        for ancestor in chain.into_iter().rev() {
            bindings.extend(
                self.row_parameter_bindings
                    .get(&ancestor)
                    .into_iter()
                    .flatten()
                    .map(|(&parameter, &variable)| (parameter, variable)),
            );
        }
        bindings
    }

    pub(crate) fn add_record_row_lacks(
        &mut self,
        variable: RecordRowVarId,
        field: crate::field_key::FieldKey,
    ) -> Result<(), crate::types::row_solver::RecordRowFailure<InferenceTerm>> {
        self.rows.borrow_mut().add_lacks(variable, field)
    }

    pub(crate) fn row_solution_for_roots(
        &self,
        frame: InferenceFrameId,
        roots: &[RecordRowVarId],
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> RecordRowSolveResult<InferenceTerm> {
        let mut solver = self.rows.borrow().clone();
        match solver.solve_shapes_for_roots(&[], &[], budget, cancellation) {
            RecordRowShapeSolveResult::Solved { solution, .. } => {
                let mut unresolved = Vec::new();
                for root in roots {
                    let normalized = solver.normalize_term(&RecordRowTerm {
                        fields: Box::new([]),
                        tail: RecordRowTermTail::Var(*root),
                    });
                    if let RecordRowTermTail::Var(tail) = normalized.tail
                        && !self.row_variable_is_owned_by_ancestor_frame(tail, frame)
                    {
                        unresolved.push(*root);
                    }
                }
                unresolved.sort_unstable();
                unresolved.dedup();
                if unresolved.is_empty() {
                    RecordRowSolveResult::Solved(solution)
                } else {
                    RecordRowSolveResult::Underconstrained(crate::types::row_solver::RecordRowUnderconstrained {
                        variables: unresolved.into_boxed_slice(),
                    })
                }
            }
            RecordRowShapeSolveResult::Underconstrained(result) => RecordRowSolveResult::Underconstrained(result),
            RecordRowShapeSolveResult::Rejected(error) => RecordRowSolveResult::Rejected(error),
            RecordRowShapeSolveResult::Blocked(reason) => RecordRowSolveResult::Blocked(reason),
            RecordRowShapeSolveResult::Cancelled => RecordRowSolveResult::Cancelled,
            RecordRowShapeSolveResult::BudgetExceeded(report) => RecordRowSolveResult::BudgetExceeded(report),
            RecordRowShapeSolveResult::InternalFailure(id) => RecordRowSolveResult::InternalFailure(id),
        }
    }

    pub(crate) fn row_variable_is_owned_by_ancestor_frame(&self, variable: RecordRowVarId, frame: InferenceFrameId) -> bool {
        let Some(owner) = self.row_variable_frames.get(&variable).copied() else {
            return false;
        };
        let mut current = self.types.frame_parent(frame);
        while let Some(candidate) = current {
            if candidate == owner {
                return true;
            }
            current = self.types.frame_parent(candidate);
        }
        false
    }

    pub(crate) fn term_has_unresolved_ancestor_row(&self, term: &InferenceTerm, solution: &RecordRowSolution<InferenceTerm>, frame: InferenceFrameId) -> bool {
        self.row_variable_frames.keys().copied().any(|root| {
            if !self.types.term_contains_row_variable(term, root) {
                return false;
            }
            let mut current = root;
            let mut seen = HashSet::new();
            loop {
                if !seen.insert(current) {
                    return false;
                }
                match solution.term_for(current) {
                    Some(row) => match row.tail {
                        RecordRowTermTail::Var(next) => current = next,
                        RecordRowTermTail::Closed | RecordRowTermTail::Parameter(_) | RecordRowTermTail::Projection(_) | RecordRowTermTail::Anonymous(_) => {
                            return false;
                        }
                    },
                    None => return self.row_variable_is_owned_by_ancestor_frame(current, frame),
                }
            }
        })
    }

    pub(crate) fn enqueue_record_row_equation(&mut self, left: &InferenceRecord, right: &InferenceRecord) -> SolveEffect {
        self.types.enqueue_record_row_equation(left, right)
    }

    pub(crate) fn propagate_with_control(
        &mut self,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        control: &CheckerControl,
    ) -> Result<bool, Box<InferenceOutcome>> {
        let mut any_changed = false;
        loop {
            let ordinary_changed = self.types.propagate_with_control(store, hierarchy, control)?;
            any_changed |= ordinary_changed;
            let pending_rows = self.types.take_pending_row_equations();
            if pending_rows.is_empty() {
                return Ok(any_changed);
            }

            let equations = pending_rows
                .iter()
                .map(|equation| (record_term_for_row_solver(&equation.left), record_term_for_row_solver(&equation.right)))
                .collect::<Vec<_>>();
            let row_state = self.rows.borrow().clone();
            let slots = &self.types.slots;
            let rows = self.rows.clone();
            let row_result = control.relation(|budget, cancellation| {
                rows.borrow_mut()
                    .solve_shapes_for_roots_with_payload_occurs(&equations, &[], budget, cancellation, |target, payload| {
                        inference_term_contains_row_variable(payload, target, &row_state, slots, &mut HashSet::new())
                    })
            });
            match row_result {
                RecordRowShapeSolveResult::Solved { field_equations, .. } => {
                    for (_, left, right) in field_equations {
                        self.types
                            .add_constraint(InferenceRelation::Equivalent(left, right), ConstraintOrigin::Explicit, None);
                    }
                    any_changed = true;
                }
                RecordRowShapeSolveResult::Underconstrained(_) => {
                    unreachable!("row shape solving without completion roots cannot be underconstrained")
                }
                RecordRowShapeSolveResult::Rejected(failure) => {
                    // Prefix propagation is provisional: callers may inspect
                    // the error and continue collecting arguments. Do not
                    // consume the rejected equations or retain partial row
                    // substitutions from a failed batch. The final solve must
                    // observe the same rejection.
                    *self.rows.borrow_mut() = row_state;
                    self.types.pending_row_equations = pending_rows;
                    return Err(Box::new(self.types.failure_outcome(InferenceFailureReason::RowRejected(failure), None, None)));
                }
                RecordRowShapeSolveResult::Blocked(reason) => {
                    return Err(Box::new(InferenceOutcome::Blocked(match reason {
                        crate::types::row_solver::RecordRowBlockedReason::UnboundVariable(_) => BlockReason::RecursiveFixpoint,
                        crate::types::row_solver::RecordRowBlockedReason::AmbiguousExtension => BlockReason::RecursiveFixpoint,
                    })));
                }
                RecordRowShapeSolveResult::Cancelled => return Err(Box::new(InferenceOutcome::Cancelled)),
                RecordRowShapeSolveResult::BudgetExceeded(report) => return Err(Box::new(InferenceOutcome::BudgetExceeded(report))),
                RecordRowShapeSolveResult::InternalFailure(id) => {
                    return Err(Box::new(InferenceOutcome::InternalFailure(InferenceFailureReason::InternalRowSolverFailure {
                        incident: id.0,
                    })));
                }
            }
        }
    }

    pub(crate) fn solve_with_control(&mut self, store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, control: &CheckerControl) -> InferenceOutcome {
        match self.propagate_with_control(store, hierarchy, control) {
            Ok(_) => self.types.finish_root(),
            Err(outcome) => *outcome,
        }
    }
}

impl Deref for InferenceCoordinator {
    type Target = InferenceSession;

    fn deref(&self) -> &Self::Target {
        &self.types
    }
}

impl DerefMut for InferenceCoordinator {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.types
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ConstraintOrigin, InferenceCallable, InferenceCallableParameter, InferenceFailureReason, InferenceOutcome, InferenceRecord, InferenceRelation,
        InferenceSession, InferenceTerm, InferenceTraitRef,
    };
    use crate::checker::context::CheckerControl;
    use crate::identity::{DeclarationId, InferVarId};
    use crate::traits::AssociatedTypeRequirementId;
    use crate::types::id::{KindId, RigidTypeVariableId, TypeId};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::TypeStore;
    use telos_modules::identity::ModuleId;

    fn test_decl(name: &str) -> DeclarationId {
        DeclarationId::new(ModuleId::universe_root(), name.into())
    }

    fn exhaustive_constructor_position_reference(known_types: &[Option<TypeId>], actual_arguments: &[TypeId]) -> Option<Vec<usize>> {
        fn enumerate(formal_len: usize, actual_len: usize, next_actual: usize, positions: &mut Vec<usize>, candidates: &mut Vec<Vec<usize>>) {
            if positions.len() == formal_len {
                candidates.push(positions.clone());
                return;
            }
            let remaining = formal_len - positions.len();
            for position in next_actual..=actual_len - remaining {
                positions.push(position);
                enumerate(formal_len, actual_len, position + 1, positions, candidates);
                positions.pop();
            }
        }

        if known_types.len() > actual_arguments.len() {
            return None;
        }
        let mut candidates = Vec::new();
        enumerate(known_types.len(), actual_arguments.len(), 0, &mut Vec::new(), &mut candidates);
        candidates.retain(|positions| {
            known_types
                .iter()
                .zip(positions)
                .all(|(known, position)| known.is_none_or(|known| known == actual_arguments[*position]))
        });
        if candidates.len() == 1 {
            candidates.pop()
        } else if candidates.len() > 1 && known_types.iter().all(Option::is_none) {
            Some((actual_arguments.len() - known_types.len()..actual_arguments.len()).collect())
        } else {
            None
        }
    }

    #[test]
    fn constructor_position_selection_matches_exhaustive_reference_for_small_inputs() {
        let mut store = TypeStore::new();
        let first = store.nominal(test_decl("ConstructorPositionFirst"));
        let second = store.nominal(test_decl("ConstructorPositionSecond"));
        let mut session = InferenceSession::new();
        let unknown = session.fresh_variable(KindId::TYPE);

        for actual_len in 0..=5 {
            for actual_mask in 0..(1_usize << actual_len) {
                let actual_arguments = (0..actual_len)
                    .map(|index| if (actual_mask & (1 << index)) == 0 { first } else { second })
                    .collect::<Vec<_>>();
                for formal_len in 0..=actual_len {
                    for mut pattern in 0..3_usize.pow(formal_len as u32) {
                        let known_types = (0..formal_len)
                            .map(|_| {
                                let digit = pattern % 3;
                                pattern /= 3;
                                match digit {
                                    0 => None,
                                    1 => Some(first),
                                    _ => Some(second),
                                }
                            })
                            .collect::<Vec<_>>();
                        let formal_arguments = known_types
                            .iter()
                            .map(|known| known.map_or(InferenceTerm::Var(unknown), InferenceTerm::Canonical))
                            .collect::<Vec<_>>();
                        let expected = exhaustive_constructor_position_reference(&known_types, &actual_arguments);
                        let actual = session.select_constructor_positions(&formal_arguments, &actual_arguments, &mut store);
                        assert_eq!(actual, expected, "n={actual_len}, actual={actual_arguments:?}, formal={known_types:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn constructor_position_selection_handles_adversarial_width_without_enumeration() {
        let mut store = TypeStore::new();
        let actual_type = store.nominal(test_decl("ConstructorPositionActual"));
        let mut session = InferenceSession::new();
        let unknown = InferenceTerm::Var(session.fresh_variable(KindId::TYPE));
        let actual_arguments = vec![actual_type; 64];
        let unknown_formals = vec![unknown.clone(); 32];

        assert_eq!(
            session.select_constructor_positions(&unknown_formals, &actual_arguments, &mut store),
            Some((32..64).collect())
        );
        assert_eq!(
            session.select_constructor_positions(&vec![unknown.clone(); 65], &actual_arguments, &mut store),
            None
        );

        let mut ambiguous_formals = unknown_formals;
        ambiguous_formals[0] = InferenceTerm::Canonical(actual_type);
        assert_eq!(session.select_constructor_positions(&ambiguous_formals, &actual_arguments, &mut store), None);
    }

    #[cfg(feature = "perf-observability")]
    #[test]
    fn constructor_position_observability_records_widths_and_outcomes() {
        use telos_observability::{ObservabilityLevel, PerfCounter, PerfRecorder, PerfRunMetadata};

        let recorder = PerfRecorder::new(PerfRunMetadata::new("constructor-position", ObservabilityLevel::Detailed));
        let _guard = recorder.context().install_current_thread();
        let mut store = TypeStore::new();
        let first = store.nominal(test_decl("ConstructorPositionMetricFirst"));
        let second = store.nominal(test_decl("ConstructorPositionMetricSecond"));
        let third = store.nominal(test_decl("ConstructorPositionMetricThird"));
        let mut session = InferenceSession::new();
        let unknown = InferenceTerm::Var(session.fresh_variable(KindId::TYPE));

        assert_eq!(session.select_constructor_positions(&[unknown], &[first, second], &mut store), Some(vec![1]));
        assert_eq!(
            session.select_constructor_positions(&[InferenceTerm::Canonical(second)], &[first, second], &mut store),
            Some(vec![1])
        );
        assert_eq!(
            session.select_constructor_positions(&[InferenceTerm::Canonical(first)], &[first, first], &mut store),
            None
        );
        assert_eq!(
            session.select_constructor_positions(&[InferenceTerm::Canonical(third)], &[first, second], &mut store),
            None
        );

        let report = recorder.report();
        let counter = |counter| report.counters.get(&counter).copied().unwrap_or(0);
        assert_eq!(counter(PerfCounter::GenericInferenceConstructorPositionCalls), 4);
        assert_eq!(counter(PerfCounter::GenericInferenceConstructorPositionNoEvidenceSelections), 1);
        assert_eq!(counter(PerfCounter::GenericInferenceConstructorPositionUniqueSelections), 1);
        assert_eq!(counter(PerfCounter::GenericInferenceConstructorPositionAmbiguousSelections), 1);
        assert_eq!(counter(PerfCounter::GenericInferenceConstructorPositionNoMatchSelections), 1);

        let formal_width = report
            .distributions
            .get("generic_inference_constructor_position_formal_width")
            .expect("formal width distribution");
        assert_eq!((formal_width.count, formal_width.sum, formal_width.max), (4, 4, 1));
        let actual_width = report
            .distributions
            .get("generic_inference_constructor_position_actual_width")
            .expect("actual width distribution");
        assert_eq!((actual_width.count, actual_width.sum, actual_width.max), (4, 8, 2));
    }

    #[test]
    fn inference_relation_projection_requires_definitive_negative_evidence() {
        use crate::types::evidence::UnknownReason;
        use crate::types::outcome::{BlockReason, BudgetKind, BudgetReport, DynamicBoundaryObligation, RelationFailure, RelationOutcome};
        let store = TypeStore::new();
        let actual = store.unit();
        let expected = store.never();
        let classify = InferenceSession::classify_subtype_outcome;
        assert_eq!(classify(RelationOutcome::proven(())), Ok(true));
        assert_eq!(
            classify(RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual, expected })),
            Ok(false)
        );
        assert_eq!(
            classify(RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
                reason: "runtime obligation".into()
            })),
            Err(Box::new(InferenceOutcome::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked))))
        );
        assert_eq!(
            classify(RelationOutcome::Refuted(RelationFailure::DepthExceeded)),
            Err(Box::new(InferenceOutcome::Blocked(BlockReason::RecursiveFixpoint)))
        );
        let report = BudgetReport::new(BudgetKind::Steps, 1, 2);
        assert_eq!(
            classify(RelationOutcome::Blocked(BlockReason::BudgetExceeded(report.clone()))),
            Err(Box::new(InferenceOutcome::BudgetExceeded(report)))
        );
        assert_eq!(classify(RelationOutcome::Cancelled), Err(Box::new(InferenceOutcome::Cancelled)));
    }

    #[test]
    fn missing_variable_metadata_is_an_internal_failure() {
        let mut session = InferenceSession::new();
        let outcome = session.failure_outcome(
            InferenceFailureReason::MissingVariableMetadata {
                var: InferVarId::from_index(99),
            },
            None,
            None,
        );

        assert!(matches!(
            outcome,
            InferenceOutcome::InternalFailure(InferenceFailureReason::MissingVariableMetadata { .. })
        ));
    }

    #[test]
    fn inference_intersection_preserves_structure_and_materializes_back() {
        let mut store = TypeStore::new();
        let left = store.nominal(test_decl("Left"));
        let right = store.nominal(test_decl("Right"));
        let intersection = store.intersection(&[left, right]);
        let session = InferenceSession::new();

        let term = session.type_id_to_inference(intersection, &std::collections::HashMap::new(), &store);
        let InferenceTerm::Intersection(members) = &term else {
            panic!("canonical intersection must remain structural in inference: {term:?}");
        };
        assert_eq!(members.len(), 2);
        assert!(members.iter().any(|member| member == &InferenceTerm::Canonical(left)));
        assert!(members.iter().any(|member| member == &InferenceTerm::Canonical(right)));

        assert_eq!(session.materialize(&term, &mut store).unwrap(), intersection);
    }

    #[test]
    fn open_tuple_lanes_survive_solver_capture_and_reassembly() {
        use crate::types::store::{AnonymousTupleRemainder, TupleTypeElement};

        let mut store = TypeStore::new();
        let positional_head = store.nominal(test_decl("SolverOpenPosHead"));
        let positional_tail = store.nominal(test_decl("SolverOpenPosTail"));
        let labeled_head = store.nominal(test_decl("SolverOpenLabelHead"));
        let labeled_tail = store.nominal(test_decl("SolverOpenLabelTail"));
        let open = store
            .try_open_tuple(
                vec![
                    TupleTypeElement::unlabeled(positional_head),
                    TupleTypeElement::labeled("field".into(), labeled_head),
                ]
                .into_boxed_slice(),
                AnonymousTupleRemainder::Typed(positional_tail),
                AnonymousTupleRemainder::Typed(labeled_tail),
            )
            .expect("open Tuple");

        let session = InferenceSession::new();
        let term = session.type_id_to_inference(open, &std::collections::HashMap::new(), &store);
        let InferenceTerm::Tuple(shape) = term else {
            panic!("canonical open Tuple must remain a Tuple shape in inference");
        };
        let (positionals, labeled) = InferenceSession::inference_tuple_lanes(&shape).expect("open lane capture");

        let InferenceTerm::OpenTypePack { fixed, remainder } = &positionals else {
            panic!("open positional Tuple lane must capture as OpenTypePack: {positionals:?}");
        };
        assert_eq!(fixed.as_ref(), &[InferenceTerm::Canonical(positional_head)]);
        assert_eq!(remainder.term(), Some(&InferenceTerm::Canonical(positional_tail)),);

        let InferenceTerm::OpenLabeledTypePack { fixed, remainder } = &labeled else {
            panic!("open labeled Tuple lane must capture as OpenLabeledTypePack: {labeled:?}");
        };
        assert_eq!(fixed.len(), 1);
        assert_eq!(fixed[0].label.as_ref(), "field");
        assert_eq!(fixed[0].term, InferenceTerm::Canonical(labeled_head));
        assert_eq!(remainder.term(), Some(&InferenceTerm::Canonical(labeled_tail)),);

        let reconstructed = InferenceTerm::TupleFromPacks {
            positionals: Box::new(positionals),
            labeled: Box::new(labeled),
        };
        assert_eq!(
            session.materialize(&reconstructed, &mut store).expect("materialize reconstructed open Tuple"),
            open,
        );
    }

    #[test]
    fn normalization_rewrite_counts_as_progress_before_residual_retry() {
        let mut store = TypeStore::new();
        let subject = store.nominal(test_decl("Subject"));
        let float = store.nominal(test_decl("Float"));
        let iterable = test_decl("Iterate");
        let projection = InferenceTerm::AssociatedProjection {
            subject: Box::new(InferenceTerm::Canonical(subject)),
            trait_ref: InferenceTraitRef {
                declaration: iterable.clone(),
                arguments: Box::new([]),
            },
            requirement: AssociatedTypeRequirementId::new(iterable, 0),
        };
        let projection_ty = InferenceSession::new()
            .materialize(&projection, &mut store)
            .expect("associated projection should materialize");
        let mut session = InferenceSession::new();
        session.add_constraint(
            InferenceRelation::Equivalent(projection, InferenceTerm::Canonical(float)),
            ConstraintOrigin::Explicit,
            None,
        );
        let control = CheckerControl::default();
        let hierarchy = MapTypeHierarchy::new();

        session
            .propagate_with_control(&mut store, &hierarchy, &control)
            .expect("symbolic projection should defer as a residual");
        assert_eq!(session.residual_obligations().len(), 1);

        let progress = session
            .extract_and_normalize_projections(&mut store, |_, ty| (ty == projection_ty).then_some(float))
            .expect("projection normalization should succeed");
        assert!(progress, "rewriting a constraint must request canonical retry");
        assert_eq!(session.residual_obligations().len(), 1, "normalization alone is not proof");
        assert!(matches!(session.finish_root(), InferenceOutcome::Underconstrained(_)));

        session
            .propagate_with_control(&mut store, &hierarchy, &control)
            .expect("canonical retry should prove the normalized equality");
        assert!(session.residual_obligations().is_empty());
        assert!(session.finish_root().is_solved());
    }

    #[test]
    fn normalized_projection_conflict_is_adjudicated_on_canonical_retry() {
        for projection_on_left in [true, false] {
            let mut store = TypeStore::new();
            let subject = store.nominal(test_decl("Subject"));
            let float = store.nominal(test_decl("Float"));
            let int = store.nominal(test_decl("Int"));
            let iterable = test_decl("Iterate");
            let projection = InferenceTerm::AssociatedProjection {
                subject: Box::new(InferenceTerm::Canonical(subject)),
                trait_ref: InferenceTraitRef {
                    declaration: iterable.clone(),
                    arguments: Box::new([]),
                },
                requirement: AssociatedTypeRequirementId::new(iterable, 0),
            };
            let mut session = InferenceSession::new();
            let projection_ty = session.materialize(&projection, &mut store).expect("materialized projection");
            let relation = if projection_on_left {
                InferenceRelation::Equivalent(projection, InferenceTerm::Canonical(float))
            } else {
                InferenceRelation::Equivalent(InferenceTerm::Canonical(float), projection)
            };
            session.add_constraint(relation, ConstraintOrigin::Explicit, None);
            let control = CheckerControl::default();
            let hierarchy = MapTypeHierarchy::new();
            session.propagate_with_control(&mut store, &hierarchy, &control).expect("projection defers");
            assert!(
                session
                    .extract_and_normalize_projections(&mut store, |_, ty| (ty == projection_ty).then_some(int))
                    .expect("normalization rewrites without adjudicating")
            );
            assert_eq!(session.residual_obligations().len(), 1);
            let outcome = session.propagate_with_control(&mut store, &hierarchy, &control).expect_err("Int is not Float");
            assert!(matches!(
                *outcome,
                InferenceOutcome::Conflicting(ref conflict)
                    if conflict.constraint_index == Some(0) && conflict.origin == Some(ConstraintOrigin::Explicit)
            ));
        }
    }

    #[test]
    fn nested_frames_share_allocator_without_reusing_variables() {
        let mut session = InferenceSession::new();
        let root = session.root_frame();
        let child = session.begin_frame(Some(root));
        let sibling = session.begin_frame(Some(root));
        let root_var = session.fresh_variable_in_frame(root, KindId::TYPE);
        let child_var = session.fresh_variable_in_frame(child, KindId::TYPE);
        let sibling_var = session.fresh_variable_in_frame(sibling, KindId::TYPE);

        assert_ne!(root_var, child_var);
        assert_ne!(child_var, sibling_var);
        assert_eq!(session.slot(root_var).map(|slot| slot.frame), Some(root));
        assert_eq!(session.slot(child_var).map(|slot| slot.frame), Some(child));
        assert_eq!(session.frame_parent(child), Some(root));
        assert!(!session.frame_is_closed(child));
        session.close_frame(child);
        assert!(session.frame_is_closed(child));
    }

    #[test]
    fn compound_subtype_uses_declared_variance() {
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::variance::Variance;
        use telos_modules::identity::ModuleId;

        let mut store = TypeStore::new();
        let mut hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let int = store.nominal(DeclarationId::new(ModuleId::universe_root(), "Int".into()));
        let number_decl = DeclarationId::new(ModuleId::universe_root(), "Number".into());
        let number = store.nominal(number_decl.clone());
        hierarchy.insert(DeclarationId::new(ModuleId::universe_root(), "Int".into()), number_decl);
        let producer_decl = DeclarationId::new(ModuleId::universe_root(), "Producer".into());
        let owner = TypeParameterOwner::Declaration(producer_decl.clone());
        let _parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "T", KindId::TYPE).with_variance(Variance::Covariant));
        let producer_kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
        let form = store.nominal_form(producer_decl, producer_kind);
        let mut session = InferenceSession::new();
        let inferred = session.fresh_variable(KindId::TYPE);
        let left = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(form)),
            arguments: super::inference_arguments_from_terms(&[InferenceTerm::Var(inferred)]),
        };
        let right = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(form)),
            arguments: super::inference_arguments_from_terms(&[InferenceTerm::Canonical(number)]),
        };
        session.add_constraint(InferenceRelation::Subtype(left, right), ConstraintOrigin::Explicit, None);
        session.add_constraint(
            InferenceRelation::Equivalent(InferenceTerm::Var(inferred), InferenceTerm::Canonical(int)),
            ConstraintOrigin::Explicit,
            None,
        );
        assert!(session.solve(&mut store, &hierarchy).is_solved());
    }

    #[test]
    fn compound_subtype_matches_canonical_variance_directions() {
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::variance::Variance;
        use telos_modules::identity::ModuleId;

        let mut store = TypeStore::new();
        let mut hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let int_decl = DeclarationId::new(ModuleId::universe_root(), "Int".into());
        let number_decl = DeclarationId::new(ModuleId::universe_root(), "Number".into());
        let int = store.nominal(int_decl.clone());
        let number = store.nominal(number_decl.clone());
        hierarchy.insert(int_decl, number_decl);

        let kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);

        let producer_decl = test_decl("Producer");
        let producer_owner = TypeParameterOwner::Declaration(producer_decl.clone());
        store.intern_type_parameter(TypeParameterData::new(producer_owner, 0, "T", KindId::TYPE).with_variance(Variance::Covariant));
        let producer = store.nominal_form(producer_decl, kind);
        let producer_int = store.apply_type_form(producer, &[int]).unwrap();
        let producer_number = store.apply_type_form(producer, &[number]).unwrap();

        let consumer_decl = test_decl("Consumer");
        let consumer_owner = TypeParameterOwner::Declaration(consumer_decl.clone());
        store.intern_type_parameter(TypeParameterData::new(consumer_owner, 0, "T", KindId::TYPE).with_variance(Variance::Contravariant));
        let consumer = store.nominal_form(consumer_decl, kind);
        let consumer_int = store.apply_type_form(consumer, &[int]).unwrap();
        let consumer_number = store.apply_type_form(consumer, &[number]).unwrap();

        let mut covariant = InferenceSession::new();
        let covariant_var = covariant.fresh_variable(KindId::TYPE);
        covariant.add_constraint(
            InferenceRelation::Subtype(
                InferenceTerm::Applied {
                    origin: Box::new(InferenceTerm::Canonical(producer)),
                    arguments: super::inference_arguments_from_terms(&[InferenceTerm::Var(covariant_var)]),
                },
                InferenceTerm::Applied {
                    origin: Box::new(InferenceTerm::Canonical(producer)),
                    arguments: super::inference_arguments_from_terms(&[InferenceTerm::Canonical(number)]),
                },
            ),
            ConstraintOrigin::Explicit,
            None,
        );
        covariant.add_constraint(
            InferenceRelation::Equivalent(InferenceTerm::Var(covariant_var), InferenceTerm::Canonical(int)),
            ConstraintOrigin::Explicit,
            None,
        );
        assert!(covariant.solve(&mut store, &hierarchy).is_solved());
        assert!(crate::types::relation::is_subtype(&mut store, &hierarchy, producer_int, producer_number));

        let mut contravariant = InferenceSession::new();
        let contravariant_var = contravariant.fresh_variable(KindId::TYPE);
        contravariant.add_constraint(
            InferenceRelation::Subtype(
                InferenceTerm::Applied {
                    origin: Box::new(InferenceTerm::Canonical(consumer)),
                    arguments: super::inference_arguments_from_terms(&[InferenceTerm::Canonical(number)]),
                },
                InferenceTerm::Applied {
                    origin: Box::new(InferenceTerm::Canonical(consumer)),
                    arguments: super::inference_arguments_from_terms(&[InferenceTerm::Var(contravariant_var)]),
                },
            ),
            ConstraintOrigin::Explicit,
            None,
        );
        contravariant.add_constraint(
            InferenceRelation::Equivalent(InferenceTerm::Var(contravariant_var), InferenceTerm::Canonical(int)),
            ConstraintOrigin::Explicit,
            None,
        );
        assert!(contravariant.solve(&mut store, &hierarchy).is_solved());
        assert!(crate::types::relation::is_subtype(&mut store, &hierarchy, consumer_number, consumer_int));
    }

    #[test]
    fn callable_subtype_is_contravariant_in_parameters_and_covariant_in_return() {
        use telos_ast::ast::RestMode;

        let mut store = TypeStore::new();
        let mut hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let int_decl = test_decl("Int");
        let number_decl = test_decl("Number");
        hierarchy.insert(int_decl.clone(), number_decl.clone());
        let int = store.nominal(int_decl);
        let number = store.nominal(number_decl);
        let mut session = InferenceSession::new();
        let parameter = session.fresh_variable(KindId::TYPE);
        let result = session.fresh_variable(KindId::TYPE);
        let sub = InferenceTerm::Callable(InferenceCallable {
            parameters: vec![InferenceCallableParameter {
                label: None,
                term: InferenceTerm::Canonical(number),
                rest: RestMode::None,
                rest_value: None,
            }]
            .into_boxed_slice(),
            return_type: Box::new(InferenceTerm::Canonical(int)),
        });
        let sup = InferenceTerm::Callable(InferenceCallable {
            parameters: vec![InferenceCallableParameter {
                label: None,
                term: InferenceTerm::Var(parameter),
                rest: RestMode::None,
                rest_value: None,
            }]
            .into_boxed_slice(),
            return_type: Box::new(InferenceTerm::Var(result)),
        });
        session.add_constraint(InferenceRelation::Subtype(sub, sup), ConstraintOrigin::Explicit, None);
        session.add_constraint(
            InferenceRelation::Equivalent(InferenceTerm::Var(parameter), InferenceTerm::Canonical(int)),
            ConstraintOrigin::Explicit,
            None,
        );
        session.add_constraint(
            InferenceRelation::Equivalent(InferenceTerm::Var(result), InferenceTerm::Canonical(number)),
            ConstraintOrigin::Explicit,
            None,
        );
        assert!(session.solve(&mut store, &hierarchy).is_solved());
    }

    #[test]
    fn higher_kinded_application_binds_constructor_and_argument() {
        let mut store = TypeStore::new();
        let list_decl = test_decl("List");
        let list_kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
        let list = store.nominal_form(list_decl, list_kind);
        let int = store.nominal(test_decl("Int"));
        let mut session = InferenceSession::new();
        let constructor = session.fresh_variable(list_kind);
        let argument = session.fresh_variable(KindId::TYPE);
        let applied = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Var(constructor)),
            arguments: super::inference_arguments_from_terms(&[InferenceTerm::Var(argument)]),
        };
        let concrete = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(list)),
            arguments: super::inference_arguments_from_terms(&[InferenceTerm::Canonical(int)]),
        };
        session.add_constraint(InferenceRelation::Equivalent(applied, concrete), ConstraintOrigin::Explicit, None);
        assert!(session.solve(&mut store, &crate::types::relation::MapTypeHierarchy::new()).is_solved());
        assert_eq!(session.materialize(&InferenceTerm::Var(constructor), &mut store), Ok(list));
        assert_eq!(session.materialize(&InferenceTerm::Var(argument), &mut store), Ok(int));
    }

    #[test]
    fn invalid_application_is_not_reported_as_underconstraint() {
        let mut store = TypeStore::new();
        let int = store.nominal(test_decl("Int"));
        let error = InferenceSession::new()
            .materialize(
                &InferenceTerm::Applied {
                    origin: Box::new(InferenceTerm::Canonical(int)),
                    arguments: super::inference_arguments_from_terms(&[InferenceTerm::Canonical(int)]),
                },
                &mut store,
            )
            .expect_err("proper type cannot be applied");
        assert!(matches!(error, super::InferenceMaterializationFailure::TypeApplication(_)));
    }

    #[test]
    fn static_data_constructor_unification_solves_const_int_payload() {
        let mut store = TypeStore::new();
        let shape_decl = test_decl("Shape");
        let shape_domain = store.nominal_static_domain(shape_decl.clone());
        let width = store.const_int(3);
        let constructor = store.intern_static_constructor(shape_domain, shape_decl, "Vector", vec![store.kind_of(width)].into_boxed_slice());
        let mut session = InferenceSession::new();
        let width_var = session.fresh_variable(store.kind_of(width));
        let symbolic = InferenceTerm::StaticData {
            domain: shape_domain,
            constructor,
            arguments: super::inference_arguments_from_terms(&[InferenceTerm::Var(width_var)]),
        };
        let concrete = InferenceTerm::StaticData {
            domain: shape_domain,
            constructor,
            arguments: super::inference_arguments_from_terms(&[InferenceTerm::Canonical(width)]),
        };

        session.add_constraint(InferenceRelation::Equivalent(symbolic, concrete), ConstraintOrigin::Explicit, None);
        assert!(session.solve(&mut store, &crate::types::relation::MapTypeHierarchy::new()).is_solved());
        assert_eq!(session.materialize(&InferenceTerm::Var(width_var), &mut store), Ok(width));
    }

    #[test]
    fn static_data_constructor_unification_refutes_domain_and_constructor_mismatch() {
        let mut store = TypeStore::new();
        let shape_decl = test_decl("Shape");
        let other_decl = test_decl("OtherShape");
        let shape_domain = store.nominal_static_domain(shape_decl.clone());
        let other_domain = store.nominal_static_domain(other_decl.clone());
        let vector = store.intern_static_constructor(shape_domain, shape_decl, "Vector", Box::new([]));
        let scalar = store.intern_static_constructor(shape_domain, test_decl("Shape"), "Scalar", Box::new([]));
        let other_vector = store.intern_static_constructor(other_domain, other_decl, "Vector", Box::new([]));
        let mut session = InferenceSession::new();

        let vector_term = InferenceTerm::StaticData {
            domain: shape_domain,
            constructor: vector,
            arguments: Box::new([]),
        };
        let scalar_term = InferenceTerm::StaticData {
            domain: shape_domain,
            constructor: scalar,
            arguments: Box::new([]),
        };
        let other_term = InferenceTerm::StaticData {
            domain: other_domain,
            constructor: other_vector,
            arguments: Box::new([]),
        };

        assert!(matches!(
            session.unify_terms(&vector_term, &scalar_term, &mut store),
            Err(InferenceFailureReason::StructuralMismatch { .. })
        ));
        assert!(matches!(
            session.unify_terms(&vector_term, &other_term, &mut store),
            Err(InferenceFailureReason::StructuralMismatch { .. })
        ));
    }

    #[test]
    fn repeated_deferred_unification_is_idempotent() {
        let mut store = TypeStore::new();
        let form = store.nominal_form(test_decl("Applied"), KindId::TYPE);
        let mut session = InferenceSession::new();
        let outer = session.fresh_variable(KindId::TYPE);
        let nested = session.fresh_variable(KindId::TYPE);
        let term = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(form)),
            arguments: super::inference_arguments_from_terms(&[InferenceTerm::Var(nested)]),
        };

        assert_eq!(
            session.unify_terms(&InferenceTerm::Var(outer), &term, &mut store),
            Ok(super::SolveEffect::Changed)
        );
        assert_eq!(
            session.unify_terms(&InferenceTerm::Var(outer), &term, &mut store),
            Ok(super::SolveEffect::Unchanged)
        );
    }

    #[test]
    fn rigid_parameter_unification_against_structural_term_terminates() {
        use super::InferenceRecordTail;
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};

        let mut store = TypeStore::new();
        let owner = TypeParameterOwner::Declaration(test_decl("Caller"));
        let parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "P", KindId::TYPE));
        let rigid = store.parameter_form(parameter);
        let record = InferenceTerm::Record(InferenceRecord {
            fields: Box::new([]),
            tail: InferenceRecordTail::Closed,
        });

        let mut session = InferenceSession::new();
        let result = session.unify_terms(&InferenceTerm::Canonical(rigid), &record, &mut store);
        assert!(matches!(result, Err(InferenceFailureReason::StructuralMismatch { .. })));
    }

    #[test]
    fn rigid_terms_are_identity_equal_but_never_assignment_targets() {
        let mut store = TypeStore::new();
        let int = store.nominal(test_decl("Int"));
        let same = InferenceTerm::Rigid(RigidTypeVariableId::from_index(0));
        let other = InferenceTerm::Rigid(RigidTypeVariableId::from_index(1));
        let mut session = InferenceSession::new();

        assert_eq!(session.unify_terms(&same, &same, &mut store), Ok(super::SolveEffect::Unchanged));
        assert!(matches!(
            session.unify_terms(&same, &other, &mut store),
            Err(InferenceFailureReason::StructuralMismatch { .. })
        ));
        assert!(matches!(
            session.unify_terms(&same, &InferenceTerm::Canonical(int), &mut store),
            Err(InferenceFailureReason::StructuralMismatch { .. })
        ));
        assert!(session.slots.iter().all(|slot| slot.substitution.is_none()));
    }

    #[test]
    fn flexible_terms_can_defer_rigid_equality_without_solving_the_rigid() {
        let mut store = TypeStore::new();
        let mut session = InferenceSession::new();
        let variable = session.fresh_variable(KindId::TYPE);
        let rigid = InferenceTerm::Rigid(RigidTypeVariableId::from_index(0));

        assert_eq!(
            session.unify_terms(&InferenceTerm::Var(variable), &rigid, &mut store),
            Ok(super::SolveEffect::Changed)
        );
        assert!(session.slots.iter().all(|slot| slot.substitution.is_none()));
        assert_eq!(session.slot(variable).and_then(|slot| slot.deferred_term.as_ref()), Some(&rigid));
    }

    #[test]
    fn expected_term_rewrites_solved_nested_variables() {
        let mut store = TypeStore::new();
        let int = store.nominal(test_decl("Int"));
        let mut session = InferenceSession::new();
        let parameter = session.fresh_variable(KindId::TYPE);
        let result = session.fresh_variable(KindId::TYPE);
        let callable = InferenceTerm::Callable(InferenceCallable {
            parameters: Box::new([InferenceCallableParameter {
                label: None,
                term: InferenceTerm::Var(parameter),
                rest: telos_ast::ast::RestMode::None,
                rest_value: None,
            }]),
            return_type: Box::new(InferenceTerm::Var(result)),
        });

        session.bind(parameter, int, &store).expect("parameter binding should be valid");

        assert_eq!(
            session.term_for_expected(&callable),
            InferenceTerm::Callable(InferenceCallable {
                parameters: Box::new([InferenceCallableParameter {
                    label: None,
                    term: InferenceTerm::Canonical(int),
                    rest: telos_ast::ast::RestMode::None,
                    rest_value: None,
                }]),
                return_type: Box::new(InferenceTerm::Var(result)),
            })
        );
    }

    fn assert_quiescence_against_reference(session: &InferenceSession, store: &mut TypeStore, hierarchy: &dyn crate::types::relation::TypeHierarchy) {
        let mut check = session.clone();
        let token = crate::types::outcome::CancellationToken::new();
        let control = CheckerControl::new(crate::types::outcome::QueryBudget::default(), &token);
        let effect = check
            .propagate_subtype_edges_reference(store, hierarchy, &control)
            .expect("quiescence reference scan must not fail after clean solve");
        assert_eq!(effect, super::SolveEffect::Unchanged, "reference scan found missed edge work");
    }

    #[test]
    fn edge_worklist_quiescence_oracle_and_differential_parity() {
        use crate::types::fits::NoHierarchy;
        use crate::types::outcome::{CancellationToken, QueryBudget};
        let mut store = TypeStore::new();
        let hierarchy = NoHierarchy;
        let int = store.intern_with_kind(
            crate::types::store::TypeData::Nominal {
                declaration: crate::identity::DeclarationId::new(crate::identity::ModuleId::universe_root(), "Int".into()),
            },
            KindId::TYPE,
        );
        let token = CancellationToken::new();
        let control = CheckerControl::new(QueryBudget::default(), &token);

        // Diamond + cycle + duplicate + alias merge after edge creation.
        let mut session = InferenceSession::default();
        let frame = session.root_frame();
        let a = session.fresh_variable_in_frame(frame, KindId::TYPE);
        let b = session.fresh_variable_in_frame(frame, KindId::TYPE);
        let c = session.fresh_variable_in_frame(frame, KindId::TYPE);
        let d = session.fresh_variable_in_frame(frame, KindId::TYPE);
        let e = session.fresh_variable_in_frame(frame, KindId::TYPE);

        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(a), InferenceTerm::Var(b)),
            ConstraintOrigin::Explicit,
            None,
        );
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(a), InferenceTerm::Var(c)),
            ConstraintOrigin::Explicit,
            None,
        );
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(b), InferenceTerm::Var(d)),
            ConstraintOrigin::Explicit,
            None,
        );
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(c), InferenceTerm::Var(d)),
            ConstraintOrigin::Explicit,
            None,
        );
        // Duplicate + cycle
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(a), InferenceTerm::Var(b)),
            ConstraintOrigin::Explicit,
            None,
        );
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(d), InferenceTerm::Var(a)),
            ConstraintOrigin::Explicit,
            None,
        );
        // Self-edge
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(e), InferenceTerm::Var(e)),
            ConstraintOrigin::Explicit,
            None,
        );

        let outcome = session.propagate_with_control(&mut store, &hierarchy, &control);
        assert!(outcome.is_ok(), "initial propagate succeeds: {outcome:?}");
        assert_quiescence_against_reference(&session, &mut store, &hierarchy);

        // Now merge b and e, and add a lower bound to a.
        session.add_constraint(
            InferenceRelation::Equivalent(InferenceTerm::Var(b), InferenceTerm::Var(e)),
            ConstraintOrigin::Explicit,
            None,
        );
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Canonical(int), InferenceTerm::Var(a)),
            ConstraintOrigin::Explicit,
            None,
        );
        let outcome = session.solve_with_control(&mut store, &hierarchy, &control);
        assert!(matches!(outcome, InferenceOutcome::Solved(_)), "post-merge solve succeeds: {outcome:?}");
        assert_quiescence_against_reference(&session, &mut store, &hierarchy);

        for v in [a, b, c, d, e] {
            let rep = session.find_var(v);
            assert!(
                session.slot(rep).is_some_and(|s| s.lower_bounds.contains(&int) || s.substitution == Some(int)),
                "transitive lower bound must reach all cycle/diamond members"
            );
        }
    }

    #[test]
    fn edge_worklist_disconnected_components_do_not_revisit_unrelated_edges() {
        use crate::types::fits::NoHierarchy;
        use crate::types::outcome::{CancellationToken, QueryBudget};
        fn run_with_components(n: usize) -> u64 {
            let mut store = TypeStore::new();
            let hierarchy = NoHierarchy;
            let int = store.intern_with_kind(
                crate::types::store::TypeData::Nominal {
                    declaration: crate::identity::DeclarationId::new(crate::identity::ModuleId::universe_root(), "Int".into()),
                },
                KindId::TYPE,
            );
            let token = CancellationToken::new();
            let control = CheckerControl::new(QueryBudget::default(), &token);
            let mut session = InferenceSession::default();
            let frame = session.root_frame();
            let mut heads = Vec::with_capacity(n);
            for _ in 0..n {
                let v0 = session.fresh_variable_in_frame(frame, KindId::TYPE);
                let v1 = session.fresh_variable_in_frame(frame, KindId::TYPE);
                let v2 = session.fresh_variable_in_frame(frame, KindId::TYPE);
                session.add_constraint(
                    InferenceRelation::Subtype(InferenceTerm::Var(v0), InferenceTerm::Var(v1)),
                    ConstraintOrigin::Explicit,
                    None,
                );
                session.add_constraint(
                    InferenceRelation::Subtype(InferenceTerm::Var(v1), InferenceTerm::Var(v2)),
                    ConstraintOrigin::Explicit,
                    None,
                );
                heads.push((v0, v2));
            }
            let init_outcome = session.propagate_with_control(&mut store, &hierarchy, &control);
            assert!(init_outcome.is_ok());

            #[cfg(feature = "perf-observability")]
            let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
                "edge_worklist_test",
                telos_observability::ObservabilityLevel::Summary,
            ));
            #[cfg(feature = "perf-observability")]
            let _guard = recorder.context().install_current_thread();

            session.add_constraint(
                InferenceRelation::Subtype(InferenceTerm::Canonical(int), InferenceTerm::Var(heads[0].0)),
                ConstraintOrigin::Explicit,
                None,
            );
            let delta_outcome = session.propagate_with_control(&mut store, &hierarchy, &control);
            assert!(delta_outcome.is_ok());
            assert_quiescence_against_reference(&session, &mut store, &hierarchy);
            let rep2 = session.find_var(heads[0].1);
            assert!(session.slot(rep2).is_some_and(|s| s.lower_bounds.contains(&int) || s.substitution == Some(int)));

            #[cfg(feature = "perf-observability")]
            {
                return recorder
                    .report()
                    .counters
                    .get(&telos_observability::PerfCounter::InferenceEdgeEvaluations)
                    .copied()
                    .unwrap_or(0);
            }
            #[cfg(not(feature = "perf-observability"))]
            0
        }

        let evals_1 = run_with_components(1);
        let evals_64 = run_with_components(64);
        assert_eq!(evals_1, evals_64, "unrelated components must not be revisited (1 vs 64)");
        #[cfg(feature = "perf-observability")]
        assert!(evals_64 <= 4, "expected O(1) edge evaluations for 2-edge component, got {evals_64}");
    }

    #[test]
    fn edge_worklist_cancellation_and_budget_parity() {
        use crate::types::fits::NoHierarchy;
        use crate::types::outcome::{CancellationToken, QueryBudget};
        let mut store = TypeStore::new();
        let hierarchy = NoHierarchy;
        let mut session = InferenceSession::default();
        let frame = session.root_frame();
        let a = session.fresh_variable_in_frame(frame, KindId::TYPE);
        let b = session.fresh_variable_in_frame(frame, KindId::TYPE);
        session.add_constraint(
            InferenceRelation::Subtype(InferenceTerm::Var(a), InferenceTerm::Var(b)),
            ConstraintOrigin::Explicit,
            None,
        );

        let token = CancellationToken::new();
        token.cancel();
        let cancel_control = CheckerControl::new(QueryBudget::default(), &token);
        let outcome = session.solve_with_control(&mut store, &hierarchy, &cancel_control);
        assert!(matches!(outcome, InferenceOutcome::Cancelled));

        let tiny_budget = QueryBudget {
            max_steps: 1,
            ..QueryBudget::default()
        };
        let ok_token = CancellationToken::new();
        let budget_control = CheckerControl::new(tiny_budget, &ok_token);
        let outcome = session.solve_with_control(&mut store, &hierarchy, &budget_control);
        assert!(matches!(outcome, InferenceOutcome::BudgetExceeded(_)));
    }
}

#[cfg(test)]
mod coordinated_row_completion_tests {
    use super::{InferenceCoordinator, InferenceRecord, InferenceRecordField, InferenceRecordTail, InferenceStaticArgument, InferenceTerm};
    use crate::checker::context::CheckerControl;
    use crate::field_key::FieldKey;
    use crate::identity::DeclarationId;
    use crate::types::id::{KindId, TypeId};
    use crate::types::outcome::{CancellationToken, QueryBudget};
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::row::RecordRowField;
    use crate::types::row_solver::{RecordRowShapeSolveResult, RecordRowSolveResult, RecordRowTerm, RecordRowTermTail};
    use crate::types::store::TypeStore;
    use telos_modules::identity::ModuleId;

    fn nominal(store: &mut TypeStore, name: &str) -> TypeId {
        store.nominal(DeclarationId::new(ModuleId::universe_root(), name.into()))
    }

    #[test]
    fn candidate_fork_detaches_inherited_type_and_row_constraints() {
        let mut live = InferenceCoordinator::new();
        let frame = live.root_frame();
        let variable = live.fresh_variable_in_frame(frame, KindId::TYPE);
        let row_variable = live.fresh_record_row_variable_in_frame(frame);
        let mut store = TypeStore::new();
        let int = nominal(&mut store, "Int");
        let string = nominal(&mut store, "String");
        let mut rejected = live.fork();
        rejected.bind(variable, string, &store).unwrap();
        solve_shape_equations(
            &mut rejected,
            &[(
                RecordRowTerm::new(Vec::new(), RecordRowTermTail::Var(row_variable)).unwrap(),
                row(vec![("payload", string)], RecordRowTermTail::Closed),
            )],
        );
        assert_eq!(rejected.term_for_expected(&InferenceTerm::Var(variable)), InferenceTerm::Canonical(string));
        assert_eq!(live.term_for_expected(&InferenceTerm::Var(variable)), InferenceTerm::Var(variable));
        assert!(!std::rc::Rc::ptr_eq(&live.rows, &rejected.rows));
        assert!(std::rc::Rc::ptr_eq(&rejected.types.row_solver.upgrade().unwrap(), &rejected.rows));
        live.bind(variable, int, &store).unwrap();
        solve_shape_equations(
            &mut live,
            &[(
                RecordRowTerm::new(Vec::new(), RecordRowTermTail::Var(row_variable)).unwrap(),
                row(vec![("payload", int)], RecordRowTermTail::Closed),
            )],
        );
        assert_eq!(live.term_for_expected(&InferenceTerm::Var(variable)), InferenceTerm::Canonical(int));
        assert_ne!(solved_row_for(&live, frame, row_variable), solved_row_for(&rejected, frame, row_variable));
    }

    fn symbol(name: &str) -> FieldKey {
        FieldKey::symbol(name)
    }

    fn row(fields: Vec<(&str, TypeId)>, tail: RecordRowTermTail<InferenceTerm>) -> RecordRowTerm<InferenceTerm> {
        RecordRowTerm::new(
            fields
                .into_iter()
                .map(|(name, ty)| RecordRowField::required(symbol(name), InferenceTerm::Canonical(ty)))
                .collect(),
            tail,
        )
        .expect("test row fields are unique")
    }

    fn solve_shape_equations(coordinator: &mut InferenceCoordinator, equations: &[(RecordRowTerm<InferenceTerm>, RecordRowTerm<InferenceTerm>)]) {
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        assert!(matches!(
            coordinator.rows.borrow_mut().solve_shapes_for_roots(equations, &[], &mut budget, &cancellation),
            RecordRowShapeSolveResult::Solved { .. }
        ));
    }

    fn propagate(coordinator: &mut InferenceCoordinator, store: &mut TypeStore) -> Result<bool, Box<super::InferenceOutcome>> {
        coordinator.propagate_with_control(store, &MapTypeHierarchy::new(), &CheckerControl::default())
    }

    fn solved_row_for(
        coordinator: &InferenceCoordinator,
        frame: super::InferenceFrameId,
        variable: crate::types::row_solver::RecordRowVarId,
    ) -> crate::types::row_solver::RecordRowSolution<InferenceTerm> {
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let RecordRowSolveResult::Solved(solution) = coordinator.row_solution_for_roots(frame, &[variable], &mut budget, &cancellation) else {
            panic!("expected completed row");
        };
        solution
    }

    #[test]
    fn direct_local_row_root_without_evidence_is_underconstrained() {
        let mut coordinator = InferenceCoordinator::new();
        let frame = coordinator.root_frame();
        let root = coordinator.fresh_record_row_variable_in_frame(frame);
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();

        let result = coordinator.row_solution_for_roots(frame, &[root], &mut budget, &cancellation);
        assert!(matches!(result, RecordRowSolveResult::Underconstrained(value) if value.variables.as_ref() == [root]));
    }

    #[test]
    fn transitive_solver_internal_row_tail_is_underconstrained() {
        let mut coordinator = InferenceCoordinator::new();
        let frame = coordinator.root_frame();
        let root = coordinator.fresh_record_row_variable_in_frame(frame);
        let residual = coordinator.rows.borrow_mut().fresh_var();
        let mut store = TypeStore::new();
        let int = nominal(&mut store, "Int");
        solve_shape_equations(
            &mut coordinator,
            &[(
                RecordRowTerm::new(Vec::new(), RecordRowTermTail::Var(root)).unwrap(),
                row(vec![("a", int)], RecordRowTermTail::Var(residual)),
            )],
        );
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();

        let result = coordinator.row_solution_for_roots(frame, &[root], &mut budget, &cancellation);
        assert!(matches!(result, RecordRowSolveResult::Underconstrained(value) if value.variables.as_ref() == [root]));
    }

    #[test]
    fn child_row_retains_unresolved_ancestor_dependency_until_parent_solves() {
        let mut coordinator = InferenceCoordinator::new();
        let parent = coordinator.root_frame();
        let ancestor = coordinator.fresh_record_row_variable_in_frame(parent);
        let child = coordinator.begin_frame(Some(parent));
        let local = coordinator.fresh_record_row_variable_in_frame(child);
        let mut store = TypeStore::new();
        let bool_ty = nominal(&mut store, "Bool");
        solve_shape_equations(
            &mut coordinator,
            &[(
                RecordRowTerm::new(Vec::new(), RecordRowTermTail::Var(local)).unwrap(),
                row(vec![("mapped", bool_ty)], RecordRowTermTail::Var(ancestor)),
            )],
        );

        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let child_solution = coordinator.row_solution_for_roots(child, &[local], &mut budget, &cancellation);
        let RecordRowSolveResult::Solved(child_solution) = child_solution else {
            panic!("ancestor dependency must remain symbolic")
        };
        let child_term = InferenceTerm::Record(InferenceRecord {
            fields: Box::new([]),
            tail: super::InferenceRecordTail::Var(local),
        });
        assert!(coordinator.term_has_unresolved_ancestor_row(&child_term, &child_solution, child));

        let string_ty = nominal(&mut store, "String");
        solve_shape_equations(
            &mut coordinator,
            &[(
                RecordRowTerm::new(Vec::new(), RecordRowTermTail::Var(ancestor)).unwrap(),
                row(vec![("cached", bool_ty), ("name", string_ty)], RecordRowTermTail::Closed),
            )],
        );
        let mut budget = QueryBudget::default();
        let resolved = coordinator.row_solution_for_roots(child, &[local], &mut budget, &cancellation);
        let RecordRowSolveResult::Solved(resolved) = resolved else {
            panic!("parent evidence closes child row")
        };
        assert!(!coordinator.term_has_unresolved_ancestor_row(&child_term, &resolved, child));
        let term = resolved.term_for(local).expect("child root has a normalized solution");
        assert_eq!(term.tail, RecordRowTermTail::Closed);
        assert_eq!(
            term.fields
                .iter()
                .map(|field| field.key.as_symbol().expect("symbol fixture key"))
                .collect::<Vec<_>>(),
            ["cached", "mapped", "name"]
        );
    }

    #[test]
    fn row_occurs_check_finds_ordinary_type_that_already_contains_the_row() {
        let mut coordinator = InferenceCoordinator::new();
        let frame = coordinator.root_frame();
        let row_var = coordinator.fresh_record_row_variable_in_frame(frame);
        let type_var = coordinator.fresh_variable_in_frame(frame, KindId::TYPE);
        let mut store = TypeStore::new();
        let recursive_type = InferenceTerm::Record(InferenceRecord {
            fields: Box::new([]),
            tail: InferenceRecordTail::Var(row_var),
        });
        coordinator
            .unify_terms(&InferenceTerm::Var(type_var), &recursive_type, &mut store)
            .expect("ordinary term first retains the row reference");

        let row_state = coordinator.rows.borrow().clone();
        let slots = &coordinator.types.slots;
        let equation = (
            RecordRowTerm::new(Vec::new(), RecordRowTermTail::Var(row_var)).unwrap(),
            RecordRowTerm {
                fields: vec![RecordRowField::required(symbol("x"), InferenceTerm::Var(type_var))].into_boxed_slice(),
                tail: RecordRowTermTail::Closed,
            },
        );
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let outcome =
            coordinator
                .rows
                .borrow_mut()
                .solve_shapes_for_roots_with_payload_occurs(&[equation], &[], &mut budget, &cancellation, |target, payload| {
                    super::inference_term_contains_row_variable(payload, target, &row_state, slots, &mut std::collections::HashSet::new())
                });
        assert!(
            matches!(outcome, RecordRowShapeSolveResult::Rejected(crate::types::row_solver::RecordRowFailure::OccursCheckFailed { var, .. }) if var == row_var)
        );
    }

    #[test]
    fn ordinary_occurs_check_finds_row_payload_type_in_later_heterogeneous_application() {
        let mut coordinator = InferenceCoordinator::new();
        let frame = coordinator.root_frame();
        let row_var = coordinator.fresh_record_row_variable_in_frame(frame);
        let type_var = coordinator.fresh_variable_in_frame(frame, KindId::TYPE);
        let mut store = TypeStore::new();
        let payload = InferenceTerm::Var(type_var);
        let equation = (
            RecordRowTerm::new(Vec::new(), RecordRowTermTail::Var(row_var)).unwrap(),
            RecordRowTerm {
                fields: vec![RecordRowField::required(symbol("x"), payload)].into_boxed_slice(),
                tail: RecordRowTermTail::Closed,
            },
        );
        solve_shape_equations(&mut coordinator, &[equation]);

        let declaration = DeclarationId::new(ModuleId::universe_root(), "RowCarrier".into());
        let owner = TypeParameterOwner::Declaration(declaration.clone());
        let _row_parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "R", KindId::RECORD_ROW));
        let constructor_kind = store.arrow_kind(vec![KindId::RECORD_ROW].into_boxed_slice(), KindId::TYPE);
        let constructor = store.nominal_form(declaration, constructor_kind);
        let application = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(constructor)),
            arguments: Box::new([InferenceStaticArgument::RecordRow(InferenceRecord {
                fields: Box::new([]),
                tail: InferenceRecordTail::Var(row_var),
            })]),
        };

        assert!(matches!(
            coordinator.unify_terms(&InferenceTerm::Var(type_var), &application, &mut store),
            Err(super::InferenceFailureReason::OccursCheck { var }) if var == type_var
        ));
    }

    #[test]
    fn heterogeneous_applied_routes_term_row_and_static_data_children() {
        let mut coordinator = InferenceCoordinator::new();
        let frame = coordinator.root_frame();
        let type_var = coordinator.fresh_variable_in_frame(frame, KindId::TYPE);
        let field_var = coordinator.fresh_variable_in_frame(frame, KindId::TYPE);
        let row_var = coordinator.fresh_record_row_variable_in_frame(frame);
        let mut store = TypeStore::new();
        let int = nominal(&mut store, "Int");
        let string = nominal(&mut store, "String");
        let shape_decl = DeclarationId::new(ModuleId::universe_root(), "Shape".into());
        let shape = store.nominal_static_domain(shape_decl.clone());
        let width = store.const_int(3);
        let width_kind = store.kind_of(width);
        let vector = store.intern_static_constructor(shape, shape_decl, "Vector", vec![width_kind].into_boxed_slice());
        let width_var = coordinator.fresh_variable_in_frame(frame, width_kind);
        let applied_decl = DeclarationId::new(ModuleId::universe_root(), "AppliedCarrier".into());
        let shape_kind = store.static_domain_kind(shape);
        let applied_kind = store.arrow_kind(vec![KindId::TYPE, KindId::RECORD_ROW, shape_kind].into_boxed_slice(), KindId::TYPE);
        let applied_form = store.nominal_form(applied_decl, applied_kind);
        let symbolic_static = InferenceTerm::StaticData {
            domain: shape,
            constructor: vector,
            arguments: vec![InferenceStaticArgument::Term(InferenceTerm::Var(width_var))].into_boxed_slice(),
        };
        let concrete_static = InferenceTerm::StaticData {
            domain: shape,
            constructor: vector,
            arguments: vec![InferenceStaticArgument::Term(InferenceTerm::Canonical(width))].into_boxed_slice(),
        };
        let left = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(applied_form)),
            arguments: vec![
                InferenceStaticArgument::Term(InferenceTerm::Var(type_var)),
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: vec![InferenceRecordField {
                        key: symbol("x"),
                        term: InferenceTerm::Var(field_var),
                    }]
                    .into_boxed_slice(),
                    tail: InferenceRecordTail::Var(row_var),
                }),
                InferenceStaticArgument::Term(symbolic_static),
            ]
            .into_boxed_slice(),
        };
        let right = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(applied_form)),
            arguments: vec![
                InferenceStaticArgument::Term(InferenceTerm::Canonical(int)),
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: vec![
                        InferenceRecordField {
                            key: symbol("x"),
                            term: InferenceTerm::Canonical(int),
                        },
                        InferenceRecordField {
                            key: symbol("y"),
                            term: InferenceTerm::Canonical(string),
                        },
                    ]
                    .into_boxed_slice(),
                    tail: InferenceRecordTail::Closed,
                }),
                InferenceStaticArgument::Term(concrete_static),
            ]
            .into_boxed_slice(),
        };

        coordinator
            .unify_terms(&left, &right, &mut store)
            .expect("heterogeneous applied terms have matching categories");
        assert!(propagate(&mut coordinator, &mut store).expect("coordinated solving"));
        assert!(coordinator.finish_root().is_solved());
        assert_eq!(coordinator.materialize(&InferenceTerm::Var(type_var), &mut store), Ok(int));
        assert_eq!(coordinator.materialize(&InferenceTerm::Var(field_var), &mut store), Ok(int));
        assert_eq!(coordinator.materialize(&InferenceTerm::Var(width_var), &mut store), Ok(width));
        let solution = solved_row_for(&coordinator, frame, row_var);
        let remainder = solution.term_for(row_var).expect("row root solution");
        assert_eq!(remainder.tail, RecordRowTermTail::Closed);
        assert_eq!(
            remainder.fields.as_ref(),
            &[RecordRowField::required(symbol("y"), InferenceTerm::Canonical(string))]
        );
    }

    #[test]
    fn heterogeneous_static_data_routes_row_and_term_children() {
        let mut coordinator = InferenceCoordinator::new();
        let frame = coordinator.root_frame();
        let type_var = coordinator.fresh_variable_in_frame(frame, KindId::TYPE);
        let field_var = coordinator.fresh_variable_in_frame(frame, KindId::TYPE);
        let row_var = coordinator.fresh_record_row_variable_in_frame(frame);
        let mut store = TypeStore::new();
        let int = nominal(&mut store, "Int");
        let string = nominal(&mut store, "String");
        let declaration = DeclarationId::new(ModuleId::universe_root(), "RecordShape".into());
        let domain = store.nominal_static_domain(declaration.clone());
        let constructor = store.intern_static_constructor(domain, declaration, "Tagged", vec![KindId::RECORD_ROW, KindId::TYPE].into_boxed_slice());
        let left = InferenceTerm::StaticData {
            domain,
            constructor,
            arguments: vec![
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: vec![InferenceRecordField {
                        key: symbol("x"),
                        term: InferenceTerm::Var(field_var),
                    }]
                    .into_boxed_slice(),
                    tail: InferenceRecordTail::Var(row_var),
                }),
                InferenceStaticArgument::Term(InferenceTerm::Var(type_var)),
            ]
            .into_boxed_slice(),
        };
        let right = InferenceTerm::StaticData {
            domain,
            constructor,
            arguments: vec![
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: vec![
                        InferenceRecordField {
                            key: symbol("x"),
                            term: InferenceTerm::Canonical(int),
                        },
                        InferenceRecordField {
                            key: symbol("y"),
                            term: InferenceTerm::Canonical(string),
                        },
                    ]
                    .into_boxed_slice(),
                    tail: InferenceRecordTail::Closed,
                }),
                InferenceStaticArgument::Term(InferenceTerm::Canonical(int)),
            ]
            .into_boxed_slice(),
        };

        coordinator
            .unify_terms(&left, &right, &mut store)
            .expect("static constructor children have matching categories");
        propagate(&mut coordinator, &mut store).expect("coordinated solving");
        assert!(coordinator.finish_root().is_solved());
        assert_eq!(coordinator.materialize(&InferenceTerm::Var(type_var), &mut store), Ok(int));
        assert_eq!(coordinator.materialize(&InferenceTerm::Var(field_var), &mut store), Ok(int));
        let solution = solved_row_for(&coordinator, frame, row_var);
        let remainder = solution.term_for(row_var).expect("row root solution");
        assert_eq!(remainder.tail, RecordRowTermTail::Closed);
        assert_eq!(
            remainder.fields.as_ref(),
            &[RecordRowField::required(symbol("y"), InferenceTerm::Canonical(string))]
        );
    }

    #[test]
    fn row_extension_payload_materializes_after_ordinary_variable_solves() {
        let mut coordinator = InferenceCoordinator::new();
        let frame = coordinator.root_frame();
        let payload = coordinator.fresh_variable_in_frame(frame, KindId::TYPE);
        let row_var = coordinator.fresh_record_row_variable_in_frame(frame);
        let mut store = TypeStore::new();
        let string = nominal(&mut store, "String");
        let applied_kind = store.arrow_kind(vec![KindId::TYPE, KindId::RECORD_ROW].into_boxed_slice(), KindId::TYPE);
        let applied_form = store.nominal_form(DeclarationId::new(ModuleId::universe_root(), "RowPayloadCarrier".into()), applied_kind);
        let left = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(applied_form)),
            arguments: vec![
                InferenceStaticArgument::Term(InferenceTerm::Var(payload)),
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: Box::new([]),
                    tail: InferenceRecordTail::Var(row_var),
                }),
            ]
            .into_boxed_slice(),
        };
        let right = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(applied_form)),
            arguments: vec![
                InferenceStaticArgument::Term(InferenceTerm::Canonical(string)),
                InferenceStaticArgument::RecordRow(InferenceRecord {
                    fields: vec![InferenceRecordField {
                        key: symbol("extra"),
                        term: InferenceTerm::Var(payload),
                    }]
                    .into_boxed_slice(),
                    tail: InferenceRecordTail::Closed,
                }),
            ]
            .into_boxed_slice(),
        };

        coordinator
            .unify_terms(&left, &right, &mut store)
            .expect("row extension and ordinary payload are compatible");
        propagate(&mut coordinator, &mut store).expect("coordinated solving");
        assert!(coordinator.finish_root().is_solved());
        let materialized = coordinator
            .materialize(
                &InferenceTerm::Record(InferenceRecord {
                    fields: Box::new([]),
                    tail: InferenceRecordTail::Var(row_var),
                }),
                &mut store,
            )
            .expect("solved residual row materializes");
        let crate::types::store::TypeData::Record(row) = store.get(materialized) else {
            panic!("expected materialized residual record");
        };
        assert_eq!(
            store.record_row(*row).fields.as_ref(),
            &[crate::types::row::RecordRowField::required(symbol("extra"), string)]
        );
    }

    #[test]
    fn conflicting_same_label_payloads_are_semantic_inference_conflicts() {
        let mut coordinator = InferenceCoordinator::new();
        coordinator.root_frame();
        let mut store = TypeStore::new();
        let int = nominal(&mut store, "Int");
        let string = nominal(&mut store, "String");
        let conflict_kind = store.arrow_kind(vec![KindId::RECORD_ROW].into_boxed_slice(), KindId::TYPE);
        let form = store.nominal_form(DeclarationId::new(ModuleId::universe_root(), "ConflictCarrier".into()), conflict_kind);
        let left = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(form)),
            arguments: Box::new([InferenceStaticArgument::RecordRow(InferenceRecord {
                fields: vec![InferenceRecordField {
                    key: symbol("x"),
                    term: InferenceTerm::Canonical(int),
                }]
                .into_boxed_slice(),
                tail: InferenceRecordTail::Closed,
            })]),
        };
        let right = InferenceTerm::Applied {
            origin: Box::new(InferenceTerm::Canonical(form)),
            arguments: Box::new([InferenceStaticArgument::RecordRow(InferenceRecord {
                fields: vec![InferenceRecordField {
                    key: symbol("x"),
                    term: InferenceTerm::Canonical(string),
                }]
                .into_boxed_slice(),
                tail: InferenceRecordTail::Closed,
            })]),
        };

        coordinator
            .unify_terms(&left, &right, &mut store)
            .expect("row payload equality is deferred to ordinary inference");
        let outcome = propagate(&mut coordinator, &mut store).expect_err("incompatible payloads reject semantically");
        assert!(matches!(*outcome, super::InferenceOutcome::Conflicting(_)));
    }
}
