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
    pub fn new(subject: TypeTerm, trait_ref: TraitRef) -> Self {
        Self { subject, trait_ref }
    }
}

/// Source of a lexical conformance assumption.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum AssumedConformanceOrigin {
    /// A declaration or callable generic contract supplies the assumption.
    GenericParameter { owner: TypeParameterOwner },
    /// A proof predicate supplies the assumption only within its flow region.
    ProofCondition { expression: crate::identity::ExpressionId },
}

/// Lexical assumption of conformance and its source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssumedConformanceEvidence {
    pub key: GenericConformanceKey,
    /// The declaration contract or branch condition supplying this assumption.
    pub origin: AssumedConformanceOrigin,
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
    /// sequence and canonical trait requirement layouts.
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
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    constraints.hash(&mut hasher);
    hasher.finish()
}

/// Lexical, compositional generic evidence environment for a checking scope.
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

    pub fn is_empty(&self) -> bool {
        self.layout.is_empty()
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
#[derive(Default)]
pub(crate) struct ContextualProofReads {
    pub(crate) goals: BTreeSet<GenericConformanceKey>,
    pub(crate) discovery: BTreeSet<crate::impls::ConformanceDiscoveryKey>,
    pub(crate) trait_surfaces: BTreeSet<DeclarationId>,
    pub(crate) witness_plans: BTreeSet<crate::identity::ConformanceHeadId>,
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

            let mut norm_ctx = crate::types::ProjectionNormalizationContext::new(mode, &mut context.budget, &context.cancellation);

            match crate::types::normalize_type(store, ty, &mut norm_ctx) {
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

/// Evaluates a generic obligation constraint under the current proof session.
fn try_substitute_generic_constraint(
    constraint: &GenericConstraint,
    substitution: &TypeSubstitution,
    store: &mut TypeStore,
) -> Result<GenericConstraint, crate::types::substitution::TypeSubstitutionError> {
    let term = |store: &mut TypeStore, term: &TypeTerm| -> Result<TypeTerm, crate::types::substitution::TypeSubstitutionError> {
        match term {
            TypeTerm::Canonical(ty) => Ok(TypeTerm::Canonical(substitution.try_apply(store, *ty)?)),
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
                    .map(|&arg| substitution.try_apply(store, arg))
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
    let subst_constraint = if let Some(store) = context.store.as_deref_mut() {
        match try_substitute_generic_constraint(constraint, substitution, store) {
            Ok(constraint) => constraint,
            Err(error) => {
                let message = format!("generic obligation specialization failed: {error}");
                return match constraint {
                    GenericConstraint::Conforms { .. } => {
                        GenericObligationProof::Conformance(GenericConformanceProof::InternalFailure(message.into_boxed_str()))
                    }
                    GenericConstraint::Equivalent { .. } => {
                        GenericObligationProof::Equivalent(GenericEquivalenceProof::InternalFailure(message.into_boxed_str()))
                    }
                    GenericConstraint::Subtype { .. } => GenericObligationProof::Subtype(RelationOutcome::InternalFailure(message)),
                };
            }
        }
    } else {
        constraint.clone()
    };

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
            if let Some(env) = context.lexical_evidence {
                let proof = env.are_equivalent(&left, &right);
                if proof.is_proven() {
                    return GenericObligationProof::Equivalent(proof);
                }
                if let (Some(surfaces), Some(store)) = (context.trait_surfaces, context.store.as_deref_mut()) {
                    for assumed_key in env.conformances().keys() {
                        if let Some(surface) = surfaces.get(&assumed_key.trait_ref.declaration) {
                            if let Some(signature) = &surface.generic_signature {
                                let contract_constraints =
                                    crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &assumed_key.subject, &assumed_key.trait_ref);
                                for constraint in contract_constraints {
                                    if let GenericConstraint::Equivalent { left: cl, right: cr } = constraint {
                                        if (cl == left && cr == right) || (cl == right && cr == left) {
                                            return GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            GenericObligationProof::Equivalent(GenericEquivalenceProof::NotProven)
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
                    return GenericObligationProof::Subtype(RelationOutcome::Refuted(crate::types::outcome::RelationFailure::Custom(
                        "equivalence failed during subtype normalization".into(),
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
                    return GenericObligationProof::Subtype(RelationOutcome::Refuted(crate::types::outcome::RelationFailure::Custom(
                        "equivalence failed during subtype normalization".into(),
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
                        let outcome =
                            crate::types::relation::check_subtype_bounded(store, hierarchy, sub_ty, sup_ty, &mut context.budget, &context.cancellation);
                        GenericObligationProof::Subtype(outcome)
                    } else {
                        GenericObligationProof::Subtype(RelationOutcome::InternalFailure("hierarchy or store is unavailable".into()))
                    }
                }
                _ => GenericObligationProof::Subtype(RelationOutcome::Refuted(crate::types::outcome::RelationFailure::Custom(
                    "non-canonical terms cannot be checked for subtyping".into(),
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
        let mut conformance_proofs = BTreeMap::new();
        for obligation in evidence.trait_header_contract.iter() {
            match prove_constraint(obligation, &empty_substitution, context) {
                GenericObligationProof::Conformance(GenericConformanceProof::Proven(proof)) => {
                    if let GenericConstraint::Conforms { subject, trait_ref } = obligation {
                        conformance_proofs.insert(GenericConformanceKey::new(subject.clone(), trait_ref.clone()), proof);
                    }
                }
                GenericObligationProof::Conformance(proof) => return Err(proof),
                GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven) => {}
                GenericObligationProof::Equivalent(proof) => return Err(map_equivalence_proof_to_conformance_proof(proof)),
                GenericObligationProof::Subtype(outcome) if outcome.is_proven() => {}
                GenericObligationProof::Subtype(outcome) => return Err(map_subtype_outcome_to_conformance_proof(outcome)),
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
        GenericEquivalenceProof::NotProven | GenericEquivalenceProof::Ambiguous => GenericConformanceProof::Missing,
        GenericEquivalenceProof::Blocked(reason) => GenericConformanceProof::Blocked(reason),
        GenericEquivalenceProof::Dynamic(obligation) => GenericConformanceProof::Dynamic(obligation),
        GenericEquivalenceProof::Recursive => GenericConformanceProof::Blocked(BlockReason::RecursiveFixpoint),
        GenericEquivalenceProof::Cancelled => GenericConformanceProof::Cancelled,
        GenericEquivalenceProof::BudgetExceeded(report) => GenericConformanceProof::BudgetExceeded(report),
        GenericEquivalenceProof::InternalFailure(msg) => GenericConformanceProof::InternalFailure(msg),
    }
}

fn map_subtype_outcome_to_conformance_proof(outcome: RelationOutcome<()>) -> GenericConformanceProof {
    match outcome {
        RelationOutcome::Proven { .. } => unreachable!(),
        RelationOutcome::Refuted(_) => GenericConformanceProof::Missing,
        RelationOutcome::DynamicBoundary(obligation) => GenericConformanceProof::Dynamic(obligation),
        RelationOutcome::Blocked(reason) => GenericConformanceProof::Blocked(reason),
        RelationOutcome::Cancelled => GenericConformanceProof::Cancelled,
        RelationOutcome::BudgetExceeded(report) => GenericConformanceProof::BudgetExceeded(report),
        RelationOutcome::InternalFailure(msg) => GenericConformanceProof::InternalFailure(msg.into_boxed_str()),
    }
}

fn evaluate_conformance_goal(key: &GenericConformanceKey, context: &mut ConformanceProofContext) -> GenericConformanceProof {
    // 1. Check lexical assumptions in the environment
    if let Some(env) = context.lexical_evidence {
        if let Some(assumed) = env.assumed_conformance(key) {
            return GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(assumed.clone()));
        }
        for equiv_subject in env.equivalent_terms(&key.subject) {
            let equiv_key = GenericConformanceKey::new(equiv_subject, key.trait_ref.clone());
            if let Some(assumed) = env.assumed_conformance(&equiv_key) {
                return GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(assumed.clone()));
            }
        }
        if let (Some(surfaces), Some(store)) = (context.trait_surfaces, context.store.as_deref_mut()) {
            for (assumed_key, assumed_evidence) in env.conformances() {
                if let Some(surface) = surfaces.get(&assumed_key.trait_ref.declaration) {
                    if let Some(reads) = &mut context.contextual_reads {
                        reads.trait_surfaces.insert(assumed_key.trait_ref.declaration.clone());
                    }
                    let same_subject = assumed_key.subject == key.subject || env.are_equivalent(&assumed_key.subject, &key.subject).is_proven();
                    if same_subject
                        && crate::traits::instantiated_supertrait_closure_observed(
                            surfaces,
                            &assumed_key.trait_ref,
                            store,
                            context.contextual_reads.as_mut().map(|reads| &mut reads.trait_surfaces),
                        )
                        .is_some_and(|supertraits| supertraits.iter().any(|supertrait| supertrait == &key.trait_ref))
                    {
                        return GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(assumed_evidence.clone()));
                    }
                    if let Some(signature) = &surface.generic_signature {
                        let contract_constraints =
                            crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &assumed_key.subject, &assumed_key.trait_ref);
                        for constraint in contract_constraints {
                            if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
                                if trait_ref == key.trait_ref && (subject == key.subject || env.are_equivalent(&subject, &key.subject).is_proven()) {
                                    return GenericConformanceProof::Proven(GenericConformanceEvidence::Assumed(assumed_evidence.clone()));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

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
                return GenericConformanceProof::Missing;
            };
            if !key.trait_ref.arguments.is_empty() || store.kind_of(target_type) != crate::types::id::KindId::TYPE {
                return GenericConformanceProof::Missing;
            }
            let satisfied = match kind {
                CompilerDerivedConformanceKind::Behavioral => !matches!(
                    store.get(target_type),
                    crate::types::store::TypeData::Never | crate::types::store::TypeData::Parameter(_)
                ),
                _ => crate::types::projection::is_protocol_form(store, target_type),
            };
            if !satisfied {
                return GenericConformanceProof::Missing;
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
                return GenericConformanceProof::Missing;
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
                return GenericConformanceProof::Missing;
            }
        }
    }

    // 2. Candidate collection across exact/conditional nominal sources and guarded derived rules
    let mut successes = Vec::new();
    let mut failure_proofs = Vec::new();
    let mut conflicting_impls = Vec::new();

    // 2A. Nominal conformance index lookup (exact / conditional)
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
                    let matches = index.query_exact_observed(
                        store,
                        target_type,
                        &key.trait_ref,
                        context.contextual_reads.as_mut().map(|reads| &mut reads.discovery),
                    );
                    match matches.len() {
                        0 => {
                            // No head names this trait: a conformance to a
                            // subtrait implies it. The subtrait conformance is
                            // proven in full first, so its impl constraints are
                            // discharged before the parent view is derived.
                            let mut child_refs: Vec<TraitRef> = Vec::new();
                            for head in index.query_target_observed(store, target_type, context.contextual_reads.as_mut().map(|reads| &mut reads.discovery)) {
                                if head.exact_trait_ref.declaration == key.trait_ref.declaration || child_refs.contains(&head.exact_trait_ref) {
                                    continue;
                                }
                                let implies = crate::traits::instantiated_supertrait_closure_observed(
                                    surfaces,
                                    &head.exact_trait_ref,
                                    store,
                                    context.contextual_reads.as_mut().map(|reads| &mut reads.trait_surfaces),
                                )
                                .is_some_and(|closure| closure.contains(&key.trait_ref));
                                if implies {
                                    child_refs.push(head.exact_trait_ref.clone());
                                }
                            }
                            let mut child_proven = false;
                            for child_ref in child_refs {
                                let child_key = GenericConformanceKey::new(key.subject.clone(), child_ref);
                                match prove_conformance_with_context(&child_key, context) {
                                    GenericConformanceProof::Proven(_) => child_proven = true,
                                    GenericConformanceProof::Missing => {}
                                    failure => failure_proofs.push(failure),
                                }
                            }
                            if child_proven {
                                let store = context.store.as_deref_mut().unwrap();
                                match crate::impls::resolve_conformance_evidence_with_surfaces(
                                    index,
                                    plans,
                                    surfaces,
                                    decls,
                                    store,
                                    hier,
                                    target_type,
                                    &key.trait_ref,
                                ) {
                                    crate::impls::ConformanceResolution::Proven(parent_ev) => match complete_exact_conformance_evidence(parent_ev, context) {
                                        GenericConformanceProof::Proven(evidence) => successes.push(evidence),
                                        failure => failure_proofs.push(failure),
                                    },
                                    other => failure_proofs.push(map_conformance_resolution_to_proof(other)),
                                }
                            }
                        }
                        1 => {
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
                                        let exact_res = crate::impls::resolve_conformance_evidence_with_surfaces(
                                            index,
                                            plans,
                                            surfaces,
                                            decls,
                                            store,
                                            hier,
                                            target_type,
                                            &key.trait_ref,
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
                                        let mut nested_evidences = Vec::with_capacity(constraints_vec.len());
                                        let mut failure_proof = None;

                                        for constraint in &constraints_vec {
                                            let obligation_proof = prove_constraint(constraint, &impl_bindings, context);
                                            match obligation_proof {
                                                GenericObligationProof::Conformance(GenericConformanceProof::Proven(ev)) => {
                                                    nested_evidences.push(NestedGenericEvidence::Conformance(ev));
                                                }
                                                GenericObligationProof::Conformance(failing) => {
                                                    failure_proof = Some(failing);
                                                    break;
                                                }
                                                GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven) => {
                                                    nested_evidences.push(NestedGenericEvidence::Equivalent);
                                                }
                                                GenericObligationProof::Equivalent(failing) => {
                                                    failure_proof = Some(map_equivalence_proof_to_conformance_proof(failing));
                                                    break;
                                                }
                                                GenericObligationProof::Subtype(outcome) => {
                                                    if outcome.is_proven() {
                                                        nested_evidences.push(NestedGenericEvidence::Subtype);
                                                    } else {
                                                        failure_proof = Some(map_subtype_outcome_to_conformance_proof(outcome));
                                                        break;
                                                    }
                                                }
                                            }
                                        }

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
                                            let exact_res = crate::impls::resolve_conformance_evidence_with_surfaces(
                                                index,
                                                plans,
                                                surfaces,
                                                decls,
                                                store,
                                                hier,
                                                target_type,
                                                &key.trait_ref,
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
                if let TypeTerm::Canonical(target_type) = key.subject {
                    let mut impl_bindings = TypeSubstitution::new();
                    impl_bindings.bind(rule.target_parameter, target_type);

                    let instantiated_trait_ref = if let Some(store) = context.store.as_deref_mut() {
                        substitute_trait_ref(&rule.trait_ref, &impl_bindings, store)
                    } else {
                        rule.trait_ref.clone()
                    };

                    if instantiated_trait_ref == key.trait_ref {
                        let constraints_vec = rule.generic_signature.constraints.to_vec();
                        let mut nested_evidences = Vec::with_capacity(constraints_vec.len());
                        let mut failure_proof = None;

                        for constraint in &constraints_vec {
                            let obligation_proof = prove_constraint(constraint, &impl_bindings, context);
                            match obligation_proof {
                                GenericObligationProof::Conformance(GenericConformanceProof::Proven(ev)) => {
                                    nested_evidences.push(NestedGenericEvidence::Conformance(ev));
                                }
                                GenericObligationProof::Conformance(failing) => {
                                    failure_proof = Some(failing);
                                    break;
                                }
                                GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven) => {
                                    nested_evidences.push(NestedGenericEvidence::Equivalent);
                                }
                                GenericObligationProof::Equivalent(failing) => {
                                    failure_proof = Some(map_equivalence_proof_to_conformance_proof(failing));
                                    break;
                                }
                                GenericObligationProof::Subtype(outcome) => {
                                    if outcome.is_proven() {
                                        nested_evidences.push(NestedGenericEvidence::Subtype);
                                    } else {
                                        failure_proof = Some(map_subtype_outcome_to_conformance_proof(outcome));
                                        break;
                                    }
                                }
                            }
                        }

                        if failure_proof.is_none()
                            && let Some(surface) = surfaces.get(&key.trait_ref.declaration)
                            && let Some(signature) = &surface.generic_signature
                            && !signature.constraints.is_empty()
                        {
                            let contract_constraints = if let Some(store) = context.store.as_deref_mut() {
                                let raw = crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &key.subject, &key.trait_ref);
                                let staged_associated_types: crate::checker::analysis_map::AnalysisMap<_, _> = rule
                                    .associated_type_plan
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
                                    .collect();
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
                                            .with_current_exact_evidence(target_type, &key.trait_ref, &staged_associated_types);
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
                                                        N::Ambiguous(_) => GenericConformanceProof::Missing,
                                                        N::Normalized(_) | N::Symbolic(_) => unreachable!("successful normalization returned as an error"),
                                                    });
                                                    break;
                                                }
                                            }
                                        }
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
                                for constraint in &contract_constraints {
                                    let obligation_proof = prove_constraint(constraint, &empty_subst, context);
                                    match obligation_proof {
                                        GenericObligationProof::Conformance(GenericConformanceProof::Proven(_))
                                        | GenericObligationProof::Equivalent(GenericEquivalenceProof::Proven) => {}
                                        GenericObligationProof::Subtype(outcome) if outcome.is_proven() => {}
                                        GenericObligationProof::Conformance(failing) => {
                                            failure_proof = Some(failing);
                                            break;
                                        }
                                        GenericObligationProof::Equivalent(failing) => {
                                            failure_proof = Some(map_equivalence_proof_to_conformance_proof(failing));
                                            break;
                                        }
                                        GenericObligationProof::Subtype(outcome) => {
                                            failure_proof = Some(map_subtype_outcome_to_conformance_proof(outcome));
                                            break;
                                        }
                                    }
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

    // 3. Classify candidate successes / coherence / failures
    if successes.len() == 1 {
        return GenericConformanceProof::Proven(successes.remove(0));
    }
    if successes.len() > 1 {
        return GenericConformanceProof::CoherenceConflict(conflicting_impls.into_boxed_slice());
    }

    for failure in &failure_proofs {
        if matches!(failure, GenericConformanceProof::BudgetExceeded(_)) {
            return failure.clone();
        }
    }
    for failure in &failure_proofs {
        if matches!(failure, GenericConformanceProof::Cancelled) {
            return failure.clone();
        }
    }
    for failure in &failure_proofs {
        if matches!(failure, GenericConformanceProof::InternalFailure(_)) {
            return failure.clone();
        }
    }
    for failure in &failure_proofs {
        if matches!(failure, GenericConformanceProof::Blocked(_)) {
            return failure.clone();
        }
    }
    for failure in &failure_proofs {
        if matches!(failure, GenericConformanceProof::Dynamic(_)) {
            return failure.clone();
        }
    }
    for failure in &failure_proofs {
        if matches!(failure, GenericConformanceProof::Incomplete(_)) {
            return failure.clone();
        }
    }
    for failure in &failure_proofs {
        if matches!(failure, GenericConformanceProof::Unknown(_)) {
            return failure.clone();
        }
    }
    GenericConformanceProof::Missing
}

/// Recursive conformance proof query evaluated under an explicit session context.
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

    if let Some(state) = context.memo.get(key) {
        match state {
            ProofMemoState::Visiting => return GenericConformanceProof::Blocked(BlockReason::RecursiveFixpoint),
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
    context.memo.insert(key.clone(), ProofMemoState::Completed(proof.clone()));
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
                GenericConformanceProof::Missing,
                "receiver assumption must not cross owner, side, or role: {changed_subject:?}"
            );
        }
        let other_trait = TraitRef::new(declaration("OtherTrait"), Vec::<TypeId>::new());
        assert_eq!(
            prove(&symbolic_subject, &other_trait, &environment, &surfaces, &mut store),
            GenericConformanceProof::Missing,
            "receiver assumption must preserve exact trait identity"
        );
    }
}
