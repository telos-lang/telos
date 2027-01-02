//! Formal match and recursive pattern semantic product models (Part 05.1).

use crate::checker::analysis_map::AnalysisMap;
use crate::checker::type_test::{CheckedMembershipTarget, TypeTestClassification};
use crate::field_key::FieldKey;
use crate::identity::{BindingId, DeclarationId, ExpressionId, VariantFamilyId, VariantFieldId, VariantId};
use crate::scalar::StaticInt;
use crate::types::TypeConstraint;
use crate::types::evidence::TypeKnowledge;
use crate::types::id::{RigidScopeId, RigidTypeVariableId, TypeId, TypeParameterId};
use crate::types::outcome::BlockReason;
use crate::types::rigid::{LocalConstraint, LocalType};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorPattern};

/// Index of match expression analysis products within a callable body.
pub type MatchResolutionIndex<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> = AnalysisMap<ExpressionId, MatchResolution<R, S, K>>;

/// Index of compiler-owned `matches` / `not matches` analysis products within a callable body.
pub type MatchTestResolutionIndex<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> = AnalysisMap<ExpressionId, MatchTestResolution<R, S, K>>;

/// Kind of executable pattern site outside `match`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PatternSiteKind {
    IfLet,
    WhileLet,
    ForLane,
    Declaration,
}

/// Disambiguated key for a pattern execution site within a callable body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PatternSiteKey {
    pub kind: PatternSiteKind,
    pub range: SourceRange,
}

impl PatternSiteKey {
    pub fn new(kind: PatternSiteKind, range: SourceRange) -> Self {
        Self { kind, range }
    }
}

/// Semantic analysis product for an executable pattern site outside `match`
/// (`if let`, `while let`, `for` lane, `let`/`let mut`/`const` declaration).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternSiteResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub kind: PatternSiteKind,
    pub range: SourceRange,
    pub subject: TypeKnowledge,
    pub pattern: PatternResolution<R, S, K>,
    pub bindings: Box<[PatternBindingResolution<R, K>]>,
    pub proof: BranchProofEnvironment<R, K>,
    pub dynamic_checked_boundary: bool,
    pub negative_refinement: Option<TypeId>,
    pub usefulness: PatternUsefulness,
}

/// Index of non-match executable pattern site resolutions within a callable body.
pub type PatternSiteResolutionIndex<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> = AnalysisMap<PatternSiteKey, PatternSiteResolution<R, S, K>>;

/// Comprehensive semantic analysis product for a `match` expression.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub expression: ExpressionId,
    /// Exact source expression evaluated before pattern matching. Portable
    /// case provenance uses this identity to authenticate the compiler's
    /// scrutinee read; it is absent for legacy or incomplete products.
    pub scrutinee_expression: Option<ExpressionId>,
    pub scrutinee: TypeKnowledge,
    pub initial_space: PatternSpaceSummary,
    pub arms: Box<[MatchArmResolution<R, S, K>]>,
    pub result: TypeKnowledge,
    pub exhaustiveness: ExhaustivenessResult,
}

impl<R, S, K> MatchResolution<R, S, K> {
    pub fn proof_for_arm(&self, index: usize) -> Option<&BranchProofEnvironment<R, K>> {
        self.arms.get(index).map(|arm| &arm.proof)
    }
}

/// T1077 sound constant/proof guard classification (`guards-and-coverage.md` §1.3).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum GuardClassification {
    ProvenTrue,
    ProvenFalse,
    RuntimeDependent,
}

/// Semantic analysis product for a `match` arm guard `if cond`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchGuardResolution<R = RigidTypeVariableId, K = FieldKey> {
    pub expression: Option<ExpressionId>,
    pub range: SourceRange,
    pub condition_knowledge: TypeKnowledge,
    pub classification: GuardClassification,
    pub proof: BranchProofEnvironment<R, K>,
    /// True when effectful calls or fiber yields in the guard invalidate opaque outer flow.
    pub invalidates_opaque_flow: bool,
    /// Outer mutable bindings mutated by the guard expression.
    pub mutated_outer_bindings: Box<[BindingId]>,
}

