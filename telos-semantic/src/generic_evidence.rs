//! Canonical generic conformance evidence, lexical evidence environments,
//! deterministic evidence layout, and direct proof queries.

use crate::checker::analysis_map::AnalysisMap;
use crate::declarations::DeclarationTypeTable;
use crate::identity::{DeclarationId, ImplId};
use crate::impls::{ConformanceEvidence, ConformanceIndex, ConformanceResolution};
use crate::traits::{TraitRef, TraitRequirementId, TraitSurfaceTable};
use crate::types::evidence::UnknownReason;
use crate::types::id::TypeId;
use crate::types::outcome::{BlockReason, BudgetReport, CancellationToken, DynamicBoundaryObligation, QueryBudget, RelationOutcome};
use crate::types::parameter::{GenericConstraint, SelfRole, SelfTypeTerm, TypeParameterOwner, TypeTerm};
use crate::types::relation::TypeHierarchy;
use crate::types::store::TypeStore;
use crate::types::substitution::TypeSubstitution;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Stable semantic identity for one direct generic conformance proposition.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GenericConformanceKey {
    pub subject: TypeTerm,
    pub trait_ref: TraitRef,
}

impl GenericConformanceKey {
    /// A packed value supplies only its own exact trait application. The
    /// witness stays on the value until a requirement receives that value.
    pub fn is_packed_self(&self, store: &TypeStore) -> bool {
        matches!(self.subject, TypeTerm::Canonical(ty)
            if matches!(store.get(ty), crate::types::TypeData::Existential { trait_ref, .. } if trait_ref == &self.trait_ref))
    }

    pub fn new(subject: TypeTerm, trait_ref: TraitRef) -> Self {
        Self { subject, trait_ref }
    }
}

/// Source of a lexical conformance assumption.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum AssumedConformanceOrigin {
    /// The subject is an existential carrying this exact trait view.
    /// Unlike a generic parameter it has no ambient lexical slot.
    Packed,
    /// A declaration or callable generic contract supplies the assumption.
    GenericParameter { owner: TypeParameterOwner },
    /// A proof predicate supplies the assumption only within its flow region.
    ProofCondition { expression: crate::identity::ExpressionId },
    /// A one-hop header implication, not a direct witness for the source.
    /// Kept in source proof products until portable transport is implemented.
    Header {
        coordinate: Arc<HeaderConformanceCoordinate>,
        source: HeaderAssumptionSource,
    },
}

/// Nonrecursive provenance of the lexical assumption used by a header proof.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum HeaderAssumptionSource {
    GenericParameter { owner: TypeParameterOwner },
    ProofCondition { expression: crate::identity::ExpressionId },
}

/// Lexical assumption of conformance and its source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssumedConformanceEvidence {
    pub key: GenericConformanceKey,
    /// The declaration contract or branch condition supplying this assumption.
    pub origin: AssumedConformanceOrigin,
}

impl AssumedConformanceEvidence {
    /// Existing direct-slot consumers must not erase header provenance.
    pub fn has_direct_runtime_authority(&self) -> bool {
        matches!(self.origin, AssumedConformanceOrigin::GenericParameter { .. })
    }

    /// Only lexical, directly owned requirements can use the one-hop witness suffix.
    pub fn header_witness_for(&self, requirement: &crate::traits::TraitRequirementId) -> Option<HeaderWitnessCoordinate> {
        let AssumedConformanceOrigin::Header {
            coordinate,
            source: HeaderAssumptionSource::GenericParameter { .. },
        } = &self.origin
        else {
            return None;
        };
        if coordinate.instantiated != self.key || requirement.owner != self.key.trait_ref.declaration {
            return None;
        }
        Some(HeaderWitnessCoordinate {
            header: (**coordinate).clone(),
            requirement: requirement.clone(),
        })
    }

    /// A branch-supplied header proof depends on the original branch fact,
    /// not on a new flow fact for the implied proposition.
    pub fn branch_dependency(&self) -> Option<&GenericConformanceKey> {
        match &self.origin {
            AssumedConformanceOrigin::ProofCondition { .. } => Some(&self.key),
            AssumedConformanceOrigin::Header {
                coordinate,
                source: HeaderAssumptionSource::ProofCondition { .. },
            } => Some(&coordinate.source),
            _ => None,
        }
    }
}

/// Proven generic obligation evidence across constraint forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NestedGenericEvidence {
    Conformance(GenericConformanceEvidence),
    Equivalent,
    Subtype,
}

/// Origin of a derived conformance proof.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DerivedConformanceOrigin {
    ConditionalSource {
        exact_source: Arc<ConformanceEvidence>,
    },
    GuardedRule {
        rule: Arc<crate::derived_conformance::DerivedConformanceRule>,
        exact_subject: TypeId,
        exact_trait_ref: TraitRef,
    },
}

/// Derived conformance evidence for an instantiated conditional conformance or guarded rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DerivedConformanceEvidence {
    pub origin: DerivedConformanceOrigin,
    pub impl_bindings: TypeSubstitution,
    pub nested: Box<[NestedGenericEvidence]>,
}

impl DerivedConformanceEvidence {
    pub fn exact_source(&self) -> Option<&Arc<ConformanceEvidence>> {
        match &self.origin {
            DerivedConformanceOrigin::ConditionalSource { exact_source } => Some(exact_source),
            DerivedConformanceOrigin::GuardedRule { .. } => None,
        }
    }

    pub fn requirements(&self) -> &AnalysisMap<crate::traits::TraitRequirementId, crate::impls::RequirementSelectionTemplate> {
        match &self.origin {
            DerivedConformanceOrigin::ConditionalSource { exact_source } => &exact_source.requirements,
            DerivedConformanceOrigin::GuardedRule { rule, .. } => &rule.requirements,
        }
    }

    pub fn requirement_views(&self) -> &AnalysisMap<crate::traits::TraitRequirementId, crate::traits::InstantiatedTraitRequirement> {
        match &self.origin {
            DerivedConformanceOrigin::ConditionalSource { exact_source } => &exact_source.requirement_views,
            DerivedConformanceOrigin::GuardedRule { rule, .. } => &rule.requirement_views,
        }
    }

    pub fn key(&self) -> GenericConformanceKey {
        match &self.origin {
            DerivedConformanceOrigin::ConditionalSource { exact_source } => exact_source.conformance_key(),
            DerivedConformanceOrigin::GuardedRule {
                exact_subject,
                exact_trait_ref,
                ..
            } => GenericConformanceKey::new(TypeTerm::Canonical(*exact_subject), exact_trait_ref.clone()),
        }
    }
}

/// Exact category of compiler-derived capability proved from structural facts.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CompilerDerivedConformanceKind {
    Product,
    OrderedProduct,
    UnorderedProduct,
    Sum,
    /// `Behavioral`: every proper type except `Never` (SURF-NEVER-NOT-BEHAVIORAL).
    Behavioral,
    /// `Protocol`: protocol forms and surface projections (SURF-OPS-CLOSED).
    Protocol,
}

/// Proven compiler-derived conformance evidence for sealed structural capabilities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompilerDerivedConformanceEvidence {
    pub key: GenericConformanceKey,
    pub kind: CompilerDerivedConformanceKind,
    pub classification: crate::structural::StructuralClassification,
}

/// Proven generic conformance evidence: exact (unconditional source impl with
/// its instantiated trait-header obligations proved), assumed (derived from a
/// lexical generic bound), or derived (instantiated conditional conformance).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericConformanceEvidence {
    Exact(Arc<ConformanceEvidence>),
    Assumed(AssumedConformanceEvidence),
    Derived(Arc<DerivedConformanceEvidence>),
    CompilerDerived(Arc<CompilerDerivedConformanceEvidence>),
}

impl GenericConformanceEvidence {
    pub fn key(&self) -> GenericConformanceKey {
        match self {
            GenericConformanceEvidence::Exact(exact) => exact.conformance_key(),
            GenericConformanceEvidence::Assumed(assumed) => assumed.key.clone(),
            GenericConformanceEvidence::Derived(derived) => derived.key(),
            GenericConformanceEvidence::CompilerDerived(cd) => cd.key.clone(),
        }
    }
}

/// Status of an active or completed proof goal in the recursive memo table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProofMemoState {
    Visiting,
    Completed(GenericConformanceProof),
}

/// Typed generic obligation proof result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericObligationProof {
    Conformance(GenericConformanceProof),
    Equivalent(GenericEquivalenceProof),
    Subtype(RelationOutcome<()>),
}

impl GenericObligationProof {
    pub fn is_proven(&self) -> bool {
        match self {
            Self::Conformance(p) => p.is_proven(),
            Self::Equivalent(p) => p.is_proven(),
            Self::Subtype(outcome) => outcome.is_proven(),
        }
    }
}

/// Typed direct conformance proof result preserving rich terminal outcomes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericConformanceProof {
    Proven(GenericConformanceEvidence),
    Missing,
    Ambiguous(Box<[GenericConformanceEvidence]>),
    Incomplete(ImplId),
    CoherenceConflict(Box<[ImplId]>),
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

impl GenericConformanceProof {
    pub fn is_proven(&self) -> bool {
        matches!(self, Self::Proven(_))
    }
}

/// Typed generic equivalence proof result preserving rich terminal outcomes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericEquivalenceProof {
    Proven,
    NotProven,
    Ambiguous,
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Recursive,
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

impl GenericEquivalenceProof {
    pub fn is_proven(&self) -> bool {
        matches!(self, Self::Proven)
    }
}

/// Complete semantic identity for one generic evidence slot.
/// Both the conformance subject/trait and the requirement identity determine the slot.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GenericEvidenceSlotKey {
    pub conformance: GenericConformanceKey,
    pub requirement: TraitRequirementId,
}

impl GenericEvidenceSlotKey {
    pub fn new(conformance: GenericConformanceKey, requirement: TraitRequirementId) -> Self {
        Self { conformance, requirement }
    }
}

/// Error returned when evidence layout slot capacity is exceeded.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericEvidenceLayoutError {
    SlotCapacityExceeded(usize),
    MissingTraitParameterForm(crate::types::id::TypeParameterId),
}

/// Deterministic executable evidence slot layout.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GenericEvidenceLayout {
    pub slots: Box<[(GenericEvidenceSlotKey, u16)]>,
    pub slot_map: BTreeMap<GenericEvidenceSlotKey, u16>,
}

impl GenericEvidenceLayout {
    pub fn empty() -> Self {
        Self {
            slots: vec![].into_boxed_slice(),
            slot_map: BTreeMap::new(),
        }
    }

    pub fn new(slots: Box<[(GenericEvidenceSlotKey, u16)]>) -> Self {
        let slot_map = slots.iter().cloned().collect();
        Self { slots, slot_map }
    }

    /// Builds an executable evidence layout from the transported constraint
    /// sequence and canonical trait requirement layouts. Missing surfaces are
    /// skipped; the caller establishes required surface availability.
    pub fn build(constraints: &[GenericConstraint], trait_surfaces: &TraitSurfaceTable) -> Result<Self, GenericEvidenceLayoutError> {
        let mut seen = BTreeSet::new();
        let mut slot_keys = Vec::new();
        for constraint in constraints {
            let GenericConstraint::Conforms { subject, trait_ref } = constraint else {
                continue;
            };
            let conformance = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
            let Some(surface) = trait_surfaces.get(&conformance.trait_ref.declaration) else {
                continue;
            };
            for requirement in surface.requirement_layout().ordered_requirements() {
                let slot_key = GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone());
                if seen.insert(slot_key.clone()) {
                    slot_keys.push(slot_key);
                }
            }
        }

        let mut slots = Vec::with_capacity(slot_keys.len());
        let mut slot_map = BTreeMap::new();
        for (index, slot_key) in slot_keys.into_iter().enumerate() {
            if index > u16::MAX as usize {
                return Err(GenericEvidenceLayoutError::SlotCapacityExceeded(index));
            }
            let slot_idx = index as u16;
            slots.push((slot_key.clone(), slot_idx));
            slot_map.insert(slot_key, slot_idx);
        }

        Ok(Self {
            slots: slots.into_boxed_slice(),
            slot_map,
        })
    }

    pub fn slot_for(&self, key: &GenericEvidenceSlotKey) -> Option<u16> {
        self.slot_map.get(key).copied()
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

/// One declared header obligation instantiated through a particular lexical
/// conformance. The ordinal counts *all* header constraints, not just
/// conformances. Different sources or ordinals are different transport paths
/// even when they imply the same proposition.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct HeaderConformanceCoordinate {
    pub source: GenericConformanceKey,
    pub constraint_index: usize,
    pub instantiated: GenericConformanceKey,
}

/// Executable witness identity for one requirement of a header proposition.
/// A header witness is never a direct slot of the source conformance.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct HeaderWitnessCoordinate {
    pub header: HeaderConformanceCoordinate,
    pub requirement: TraitRequirementId,
}

/// Proposed one-hop transport suffix. Direct evidence numbering is unchanged.
/// This product does not authorize dispatch or publish executable slots until
/// call-entry production and independent artifact admission consume it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeaderWitnessLayout {
    direct_len: usize,
    headers: Box<[HeaderConformanceCoordinate]>,
    slots: Box<[(HeaderWitnessCoordinate, u16)]>,
    slot_map: BTreeMap<HeaderWitnessCoordinate, u16>,
}

impl HeaderWitnessLayout {
    pub fn direct_len(&self) -> usize {
        self.direct_len
    }

    /// Includes marker implications with no behavioral requirements.
    pub fn headers(&self) -> &[HeaderConformanceCoordinate] {
        &self.headers
    }

    pub fn slots(&self) -> &[(HeaderWitnessCoordinate, u16)] {
        &self.slots
    }

    pub fn slot_for(&self, coordinate: &HeaderWitnessCoordinate) -> Option<u16> {
        self.slot_map.get(coordinate).copied()
    }
}

/// An ordered, all-or-nothing entry suffix. The lexical coordinate is
/// retained even for a concrete selection; a forwarded witness additionally
/// records the distinct caller coordinate rather than just a slot number.
/// This semantic product is not yet an executable or portable recipe.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeaderWitnessEntryPlan {
    layout: HeaderWitnessLayout,
    entries: Box<[HeaderWitnessEntry]>,
}

impl HeaderWitnessEntryPlan {
    pub fn layout(&self) -> &HeaderWitnessLayout {
        &self.layout
    }

    pub fn entries(&self) -> &[HeaderWitnessEntry] {
        &self.entries
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeaderWitnessEntry {
    pub coordinate: HeaderWitnessCoordinate,
    pub slot: u16,
    pub source: HeaderWitnessEntrySource,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HeaderWitnessEntrySource {
    /// A Self prerequisite of the exact packed view, in its one-hop suffix.
    Packed {
        view: TraitRef,
        constraint_index: usize,
    },
    Exact(MaterializedHeaderWitness),
    Evidenced(MaterializedEvidencedHeaderWitness),
    Forwarded {
        caller_coordinate: HeaderWitnessCoordinate,
        caller_slot: u16,
    },
}

/// A stopped or unavailable layout computation never publishes a partial
/// suffix. In particular, missing surfaces are not empty requirement sets.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HeaderWitnessLayoutError {
    MissingSurface(DeclarationId),
    MissingSourceAssumption(GenericConformanceKey),
    InvalidTraitArity(GenericConformanceKey),
    UnresolvedSubject(GenericConformanceKey),
    SlotCapacityExceeded(usize),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}

impl From<crate::types::outcome::DiscoveryStop> for HeaderWitnessLayoutError {
    fn from(stop: crate::types::outcome::DiscoveryStop) -> Self {
        use crate::types::outcome::DiscoveryStop;
        match stop {
            DiscoveryStop::Cancelled => Self::Cancelled,
            DiscoveryStop::BudgetExceeded(report) => Self::BudgetExceeded(report),
            DiscoveryStop::InternalFailure(message) => Self::InternalFailure(message),
        }
    }
}

/// A concrete requirement selection obtained from the completed exact source
/// proof. This is not an executable recipe: the prerequisite environment is
/// retained rather than silently discarded.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaterializedHeaderWitness {
    pub slot: u16,
    pub source: Arc<ConformanceEvidence>,
    pub prerequisite: Arc<ConformanceEvidence>,
    pub requirement: TraitRequirementId,
    pub selection: crate::impls::RequirementSelectionTemplate,
}

/// Header witness materialized from a checked derived source conformance.
///
/// The source proof is retained independently from the prerequisite proof so
/// executable lowering can preserve both the source authority and the selected
/// requirement identity. This is still an in-memory semantic product; portable
/// encoding remains a later admission boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaterializedEvidencedHeaderWitness {
    pub slot: u16,
    pub source: GenericConformanceEvidence,
    pub prerequisite: GenericConformanceEvidence,
    pub requirement: TraitRequirementId,
    pub selection: crate::impls::RequirementSelectionTemplate,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HeaderWitnessMaterializationError {
    Layout(HeaderWitnessLayoutError),
    MissingCoordinate,
    MissingCallerCoordinate(HeaderWitnessCoordinate),
    Substitution(crate::types::substitution::TypeSubstitutionError),
    UnresolvedSource,
    SourceProof(GenericConformanceProof),
    UnsupportedSourceEvidence,
    SourceMismatch,
    HeaderContractMismatch,
    Normalization(crate::types::ProjectionNormalizationResult),
    IncompletePrerequisiteCensus,
    UnsupportedPrerequisiteEvidence,
    MissingRequirement,
    UnsupportedRequirementSelection,
}

impl From<HeaderWitnessLayoutError> for HeaderWitnessMaterializationError {
    fn from(error: HeaderWitnessLayoutError) -> Self {
        Self::Layout(error)
    }
}

/// Evidence-backed canonical refinement; unavailable outcomes retain their cause.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericTypeRefinement {
    Known(TypeId),
    Refined(TypeId),
    Unavailable(crate::types::projection::ProjectionNormalizationResult),
}

fn hash_generic_constraints(constraints: &[GenericConstraint]) -> u64 {
    use std::hash::{Hash, Hasher};
    if constraints.is_empty() {
        return 0;
    }
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::RelationHitAssumptionHashes, 1);
    let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
    constraints.hash(&mut hasher);
    hasher.finish()
}

/// Lexical, compositional generic evidence environment for a checking scope.
/// Proposition authority is distinct from value EvidenceStatus. The cached
/// constraint hash does not digest every origin or layout field.
///
/// Architecture: `docs/spec/arch/semantic/foundations/type-knowledge-and-evidence.md`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GenericEvidenceEnvironment {
    constraints: Box<[GenericConstraint]>,
    constraints_hash: u64,
    conformances: BTreeMap<GenericConformanceKey, AssumedConformanceEvidence>,
    equivalences: BTreeMap<TypeTerm, BTreeSet<TypeTerm>>,
    refinements: BTreeMap<TypeTerm, TypeTerm>,
    layout: GenericEvidenceLayout,
}

fn build_equivalences_and_refinements(constraints: &[GenericConstraint]) -> (BTreeMap<TypeTerm, BTreeSet<TypeTerm>>, BTreeMap<TypeTerm, TypeTerm>) {
    let mut adjacency: BTreeMap<TypeTerm, BTreeSet<TypeTerm>> = BTreeMap::new();
    for c in constraints {
        if let GenericConstraint::Equivalent { left, right } = c {
            adjacency.entry(left.clone()).or_default().insert(right.clone());
            adjacency.entry(right.clone()).or_default().insert(left.clone());
        }
    }

    let mut visited = BTreeSet::new();
    let mut components: Vec<BTreeSet<TypeTerm>> = Vec::new();
    for node in adjacency.keys() {
        if !visited.contains(node) {
            let mut comp = BTreeSet::new();
            let mut queue = vec![node.clone()];
            visited.insert(node.clone());
            comp.insert(node.clone());
            while let Some(curr) = queue.pop() {
                if let Some(neighbors) = adjacency.get(&curr) {
                    for n in neighbors {
                        if visited.insert(n.clone()) {
                            comp.insert(n.clone());
                            queue.push(n.clone());
                        }
                    }
                }
            }
            components.push(comp);
        }
    }

    let mut equivalences: BTreeMap<TypeTerm, BTreeSet<TypeTerm>> = BTreeMap::new();
    let mut refinements: BTreeMap<TypeTerm, TypeTerm> = BTreeMap::new();

    for comp in components {
        for term in &comp {
            equivalences.insert(term.clone(), comp.clone());
            let others: Vec<&TypeTerm> = comp.iter().filter(|t| *t != term).collect();
            if others.len() == 1 {
                refinements.insert(term.clone(), (*others[0]).clone());
            }
        }
    }

    (equivalences, refinements)
}

impl GenericEvidenceEnvironment {
    pub fn empty() -> Self {
        Self {
            constraints: vec![].into_boxed_slice(),
            constraints_hash: 0,
            conformances: BTreeMap::new(),
            equivalences: BTreeMap::new(),
            refinements: BTreeMap::new(),
            layout: GenericEvidenceLayout::empty(),
        }
    }

    pub fn new(
        constraints: Box<[GenericConstraint]>,
        conformances: BTreeMap<GenericConformanceKey, AssumedConformanceEvidence>,
        layout: GenericEvidenceLayout,
    ) -> Self {
        let constraints_hash = hash_generic_constraints(&constraints);
        let (equivalences, refinements) = build_equivalences_and_refinements(&constraints);
        Self {
            constraints,
            constraints_hash,
            conformances,
            equivalences,
            refinements,
            layout,
        }
    }

    pub(crate) fn constraints_hash(&self) -> u64 {
        self.constraints_hash
    }