/// Semantic analysis product for a single `pattern [if guard] => branch` match arm.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchArmResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub arm_index: u32,
    pub pattern: PatternResolution<R, S, K>,
    pub guard: Option<MatchGuardResolution<R, K>>,
    pub reachable_space: PatternSpaceSummary,
    pub residual_after: PatternSpaceSummary,
    pub bindings: Box<[PatternBindingResolution<R, K>]>,
    pub proof: BranchProofEnvironment<R, K>,
    /// Populated when matching `Site::Sel` / `invocation.selector`.
    pub selector_refinement: Option<SelectorBranchRefinement>,
    pub usefulness: PatternUsefulness,
    pub branch_result: TypeKnowledge,
}

/// Static classification of a compiler-owned `x matches P` / `x not matches P` predicate.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MatchTestClassification {
    /// Positive test `x matches P` is statically always true (negated => always false).
    AlwaysTrue,
    /// Positive test `x matches P` is statically always false (negated => always true).
    AlwaysFalse,
    RuntimeDependent,
    Blocked,
}

/// Semantic analysis product for compiler-owned `x matches P` / `x not matches P` (`MATCH-I19`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchTestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub expression: ExpressionId,
    pub source_range: SourceRange,
    pub subject_expression: Option<ExpressionId>,
    pub subject: TypeKnowledge,
    pub negated: bool,
    pub pattern: PatternResolution<R, S, K>,
    pub classification: MatchTestClassification,
    pub blocked: Option<BlockReason>,
    /// Sound narrowed type of subject on positive match (`CurrentType & space(P)`).
    pub positive_refinement: Option<TypeId>,
    /// Sound narrowed type of subject on negative match (`CurrentType \ space(P)`),
    /// always `None` when `pattern` contains a runtime `TestOf<B>` or complement is unrepresentable.
    pub negative_refinement: Option<TypeId>,
}

impl<R, S, K> MatchTestResolution<R, S, K> {
    /// Returns the statically known Boolean outcome of this `matches`/`not matches`
    /// expression, incorporating `negated`.
    pub fn observed_constant_bool(&self) -> Option<bool> {
        match self.classification {
            MatchTestClassification::AlwaysTrue => Some(!self.negated),
            MatchTestClassification::AlwaysFalse => Some(self.negated),
            MatchTestClassification::RuntimeDependent | MatchTestClassification::Blocked => None,
        }
    }
}

/// Semantic resolution of a recursive pattern node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Wildcard,
    Literal(ResolvedLiteralPattern),
    Range(ResolvedRangePattern),
    Selector(Selector),
    SelectorPattern(SelectorPattern),
    Binding {
        binding: BindingId,
        name: Box<str>,
        knowledge: TypeKnowledge,
    },
    TypeTest(ResolvedTypeTestPattern<R, S, K>),
    Variant(ResolvedVariantPattern<R, S, K>),
    Product(ResolvedProductPattern<R, S, K>),
    Or(ResolvedOrPattern<R, S, K>),
    Tuple(ResolvedTuplePattern<R, S, K>),
    Sequence(ResolvedSequencePattern<R, S, K>),
    Record(ResolvedRecordPattern<R, S, K>),
    Map(ResolvedMapPattern<R, S, K>),
}

/// Normalized canonical scalar/unit literals (`MATCH-I06`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ResolvedLiteralPattern {
    Bool(bool),
    Char(char),
    /// Normalized arbitrary-precision mathematical integer (`-0 == 0 == 0x0 == 0_0`).
    Int(StaticInt),
    /// Normalized UTF-8 scalar sequence (no interpolation).
    String(Box<str>),
    /// Interned symbol spelling (disambiguated from getter `Selector`).
    Symbol(Box<str>),
    /// Singleton `()` (`Tuple<>`).
    Unit,
}

/// Validated non-empty discrete scalar interval (`Int` or `Char`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ResolvedRangePattern {
    Int {
        start: Option<StaticInt>,
        end: Option<StaticInt>,
        inclusive: bool,
    },
    Char {
        start: Option<char>,
        end: Option<char>,
        inclusive: bool,
    },
}