    /// Builds a generic evidence environment from a slice of constraints and owner,
    /// returning an error if evidence layout capacity is exceeded.
    pub fn try_from_constraints(
        constraints: &[GenericConstraint],
        owner: TypeParameterOwner,
        trait_surfaces: &TraitSurfaceTable,
    ) -> Result<Self, GenericEvidenceLayoutError> {
        let mut conformances = BTreeMap::new();
        for constraint in constraints {
            if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
                let key = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                conformances.entry(key.clone()).or_insert_with(|| AssumedConformanceEvidence {
                    key,
                    origin: AssumedConformanceOrigin::GenericParameter { owner: owner.clone() },
                });
            }
        }
        let (equivalences, refinements) = build_equivalences_and_refinements(constraints);
        let layout = GenericEvidenceLayout::build(constraints, trait_surfaces)?;
        let constraints_box = constraints.to_vec().into_boxed_slice();
        let constraints_hash = hash_generic_constraints(&constraints_box);
        Ok(Self {
            constraints: constraints_box,
            constraints_hash,
            conformances,
            equivalences,
            refinements,
            layout,
        })
    }

    /// Builds the lexical receiver-conformance assumption available inside an
    /// instance default body owned by `surface`.
    ///
    /// The trait reference carries the owner's exact generic parameters so
    /// body checking and compiler layout construction use the same stable key.
    /// This environment assumption is intentionally not added to a published
    /// trait or callable generic signature.
    pub fn try_for_trait_default(
        surface: &crate::traits::TraitSurface,
        store: &TypeStore,
        trait_surfaces: &TraitSurfaceTable,
    ) -> Result<Self, GenericEvidenceLayoutError> {
        let arguments = surface
            .generic_signature
            .as_ref()
            .map(|signature| {
                signature
                    .parameters
                    .iter()
                    .map(|parameter| {
                        store
                            .find_parameter_form(*parameter)
                            .ok_or(GenericEvidenceLayoutError::MissingTraitParameterForm(*parameter))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default()
            .into_boxed_slice();
        let trait_ref = TraitRef::new(surface.declaration.clone(), arguments);
        let constraint = GenericConstraint::Conforms {
            subject: TypeTerm::SelfType(SelfTypeTerm {
                owner: surface.declaration.clone(),
                side: crate::identity::DispatchSide::Instance,
                role: SelfRole::InstanceType,
            }),
            trait_ref,
        };
        Self::try_from_constraints(&[constraint], TypeParameterOwner::Declaration(surface.declaration.clone()), trait_surfaces)
    }

    /// Canonical executable composition order for a callable lexical contract.
    /// Keep the established owner/receiver/impl/method direct-slot prefix;
    /// header suffix numbering is derived only after this composition.
    /// Signature discovery remains the responsibility of the caller.
    pub fn try_for_callable_parts(
        owner: Option<&crate::types::parameter::GenericSignature>,
        receiver: Option<Self>,
        domain: Option<(&[GenericConstraint], TypeParameterOwner)>,
        method: Option<&crate::types::parameter::GenericSignature>,
        surfaces: &TraitSurfaceTable,
    ) -> Result<Self, GenericEvidenceLayoutError> {
        let mut result = Self::empty();
        if let Some(signature) = owner {
            let environment = Self::try_from_constraints(&signature.constraints, signature.owner.clone(), surfaces)?;
            result = result.try_compose(&environment, surfaces)?;
        }
        if let Some(receiver) = receiver {
            result = result.try_compose(&receiver, surfaces)?;
        }
        if let Some((constraints, owner)) = domain {
            let environment = Self::try_from_constraints(constraints, owner, surfaces)?;
            result = result.try_compose(&environment, surfaces)?;
        }
        if let Some(signature) = method {
            let environment = Self::try_from_constraints(&signature.constraints, signature.owner.clone(), surfaces)?;
            result = result.try_compose(&environment, surfaces)?;
        }
        Ok(result)
    }

    /// Composes two evidence environments, returning an error if combined layout capacity is exceeded.
    pub fn try_compose(&self, other: &Self, trait_surfaces: &TraitSurfaceTable) -> Result<Self, GenericEvidenceLayoutError> {
        let mut combined_constraints = Vec::new();
        for c in self.constraints.iter().chain(other.constraints.iter()) {
            if !combined_constraints.contains(c) {
                combined_constraints.push(c.clone());
            }
        }

        let mut conformances = self.conformances.clone();
        for (key, evidence) in &other.conformances {
            conformances
                .entry(key.clone())
                .and_modify(|existing| {
                    if matches!(&existing.origin, AssumedConformanceOrigin::ProofCondition { .. })
                        && matches!(&evidence.origin, AssumedConformanceOrigin::GenericParameter { .. })
                    {
                        *existing = evidence.clone();
                    }
                })
                .or_insert_with(|| evidence.clone());
        }

        let (equivalences, refinements) = build_equivalences_and_refinements(&combined_constraints);
        let runtime_constraints = combined_constraints
            .iter()
            .filter(|constraint| match constraint {
                GenericConstraint::Conforms { subject, trait_ref } => {
                    let key = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                    !matches!(
                        conformances.get(&key).map(|evidence| &evidence.origin),
                        Some(AssumedConformanceOrigin::ProofCondition { .. })
                    )
                }
                _ => true,
            })
            .cloned()
            .collect::<Vec<_>>();
        let layout = GenericEvidenceLayout::build(&runtime_constraints, trait_surfaces)?;
        let constraints_box = combined_constraints.into_boxed_slice();
        let constraints_hash = hash_generic_constraints(&constraints_box);
        Ok(Self {
            constraints: constraints_box,
            constraints_hash,
            conformances,
            equivalences,
            refinements,
            layout,
        })
    }

    /// Adds positive branch assumptions without adding runtime evidence slots.
    ///
    /// Negative facts are deliberately ignored. A declaration's existing
    /// assumption takes precedence when a branch repeats the same proposition.
    pub fn with_branch_assumptions(&self, facts: &crate::proof_fact::ProofFactSet) -> Self {
        use crate::proof_fact::ProofFact;

        let mut constraints = self.constraints.to_vec();
        let mut conformances = self.conformances.clone();
        for fact in &facts.positive {
            let Some(expression) = facts.positive_origins.get(fact) else {
                // Without provenance this cannot be trusted as evidence.
                continue;
            };
            let constraint = match fact {
                ProofFact::Equal { left, right } => GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(*left),
                    right: TypeTerm::Canonical(*right),
                },
                ProofFact::Subtype { lower, upper } => GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(*lower),
                    upper: TypeTerm::Canonical(*upper),
                },
                ProofFact::Conforms { key } => {
                    conformances.entry(key.clone()).or_insert_with(|| AssumedConformanceEvidence {
                        key: key.clone(),
                        origin: AssumedConformanceOrigin::ProofCondition { expression: *expression },
                    });
                    GenericConstraint::Conforms {
                        subject: key.subject.clone(),
                        trait_ref: key.trait_ref.clone(),
                    }
                }
            };
            if !constraints.contains(&constraint) {
                constraints.push(constraint);
            }
        }
        let (equivalences, refinements) = build_equivalences_and_refinements(&constraints);
        let constraints_box = constraints.into_boxed_slice();
        let constraints_hash = hash_generic_constraints(&constraints_box);
        Self {
            constraints: constraints_box,
            constraints_hash,
            conformances,
            equivalences,
            refinements,
            layout: self.layout.clone(),
        }
    }

    /// Returns the positive branch equality facts needed for one equivalence.
    ///
    /// The receiver is the base lexical environment. A relation already
    /// established there has no branch dependencies. Otherwise, a deterministic
    /// path is selected by minimizing branch edges first and total edges second.
    /// Source-less and negative facts do not provide edges.
    pub(crate) fn branch_equivalence_dependencies(
        &self,
        facts: &crate::proof_fact::ProofFactSet,
        left: &TypeTerm,
        right: &TypeTerm,
    ) -> Option<crate::proof_fact::ProofFactSet> {
        use crate::proof_fact::{ProofFact, ProofFactSet};

        if left == right || self.are_equivalent(left, right).is_proven() {
            return Some(ProofFactSet::new());
        }

        let combined = self.with_branch_assumptions(facts);
        if !combined.are_equivalent(left, right).is_proven() {
            return None;
        }

        type EqualityEdge = (TypeTerm, Option<ProofFact>);
        let mut graph: BTreeMap<TypeTerm, Vec<EqualityEdge>> = BTreeMap::new();
        for constraint in &self.constraints {
            if let GenericConstraint::Equivalent { left, right } = constraint {
                graph.entry(left.clone()).or_default().push((right.clone(), None));
                graph.entry(right.clone()).or_default().push((left.clone(), None));
            }
        }
        for fact in &facts.positive {
            let ProofFact::Equal { left, right } = fact else { continue };
            if !facts.positive_origins.contains_key(fact) {
                continue;
            }
            let left = TypeTerm::Canonical(*left);
            let right = TypeTerm::Canonical(*right);
            graph.entry(left.clone()).or_default().push((right.clone(), Some(fact.clone())));
            graph.entry(right).or_default().push((left, Some(fact.clone())));
        }
        for edges in graph.values_mut() {
            edges.sort();
            edges.dedup();
        }

        // Dijkstra over the lexicographic cost (branch edges, total edges).
        // The ordered frontier and ordered adjacency make equal-cost choices
        // deterministic without depending on insertion order.
        let mut frontier = BTreeSet::<(usize, usize, TypeTerm)>::new();
        let mut best = BTreeMap::<TypeTerm, (usize, usize)>::new();
        let mut predecessor = BTreeMap::<TypeTerm, (TypeTerm, Option<ProofFact>)>::new();
        frontier.insert((0, 0, left.clone()));
        best.insert(left.clone(), (0, 0));

        while let Some(current_state) = frontier.iter().next().cloned() {
            frontier.remove(&current_state);
            let (branch_edges, total_edges, current) = current_state;
            if &current == right {
                break;
            }
            let Some(edges) = graph.get(&current) else { continue };
            for (next, branch_fact) in edges {
                let branch_cost = if branch_fact.is_some() { 1 } else { 0 };
                let next_cost = (branch_edges + branch_cost, total_edges + 1);
                match best.get(next).copied() {
                    Some(previous_cost) if previous_cost <= next_cost => continue,
                    Some((previous_branches, previous_edges)) => {
                        frontier.remove(&(previous_branches, previous_edges, next.clone()));
                    }
                    None => {}
                }
                best.insert(next.clone(), next_cost);
                predecessor.insert(next.clone(), (current.clone(), branch_fact.clone()));
                frontier.insert((next_cost.0, next_cost.1, next.clone()));
            }
        }

        if !best.contains_key(right) {
            return None;
        }

        let mut dependencies = ProofFactSet::new();
        let mut current = right.clone();
        while &current != left {
            let (previous, branch_fact) = predecessor.get(&current)?;
            if let Some(fact) = branch_fact {
                let expression = *facts.positive_origins.get(fact)?;
                dependencies.insert_positive(fact.clone(), expression);
            }
            current = previous.clone();
        }
        Some(dependencies)
    }

    pub fn constraints(&self) -> &[GenericConstraint] {
        &self.constraints
    }

    pub fn conformances(&self) -> &BTreeMap<GenericConformanceKey, AssumedConformanceEvidence> {
        &self.conformances
    }

    pub fn layout(&self) -> &GenericEvidenceLayout {
        &self.layout
    }

    pub fn len(&self) -> usize {
        self.layout.len()
    }

    /// Tests runtime slot count, not absence of lexical assumptions.
    pub fn is_empty(&self) -> bool {
        self.layout.is_empty()
    }

    /// Plan the first-level header witness suffix from the transported lexical
    /// contract, in declaration constraint order and trait requirement order.
    /// Marker source traits participate even if they have no direct slots.
    /// Flow-only facts are excluded. Repeated source constraints are
    /// coalesced; different header paths are not coalesced by proposition.
    ///
    /// The caller supplies the same type arena used for the lexical contract.
    /// As with the direct layout, TypeId ordering never assigns slot indices.
    /// This is intentionally one hop: transitive header transport needs a
    /// separate recursion/cycle authority contract.
    pub fn plan_header_witness_layout(
        &self,
        store: &mut TypeStore,
        surfaces: &TraitSurfaceTable,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> Result<HeaderWitnessLayout, HeaderWitnessLayoutError> {
        use crate::types::outcome::DiscoveryControl;
        let mut control = DiscoveryControl::new(budget, cancellation);
        control.poll()?;
        let direct_len = self.layout.len();
        let mut seen_sources = BTreeSet::new();
        let mut headers = Vec::new();
        let mut slots = Vec::new();
        let mut slot_map = BTreeMap::new();
        for constraint in self.constraints.iter() {
            control.step()?;
            let GenericConstraint::Conforms { subject, trait_ref } = constraint else {
                continue;
            };
            let source = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
            let assumption = self
                .conformances
                .get(&source)
                .ok_or_else(|| HeaderWitnessLayoutError::MissingSourceAssumption(source.clone()))?;
            if !matches!(assumption.origin, AssumedConformanceOrigin::GenericParameter { .. }) {
                continue;
            }
            if !seen_sources.insert(source.clone()) {
                continue;
            }
            let surface = surfaces
                .get(&trait_ref.declaration)
                .ok_or_else(|| HeaderWitnessLayoutError::MissingSurface(trait_ref.declaration.clone()))?;
            for header in instantiate_header_coordinates(&source, surface, store, &mut control)? {
                let instantiated = &header.instantiated;
                let implied_surface = surfaces
                    .get(&instantiated.trait_ref.declaration)
                    .ok_or_else(|| HeaderWitnessLayoutError::MissingSurface(instantiated.trait_ref.declaration.clone()))?;
                let implied_arity = implied_surface.generic_signature.as_ref().map_or(0, |signature| signature.parameters.len());
                if implied_arity != instantiated.trait_ref.arguments.len() {
                    return Err(HeaderWitnessLayoutError::InvalidTraitArity(instantiated.clone()));
                }
                headers.push(header.clone());
                for requirement in implied_surface.requirement_layout().ordered_requirements() {
                    control.step()?;
                    let coordinate = HeaderWitnessCoordinate {
                        header: header.clone(),
                        requirement: requirement.clone(),
                    };
                    let index = direct_len
                        .checked_add(slots.len())
                        .ok_or(HeaderWitnessLayoutError::SlotCapacityExceeded(usize::MAX))?;
                    let slot = u16::try_from(index).map_err(|_| HeaderWitnessLayoutError::SlotCapacityExceeded(index))?;
                    slot_map.insert(coordinate.clone(), slot);
                    slots.push((coordinate, slot));
                }
            }
        }
        control.poll()?;
        Ok(HeaderWitnessLayout {
            direct_len,
            headers: headers.into_boxed_slice(),
            slots: slots.into_boxed_slice(),
            slot_map,
        })
    }

    /// Materialize a one-hop header witness from an exact, independently
    /// proven specialization of this lexical contract. Rebuild the layout
    /// against the current surfaces; do not accept a caller-supplied slot,
    /// proof table, or normalized target as authority.
    ///
    /// The type store is the current snapshot arena (possibly extended by
    /// specialization). The caller's budget is shared by layout, controlled
    /// substitution, proof discovery and normalization. Only completed exact
    /// source and flat exact prerequisite proofs participate in this slice.
    /// Conditional, recursive and default witness environments are not yet
    /// transported. The result deliberately retains the complete evidence.
    #[allow(clippy::too_many_arguments)]
    pub fn materialize_exact_header_witness(
        &self,
        coordinate: &HeaderWitnessCoordinate,
        substitution: &TypeSubstitution,
        snapshot: &crate::SemanticSnapshot,
        store: &mut TypeStore,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> Result<MaterializedHeaderWitness, HeaderWitnessMaterializationError> {
        let layout = self.plan_header_witness_layout(store, &snapshot.trait_surfaces, budget, cancellation)?;
        let slot = layout.slot_for(coordinate).ok_or(HeaderWitnessMaterializationError::MissingCoordinate)?;
        let specialized = specialize_header_coordinate(coordinate, substitution, None, Some(&snapshot.declarations), store, budget, cancellation)?;
        Self::materialize_planned_exact_header_witness(&specialized, slot, snapshot, store, budget, cancellation)
    }

    /// Build the entire one-hop suffix against current caller and callee
    /// lexical contracts. Exact sources are independently proven; forwarding
    /// is permitted only when the specialized source is a direct lexical
    /// assumption and the complete specialized coordinate occurs in the
    /// caller layout. A matching implied proposition alone is insufficient.
    /// No partial plan escapes on a failed slot or operational stop.
    pub fn plan_header_witness_entry(
        &self,
        caller: &GenericEvidenceEnvironment,
        substitution: &TypeSubstitution,
        snapshot: &crate::SemanticSnapshot,
        store: &mut TypeStore,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> Result<HeaderWitnessEntryPlan, HeaderWitnessMaterializationError> {
        self.plan_header_witness_entry_with_source_evidence(caller, substitution, &BTreeMap::new(), snapshot, store, budget, cancellation)
    }

    /// Build the one-hop suffix using the exact conformance evidence already
    /// discharged for the callee's direct generic bounds at this call site.
    ///
    /// Supplied evidence is keyed by the specialized callee conformance. It
    /// cannot replace lexical forwarding: a direct caller header coordinate
    /// remains the preferred transport authority. It is consulted only when
    /// the source is not directly forwardable, allowing open derived sources
    /// to retain the proof selected by call checking instead of being
    /// re-proved as an unrelated closed conformance.
    pub fn plan_header_witness_entry_with_source_evidence(
        &self,
        caller: &GenericEvidenceEnvironment,
        substitution: &TypeSubstitution,
        source_evidence: &BTreeMap<GenericConformanceKey, GenericConformanceEvidence>,
        snapshot: &crate::SemanticSnapshot,
        store: &mut TypeStore,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> Result<HeaderWitnessEntryPlan, HeaderWitnessMaterializationError> {
        self.plan_header_witness_entry_with_source_evidence_and_self(caller, substitution, None, source_evidence, snapshot, store, budget, cancellation)
    }

    pub fn plan_header_witness_entry_with_source_evidence_and_self(
        &self,
        caller: &GenericEvidenceEnvironment,
        substitution: &TypeSubstitution,
        self_binding: Option<(&DeclarationId, &TypeTerm)>,
        source_evidence: &BTreeMap<GenericConformanceKey, GenericConformanceEvidence>,
        snapshot: &crate::SemanticSnapshot,
        store: &mut TypeStore,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> Result<HeaderWitnessEntryPlan, HeaderWitnessMaterializationError> {
        use HeaderWitnessMaterializationError as E;
        let layout = self.plan_header_witness_layout(store, &snapshot.trait_surfaces, budget, cancellation)?;
        let mut entries = Vec::with_capacity(layout.slots().len());
        // Do not inspect unrelated caller headers when there is no suffix.
        let mut caller_layout = None;
        for (coordinate, slot) in layout.slots() {
            let specialized = specialize_header_coordinate(
                coordinate,
                substitution,
                self_binding,
                Some(&snapshot.declarations),
                store,
                budget,
                cancellation,
            )?;
            let source = if specialized.header.source.is_packed_self(store) && specialized.header.instantiated.subject == specialized.header.source.subject {
                HeaderWitnessEntrySource::Packed {
                    view: specialized.header.source.trait_ref,
                    constraint_index: specialized.header.constraint_index,
                }
            } else if caller
                .assumed_conformance(&specialized.header.source)
                .is_some_and(AssumedConformanceEvidence::has_direct_runtime_authority)
            {
                let caller_layout = match &caller_layout {
                    Some(existing) => existing,
                    None => caller_layout.insert(caller.plan_header_witness_layout(store, &snapshot.trait_surfaces, budget, cancellation)?),
                };
                let caller_slot = caller_layout
                    .slot_for(&specialized)
                    .ok_or_else(|| E::MissingCallerCoordinate(specialized.clone()))?;
                HeaderWitnessEntrySource::Forwarded {
                    caller_coordinate: specialized,
                    caller_slot,
                }
            } else if let Some(evidence) = source_evidence.get(&specialized.header.source) {
                HeaderWitnessEntrySource::Evidenced(Self::materialize_planned_evidenced_header_witness(
                    &specialized,
                    *slot,
                    evidence,
                    caller,
                    snapshot,
                    store,
                    budget,
                    cancellation,
                )?)
            } else {
                match Self::materialize_planned_exact_header_witness(&specialized, *slot, snapshot, store, budget, cancellation) {
                    Ok(witness) => HeaderWitnessEntrySource::Exact(witness),
                    Err(E::UnsupportedSourceEvidence | E::UnsupportedPrerequisiteEvidence) => {
                        let source_proof = {
                            let mut context = ConformanceProofContext::new(
                                None,
                                Some(&snapshot.conformance_index),
                                Some(&snapshot.conformance_witness_plans),
                                Some(&snapshot.trait_surfaces),
                                Some(&snapshot.declarations),
                                Some(snapshot.hierarchy.as_ref()),
                                Some(store),
                            )
                            .with_derived_rules(Some(&snapshot.derived_conformance_rules))
                            .with_budget_and_cancellation(std::mem::take(budget), cancellation.clone());
                            let proof = prove_conformance_with_context(&specialized.header.source, &mut context);
                            *budget = context.budget;
                            proof
                        };
                        match source_proof {
                            GenericConformanceProof::Proven(
                                evidence @ (GenericConformanceEvidence::Exact(_) | GenericConformanceEvidence::Derived(_)),
                            ) => HeaderWitnessEntrySource::Evidenced(Self::materialize_planned_evidenced_header_witness(
                                &specialized,
                                *slot,
                                &evidence,
                                caller,
                                snapshot,
                                store,
                                budget,
                                cancellation,
                            )?),
                            GenericConformanceProof::Proven(_) => return Err(E::UnsupportedSourceEvidence),
                            terminal => return Err(E::SourceProof(terminal)),
                        }
                    }
                    Err(err) => return Err(err),
                }
            };
            entries.push(HeaderWitnessEntry {
                coordinate: coordinate.clone(),
                slot: *slot,
                source,
            });
        }
        crate::types::outcome::DiscoveryControl::new(budget, cancellation)
            .poll()
            .map_err(|stop| E::Layout(stop.into()))?;
        Ok(HeaderWitnessEntryPlan {
            layout,
            entries: entries.into_boxed_slice(),
        })
    }

    // The lexical coordinate is instantiated for the exact subject. A case
    // inheriting a sum implementation uses that implementation's Self for
    // the checked header, just as conformance selection does.
    fn implementation_header_constraint(
        snapshot: &crate::SemanticSnapshot,
        store: &mut TypeStore,
        source: &ConformanceEvidence,
        index: usize,
        lexical: GenericConstraint,
    ) -> Result<GenericConstraint, HeaderWitnessMaterializationError> {
        use HeaderWitnessMaterializationError as E;
        if !matches!(store.get(source.exact_target), crate::types::store::TypeData::ExactCase { .. }) {
            return Ok(lexical);
        }
        let head = snapshot.conformance_index.get(&source.source_head).ok_or(E::SourceMismatch)?;
        let receiver = crate::impls::impl_head_receiver_view(store, head.target_head, source.exact_target);
        if receiver == source.exact_target {
            return Ok(lexical);
        }
        if source.impl_environment.get_self() != Some(receiver) {
            return Err(E::SourceMismatch);
        }
        let surface = snapshot
            .trait_surfaces
            .get(&source.exact_trait_ref.declaration)
            .ok_or(E::HeaderContractMismatch)?;
        let signature = surface.generic_signature.as_ref().ok_or(E::HeaderContractMismatch)?;
        crate::traits::instantiate_trait_generic_contract(store, signature, receiver, &source.exact_trait_ref)
            .into_iter()
            .nth(index)
            .ok_or(E::HeaderContractMismatch)
    }

    fn materialize_planned_evidenced_header_witness(
        coordinate: &HeaderWitnessCoordinate,
        slot: u16,
        source_evidence: &GenericConformanceEvidence,
        caller: &GenericEvidenceEnvironment,
        snapshot: &crate::SemanticSnapshot,
        store: &mut TypeStore,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> Result<MaterializedEvidencedHeaderWitness, HeaderWitnessMaterializationError> {
        use crate::impls::RequirementSelectionTemplate;
        use crate::types::outcome::DiscoveryControl;
        use HeaderWitnessMaterializationError as E;

        // A call keeps its instantiated associated projection as the slot
        // key, but proves conformance against the normalized subject. Check
        // both the source and its implied obligation under that same proof
        // context. The layout keeps the original lexical coordinate.
        let normalized_coordinate;
        let coordinate = if source_evidence.key() != coordinate.header.source {
            let TypeTerm::Canonical(ty) = coordinate.header.source.subject else {
                return Err(E::SourceMismatch);
            };
            if !matches!(store.get(ty), crate::types::store::TypeData::AssociatedProjection(_)) {
                return Err(E::SourceMismatch);
            }
            let mut normalization = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::Generic {
                    evidence: caller,
                    conformance_index: Some(&snapshot.conformance_index),
                    witness_plans: Some(&snapshot.conformance_witness_plans),
                    trait_surfaces: &snapshot.trait_surfaces,
                    derived_rules: Some(&snapshot.derived_conformance_rules),
                    declarations: &snapshot.declarations,
                    hierarchy: snapshot.hierarchy.as_ref(),
                },
                budget,
                cancellation,
            );
            let mut normalize = |key: &GenericConformanceKey| {
                let constraint = GenericConstraint::Conforms {
                    subject: key.subject.clone(),
                    trait_ref: key.trait_ref.clone(),
                };
                let GenericConstraint::Conforms { subject, trait_ref } =
                    crate::impls::normalize_exact_trait_contract_constraint(store, constraint, &mut normalization).map_err(E::Normalization)?
                else {
                    return Err(E::HeaderContractMismatch);
                };
                Ok(GenericConformanceKey::new(subject, trait_ref))
            };
            let source = normalize(&coordinate.header.source)?;
            if source != source_evidence.key() {
                return Err(E::SourceMismatch);
            }
            normalized_coordinate = HeaderWitnessCoordinate {
                header: HeaderConformanceCoordinate {
                    source,
                    constraint_index: coordinate.header.constraint_index,
                    instantiated: normalize(&coordinate.header.instantiated)?,
                },
                requirement: coordinate.requirement.clone(),
            };
            &normalized_coordinate
        } else {
            coordinate
        };
        let source_key = &coordinate.header.source;
        let TypeTerm::Canonical(source_ty) = source_key.subject else {
            return Err(E::UnresolvedSource);
        };
        let (exact_header_contract, associated_types): (
            Option<&[GenericConstraint]>,
            std::borrow::Cow<'_, AnalysisMap<crate::traits::AssociatedTypeRequirementId, crate::impls::ExactAssociatedTypeBinding>>,
        ) = match source_evidence {
            GenericConformanceEvidence::Exact(exact) => {
                if exact.conformance_key() != *source_key {
                    return Err(E::SourceMismatch);
                }
                (Some(exact.trait_header_contract.as_ref()), std::borrow::Cow::Borrowed(&exact.associated_types))
            }
            GenericConformanceEvidence::Derived(derived) => match &derived.origin {
                DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                    if exact_source.conformance_key() != *source_key {
                        return Err(E::SourceMismatch);
                    }
                    (
                        Some(exact_source.trait_header_contract.as_ref()),
                        std::borrow::Cow::Borrowed(&exact_source.associated_types),
                    )
                }
                DerivedConformanceOrigin::GuardedRule { rule, .. } => {
                    if derived.key() != *source_key {
                        return Err(E::SourceMismatch);
                    }
                    let instantiated = instantiate_guarded_rule_associated_types(store, rule, &derived.impl_bindings);
                    (None, std::borrow::Cow::Owned(instantiated))
                }
            },
            GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => {
                return Err(E::UnsupportedSourceEvidence);
            }
        };

        let signature = snapshot
            .trait_surfaces
            .get(&source_key.trait_ref.declaration)
            .and_then(|surface| surface.generic_signature.as_ref())
            .ok_or(E::HeaderContractMismatch)?;
        if let Some(contract) = exact_header_contract
            && signature.constraints.len() != contract.len()
        {
            return Err(E::HeaderContractMismatch);
        }

        let mut control = DiscoveryControl::new(budget, cancellation);
        for _ in signature.constraints.iter() {
            control.step().map_err(|stop| E::Layout(stop.into()))?;
        }
        let concrete_header = crate::traits::instantiate_trait_generic_contract(store, signature, source_ty, &source_key.trait_ref);
        let index = coordinate.header.constraint_index;
        let implied_constraint = GenericConstraint::Conforms {
            subject: coordinate.header.instantiated.subject.clone(),
            trait_ref: coordinate.header.instantiated.trait_ref.clone(),
        };
        if concrete_header.get(index) != Some(&implied_constraint) {
            return Err(E::HeaderContractMismatch);
        }
        let implied_constraint = match source_evidence {
            GenericConformanceEvidence::Exact(source) => Self::implementation_header_constraint(snapshot, store, source, index, implied_constraint)?,
            GenericConformanceEvidence::Derived(derived) => match derived.exact_source() {
                Some(source) => Self::implementation_header_constraint(snapshot, store, source, index, implied_constraint)?,
                None => implied_constraint,
            },
            _ => implied_constraint,
        };

        let normalized = {
            let mut normalization = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::Exact {
                    conformance_index: &snapshot.conformance_index,
                    witness_plans: &snapshot.conformance_witness_plans,
                    trait_surfaces: &snapshot.trait_surfaces,
                    derived_rules: exact_header_contract.is_none().then_some(&snapshot.derived_conformance_rules),
                    declarations: &snapshot.declarations,
                    hierarchy: snapshot.hierarchy.as_ref(),
                },
                budget,
                cancellation,
            )
            .with_current_exact_evidence(source_ty, &source_key.trait_ref, associated_types.as_ref());
            crate::impls::normalize_exact_trait_contract_constraint(store, implied_constraint, &mut normalization).map_err(E::Normalization)?
        };
        if let Some(contract) = exact_header_contract
            && contract.get(index) != Some(&normalized)
        {
            return Err(E::HeaderContractMismatch);
        }
        let GenericConstraint::Conforms { subject, trait_ref } = normalized else {
            return Err(E::HeaderContractMismatch);
        };
        let proof_key = GenericConformanceKey::new(subject, trait_ref);
        let prerequisite = {
            let mut context = ConformanceProofContext::new(
                Some(caller),
                Some(&snapshot.conformance_index),
                Some(&snapshot.conformance_witness_plans),
                Some(&snapshot.trait_surfaces),
                Some(&snapshot.declarations),
                Some(snapshot.hierarchy.as_ref()),
                Some(store),
            )
            .with_derived_rules(Some(&snapshot.derived_conformance_rules))
            .with_budget_and_cancellation(std::mem::take(budget), cancellation.clone());
            let proof = prove_conformance_with_context(&proof_key, &mut context);
            *budget = context.budget;
            match proof {
                GenericConformanceProof::Proven(evidence) if evidence.key() == proof_key => evidence,
                GenericConformanceProof::Proven(_) => return Err(E::SourceMismatch),
                terminal => return Err(E::SourceProof(terminal)),
            }
        };

        // Recursively validate any prerequisite header conformances under shared
        // budget, cancellation, exact census, proof-key identity, and cycle guard.
        let mut active_chain = BTreeSet::from([source_key.clone()]);
        Self::validate_prerequisite_header_chain(&prerequisite, snapshot, budget, cancellation, &mut active_chain, false)?;

        let requirement = &coordinate.requirement;
        if requirement.owner != proof_key.trait_ref.declaration
            || !snapshot
                .trait_surfaces
                .get(&requirement.owner)
                .is_some_and(|surface| surface.get(requirement).is_some())
        {
            return Err(E::MissingRequirement);
        }
        let selection = match &prerequisite {
            GenericConformanceEvidence::Exact(exact) => exact.requirements.get(requirement),
            GenericConformanceEvidence::Derived(derived) => derived.requirements().get(requirement),
            GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => None,
        }
        .ok_or(E::MissingRequirement)?;
        if !matches!(
            selection,
            RequirementSelectionTemplate::ConformanceCallable { .. }
                | RequirementSelectionTemplate::TraitDefault { .. }
                | RequirementSelectionTemplate::InherentCallable {
                    conditional_impl: None,
                    applicability: None,
                    ..
                }
        ) {
            return Err(E::UnsupportedRequirementSelection);
        }
        DiscoveryControl::new(budget, cancellation).poll().map_err(|stop| E::Layout(stop.into()))?;
        Ok(MaterializedEvidencedHeaderWitness {
            slot,
            source: source_evidence.clone(),
            selection: selection.clone(),
            prerequisite,
            requirement: requirement.clone(),
        })
    }

    // Only callers that rebuilt the canonical layout may enter this path.
    fn materialize_planned_exact_header_witness(
        coordinate: &HeaderWitnessCoordinate,
        slot: u16,
        snapshot: &crate::SemanticSnapshot,
        store: &mut TypeStore,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
    ) -> Result<MaterializedHeaderWitness, HeaderWitnessMaterializationError> {
        use crate::impls::RequirementSelectionTemplate;
        use crate::types::outcome::DiscoveryControl;
        use HeaderWitnessMaterializationError as E;
        let source_key = coordinate.header.source.clone();
        let implied_key = coordinate.header.instantiated.clone();
        let TypeTerm::Canonical(source_ty) = source_key.subject else {
            return Err(E::UnresolvedSource);
        };
        if store.contains_any_type_parameter(source_ty) || source_key.trait_ref.arguments.iter().any(|&arg| store.contains_any_type_parameter(arg)) {
            return Err(E::UnresolvedSource);
        }
        let proof = {
            // No lexical facts or caller-supplied proof memo can establish the
            // concrete source. Return the consumed budget even on failure.
            let mut context = ConformanceProofContext::new(
                None,
                Some(&snapshot.conformance_index),
                Some(&snapshot.conformance_witness_plans),
                Some(&snapshot.trait_surfaces),
                Some(&snapshot.declarations),
                Some(snapshot.hierarchy.as_ref()),
                Some(store),
            )
            .with_derived_rules(Some(&snapshot.derived_conformance_rules))
            .with_budget_and_cancellation(std::mem::take(budget), cancellation.clone());
            let proof = prove_conformance_with_context(&source_key, &mut context);
            *budget = context.budget;
            proof
        };
        let source = match proof {
            GenericConformanceProof::Proven(GenericConformanceEvidence::Exact(exact)) => exact,
            // A conditional source retains its premises on the derived
            // proof. Its inner head alone has no completed header census.
            // Entry planning transports the intact proof via Evidenced.
            GenericConformanceProof::Proven(_) => return Err(E::UnsupportedSourceEvidence),
            terminal => return Err(E::SourceProof(terminal)),
        };
        if source.conformance_key() != source_key {
            return Err(E::SourceMismatch);
        }
        let signature = snapshot
            .trait_surfaces
            .get(&source_key.trait_ref.declaration)
            .and_then(|surface| surface.generic_signature.as_ref())
            .ok_or(E::HeaderContractMismatch)?;
        if signature.constraints.len() != source.trait_header_contract.len() {
            return Err(E::HeaderContractMismatch);
        }
        // Independently instantiate the same current header for the concrete
        // source. This catches incomplete or incompatible specialization.
        let mut control = DiscoveryControl::new(budget, cancellation);
        for _ in signature.constraints.iter() {
            control.step().map_err(|stop| E::Layout(stop.into()))?;
        }
        let concrete_header = crate::traits::instantiate_trait_generic_contract(store, signature, source_ty, &source_key.trait_ref);
        let index = coordinate.header.constraint_index;
        let implied_constraint = GenericConstraint::Conforms {
            subject: implied_key.subject,
            trait_ref: implied_key.trait_ref,
        };
        if concrete_header.get(index) != Some(&implied_constraint) {
            return Err(E::HeaderContractMismatch);
        }
        let implied_constraint = Self::implementation_header_constraint(snapshot, store, &source, index, implied_constraint)?;
        let normalized = {
            let mut normalization = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::Exact {
                    conformance_index: &snapshot.conformance_index,
                    witness_plans: &snapshot.conformance_witness_plans,
                    trait_surfaces: &snapshot.trait_surfaces,
                    derived_rules: None,
                    declarations: &snapshot.declarations,
                    hierarchy: snapshot.hierarchy.as_ref(),
                },
                budget,
                cancellation,
            )
            .with_current_exact_evidence(source_ty, &source_key.trait_ref, &source.associated_types);
            crate::impls::normalize_exact_trait_contract_constraint(store, implied_constraint, &mut normalization).map_err(E::Normalization)?
        };
        if source.trait_header_contract.get(index) != Some(&normalized) {
            return Err(E::HeaderContractMismatch);
        }
        let GenericConstraint::Conforms { subject, trait_ref } = normalized else {
            return Err(E::HeaderContractMismatch);
        };
        let proof_key = GenericConformanceKey::new(subject, trait_ref);
        let proofs = source.trait_header_conformance_proofs.as_ref().ok_or(E::IncompletePrerequisiteCensus)?;
        let mut expected = BTreeSet::new();
        let mut control = DiscoveryControl::new(budget, cancellation);
        for constraint in source.trait_header_contract.iter() {
            control.step().map_err(|stop| E::Layout(stop.into()))?;
            if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
                expected.insert(GenericConformanceKey::new(subject.clone(), trait_ref.clone()));
            }
        }
        if expected.len() != proofs.len() {
            return Err(E::IncompletePrerequisiteCensus);
        }
        for (key, proof) in proofs.iter() {
            control.step().map_err(|stop| E::Layout(stop.into()))?;
            if !expected.contains(key) || proof.key() != *key {
                return Err(E::IncompletePrerequisiteCensus);
            }
        }
        let Some(GenericConformanceEvidence::Exact(prerequisite)) = proofs.get(&proof_key) else {
            return Err(E::UnsupportedPrerequisiteEvidence);
        };
        let mut active_chain = BTreeSet::from([source_key.clone()]);
        Self::validate_prerequisite_header_chain(
            &GenericConformanceEvidence::Exact(prerequisite.clone()),
            snapshot,
            budget,
            cancellation,
            &mut active_chain,
            true,
        )?;
        let requirement = &coordinate.requirement;
        if requirement.owner != proof_key.trait_ref.declaration
            || !snapshot
                .trait_surfaces
                .get(&requirement.owner)
                .is_some_and(|surface| surface.get(requirement).is_some())
        {
            return Err(E::MissingRequirement);
        }
        let selection = prerequisite.requirements.get(requirement).ok_or(E::MissingRequirement)?;
        if !matches!(
            selection,
            RequirementSelectionTemplate::ConformanceCallable { .. }
                | RequirementSelectionTemplate::TraitDefault { .. }
                | RequirementSelectionTemplate::InherentCallable {
                    conditional_impl: None,
                    applicability: None,
                    ..
                }
        ) {
            return Err(E::UnsupportedRequirementSelection);
        }
        DiscoveryControl::new(budget, cancellation).poll().map_err(|stop| E::Layout(stop.into()))?;
        Ok(MaterializedHeaderWitness {
            slot,
            source: source.clone(),
            prerequisite: prerequisite.clone(),
            requirement: requirement.clone(),
            selection: selection.clone(),
        })
    }

    fn validate_exact_header_contract_chain(
        exact: &crate::impls::ConformanceEvidence,
        snapshot: &crate::SemanticSnapshot,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
        active: &mut BTreeSet<GenericConformanceKey>,
        require_exact: bool,
    ) -> Result<(), HeaderWitnessMaterializationError> {
        use crate::types::outcome::DiscoveryControl;
        use HeaderWitnessMaterializationError as E;
        let has_conformance = exact
            .trait_header_contract
            .iter()
            .any(|constraint| matches!(constraint, GenericConstraint::Conforms { .. }));
        if !has_conformance {
            let empty_ok = if require_exact {
                exact.trait_header_conformance_proofs.as_ref().is_some_and(|proofs| proofs.is_empty())
            } else {
                exact.trait_header_conformance_proofs.as_ref().is_none_or(|proofs| proofs.is_empty())
            };
            if !empty_ok {
                return Err(E::IncompletePrerequisiteCensus);
            }
            return Ok(());
        }
        let proofs = exact.trait_header_conformance_proofs.as_ref().ok_or(E::IncompletePrerequisiteCensus)?;
        let mut expected = BTreeSet::new();
        {
            let mut control = DiscoveryControl::new(budget, cancellation);
            for constraint in exact.trait_header_contract.iter() {
                control.step().map_err(|stop| E::Layout(stop.into()))?;
                if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
                    expected.insert(GenericConformanceKey::new(subject.clone(), trait_ref.clone()));
                }
            }
            if expected.len() != proofs.len() {
                return Err(E::IncompletePrerequisiteCensus);
            }
            for (key, proof) in proofs.iter() {
                control.step().map_err(|stop| E::Layout(stop.into()))?;
                if !expected.contains(key) || proof.key() != *key {
                    return Err(E::IncompletePrerequisiteCensus);
                }
            }
        }
        for child in proofs.values() {
            if require_exact && !matches!(child, GenericConformanceEvidence::Exact(_)) {
                return Err(E::UnsupportedPrerequisiteEvidence);
            }
            Self::validate_prerequisite_header_chain(child, snapshot, budget, cancellation, active, require_exact)?;
        }
        Ok(())
    }

    fn validate_prerequisite_header_chain(
        evidence: &GenericConformanceEvidence,
        snapshot: &crate::SemanticSnapshot,
        budget: &mut QueryBudget,
        cancellation: &CancellationToken,
        active: &mut BTreeSet<GenericConformanceKey>,
        require_exact: bool,
    ) -> Result<(), HeaderWitnessMaterializationError> {
        use crate::types::outcome::DiscoveryControl;
        use HeaderWitnessMaterializationError as E;
        DiscoveryControl::new(budget, cancellation).step().map_err(|stop| E::Layout(stop.into()))?;
        let key = evidence.key();
        if !active.insert(key.clone()) {
            return Err(E::UnsupportedPrerequisiteEvidence);
        }
        let result = match evidence {
            GenericConformanceEvidence::Exact(exact) => {
                Self::validate_exact_header_contract_chain(exact, snapshot, budget, cancellation, active, require_exact)
            }
            GenericConformanceEvidence::Derived(derived) if !require_exact => match &derived.origin {
                DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                    Self::validate_exact_header_contract_chain(exact_source, snapshot, budget, cancellation, active, require_exact)
                }
                DerivedConformanceOrigin::GuardedRule { exact_trait_ref, .. } => {
                    let has_conformance = snapshot
                        .trait_surfaces
                        .get(&exact_trait_ref.declaration)
                        .map(|surface| {
                            surface.generic_signature.as_ref().is_some_and(|sig| {
                                sig.constraints
                                    .iter()
                                    .any(|constraint| matches!(constraint, GenericConstraint::Conforms { .. }))
                            })
                        })
                        .ok_or(E::UnsupportedPrerequisiteEvidence)?;
                    if has_conformance { Err(E::UnsupportedPrerequisiteEvidence) } else { Ok(()) }
                }
            },
            _ => Err(E::UnsupportedPrerequisiteEvidence),
        };
        active.remove(&key);
        result
    }

    pub fn assumed_conformance(&self, key: &GenericConformanceKey) -> Option<&AssumedConformanceEvidence> {
        self.conformances.get(key)
    }

    pub fn slot_for(&self, key: &GenericEvidenceSlotKey) -> Option<u16> {
        self.layout.slot_for(key)
    }

    /// Are two terms provably equivalent under lexical facts?
    pub fn are_equivalent(&self, left: &TypeTerm, right: &TypeTerm) -> GenericEquivalenceProof {
        if left == right {
            return GenericEquivalenceProof::Proven;
        }
        if let Some(equivs) = self.equivalences.get(left) {
            if equivs.contains(right) {
                return GenericEquivalenceProof::Proven;
            }
        }
        GenericEquivalenceProof::NotProven
    }

    /// Proves conservative structural congruence under lexical generic equality.
    ///
    /// This does not choose a representative for parameter-only equivalence
    /// classes. It only lifts already-proven equality through the same canonical
    /// type constructor, which is sufficient for source facts such as
    /// `A == B` to establish `F<A> == F<B>`.
    pub fn are_types_equivalent(&self, store: &TypeStore, left: TypeId, right: TypeId) -> GenericEquivalenceProof {
        if left == right || self.are_equivalent(&TypeTerm::Canonical(left), &TypeTerm::Canonical(right)).is_proven() {
            return GenericEquivalenceProof::Proven;
        }

        match (store.get(left), store.get(right)) {
            (
                crate::types::store::TypeData::Applied {
                    origin: left_origin,
                    arguments: left_arguments,
                },
                crate::types::store::TypeData::Applied {
                    origin: right_origin,
                    arguments: right_arguments,
                },
            ) if left_arguments.len() == right_arguments.len() && self.are_types_equivalent(store, *left_origin, *right_origin).is_proven() => {
                let arguments_equivalent = left_arguments.iter().zip(right_arguments.iter()).all(|(left, right)| match (left, right) {
                    (crate::types::store::StaticArgument::Term(left), crate::types::store::StaticArgument::Term(right)) => {
                        self.are_types_equivalent(store, *left, *right).is_proven()
                    }
                    (crate::types::store::StaticArgument::RecordRow(left), crate::types::store::StaticArgument::RecordRow(right)) => left == right,
                    (crate::types::store::StaticArgument::DynamicType, crate::types::store::StaticArgument::DynamicType) => true,
                    _ => false,
                });
                if arguments_equivalent {
                    GenericEquivalenceProof::Proven
                } else {
                    GenericEquivalenceProof::NotProven
                }
            }
            (
                crate::types::store::TypeData::ExactCase {
                    variant: left_variant,
                    enum_type: left_enum,
                },
                crate::types::store::TypeData::ExactCase {
                    variant: right_variant,
                    enum_type: right_enum,
                },
            ) if left_variant == right_variant && self.are_types_equivalent(store, *left_enum, *right_enum).is_proven() => GenericEquivalenceProof::Proven,
            _ => GenericEquivalenceProof::NotProven,
        }
    }

    /// Returns all terms provably equivalent to `start` in the lexical environment.
    pub fn equivalent_terms(&self, start: &TypeTerm) -> BTreeSet<TypeTerm> {
        self.equivalences.get(start).cloned().unwrap_or_default()
    }

    /// Refines canonical parameters from the existing equivalence components,
    /// then delegates projections to the canonical projection query. No inference
    /// or local-rigid identities are introduced by this operation.
    pub fn refine_type(
        &self,
        store: &mut TypeStore,
        ty: TypeId,
        context: &mut crate::types::projection::ProjectionNormalizationContext<'_>,
    ) -> GenericTypeRefinement {
        use crate::types::projection::ProjectionNormalizationResult as Outcome;
        use crate::types::store::TypeData;
        let mut substitution = TypeSubstitution::new();
        let mut ambiguous = Vec::new();
        for term in self.equivalences.keys() {
            let TypeTerm::Canonical(parameter_ty) = term else { continue };
            let TypeData::Parameter(parameter) = store.get(*parameter_ty) else { continue };
            let parameter = *parameter;
            let endpoints: Vec<_> = self.concrete_refinement(store, term).map(|ty| vec![ty]).unwrap_or_else(|| {
                self.equivalent_terms(term)
                    .into_iter()
                    .filter_map(|endpoint| {
                        let TypeTerm::Canonical(endpoint_ty) = endpoint else { return None };
                        (!matches!(store.get(endpoint_ty), TypeData::Parameter(_))).then_some(endpoint_ty)
                    })
                    .collect()
            });
            match endpoints.as_slice() {
                [endpoint] if self.are_equivalent(term, &TypeTerm::Canonical(*endpoint)).is_proven() => {
                    substitution.bind(parameter, *endpoint);
                }
                [] => {} // A parameter-only component has no concrete refinement.
                _ => ambiguous.push(parameter),
            }
        }
        let mut refined = ty;
        let mut seen = BTreeSet::new();
        loop {
            if context.cancel.is_cancelled() {
                return GenericTypeRefinement::Unavailable(Outcome::Cancelled);
            }
            if let Err(report) = context.budget.charge_step() {
                return GenericTypeRefinement::Unavailable(Outcome::BudgetExceeded(report));
            }
            if ambiguous.iter().any(|parameter| store.contains_type_parameter(refined, *parameter)) {
                return GenericTypeRefinement::Unavailable(Outcome::Unknown(UnknownReason::UnderconstrainedTypeVariable));
            }
            if !seen.insert(refined) || seen.len() > substitution.len() + 1 {
                return GenericTypeRefinement::Unavailable(Outcome::Recursive);
            }
            let next = substitution.apply(store, refined);
            if next == refined {
                break;
            }
            refined = next;
        }
        match crate::types::projection::normalize_type(store, refined, context) {
            Outcome::Normalized(normalized) if normalized == ty => GenericTypeRefinement::Known(ty),
            Outcome::Normalized(normalized) => GenericTypeRefinement::Refined(normalized),
            outcome => GenericTypeRefinement::Unavailable(outcome),
        }
    }

    /// Selects a unique concrete endpoint from a proven equivalence component.
    /// Projection callers must first establish their qualifying conformance.
    pub(crate) fn concrete_refinement(&self, store: &TypeStore, term: &TypeTerm) -> Option<TypeId> {
        use crate::types::store::TypeData;
        let endpoints: Vec<_> = self
            .equivalent_terms(term)
            .into_iter()
            .filter_map(|endpoint| {
                let TypeTerm::Canonical(ty) = endpoint else { return None };
                (!matches!(
                    store.get(ty),
                    TypeData::Parameter(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)
                ))
                .then_some(ty)
            })
            .collect();
        match endpoints.as_slice() {
            [ty] if self.are_equivalent(term, &TypeTerm::Canonical(*ty)).is_proven() => Some(*ty),
            _ => None,
        }
    }

    /// Does projection P have a unique lexical refinement?
    pub fn unique_refinement(&self, projection: &TypeTerm) -> Option<&TypeTerm> {
        self.refinements.get(projection)
    }
}

/// Structural capability context providing lower-level classification authority.
#[derive(Clone)]
pub struct StructuralConformanceContext<'a> {
    pub classifier: crate::structural::StructuralClassifier<'a>,
    pub ids: &'a crate::core_surface::identity::StructuralUniverseIds,
}

/// Global, context-independent propositions consumed while proving one root.
///
/// Lexical generic assumptions and branch-local proof facts are intentionally
/// excluded: only propositions that are independently meaningful semantic DB
/// roots belong here.
#[derive(Clone, Debug, Default)]
pub struct ConformanceProofObservationSink {
    /// Normalized identity of the outermost context-independent root.
    pub root: Option<GenericConformanceKey>,
    pub propositions: BTreeSet<GenericConformanceKey>,
    /// Direct global proof calls made while evaluating each proposition.
    pub edges: BTreeMap<GenericConformanceKey, BTreeSet<GenericConformanceKey>>,
}

/// Recursive proof session context owning memoization, cycle tracking,
/// query budget, cancellation, and semantic authorities.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ContextualProofReads {
    pub(crate) goals: BTreeSet<GenericConformanceKey>,
    pub(crate) discovery: BTreeSet<crate::impls::ConformanceDiscoveryKey>,
    pub(crate) trait_surfaces: BTreeSet<DeclarationId>,
    pub(crate) witness_plans: BTreeSet<crate::identity::ConformanceHeadId>,
    // The restricted projection memo cannot replay a path that entered a
    // different semantic engine or selected an exact witness.
    pub(crate) projection_replay_unsupported: bool,
}

impl ContextualProofReads {
    pub(crate) fn merge(&mut self, other: Self) {
        self.goals.extend(other.goals);
        self.discovery.extend(other.discovery);
        self.trait_surfaces.extend(other.trait_surfaces);
        self.witness_plans.extend(other.witness_plans);
        self.projection_replay_unsupported |= other.projection_replay_unsupported;
    }
}

pub struct ConformanceProofContext<'a> {
    pub lexical_evidence: Option<&'a GenericEvidenceEnvironment>,
    pub conformance_index: Option<&'a ConformanceIndex>,
    pub witness_plans: Option<&'a crate::impls::ConformanceWitnessPlans>,
    pub trait_surfaces: Option<&'a TraitSurfaceTable>,
    pub derived_rules: Option<&'a crate::derived_conformance::DerivedConformanceRuleIndex>,
    pub declarations: Option<&'a DeclarationTypeTable>,
    pub hierarchy: Option<&'a dyn TypeHierarchy>,
    pub store: Option<&'a mut TypeStore>,
    pub structural: Option<StructuralConformanceContext<'a>>,
    pub memo: BTreeMap<GenericConformanceKey, ProofMemoState>,
    pub stack: Vec<GenericConformanceKey>,
    pub observations: ConformanceProofObservationSink,
    /// Optional contextual read frontier. These keys describe attempted goals,
    /// not context-independent proof products or proof results.
    pub(crate) contextual_reads: Option<ContextualProofReads>,
    pub budget: QueryBudget,
    pub cancellation: CancellationToken,
    // Absolute entry coordinate, independent of whether an enclosing
    // relation owns the pair allowance.
    proof_depth_base: u64,
    preserve_relation_pairs: bool,
    pub(crate) relation_peak_depth: u16,
}

impl<'a> ConformanceProofContext<'a> {
    pub fn new(
        lexical_evidence: Option<&'a GenericEvidenceEnvironment>,
        conformance_index: Option<&'a ConformanceIndex>,
        witness_plans: Option<&'a crate::impls::ConformanceWitnessPlans>,
        trait_surfaces: Option<&'a TraitSurfaceTable>,
        declarations: Option<&'a DeclarationTypeTable>,
        hierarchy: Option<&'a dyn TypeHierarchy>,
        store: Option<&'a mut TypeStore>,
    ) -> Self {
        Self {
            lexical_evidence,
            conformance_index,
            witness_plans,
            trait_surfaces,
            derived_rules: None,
            declarations,
            hierarchy,
            store,
            structural: None,
            memo: BTreeMap::new(),
            stack: Vec::new(),
            observations: ConformanceProofObservationSink::default(),
            contextual_reads: None,
            budget: QueryBudget::default(),
            cancellation: CancellationToken::new(),
            proof_depth_base: 0,
            preserve_relation_pairs: false,
            relation_peak_depth: 0,
        }
    }

    pub fn with_derived_rules(mut self, derived_rules: Option<&'a crate::derived_conformance::DerivedConformanceRuleIndex>) -> Self {
        self.derived_rules = derived_rules;
        self
    }

    pub fn with_structural(mut self, structural: Option<StructuralConformanceContext<'a>>) -> Self {
        self.structural = structural;
        self
    }

    pub(crate) fn with_enclosing_relation_depth(self, depth: u16) -> Self {
        self.with_proof_depth(u64::from(depth), true)
    }

    pub(crate) fn with_proof_depth(mut self, depth: u64, preserve_relation_pairs: bool) -> Self {
        self.proof_depth_base = depth;
        self.preserve_relation_pairs = preserve_relation_pairs;
        self
    }

    pub fn with_budget_and_cancellation(mut self, budget: QueryBudget, cancellation: CancellationToken) -> Self {
        self.budget = budget;
        self.cancellation = cancellation;
        self
    }
}

pub fn substitute_type_term(term: &TypeTerm, subst: &TypeSubstitution, store: &mut TypeStore) -> TypeTerm {
    match term {
        TypeTerm::Canonical(ty) => TypeTerm::Canonical(subst.apply(store, *ty)),
        TypeTerm::SelfType(s) => TypeTerm::SelfType(s.clone()),
        TypeTerm::Infer(i) => TypeTerm::Infer(*i),
    }
}

pub fn substitute_trait_ref(trait_ref: &TraitRef, subst: &TypeSubstitution, store: &mut TypeStore) -> TraitRef {
    let args: Vec<TypeId> = trait_ref.arguments.iter().map(|&arg| subst.apply(store, arg)).collect();
    TraitRef::new(trait_ref.declaration.clone(), args)
}

pub fn substitute_generic_constraint(constraint: &GenericConstraint, subst: &TypeSubstitution, store: &mut TypeStore) -> GenericConstraint {
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => GenericConstraint::Conforms {
            subject: substitute_type_term(subject, subst, store),
            trait_ref: substitute_trait_ref(trait_ref, subst, store),
        },
        GenericConstraint::Equivalent { left, right } => GenericConstraint::Equivalent {
            left: substitute_type_term(left, subst, store),
            right: substitute_type_term(right, subst, store),
        },
        GenericConstraint::Subtype { lower, upper } => GenericConstraint::Subtype {
            lower: substitute_type_term(lower, subst, store),
            upper: substitute_type_term(upper, subst, store),
        },
    }
}

fn normalize_term_in_context(term: &TypeTerm, context: &mut ConformanceProofContext) -> Result<TypeTerm, GenericEquivalenceProof> {
    match term {
        TypeTerm::Canonical(ty) => {
            let ty = *ty;
            let Some(surfaces) = context.trait_surfaces else {
                return Ok(TypeTerm::Canonical(ty));
            };
            let Some(decls) = context.declarations else {
                return Ok(TypeTerm::Canonical(ty));
            };
            let Some(hier) = context.hierarchy else {
                return Ok(TypeTerm::Canonical(ty));
            };
            let mode = if let Some(env) = context.lexical_evidence {
                crate::types::ProjectionNormalizationMode::Generic {
                    evidence: env,
                    conformance_index: context.conformance_index,
                    witness_plans: context.witness_plans,
                    trait_surfaces: surfaces,
                    derived_rules: context.derived_rules,
                    declarations: decls,
                    hierarchy: hier,
                }
            } else if let (Some(index), Some(plans)) = (context.conformance_index, context.witness_plans) {
                crate::types::ProjectionNormalizationMode::Exact {
                    conformance_index: index,
                    witness_plans: plans,
                    trait_surfaces: surfaces,
                    derived_rules: context.derived_rules,
                    declarations: decls,
                    hierarchy: hier,
                }
            } else {
                return Ok(TypeTerm::Canonical(ty));
            };

            let Some(store) = context.store.as_deref_mut() else {
                return Ok(TypeTerm::Canonical(ty));
            };

            if let Some(reads) = context.contextual_reads.as_mut()
                && !matches!(store.get(ty), crate::types::store::TypeData::Parameter(_))
            {
                reads.projection_replay_unsupported = true;
            }
            let mut norm_ctx = crate::types::ProjectionNormalizationContext::new(mode, &mut context.budget, &context.cancellation)
                .with_proof_depth(context.proof_depth_base + context.stack.len() as u64, context.preserve_relation_pairs);
            let normalized = crate::types::normalize_type(store, ty, &mut norm_ctx);
            context.relation_peak_depth = context.relation_peak_depth.max(norm_ctx.peak_depth);
            match normalized {
                crate::types::ProjectionNormalizationResult::Normalized(norm_ty) | crate::types::ProjectionNormalizationResult::Symbolic(norm_ty) => {
                    Ok(TypeTerm::Canonical(norm_ty))
                }
                crate::types::ProjectionNormalizationResult::Recursive => Err(GenericEquivalenceProof::Recursive),
                crate::types::ProjectionNormalizationResult::Blocked(reason) => Err(GenericEquivalenceProof::Blocked(reason)),
                crate::types::ProjectionNormalizationResult::Dynamic(obligation) => Err(GenericEquivalenceProof::Dynamic(obligation)),
                crate::types::ProjectionNormalizationResult::Cancelled => Err(GenericEquivalenceProof::Cancelled),
                crate::types::ProjectionNormalizationResult::BudgetExceeded(report) => Err(GenericEquivalenceProof::BudgetExceeded(report)),
                crate::types::ProjectionNormalizationResult::InternalFailure(msg) => Err(GenericEquivalenceProof::InternalFailure(msg)),
                crate::types::ProjectionNormalizationResult::Incomplete
                | crate::types::ProjectionNormalizationResult::Unknown(_)
                | crate::types::ProjectionNormalizationResult::Ambiguous(_) => Ok(TypeTerm::Canonical(ty)),
            }
        }
        other => Ok(other.clone()),
    }
}

/// Instantiate one checked lexical source without requiring unrelated trait
/// surfaces. The caller must authenticate direct lexical source authority.
/// The entry planner subsequently admits every implied surface and allocates
/// slots, while dispatch discovery can inspect only matching subjects.
pub(crate) fn instantiate_header_coordinates(
    source: &GenericConformanceKey,
    surface: &crate::traits::TraitSurface,
    store: &mut TypeStore,
    control: &mut crate::types::outcome::DiscoveryControl<'_>,
) -> Result<Vec<HeaderConformanceCoordinate>, HeaderWitnessLayoutError> {
    use HeaderWitnessLayoutError as E;
    control.poll()?;
    if surface.declaration != source.trait_ref.declaration {
        return Err(E::MissingSurface(source.trait_ref.declaration.clone()));
    }
    let arity = surface.generic_signature.as_ref().map_or(0, |signature| signature.parameters.len());
    if source.trait_ref.arguments.len() != arity {
        return Err(E::InvalidTraitArity(source.clone()));
    }
    let Some(signature) = &surface.generic_signature else {
        return Ok(Vec::new());
    };
    if matches!(source.subject, TypeTerm::Infer(_)) && !signature.constraints.is_empty() {
        return Err(E::UnresolvedSubject(source.clone()));
    }
    for _ in signature.constraints.iter() {
        control.step()?;
    }
    let mut headers = Vec::new();
    for (constraint_index, constraint) in crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &source.subject, &source.trait_ref)
        .into_iter()
        .enumerate()
    {
        let GenericConstraint::Conforms { subject, trait_ref } = constraint else {
            continue;
        };
        let instantiated = GenericConformanceKey::new(subject, trait_ref);
        if matches!(instantiated.subject, TypeTerm::Infer(_)) {
            return Err(E::UnresolvedSubject(instantiated));
        }
        headers.push(HeaderConformanceCoordinate {
            source: source.clone(),
            constraint_index,
            instantiated,
        });
    }
    control.poll()?;
    Ok(headers)
}