/// Recursive positive semantic membership pattern `P is T` / `is T` / `(P is T) is U` / `P is runtimeTest`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTypeTestPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    /// Subject static type entering this test (`None` iff explicit `Dynamic`).
    pub subject_type: Option<TypeId>,
    /// Certified target: static proper `TypeId` or runtime `TestOf<B>` carrier binding/path.
    pub target: CheckedMembershipTarget,
    /// Certified membership decision on the single kernel (`TT-ONE-MEMBERSHIP-KERNEL`).
    pub classification: Result<TypeTestClassification, BlockReason>,
    /// Narrowed subject knowledge passed into `inner` when membership succeeds.
    pub narrowed_subject: TypeKnowledge,
    /// Inner recursive pattern (`Wildcard` for `is T`, `Binding` for `n is T`,
    /// nested `TypeTest` for `(P is T) is U`, structural pattern for `[h, *t] is List<Int>`).
    pub inner: Box<PatternResolution<R, S, K>>,
}

/// An observation of a nominal product, independent of its constructor or getters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedProductPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub owner: DeclarationId,
    pub ty: TypeId,
    /// Present when subject is broader than `ty` (e.g., `Any`, union, or applied generic
    /// `Pair<Int>(a, b)` on `Any` / `Pair<Number>`), certified via `checker/type_test.rs`.
    pub membership: Option<Result<TypeTestClassification, BlockReason>>,
    pub fields: Box<[ResolvedProductField<R, S, K>]>,
    /// `true` iff `...` visible discard marker was written. Never a binding rest.
    pub has_rest: bool,
    pub blocked: Option<BlockReason>,
}

/// A checked logical component, retaining declaration identity across phases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedProductField<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub component: crate::identity::DataComponentId,
    pub coordinate: crate::data_semantics::DataProjectionCoordinate,
    pub ty: TypeId,
    pub child: Box<PatternResolution<R, S, K>>,
}

/// Variant pattern resolution containing declaration-backed owner evidence,
/// selector constraint, and exact candidates.
///
/// `owner` and `family` are present only when one canonical owner/family can be
/// established. Ambiguous contextual patterns retain every declaration-backed
/// owner in `owner_candidates` instead of selecting one from spelling order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedVariantPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub owner: Option<DeclarationId>,
    pub family: Option<VariantFamilyId>,
    pub owner_candidates: Box<[DeclarationId]>,
    pub selector: VariantSelectorConstraint,
    pub candidates: Box<[ResolvedVariantCandidate<R, S, K>]>,
    /// A potentially applicable constructor could not be classified. Its absence
    /// from `candidates` must not be interpreted as formal refutation.
    pub blocked: Option<BlockReason>,
}

/// Selector constraint shape on a variant pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VariantSelectorConstraint {
    Exact(Selector),
    Pattern(SelectorPattern),
    WholeFamily,
}

/// Single resolved exact variant candidate within a variant or family pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedVariantCandidate<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub variant: VariantId,
    pub exact_case: TypeId,
    pub fields: Box<[ResolvedFieldPattern<R, S, K>]>,
    pub proof: BranchProofEnvironment<R, K>,
    pub case_instantiation: Option<crate::types::CaseInstantiation<R, S, K>>,
}

/// Projection of a candidate field to its specialized type and child pattern resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedFieldPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub field: VariantFieldId,
    pub field_type: TypeKnowledge,
    pub local_type: Option<LocalType<R, K>>,
    pub child: Box<PatternResolution<R, S, K>>,
}

/// One alternative of an OR pattern, preserving reachability so type joining and
/// proof intersection strictly ignore unreachable alternatives while parity checks all.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedOrAlternative<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub pattern: PatternResolution<R, S, K>,
    pub usefulness: PatternUsefulness,
}

/// Resolution of an or-pattern node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedOrPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub alternatives: Box<[ResolvedOrAlternative<R, S, K>]>,
}

/// Two-lane ordered anonymous `Tuple` pattern (`MATCH-I07`, `MATCH-I08`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTuplePattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub positional: Box<[ResolvedTuplePositionalEntry<R, S, K>]>,
    pub positional_rest: Option<TupleRestResolution<R, S, K>>,
    pub labeled: Box<[ResolvedTupleLabeledEntry<R, S, K>]>,
    pub labeled_rest: Option<TupleRestResolution<R, S, K>>,
    /// Mutually exclusive with `positional_rest` and `labeled_rest`.
    pub complete_rest: Option<TupleRestResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTuplePositionalEntry<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub index: usize,
    pub component_index: Option<usize>,
    pub child: PatternResolution<R, S, K>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTupleLabeledEntry<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    /// Zero-based position within the ordered labeled lane.
    pub labeled_index: usize,
    pub label: Box<str>,
    pub component_index: Option<usize>,
    pub child: PatternResolution<R, S, K>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleRestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Discard,
    Capture {
        remainder_type: TypeKnowledge,
        pattern: Box<PatternResolution<R, S, K>>,
    },
}

/// Unordered anonymous `Record` pattern (`MATCH-I07`, `MATCH-I08`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedRecordPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub fields: Box<[ResolvedRecordFieldPattern<R, S, K>]>,
    pub rest: Option<RecordRestResolution<R, S, K>>,
}

/// Resolution of a record field pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedRecordFieldPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    /// Canonical `FieldKey` (`Symbol | String | Int | Bool`, after static resolution of `[constExpr]`).
    pub key: K,
    pub field_type: TypeKnowledge,
    pub child: Box<PatternResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecordRestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Discard,
    Capture {
        /// Preserves optionality and `T0714` captured tail variable `R` when exact.
        remainder_type: TypeKnowledge,
        pattern: Box<PatternResolution<R, S, K>>,
    },
}

/// Bitmask of recognized canonical sequence owner families (`MATCH-I11`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SequenceOwnerMask(pub u8);

impl SequenceOwnerMask {
    pub const LIST: u8 = 0b001;
    pub const ARRAY: u8 = 0b010;
    pub const VECTOR: u8 = 0b100;
    pub const ALL: Self = Self(Self::LIST | Self::ARRAY | Self::VECTOR);
}

/// Resolution of a recognized sequence pattern (`List`, `Array`, `Vector`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedSequencePattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub admitted_owners: SequenceOwnerMask,
    pub prefix: Box<[PatternResolution<R, S, K>]>,
    pub rest: Option<SequenceRestResolution<R, S, K>>,
    pub impossible: bool,
    pub blocked: Option<BlockReason>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SequenceRestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Discard,
    Capture {
        /// Exact owner-preserving remainder type (`List<T>`, `Array<T>`, `Vector<T, N - k>`, or union).
        remainder_type: TypeKnowledge,
        pattern: Box<PatternResolution<R, S, K>>,
    },
}

/// Canonical `Map` pattern (`products-sums-and-collections.md` §5.2).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MapPatternMode {
    /// `Map {}` — exact empty map (`size == 0`).
    ExactEmpty,
    /// `Map { ... }` — any canonical `Map`.
    AnyMap,
    /// `Map { k1: p1, ... }` — required-key subset match.
    RequiredSubset,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ResolvedMapKey {
    Symbol(Box<str>),
    String(Box<str>),
    Int(StaticInt),
    Bool(bool),
}

/// Resolution of a map entry pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedMapEntryPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub key: ResolvedMapKey,
    pub child: Box<PatternResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedMapPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub mode: MapPatternMode,
    pub entries: Box<[ResolvedMapEntryPattern<R, S, K>]>,
}

/// One resolved callable arm on a closed surface route for interception refinement.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ResolvedInterceptArm {
    pub arguments_tuple: TypeId,
    pub result_type: TypeId,
}

/// Selector or selector-pattern narrowing established in a match arm.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SelectorRefinementKind {
    Exact {
        selector: Selector,
        narrowed_surface: TypeId,
        resolved_arms: Box<[ResolvedInterceptArm]>,
    },
    Pattern {
        pattern: SelectorPattern,
        narrowed_surface: TypeId,
    },
}

/// Interception selector refinement carried by `BranchProofEnvironment` and `MatchArmResolution`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectorBranchRefinement {
    pub surface: TypeId,
    pub site_param: Option<TypeParameterId>,
    pub arm_param: Option<TypeParameterId>,
    pub kind: SelectorRefinementKind,
}

/// Alias matching Track 2 terminology for arm-level selector refinement.
pub type SelectorArmRefinement = SelectorBranchRefinement;