/// Specialize both propositions without changing the declared header ordinal.
fn specialize_header_coordinate(
    coordinate: &HeaderWitnessCoordinate,
    substitution: &TypeSubstitution,
    self_binding: Option<(&DeclarationId, &TypeTerm)>,
    declarations: Option<&crate::DeclarationTypeTable>,
    store: &mut TypeStore,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> Result<HeaderWitnessCoordinate, HeaderWitnessMaterializationError> {
    use crate::types::outcome::DiscoveryControl;
    use crate::types::substitution::ControlledSubstitutionError;
    use HeaderWitnessMaterializationError as E;
    let mut specialize = |key: &GenericConformanceKey| {
        let constraint = GenericConstraint::Conforms {
            subject: key.subject.clone(),
            trait_ref: key.trait_ref.clone(),
        };
        let specialized = try_substitute_generic_constraint(&constraint, substitution, store, &mut DiscoveryControl::new(budget, cancellation), 0, &mut 0)
            .map_err(|error| match error {
                ControlledSubstitutionError::Formation(error) => E::Substitution(error),
                ControlledSubstitutionError::Stopped(stop) => E::Layout(stop.into()),
            })?;
        let GenericConstraint::Conforms { subject, trait_ref } = specialized else {
            unreachable!()
        };
        let (subject, trait_ref) = if let Some((owner, receiver_term)) = self_binding {
            let subject = match subject {
                TypeTerm::SelfType(term) if &term.owner == owner => receiver_term.clone(),
                TypeTerm::Canonical(ty) => match (receiver_term, declarations) {
                    (TypeTerm::Canonical(receiver_ty), Some(decls)) => {
                        TypeTerm::Canonical(crate::types::substitution::specialize_self_type(store, decls, *receiver_ty, ty))
                    }
                    _ => TypeTerm::Canonical(ty),
                },
                other => other,
            };
            let trait_ref = match (receiver_term, declarations) {
                (TypeTerm::Canonical(receiver_ty), Some(decls)) => {
                    let args: Vec<TypeId> = trait_ref
                        .arguments
                        .iter()
                        .map(|&arg| crate::types::substitution::specialize_self_type(store, decls, *receiver_ty, arg))
                        .collect();
                    TraitRef::new(trait_ref.declaration.clone(), args)
                }
                _ => trait_ref,
            };
            (subject, trait_ref)
        } else {
            (subject, trait_ref)
        };
        // Call specialization represents an owner-relative `Self` argument
        // as the canonical TypeStore node, while lexical trait-default
        // authority represents the same subject as `TypeTerm::SelfType`.
        // Header forwarding authenticates complete coordinates, so normalize
        // only this lossless representation boundary before coordinate
        // comparison. This is identity normalization, not an equality proof.
        let subject = match subject {
            TypeTerm::Canonical(ty) => match store.get(ty) {
                crate::types::store::TypeData::SelfType(term) => TypeTerm::SelfType(term.clone()),
                _ => TypeTerm::Canonical(ty),
            },
            other => other,
        };
        Ok::<_, E>(GenericConformanceKey::new(subject, trait_ref))
    };
    Ok(HeaderWitnessCoordinate {
        header: HeaderConformanceCoordinate {
            source: specialize(&coordinate.header.source)?,
            constraint_index: coordinate.header.constraint_index,
            instantiated: specialize(&coordinate.header.instantiated)?,
        },
        requirement: coordinate.requirement.clone(),
    })
}

/// Evaluates a generic obligation constraint under the current proof session.
fn try_substitute_generic_constraint(
    constraint: &GenericConstraint,
    substitution: &TypeSubstitution,
    store: &mut TypeStore,
    control: &mut crate::types::outcome::DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<GenericConstraint, crate::types::substitution::ControlledSubstitutionError> {
    let mut term = |store: &mut TypeStore, term: &TypeTerm| -> Result<TypeTerm, crate::types::substitution::ControlledSubstitutionError> {
        match term {
            TypeTerm::Canonical(ty) => Ok(TypeTerm::Canonical(substitution.try_apply_controlled(store, *ty, control, depth, peak)?)),
            other => Ok(other.clone()),
        }
    };
    Ok(match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => GenericConstraint::Conforms {
            subject: term(store, subject)?,
            trait_ref: TraitRef::new(
                trait_ref.declaration.clone(),
                trait_ref
                    .arguments
                    .iter()
                    .map(|&arg| substitution.try_apply_controlled(store, arg, control, depth, peak))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        },
        GenericConstraint::Equivalent { left, right } => GenericConstraint::Equivalent {
            left: term(store, left)?,
            right: term(store, right)?,
        },
        GenericConstraint::Subtype { lower, upper } => GenericConstraint::Subtype {
            lower: term(store, lower)?,
            upper: term(store, upper)?,
        },
    })
}

pub fn prove_constraint(constraint: &GenericConstraint, substitution: &TypeSubstitution, context: &mut ConformanceProofContext) -> GenericObligationProof {
    let depth = context.proof_depth_base + context.stack.len() as u64;
    // Even a lexical/identity shortcut is an entered obligation and may not
    // bypass cancellation or the absolute cross-engine depth bound.
    let stop = if context.cancellation.is_cancelled() {
        Some(GenericConformanceProof::Cancelled)
    } else if depth > u64::from(context.budget.max_type_depth) {
        Some(GenericConformanceProof::BudgetExceeded(BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            context.budget.max_type_depth.into(),
            depth,
        )))
    } else {
        context.relation_peak_depth = context.relation_peak_depth.max(depth as u16);
        None
    };
    if let Some(stop) = stop {
        return match (constraint, stop) {
            (GenericConstraint::Conforms { .. }, stop) => GenericObligationProof::Conformance(stop),
            (GenericConstraint::Equivalent { .. }, GenericConformanceProof::Cancelled) => {
                GenericObligationProof::Equivalent(GenericEquivalenceProof::Cancelled)
            }
            (GenericConstraint::Equivalent { .. }, GenericConformanceProof::BudgetExceeded(report)) => {
                GenericObligationProof::Equivalent(GenericEquivalenceProof::BudgetExceeded(report))
            }
            (GenericConstraint::Subtype { .. }, GenericConformanceProof::Cancelled) => GenericObligationProof::Subtype(RelationOutcome::Cancelled),
            (GenericConstraint::Subtype { .. }, GenericConformanceProof::BudgetExceeded(report)) => {
                GenericObligationProof::Subtype(RelationOutcome::BudgetExceeded(report))
            }
            _ => unreachable!("constraint entry stop is cancellation or depth exhaustion"),
        };
    }
    let subst_constraint = if let Some(store) = context.store.as_deref_mut() {
        use crate::types::outcome::{DiscoveryControl, DiscoveryStop};
        use crate::types::substitution::ControlledSubstitutionError;
        match try_substitute_generic_constraint(
            constraint,
            substitution,
            store,
            &mut DiscoveryControl::new(&mut context.budget, &context.cancellation),
            depth,
            &mut context.relation_peak_depth,
        ) {
            Ok(constraint) => constraint,
            Err(error) => {
                let stop = match error {
                    ControlledSubstitutionError::Formation(error) => {
                        DiscoveryStop::InternalFailure(format!("generic obligation specialization failed: {error}"))
                    }
                    ControlledSubstitutionError::Stopped(stop) => stop,
                };
                return match constraint {
                    GenericConstraint::Conforms { .. } => GenericObligationProof::Conformance(stop.into()),
                    GenericConstraint::Equivalent { .. } => GenericObligationProof::Equivalent(stop.into()),
                    GenericConstraint::Subtype { .. } => GenericObligationProof::Subtype(match stop {
                        DiscoveryStop::Cancelled => RelationOutcome::Cancelled,
                        DiscoveryStop::BudgetExceeded(report) => RelationOutcome::BudgetExceeded(report),
                        DiscoveryStop::InternalFailure(message) => RelationOutcome::InternalFailure(message),
                    }),
                };
            }
        }
    } else {
        constraint.clone()
    };

    if let Some(reads) = context.contextual_reads.as_mut()
        && !matches!(&subst_constraint, GenericConstraint::Conforms { .. })
    {
        reads.projection_replay_unsupported = true;
    }
    match subst_constraint {
        GenericConstraint::Conforms { subject, trait_ref } => {
            let normalized_subject = match normalize_term_in_context(&subject, context) {
                Ok(term) => term,
                Err(proof) => return GenericObligationProof::Conformance(map_equivalence_proof_to_conformance_proof(proof)),
            };
            let key = GenericConformanceKey::new(normalized_subject, trait_ref);
            let proof = prove_conformance_with_context(&key, context);
            GenericObligationProof::Conformance(proof)
        }
        GenericConstraint::Equivalent { left, right } => {
            let left = match normalize_term_in_context(&left, context) {
                Ok(term) => term,
                Err(proof) => return GenericObligationProof::Equivalent(proof),
            };
            let right = match normalize_term_in_context(&right, context) {
                Ok(term) => term,
                Err(proof) => return GenericObligationProof::Equivalent(proof),
            };

            if left == right {
                return GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven);
            }
            GenericObligationProof::Equivalent(lexical_header_equivalence(&left, &right, context))
        }
        GenericConstraint::Subtype { lower, upper } => {
            let lower = match normalize_term_in_context(&lower, context) {
                Ok(term) => term,
                Err(GenericEquivalenceProof::Recursive) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Blocked(BlockReason::RecursiveFixpoint));
                }
                Err(GenericEquivalenceProof::Blocked(reason)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Blocked(reason));
                }
                Err(GenericEquivalenceProof::Dynamic(obligation)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::DynamicBoundary(obligation));
                }
                Err(GenericEquivalenceProof::Cancelled) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Cancelled);
                }
                Err(GenericEquivalenceProof::BudgetExceeded(report)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::BudgetExceeded(report));
                }
                Err(GenericEquivalenceProof::InternalFailure(msg)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::InternalFailure(msg.to_string()));
                }
                Err(_) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Blocked(BlockReason::UnknownType(
                        crate::types::evidence::UnknownReason::InferenceBlocked,
                    )));
                }
            };
            let upper = match normalize_term_in_context(&upper, context) {
                Ok(term) => term,
                Err(GenericEquivalenceProof::Recursive) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Blocked(BlockReason::RecursiveFixpoint));
                }
                Err(GenericEquivalenceProof::Blocked(reason)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Blocked(reason));
                }
                Err(GenericEquivalenceProof::Dynamic(obligation)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::DynamicBoundary(obligation));
                }
                Err(GenericEquivalenceProof::Cancelled) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Cancelled);
                }
                Err(GenericEquivalenceProof::BudgetExceeded(report)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::BudgetExceeded(report));
                }
                Err(GenericEquivalenceProof::InternalFailure(msg)) => {
                    return GenericObligationProof::Subtype(RelationOutcome::InternalFailure(msg.to_string()));
                }
                Err(_) => {
                    return GenericObligationProof::Subtype(RelationOutcome::Blocked(BlockReason::UnknownType(
                        crate::types::evidence::UnknownReason::InferenceBlocked,
                    )));
                }
            };

            if lower == upper {
                return GenericObligationProof::Subtype(RelationOutcome::proven(()));
            }
            // Lexical subtype obligations are assumptions, just like lexical
            // equality and conformance obligations.  A reverse relation is not
            // implied by an assumption in the forward direction.
            if let Some(environment) = context.lexical_evidence {
                let assumed = environment.constraints().iter().any(|constraint| match constraint {
                    GenericConstraint::Subtype {
                        lower: assumed_lower,
                        upper: assumed_upper,
                    } => environment.are_equivalent(assumed_lower, &lower).is_proven() && environment.are_equivalent(assumed_upper, &upper).is_proven(),
                    _ => false,
                });
                if assumed {
                    return GenericObligationProof::Subtype(RelationOutcome::proven(()));
                }
            }
            match (&lower, &upper) {
                (TypeTerm::Canonical(sub_ty), TypeTerm::Canonical(sup_ty)) => {
                    let sub_ty = *sub_ty;
                    let sup_ty = *sup_ty;
                    if let (Some(hierarchy), Some(store)) = (context.hierarchy, context.store.as_deref_mut()) {
                        let depth = context.proof_depth_base + context.stack.len() as u64;
                        // Independent subtype judgments retain the existing
                        // per-relation pair reset; nested judgments do not.
                        if !context.preserve_relation_pairs {
                            context.budget.begin_relation_query();
                        }
                        let outcome = crate::types::relation::check_subtype_nested(
                            store,
                            hierarchy,
                            sub_ty,
                            sup_ty,
                            &mut context.budget,
                            &context.cancellation,
                            depth as u16,
                            &mut context.relation_peak_depth,
                        );
                        GenericObligationProof::Subtype(outcome)
                    } else {
                        GenericObligationProof::Subtype(RelationOutcome::InternalFailure("hierarchy or store is unavailable".into()))
                    }
                }
                _ => GenericObligationProof::Subtype(RelationOutcome::Blocked(BlockReason::UnknownType(
                    crate::types::evidence::UnknownReason::UnderconstrainedTypeVariable,
                ))),
            }
        }
    }
}

fn map_conformance_resolution_to_proof(res: ConformanceResolution) -> GenericConformanceProof {
    match res {
        // A raw exact witness is not a complete generic proof until its
        // instantiated trait-header obligations have been discharged by the
        // active proof session.
        ConformanceResolution::Proven(_) => {
            GenericConformanceProof::InternalFailure("raw exact conformance witness bypassed trait-header proof publication".into())
        }
        ConformanceResolution::NotDeclared => GenericConformanceProof::Missing,
        ConformanceResolution::InvalidSource(impl_id) | ConformanceResolution::Incomplete(impl_id) => GenericConformanceProof::Incomplete(impl_id),
        ConformanceResolution::CoherenceConflict(impls) => GenericConformanceProof::CoherenceConflict(impls),
        ConformanceResolution::Unknown(reason) => GenericConformanceProof::Unknown(reason),
        ConformanceResolution::Blocked(reason) => GenericConformanceProof::Blocked(reason),
        ConformanceResolution::Dynamic(obligation) => GenericConformanceProof::Dynamic(obligation),
        ConformanceResolution::Cancelled => GenericConformanceProof::Cancelled,
        ConformanceResolution::BudgetExceeded(report) => GenericConformanceProof::BudgetExceeded(report),
        ConformanceResolution::InternalFailure(msg) => GenericConformanceProof::InternalFailure(msg),
    }
}

/// Prove a conjunction of required constraints. Missing excludes the
/// candidate, while an epistemic failure remains provisional until every
/// remaining conjunct has been examined or a decisive failure occurs.
pub(crate) fn prove_constraint_conjunction(
    constraints: &[GenericConstraint],
    substitution: &TypeSubstitution,
    context: &mut ConformanceProofContext<'_>,
) -> Result<Vec<NestedGenericEvidence>, GenericConformanceProof> {
    let mut evidence = Vec::with_capacity(constraints.len());
    let mut unresolved = Vec::new();
    for constraint in constraints {
        let proof = prove_constraint(constraint, substitution, context);
        let failure = match proof {
            GenericObligationProof::Conformance(GenericConformanceProof::Proven(proof)) => {
                evidence.push(NestedGenericEvidence::Conformance(proof));
                continue;
            }
            GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven) => {
                evidence.push(NestedGenericEvidence::Equivalent);
                continue;
            }
            GenericObligationProof::Subtype(outcome) if outcome.is_proven() => {
                evidence.push(NestedGenericEvidence::Subtype);
                continue;
            }
            GenericObligationProof::Conformance(failure) => failure,
            GenericObligationProof::Equivalent(failure) => map_equivalence_proof_to_conformance_proof(failure),
            GenericObligationProof::Subtype(outcome) => map_subtype_outcome_to_conformance_proof(outcome),
        };
        // A legacy blocked exhaustion is also an operational terminal.
        let failure = match failure {
            GenericConformanceProof::Blocked(BlockReason::BudgetExceeded(report)) => GenericConformanceProof::BudgetExceeded(report),
            other => other,
        };
        if matches!(
            failure,
            GenericConformanceProof::Missing
                | GenericConformanceProof::Cancelled
                | GenericConformanceProof::BudgetExceeded(_)
                | GenericConformanceProof::InternalFailure(_)
        ) {
            return Err(failure);
        }
        unresolved.push(failure);
    }
    if context.cancellation.is_cancelled() {
        return Err(GenericConformanceProof::Cancelled);
    }
    if unresolved.is_empty() {
        Ok(evidence)
    } else {
        Err(classify_conformance_candidates(Vec::new(), Vec::new(), &unresolved, &context.cancellation))
    }
}

fn prove_exact_trait_header_contract(
    evidence: &ConformanceEvidence,
    context: &mut ConformanceProofContext<'_>,
) -> Result<BTreeMap<GenericConformanceKey, GenericConformanceEvidence>, GenericConformanceProof> {
    let caller_evidence = context.lexical_evidence;
    // An unconditional source conformance must establish its own trait
    // contract. A caller's unrelated lexical assumptions cannot repair it.
    context.lexical_evidence = None;
    let result = (|| {
        let empty_substitution = TypeSubstitution::new();
        let proofs = prove_constraint_conjunction(&evidence.trait_header_contract, &empty_substitution, context)?;
        let mut conformance_proofs = BTreeMap::new();
        for (obligation, proof) in evidence.trait_header_contract.iter().zip(proofs) {
            if let (GenericConstraint::Conforms { subject, trait_ref }, NestedGenericEvidence::Conformance(proof)) = (obligation, proof) {
                conformance_proofs.insert(GenericConformanceKey::new(subject.clone(), trait_ref.clone()), proof);
            }
        }
        Ok(conformance_proofs)
    })();
    context.lexical_evidence = caller_evidence;
    result
}

fn complete_exact_conformance_evidence(evidence: Arc<ConformanceEvidence>, context: &mut ConformanceProofContext<'_>) -> GenericConformanceProof {
    let trait_header_conformance_proofs = match prove_exact_trait_header_contract(&evidence, context) {
        Ok(proofs) => proofs,
        Err(proof) => return proof,
    };
    let mut completed = (*evidence).clone();
    completed.trait_header_conformance_proofs = Some(trait_header_conformance_proofs.into());
    GenericConformanceProof::Proven(GenericConformanceEvidence::Exact(Arc::new(completed)))
}

fn map_equivalence_proof_to_conformance_proof(proof: GenericEquivalenceProof) -> GenericConformanceProof {
    match proof {
        GenericEquivalenceProof::Proven => unreachable!(),
        // This equivalence engine establishes equality, not inequality.
        // Lack of an equality proof cannot exclude a competing candidate.
        GenericEquivalenceProof::NotProven => GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked)),
        GenericEquivalenceProof::Ambiguous => GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceAmbiguous)),
        GenericEquivalenceProof::Blocked(reason) => GenericConformanceProof::Blocked(reason),
        GenericEquivalenceProof::Dynamic(obligation) => GenericConformanceProof::Dynamic(obligation),
        GenericEquivalenceProof::Recursive => GenericConformanceProof::Blocked(BlockReason::RecursiveFixpoint),
        GenericEquivalenceProof::Cancelled => GenericConformanceProof::Cancelled,
        GenericEquivalenceProof::BudgetExceeded(report) => GenericConformanceProof::BudgetExceeded(report),
        GenericEquivalenceProof::InternalFailure(msg) => GenericConformanceProof::InternalFailure(msg),
    }
}

fn map_subtype_outcome_to_conformance_proof(outcome: RelationOutcome<()>) -> GenericConformanceProof {
    match outcome.normalize_refutation() {
        RelationOutcome::Proven { .. } => unreachable!(),
        RelationOutcome::Refuted(_) => GenericConformanceProof::Missing,
        RelationOutcome::DynamicBoundary(obligation) => GenericConformanceProof::Dynamic(obligation),
        RelationOutcome::Blocked(reason) => GenericConformanceProof::Blocked(reason),
        RelationOutcome::Cancelled => GenericConformanceProof::Cancelled,
        RelationOutcome::BudgetExceeded(report) => GenericConformanceProof::BudgetExceeded(report),
        RelationOutcome::InternalFailure(msg) => GenericConformanceProof::InternalFailure(msg.into_boxed_str()),
    }
}

/// Lexical implication is an existential search over assumed propositions,
/// not a nominal witness uniqueness judgment. An unresolved implication
/// prevents a negative judgment but is not a competing concrete witness.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LexicalMatch {
    Proven,
    Distinct,
    Unresolved,
}

impl LexicalMatch {
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Distinct, _) | (_, Self::Distinct) => Self::Distinct,
            (Self::Proven, Self::Proven) => Self::Proven,
            _ => Self::Unresolved,
        }
    }
}

fn lexical_term_match(env: &GenericEvidenceEnvironment, store: Option<&TypeStore>, left: &TypeTerm, right: &TypeTerm) -> LexicalMatch {
    if env.are_equivalent(left, right).is_proven() {
        return LexicalMatch::Proven;
    }
    if let (Some(store), TypeTerm::Canonical(left), TypeTerm::Canonical(right)) = (store, left, right)
        && crate::impls::type_terms_definitively_distinct(store, *left, *right)
    {
        return LexicalMatch::Distinct;
    }
    LexicalMatch::Unresolved
}

/// The source subject of an assumed proposition is rigid, not a pattern
/// binder. A bare lexical parameter cannot contribute a witness to a closed
/// nominal request without an established equality. This excludes only the
/// implication route, not the semantic possibility of future specialization.
/// A requested open subject, or a source projection requiring normalization,
/// still retains uncertainty.
fn lexical_subject_match(env: &GenericEvidenceEnvironment, store: Option<&TypeStore>, assumed: &TypeTerm, requested: &TypeTerm) -> LexicalMatch {
    let comparison = lexical_term_match(env, store, assumed, requested);
    if comparison == LexicalMatch::Unresolved
        && let (Some(store), TypeTerm::Canonical(source), TypeTerm::Canonical(target)) = (store, assumed, requested)
        && matches!(store.get(*source), crate::types::store::TypeData::Parameter(_))
        && matches!(store.get(*target), crate::types::store::TypeData::Nominal { .. })
    {
        return LexicalMatch::Distinct;
    }
    comparison
}

fn lexical_trait_match(store: Option<&TypeStore>, left: &TraitRef, right: &TraitRef) -> LexicalMatch {
    if left == right {
        LexicalMatch::Proven
    } else if left.declaration != right.declaration
        || left.arguments.len() != right.arguments.len()
        || store.is_some_and(|store| crate::impls::trait_applications_definitively_distinct(store, left, right))
    {
        LexicalMatch::Distinct
    } else {
        // Do not manufacture a new executable assumed witness by rewriting
        // its trait arguments. Argument normalization is a separate boundary.
        LexicalMatch::Unresolved
    }
}

fn retain_lexical_block(block: &mut Option<BlockReason>, reason: BlockReason) {
    *block = Some(match block.take() {
        Some(previous) => previous.join(reason),
        None => reason,
    });
}

impl From<crate::types::outcome::DiscoveryStop> for GenericConformanceProof {
    fn from(stop: crate::types::outcome::DiscoveryStop) -> Self {
        use crate::types::outcome::DiscoveryStop;
        match stop {
            DiscoveryStop::Cancelled => Self::Cancelled,
            DiscoveryStop::BudgetExceeded(report) => Self::BudgetExceeded(report),
            DiscoveryStop::InternalFailure(message) => Self::InternalFailure(message.into_boxed_str()),
        }
    }
}

impl From<crate::types::outcome::DiscoveryStop> for GenericEquivalenceProof {
    fn from(stop: crate::types::outcome::DiscoveryStop) -> Self {
        use crate::types::outcome::DiscoveryStop;
        match stop {
            DiscoveryStop::Cancelled => Self::Cancelled,
            DiscoveryStop::BudgetExceeded(report) => Self::BudgetExceeded(report),
            DiscoveryStop::InternalFailure(message) => Self::InternalFailure(message.into_boxed_str()),
        }
    }
}

/// The source assumption is not necessarily a witness for the requested
/// proposition. In particular, a trait header can constrain a different
/// subject. Preserve the instantiated header coordinate instead of conflating
/// that implication with direct evidence or supertrait inheritance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum LexicalConformanceImplication {
    Direct {
        source: AssumedConformanceEvidence,
    },
    Supertrait {
        source: AssumedConformanceEvidence,
        instantiated: GenericConformanceKey,
    },
    Header {
        source: AssumedConformanceEvidence,
        coordinate: HeaderConformanceCoordinate,
    },
}

impl LexicalConformanceImplication {
    /// Publish the exact implied proposition without inventing direct
    /// executable authority. Direct and supertrait behavior is unchanged.
    fn into_assumed(self) -> Result<AssumedConformanceEvidence, GenericConformanceProof> {
        match self {
            Self::Direct { source } | Self::Supertrait { source, .. } => Ok(source),
            Self::Header { source, coordinate } => {
                let source = match source.origin {
                    AssumedConformanceOrigin::GenericParameter { owner } => HeaderAssumptionSource::GenericParameter { owner },
                    AssumedConformanceOrigin::ProofCondition { expression } => HeaderAssumptionSource::ProofCondition { expression },
                    AssumedConformanceOrigin::Packed | AssumedConformanceOrigin::Header { .. } => {
                        return Err(GenericConformanceProof::InternalFailure(
                            "header implication source must be a direct lexical assumption".into(),
                        ));
                    }
                };
                Ok(AssumedConformanceEvidence {
                    key: coordinate.instantiated.clone(),
                    origin: AssumedConformanceOrigin::Header {
                        coordinate: Arc::new(coordinate),
                        source,
                    },
                })
            }
        }
    }
}

pub(crate) fn lexical_conformance_implication(
    key: &GenericConformanceKey,
    context: &mut ConformanceProofContext,
) -> Result<Option<LexicalConformanceImplication>, GenericConformanceProof> {
    use crate::types::outcome::DiscoveryControl;
    let Some(env) = context.lexical_evidence else { return Ok(None) };
    let depth = context.proof_depth_base + context.stack.len() as u64;
    let mut control = DiscoveryControl::new(&mut context.budget, &context.cancellation);
    control.poll()?;
    if let Some(assumed) = env.assumed_conformance(key) {
        return Ok(Some(LexicalConformanceImplication::Direct { source: assumed.clone() }));
    }
    for equiv_subject in env.equivalent_terms(&key.subject) {
        control.step()?;
        let equiv_key = GenericConformanceKey::new(equiv_subject, key.trait_ref.clone());
        if let Some(assumed) = env.assumed_conformance(&equiv_key) {
            return Ok(Some(LexicalConformanceImplication::Direct { source: assumed.clone() }));
        }
    }

    let mut blocked = None;
    let undecided = BlockReason::UnknownType(UnknownReason::InferenceBlocked);
    for (assumed_key, evidence) in env.conformances() {
        control.step()?;
        let subject = lexical_subject_match(env, context.store.as_deref(), &assumed_key.subject, &key.subject);
        let direct = subject.and(lexical_trait_match(context.store.as_deref(), &assumed_key.trait_ref, &key.trait_ref));
        match direct {
            LexicalMatch::Proven => return Ok(Some(LexicalConformanceImplication::Direct { source: evidence.clone() })),
            LexicalMatch::Unresolved => retain_lexical_block(&mut blocked, undecided.clone()),
            LexicalMatch::Distinct => {}
        }

        // Header obligations can concern an associated subject rather than
        // the assumed subject itself. Observe this surface even when direct
        // subject identity has been excluded.
        if let Some(reads) = &mut context.contextual_reads {
            reads.trait_surfaces.insert(assumed_key.trait_ref.declaration.clone());
        }
        let (Some(surfaces), Some(store)) = (context.trait_surfaces, context.store.as_deref_mut()) else {
            retain_lexical_block(&mut blocked, BlockReason::SuppressedDependency);
            continue;
        };
        let Some(surface) = surfaces.get(&assumed_key.trait_ref.declaration) else {
            retain_lexical_block(&mut blocked, BlockReason::SuppressedDependency);
            continue;
        };
        let arity = surface.generic_signature.as_ref().map_or(0, |signature| signature.parameters.len());
        if arity != assumed_key.trait_ref.arguments.len() {
            retain_lexical_block(&mut blocked, undecided.clone());
            continue;
        }
        if subject != LexicalMatch::Distinct {
            match crate::traits::instantiated_supertrait_closure_controlled(
                surfaces,
                &assumed_key.trait_ref,
                store,
                context.contextual_reads.as_mut().map(|reads| &mut reads.trait_surfaces),
                &mut control,
                depth,
                &mut context.relation_peak_depth,
            )? {
                Some(closure) => {
                    for parent in closure {
                        match subject.and(lexical_trait_match(Some(store), &parent, &key.trait_ref)) {
                            LexicalMatch::Proven => {
                                return Ok(Some(LexicalConformanceImplication::Supertrait {
                                    source: evidence.clone(),
                                    instantiated: GenericConformanceKey::new(assumed_key.subject.clone(), parent),
                                }));
                            }
                            LexicalMatch::Unresolved => retain_lexical_block(&mut blocked, undecided.clone()),
                            LexicalMatch::Distinct => {}
                        }
                    }
                }
                None => retain_lexical_block(&mut blocked, BlockReason::SuppressedDependency),
            }
        }
        if let Some(signature) = &surface.generic_signature {
            if matches!(assumed_key.subject, TypeTerm::Infer(_)) && !signature.constraints.is_empty() {
                retain_lexical_block(&mut blocked, undecided.clone());
                continue;
            }
            // Charge each header obligation before materialization, not
            // after the unbounded helper has allocated the whole contract.
            for _ in signature.constraints.iter() {
                control.step()?;
            }
            for (constraint_index, constraint) in
                crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &assumed_key.subject, &assumed_key.trait_ref)
                    .into_iter()
                    .enumerate()
            {
                if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
                    match lexical_subject_match(env, Some(store), &subject, &key.subject).and(lexical_trait_match(Some(store), &trait_ref, &key.trait_ref)) {
                        LexicalMatch::Proven => {
                            return Ok(Some(LexicalConformanceImplication::Header {
                                source: evidence.clone(),
                                coordinate: HeaderConformanceCoordinate {
                                    source: assumed_key.clone(),
                                    constraint_index,
                                    instantiated: GenericConformanceKey::new(subject, trait_ref),
                                },
                            }));
                        }
                        LexicalMatch::Unresolved => retain_lexical_block(&mut blocked, undecided.clone()),
                        LexicalMatch::Distinct => {}
                    }
                }
            }
        }
    }
    control.poll()?;
    match blocked {
        Some(reason) => Err(GenericConformanceProof::Blocked(reason)),
        None => Ok(None),
    }
}

/// A lexical header equality search must distinguish absence of a matching
/// implication from unavailable or undecided header authority.
///
/// This is exposed to checker admission as a proof judgment, not as a Boolean
/// convenience predicate. Callers must preserve operational terminal states
/// until they deliberately choose relation or realization policy.
pub(crate) fn lexical_header_equivalence(left: &TypeTerm, right: &TypeTerm, context: &mut ConformanceProofContext) -> GenericEquivalenceProof {
    let Some(env) = context.lexical_evidence else {
        return GenericEquivalenceProof::NotProven;
    };
    if env.are_equivalent(left, right).is_proven() {
        return GenericEquivalenceProof::Proven;
    }
    let mut control = crate::types::outcome::DiscoveryControl::new(&mut context.budget, &context.cancellation);
    let mut blocked = None;
    let mut proven = false;
    let mut conflicting_endpoint = false;
    for assumed in env.conformances().keys() {
        if let Err(stop) = control.step() {
            return stop.into();
        }
        if let Some(reads) = &mut context.contextual_reads {
            reads.trait_surfaces.insert(assumed.trait_ref.declaration.clone());
        }
        let (Some(surfaces), Some(store)) = (context.trait_surfaces, context.store.as_deref_mut()) else {
            retain_lexical_block(&mut blocked, BlockReason::SuppressedDependency);
            continue;
        };
        let Some(surface) = surfaces.get(&assumed.trait_ref.declaration) else {
            retain_lexical_block(&mut blocked, BlockReason::SuppressedDependency);
            continue;
        };
        let arity = surface.generic_signature.as_ref().map_or(0, |signature| signature.parameters.len());
        if arity != assumed.trait_ref.arguments.len() {
            retain_lexical_block(&mut blocked, BlockReason::UnknownType(UnknownReason::InferenceBlocked));
            continue;
        }
        let Some(signature) = &surface.generic_signature else { continue };
        if matches!(assumed.subject, TypeTerm::Infer(_)) && !signature.constraints.is_empty() {
            retain_lexical_block(&mut blocked, BlockReason::UnknownType(UnknownReason::InferenceBlocked));
            continue;
        }
        for _ in signature.constraints.iter() {
            if let Err(stop) = control.step() {
                return stop.into();
            }
        }
        for constraint in crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &assumed.subject, &assumed.trait_ref) {
            if let GenericConstraint::Equivalent { left: cl, right: cr } = constraint {
                let compare = |a, b| lexical_term_match(env, Some(store), a, b);
                let cl_left = compare(&cl, left);
                let cr_right = compare(&cr, right);
                let cl_right = compare(&cl, right);
                let cr_left = compare(&cr, left);
                let forward = cl_left.and(cr_right);
                let reverse = cl_right.and(cr_left);
                proven |= forward == LexicalMatch::Proven || reverse == LexicalMatch::Proven;

                // A declaration-owned header that relates one queried endpoint
                // to two definitively distinct counterparts is inconsistent for
                // this judgment. Do not select the matching equality by source
                // order; preserve ambiguity instead.
                conflicting_endpoint |= (cl_left == LexicalMatch::Proven && cr_right == LexicalMatch::Distinct)
                    || (cr_left == LexicalMatch::Proven && cl_right == LexicalMatch::Distinct)
                    || (cl_right == LexicalMatch::Proven && cr_left == LexicalMatch::Distinct)
                    || (cr_right == LexicalMatch::Proven && cl_left == LexicalMatch::Distinct);

                if forward == LexicalMatch::Unresolved || reverse == LexicalMatch::Unresolved {
                    retain_lexical_block(&mut blocked, BlockReason::UnknownType(UnknownReason::InferenceBlocked));
                }
            }
        }
    }
    if let Err(stop) = control.poll() {
        return stop.into();
    }
    if proven && conflicting_endpoint {
        GenericEquivalenceProof::Ambiguous
    } else if proven {
        GenericEquivalenceProof::Proven
    } else {
        blocked.map_or(GenericEquivalenceProof::NotProven, GenericEquivalenceProof::Blocked)
    }
}