/// GADT and selector branch proof environment containing type parameter substitutions
/// and established equalities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchProofEnvironment<R = RigidTypeVariableId, K = FieldKey> {
    pub bindings: AnalysisMap<TypeParameterId, TypeId>,
    pub equalities: Box<[TypeConstraint]>,
    pub local_bindings: AnalysisMap<TypeParameterId, LocalType<R, K>>,
    /// Scoped case constraints. Retained conformance obligations do not imply
    /// that an executable witness is available in the callable's environment.
    pub local_equalities: Box<[LocalConstraint<R, K>]>,
    /// Selector and interception route refinements established on this branch.
    pub selector_refinements: Box<[SelectorBranchRefinement]>,
}

impl<R, K> Default for BranchProofEnvironment<R, K> {
    fn default() -> Self {
        Self {
            bindings: AnalysisMap::new(),
            equalities: Box::new([]),
            local_bindings: AnalysisMap::new(),
            local_equalities: Box::new([]),
            selector_refinements: Box::new([]),
        }
    }
}

impl<R, K> BranchProofEnvironment<R, K> {
    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
            && self.equalities.is_empty()
            && self.local_bindings.is_empty()
            && self.local_equalities.is_empty()
            && self.selector_refinements.is_empty()
    }
}

/// Resolved variable binding introduced by a pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternBindingResolution<R = RigidTypeVariableId, K = FieldKey> {
    pub binding: BindingId,
    pub name: Box<str>,
    pub knowledge: TypeKnowledge,
    pub local_type: Option<LocalType<R, K>>,
    pub source: SourceRange,
}

/// Usefulness classification for a match arm or or-pattern alternative.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum PatternUsefulness {
    Useful,
    Redundant,
    Impossible,
}

/// Exhaustiveness proof result for a match expression.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExhaustivenessResult {
    Proven,
    Missing(Box<[CoverageWitness]>),
    Blocked(BlockReason),
}

/// Compact witness for an uncovered value space.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoverageWitness {
    Wildcard,
    Bool(bool),
    Char(char),
    CharRange {
        lo: char,
        hi: char,
    },
    Int(StaticInt),
    IntRange {
        lo: Option<StaticInt>,
        hi: Option<StaticInt>,
    },
    Selector(Selector),
    SelectorPattern(SelectorPattern),
    Variant {
        variant: VariantId,
        exact_case: TypeId,
        fields: Box<[CoverageWitness]>,
    },
    Product {
        owner: DeclarationId,
        ty: TypeId,
        fields: Box<[(usize, CoverageWitness)]>,
    },
    Tuple {
        positional: Box<[CoverageWitness]>,
        pos_open: bool,
        labeled: Box<[(Box<str>, CoverageWitness)]>,
        lab_open: bool,
    },
    Record {
        fields: Box<[(FieldKey, CoverageWitness)]>,
        has_rest: bool,
    },
    Sequence {
        elements: Box<[CoverageWitness]>,
        open_tail: bool,
    },
    MapEmpty,
    MapNonEmpty,
    TypeTest {
        target: TypeId,
        inner: Box<CoverageWitness>,
    },
    Opaque(TypeId),
}

/// Compact summary of a pattern value-space for diagnostics, tooling, and test assertions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternSpaceSummary {
    Empty,
    Bool(bool),
    Char(char),
    CharRange {
        lo: char,
        hi: char,
    },
    Int(StaticInt),
    IntRange {
        lo: Option<StaticInt>,
        hi: Option<StaticInt>,
    },
    Selector(Selector),
    SelectorPattern(SelectorPattern),
    /// Coverage could not safely determine this summary. This is distinct
    /// from `Opaque`, which is a known conservative value-space summary.
    Blocked(BlockReason),
    Opaque(TypeId),
    Union(Box<[PatternSpaceSummary]>),
    Variant {
        variant: VariantId,
        exact_case: TypeId,
        fields: Box<[PatternSpaceSummary]>,
    },
    Product {
        owner: DeclarationId,
        ty: TypeId,
        fields: Box<[(usize, PatternSpaceSummary)]>,
    },
    Tuple(Box<[PatternSpaceSummary]>),
    Record {
        fields: Box<[(FieldKey, PatternSpaceSummary)]>,
        has_rest: bool,
    },
    List,
    MapEmpty,
    MapNonEmpty,
}