fn instantiate_guarded_rule_associated_types(
    store: &mut TypeStore,
    rule: &crate::derived_conformance::DerivedConformanceRule,
    impl_bindings: &TypeSubstitution,
) -> AnalysisMap<crate::traits::AssociatedTypeRequirementId, crate::impls::ExactAssociatedTypeBinding> {
    rule.associated_type_plan
        .bindings
        .iter()
        .map(|(req, binding)| {
            let instantiated_value = match &binding.value_template {
                crate::impls::AssociatedTypeBindingValue::Type(ty) => {
                    let subst_ty = impl_bindings.apply(store, *ty);
                    crate::impls::AssociatedTypeBindingValue::Type(subst_ty)
                }
                other => other.clone(),
            };
            (
                req.clone(),
                crate::impls::ExactAssociatedTypeBinding {
                    requirement: req.clone(),
                    value: instantiated_value,
                    source_impl: binding.source_impl.clone(),
                    source: binding.source.clone(),
                },
            )
        })
        .collect()
}

fn evaluate_conformance_goal(key: &GenericConformanceKey, context: &mut ConformanceProofContext) -> GenericConformanceProof {
    if context.store.as_deref().is_some_and(|store| key.is_packed_self(store)) {
        return GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
            key: key.clone(),
            origin: AssumedConformanceOrigin::Packed,
        }));
    }
    let lexical_block = match lexical_conformance_implication(key, context) {
        Ok(Some(implication)) => {
            return match implication.into_assumed() {
                Ok(evidence) => GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(evidence)),
                Err(terminal) => terminal,
            };
        }
        Ok(None) => None,
        Err(GenericConformanceProof::Blocked(reason)) => Some(reason),
        Err(stop) => return stop,
    };

    // Nominal/structural positive evidence is independent of failed lexical
    // implication. Only negative authority is weakened by an undecided path.
    let negative = || lexical_block.clone().map_or(GenericConformanceProof::Missing, GenericConformanceProof::Blocked);

    // 1B. Check compiler-derived structural capabilities for concrete canonical subjects
    if let TypeTerm::Canonical(target_type) = key.subject {
        let decl = &key.trait_ref.declaration;
        // `Behavioral` and `Protocol` are compiler-derived only (SURF-DERIVED-ONLY).
        static DISPATCH_IDS: std::sync::OnceLock<crate::core_surface::identity::DispatchUniverseIds> = std::sync::OnceLock::new();
        let dispatch_ids = DISPATCH_IDS.get_or_init(crate::core_surface::identity::DispatchUniverseIds::new);
        let surface_kind = if decl == &dispatch_ids.behavioral {
            Some(CompilerDerivedConformanceKind::Behavioral)
        } else if decl == &dispatch_ids.protocol {
            Some(CompilerDerivedConformanceKind::Protocol)
        } else {
            None
        };
        if let Some(kind) = surface_kind {
            let Some(store) = context.store.as_deref() else {
                return GenericConformanceProof::Blocked(BlockReason::SuppressedDependency);
            };
            if !key.trait_ref.arguments.is_empty() || store.kind_of(target_type) != crate::types::id::KindId::TYPE {
                return negative();
            }
            let satisfied = match kind {
                CompilerDerivedConformanceKind::Behavioral => !matches!(
                    store.get(target_type),
                    crate::types::store::TypeData::Never | crate::types::store::TypeData::Parameter(_)
                ),
                _ => crate::types::projection::is_protocol_form(store, target_type),
            };
            if !satisfied {
                return negative();
            }
            return GenericConformanceProof::Proven(GenericConformanceEvidence::CompilerDerived(Arc::new(CompilerDerivedConformanceEvidence {
                key: key.clone(),
                kind,
                classification: crate::structural::StructuralClassification::Unsupported,
            })));
        }
        static IDS: std::sync::OnceLock<crate::core_surface::identity::StructuralUniverseIds> = std::sync::OnceLock::new();
        let structural_ids = IDS.get_or_init(crate::core_surface::identity::StructuralUniverseIds::new);

        let matching_kind = if decl == &structural_ids.product {
            Some(CompilerDerivedConformanceKind::Product)
        } else if decl == &structural_ids.ordered_product {
            Some(CompilerDerivedConformanceKind::OrderedProduct)
        } else if decl == &structural_ids.unordered_product {
            Some(CompilerDerivedConformanceKind::UnorderedProduct)
        } else if decl == &structural_ids.sum {
            Some(CompilerDerivedConformanceKind::Sum)
        } else {
            None
        };

        if let Some(kind) = matching_kind {
            if !key.trait_ref.arguments.is_empty() {
                return negative();
            }

            if context.store.is_none() {
                return GenericConformanceProof::Blocked(BlockReason::SuppressedDependency);
            }
            let classification = if let Some(structural) = &context.structural {
                if let Some(store) = context.store.as_deref() {
                    structural.classifier.classify(store, target_type)
                } else {
                    crate::structural::StructuralClassification::Unsupported
                }
            } else if let Some(store) = context.store.as_deref() {
                static EMPTY_DATA: std::sync::OnceLock<crate::data_semantics::DataSemanticTable> = std::sync::OnceLock::new();
                static EMPTY_ENUMS: std::sync::OnceLock<crate::enum_semantics::EnumSemanticTable> = std::sync::OnceLock::new();
                let data = EMPTY_DATA.get_or_init(crate::data_semantics::DataSemanticTable::new);
                let enums = EMPTY_ENUMS.get_or_init(crate::enum_semantics::EnumSemanticTable::new);
                let classifier = crate::structural::StructuralClassifier::new(data, enums);
                classifier.classify(store, target_type)
            } else {
                crate::structural::StructuralClassification::Unsupported
            };

            let is_satisfied = matches!(
                (kind, &classification),
                (
                    CompilerDerivedConformanceKind::Product,
                    crate::structural::StructuralClassification::OrderedProduct(_)
                ) | (
                    CompilerDerivedConformanceKind::Product,
                    crate::structural::StructuralClassification::UnorderedProduct(_)
                ) | (
                    CompilerDerivedConformanceKind::OrderedProduct,
                    crate::structural::StructuralClassification::OrderedProduct(_)
                ) | (
                    CompilerDerivedConformanceKind::UnorderedProduct,
                    crate::structural::StructuralClassification::UnorderedProduct(_)
                ) | (CompilerDerivedConformanceKind::Sum, crate::structural::StructuralClassification::Sum { .. })
            );

            if is_satisfied {
                let evidence = Arc::new(CompilerDerivedConformanceEvidence {
                    key: key.clone(),
                    kind,
                    classification,
                });
                return GenericConformanceProof::Proven(GenericConformanceEvidence::CompilerDerived(evidence));
            } else {
                // Nominal structural classification requires declaration-side
                // data/enum tables; an empty fallback cannot prove absence.
                if context.structural.is_none()
                    && matches!(classification, crate::structural::StructuralClassification::Unsupported)
                    && context.store.as_deref().is_some_and(|store| {
                        matches!(
                            store.get(target_type),
                            crate::types::store::TypeData::Nominal { .. } | crate::types::store::TypeData::Applied { .. }
                        )
                    })
                {
                    return GenericConformanceProof::Blocked(BlockReason::SuppressedDependency);
                }
                return negative();
            }
        }
    }

    use crate::types::outcome::DiscoveryControl;
    let discovery_depth = context.proof_depth_base + context.stack.len() as u64;
    // 2. Candidate collection across exact/conditional nominal sources and guarded derived rules
    let mut successes = Vec::new();
    let mut failure_proofs = Vec::new();
    let mut conflicting_impls = Vec::new();

    // Provider absence is not an empty, authenticated search. Lexical
    // evidence and compiler-owned classification have already had priority.
    if !matches!(key.subject, TypeTerm::Canonical(_)) {
        return GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::UnderconstrainedTypeVariable));
    }
    if context.conformance_index.is_none()
        || context.witness_plans.is_none()
        || context.trait_surfaces.is_none_or(|surfaces| !surfaces.contains(&key.trait_ref.declaration))
        || context.declarations.is_none()
        || context.hierarchy.is_none()
        || context.store.is_none()
        || context.derived_rules.is_none()
    {
        failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::SuppressedDependency));
    }

    // 2A. Nominal conformance index lookup (exact / conditional)
    // Discovery matches each head against its owner view. Preserve the
    // proposition's full subject for Self, associated types and evidence.
    if let TypeTerm::Canonical(target_type) = key.subject {
        if let (Some(index), Some(plans), Some(surfaces), Some(decls), Some(hier)) = (
            context.conformance_index,
            context.witness_plans,
            context.trait_surfaces,
            context.declarations,
            context.hierarchy,
        ) {
            if surfaces.contains(&key.trait_ref.declaration) {
                if let Some(store) = context.store.as_deref_mut() {
                    let discovery = match index.query_exact_controlled(
                        store,
                        target_type,
                        &key.trait_ref,
                        context.contextual_reads.as_mut().map(|reads| &mut reads.discovery),
                        &mut DiscoveryControl::new(&mut context.budget, &context.cancellation),
                        discovery_depth,
                        &mut context.relation_peak_depth,
                    ) {
                        Ok(discovery) => discovery,
                        Err(stop) => return stop.into(),
                    };
                    if !discovery.unresolved.is_empty() {
                        failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked)));
                    }
                    let matches = discovery.matches;
                    match matches.len() {
                        0 => {
                            // No head names this trait: a conformance to a
                            // subtrait implies it. The subtrait conformance is
                            // proven in full first, so its impl constraints are
                            // discharged before the parent view is derived.
                            let (discovery_reads, surface_reads) = match context.contextual_reads.as_mut() {
                                Some(reads) => (Some(&mut reads.discovery), Some(&mut reads.trait_surfaces)),
                                None => (None, None),
                            };
                            let discovery = match index.query_inherited_target_controlled(
                                store,
                                target_type,
                                &key.trait_ref.declaration,
                                surfaces,
                                discovery_reads,
                                surface_reads,
                                &mut DiscoveryControl::new(&mut context.budget, &context.cancellation),
                                discovery_depth,
                                &mut context.relation_peak_depth,
                            ) {
                                Ok(discovery) => discovery,
                                Err(stop) => return stop.into(),
                            };
                            for unresolved in discovery.unresolved {
                                // Exact lookup already checked heads naming
                                // this trait. An underdetermined subtrait head
                                // can still imply it through a supertrait edge.
                                if unresolved.declaration == key.trait_ref.declaration {
                                    continue;
                                }
                                let closure = match crate::traits::instantiated_supertrait_closure_controlled(
                                    surfaces,
                                    &unresolved,
                                    store,
                                    context.contextual_reads.as_mut().map(|reads| &mut reads.trait_surfaces),
                                    &mut DiscoveryControl::new(&mut context.budget, &context.cancellation),
                                    discovery_depth,
                                    &mut context.relation_peak_depth,
                                ) {
                                    Ok(closure) => closure,
                                    Err(stop) => return stop.into(),
                                };
                                if closure
                                    .as_ref()
                                    .is_none_or(|closure| closure.iter().any(|parent| parent.declaration == key.trait_ref.declaration))
                                {
                                    failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked)));
                                }
                            }
                            let requested_allows_exact_case = surfaces
                                .get(&key.trait_ref.declaration)
                                .is_some_and(|surface| crate::traits::trait_allows_exact_case_inheritance(surface, Some(surfaces), store));
                            let mut child_goals: Vec<(TypeTerm, TraitRef)> = Vec::new();
                            for head in discovery.matches {
                                if head.exact_trait_ref.declaration == key.trait_ref.declaration {
                                    continue;
                                }
                                let child_subject = index
                                    .get(&head.head_id)
                                    .map(|contribution| crate::impls::impl_head_receiver_view(store, contribution.target_head, target_type))
                                    .unwrap_or(target_type);
                                if child_subject != target_type && !requested_allows_exact_case {
                                    continue;
                                }
                                let child_goal = (TypeTerm::Canonical(child_subject), head.exact_trait_ref.clone());
                                if child_goals.contains(&child_goal) {
                                    continue;
                                }
                                let closure = match crate::traits::instantiated_supertrait_closure_controlled(
                                    surfaces,
                                    &head.exact_trait_ref,
                                    store,
                                    context.contextual_reads.as_mut().map(|reads| &mut reads.trait_surfaces),
                                    &mut DiscoveryControl::new(&mut context.budget, &context.cancellation),
                                    discovery_depth,
                                    &mut context.relation_peak_depth,
                                ) {
                                    Ok(closure) => closure,
                                    Err(stop) => return stop.into(),
                                };
                                match closure {
                                    Some(closure) if closure.contains(&key.trait_ref) => child_goals.push(child_goal),
                                    Some(closure) => {
                                        if closure
                                            .iter()
                                            .any(|parent| !crate::impls::trait_applications_definitively_distinct(store, parent, &key.trait_ref))
                                        {
                                            failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked)));
                                        }
                                    }
                                    None => failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::SuppressedDependency)),
                                }
                            }
                            let mut child_proven = false;
                            for (child_subject, child_ref) in child_goals {
                                let child_key = GenericConformanceKey::new(child_subject, child_ref);
                                match prove_conformance_with_context(&child_key, context) {
                                    GenericConformanceProof::Proven(_) => child_proven = true,
                                    GenericConformanceProof::Missing => {}
                                    failure => failure_proofs.push(failure),
                                }
                            }
                            if child_proven {
                                if let Some(reads) = context.contextual_reads.as_mut() {
                                    reads.projection_replay_unsupported = true;
                                }
                                let store = context.store.as_deref_mut().unwrap();
                                match crate::impls::resolve_conformance_evidence_with_control(
                                    index,
                                    plans,
                                    surfaces,
                                    decls,
                                    store,
                                    hier,
                                    target_type,
                                    &key.trait_ref,
                                    &mut context.budget,
                                    &context.cancellation,
                                    context.proof_depth_base + context.stack.len() as u64,
                                    &mut context.relation_peak_depth,
                                    context.preserve_relation_pairs,
                                ) {
                                    crate::impls::ConformanceResolution::Proven(parent_ev) => {
                                        let source_impl = parent_ev.source_impl.clone();
                                        match complete_exact_conformance_evidence(parent_ev, context) {
                                            GenericConformanceProof::Proven(evidence) => {
                                                conflicting_impls.push(source_impl);
                                                successes.push(evidence);
                                            }
                                            failure => failure_proofs.push(failure),
                                        }
                                    }
                                    other => failure_proofs.push(map_conformance_resolution_to_proof(other)),
                                }
                            }
                        }
                        1 => {
                            if let Some(reads) = context.contextual_reads.as_mut() {
                                reads.projection_replay_unsupported = true;
                            }
                            let head = &matches[0];
                            if let Some(plan) = plans.get(&head.head_id) {
                                if let Some(reads) = context.contextual_reads.as_mut() {
                                    reads.witness_plans.insert(head.head_id.clone());
                                }
                                if !matches!(&plan.completeness, crate::impls::ConformanceCompleteness::Incomplete { .. }) {
                                    let generic_signature = plan.generic_signature.as_ref();
                                    let constraints = generic_signature.map_or(&[] as &[GenericConstraint], |s| &s.constraints);

                                    if constraints.is_empty() {
                                        let store = context.store.as_deref_mut().unwrap();
                                        let exact_res = crate::impls::resolve_conformance_evidence_with_control(
                                            index,
                                            plans,
                                            surfaces,
                                            decls,
                                            store,
                                            hier,
                                            target_type,
                                            &key.trait_ref,
                                            &mut context.budget,
                                            &context.cancellation,
                                            context.proof_depth_base + context.stack.len() as u64,
                                            &mut context.relation_peak_depth,
                                            context.preserve_relation_pairs,
                                        );
                                        match exact_res {
                                            crate::impls::ConformanceResolution::Proven(exact_ev) => {
                                                match complete_exact_conformance_evidence(exact_ev, context) {
                                                    GenericConformanceProof::Proven(evidence) => {
                                                        conflicting_impls.push(head.impl_id.clone());
                                                        successes.push(evidence);
                                                    }
                                                    failure => failure_proofs.push(failure),
                                                }
                                            }
                                            other => {
                                                failure_proofs.push(map_conformance_resolution_to_proof(other));
                                            }
                                        }
                                    } else {
                                        let impl_bindings = {
                                            let store = context.store.as_deref_mut().unwrap();
                                            let mut substitution = TypeSubstitution::new();
                                            for (&parameter, &argument) in &head.impl_bindings {
                                                substitution.bind_classified_term(store, parameter, argument);
                                            }
                                            substitution
                                        };
                                        let constraints_vec = constraints.to_vec();
                                        let (nested_evidences, failure_proof) = match prove_constraint_conjunction(&constraints_vec, &impl_bindings, context) {
                                            Ok(evidence) => (evidence, None),
                                            Err(failure) => (Vec::new(), Some(failure)),
                                        };

                                        if let Some(failing) = failure_proof {
                                            failure_proofs.push(failing);
                                        } else {
                                            let (index, plans, surfaces, decls, hier) = (
                                                context.conformance_index.unwrap(),
                                                context.witness_plans.unwrap(),
                                                context.trait_surfaces.unwrap(),
                                                context.declarations.unwrap(),
                                                context.hierarchy.unwrap(),
                                            );
                                            let store = context.store.as_deref_mut().unwrap();
                                            let exact_res = crate::impls::resolve_conformance_evidence_with_control(
                                                index,
                                                plans,
                                                surfaces,
                                                decls,
                                                store,
                                                hier,
                                                target_type,
                                                &key.trait_ref,
                                                &mut context.budget,
                                                &context.cancellation,
                                                context.proof_depth_base + context.stack.len() as u64,
                                                &mut context.relation_peak_depth,
                                                context.preserve_relation_pairs,
                                            );
                                            match exact_res {
                                                crate::impls::ConformanceResolution::Proven(exact_ev) => {
                                                    conflicting_impls.push(head.impl_id.clone());
                                                    let derived = Arc::new(DerivedConformanceEvidence {
                                                        origin: DerivedConformanceOrigin::ConditionalSource { exact_source: exact_ev },
                                                        impl_bindings,
                                                        nested: nested_evidences.into_boxed_slice(),
                                                    });
                                                    successes.push(GenericConformanceEvidence::Derived(derived));
                                                }
                                                other => failure_proofs.push(map_conformance_resolution_to_proof(other)),
                                            }
                                        }
                                    }
                                } else {
                                    failure_proofs.push(GenericConformanceProof::Incomplete(head.impl_id.clone()));
                                }
                            } else {
                                failure_proofs.push(GenericConformanceProof::Incomplete(head.impl_id.clone()));
                            }
                        }
                        _ => {
                            return GenericConformanceProof::CoherenceConflict(
                                matches.into_iter().map(|item| item.impl_id).collect::<Vec<_>>().into_boxed_slice(),
                            );
                        }
                    }
                }
            }
        }
    }

    // 2B. Guarded derived conformance rules lookup
    if let (Some(rules), Some(surfaces)) = (context.derived_rules, context.trait_surfaces) {
        if surfaces.contains(&key.trait_ref.declaration) {
            let candidate_rules = rules.rules_for_trait(&key.trait_ref.declaration);
            for rule in candidate_rules {
                if let Some(reads) = context.contextual_reads.as_mut() {
                    reads.witness_plans.insert(rule.head_id.clone());
                }
                if let TypeTerm::Canonical(target_type) = key.subject {
                    let mut impl_bindings = TypeSubstitution::new();
                    impl_bindings.bind(rule.target_parameter, target_type);

                    let Some(store) = context.store.as_deref_mut() else {
                        failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::SuppressedDependency));
                        continue;
                    };
                    let arguments = match rule
                        .trait_ref
                        .arguments
                        .iter()
                        .map(|&argument| {
                            impl_bindings.try_apply_controlled(
                                store,
                                argument,
                                &mut DiscoveryControl::new(&mut context.budget, &context.cancellation),
                                discovery_depth,
                                &mut context.relation_peak_depth,
                            )
                        })
                        .collect::<Result<Vec<_>, _>>()
                    {
                        Ok(arguments) => arguments,
                        Err(crate::types::substitution::ControlledSubstitutionError::Formation(_)) => {
                            failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked)));
                            continue;
                        }
                        Err(crate::types::substitution::ControlledSubstitutionError::Stopped(stop)) => return stop.into(),
                    };
                    let instantiated_trait_ref = TraitRef::new(rule.trait_ref.declaration.clone(), arguments);

                    if instantiated_trait_ref != key.trait_ref {
                        if !crate::impls::trait_applications_definitively_distinct(store, &instantiated_trait_ref, &key.trait_ref) {
                            failure_proofs.push(GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked)));
                        }
                        continue;
                    }
                    {
                        let constraints_vec = rule.generic_signature.constraints.to_vec();
                        let (nested_evidences, mut failure_proof) = match prove_constraint_conjunction(&constraints_vec, &impl_bindings, context) {
                            Ok(evidence) => (evidence, None),
                            Err(failure) => (Vec::new(), Some(failure)),
                        };

                        if failure_proof.is_none()
                            && let Some(reads) = context.contextual_reads.as_mut()
                        {
                            reads.projection_replay_unsupported = true;
                        }
                        if failure_proof.is_none()
                            && let Some(surface) = surfaces.get(&key.trait_ref.declaration)
                            && let Some(signature) = &surface.generic_signature
                            && !signature.constraints.is_empty()
                        {
                            let contract_constraints = if let Some(store) = context.store.as_deref_mut() {
                                let raw = crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &key.subject, &key.trait_ref);
                                let staged_associated_types = instantiate_guarded_rule_associated_types(store, rule, &impl_bindings);
                                if let (Some(decls), Some(hier)) = (context.declarations, context.hierarchy) {
                                    let mode = if let Some(env) = context.lexical_evidence {
                                        Some(crate::types::ProjectionNormalizationMode::Generic {
                                            evidence: env,
                                            conformance_index: context.conformance_index,
                                            witness_plans: context.witness_plans,
                                            trait_surfaces: surfaces,
                                            derived_rules: context.derived_rules,
                                            declarations: decls,
                                            hierarchy: hier,
                                        })
                                    } else if let (Some(index), Some(plans)) = (context.conformance_index, context.witness_plans) {
                                        Some(crate::types::ProjectionNormalizationMode::Exact {
                                            conformance_index: index,
                                            witness_plans: plans,
                                            trait_surfaces: surfaces,
                                            derived_rules: context.derived_rules,
                                            declarations: decls,
                                            hierarchy: hier,
                                        })
                                    } else {
                                        None
                                    };
                                    if let Some(mode) = mode {
                                        let mut normalized = Vec::with_capacity(raw.len());
                                        let mut norm_ctx = crate::types::ProjectionNormalizationContext::new(mode, &mut context.budget, &context.cancellation)
                                            .with_current_exact_evidence(target_type, &key.trait_ref, &staged_associated_types)
                                            .with_proof_depth(context.proof_depth_base + context.stack.len() as u64, context.preserve_relation_pairs);
                                        for constraint in raw {
                                            match crate::impls::normalize_exact_trait_contract_constraint(store, constraint, &mut norm_ctx) {
                                                Ok(c) => normalized.push(c),
                                                Err(outcome) => {
                                                    use crate::types::ProjectionNormalizationResult as N;
                                                    failure_proof = Some(match outcome {
                                                        N::Cancelled => GenericConformanceProof::Cancelled,
                                                        N::BudgetExceeded(report) => GenericConformanceProof::BudgetExceeded(report),
                                                        N::InternalFailure(message) => GenericConformanceProof::InternalFailure(message),
                                                        N::Blocked(reason) => GenericConformanceProof::Blocked(reason),
                                                        N::Dynamic(obligation) => GenericConformanceProof::Dynamic(obligation),
                                                        N::Unknown(reason) => GenericConformanceProof::Unknown(reason),
                                                        N::Recursive => GenericConformanceProof::Blocked(BlockReason::RecursiveFixpoint),
                                                        N::Incomplete => GenericConformanceProof::Incomplete(rule.impl_id.clone()),
                                                        N::Ambiguous(_) => {
                                                            GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceAmbiguous))
                                                        }
                                                        N::Normalized(_) | N::Symbolic(_) => unreachable!("successful normalization returned as an error"),
                                                    });
                                                    break;
                                                }
                                            }
                                        }
                                        context.relation_peak_depth = context.relation_peak_depth.max(norm_ctx.peak_depth);
                                        normalized
                                    } else {
                                        raw
                                    }
                                } else {
                                    raw
                                }
                            } else {
                                // A nonempty trait contract cannot be proven by
                                // treating unavailable instantiation as an empty
                                // set of obligations.
                                failure_proof = Some(GenericConformanceProof::Blocked(BlockReason::SuppressedDependency));
                                Vec::new()
                            };
                            if failure_proof.is_none() {
                                let empty_subst = TypeSubstitution::new();
                                // Verify the trait header's own obligations hold
                                // under this rule's instantiation without
                                // appending them onto `derived.nested`, which
                                // strictly mirrors `rule.generic_signature.constraints`.
                                if let Err(failure) = prove_constraint_conjunction(&contract_constraints, &empty_subst, context) {
                                    failure_proof = Some(failure);
                                }
                            }
                        }

                        if let Some(failing) = failure_proof {
                            failure_proofs.push(failing);
                        } else {
                            conflicting_impls.push(rule.impl_id.clone());
                            let derived = Arc::new(DerivedConformanceEvidence {
                                origin: DerivedConformanceOrigin::GuardedRule {
                                    rule: rule.clone(),
                                    exact_subject: target_type,
                                    exact_trait_ref: key.trait_ref.clone(),
                                },
                                impl_bindings,
                                nested: nested_evidences.into_boxed_slice(),
                            });
                            successes.push(GenericConformanceEvidence::Derived(derived));
                        }
                    }
                }
            }
        }
    }

    match classify_conformance_candidates(successes, conflicting_impls, &failure_proofs, &context.cancellation) {
        GenericConformanceProof::Missing => negative(),
        GenericConformanceProof::Blocked(reason) if lexical_block.is_some() => GenericConformanceProof::Blocked(reason.join(lexical_block.unwrap())),
        outcome => outcome,
    }
}

/// A unique witness requires one success and exclusion of every examined
/// competitor. This is a selection judgment, not existential disjunction.
/// An undecided candidate must not be mistaken for an excluded candidate.
fn classify_conformance_candidates(
    mut successes: Vec<GenericConformanceEvidence>,
    conflicting_impls: Vec<ImplId>,
    failure_proofs: &[GenericConformanceProof],
    cancellation: &CancellationToken,
) -> GenericConformanceProof {
    // Operational failures cannot be discharged by a different candidate.
    for failure in failure_proofs {
        if matches!(failure, GenericConformanceProof::InternalFailure(_)) {
            return failure.clone();
        }
    }
    if cancellation.is_cancelled() {
        return GenericConformanceProof::Cancelled;
    }
    for failure in failure_proofs {
        if matches!(failure, GenericConformanceProof::Cancelled) {
            return failure.clone();
        }
    }
    for failure in failure_proofs {
        match failure {
            GenericConformanceProof::BudgetExceeded(_) => return failure.clone(),
            GenericConformanceProof::Blocked(BlockReason::BudgetExceeded(report)) => return GenericConformanceProof::BudgetExceeded(report.clone()),
            _ => {}
        }
    }

    // Two admitted witnesses already disprove uniqueness, even if other
    // candidates have unresolved guards. Preserve explicit conflicts too.
    if successes.len() > 1 {
        return GenericConformanceProof::CoherenceConflict(conflicting_impls.into_boxed_slice());
    }
    for failure in failure_proofs {
        if matches!(failure, GenericConformanceProof::CoherenceConflict(_) | GenericConformanceProof::Ambiguous(_)) {
            return failure.clone();
        }
    }
    let blocked = failure_proofs
        .iter()
        .filter_map(|failure| match failure {
            GenericConformanceProof::Blocked(reason) => Some(reason.clone()),
            _ => None,
        })
        .reduce(BlockReason::join);
    if let Some(reason) = blocked {
        return GenericConformanceProof::Blocked(reason);
    }
    for failure in failure_proofs {
        if matches!(failure, GenericConformanceProof::Dynamic(_)) {
            return failure.clone();
        }
    }
    for failure in failure_proofs {
        if matches!(failure, GenericConformanceProof::Incomplete(_)) {
            return failure.clone();
        }
    }
    for failure in failure_proofs {
        if matches!(failure, GenericConformanceProof::Unknown(_)) {
            return failure.clone();
        }
    }
    debug_assert!(failure_proofs.iter().all(|failure| matches!(failure, GenericConformanceProof::Missing)));
    if let Some(evidence) = successes.pop() {
        GenericConformanceProof::Proven(evidence)
    } else {
        GenericConformanceProof::Missing
    }
}

/// Recursive conformance proof query evaluated under an explicit session context.
/// Unlike the subtype memo, Completed retains nonproven outcomes as well.
/// Goal reads are recorded before memo lookup; lexical assumptions do not
/// become context-independent proof graph edges.
/// Architecture: `docs/spec/arch/semantic/foundations/relation-outcomes.md`.
pub fn prove_conformance_with_context(key: &GenericConformanceKey, context: &mut ConformanceProofContext) -> GenericConformanceProof {
    // A canonical Self type is the store representation of the same
    // owner-relative identity used by lexical assumptions. Normalize only
    // this representation before memoization and assumption lookup so both
    // routes share one key.
    let normalized_key = match &key.subject {
        TypeTerm::Canonical(ty) => context.store.as_deref().and_then(|store| match store.get(*ty) {
            crate::types::store::TypeData::SelfType(term) => Some(GenericConformanceKey::new(TypeTerm::SelfType(term.clone()), key.trait_ref.clone())),
            _ => None,
        }),
        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => None,
    };
    let key = normalized_key.as_ref().unwrap_or(key);

    // Record before memo lookup, including failed, recursive and rejected
    // candidate goals. This frontier never enters the global proof graph.
    if let Some(reads) = &mut context.contextual_reads {
        reads.goals.insert(key.clone());
        reads.trait_surfaces.insert(key.trait_ref.declaration.clone());
        if context.lexical_evidence.is_some()
            || !key.trait_ref.arguments.is_empty()
            || !matches!(key.subject, TypeTerm::Canonical(ty) if context.store.as_deref().is_some_and(|store| matches!(store.get(ty), crate::types::store::TypeData::Parameter(_))))
        {
            reads.projection_replay_unsupported = true;
        }
    }

    // Only the context-independent proof session publishes DB roots. Nested
    // propositions are observed before memo lookup so a memo hit remains a
    // semantic read. Lexical/branch assumptions never escape into this graph.
    if context.lexical_evidence.is_none() {
        if context.stack.is_empty() && context.observations.root.is_none() {
            context.observations.root = Some(key.clone());
        } else if let Some(parent) = context.stack.last().cloned() {
            context.observations.propositions.insert(key.clone());
            context.observations.edges.entry(parent).or_default().insert(key.clone());
        }
    }

    #[cfg(feature = "perf-observability")]
    {
        let perf = telos_observability::PerfContext::current_thread();
        perf.record_counter(telos_observability::PerfCounter::GenericConformanceProofAttempts, 1);
        perf.record_distribution_sample("generic_conformance_nested_proof_depth", context.stack.len() as u64 + 1);
    }
    if context.cancellation.is_cancelled() {
        return GenericConformanceProof::Cancelled;
    }

    let depth = context.proof_depth_base + context.stack.len() as u64;
    if depth > u64::from(context.budget.max_type_depth) {
        return GenericConformanceProof::BudgetExceeded(BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            context.budget.max_type_depth.into(),
            depth,
        ));
    }
    context.relation_peak_depth = context.relation_peak_depth.max(depth as u16);

    if let Some(state) = context.memo.get(key) {
        match state {
            ProofMemoState::Visiting => {
                if let Some(reads) = context.contextual_reads.as_mut() {
                    reads.projection_replay_unsupported = true;
                }
                return GenericConformanceProof::Blocked(BlockReason::RecursiveFixpoint);
            }
            ProofMemoState::Completed(proof) => return proof.clone(),
        }
    }

    if let Err(report) = context.budget.charge_step() {
        return GenericConformanceProof::BudgetExceeded(report);
    }

    context.stack.push(key.clone());
    context.memo.insert(key.clone(), ProofMemoState::Visiting);

    let proof = evaluate_conformance_goal(key, context);

    context.stack.pop();
    #[cfg(feature = "perf-observability")]
    if matches!(&proof, GenericConformanceProof::Proven(GenericConformanceEvidence::Derived(_))) {
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericConformanceDerivedProofs, 1);
    }
    // Operational outcomes describe this execution, not reusable propositions.
    let proof = if context.cancellation.is_cancelled() && !matches!(proof, GenericConformanceProof::InternalFailure(_)) {
        GenericConformanceProof::Cancelled
    } else {
        proof
    };
    if matches!(
        proof,
        GenericConformanceProof::Cancelled | GenericConformanceProof::BudgetExceeded(_) | GenericConformanceProof::InternalFailure(_)
    ) {
        context.memo.remove(key);
    } else {
        context.memo.insert(key.clone(), ProofMemoState::Completed(proof.clone()));
    }
    proof
}

/// Direct generic conformance proof query.
/// Checks assumed evidence from the lexical environment first; if not present,
/// and the subject is a canonical concrete type, delegates to exact conformance resolution.
pub fn query_generic_conformance_proof(
    subject: &TypeTerm,
    trait_ref: &TraitRef,
    environment: Option<&GenericEvidenceEnvironment>,
    conformance_index: Option<&ConformanceIndex>,
    witness_plans: Option<&crate::impls::ConformanceWitnessPlans>,
    trait_surfaces: Option<&TraitSurfaceTable>,
    derived_rules: Option<&crate::derived_conformance::DerivedConformanceRuleIndex>,
    declarations: Option<&DeclarationTypeTable>,
    hierarchy: Option<&dyn TypeHierarchy>,
    store: Option<&mut TypeStore>,
) -> GenericConformanceProof {
    query_generic_conformance_proof_with_structural(
        subject,
        trait_ref,
        environment,
        conformance_index,
        witness_plans,
        trait_surfaces,
        derived_rules,
        declarations,
        hierarchy,
        store,
        None,
    )
}

pub fn query_generic_conformance_proof_with_structural(
    subject: &TypeTerm,
    trait_ref: &TraitRef,
    environment: Option<&GenericEvidenceEnvironment>,
    conformance_index: Option<&ConformanceIndex>,
    witness_plans: Option<&crate::impls::ConformanceWitnessPlans>,
    trait_surfaces: Option<&TraitSurfaceTable>,
    derived_rules: Option<&crate::derived_conformance::DerivedConformanceRuleIndex>,
    declarations: Option<&DeclarationTypeTable>,
    hierarchy: Option<&dyn TypeHierarchy>,
    store: Option<&mut TypeStore>,
    structural: Option<StructuralConformanceContext<'_>>,
) -> GenericConformanceProof {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericConformanceProofQueries, 1);
    let mut context = ConformanceProofContext::new(environment, conformance_index, witness_plans, trait_surfaces, declarations, hierarchy, store)
        .with_derived_rules(derived_rules)
        .with_structural(structural);
    let key = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
    prove_conformance_with_context(&key, &mut context)
}

#[cfg(test)]
mod refinement_tests {
    use super::*;
    use crate::diagnostic::SemanticSourceSpan;
    use crate::identity::{CallableId, DeclarationId, DispatchSide};
    use crate::signature::{CallableSemanticSignature, ReturnContractValidation, StaticCallContract};
    use crate::surface::MemberVisibility;
    use crate::traits::{TraitRequirementId, TraitSurface, TraitSurfaceMember, TraitSurfaceTable};
    use crate::types::id::KindId;
    use crate::types::parameter::TypeParameterData;
    use crate::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult};
    use crate::types::store::{TupleTypeElement, TypeData};
    use std::sync::Arc;
    use telos_common::modifier::ImplementationKind;
    use telos_common::range::SourceRange;
    use telos_common::selector::Selector;
    use telos_modules::identity::ModuleId;
    use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};

    fn declaration(name: &str) -> DeclarationId {
        DeclarationId::new(ModuleId::universe_root(), name.into())
    }

    #[test]
    fn proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation() {
        use crate::types::outcome::BudgetKind;
        let mut store = TypeStore::new();
        let ty = store.nominal(declaration("ProofIdentity"));
        let term = TypeTerm::Canonical(ty);
        let constraint = GenericConstraint::Equivalent {
            left: term.clone(),
            right: term,
        };
        let cancel = CancellationToken::new();
        let budget = QueryBudget {
            max_type_depth: 1,
            ..QueryBudget::default()
        };
        let mut context = ConformanceProofContext::new(None, None, None, None, None, None, Some(&mut store))
            .with_budget_and_cancellation(budget, cancel.clone())
            .with_proof_depth(2, false);
        assert_eq!(
            prove_constraint(&constraint, &TypeSubstitution::new(), &mut context),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 1, 2)))
        );
        cancel.cancel();
        assert_eq!(
            prove_constraint(&constraint, &TypeSubstitution::new(), &mut context),
            GenericObligationProof::Equivalent(GenericEquivalenceProof::Cancelled)
        );
        assert_eq!(context.budget.steps_taken, 0);
    }

    #[test]
    fn nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget() {
        use crate::types::outcome::BudgetKind;
        let mut store = TypeStore::new();
        let mut hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let child = declaration("NestedChild");
        let parent = declaration("NestedParent");
        hierarchy.insert(child.clone(), parent.clone());
        let sub = store.nominal(child);
        let sup = store.nominal(parent);
        let constraint = GenericConstraint::Subtype {
            lower: TypeTerm::Canonical(sub),
            upper: TypeTerm::Canonical(sup),
        };
        let mut budget = QueryBudget {
            max_relation_pairs: 1,
            ..QueryBudget::default()
        };
        budget.charge_pair().unwrap();
        let mut context = ConformanceProofContext::new(None, None, None, None, None, Some(&hierarchy), Some(&mut store))
            .with_budget_and_cancellation(budget, CancellationToken::new())
            .with_enclosing_relation_depth(1);
        assert_eq!(
            prove_constraint(&constraint, &TypeSubstitution::new(), &mut context),
            GenericObligationProof::Subtype(RelationOutcome::BudgetExceeded(BudgetReport::new(BudgetKind::RelationPairs, 1, 2))),
        );
        assert_eq!(context.budget.pairs_checked, 2);
        context.budget.max_relation_pairs = 3;
        assert!(prove_constraint(&constraint, &TypeSubstitution::new(), &mut context).is_proven());
        assert_eq!(context.budget.pairs_checked, 3);
        assert_eq!(context.relation_peak_depth, 1);
    }

    #[test]
    fn constraint_conjunction_preserves_decisive_failure_and_operational_stops() {
        use crate::types::outcome::BudgetKind;
        use crate::types::relation::MapTypeHierarchy;
        let mut store = TypeStore::new();
        let actual = store.nominal(declaration("GuardActual"));
        let expected = store.nominal(declaration("GuardExpected"));
        let open = GenericConstraint::Subtype {
            lower: TypeTerm::Infer(crate::types::id::InferVarId(1)),
            upper: TypeTerm::Infer(crate::types::id::InferVarId(2)),
        };
        let negative = GenericConstraint::Subtype {
            lower: TypeTerm::Canonical(actual),
            upper: TypeTerm::Canonical(expected),
        };
        let positive = GenericConstraint::Subtype {
            lower: TypeTerm::Canonical(actual),
            upper: TypeTerm::Canonical(actual),
        };
        let hierarchy = MapTypeHierarchy::new();
        let mut run = |constraints: &[GenericConstraint], budget| {
            let mut context = ConformanceProofContext::new(None, None, None, None, None, Some(&hierarchy), Some(&mut store))
                .with_budget_and_cancellation(budget, CancellationToken::new());
            prove_constraint_conjunction(constraints, &TypeSubstitution::new(), &mut context)
        };
        for constraints in [vec![open.clone(), negative.clone()], vec![negative.clone(), open.clone()]] {
            assert_eq!(run(&constraints, QueryBudget::default()), Err(GenericConformanceProof::Missing));
        }
        assert!(matches!(
            run(&[open.clone(), positive.clone()], QueryBudget::default()),
            Err(GenericConformanceProof::Blocked(_))
        ));
        assert_eq!(
            run(&[open, negative], QueryBudget::new(0)),
            Err(GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 0, 1)))
        );
        assert_eq!(
            run(&[positive.clone(), positive], QueryBudget::default()),
            Ok(vec![NestedGenericEvidence::Subtype, NestedGenericEvidence::Subtype])
        );
    }

    #[test]
    fn nominal_negative_requires_present_and_empty_discovery_providers() {
        let mut store = TypeStore::new();
        let ty = store.nominal(declaration("DiscoverySubject"));
        let trait_decl = declaration("DiscoveryTrait");
        let key = GenericConformanceKey::new(TypeTerm::Canonical(ty), TraitRef::new(trait_decl.clone(), vec![]));
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(trait_decl, None)));
        let index = ConformanceIndex::new();
        let plans = crate::impls::ConformanceWitnessPlans::default();
        let rules = crate::derived_conformance::DerivedConformanceRuleIndex::new();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let blocked = GenericConformanceProof::Blocked(BlockReason::SuppressedDependency);
        let mut run = |index, surfaces, rules| {
            let mut context = ConformanceProofContext::new(None, index, Some(&plans), surfaces, Some(&declarations), Some(&hierarchy), Some(&mut store))
                .with_derived_rules(rules);
            prove_conformance_with_context(&key, &mut context)
        };
        assert_eq!(run(Some(&index), Some(&surfaces), Some(&rules)), GenericConformanceProof::Missing);
        assert_eq!(run(None, Some(&surfaces), Some(&rules)), blocked);
        assert_eq!(run(Some(&index), None, Some(&rules)), blocked);
        assert_eq!(run(Some(&index), Some(&surfaces), None), blocked);
    }

    #[test]
    fn generic_obligation_specialization_preserves_operational_substitution_stops() {
        use crate::types::outcome::BudgetKind;
        use crate::types::store::TupleTypeElement;
        let mut store = TypeStore::new();
        let t = parameter(&mut store, "ControlledObligation", 0);
        let TypeData::Parameter(p) = *store.get(t) else { unreachable!() };
        let concrete = store.nominal(declaration("ControlledObligationValue"));
        let pair = |store: &mut TypeStore, ty| store.tuple(Box::new([TupleTypeElement { label: None, ty }, TupleTypeElement { label: None, ty }]));
        let pattern = pair(&mut store, t);
        let pattern = pair(&mut store, pattern);
        let expected = pair(&mut store, concrete);
        let expected = pair(&mut store, expected);
        let constraint = GenericConstraint::Equivalent {
            left: TypeTerm::Canonical(pattern),
            right: TypeTerm::Canonical(expected),
        };
        let mut subst = TypeSubstitution::new();
        subst.bind(p, concrete);
        let cancel = CancellationToken::new();
        let mut run = |budget| {
            let mut context =
                ConformanceProofContext::new(None, None, None, None, None, None, Some(&mut store)).with_budget_and_cancellation(budget, cancel.clone());
            let proof = prove_constraint(&constraint, &subst, &mut context);
            (proof, context.budget.steps_taken)
        };
        let (proof, consumed) = run(QueryBudget::default());
        assert!(matches!(proof, GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven)));
        assert!(consumed > 1);
        for limit in 0..consumed {
            let (proof, steps) = run(QueryBudget::new(limit));
            assert!(
                matches!(proof, GenericObligationProof::Equivalent(GenericEquivalenceProof::BudgetExceeded(report))
                if report == BudgetReport::new(BudgetKind::Steps, limit, limit + 1))
            );
            assert_eq!(steps, limit + 1);
        }
        cancel.cancel();
        let (proof, steps) = run(QueryBudget::default());
        assert!(matches!(proof, GenericObligationProof::Equivalent(GenericEquivalenceProof::Cancelled)));
        assert_eq!(steps, 0);
    }

    #[test]
    fn controlled_supertrait_and_lexical_scans_share_budget_and_depth() {
        use crate::types::outcome::{BudgetKind, DiscoveryControl, DiscoveryStop};
        let mut store = TypeStore::new();
        let ty = store.nominal(declaration("ControlledLexicalSubject"));
        let parent = declaration("ControlledLexicalParent");
        let child = declaration("ControlledLexicalChild");
        let parent_ref = TraitRef::new(parent.clone(), vec![]);
        let child_ref = TraitRef::new(child.clone(), vec![]);
        let mut surface = TraitSurface::new(child.clone(), None);
        surface.direct_supertraits = Box::new([parent_ref.clone()]);
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(parent.clone(), None)));
        surfaces.insert(Arc::new(surface));
        let cancel = CancellationToken::new();
        let mut budget = QueryBudget {
            max_type_depth: 2,
            ..QueryBudget::default()
        };
        let mut peak = 0;
        assert_eq!(
            crate::traits::instantiated_supertrait_closure_controlled(
                &surfaces,
                &child_ref,
                &mut store,
                None,
                &mut DiscoveryControl::new(&mut budget, &cancel),
                2,
                &mut peak,
            ),
            Err(DiscoveryStop::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 2, 3)))
        );
        assert_eq!(peak, 2);
        assert_eq!(budget.steps_taken, 2);
        let env = GenericEvidenceEnvironment::try_from_constraints(
            &[GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(ty),
                trait_ref: child_ref.clone(),
            }],
            TypeParameterOwner::Declaration(declaration("ControlledLexicalScope")),
            &surfaces,
        )
        .unwrap();
        let goal = GenericConformanceKey::new(TypeTerm::Canonical(ty), parent_ref);
        let mut run = |limit| {
            let mut context = ConformanceProofContext::new(Some(&env), None, None, Some(&surfaces), None, None, Some(&mut store))
                .with_budget_and_cancellation(QueryBudget::new(limit), cancel.clone());
            let proof = prove_conformance_with_context(&goal, &mut context);
            (proof, context.budget.steps_taken, context.memo.contains_key(&goal))
        };
        let (proof, consumed, memoized) = run(100);
        assert!(proof.is_proven());
        assert!(memoized);
        assert!(consumed >= 5);
        for limit in 1..consumed {
            assert_eq!(
                run(limit),
                (
                    GenericConformanceProof::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, limit, limit + 1)),
                    limit + 1,
                    false
                )
            );
        }
    }

    #[test]
    fn lexical_implication_retains_unresolved_paths_without_competing_with_positive_assumptions() {
        use crate::types::parameter::GenericSignature;
        let mut store = TypeStore::new();
        let subject = store.nominal(declaration("LexicalSubject"));
        let other = store.nominal(declaration("LexicalOther"));
        let open_subject = parameter(&mut store, "LexicalOpenSubject", 0);
        let open_arg = parameter(&mut store, "LexicalOpenArg", 0);
        let a = store.nominal(declaration("LexicalA"));
        let b = store.nominal(declaration("LexicalB"));
        let parent = declaration("LexicalParent");
        let child = declaration("LexicalChild");
        let unrelated = declaration("LexicalUnrelated");
        let missing = declaration("LexicalMissingSurface");
        let owner = TypeParameterOwner::Declaration(parent.clone());
        let params = (0..2)
            .map(|i| store.intern_type_parameter(TypeParameterData::new(owner.clone(), i, format!("T{i}"), KindId::TYPE)))
            .collect::<Vec<_>>();
        let parent_ref = TraitRef::new(parent.clone(), vec![a, a]);
        let mut child_surface = TraitSurface::new(child.clone(), None);
        child_surface.direct_supertraits = Box::new([parent_ref.clone()]);
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(
            parent.clone(),
            Some(GenericSignature::new(owner, params.into_boxed_slice())),
        )));
        surfaces.insert(Arc::new(child_surface));
        surfaces.insert(Arc::new(TraitSurface::new(unrelated.clone(), None)));
        let constraint = |subject, trait_ref| GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(subject),
            trait_ref,
        };
        let child_assumption = constraint(subject, TraitRef::new(child.clone(), vec![]));
        let missing_assumption = constraint(subject, TraitRef::new(missing.clone(), vec![]));
        let index = ConformanceIndex::new();
        let plans = crate::impls::ConformanceWitnessPlans::default();
        let rules = crate::derived_conformance::DerivedConformanceRuleIndex::new();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let mut run = |constraints: &[GenericConstraint], goal_subject, goal_trait| {
            let env =
                GenericEvidenceEnvironment::try_from_constraints(constraints, TypeParameterOwner::Declaration(declaration("LexicalScope")), &surfaces).unwrap();
            let key = GenericConformanceKey::new(TypeTerm::Canonical(goal_subject), goal_trait);
            let mut context = ConformanceProofContext::new(
                Some(&env),
                Some(&index),
                Some(&plans),
                Some(&surfaces),
                Some(&declarations),
                Some(&hierarchy),
                Some(&mut store),
            )
            .with_derived_rules(Some(&rules));
            context.contextual_reads = Some(ContextualProofReads::default());
            let proof = prove_conformance_with_context(&key, &mut context);
            (proof, context.contextual_reads.take().unwrap().trait_surfaces)
        };
        let blocked = GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked));
        let absent = GenericConformanceProof::Missing;
        let goal = |args| TraitRef::new(parent.clone(), args);
        // A direct same-trait assumption with an undecided argument or subject
        // is not an excluded implication. An independent rigid mismatch is.
        let direct = constraint(subject, parent_ref.clone());
        assert_eq!(run(std::slice::from_ref(&direct), subject, goal(vec![open_arg, a])).0, blocked);
        assert_eq!(run(std::slice::from_ref(&direct), open_subject, parent_ref.clone()).0, blocked);
        assert_eq!(run(&[constraint(open_subject, parent_ref.clone())], subject, parent_ref.clone()).0, absent);
        assert!(
            run(
                &[
                    constraint(open_subject, parent_ref.clone()),
                    GenericConstraint::Equivalent {
                        left: TypeTerm::Canonical(open_subject),
                        right: TypeTerm::Canonical(subject)
                    },
                ],
                subject,
                parent_ref.clone()
            )
            .0
            .is_proven()
        );
        assert_eq!(run(std::slice::from_ref(&direct), subject, goal(vec![open_arg, b])).0, absent);
        assert_eq!(run(&[direct], other, parent_ref.clone()).0, absent);
        // The inherited path follows the same rules.
        assert!(run(std::slice::from_ref(&child_assumption), subject, parent_ref.clone()).0.is_proven());
        assert_eq!(run(std::slice::from_ref(&child_assumption), subject, goal(vec![open_arg, a])).0, blocked);
        assert_eq!(run(std::slice::from_ref(&child_assumption), subject, goal(vec![open_arg, b])).0, absent);
        assert_eq!(
            run(std::slice::from_ref(&child_assumption), subject, TraitRef::new(unrelated.clone(), vec![])).0,
            absent
        );
        // Missing surface is not absence; record the attempted owner even
        // though it cannot be read. A separate positive implication wins.
        let (proof, reads) = run(std::slice::from_ref(&missing_assumption), subject, parent_ref.clone());
        assert_eq!(proof, GenericConformanceProof::Blocked(BlockReason::SuppressedDependency));
        assert!(reads.contains(&missing));
        assert!(run(&[missing_assumption.clone(), child_assumption], subject, parent_ref.clone()).0.is_proven());
        assert!(run(&[missing_assumption], subject, TraitRef::new(missing, vec![])).0.is_proven());
    }

    #[test]
    fn lexical_header_implication_retains_exact_cursor_subject_and_constraint_coordinate() {
        use crate::traits::AssociatedTypeRequirementId;
        use crate::types::parameter::GenericSignature;
        let mut store = TypeStore::new();
        let iterable = declaration("HeaderIterable");
        let iterator = declaration("HeaderIterator");
        let parent = declaration("HeaderParent");
        let irrelevant = declaration("HeaderIrrelevant");
        let owner = TypeParameterOwner::Declaration(iterable.clone());
        let item_param = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "Item", KindId::TYPE));
        let item_form = store.parameter_form(item_param);
        let self_ty = store.self_type(SelfTypeTerm {
            owner: iterable.clone(),
            side: crate::identity::DispatchSide::Instance,
            role: SelfRole::InstanceType,
        });
        let cursor_requirement = AssociatedTypeRequirementId::new(iterable.clone(), 0);
        let declared_cursor = store.associated_projection(self_ty, TraitRef::new(iterable.clone(), vec![item_form]), cursor_requirement.clone());
        let mut signature = GenericSignature::new(owner, Box::new([item_param]));
        signature.constraints = Box::new([
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(item_form),
                right: TypeTerm::Canonical(item_form),
            },
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(declared_cursor),
                trait_ref: TraitRef::new(iterator.clone(), vec![item_form]),
            },
        ]);
        let mut iterable_surface = TraitSurface::new(iterable.clone(), Some(signature));
        let parent_ref = TraitRef::new(parent.clone(), vec![]);
        iterable_surface.direct_supertraits = Box::new([parent_ref.clone()]);
        let iterator_owner = TypeParameterOwner::Declaration(iterator.clone());
        let iterator_param = store.intern_type_parameter(TypeParameterData::new(iterator_owner.clone(), 0, "Item", KindId::TYPE));
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(iterable_surface));
        surfaces.insert(Arc::new(TraitSurface::new(
            iterator.clone(),
            Some(GenericSignature::new(iterator_owner, Box::new([iterator_param]))),
        )));
        surfaces.insert(Arc::new(TraitSurface::new(parent, None)));
        surfaces.insert(Arc::new(TraitSurface::new(irrelevant.clone(), None)));
        let subject = parameter(&mut store, "HeaderScope", 0);
        let item = store.nominal(declaration("HeaderItem"));
        let wrong_item = store.nominal(declaration("HeaderWrongItem"));
        let source_key = GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(iterable.clone(), vec![item]));
        let cursor = store.associated_projection(subject, source_key.trait_ref.clone(), cursor_requirement);
        let goal = GenericConformanceKey::new(TypeTerm::Canonical(cursor), TraitRef::new(iterator.clone(), vec![item]));
        let constraint = GenericConstraint::Conforms {
            subject: source_key.subject.clone(),
            trait_ref: source_key.trait_ref.clone(),
        };
        let env =
            GenericEvidenceEnvironment::try_from_constraints(&[constraint], TypeParameterOwner::Declaration(declaration("HeaderScope")), &surfaces).unwrap();
        let source = env.assumed_conformance(&source_key).unwrap().clone();
        // The header proposition is logically available but not a direct
        // lexical evidence-layout entry. Discovery must not mutate the layout.
        assert!(env.assumed_conformance(&goal).is_none());
        let layout = env.layout().clone();
        let mut run = |key: &GenericConformanceKey, budget, cancellation| {
            let mut context = ConformanceProofContext::new(Some(&env), None, None, Some(&surfaces), None, None, Some(&mut store))
                .with_budget_and_cancellation(budget, cancellation);
            context.contextual_reads = Some(ContextualProofReads::default());
            let result = lexical_conformance_implication(key, &mut context);
            (result, context.contextual_reads.take().unwrap().trait_surfaces)
        };
        let (result, reads) = run(&goal, QueryBudget::default(), CancellationToken::new());
        assert_eq!(
            result,
            Ok(Some(LexicalConformanceImplication::Header {
                source: source.clone(),
                coordinate: HeaderConformanceCoordinate {
                    source: source_key.clone(),
                    constraint_index: 1,
                    instantiated: goal.clone(),
                },
            }))
        );
        assert!(reads.contains(&iterable));
        assert_eq!(
            run(&source_key, QueryBudget::default(), CancellationToken::new()).0,
            Ok(Some(LexicalConformanceImplication::Direct { source: source.clone() }))
        );
        let parent_goal = GenericConformanceKey::new(source_key.subject.clone(), parent_ref);
        assert_eq!(
            run(&parent_goal, QueryBudget::default(), CancellationToken::new()).0,
            Ok(Some(LexicalConformanceImplication::Supertrait {
                source: source.clone(),
                instantiated: parent_goal.clone()
            }))
        );
        let wrong = GenericConformanceKey::new(goal.subject.clone(), TraitRef::new(iterator, vec![wrong_item]));
        assert_eq!(run(&wrong, QueryBudget::default(), CancellationToken::new()).0, Ok(None));
        let absent = GenericConformanceKey::new(goal.subject.clone(), TraitRef::new(irrelevant, vec![]));
        assert_eq!(run(&absent, QueryBudget::default(), CancellationToken::new()).0, Ok(None));
        assert!(matches!(
            run(&goal, QueryBudget::new(0), CancellationToken::new()).0,
            Err(GenericConformanceProof::BudgetExceeded(_))
        ));
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        assert_eq!(run(&goal, QueryBudget::default(), cancelled).0, Err(GenericConformanceProof::Cancelled));
        assert_eq!(env.layout(), &layout);
        assert!(env.assumed_conformance(&goal).is_none());

        // The public proof product, including memo hits, retains the exact
        // header path, rather than returning the originating Stream bound.
        let expected_coordinate = HeaderConformanceCoordinate {
            source: source_key.clone(),
            constraint_index: 1,
            instantiated: goal.clone(),
        };
        let mut context = ConformanceProofContext::new(Some(&env), None, None, Some(&surfaces), None, None, Some(&mut store));
        let proof = prove_conformance_with_context(&goal, &mut context);
        assert_eq!(prove_conformance_with_context(&goal, &mut context), proof);
        let GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(published)) = proof else {
            panic!("expected published header assumption");
        };
        assert_eq!(published.key, goal);
        assert_eq!(
            published.origin,
            AssumedConformanceOrigin::Header {
                coordinate: Arc::new(expected_coordinate.clone()),
                source: HeaderAssumptionSource::GenericParameter {
                    owner: TypeParameterOwner::Declaration(declaration("HeaderScope")),
                },
            }
        );
        assert!(!published.has_direct_runtime_authority());
        assert!(published.branch_dependency().is_none());
        assert_eq!(GenericConformanceEvidence::Assumed(published.clone()).key(), goal);
        let fingerprint = |assumed| crate::db::fingerprint::generic_conformance_evidence_fingerprint(&GenericConformanceEvidence::Assumed(assumed), &store);
        let forged = AssumedConformanceEvidence {
            key: goal.clone(),
            origin: AssumedConformanceOrigin::Header {
                coordinate: Arc::new(HeaderConformanceCoordinate {
                    constraint_index: 0,
                    ..expected_coordinate.clone()
                }),
                source: HeaderAssumptionSource::GenericParameter {
                    owner: TypeParameterOwner::Declaration(declaration("HeaderScope")),
                },
            },
        };
        assert_ne!(fingerprint(published.clone()), fingerprint(forged));
        assert_ne!(fingerprint(published), fingerprint(source.clone()));

        // Branch-supplied implications retain the original fact dependency,
        // and never become declaration-transported witnesses.
        let expression = proof_expression(17);
        let mut facts = crate::proof_fact::ProofFactSet::new();
        facts.insert_positive(crate::proof_fact::ProofFact::Conforms { key: source_key.clone() }, expression);
        let flow = GenericEvidenceEnvironment::empty().with_branch_assumptions(&facts);
        let mut context = ConformanceProofContext::new(Some(&flow), None, None, Some(&surfaces), None, None, Some(&mut store));
        let GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(branch)) = prove_conformance_with_context(&goal, &mut context) else {
            panic!("expected branch header proof");
        };
        assert_eq!(branch.key, goal);
        assert_eq!(
            branch.origin,
            AssumedConformanceOrigin::Header {
                coordinate: Arc::new(expected_coordinate),
                source: HeaderAssumptionSource::ProofCondition { expression },
            }
        );
        assert_eq!(branch.branch_dependency(), Some(&source_key));
        assert!(!branch.has_direct_runtime_authority());
        assert!(flow.layout().is_empty());
    }

    #[test]
    fn lexical_header_equivalence_preserves_missing_surface_and_unresolved_arguments() {
        use crate::types::parameter::GenericSignature;
        let mut store = TypeStore::new();
        let subject = store.nominal(declaration("LexicalEqSubject"));
        let a = store.nominal(declaration("LexicalEqA"));
        let b = store.nominal(declaration("LexicalEqB"));
        let c = store.nominal(declaration("LexicalEqC"));
        let open = parameter(&mut store, "LexicalEqOpen", 0);
        let trait_decl = declaration("LexicalEqTrait");
        let missing = declaration("LexicalEqMissing");
        let owner = TypeParameterOwner::Declaration(trait_decl.clone());
        let param = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
        let param_form = store.parameter_form(param);
        let mut signature = GenericSignature::new(owner, Box::new([param]));
        signature.constraints = Box::new([GenericConstraint::Equivalent {
            left: TypeTerm::Canonical(param_form),
            right: TypeTerm::Canonical(b),
        }]);
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(trait_decl.clone(), Some(signature))));

        let conflict_trait = declaration("LexicalEqConflict");
        let conflict_owner = TypeParameterOwner::Declaration(conflict_trait.clone());
        let conflict_param = store.intern_type_parameter(TypeParameterData::new(conflict_owner.clone(), 0, "T", KindId::TYPE));
        let conflict_form = store.parameter_form(conflict_param);
        let mut conflict_signature = GenericSignature::new(conflict_owner, Box::new([conflict_param]));
        conflict_signature.constraints = Box::new([
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(conflict_form),
                right: TypeTerm::Canonical(b),
            },
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(conflict_form),
                right: TypeTerm::Canonical(c),
            },
        ]);
        surfaces.insert(Arc::new(TraitSurface::new(conflict_trait.clone(), Some(conflict_signature))));

        let assume = |trait_ref| GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(subject),
            trait_ref,
        };
        let valid = assume(TraitRef::new(trait_decl.clone(), vec![a]));
        let conflicting = assume(TraitRef::new(conflict_trait, vec![a]));
        let malformed = assume(TraitRef::new(trait_decl.clone(), vec![]));
        let missing_assumption = assume(TraitRef::new(missing.clone(), vec![]));
        let mut run = |constraints: &[GenericConstraint], left, right, budget: QueryBudget, cancellation: CancellationToken| {
            // Build the source assumptions explicitly to exercise malformed
            // authority without relying on parser/checker recovery.
            let conformances = constraints
                .iter()
                .map(|constraint| {
                    let GenericConstraint::Conforms { subject, trait_ref } = constraint else {
                        unreachable!()
                    };
                    let key = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                    (
                        key.clone(),
                        AssumedConformanceEvidence {
                            key,
                            origin: AssumedConformanceOrigin::GenericParameter {
                                owner: TypeParameterOwner::Declaration(declaration("LexicalEqScope")),
                            },
                        },
                    )
                })
                .collect();
            let env = GenericEvidenceEnvironment::new(constraints.into(), conformances, GenericEvidenceLayout::empty());
            let mut context = ConformanceProofContext::new(Some(&env), None, None, Some(&surfaces), None, None, Some(&mut store))
                .with_budget_and_cancellation(budget, cancellation);
            context.contextual_reads = Some(ContextualProofReads::default());
            let proof = prove_constraint(
                &GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(left),
                    right: TypeTerm::Canonical(right),
                },
                &TypeSubstitution::new(),
                &mut context,
            );
            let GenericObligationProof::Equivalent(proof) = proof else { unreachable!() };
            (proof, context.contextual_reads.take().unwrap().trait_surfaces)
        };
        let default = || (QueryBudget::default(), CancellationToken::new());
        let (budget, cancel) = default();
        assert_eq!(run(std::slice::from_ref(&valid), a, b, budget, cancel).0, GenericEquivalenceProof::Proven);
        let (budget, cancel) = default();
        assert_eq!(
            run(std::slice::from_ref(&valid), open, b, budget, cancel).0,
            GenericEquivalenceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked))
        );
        let (budget, cancel) = default();
        assert_eq!(run(std::slice::from_ref(&valid), c, b, budget, cancel).0, GenericEquivalenceProof::NotProven);
        let (budget, cancel) = default();
        assert_eq!(
            run(&[malformed], a, b, budget, cancel).0,
            GenericEquivalenceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked))
        );
        let (budget, cancel) = default();
        let (proof, reads) = run(std::slice::from_ref(&missing_assumption), a, b, budget, cancel);
        assert_eq!(proof, GenericEquivalenceProof::Blocked(BlockReason::SuppressedDependency));
        assert!(reads.contains(&missing));
        let (budget, cancel) = default();
        assert_eq!(
            run(&[missing_assumption, valid.clone()], b, a, budget, cancel).0,
            GenericEquivalenceProof::Proven
        );
        let (budget, cancel) = default();
        assert_eq!(
            run(&[conflicting], a, b, budget, cancel).0,
            GenericEquivalenceProof::Ambiguous,
            "conflicting declaration-owned header endpoints must not select the first equality"
        );

        assert!(matches!(
            run(std::slice::from_ref(&valid), a, b, QueryBudget::new(0), CancellationToken::new()).0,
            GenericEquivalenceProof::BudgetExceeded(_)
        ));
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        assert_eq!(run(&[valid], a, b, QueryBudget::default(), cancelled).0, GenericEquivalenceProof::Cancelled);
    }

    #[test]
    fn directional_discovery_unresolved_trait_argument_cannot_publish_missing() {
        use crate::identity::{ConformanceHeadId, ImplId, ImplLocalId};
        use crate::impls::{ConformanceContribution, ConformanceTarget};
        use crate::types::parameter::GenericSignature;

        let mut store = TypeStore::new();
        let target_decl = declaration("DirectionalTarget");
        let target = store.nominal(target_decl.clone());
        let a = store.nominal(declaration("DirectionalA"));
        let b = store.nominal(declaration("DirectionalB"));
        let open = parameter(&mut store, "DirectionalOpen", 0);
        let trait_decl = declaration("DirectionalTrait");
        let owner = TypeParameterOwner::Declaration(trait_decl.clone());
        let parameters: Vec<_> = (0..2)
            .map(|index| store.intern_type_parameter(TypeParameterData::new(owner.clone(), index, format!("T{index}"), KindId::TYPE)))
            .collect();
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(
            trait_decl.clone(),
            Some(GenericSignature::new(owner, parameters.into_boxed_slice())),
        )));
        let module = ModuleId::universe_root();
        let impl_id = ImplId::new(module.clone(), ImplLocalId(74));
        let mut index = ConformanceIndex::new();
        index.insert(ConformanceContribution {
            head_id: ConformanceHeadId::new(impl_id.clone(), 0),
            impl_id,
            source_module: module.clone(),
            trait_ref: TraitRef::new(trait_decl.clone(), vec![a, a]),
            target: ConformanceTarget::Declaration(target_decl),
            target_head: target,
            generic_signature: None,
            authorized: true,
            eligible: true,
            source: SemanticSourceSpan::new(module, SourceRange::default()),
            diagnostics: Box::new([]),
        });
        let plans = crate::impls::ConformanceWitnessPlans::default();
        let rules = crate::derived_conformance::DerivedConformanceRuleIndex::new();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let mut context = ConformanceProofContext::new(
            None,
            Some(&index),
            Some(&plans),
            Some(&surfaces),
            Some(&declarations),
            Some(&hierarchy),
            Some(&mut store),
        )
        .with_derived_rules(Some(&rules));
        let key = |args| GenericConformanceKey::new(TypeTerm::Canonical(target), TraitRef::new(trait_decl.clone(), args));
        let blocked = GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked));
        assert_eq!(prove_conformance_with_context(&key(vec![open, a]), &mut context), blocked);
        assert_eq!(
            prove_conformance_with_context(&key(vec![open, b]), &mut context),
            GenericConformanceProof::Missing
        );
        assert_eq!(
            prove_conformance_with_context(&key(vec![b, open]), &mut context),
            GenericConformanceProof::Missing
        );
    }

    #[test]
    fn unresolved_inherited_candidate_is_not_absence_but_unrelated_head_is_excluded() {
        use crate::identity::{ConformanceHeadId, ImplId, ImplLocalId};
        use crate::impls::{ConformanceContribution, ConformanceTarget};
        use crate::types::parameter::GenericSignature;
        let mut store = TypeStore::new();
        let target_decl = declaration("DiscoveryTarget");
        let target = store.nominal(target_decl.clone());
        let parent = declaration("DiscoveryParent");
        let child = declaration("DiscoveryChild");
        let unrelated = declaration("DiscoveryUnrelated");
        let parent_ref = TraitRef::new(parent.clone(), vec![]);
        let unrelated_ref = TraitRef::new(unrelated.clone(), vec![]);
        let child_owner = TypeParameterOwner::Declaration(child.clone());
        let child_param = store.intern_type_parameter(TypeParameterData::new(child_owner.clone(), 0, "T", KindId::TYPE));
        let mut child_surface = TraitSurface::new(child.clone(), Some(GenericSignature::new(child_owner, Box::new([child_param]))));
        child_surface.direct_supertraits = Box::new([parent_ref.clone()]);
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(parent, None)));
        surfaces.insert(Arc::new(TraitSurface::new(unrelated, None)));
        surfaces.insert(Arc::new(child_surface));
        let module = ModuleId::universe_root();
        let impl_id = ImplId::new(module.clone(), ImplLocalId(73));
        let impl_owner = TypeParameterOwner::Impl(impl_id.clone());
        let impl_param = store.intern_type_parameter(TypeParameterData::new(impl_owner.clone(), 0, "T", KindId::TYPE));
        let param_form = store.parameter_form(impl_param);
        let child_ref = TraitRef::new(child, vec![param_form]);
        let mut index = ConformanceIndex::new();
        index.insert(ConformanceContribution {
            head_id: ConformanceHeadId::new(impl_id.clone(), 0),
            impl_id,
            source_module: module.clone(),
            trait_ref: child_ref.clone(),
            target: ConformanceTarget::Declaration(target_decl),
            target_head: target,
            generic_signature: Some(GenericSignature::new(impl_owner, Box::new([impl_param]))),
            authorized: true,
            eligible: true,
            source: SemanticSourceSpan::new(module, SourceRange::default()),
            diagnostics: Box::new([]),
        });
        let discovery = index.query_target_observed(&mut store, target, None);
        assert!(discovery.matches.is_empty());
        assert_eq!(discovery.unresolved, vec![child_ref]);
        let plans = crate::impls::ConformanceWitnessPlans::default();
        let rules = crate::derived_conformance::DerivedConformanceRuleIndex::new();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let mut context = ConformanceProofContext::new(
            None,
            Some(&index),
            Some(&plans),
            Some(&surfaces),
            Some(&declarations),
            Some(&hierarchy),
            Some(&mut store),
        )
        .with_derived_rules(Some(&rules));
        let goal = |trait_ref| GenericConformanceKey::new(TypeTerm::Canonical(target), trait_ref);
        assert_eq!(
            prove_conformance_with_context(&goal(parent_ref), &mut context),
            GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked))
        );
        assert_eq!(
            prove_conformance_with_context(&goal(unrelated_ref), &mut context),
            GenericConformanceProof::Missing
        );
    }

    #[test]
    fn candidate_selection_requires_definitive_exclusion_and_preserves_terminals() {
        use crate::identity::ImplLocalId;
        use crate::types::outcome::BudgetKind;
        let mut store = TypeStore::new();
        let ty = store.nominal(declaration("SelectionSubject"));
        let key = GenericConformanceKey::new(TypeTerm::Canonical(ty), TraitRef::new(declaration("SelectionTrait"), vec![]));
        let evidence = GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
            key,
            origin: AssumedConformanceOrigin::GenericParameter {
                owner: TypeParameterOwner::Declaration(declaration("SelectionOwner")),
            },
        });
        let ids = vec![
            ImplId::new(ModuleId::universe_root(), ImplLocalId(0)),
            ImplId::new(ModuleId::universe_root(), ImplLocalId(1)),
        ];
        let active = CancellationToken::new();
        use GenericConformanceProof as P;
        let run = |failures: &[P]| classify_conformance_candidates(vec![evidence.clone()], ids[..1].to_vec(), failures, &active);
        assert_eq!(run(&[P::Missing]), P::Proven(evidence.clone()));
        for failure in [
            P::Blocked(BlockReason::RecursiveFixpoint),
            P::Unknown(UnknownReason::InferenceBlocked),
            P::Dynamic(DynamicBoundaryObligation { reason: "runtime".into() }),
            P::Incomplete(ids[1].clone()),
            P::Ambiguous(Box::new([evidence.clone()])),
            P::CoherenceConflict(ids.clone().into_boxed_slice()),
            P::Cancelled,
            P::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 1, 2)),
            P::InternalFailure("invariant".into()),
        ] {
            assert_eq!(run(&[P::Missing, failure.clone()]), failure);
        }
        assert_eq!(
            classify_conformance_candidates(
                vec![evidence.clone(), evidence.clone()],
                ids.clone(),
                &[P::Blocked(BlockReason::RecursiveFixpoint)],
                &active
            ),
            P::CoherenceConflict(ids.into_boxed_slice())
        );
        assert_eq!(
            map_equivalence_proof_to_conformance_proof(GenericEquivalenceProof::NotProven),
            P::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked))
        );
        assert_eq!(
            map_equivalence_proof_to_conformance_proof(GenericEquivalenceProof::Ambiguous),
            P::Blocked(BlockReason::UnknownType(UnknownReason::InferenceAmbiguous))
        );
    }

    #[test]
    fn noncanonical_subtype_obligation_and_legacy_failure_remain_blocked() {
        let mut context = ConformanceProofContext::new(None, None, None, None, None, None, None);
        let constraint = GenericConstraint::Subtype {
            lower: TypeTerm::Infer(crate::types::id::InferVarId(1)),
            upper: TypeTerm::Infer(crate::types::id::InferVarId(2)),
        };
        let result = prove_constraint(&constraint, &TypeSubstitution::new(), &mut context);
        assert!(matches!(result, GenericObligationProof::Subtype(RelationOutcome::Blocked(_))), "{result:?}");
        let failure = crate::types::outcome::RelationFailure::Custom("unresolved".into());
        assert_eq!(
            map_subtype_outcome_to_conformance_proof(RelationOutcome::Refuted(failure)),
            GenericConformanceProof::Blocked(BlockReason::OpaqueNative("unresolved".into()))
        );
    }

    #[test]
    fn lexical_subtype_assumption_is_directional_and_respects_equivalence() {
        let mut store = TypeStore::new();
        let lower = TypeTerm::Canonical(parameter(&mut store, "Owner", 0));
        let upper = TypeTerm::Canonical(parameter(&mut store, "Owner", 1));
        let alias = TypeTerm::Canonical(parameter(&mut store, "Owner", 2));
        let constraints = [
            GenericConstraint::Subtype {
                lower: lower.clone(),
                upper: upper.clone(),
            },
            GenericConstraint::Equivalent {
                left: lower.clone(),
                right: alias.clone(),
            },
        ];
        let environment =
            GenericEvidenceEnvironment::try_from_constraints(&constraints, TypeParameterOwner::Declaration(declaration("Owner")), &TraitSurfaceTable::new())
                .unwrap();
        let mut context = ConformanceProofContext::new(Some(&environment), None, None, None, None, None, None);
        let substitution = TypeSubstitution::new();
        let forward = GenericConstraint::Subtype {
            lower: alias,
            upper: upper.clone(),
        };
        assert!(prove_constraint(&forward, &substitution, &mut context).is_proven());
        let reverse = GenericConstraint::Subtype { lower: upper, upper: lower };
        assert!(!prove_constraint(&reverse, &substitution, &mut context).is_proven());
    }

    #[test]
    fn branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts() {
        use crate::identity::{BodyId, ExpressionId, LocalExpressionId};
        use crate::proof_fact::{ProofFact, ProofFactSet};

        let mut store = TypeStore::new();
        let subject = parameter(&mut store, "Owner", 0);
        let (surfaces, trait_owner) = evidence_trait_surface();
        let key = GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(trait_owner, Vec::<TypeId>::new()));
        let negative_key = GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(declaration("Other"), Vec::<TypeId>::new()));
        let expression = ExpressionId::new(BodyId(1), LocalExpressionId(2));
        let mut facts = ProofFactSet::new();
        facts.insert_positive(ProofFact::Conforms { key: key.clone() }, expression);
        facts.insert_negative(ProofFact::Conforms { key: negative_key.clone() }, expression);
        let environment = GenericEvidenceEnvironment::empty().with_branch_assumptions(&facts);
        assert!(
            matches!(environment.assumed_conformance(&key).map(|e| &e.origin), Some(AssumedConformanceOrigin::ProofCondition { expression: id }) if *id == expression)
        );
        assert!(environment.assumed_conformance(&negative_key).is_none());
        assert!(environment.layout().is_empty());
        assert!(
            environment
                .constraints()
                .iter()
                .all(|constraint| !matches!(constraint, GenericConstraint::Conforms { trait_ref, .. } if trait_ref == &negative_key.trait_ref))
        );
        let composed = environment.try_compose(&GenericEvidenceEnvironment::empty(), &surfaces).unwrap();
        assert!(composed.layout().is_empty(), "composition must not turn branch assumptions into runtime slots");
        let declared = GenericEvidenceEnvironment::try_from_constraints(
            &[GenericConstraint::Conforms {
                subject: key.subject.clone(),
                trait_ref: key.trait_ref.clone(),
            }],
            TypeParameterOwner::Declaration(declaration("Owner")),
            &surfaces,
        )
        .unwrap();
        assert!(!declared.layout().is_empty());
        let combined = environment.try_compose(&declared, &surfaces).unwrap();
        assert_eq!(combined.layout(), declared.layout());
        assert!(matches!(
            combined.assumed_conformance(&key).map(|e| &e.origin),
            Some(AssumedConformanceOrigin::GenericParameter { .. })
        ));
    }

    #[test]
    fn branch_equivalence_dependencies_prefer_lexical_paths() {
        use crate::proof_fact::{ProofFact, ProofFactSet};

        let mut store = TypeStore::new();
        let a = parameter(&mut store, "Owner", 0);
        let b = parameter(&mut store, "Owner", 1);
        let c = parameter(&mut store, "Owner", 2);
        let a_term = TypeTerm::Canonical(a);
        let b_term = TypeTerm::Canonical(b);
        let c_term = TypeTerm::Canonical(c);
        let lexical = equality_environment([
            GenericConstraint::Equivalent {
                left: a_term.clone(),
                right: b_term.clone(),
            },
            GenericConstraint::Equivalent {
                left: b_term,
                right: c_term.clone(),
            },
        ]);
        let mut facts = ProofFactSet::new();
        facts.insert_positive(ProofFact::equal(a, c), proof_expression(1));

        let dependencies = lexical.branch_equivalence_dependencies(&facts, &a_term, &c_term).expect("lexical proof exists");
        assert!(dependencies.positive.is_empty());
        assert!(dependencies.positive_origins.is_empty());
    }

    #[test]
    fn branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts() {
        use crate::proof_fact::{ProofFact, ProofFactSet};

        let mut store = TypeStore::new();
        let a = parameter(&mut store, "Owner", 0);
        let b = parameter(&mut store, "Owner", 1);
        let c = parameter(&mut store, "Owner", 2);
        let unrelated_left = parameter(&mut store, "Owner", 3);
        let unrelated_right = parameter(&mut store, "Owner", 4);
        let a_term = TypeTerm::Canonical(a);
        let b_term = TypeTerm::Canonical(b);
        let c_term = TypeTerm::Canonical(c);
        let lexical = equality_environment([GenericConstraint::Equivalent {
            left: a_term.clone(),
            right: b_term,
        }]);
        let needed = ProofFact::equal(b, c);
        let unrelated = ProofFact::equal(unrelated_left, unrelated_right);
        let mut facts = ProofFactSet::new();
        facts.insert_positive(needed.clone(), proof_expression(2));
        facts.insert_positive(unrelated.clone(), proof_expression(3));

        for (left, right) in [(&a_term, &c_term), (&c_term, &a_term)] {
            let dependencies = lexical
                .branch_equivalence_dependencies(&facts, left, right)
                .expect("one branch fact completes the path");
            let expected_origin = proof_expression(2);
            assert_eq!(dependencies.positive, [needed.clone()].into());
            assert_eq!(dependencies.positive_origins.get(&needed), Some(&expected_origin));
            assert!(!dependencies.positive.contains(&unrelated));
        }
    }

    #[test]
    fn branch_equivalence_dependencies_select_two_fact_path_deterministically() {
        use crate::proof_fact::{ProofFact, ProofFactSet};

        let mut store = TypeStore::new();
        let a = parameter(&mut store, "Owner", 0);
        let b = parameter(&mut store, "Owner", 1);
        let c = parameter(&mut store, "Owner", 2);
        let d = parameter(&mut store, "Owner", 3);
        let a_term = TypeTerm::Canonical(a);
        let d_term = TypeTerm::Canonical(d);
        let a_b = ProofFact::equal(a, b);
        let b_d = ProofFact::equal(b, d);
        let a_c = ProofFact::equal(a, c);
        let c_d = ProofFact::equal(c, d);
        let mut facts = ProofFactSet::new();
        facts.insert_positive(c_d, proof_expression(4));
        facts.insert_positive(a_c, proof_expression(3));
        facts.insert_positive(b_d.clone(), proof_expression(2));
        facts.insert_positive(a_b.clone(), proof_expression(1));

        let dependencies = GenericEvidenceEnvironment::empty()
            .branch_equivalence_dependencies(&facts, &a_term, &d_term)
            .expect("two branch equalities complete the path");
        assert_eq!(dependencies.positive, [a_b, b_d].into());
    }

    #[test]
    fn branch_equivalence_dependencies_minimize_branch_edges_before_path_length() {
        use crate::proof_fact::{ProofFact, ProofFactSet};

        let mut store = TypeStore::new();
        let a = parameter(&mut store, "Owner", 0);
        let lexical_1 = parameter(&mut store, "Owner", 1);
        let lexical_2 = parameter(&mut store, "Owner", 2);
        let lexical_3 = parameter(&mut store, "Owner", 3);
        let lexical_end = parameter(&mut store, "Owner", 4);
        let short_path = parameter(&mut store, "Owner", 5);
        let target = parameter(&mut store, "Owner", 6);
        let a_term = TypeTerm::Canonical(a);
        let target_term = TypeTerm::Canonical(target);
        let lexical = equality_environment([
            GenericConstraint::Equivalent {
                left: a_term.clone(),
                right: TypeTerm::Canonical(lexical_1),
            },
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(lexical_1),
                right: TypeTerm::Canonical(lexical_2),
            },
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(lexical_2),
                right: TypeTerm::Canonical(lexical_3),
            },
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(lexical_3),
                right: TypeTerm::Canonical(lexical_end),
            },
        ]);
        let selected = ProofFact::equal(lexical_end, target);
        let short_left = ProofFact::equal(a, short_path);
        let short_right = ProofFact::equal(short_path, target);
        let mut facts = ProofFactSet::new();
        facts.insert_positive(short_right, proof_expression(3));
        facts.insert_positive(short_left, proof_expression(2));
        facts.insert_positive(selected.clone(), proof_expression(1));

        let dependencies = lexical
            .branch_equivalence_dependencies(&facts, &a_term, &target_term)
            .expect("both positive paths prove equivalence");
        assert_eq!(dependencies.positive, [selected].into());
    }

    #[test]
    fn branch_equivalence_dependencies_reject_missing_and_negative_paths() {
        use crate::proof_fact::{ProofFact, ProofFactSet};

        let mut store = TypeStore::new();
        let a = parameter(&mut store, "Owner", 0);
        let b = parameter(&mut store, "Owner", 1);
        let c = parameter(&mut store, "Owner", 2);
        let a_term = TypeTerm::Canonical(a);
        let c_term = TypeTerm::Canonical(c);
        let mut facts = ProofFactSet::new();
        facts.insert_positive(ProofFact::equal(a, b), proof_expression(1));
        facts.insert_negative(ProofFact::equal(b, c), proof_expression(2));
        facts.positive.insert(ProofFact::equal(a, c));

        assert!(
            GenericEvidenceEnvironment::empty()
                .branch_equivalence_dependencies(&facts, &a_term, &c_term)
                .is_none()
        );
    }

    fn parameter(store: &mut TypeStore, owner: &str, index: u32) -> TypeId {
        let id = store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(declaration(owner)),
            index,
            format!("T{index}"),
            KindId::TYPE,
        ));
        store.parameter_form(id)
    }

    fn equality_environment(constraints: impl IntoIterator<Item = GenericConstraint>) -> GenericEvidenceEnvironment {
        GenericEvidenceEnvironment::new(
            constraints.into_iter().collect::<Vec<_>>().into_boxed_slice(),
            BTreeMap::new(),
            GenericEvidenceLayout::empty(),
        )
    }

    fn proof_expression(local: u32) -> crate::identity::ExpressionId {
        crate::identity::ExpressionId::new(crate::identity::BodyId(8), crate::identity::LocalExpressionId(local))
    }

    fn evidence_trait_surface() -> (TraitSurfaceTable, DeclarationId) {
        let module = ModuleId::universe_root();
        let trait_declaration = DeclarationId::new(module.clone(), "EvidenceTrait".into());
        let source = SemanticSourceSpan::new(module, SourceRange::default());
        let mut surface = TraitSurface::new(trait_declaration.clone(), None);

        for (source_member_index, name) in ["alpha", "beta"].into_iter().enumerate() {
            let selector = Selector::getter(name).expect("valid test requirement selector");
            let requirement = TraitRequirementId::new(trait_declaration.clone(), selector.clone(), DispatchSide::Instance);
            let callable = CallableId::new(trait_declaration.clone(), selector.clone(), DispatchSide::Instance);
            let signature = CallableSemanticSignature {
                callable,
                owner: trait_declaration.clone(),
                side: DispatchSide::Instance,
                selector,
                generics: None,
                parameters: Box::new([]),
                declared_return: crate::declaration_type::DeclaredTypeFact::unknown(UnknownReason::NoTypeEvidence),
                return_validation: ReturnContractValidation::NotApplicable,
                inferred_return: None,
                source: Some(source.clone()),
                implementation: ImplementationKind::Telos,
                native_id: None,
                effects: EffectSpec::Unknown,
                raises: RaisesSpec::Unknown,
                flow: ReturnFlowSpec::Value,
                lifecycle: NativeLifecycleSpec::UNKNOWN,
                static_call_contract: StaticCallContract::RuntimeOrdinary,
                is_final: false,
                is_intrinsic: false,
            };
            surface.members.insert(
                requirement.clone(),
                TraitSurfaceMember {
                    requirement,
                    callable: signature.callable.clone(),
                    signature,
                    visibility: MemberVisibility::Public,
                    source: source.clone(),
                    source_member_index,
                    default_present: false,
                    default_source: None,
                    origin: crate::traits::TraitRequirementOrigin::Declared,
                },
            );
        }

        surface.finalize_requirement_layout();
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(surface));
        (surfaces, trait_declaration)
    }

    #[test]
    fn callable_evidence_parts_preserve_executable_prefix_and_header_source_order() {
        use crate::types::parameter::GenericSignature;
        let mut store = TypeStore::new();
        let subjects: Vec<_> = (0..4).map(|index| parameter(&mut store, "Composition", index)).collect();
        let (mut surfaces, requirement_owner) = evidence_trait_surface();
        let required_ref = TraitRef::new(requirement_owner, vec![]);
        let marker = declaration("CompositionMarker");
        let self_ty = store.self_type(SelfTypeTerm {
            owner: marker.clone(),
            side: crate::identity::DispatchSide::Instance,
            role: SelfRole::InstanceType,
        });
        let mut header = GenericSignature::new(TypeParameterOwner::Declaration(marker.clone()), Box::new([]));
        header.constraints = Box::new([GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(self_ty),
            trait_ref: required_ref.clone(),
        }]);
        surfaces.insert(Arc::new(TraitSurface::new(marker.clone(), Some(header))));
        let marker_ref = TraitRef::new(marker, vec![]);
        let bound = |index: usize, trait_ref: &TraitRef| GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(subjects[index]),
            trait_ref: trait_ref.clone(),
        };
        let part = |name: &str, index: usize| {
            let mut signature = GenericSignature::new(TypeParameterOwner::Declaration(declaration(name)), Box::new([]));
            signature.constraints = Box::new([bound(index, &required_ref), bound(index, &marker_ref)]);
            signature
        };
        let owner = part("Owner", 0);
        let receiver_sig = part("Receiver", 1);
        let domain = part("Domain", 2);
        let mut method = part("Method", 3);
        // Repetition must retain the earlier domain authority, not acquire
        // a second slot or change the header ordinal.
        let mut method_constraints = method.constraints.to_vec();
        method_constraints.extend(domain.constraints.iter().cloned());
        method.constraints = method_constraints.into_boxed_slice();
        let receiver = GenericEvidenceEnvironment::try_from_constraints(&receiver_sig.constraints, receiver_sig.owner.clone(), &surfaces).unwrap();
        let env = GenericEvidenceEnvironment::try_for_callable_parts(
            Some(&owner),
            Some(receiver),
            Some((&domain.constraints, domain.owner.clone())),
            Some(&method),
            &surfaces,
        )
        .unwrap();
        assert_eq!(env.constraints().len(), 8);
        assert_eq!(env.len(), 8);
        for (index, (key, slot)) in env.layout().slots.iter().enumerate() {
            assert_eq!(key.conformance.subject, TypeTerm::Canonical(subjects[index / 2]));
            assert_eq!(key.conformance.trait_ref, required_ref);
            assert_eq!(*slot as usize, index);
        }
        let layout = env
            .plan_header_witness_layout(&mut store, &surfaces, &mut QueryBudget::default(), &CancellationToken::new())
            .unwrap();
        assert_eq!(layout.direct_len(), 8);
        assert_eq!(layout.slots().len(), 8);
        for (index, (coordinate, slot)) in layout.slots().iter().enumerate() {
            let subject = TypeTerm::Canonical(subjects[index / 2]);
            assert_eq!(coordinate.header.source, GenericConformanceKey::new(subject.clone(), marker_ref.clone()));
            assert_eq!(coordinate.header.instantiated, GenericConformanceKey::new(subject, required_ref.clone()));
            assert_eq!(*slot as usize, 8 + index);
        }
        let repeated = GenericConformanceKey::new(TypeTerm::Canonical(subjects[2]), marker_ref);
        assert_eq!(
            env.assumed_conformance(&repeated).unwrap().origin,
            AssumedConformanceOrigin::GenericParameter { owner: domain.owner }
        );
    }

    #[test]
    fn header_witness_layout_preserves_direct_prefix_and_distinct_paths() {
        use crate::proof_fact::{ProofFact, ProofFactSet};
        use crate::traits::AssociatedTypeRequirementId;
        use crate::types::parameter::GenericSignature;

        // Allocate lexical subjects in opposite orders to prove numbering
        // follows the contract sequence rather than arena identity ordering.
        let run = |reverse: bool| {
            let mut store = TypeStore::new();
            let (first, second) = if reverse {
                let second = parameter(&mut store, "HeaderOwner", 1);
                let first = parameter(&mut store, "HeaderOwner", 0);
                (first, second)
            } else {
                let first = parameter(&mut store, "HeaderOwner", 0);
                let second = parameter(&mut store, "HeaderOwner", 1);
                (first, second)
            };
            let (mut surfaces, requirement_owner) = evidence_trait_surface();
            let marker = declaration("HeaderMarker");
            let marker_ref = TraitRef::new(marker.clone(), vec![]);
            let required_ref = TraitRef::new(requirement_owner, vec![]);
            let self_ty = store.self_type(SelfTypeTerm {
                owner: marker.clone(),
                side: crate::identity::DispatchSide::Instance,
                role: SelfRole::InstanceType,
            });
            let associated = AssociatedTypeRequirementId::new(marker.clone(), 0);
            let projection = store.associated_projection(self_ty, marker_ref.clone(), associated.clone());
            let mut signature = GenericSignature::new(TypeParameterOwner::Declaration(marker.clone()), Box::new([]));
            let header = GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(projection),
                trait_ref: required_ref.clone(),
            };
            let empty_marker = declaration("EmptyHeaderMarker");
            surfaces.insert(Arc::new(TraitSurface::new(empty_marker.clone(), None)));
            let empty_ref = TraitRef::new(empty_marker, vec![]);
            signature.constraints = Box::new([
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(self_ty),
                    right: TypeTerm::Canonical(self_ty),
                },
                header.clone(),
                header,
                GenericConstraint::Conforms {
                    subject: TypeTerm::Canonical(projection),
                    trait_ref: empty_ref.clone(),
                },
            ]);
            surfaces.insert(Arc::new(TraitSurface::new(marker.clone(), Some(signature))));
            let source = |ty| GenericConformanceKey::new(TypeTerm::Canonical(ty), marker_ref.clone());
            let direct = GenericConformanceKey::new(TypeTerm::Canonical(first), required_ref.clone());
            let bound = |key: &GenericConformanceKey| GenericConstraint::Conforms {
                subject: key.subject.clone(),
                trait_ref: key.trait_ref.clone(),
            };
            let first_source = source(first);
            let second_source = source(second);
            let constraints = [bound(&direct), bound(&second_source), bound(&first_source), bound(&second_source)];
            let owner = TypeParameterOwner::Declaration(declaration("HeaderOwner"));
            let env = GenericEvidenceEnvironment::try_from_constraints(&constraints, owner.clone(), &surfaces).unwrap();
            assert_eq!(env.len(), 2, "source marker has no direct requirements");
            let direct_layout = env.layout().clone();
            let mut facts = ProofFactSet::new();
            let branch_subject = parameter(&mut store, "HeaderOwner", 2);
            facts.insert_positive(ProofFact::Conforms { key: source(branch_subject) }, proof_expression(9));
            let flow = env.with_branch_assumptions(&facts);
            let plan = |environment: &GenericEvidenceEnvironment, store: &mut TypeStore| {
                environment
                    .plan_header_witness_layout(store, &surfaces, &mut QueryBudget::default(), &CancellationToken::new())
                    .unwrap()
            };
            let layout = plan(&env, &mut store);
            assert_eq!(layout, plan(&flow, &mut store), "flow facts never allocate frame slots");
            assert_eq!(layout.direct_len(), 2);
            assert_eq!(layout.slots().len(), 8);
            assert_eq!(layout.headers().len(), 6);
            let marker_paths: Vec<_> = layout.headers().iter().filter(|header| header.instantiated.trait_ref == empty_ref).collect();
            assert_eq!(marker_paths.len(), 2, "zero-slot implications retain surface dependency authority");
            assert_eq!(marker_paths[0].source, second_source);
            assert_eq!(marker_paths[1].source, first_source);
            assert!(marker_paths.iter().all(|header| header.constraint_index == 3));
            assert_eq!(env.layout(), &direct_layout);
            let mut logical = Vec::new();
            for (index, (coordinate, slot)) in layout.slots().iter().enumerate() {
                let subject = if index < 4 { second } else { first };
                let expected_source = source(subject);
                let expected_projection = store.associated_projection(subject, marker_ref.clone(), associated.clone());
                assert_eq!(coordinate.header.source, expected_source);
                assert_eq!(coordinate.header.constraint_index, 1 + (index % 4) / 2);
                assert_eq!(
                    coordinate.header.instantiated,
                    GenericConformanceKey::new(TypeTerm::Canonical(expected_projection), required_ref.clone())
                );
                assert_eq!(*slot, 2 + index as u16);
                assert_eq!(layout.slot_for(coordinate), Some(*slot));
                assert!(
                    env.slot_for(&GenericEvidenceSlotKey::new(
                        coordinate.header.instantiated.clone(),
                        coordinate.requirement.clone()
                    ))
                    .is_none()
                );
                logical.push((
                    if subject == second { 1 } else { 0 },
                    coordinate.header.constraint_index,
                    coordinate.requirement.selector.encode(),
                    *slot,
                ));
            }
            let mut forged = layout.slots()[0].0.clone();
            forged.header.constraint_index = 0; // equality, not conformance
            assert_eq!(layout.slot_for(&forged), None);
            forged = layout.slots()[0].0.clone();
            forged.header.instantiated.subject = TypeTerm::Canonical(first);
            assert_eq!(layout.slot_for(&forged), None);

            let empty = TraitSurfaceTable::new();
            assert!(matches!(
                env.plan_header_witness_layout(&mut store, &empty, &mut QueryBudget::default(), &CancellationToken::new()),
                Err(HeaderWitnessLayoutError::MissingSurface(_))
            ));
            assert!(matches!(
                env.plan_header_witness_layout(&mut store, &surfaces, &mut QueryBudget::new(0), &CancellationToken::new()),
                Err(HeaderWitnessLayoutError::BudgetExceeded(_))
            ));
            let cancellation = CancellationToken::new();
            cancellation.cancel();
            assert_eq!(
                env.plan_header_witness_layout(&mut store, &surfaces, &mut QueryBudget::default(), &cancellation),
                Err(HeaderWitnessLayoutError::Cancelled)
            );

            let wrong_arity = GenericConformanceKey::new(TypeTerm::Canonical(first), TraitRef::new(marker.clone(), vec![first]));
            let invalid = GenericEvidenceEnvironment::try_from_constraints(&[bound(&wrong_arity)], owner, &surfaces).unwrap();
            assert_eq!(
                invalid.plan_header_witness_layout(&mut store, &surfaces, &mut QueryBudget::default(), &CancellationToken::new()),
                Err(HeaderWitnessLayoutError::InvalidTraitArity(wrong_arity))
            );

            logical
        };
        assert_eq!(run(false), run(true));
    }

    fn logical_layout(store: &TypeStore, environment: &GenericEvidenceEnvironment) -> Vec<(u32, String)> {
        environment
            .layout()
            .slots
            .iter()
            .map(|(key, _)| {
                let TypeTerm::Canonical(subject) = &key.conformance.subject else {
                    panic!("test conformance subject is canonical");
                };
                let TypeData::Parameter(parameter) = store.get(*subject) else {
                    panic!("test conformance subject is a parameter form");
                };
                (store.type_parameter(*parameter).index, key.requirement.selector.encode())
            })
            .collect()
    }

    #[test]
    fn evidence_layout_follows_constraint_sequence_across_type_store_relocation() {
        let (surfaces, trait_declaration) = evidence_trait_surface();
        let mut source_store = TypeStore::new();
        let source_t0 = parameter(&mut source_store, "EvidenceOwner", 0);
        let source_t1 = parameter(&mut source_store, "EvidenceOwner", 1);
        let mut relocated_store = TypeStore::new();
        let relocated_t1 = parameter(&mut relocated_store, "EvidenceOwner", 1);
        let relocated_t0 = parameter(&mut relocated_store, "EvidenceOwner", 0);
        assert!(source_t0 < source_t1, "source store allocates T0 before T1");
        assert!(relocated_t0 > relocated_t1, "relocated store allocates T1 before T0");

        let trait_ref = TraitRef::new(trait_declaration.clone(), Vec::<TypeId>::new());
        let source_constraints = [
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(source_t0),
                trait_ref: trait_ref.clone(),
            },
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(source_t1),
                trait_ref: trait_ref.clone(),
            },
        ];
        let relocated_constraints = [
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(relocated_t0),
                trait_ref: trait_ref.clone(),
            },
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(relocated_t1),
                trait_ref,
            },
        ];
        let owner = TypeParameterOwner::Declaration(declaration("EvidenceOwner"));
        let source_environment = GenericEvidenceEnvironment::try_from_constraints(&source_constraints, owner.clone(), &surfaces).unwrap();
        let relocated_environment = GenericEvidenceEnvironment::try_from_constraints(&relocated_constraints, owner.clone(), &surfaces).unwrap();
        let expected = vec![(0, "alpha".to_owned()), (0, "beta".to_owned()), (1, "alpha".to_owned()), (1, "beta".to_owned())];
        assert_eq!(logical_layout(&source_store, &source_environment), expected);
        assert_eq!(logical_layout(&relocated_store, &relocated_environment), expected);

        let left = GenericEvidenceEnvironment::try_from_constraints(&source_constraints[1..], owner.clone(), &surfaces).unwrap();
        let right = GenericEvidenceEnvironment::try_from_constraints(&source_constraints, owner, &surfaces).unwrap();
        let composed = left.try_compose(&right, &surfaces).unwrap();
        assert_eq!(composed.constraints(), &[source_constraints[1].clone(), source_constraints[0].clone()]);
        assert_eq!(
            logical_layout(&source_store, &composed),
            vec![(1, "alpha".to_owned()), (1, "beta".to_owned()), (0, "alpha".to_owned()), (0, "beta".to_owned()),],
            "composition keeps the first constraint sequence and drops exact duplicates"
        );
    }

    fn environment(pairs: &[(TypeId, TypeId)]) -> GenericEvidenceEnvironment {
        GenericEvidenceEnvironment::new(
            pairs
                .iter()
                .map(|(left, right)| GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(*left),
                    right: TypeTerm::Canonical(*right),
                })
                .collect(),
            BTreeMap::new(),
            GenericEvidenceLayout::empty(),
        )
    }

    fn refine(environment: &GenericEvidenceEnvironment, store: &mut TypeStore, ty: TypeId) -> GenericTypeRefinement {
        let trait_ref = TraitRef::new(declaration("Abstract"), Vec::<TypeId>::new());
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        let mut context = ProjectionNormalizationContext::new(ProjectionNormalizationMode::AbstractTrait { trait_ref: &trait_ref }, &mut budget, &cancel);
        environment.refine_type(store, ty, &mut context)
    }

    #[test]
    fn lexical_equality_is_congruent_through_applied_type_arguments() {
        let mut store = TypeStore::new();
        let a = parameter(&mut store, "Owner", 0);
        let b = parameter(&mut store, "Owner", 1);
        let constructor_kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        let constructor = store.nominal_form(declaration("Container"), constructor_kind);
        let left = store.apply_type_form(constructor, &[a]).expect("Container<A>");
        let right = store.apply_type_form(constructor, &[b]).expect("Container<B>");
        let environment = environment(&[(a, b)]);

        assert_eq!(environment.are_types_equivalent(&store, left, right), GenericEquivalenceProof::Proven);
    }

    #[test]
    fn refine_type_is_independent_of_equality_direction_and_order() {
        let mut store = TypeStore::new();
        let t = parameter(&mut store, "Owner", 0);
        let u = parameter(&mut store, "Owner", 1);
        let concrete = store.nominal_type(declaration("Concrete"));
        for pairs in [
            vec![(t, concrete)],
            vec![(concrete, t)],
            vec![(t, u), (u, concrete)],
            vec![(u, concrete), (t, u)],
            vec![(concrete, u), (u, t)],
        ] {
            assert_eq!(refine(&environment(&pairs), &mut store, t), GenericTypeRefinement::Refined(concrete));
        }
    }

    #[test]
    fn refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated() {
        let mut store = TypeStore::new();
        let t = parameter(&mut store, "Owner", 0);
        let u = parameter(&mut store, "Owner", 1);
        let foreign = parameter(&mut store, "OtherOwner", 0);
        let concrete = store.nominal_type(declaration("Concrete"));
        assert_eq!(refine(&environment(&[(t, u), (u, t)]), &mut store, t), GenericTypeRefinement::Known(t));
        assert_eq!(
            refine(&environment(&[(t, concrete)]), &mut store, foreign),
            GenericTypeRefinement::Known(foreign)
        );
    }

    #[test]
    fn refine_type_reports_recursive_component_without_inventing_a_type() {
        let mut store = TypeStore::new();
        let t = parameter(&mut store, "Owner", 0);
        let recursive = store.tuple(vec![TupleTypeElement::unlabeled(t)].into_boxed_slice());
        assert_eq!(
            refine(&environment(&[(t, recursive)]), &mut store, t),
            GenericTypeRefinement::Unavailable(ProjectionNormalizationResult::Recursive),
        );
    }

    #[test]
    fn refine_type_preserves_unresolved_projection_outcome() {
        let mut store = TypeStore::new();
        let subject = parameter(&mut store, "Owner", 0);
        let owner = declaration("Abstract");
        let trait_ref = TraitRef::new(owner.clone(), Vec::<TypeId>::new());
        let projection = store.associated_projection(subject, trait_ref, crate::traits::AssociatedTypeRequirementId::new(owner, 0));
        assert_eq!(
            refine(&GenericEvidenceEnvironment::empty(), &mut store, projection),
            GenericTypeRefinement::Unavailable(ProjectionNormalizationResult::Symbolic(projection)),
        );
    }

    #[test]
    fn refine_type_transitive_projection_matches_parameter_under_assumed_conformance() {
        let mut store = TypeStore::new();
        let subject = parameter(&mut store, "Owner", 0);
        let t = parameter(&mut store, "Owner", 1);
        let owner = declaration("Abstract");
        let trait_ref = TraitRef::new(owner.clone(), Vec::<TypeId>::new());
        let projection = store.associated_projection(subject, trait_ref.clone(), crate::traits::AssociatedTypeRequirementId::new(owner, 0));
        let concrete = store.nominal_type(declaration("Concrete"));
        let surfaces = TraitSurfaceTable::new();
        let constraints = vec![
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(t),
                right: TypeTerm::Canonical(projection),
            },
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(t),
                right: TypeTerm::Canonical(concrete),
            },
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(subject),
                trait_ref,
            },
        ];
        let environment =
            GenericEvidenceEnvironment::try_from_constraints(&constraints, TypeParameterOwner::Declaration(declaration("Owner")), &surfaces).unwrap();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        for ty in [projection, t] {
            let mut budget = QueryBudget::default();
            let cancel = CancellationToken::new();
            let mut context = ProjectionNormalizationContext::new(
                ProjectionNormalizationMode::Generic {
                    evidence: &environment,
                    conformance_index: None,
                    witness_plans: None,
                    trait_surfaces: &surfaces,
                    derived_rules: None,
                    declarations: &declarations,
                    hierarchy: &hierarchy,
                },
                &mut budget,
                &cancel,
            );
            assert_eq!(environment.refine_type(&mut store, ty, &mut context), GenericTypeRefinement::Refined(concrete));
        }
    }

    #[test]
    fn refine_type_preserves_cancellation_and_budget_exhaustion() {
        let mut store = TypeStore::new();
        let t = parameter(&mut store, "Owner", 0);
        let environment = GenericEvidenceEnvironment::empty();
        let trait_ref = TraitRef::new(declaration("Abstract"), Vec::<TypeId>::new());
        let cancel = CancellationToken::new();
        cancel.cancel();
        let mut budget = QueryBudget::default();
        let mut context = ProjectionNormalizationContext::new(ProjectionNormalizationMode::AbstractTrait { trait_ref: &trait_ref }, &mut budget, &cancel);
        assert_eq!(
            environment.refine_type(&mut store, t, &mut context),
            GenericTypeRefinement::Unavailable(ProjectionNormalizationResult::Cancelled)
        );
        let cancel = CancellationToken::new();
        let mut budget = QueryBudget::new(0);
        let mut context = ProjectionNormalizationContext::new(ProjectionNormalizationMode::AbstractTrait { trait_ref: &trait_ref }, &mut budget, &cancel);
        assert!(matches!(
            environment.refine_type(&mut store, t, &mut context),
            GenericTypeRefinement::Unavailable(ProjectionNormalizationResult::BudgetExceeded(_))
        ));
    }

    #[test]
    fn assumed_trait_default_self_matches_its_canonical_store_form_only() {
        fn prove(
            subject: &TypeTerm,
            trait_ref: &TraitRef,
            environment: &GenericEvidenceEnvironment,
            surfaces: &TraitSurfaceTable,
            store: &mut TypeStore,
        ) -> GenericConformanceProof {
            query_generic_conformance_proof(subject, trait_ref, Some(environment), None, None, Some(surfaces), None, None, None, Some(store))
        }

        let mut store = TypeStore::new();
        let owner = declaration("Iter");
        let trait_ref = TraitRef::new(owner.clone(), Vec::<TypeId>::new());
        let surface = crate::traits::TraitSurface::new(owner.clone(), None);
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(surface.clone()));
        let environment = GenericEvidenceEnvironment::try_for_trait_default(&surface, &store, &surfaces).unwrap();
        let self_term = SelfTypeTerm {
            owner: owner.clone(),
            side: crate::identity::DispatchSide::Instance,
            role: SelfRole::InstanceType,
        };
        let symbolic_subject = TypeTerm::SelfType(self_term.clone());
        let canonical_self = store.self_type(self_term.clone());
        let canonical_subject = TypeTerm::Canonical(canonical_self);

        let symbolic = prove(&symbolic_subject, &trait_ref, &environment, &surfaces, &mut store);
        let canonical = prove(&canonical_subject, &trait_ref, &environment, &surfaces, &mut store);
        assert_eq!(symbolic, canonical);
        assert!(matches!(
            canonical,
            GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(ref evidence))
                if evidence.key == GenericConformanceKey::new(symbolic_subject.clone(), trait_ref.clone())
        ));

        for changed_subject in [
            TypeTerm::SelfType(SelfTypeTerm {
                owner: declaration("OtherIterator"),
                ..self_term.clone()
            }),
            TypeTerm::SelfType(SelfTypeTerm {
                side: crate::identity::DispatchSide::Class,
                ..self_term.clone()
            }),
            TypeTerm::SelfType(SelfTypeTerm {
                role: SelfRole::ReceiverValue,
                ..self_term.clone()
            }),
        ] {
            assert_eq!(
                prove(&changed_subject, &trait_ref, &environment, &surfaces, &mut store),
                GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::UnderconstrainedTypeVariable)),
                "receiver assumption must not cross owner, side, or role: {changed_subject:?}"
            );
        }
        let other_trait = TraitRef::new(declaration("OtherTrait"), Vec::<TypeId>::new());
        assert_eq!(
            prove(&symbolic_subject, &other_trait, &environment, &surfaces, &mut store),
            GenericConformanceProof::Blocked(BlockReason::UnknownType(UnknownReason::UnderconstrainedTypeVariable)),
            "receiver assumption must preserve exact trait identity"
        );
    }

    #[test]
    fn recursive_prerequisite_header_chain_accepts_finite_chain_and_rejects_cycles_and_forged_descendants() {
        use crate::identity::{ConformanceHeadId, ImplId};
        use crate::impls::ConformanceEvidence;

        fn exact_evidence(
            subject: TypeId,
            trait_decl: DeclarationId,
            header_constraints: Vec<GenericConstraint>,
            header_proofs: Option<crate::checker::analysis_map::AnalysisMap<GenericConformanceKey, GenericConformanceEvidence>>,
        ) -> Arc<ConformanceEvidence> {
            let source_impl = ImplId::new(ModuleId::universe_root(), crate::identity::ImplLocalId(1));
            let trait_ref = TraitRef::new(trait_decl, Vec::<TypeId>::new());
            Arc::new(ConformanceEvidence {
                source_impl: source_impl.clone(),
                source_head: ConformanceHeadId::new(source_impl, 0),
                exact_target: subject,
                exact_trait_ref: trait_ref,
                impl_environment: Default::default(),
                associated_types: Default::default(),
                requirement_views: Default::default(),
                requirements: Default::default(),
                trait_header_contract: header_constraints.into_boxed_slice(),
                trait_header_conformance_proofs: header_proofs,
                fingerprint: Default::default(),
            })
        }

        let snapshot = crate::SemanticSnapshot::new(
            crate::identity::WorkspaceId::from_raw(1),
            crate::identity::SemanticRevision::default(),
            0,
            Arc::new(crate::types::store::TypeStore::new()),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let subject = TypeId::DUMMY;
        let trait_a = declaration("TraitA");
        let trait_b = declaration("TraitB");
        let trait_c = declaration("TraitC");
        let trait_d = declaration("TraitD");
        let key_a = GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(trait_a.clone(), Vec::<TypeId>::new()));
        let key_b = GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(trait_b.clone(), Vec::<TypeId>::new()));
        let key_c = GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(trait_c.clone(), Vec::<TypeId>::new()));

        let ev_c = exact_evidence(subject, trait_c.clone(), Vec::new(), Some(Default::default()));
        let proofs_b = std::collections::BTreeMap::from([(key_c.clone(), GenericConformanceEvidence::Exact(ev_c.clone()))]).into();
        let ev_b = exact_evidence(
            subject,
            trait_b.clone(),
            vec![GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(subject),
                trait_ref: TraitRef::new(trait_c.clone(), Vec::<TypeId>::new()),
            }],
            Some(proofs_b),
        );

        // Positive: finite 3-tier chain A -> B -> C succeeds and consumes shared budget.
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        let mut active = BTreeSet::from([key_a.clone()]);
        assert_eq!(
            GenericEvidenceEnvironment::validate_prerequisite_header_chain(
                &GenericConformanceEvidence::Exact(ev_b.clone()),
                &snapshot,
                &mut budget,
                &cancel,
                &mut active,
                true,
            ),
            Ok(())
        );
        assert!(budget.steps_taken > 0, "recursive validation must consume shared budget");

        // Negative: budget exhaustion stops cleanly.
        let mut tiny_budget = QueryBudget {
            max_steps: 1,
            ..QueryBudget::default()
        };
        let mut active = BTreeSet::from([key_a.clone()]);
        assert!(matches!(
            GenericEvidenceEnvironment::validate_prerequisite_header_chain(
                &GenericConformanceEvidence::Exact(ev_b.clone()),
                &snapshot,
                &mut tiny_budget,
                &cancel,
                &mut active,
                true,
            ),
            Err(HeaderWitnessMaterializationError::Layout(HeaderWitnessLayoutError::BudgetExceeded(_)))
        ));

        // Negative: cancellation stops cleanly.
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let mut budget = QueryBudget::default();
        let mut active = BTreeSet::from([key_a.clone()]);
        assert_eq!(
            GenericEvidenceEnvironment::validate_prerequisite_header_chain(
                &GenericConformanceEvidence::Exact(ev_b.clone()),
                &snapshot,
                &mut budget,
                &cancelled,
                &mut active,
                true,
            ),
            Err(HeaderWitnessMaterializationError::Layout(HeaderWitnessLayoutError::Cancelled))
        );

        // Negative: cyclic chain (B -> A when A is already active) is rejected.
        let ev_a_stub = exact_evidence(subject, trait_a.clone(), Vec::new(), Some(Default::default()));
        let cyclic_proofs = std::collections::BTreeMap::from([(key_a.clone(), GenericConformanceEvidence::Exact(ev_a_stub))]).into();
        let cyclic_b = exact_evidence(
            subject,
            trait_b.clone(),
            vec![GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(subject),
                trait_ref: TraitRef::new(trait_a.clone(), Vec::<TypeId>::new()),
            }],
            Some(cyclic_proofs),
        );
        let mut budget = QueryBudget::default();
        let mut active = BTreeSet::from([key_a.clone()]);
        assert_eq!(
            GenericEvidenceEnvironment::validate_prerequisite_header_chain(
                &GenericConformanceEvidence::Exact(cyclic_b),
                &snapshot,
                &mut budget,
                &cancel,
                &mut active,
                true,
            ),
            Err(HeaderWitnessMaterializationError::UnsupportedPrerequisiteEvidence)
        );

        // Negative: forged descendant (proof under key_c actually proves trait_d) is rejected.
        let ev_d = exact_evidence(subject, trait_d, Vec::new(), Some(Default::default()));
        let forged_proofs = std::collections::BTreeMap::from([(key_c.clone(), GenericConformanceEvidence::Exact(ev_d))]).into();
        let forged_b = exact_evidence(
            subject,
            trait_b,
            vec![GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(subject),
                trait_ref: TraitRef::new(trait_c, Vec::<TypeId>::new()),
            }],
            Some(forged_proofs),
        );
        let mut budget = QueryBudget::default();
        let mut active = BTreeSet::from([key_a, key_b]);
        assert_eq!(
            GenericEvidenceEnvironment::validate_prerequisite_header_chain(
                &GenericConformanceEvidence::Exact(forged_b),
                &snapshot,
                &mut budget,
                &cancel,
                &mut active,
                true,
            ),
            Err(HeaderWitnessMaterializationError::UnsupportedPrerequisiteEvidence)
        );
        // When key_b is not already active, forged_b fails on IncompletePrerequisiteCensus.
        let mut active = BTreeSet::new();
        assert_eq!(
            GenericEvidenceEnvironment::validate_prerequisite_header_chain(
                &GenericConformanceEvidence::Exact(exact_evidence(
                    subject,
                    declaration("TraitB2"),
                    vec![GenericConstraint::Conforms {
                        subject: TypeTerm::Canonical(subject),
                        trait_ref: TraitRef::new(declaration("TraitC2"), Vec::<TypeId>::new()),
                    }],
                    Some(Default::default()),
                )),
                &snapshot,
                &mut budget,
                &cancel,
                &mut active,
                true,
            ),
            Err(HeaderWitnessMaterializationError::IncompletePrerequisiteCensus)
        );
    }
}
