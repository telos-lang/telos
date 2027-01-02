//! Bounded source index for trait-evidenced ordinary member dispatch.
//!
//! This index is deliberately only a discovery product.  It answers which
//! conformance requirements could be relevant for a receiver family and
//! selector; exact target matching and P2 conformance evidence remain the
//! authority for deciding whether a candidate is usable.

use crate::checker::analysis_map::AnalysisMap;
use crate::db::ProductFingerprint;
use crate::declarations::DeclarationTypeTable;
use crate::generic_evidence::{GenericConformanceEvidence, GenericConformanceKey, GenericConformanceProof, GenericEvidenceEnvironment};
use crate::identity::{CallableId, ConformanceHeadId, DataComponentId, DeclarationId, DispatchSide, ImplId, TypeId, VariantId};
use crate::impls::{ConformanceIndex, ConformanceTarget, RequirementSelectionTemplate};
use crate::signature::CallableSemanticSignature;
use crate::traits::{TraitRef, TraitRequirementId, TraitSurfaceTable};
use crate::types::evidence::UnknownReason;
use crate::types::outcome::{BlockReason, BudgetReport, DynamicBoundaryObligation};
use crate::types::relation::TypeHierarchy;
use crate::types::store::{TypeData, TypeStore};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use telos_common::selector::Selector;

/// Coarse target family used to bound ordinary trait-dispatch discovery.
///
/// Generic applications are bucketed by their nominal declaration while an
/// exact enum case remains exact.  The latter is important: a conformance for
/// one case must not become a conformance for the enum root or a sibling case.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TraitDispatchTargetFamily {
    Declaration(DeclarationId),
    ExactEnumCase(VariantId),
}

impl From<&ConformanceTarget> for TraitDispatchTargetFamily {
    fn from(target: &ConformanceTarget) -> Self {
        match target {
            ConformanceTarget::Declaration(declaration) => Self::Declaration(declaration.clone()),
            ConformanceTarget::ExactEnumCase(variant) => Self::ExactEnumCase(variant.clone()),
        }
    }
}

/// Stable ordinary lookup bucket key.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TraitDispatchBucketKey {
    pub target_family: TraitDispatchTargetFamily,
    pub selector: Selector,
    pub side: DispatchSide,
}

/// One body-independent source contribution to a trait-dispatch bucket.
///
/// This is not conformance evidence.  In particular, incomplete conformances
/// may still be retained here so the exact query can preserve their proof
/// state instead of confusing them with an absent source contribution.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TraitDispatchContribution {
    pub head_id: ConformanceHeadId,
    pub target_family: TraitDispatchTargetFamily,
    pub trait_declaration: DeclarationId,
    pub requirement: TraitRequirementId,
    pub selector: Selector,
    pub side: DispatchSide,
}

/// Immutable, deterministic discovery index for ordinary trait dispatch.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TraitDispatchIndex {
    buckets: crate::ordered_map::OrderedMap<TraitDispatchBucketKey, Box<[TraitDispatchContribution]>>,
    fingerprint: ProductFingerprint,
}

#[derive(Debug)]
pub(crate) enum FrozenTraitDispatchIndexError {
    Allocation(telos_type_meta::allocation::AllocationError),
    DuplicateBucket,
}

/// Borrowed immutable semantic inputs used by checker body analysis. The view
/// contains no mutable cache and does not replace any P1/P2 product.
pub struct ConformanceSemanticView<'a> {
    pub trait_dispatch: &'a TraitDispatchIndex,
    pub conformance_index: &'a ConformanceIndex,
    pub witness_plans: &'a crate::impls::ConformanceWitnessPlans,
    pub trait_surfaces: &'a TraitSurfaceTable,
    pub derived_conformance_rules: &'a crate::derived_conformance::DerivedConformanceRuleIndex,
    /// Prepared authority for these exact immutable discovery tables.
    pub derived_candidates: Option<&'a DerivedDispatchCandidateAuthority<'a>>,
    /// Optional view of current declaration-owned callable results. It is
    /// supplied only after the session's callable-result refresh so dispatch
    /// can project inferred trait-default returns without storing a second
    /// copy in trait/conformance products.
    pub callable_signatures: Option<&'a crate::signature::CallableSignatureTable>,
}

/// Returns the exact `ConformanceDispatch` dependency fingerprint for one impl.
/// Source plans own their semantic contract fingerprint; guarded derived rules
/// retain their existing independent fingerprint authority. Every consumer of
/// that dependency (live view, artifact aggregate) must go through this rule.
pub(crate) fn conformance_dispatch_fingerprint(
    witness_plans: &crate::impls::ConformanceWitnessPlans,
    derived_conformance_rules: &crate::derived_conformance::DerivedConformanceRuleIndex,
    impl_id: &ConformanceHeadId,
) -> Option<ProductFingerprint> {
    witness_plans
        .get(impl_id)
        .map(|plan| plan.fingerprint)
        .or_else(|| derived_conformance_rules.get_rule(impl_id).map(|rule| rule.fingerprint))
}

/// Revision-local immutable index of nonempty guarded discovery buckets.
/// The borrowed tables cannot change while this authority is live. The
/// session prepares it after forming their semantic product rows; later
/// interning preserves the meaning of existing type/parameter identities.
/// No receiver, proof, TypeId or global cache is retained.
pub struct DerivedDispatchCandidateAuthority<'a> {
    surfaces: &'a TraitSurfaceTable,
    rules: &'a crate::derived_conformance::DerivedConformanceRuleIndex,
    fingerprints: BTreeMap<Selector, BTreeMap<DispatchSide, ProductFingerprint>>,
    rest_selector_bases: std::collections::BTreeSet<(telos_common::selector::SelectorBase, DispatchSide)>,
}

fn derived_candidate_hasher(selector: &Selector, side: DispatchSide) -> telos_type_meta::stable_hash::StableHasher {
    let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
    "derived-dispatch-candidates-v1".hash(&mut hasher);
    selector.hash(&mut hasher);
    side.hash(&mut hasher);
    hasher
}

fn finish_derived_candidate(hasher: telos_type_meta::stable_hash::StableHasher) -> ProductFingerprint {
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

fn derived_candidate_fingerprint_uncached(
    surfaces: &TraitSurfaceTable,
    rules: &crate::derived_conformance::DerivedConformanceRuleIndex,
    selector: &Selector,
    side: DispatchSide,
    store: &TypeStore,
) -> ProductFingerprint {
    let mut hasher = derived_candidate_hasher(selector, side);
    for (declaration, requirements) in surfaces.requirements_for_selector(selector, side) {
        let bucket = rules.rules_for_trait(&declaration);
        if bucket.is_empty() {
            continue;
        }
        declaration.hash(&mut hasher);
        requirements.hash(&mut hasher);
        if let Some(surface) = surfaces.get(&declaration) {
            crate::db::fingerprint::trait_surface_product_fingerprint(surface, store).hash(&mut hasher);
        }
        bucket.len().hash(&mut hasher);
        for rule in bucket {
            rule.head_id.hash(&mut hasher);
            rule.fingerprint.hash(&mut hasher);
        }
    }
    finish_derived_candidate(hasher)
}

impl<'a> DerivedDispatchCandidateAuthority<'a> {
    pub(crate) fn new(surfaces: &'a TraitSurfaceTable, rules: &'a crate::derived_conformance::DerivedConformanceRuleIndex, store: &TypeStore) -> Self {
        #[cfg(feature = "perf-observability")]
        let perf = telos_observability::PerfContext::current_thread();
        #[cfg(feature = "perf-observability")]
        let started = perf.collects_details().then(std::time::Instant::now);
        let guarded_traits = rules.iter().map(|rule| &rule.trait_ref.declaration).collect::<std::collections::BTreeSet<_>>();
        let mut surface_fingerprints = BTreeMap::new();
        let mut selectors = std::collections::BTreeSet::new();
        let mut rest_selector_bases = std::collections::BTreeSet::new();
        for declaration in guarded_traits {
            if let Some(surface) = surfaces.get(declaration) {
                surface_fingerprints.insert(declaration, crate::db::fingerprint::trait_surface_product_fingerprint(surface, store));
                for (_, member) in surface.iter() {
                    selectors.insert((member.requirement.selector.clone(), member.requirement.side));
                    if member
                        .signature
                        .parameters
                        .iter()
                        .any(|parameter| parameter.rest != telos_ast::ast::RestMode::None)
                    {
                        rest_selector_bases.insert((member.requirement.selector.base.clone(), member.requirement.side));
                    }
                }
            }
        }
        #[cfg(feature = "perf-observability")]
        let selector_count = selectors.len();
        let mut fingerprints = BTreeMap::<Selector, BTreeMap<DispatchSide, ProductFingerprint>>::new();
        for (selector, side) in selectors {
            let mut hasher = derived_candidate_hasher(&selector, side);
            // Preserve the old canonical-first, then local index ordering.
            for (declaration, requirements) in surfaces.requirements_for_selector(&selector, side) {
                let bucket = rules.rules_for_trait(&declaration);
                if bucket.is_empty() {
                    continue;
                }
                declaration.hash(&mut hasher);
                requirements.hash(&mut hasher);
                if let Some(fingerprint) = surface_fingerprints.get(&declaration) {
                    fingerprint.hash(&mut hasher);
                }
                bucket.len().hash(&mut hasher);
                for rule in bucket {
                    rule.head_id.hash(&mut hasher);
                    rule.fingerprint.hash(&mut hasher);
                }
            }
            fingerprints.entry(selector).or_default().insert(side, finish_derived_candidate(hasher));
        }
        #[cfg(feature = "perf-observability")]
        if let Some(started) = started {
            perf.record_distribution_sample(
                "derived_dispatch.authority_build_ns",
                u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX),
            );
            perf.record_distribution_sample("derived_dispatch.authority_populated_buckets", selector_count as u64);
            perf.record_distribution_sample("derived_dispatch.authority_surface_hashes", surface_fingerprints.len() as u64);
        }
        Self {
            surfaces,
            rules,
            fingerprints,
            rest_selector_bases,
        }
    }

    fn has_rest_candidates(&self, selector: &Selector, side: DispatchSide) -> bool {
        self.rest_selector_bases.contains(&(selector.base.clone(), side))
    }

    fn fingerprint(&self, selector: &Selector, side: DispatchSide) -> ProductFingerprint {
        self.fingerprints
            .get(selector)
            .and_then(|sides| sides.get(&side))
            .copied()
            .unwrap_or_else(|| finish_derived_candidate(derived_candidate_hasher(selector, side)))
    }
}

impl ConformanceSemanticView<'_> {
    /// Returns the dependency fingerprint for one exact conformance view.
    pub fn fingerprint_for(&self, impl_id: &ConformanceHeadId) -> Option<ProductFingerprint> {
        conformance_dispatch_fingerprint(self.witness_plans, self.derived_conformance_rules, impl_id)
    }

    pub fn bucket_fingerprint(&self, key: &TraitDispatchBucketKey) -> ProductFingerprint {
        self.trait_dispatch.bucket_fingerprint(key)
    }

    /// Session-local guarded discovery; no receiver-specific proof is cached.
    pub(crate) fn derived_candidate_fingerprint(&self, selector: &Selector, side: DispatchSide, store: &TypeStore) -> ProductFingerprint {
        if let Some(authority) = self.derived_candidates {
            assert!(
                std::ptr::eq(authority.surfaces, self.trait_surfaces) && std::ptr::eq(authority.rules, self.derived_conformance_rules),
                "derived discovery authority belongs to different tables"
            );
            if !authority.has_rest_candidates(selector, side) {
                return authority.fingerprint(selector, side);
            }
        }
        derived_candidate_fingerprint_uncached(self.trait_surfaces, self.derived_conformance_rules, selector, side, store)
    }

    pub fn fingerprint(&self, store: &crate::types::store::TypeStore) -> ProductFingerprint {
        let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
        self.trait_dispatch.fingerprint().raw().hash(&mut hasher);
        for (impl_id, plan) in self.witness_plans {
            impl_id.hash(&mut hasher);
            plan.fingerprint.raw().hash(&mut hasher);
        }
        for (declaration, surface) in self.trait_surfaces.iter() {
            declaration.hash(&mut hasher);
            crate::db::fingerprint::trait_surface_product_fingerprint(surface, store)
                .raw()
                .hash(&mut hasher);
        }
        for rule in self.derived_conformance_rules.iter() {
            rule.fingerprint.raw().hash(&mut hasher);
        }
        ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
    }
}

impl TraitDispatchIndex {
    pub fn build(conformance_index: &ConformanceIndex, trait_surfaces: &TraitSurfaceTable) -> Self {
        let mut buckets: BTreeMap<TraitDispatchBucketKey, Vec<TraitDispatchContribution>> = BTreeMap::new();
        for (impl_id, contribution) in conformance_index.iter().filter(|(_, contribution)| contribution.is_lookup_eligible()) {
            let target_family = TraitDispatchTargetFamily::from(&contribution.target);
            let Some(surface) = trait_surfaces.get(&contribution.trait_ref.declaration) else {
                continue;
            };
            for (requirement, member) in surface.iter() {
                let entry = TraitDispatchContribution {
                    head_id: impl_id.clone(),
                    target_family: target_family.clone(),
                    trait_declaration: contribution.trait_ref.declaration.clone(),
                    requirement: requirement.clone(),
                    selector: member.requirement.selector.clone(),
                    side: member.requirement.side,
                };
                buckets
                    .entry(TraitDispatchBucketKey {
                        target_family: target_family.clone(),
                        selector: entry.selector.clone(),
                        side: entry.side,
                    })
                    .or_default()
                    .push(entry);
            }
        }

        let buckets = buckets
            .into_iter()
            .map(|(key, mut entries)| {
                entries.sort();
                entries.dedup();
                (key, entries.into_boxed_slice())
            })
            .collect::<BTreeMap<_, _>>();
        let buckets = crate::ordered_map::OrderedMap::from(buckets);
        let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
        hash_ordered_buckets(&buckets, &mut hasher);
        Self {
            buckets,
            fingerprint: ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128())),
        }
    }

    pub(crate) fn build_with_allocation_budget(
        conformance_index: &ConformanceIndex,
        trait_surfaces: &TraitSurfaceTable,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, FrozenTraitDispatchIndexError> {
        let mut count = 0usize;
        for (_, contribution) in conformance_index.iter().filter(|(_, contribution)| contribution.is_lookup_eligible()) {
            let Some(surface) = trait_surfaces.get(&contribution.trait_ref.declaration) else {
                continue;
            };
            count = count.checked_add(surface.members.len()).ok_or(FrozenTraitDispatchIndexError::Allocation(
                telos_type_meta::allocation::AllocationError::Overflow,
            ))?;
        }
        let mut flattened = allocations
            .vector::<(TraitDispatchBucketKey, TraitDispatchContribution)>(count)
            .map_err(FrozenTraitDispatchIndexError::Allocation)?;
        for (impl_id, contribution) in conformance_index.iter().filter(|(_, contribution)| contribution.is_lookup_eligible()) {
            let Some(surface) = trait_surfaces.get(&contribution.trait_ref.declaration) else {
                continue;
            };
            for (requirement, member) in surface.iter() {
                let target_for_entry = clone_target_family_with_allocation_budget(&contribution.target, allocations)?;
                let target_for_key = clone_target_family_from_family_with_allocation_budget(&target_for_entry, allocations)?;
                let trait_declaration = contribution
                    .trait_ref
                    .declaration
                    .clone_with_allocation_budget(allocations)
                    .map_err(FrozenTraitDispatchIndexError::Allocation)?;
                let requirement = requirement
                    .clone_with_allocation_budget(allocations)
                    .map_err(FrozenTraitDispatchIndexError::Allocation)?;
                let selector = crate::traits::clone_selector_with_allocation_budget(&member.requirement.selector, allocations)
                    .map_err(FrozenTraitDispatchIndexError::Allocation)?;
                let impl_id = impl_id
                    .clone_with_allocation_budget(allocations)
                    .map_err(FrozenTraitDispatchIndexError::Allocation)?;
                let entry = TraitDispatchContribution {
                    head_id: impl_id,
                    target_family: target_for_entry,
                    trait_declaration,
                    requirement,
                    selector,
                    side: member.requirement.side,
                };
                let selector_for_key =
                    crate::traits::clone_selector_with_allocation_budget(&entry.selector, allocations).map_err(FrozenTraitDispatchIndexError::Allocation)?;
                let key = TraitDispatchBucketKey {
                    target_family: target_for_key,
                    selector: selector_for_key,
                    side: entry.side,
                };
                flattened.push((key, entry));
            }
        }
        flattened.sort_unstable();
        flattened.dedup();
        let bucket_count = flattened
            .windows(2)
            .filter(|pair| pair[0].0 != pair[1].0)
            .count()
            .checked_add(usize::from(!flattened.is_empty()))
            .ok_or(FrozenTraitDispatchIndexError::Allocation(
                telos_type_meta::allocation::AllocationError::Overflow,
            ))?;
        let mut buckets = allocations
            .vector::<(TraitDispatchBucketKey, Box<[TraitDispatchContribution]>)>(bucket_count)
            .map_err(FrozenTraitDispatchIndexError::Allocation)?;
        while let Some((last_key, last_contrib)) = flattened.pop() {
            let additional_count = flattened.iter().rev().take_while(|(k, _)| k == &last_key).count();
            let total_count = additional_count + 1;
            let mut contributions = allocations
                .vector::<TraitDispatchContribution>(total_count)
                .map_err(FrozenTraitDispatchIndexError::Allocation)?;
            for _ in 0..additional_count {
                contributions.push(flattened.pop().unwrap().1);
            }
            contributions.push(last_contrib);
            contributions.reverse();
            let contributions = allocations.boxed_slice(contributions).map_err(FrozenTraitDispatchIndexError::Allocation)?;
            buckets.push((last_key, contributions));
        }
        buckets.reverse();
        let buckets = crate::ordered_map::OrderedMap::from_frozen_entries_with_allocation_budget(buckets, allocations).map_err(|error| match error {
            crate::ordered_map::FrozenOrderedMapError::Allocation(error) => FrozenTraitDispatchIndexError::Allocation(error),
            crate::ordered_map::FrozenOrderedMapError::DuplicateKey => FrozenTraitDispatchIndexError::DuplicateBucket,
        })?;
        let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
        hash_ordered_buckets(&buckets, &mut hasher);
        Ok(Self {
            buckets,
            fingerprint: ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128())),
        })
    }

    pub fn candidates_for(&self, target_family: &TraitDispatchTargetFamily, selector: &Selector, side: DispatchSide) -> &[TraitDispatchContribution] {
        self.buckets
            .get(&TraitDispatchBucketKey {
                target_family: target_family.clone(),
                selector: selector.clone(),
                side,
            })
            .map(Box::as_ref)
            .unwrap_or(&[])
    }

    pub fn buckets(&self) -> &crate::ordered_map::OrderedMap<TraitDispatchBucketKey, Box<[TraitDispatchContribution]>> {
        &self.buckets
    }

    pub fn bucket_fingerprint(&self, key: &TraitDispatchBucketKey) -> ProductFingerprint {
        let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
        key.hash(&mut hasher);
        if let Some(entries) = self.buckets.get(key) {
            entries.hash(&mut hasher);
        }
        ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
    }

    pub fn fingerprint(&self) -> ProductFingerprint {
        self.fingerprint
    }

    pub fn len(&self) -> usize {
        self.buckets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buckets.is_empty()
    }
}

fn hash_ordered_buckets(buckets: &crate::ordered_map::OrderedMap<TraitDispatchBucketKey, Box<[TraitDispatchContribution]>>, hasher: &mut impl Hasher) {
    buckets.len().hash(hasher);
    for (key, contributions) in buckets {
        key.hash(hasher);
        contributions.hash(hasher);
    }
}

fn clone_target_family_with_allocation_budget(
    target: &ConformanceTarget,
    allocations: &mut telos_type_meta::allocation::AllocationBudget,
) -> Result<TraitDispatchTargetFamily, FrozenTraitDispatchIndexError> {
    Ok(match target {
        ConformanceTarget::Declaration(declaration) => TraitDispatchTargetFamily::Declaration(
            declaration
                .clone_with_allocation_budget(allocations)
                .map_err(FrozenTraitDispatchIndexError::Allocation)?,
        ),
        ConformanceTarget::ExactEnumCase(variant) => TraitDispatchTargetFamily::ExactEnumCase(
            variant
                .clone_with_allocation_budget(allocations)
                .map_err(FrozenTraitDispatchIndexError::Allocation)?,
        ),
    })
}

fn clone_target_family_from_family_with_allocation_budget(
    family: &TraitDispatchTargetFamily,
    allocations: &mut telos_type_meta::allocation::AllocationBudget,
) -> Result<TraitDispatchTargetFamily, FrozenTraitDispatchIndexError> {
    Ok(match family {
        TraitDispatchTargetFamily::Declaration(declaration) => TraitDispatchTargetFamily::Declaration(
            declaration
                .clone_with_allocation_budget(allocations)
                .map_err(FrozenTraitDispatchIndexError::Allocation)?,
        ),
        TraitDispatchTargetFamily::ExactEnumCase(variant) => TraitDispatchTargetFamily::ExactEnumCase(
            variant
                .clone_with_allocation_budget(allocations)
                .map_err(FrozenTraitDispatchIndexError::Allocation)?,
        ),
    })
}

/// One exact, proven trait requirement exposed by ordinary lookup.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitEvidencedMemberCandidate {
    pub exact_target: TypeId,
    pub exact_trait_ref: TraitRef,
    pub requirement: TraitRequirementId,
    pub source_impl: ImplId,
    pub source_head: ConformanceHeadId,
    pub evidence: GenericConformanceEvidence,
    pub evidence_fingerprint: ProductFingerprint,
    pub selection: RequirementSelectionTemplate,
    pub signature: CallableSemanticSignature,
    pub requirement_targets: AnalysisMap<TraitRequirementId, RequirementSelectionTemplate>,
    pub convergence: TraitDispatchConvergenceKey,
}

/// Semantic identity used when several proven trait requirements expose one
/// ordinary selector. It distinguishes detached conformance callables and
/// defaults from shared inherent/data capabilities.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TraitDispatchConvergenceKey {
    Inherent(CallableId),
    ConditionalInherent {
        callable: CallableId,
        impl_id: ImplId,
        applicability_fingerprint: ProductFingerprint,
    },
    DataComponent(DataComponentId),
    ConformanceCallable(CallableId),
    TraitDefault {
        callable: CallableId,
        evidence_fingerprint: ProductFingerprint,
    },
}

/// Per-expression semantic selection produced after exact P1/P2 proof.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitDispatchSelection {
    pub source_impl: ImplId,
    pub source_head: ConformanceHeadId,
    pub exact_target: TypeId,
    pub exact_trait_ref: TraitRef,
    pub requirement: TraitRequirementId,
    pub callable: Option<CallableId>,
    pub signature: CallableSemanticSignature,
    pub evidence_fingerprint: ProductFingerprint,
    /// Canonical proof product authorizing this selection, including any
    /// guarded rule substitution and nested conformance evidence.
    pub evidence: GenericConformanceEvidence,
    pub selection: RequirementSelectionTemplate,
    pub requirement_targets: AnalysisMap<TraitRequirementId, RequirementSelectionTemplate>,
}

/// Assumed trait dispatch selection produced from a generic direct conformance bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssumedTraitDispatchSelection {
    pub conformance: GenericConformanceKey,
    pub requirement: TraitRequirementId,
    pub signature: CallableSemanticSignature,
}

/// Dispatch through an existential receiver (`any Tr`). The packed value
/// carries its own conformance evidence for `trait_ref`, so no caller-supplied
/// evidence or exact impl is selected here: runtime unpacks the receiver and
/// invokes `requirement` through the packed environment. `Self` in the result
/// is erased to the existential type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExistentialDispatchSelection {
    /// The exact trait reference of the receiver's existential type.
    pub trait_ref: TraitRef,
    /// The requirement selected from the elaborated surface of `trait_ref`,
    /// possibly inherited from a supertrait.
    pub requirement: TraitRequirementId,
    /// The requirement contract as seen through `trait_ref`.
    pub signature: CallableSemanticSignature,
}

/// The semantic origins of a trait-dispatch expression. Abstract sites
/// inside a checked default carry only their canonical requirement; ordinary
/// sites carry exact conformance evidence and the selected target; assumed sites
/// carry the generic conformance assumption and resolved requirement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TraitDispatchSite {
    AbstractRequirement {
        requirement: TraitRequirementId,
    },
    Evidenced(TraitDispatchSelection),
    Assumed(AssumedTraitDispatchSelection),
    /// A lexical header obligation, distinct from a direct assumed slot.
    /// Executable and portable consumers must authenticate the suffix before use.
    HeaderAssumed {
        coordinate: crate::generic_evidence::HeaderWitnessCoordinate,
        signature: CallableSemanticSignature,
    },
    /// Dispatch through the packed evidence of an existential receiver.
    Existential(ExistentialDispatchSelection),
}

/// Proof-aware result of bounded trait-evidenced discovery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TraitDispatchResolution {
    Found(TraitDispatchSelection),
    Ambiguous(Box<[TraitEvidencedMemberCandidate]>),
    CoherenceConflict(Box<[ImplId]>),
    Missing,
    Incomplete(ImplId),
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

/// Terminal proof state retained when ordinary member discovery found a trait
/// candidate but could not produce executable conformance evidence. This is
/// deliberately distinct from runtime-dynamic dispatch. Conditional inherent
/// candidates that stay unresolved share this set, so every consumer handles
/// one terminal vocabulary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TraitDispatchTerminal {
    Incomplete(ImplId),
    CoherenceConflict(Box<[ImplId]>),
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

impl TraitDispatchTerminal {
    /// Projects an unresolved inherent applicability state into the shared
    /// terminal set. Only the terminal variants reach this projection; a proven
    /// positive or negative result is never a terminal and maps to an internal
    /// failure rather than a silent choice.
    pub(crate) fn from_inherent_applicability(outcome: crate::impls::ImplApplicabilityResult) -> Self {
        use crate::impls::ImplApplicabilityResult;
        match outcome {
            // Ambiguous evidence is not yet constructed by the generic proof, so
            // it has no dedicated terminal slot. It stays unresolved as unknown.
            ImplApplicabilityResult::Ambiguous(_) => Self::Unknown(UnknownReason::InferenceAmbiguous),
            ImplApplicabilityResult::Incomplete(impl_id) => Self::Incomplete(impl_id),
            ImplApplicabilityResult::CoherenceConflict(impls) => Self::CoherenceConflict(impls),
            ImplApplicabilityResult::Unknown(reason) => Self::Unknown(reason),
            ImplApplicabilityResult::Blocked(reason) => Self::Blocked(reason),
            ImplApplicabilityResult::Dynamic(obligation) => Self::Dynamic(obligation),
            ImplApplicabilityResult::Cancelled => Self::Cancelled,
            ImplApplicabilityResult::BudgetExceeded(report) => Self::BudgetExceeded(report),
            ImplApplicabilityResult::InternalFailure(message) => Self::InternalFailure(message.into_boxed_str()),
            ImplApplicabilityResult::Applicable(_) | ImplApplicabilityResult::NotApplicable => {
                Self::InternalFailure("non-terminal applicability was projected as a terminal".into())
            }
        }
    }
}

/// Computes the bounded target-family bucket for an ordinary receiver.
pub fn target_family_for_receiver(store: &TypeStore, receiver: TypeId) -> Option<TraitDispatchTargetFamily> {
    match store.get(receiver) {
        TypeData::ExactCase { variant, .. } => Some(TraitDispatchTargetFamily::ExactEnumCase(store.variant_identity(*variant).clone())),
        _ => store
            .nominal_origin_declaration(receiver)
            .cloned()
            .or_else(|| crate::impls::structural_behavior_owner(store, receiver))
            .map(TraitDispatchTargetFamily::Declaration),
    }
}

/// Resolves ordinary trait candidates using only the immutable discovery index
/// and exact P1/P2 products. The caller supplies a mutable cloned store when
/// resolving from a snapshot, matching the existing pure exact-evidence query.
pub fn resolve_trait_evidenced_candidates(
    index: &TraitDispatchIndex,
    conformance_index: &ConformanceIndex,
    plans: &crate::impls::ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    derived_rules: &crate::derived_conformance::DerivedConformanceRuleIndex,
    lexical_evidence: Option<&GenericEvidenceEnvironment>,
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    receiver: TypeId,
    selector: &Selector,
    side: DispatchSide,
) -> TraitDispatchResolution {
    resolve_trait_evidenced_candidates_with_reads(
        index,
        conformance_index,
        plans,
        trait_surfaces,
        derived_rules,
        lexical_evidence,
        declarations,
        store,
        hierarchy,
        receiver,
        selector,
        side,
        None,
        None,
    )
}

/// Observes attempted contextual proof propositions, including rejected
/// candidates. The caller owns the frontier; no global proof is published.
/// When `control` is supplied, every candidate conformance proof shares the
/// caller's query budget and cancellation token.
pub(crate) fn resolve_trait_evidenced_candidates_with_reads(
    index: &TraitDispatchIndex,
    conformance_index: &ConformanceIndex,
    plans: &crate::impls::ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    derived_rules: &crate::derived_conformance::DerivedConformanceRuleIndex,
    lexical_evidence: Option<&GenericEvidenceEnvironment>,
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    receiver: TypeId,
    selector: &Selector,
    side: DispatchSide,
    mut reads: Option<&mut crate::generic_evidence::ContextualProofReads>,
    mut control: Option<(&mut crate::types::outcome::QueryBudget, &crate::types::outcome::CancellationToken)>,
) -> TraitDispatchResolution {
    let target_family = target_family_for_receiver(store, receiver);
    let mut candidate_goals = std::collections::BTreeSet::new();
    // Source surfaces own selector discovery. Explicit conformance products
    // and guarded-rule consequents contribute only possible canonical trait
    // goals; neither is treated as evidence until the generic proof authority
    // resolves that goal below.
    for (trait_declaration, requirements) in trait_surfaces.requirements_for_selector(selector, side) {
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TraitSurfacesExamined, 1);
        if let Some(target_family) = target_family.as_ref() {
            let mut families = vec![target_family.clone()];
            if let TraitDispatchTargetFamily::ExactEnumCase(variant) = target_family {
                families.push(TraitDispatchTargetFamily::Declaration(variant.owner.clone()));
            }
            for family in &families {
                let mut requirement_selectors = std::collections::BTreeSet::new();
                for requirement in &requirements {
                    requirement_selectors.insert(&requirement.selector);
                }
                for req_selector in requirement_selectors {
                    for contribution in index.candidates_for(family, req_selector, side) {
                        if contribution.trait_declaration != trait_declaration {
                            continue;
                        }
                        let Some(source) = conformance_index.get(&contribution.head_id) else {
                            continue;
                        };
                        // An impl-generic trait reference such as `Tr<A>` in
                        // `impl<A> Tr<A> for D<A>` names the impl's own parameters.
                        // Instantiate them from the receiver so the proof goal is
                        // `D<Int> |= Tr<Int>` rather than an unsatisfiable `Tr<A>`.
                        let mut bindings = std::collections::HashMap::new();
                        let goal_trait_ref = if crate::impls::match_impl_domain_head(store, source.target_head, receiver, &source.impl_id, &mut bindings)
                            && !bindings.is_empty()
                        {
                            let substitution = bindings
                                .iter()
                                .fold(crate::types::substitution::TypeSubstitution::new(), |mut substitution, (&parameter, &ty)| {
                                    substitution.bind(parameter, ty);
                                    substitution
                                });
                            crate::generic_evidence::substitute_trait_ref(&source.trait_ref, &substitution, store)
                        } else {
                            source.trait_ref.clone()
                        };
                        // Direct member dispatch on an exact enum case through a
                        // sum-root conformance evaluates `Self` at the conforming
                        // sum root (matching inherent root behavior and runtime
                        // `Self`), while case-specific conformances keep the case.
                        let proof_subject = crate::impls::impl_head_receiver_view(store, source.target_head, receiver);
                        for requirement in &requirements {
                            if &requirement.selector == req_selector {
                                candidate_goals.insert((proof_subject, goal_trait_ref.clone(), requirement.clone()));
                            }
                        }
                    }
                }
            }
        }

        for rule in derived_rules.rules_for_trait(&trait_declaration) {
            let mut substitution = crate::types::substitution::TypeSubstitution::new();
            substitution.bind(rule.target_parameter, receiver);
            let trait_ref = crate::generic_evidence::substitute_trait_ref(&rule.trait_ref, &substitution, store);
            for requirement in &requirements {
                candidate_goals.insert((receiver, trait_ref.clone(), requirement.clone()));
            }
        }
    }

    let mut proven = Vec::new();
    let mut terminal = None;
    for (proof_subject, trait_ref, requirement) in candidate_goals {
        // Same proof evaluator as the public pure query; controlled checker
        // callers additionally share their query budget, cancellation token,
        // and contextual read inventory across all examined candidates.
        let proof = if reads.is_some() || control.is_some() {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::GenericConformanceProofQueries, 1);
            let mut context = crate::generic_evidence::ConformanceProofContext::new(
                lexical_evidence,
                Some(conformance_index),
                Some(plans),
                Some(trait_surfaces),
                Some(declarations),
                Some(hierarchy),
                Some(&mut *store),
            )
            .with_derived_rules(Some(derived_rules));
            if let Some((budget, cancel)) = control.as_ref() {
                context = context.with_budget_and_cancellation(**budget, (*cancel).clone());
            }
            if let Some(reads) = reads.as_deref_mut() {
                // Move the accumulated set through the proof context, rather than
                // allocating a second set and merging for every candidate.
                context.contextual_reads = Some(std::mem::take(reads));
            }
            let key = GenericConformanceKey::new(crate::types::parameter::TypeTerm::Canonical(proof_subject), trait_ref.clone());
            let proof = crate::generic_evidence::prove_conformance_with_context(&key, &mut context);
            if let Some((budget, _)) = control.as_mut() {
                **budget = context.budget;
            }
            if let Some(reads) = reads.as_deref_mut() {
                *reads = context.contextual_reads.take().expect("contextual reads enabled");
            }
            proof
        } else {
            crate::generic_evidence::query_generic_conformance_proof(
                &crate::types::parameter::TypeTerm::Canonical(proof_subject),
                &trait_ref,
                lexical_evidence,
                Some(conformance_index),
                Some(plans),
                Some(trait_surfaces),
                Some(derived_rules),
                Some(declarations),
                Some(hierarchy),
                Some(&mut *store),
            )
        };
        match proof {
            GenericConformanceProof::Proven(evidence) => {
                if let Some(candidate) = candidate_from_proof(evidence, proof_subject, &requirement, store) {
                    proven.push(candidate);
                }
            }
            GenericConformanceProof::Ambiguous(evidences) => {
                for evidence in evidences.into_vec() {
                    if let Some(candidate) = candidate_from_proof(evidence, proof_subject, &requirement, store) {
                        proven.push(candidate);
                    }
                }
            }
            GenericConformanceProof::CoherenceConflict(impls) => {
                retain_terminal(&mut terminal, TraitDispatchResolution::CoherenceConflict(impls));
            }
            GenericConformanceProof::Incomplete(impl_id) => retain_terminal(&mut terminal, TraitDispatchResolution::Incomplete(impl_id)),
            GenericConformanceProof::Unknown(reason) => retain_terminal(&mut terminal, TraitDispatchResolution::Unknown(reason)),
            GenericConformanceProof::Blocked(reason) => retain_terminal(&mut terminal, TraitDispatchResolution::Blocked(reason)),
            GenericConformanceProof::Dynamic(obligation) => retain_terminal(&mut terminal, TraitDispatchResolution::Dynamic(obligation)),
            GenericConformanceProof::Cancelled => return TraitDispatchResolution::Cancelled,
            GenericConformanceProof::BudgetExceeded(report) => return TraitDispatchResolution::BudgetExceeded(report),
            GenericConformanceProof::InternalFailure(message) => return TraitDispatchResolution::InternalFailure(message),
            GenericConformanceProof::Missing => {}
        }
    }
    if let Some(conflict @ TraitDispatchResolution::CoherenceConflict(_)) = terminal.as_ref() {
        return conflict.clone();
    }
    if proven.is_empty() {
        return terminal.unwrap_or(TraitDispatchResolution::Missing);
    }
    proven.sort_by_key(|candidate| (candidate.convergence.clone(), candidate.source_impl.clone(), candidate.requirement.clone()));
    proven.dedup_by(|left, right| left.convergence == right.convergence);
    expand_multiply_inherited_candidates(&mut proven, trait_surfaces);
    if proven.len() == 1 {
        let candidate = proven.pop().expect("one candidate");
        return TraitDispatchResolution::Found(TraitDispatchSelection {
            source_impl: candidate.source_impl,
            source_head: candidate.source_head,
            exact_target: candidate.exact_target,
            exact_trait_ref: candidate.exact_trait_ref,
            requirement: candidate.requirement,
            callable: selected_callable(&candidate.selection),
            signature: candidate.signature,
            evidence_fingerprint: candidate.evidence_fingerprint,
            evidence: candidate.evidence,
            selection: candidate.selection,
            requirement_targets: candidate.requirement_targets,
        });
    }
    TraitDispatchResolution::Ambiguous(proven.into_boxed_slice())
}

/// Expands each candidate whose requirement is inherited through several
/// distinct applications of one generic parent into one candidate per
/// application contract.
///
/// The conformance has one witness for the selector, but each application is
/// a separate obligation with its own contract, so an unqualified send cannot
/// type the call against one of them without choosing by closure order. The
/// expansion makes the resolution ambiguous; the extra candidates carry the
/// application contract in the conformance trait's parameter terms and exist
/// for diagnostics only.
fn expand_multiply_inherited_candidates(candidates: &mut Vec<TraitEvidencedMemberCandidate>, trait_surfaces: &TraitSurfaceTable) {
    let mut expanded = Vec::new();
    for candidate in candidates.iter() {
        let Some(origin) = trait_surfaces
            .get(&candidate.exact_trait_ref.declaration)
            .and_then(|surface| surface.get(&candidate.requirement))
            .and_then(|member| member.origin.inherited())
            .filter(|origin| !origin.additional.is_empty())
        else {
            continue;
        };
        for contract in origin.additional.iter() {
            let mut additional = candidate.clone();
            additional.signature = contract.signature.clone();
            expanded.push(additional);
        }
    }
    candidates.extend(expanded);
}

fn candidate_from_proof(
    evidence: GenericConformanceEvidence,
    exact_target: TypeId,
    requirement_id: &TraitRequirementId,
    store: &mut TypeStore,
) -> Option<TraitEvidencedMemberCandidate> {
    let (source_impl, source_head, exact_trait_ref, requirement_views, selections) = match &evidence {
        GenericConformanceEvidence::Exact(exact) => (
            exact.source_impl.clone(),
            exact.source_head.clone(),
            exact.exact_trait_ref.clone(),
            &exact.requirement_views,
            &exact.requirements,
        ),
        GenericConformanceEvidence::Derived(derived) => {
            let source_head = match &derived.origin {
                crate::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => exact_source.source_head.clone(),
                crate::generic_evidence::DerivedConformanceOrigin::GuardedRule { rule, .. } => rule.head_id.clone(),
            };
            let exact_trait_ref = match &derived.origin {
                crate::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => exact_source.exact_trait_ref.clone(),
                crate::generic_evidence::DerivedConformanceOrigin::GuardedRule { exact_trait_ref, .. } => exact_trait_ref.clone(),
            };
            (
                source_head.source_impl.clone(),
                source_head,
                exact_trait_ref,
                derived.requirement_views(),
                derived.requirements(),
            )
        }
        // Direct generic assumptions retain their established
        // `TraitDispatchSite::Assumed` path in the checker.
        GenericConformanceEvidence::Assumed(_) => return None,
        // Compiler-derived structural capabilities have no dispatchable methods.
        GenericConformanceEvidence::CompilerDerived(_) => return None,
    };
    let requirement = requirement_views.get(requirement_id)?;
    let selection = selections.get(requirement_id)?.clone();
    let signature = match &evidence {
        GenericConformanceEvidence::Derived(derived) => match &derived.origin {
            crate::generic_evidence::DerivedConformanceOrigin::GuardedRule { exact_subject, .. } => {
                let mut environment = crate::types::environment::TypeEnvironment::new();
                for (&param, &ty) in derived.impl_bindings.bindings() {
                    environment.bind_param(param, ty).expect("derived dispatch environment is source mutable");
                }
                environment.bind_self(*exact_subject).expect("derived dispatch environment is source mutable");
                let mut sig = requirement.signature.clone();
                sig.parameters = sig
                    .parameters
                    .into_vec()
                    .into_iter()
                    .map(|mut parameter| {
                        parameter.declared_type = crate::traits::instantiate_declared_type_fact(store, &environment, &parameter.declared_type);
                        parameter.contract = match parameter.contract {
                            crate::signature::ParameterContract::Fixed(_) => crate::signature::ParameterContract::Fixed(parameter.declared_type.clone()),
                            crate::signature::ParameterContract::Rest { mode, contract } => crate::signature::ParameterContract::Rest {
                                mode,
                                contract: match contract {
                                    crate::signature::RestValueContract::Unconstrained => crate::signature::RestValueContract::Unconstrained,
                                    crate::signature::RestValueContract::Element(fact) => {
                                        crate::signature::RestValueContract::Element(crate::traits::instantiate_declared_type_fact(store, &environment, &fact))
                                    }
                                    crate::signature::RestValueContract::Lane(lane) => crate::signature::RestValueContract::Lane(
                                        crate::types::environment::TypeView::new(lane, environment.clone()).materialize(store),
                                    ),
                                    crate::signature::RestValueContract::Invalid(reason) => crate::signature::RestValueContract::Invalid(reason),
                                },
                            },
                        };
                        parameter.rest = parameter.contract.rest_mode();
                        parameter
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                sig.declared_return = crate::traits::instantiate_declared_type_fact(store, &environment, &sig.declared_return);
                if let Some(inferred_return) = &mut sig.inferred_return {
                    *inferred_return = inferred_return.map_type(|ty| crate::types::environment::TypeView::new(ty, environment.clone()).materialize(store));
                }
                sig
            }
            _ => requirement.signature.clone(),
        },
        _ => requirement.signature.clone(),
    };
    let requirement_targets = selections.clone();
    let evidence_fingerprint = evidence_fingerprint(&evidence, store);
    let convergence = selection_convergence_key(&selection, evidence_fingerprint);
    Some(TraitEvidencedMemberCandidate {
        exact_target,
        exact_trait_ref,
        requirement: requirement_id.clone(),
        source_impl,
        source_head,
        evidence,
        evidence_fingerprint,
        selection,
        signature,
        requirement_targets,
        convergence,
    })
}

/// Materializes one ordinary selected trait requirement from proof evidence
/// already obtained for an exact target and trait reference. This keeps
/// callers that resolve a known capability on the canonical selection path
/// without asking the broad selector-discovery index to choose among
/// unrelated trait arguments.
pub(crate) fn selection_from_proven_requirement(
    evidence: GenericConformanceEvidence,
    exact_target: TypeId,
    requirement: &TraitRequirementId,
    store: &mut TypeStore,
) -> Option<TraitDispatchSelection> {
    let candidate = candidate_from_proof(evidence, exact_target, requirement, store)?;
    Some(TraitDispatchSelection {
        source_impl: candidate.source_impl,
        source_head: candidate.source_head,
        exact_target: candidate.exact_target,
        exact_trait_ref: candidate.exact_trait_ref,
        requirement: candidate.requirement,
        callable: selected_callable(&candidate.selection),
        signature: candidate.signature,
        evidence_fingerprint: candidate.evidence_fingerprint,
        evidence: candidate.evidence,
        selection: candidate.selection,
        requirement_targets: candidate.requirement_targets,
    })
}

fn evidence_fingerprint(evidence: &GenericConformanceEvidence, store: &TypeStore) -> ProductFingerprint {
    crate::db::fingerprint::generic_conformance_evidence_fingerprint(evidence, store)
}

pub fn selected_callable(selection: &RequirementSelectionTemplate) -> Option<CallableId> {
    match selection {
        RequirementSelectionTemplate::InherentCallable { callable, .. }
        | RequirementSelectionTemplate::ConformanceCallable { callable }
        | RequirementSelectionTemplate::TraitDefault { callable } => Some(callable.clone()),
        RequirementSelectionTemplate::ConditionalInherent { candidate, .. } => Some(candidate.callable.clone()),
        RequirementSelectionTemplate::DataComponent { .. } => None,
    }
}

fn selection_convergence_key(selection: &RequirementSelectionTemplate, evidence_fingerprint: ProductFingerprint) -> TraitDispatchConvergenceKey {
    match selection {
        RequirementSelectionTemplate::InherentCallable {
            callable,
            conditional_impl: Some(impl_id),
            applicability: Some(applicability),
        } => TraitDispatchConvergenceKey::ConditionalInherent {
            callable: callable.clone(),
            impl_id: impl_id.clone(),
            applicability_fingerprint: inherent_specialization_fingerprint(applicability),
        },
        RequirementSelectionTemplate::InherentCallable { callable, .. } => TraitDispatchConvergenceKey::Inherent(callable.clone()),
        RequirementSelectionTemplate::ConformanceCallable { callable } => TraitDispatchConvergenceKey::ConformanceCallable(callable.clone()),
        RequirementSelectionTemplate::DataComponent { component, .. } => TraitDispatchConvergenceKey::DataComponent(component.clone()),
        RequirementSelectionTemplate::TraitDefault { callable } => TraitDispatchConvergenceKey::TraitDefault {
            callable: callable.clone(),
            evidence_fingerprint,
        },
        RequirementSelectionTemplate::ConditionalInherent { candidate, .. } => TraitDispatchConvergenceKey::ConditionalInherent {
            callable: candidate.callable.clone(),
            impl_id: candidate.conditional_impl.clone().expect("conditional selection has impl provenance"),
            applicability_fingerprint: candidate.applicability.as_ref().map(inherent_specialization_fingerprint).unwrap_or_default(),
        },
    }
}

pub(crate) fn inherent_specialization_fingerprint(applicability: &crate::impls::InherentImplSpecialization) -> ProductFingerprint {
    let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
    applicability.impl_id.hash(&mut hasher);
    applicability.receiver.hash(&mut hasher);
    applicability.owner_view.hash(&mut hasher);
    applicability.bindings.len().hash(&mut hasher);
    for (parameter, ty) in applicability.bindings.iter() {
        parameter.hash(&mut hasher);
        ty.hash(&mut hasher);
    }
    applicability.environment.self_binding.hash(&mut hasher);
    applicability.environment.bindings.len().hash(&mut hasher);
    for (parameter, ty) in applicability.environment.bindings.iter() {
        parameter.hash(&mut hasher);
        ty.hash(&mut hasher);
    }
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

fn retain_terminal(slot: &mut Option<TraitDispatchResolution>, candidate: TraitDispatchResolution) {
    let replace = slot
        .as_ref()
        .is_none_or(|current| trait_dispatch_terminal_rank(&candidate) > trait_dispatch_terminal_rank(current));
    if replace {
        *slot = Some(candidate);
    }
}

/// Stable proof-state precedence for a bucket that produced no executable
/// trait candidate. A proven invalid/incomplete conformance must never be
/// hidden by an unrelated unresolved candidate, and control/solver terminal
/// states must remain stronger than ordinary lack of evidence.
fn trait_dispatch_terminal_rank(resolution: &TraitDispatchResolution) -> u8 {
    match resolution {
        TraitDispatchResolution::CoherenceConflict(_) => 110,
        TraitDispatchResolution::Incomplete(_) => 100,
        TraitDispatchResolution::InternalFailure(_) => 90,
        TraitDispatchResolution::Cancelled => 80,
        TraitDispatchResolution::BudgetExceeded(_) => 70,
        TraitDispatchResolution::Blocked(_) => 60,
        TraitDispatchResolution::Dynamic(_) => 50,
        TraitDispatchResolution::Unknown(_) => 40,
        TraitDispatchResolution::Found(_) | TraitDispatchResolution::Ambiguous(_) | TraitDispatchResolution::Missing => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::{TraitDispatchResolution, retain_terminal};
    use crate::identity::{ImplId, ImplLocalId};
    use crate::types::evidence::UnknownReason;
    use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};

    fn impl_id(local: u32) -> ImplId {
        ImplId::new(ModuleId::resolved(ResolvedProjectId::from_raw(77), ModulePath::root()), ImplLocalId(local))
    }

    #[test]
    fn proven_incomplete_terminal_outranks_unknown_regardless_of_candidate_order() {
        let mut unknown_first = None;
        retain_terminal(&mut unknown_first, TraitDispatchResolution::Unknown(UnknownReason::NoTypeEvidence));
        retain_terminal(&mut unknown_first, TraitDispatchResolution::Incomplete(impl_id(1)));
        assert!(matches!(unknown_first, Some(TraitDispatchResolution::Incomplete(_))));

        let mut incomplete_first = None;
        retain_terminal(&mut incomplete_first, TraitDispatchResolution::Incomplete(impl_id(2)));
        retain_terminal(&mut incomplete_first, TraitDispatchResolution::Unknown(UnknownReason::NoTypeEvidence));
        assert!(matches!(incomplete_first, Some(TraitDispatchResolution::Incomplete(_))));
    }

    #[test]
    fn internal_failure_terminal_outranks_plain_unknown() {
        let mut terminal = None;
        retain_terminal(&mut terminal, TraitDispatchResolution::Unknown(UnknownReason::NoTypeEvidence));
        retain_terminal(&mut terminal, TraitDispatchResolution::InternalFailure("broken evidence product".into()));
        assert!(matches!(terminal, Some(TraitDispatchResolution::InternalFailure(_))));
    }

    #[test]
    fn trait_selector_index_scales_independent_of_unrelated_traits() {
        use crate::declaration_type::DeclaredTypeFact;
        use crate::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide};
        use crate::signature::{CallableSemanticSignature, ReturnContractValidation, StaticCallContract};
        use crate::surface::MemberVisibility;
        use crate::traits::{TraitRequirementId, TraitRequirementOrigin, TraitSurface, TraitSurfaceMember, TraitSurfaceTable};
        use crate::types::id::KindId;
        use crate::types::relation::MapTypeHierarchy;
        use crate::types::store::{TypeData, TypeStore};
        use telos_common::modifier::ImplementationKind;
        use telos_common::selector::Selector;
        use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};

        fn measure_with_unrelated(unrelated: usize) -> u64 {
            let module = ModuleId::resolved(ResolvedProjectId::from_raw(88), ModulePath::root());
            let mut store = TypeStore::new();
            let int = store.intern_with_kind(
                TypeData::Nominal {
                    declaration: DeclarationId::new(module.clone(), "Int".into()),
                },
                KindId::TYPE,
            );
            let mut surfaces = TraitSurfaceTable::new();
            let target_sel = Selector::method("targetMethod", []).unwrap();
            let other_sel = Selector::method("unrelatedMethod", []).unwrap();
            let span = crate::diagnostic::SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::new(0, 0));

            let make_member = |decl: &DeclarationId, sel: &Selector| -> (TraitRequirementId, TraitSurfaceMember) {
                let req = TraitRequirementId::new(decl.clone(), sel.clone(), DispatchSide::Instance);
                let owner = CallableOwnerId::Declaration(decl.clone());
                let callable = CallableId::new(owner, sel.clone(), DispatchSide::Instance);
                let member = TraitSurfaceMember {
                    requirement: req.clone(),
                    callable: callable.clone(),
                    signature: CallableSemanticSignature {
                        callable,
                        owner: decl.clone(),
                        side: DispatchSide::Instance,
                        selector: sel.clone(),
                        generics: None,
                        parameters: Box::new([]),
                        declared_return: DeclaredTypeFact::known(
                            crate::types::parameter::TypeTerm::Canonical(int),
                            crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
                        ),
                        return_validation: ReturnContractValidation::Unchecked,
                        inferred_return: None,
                        source: None,
                        implementation: ImplementationKind::Telos,
                        native_id: None,
                        effects: EffectSpec::Unknown,
                        raises: RaisesSpec::Unknown,
                        flow: ReturnFlowSpec::Value,
                        lifecycle: NativeLifecycleSpec::UNKNOWN,
                        static_call_contract: StaticCallContract::RuntimeOrdinary,
                        is_final: false,
                        is_intrinsic: false,
                    },
                    visibility: MemberVisibility::Public,
                    source: span.clone(),
                    source_member_index: 0,
                    default_present: false,
                    default_source: None,
                    origin: TraitRequirementOrigin::Declared,
                };
                (req, member)
            };

            for i in 0..unrelated {
                let decl = DeclarationId::new(module.clone(), format!("UnrelatedTrait{i}").into());
                let mut surface = TraitSurface::new(decl.clone(), None);
                let (req, member) = make_member(&decl, &other_sel);
                surface.members.insert(req, member);
                surfaces.insert(std::sync::Arc::new(surface));
            }
            let match_decl = DeclarationId::new(module.clone(), "MatchingTrait".into());
            let mut match_surface = TraitSurface::new(match_decl.clone(), None);
            let (match_req, match_member) = make_member(&match_decl, &target_sel);
            match_surface.members.insert(match_req, match_member);
            surfaces.insert(std::sync::Arc::new(match_surface));

            let index = super::TraitDispatchIndex::default();
            let conformance = crate::impls::ConformanceIndex::new();
            let plans = crate::impls::ConformanceWitnessPlans::default();
            let rules = crate::derived_conformance::DerivedConformanceRuleIndex::default();
            let decls = crate::DeclarationTypeTable::new();
            let hierarchy = MapTypeHierarchy::new();

            #[cfg(feature = "perf-observability")]
            let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
                "trait_selector_index_test",
                telos_observability::ObservabilityLevel::Summary,
            ));
            #[cfg(feature = "perf-observability")]
            let _guard = recorder.context().install_current_thread();

            let res = super::resolve_trait_evidenced_candidates(
                &index,
                &conformance,
                &plans,
                &surfaces,
                &rules,
                None,
                &decls,
                &mut store,
                &hierarchy,
                int,
                &target_sel,
                DispatchSide::Instance,
            );
            assert!(matches!(res, TraitDispatchResolution::Missing));

            #[cfg(feature = "perf-observability")]
            {
                return recorder
                    .report()
                    .counters
                    .get(&telos_observability::PerfCounter::TraitSurfacesExamined)
                    .copied()
                    .unwrap_or(0);
            }
            #[cfg(not(feature = "perf-observability"))]
            0
        }

        let examined_10 = measure_with_unrelated(10);
        let examined_1000 = measure_with_unrelated(1000);
        assert_eq!(examined_10, examined_1000, "unrelated traits must not be examined");
        #[cfg(feature = "perf-observability")]
        assert_eq!(examined_1000, 1, "expected exactly 1 matching trait surface examined");
    }

    #[test]
    fn prepared_guarded_discovery_matches_uncached_across_parent_overlay_and_edits() {
        use super::{DerivedDispatchCandidateAuthority, derived_candidate_fingerprint_uncached};
        use crate::declaration_type::DeclaredTypeFact;
        use crate::derived_conformance::{DerivedConformanceRule, DerivedConformanceRuleIndex};
        use crate::identity::{CallableId, CallableOwnerId, ConformanceHeadId, DeclarationId, DispatchSide};
        use crate::impls::ConformanceAssociatedTypePlan;
        use crate::signature::{CallableSemanticSignature, ReturnContractValidation, StaticCallContract};
        use crate::surface::MemberVisibility;
        use crate::traits::{TraitRef, TraitRequirementId, TraitRequirementOrigin, TraitSurface, TraitSurfaceMember, TraitSurfaceTable};
        use crate::types::id::{KindId, TypeId, TypeParameterId};
        use crate::types::parameter::{GenericSignature, TypeParameterOwner};
        use crate::types::store::{TypeData, TypeStore};
        use std::{collections::BTreeMap, sync::Arc};
        use telos_common::modifier::ImplementationKind;
        use telos_common::selector::Selector;
        use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};
        let module = ModuleId::resolved(ResolvedProjectId::from_raw(90), ModulePath::root());
        let mut store = TypeStore::new();
        let int = store.intern_with_kind(
            TypeData::Nominal {
                declaration: DeclarationId::new(module.clone(), "Result".into()),
            },
            KindId::TYPE,
        );
        let span = crate::diagnostic::SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::new(0, 0));
        let shared = Selector::getter("shared").unwrap();
        let other = Selector::getter("other").unwrap();
        let missing = Selector::getter("absent").unwrap();
        let parent_decl = DeclarationId::new(module.clone(), "ZCanonical".into());
        let local_decl = DeclarationId::new(module.clone(), "ALocal".into());
        let make_member = |decl: &DeclarationId, sel: &Selector| -> (TraitRequirementId, TraitSurfaceMember) {
            let req = TraitRequirementId::new(decl.clone(), sel.clone(), DispatchSide::Instance);
            let owner = CallableOwnerId::Declaration(decl.clone());
            let callable = CallableId::new(owner, sel.clone(), DispatchSide::Instance);
            let member = TraitSurfaceMember {
                requirement: req.clone(),
                callable: callable.clone(),
                signature: CallableSemanticSignature {
                    callable,
                    owner: decl.clone(),
                    side: DispatchSide::Instance,
                    selector: sel.clone(),
                    generics: None,
                    parameters: Box::new([]),
                    declared_return: DeclaredTypeFact::known(
                        crate::types::parameter::TypeTerm::Canonical(int),
                        crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
                    ),
                    return_validation: ReturnContractValidation::Unchecked,
                    inferred_return: None,
                    source: None,
                    implementation: ImplementationKind::Telos,
                    native_id: None,
                    effects: EffectSpec::Unknown,
                    raises: RaisesSpec::Unknown,
                    flow: ReturnFlowSpec::Value,
                    lifecycle: NativeLifecycleSpec::UNKNOWN,
                    static_call_contract: StaticCallContract::RuntimeOrdinary,
                    is_final: false,
                    is_intrinsic: false,
                },
                visibility: MemberVisibility::Public,
                source: span.clone(),
                source_member_index: 0,
                default_present: false,
                default_source: None,
                origin: TraitRequirementOrigin::Declared,
            };
            (req, member)
        };
        let make_surface = |decl: &DeclarationId, selectors: &[&Selector]| {
            let mut surface = TraitSurface::new(decl.clone(), None);
            for selector in selectors {
                let (req, member) = make_member(decl, selector);
                surface.members.insert(req, member);
            }
            Arc::new(surface)
        };
        let make_rule = |store: &TypeStore, decl: &DeclarationId, ordinal: u32| {
            let implementation = ImplId::new(module.clone(), ImplLocalId(ordinal));
            DerivedConformanceRule::new(
                ConformanceHeadId::new(implementation.clone(), 0),
                implementation.clone(),
                module.clone(),
                TypeParameterId(0),
                store.unit(),
                TraitRef::new(decl.clone(), Vec::<TypeId>::new()),
                GenericSignature {
                    owner: TypeParameterOwner::Impl(implementation.clone()),
                    parameters: Box::new([]),
                    parameter_kinds: Box::new([]),
                    parameter_kind_shapes: Box::new([]),
                    parameter_variances: Box::new([]),
                    parameter_modes: Box::new([]),
                    constraint_shapes: Box::new([]),
                    constraints: Box::new([]),
                },
                ConformanceAssociatedTypePlan::empty(implementation, store),
                BTreeMap::new(),
                BTreeMap::new(),
                span.clone(),
                store,
            )
        };
        let mut parent_surfaces = TraitSurfaceTable::new();
        parent_surfaces.insert(make_surface(&parent_decl, &[&shared, &other]));
        let mut parent_rules = DerivedConformanceRuleIndex::new();
        parent_rules.insert(make_rule(&store, &parent_decl, 1));
        let mut surfaces = TraitSurfaceTable::with_parent(Arc::new(parent_surfaces));
        surfaces.insert(make_surface(&local_decl, &[&shared]));
        let mut rules = DerivedConformanceRuleIndex::with_parent(Arc::new(parent_rules));
        rules.insert(make_rule(&store, &local_decl, 2));
        rules.insert(make_rule(&store, &local_decl, 3));
        let compare = |authority: &DerivedDispatchCandidateAuthority<'_>, store: &TypeStore| {
            for selector in [&shared, &other, &missing] {
                for side in [DispatchSide::Instance, DispatchSide::Class] {
                    assert_eq!(
                        authority.fingerprint(selector, side),
                        derived_candidate_fingerprint_uncached(authority.surfaces, authority.rules, selector, side, store)
                    );
                }
            }
        };
        let authority = DerivedDispatchCandidateAuthority::new(&surfaces, &rules, &store);
        compare(&authority, &store);
        assert_eq!(authority.fingerprints.len(), 2);
        let prior = authority.fingerprint(&shared, DispatchSide::Instance);
        let other_prior = authority.fingerprint(&other, DispatchSide::Instance);
        // Later interning cannot change the meaning of previously formed rows.
        let _ = store.nominal_type(DeclarationId::new(module.clone(), "Later".into()));
        compare(&authority, &store);
        drop(authority);
        rules.remove(&ImplId::new(module.clone(), ImplLocalId(2)));
        let authority = DerivedDispatchCandidateAuthority::new(&surfaces, &rules, &store);
        compare(&authority, &store);
        assert_ne!(authority.fingerprint(&shared, DispatchSide::Instance), prior);
        assert_eq!(authority.fingerprint(&other, DispatchSide::Instance), other_prior);
        drop(authority);
        rules.remove(&ImplId::new(module, ImplLocalId(3)));
        compare(&DerivedDispatchCandidateAuthority::new(&surfaces, &rules, &store), &store);
    }

    #[test]
    fn trait_dispatch_bucket_fingerprint_distinguishes_empty_and_populated_buckets() {
        use crate::identity::{DeclarationId, DispatchSide, ImplLocalId};
        use telos_common::selector::Selector;

        let module = ModuleId::resolved(ResolvedProjectId::from_raw(89), ModulePath::root());
        let target = DeclarationId::new(module.clone(), "Target".into());
        let other = DeclarationId::new(module.clone(), "Other".into());
        let sel = Selector::method("run", []).unwrap();

        let empty_index = super::TraitDispatchIndex::default();
        let key_target = super::TraitDispatchBucketKey {
            target_family: super::TraitDispatchTargetFamily::Declaration(target.clone()),
            selector: sel.clone(),
            side: DispatchSide::Instance,
        };
        let key_other = super::TraitDispatchBucketKey {
            target_family: super::TraitDispatchTargetFamily::Declaration(other),
            selector: sel.clone(),
            side: DispatchSide::Instance,
        };
        assert_ne!(
            empty_index.bucket_fingerprint(&key_target),
            empty_index.bucket_fingerprint(&key_other),
            "empty buckets for distinct keys must have distinct fingerprints"
        );

        let contrib = super::TraitDispatchContribution {
            head_id: crate::identity::ConformanceHeadId::new(ImplId::new(module.clone(), ImplLocalId(0)), 0),
            trait_declaration: DeclarationId::new(module.clone(), "Runnable".into()),
            target_family: super::TraitDispatchTargetFamily::Declaration(target),
            selector: sel.clone(),
            side: DispatchSide::Instance,
            requirement: crate::traits::TraitRequirementId::new(DeclarationId::new(module, "Runnable".into()), sel, DispatchSide::Instance),
        };
        let mut ordered = crate::ordered_map::OrderedMap::default();
        ordered.insert(key_target.clone(), vec![contrib].into_boxed_slice());
        let populated = super::TraitDispatchIndex {
            buckets: ordered,
            fingerprint: empty_index.fingerprint(),
        };
        assert_ne!(
            empty_index.bucket_fingerprint(&key_target),
            populated.bucket_fingerprint(&key_target),
            "adding a matching candidate must change the bucket fingerprint"
        );
        assert_eq!(
            empty_index.bucket_fingerprint(&key_other),
            populated.bucket_fingerprint(&key_other),
            "unrelated empty bucket fingerprint must remain unchanged"
        );
    }

    #[test]
    fn trait_dispatch_candidate_proofs_honor_caller_budget_and_cancellation() {
        use crate::declaration_type::DeclaredTypeFact;
        use crate::derived_conformance::DerivedConformanceRuleIndex;
        use crate::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide, ImplLocalId};
        use crate::impls::{ConformanceContribution, ConformanceIndex, ConformanceTarget, ConformanceWitnessPlans};
        use crate::signature::{CallableSemanticSignature, ReturnContractValidation, StaticCallContract};
        use crate::surface::MemberVisibility;
        use crate::traits::{TraitRef, TraitRequirementId, TraitRequirementOrigin, TraitSurface, TraitSurfaceMember, TraitSurfaceTable};
        use crate::types::outcome::{BudgetKind, CancellationToken, QueryBudget};
        use crate::types::relation::MapTypeHierarchy;
        use crate::types::store::TypeStore;
        use telos_common::modifier::ImplementationKind;
        use telos_common::selector::Selector;
        use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};

        let module = ModuleId::resolved(ResolvedProjectId::from_raw(91), ModulePath::root());
        let trait_decl = DeclarationId::new(module.clone(), "Ping".into());
        let target_decl = DeclarationId::new(module.clone(), "Boxed".into());
        let sel = Selector::method("ping", []).unwrap();
        let req_id = TraitRequirementId::new(trait_decl.clone(), sel.clone(), DispatchSide::Instance);
        let span = crate::diagnostic::SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::new(0, 0));

        let mut store = TypeStore::new();
        let target_ty = store.nominal(target_decl.clone());
        let callable = CallableId::new(CallableOwnerId::Declaration(trait_decl.clone()), sel.clone(), DispatchSide::Instance);
        let mut surfaces = TraitSurfaceTable::new();
        let mut surface = TraitSurface::new(trait_decl.clone(), None);
        surface.members.insert(
            req_id.clone(),
            TraitSurfaceMember {
                requirement: req_id.clone(),
                callable: callable.clone(),
                signature: CallableSemanticSignature {
                    callable,
                    owner: trait_decl.clone(),
                    side: DispatchSide::Instance,
                    selector: sel.clone(),
                    generics: None,
                    parameters: Box::new([]),
                    declared_return: DeclaredTypeFact::known(
                        crate::types::parameter::TypeTerm::Canonical(target_ty),
                        crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
                    ),
                    return_validation: ReturnContractValidation::Unchecked,
                    inferred_return: None,
                    source: None,
                    implementation: ImplementationKind::Telos,
                    native_id: None,
                    effects: EffectSpec::Unknown,
                    raises: RaisesSpec::Unknown,
                    flow: ReturnFlowSpec::Value,
                    lifecycle: NativeLifecycleSpec::UNKNOWN,
                    static_call_contract: StaticCallContract::RuntimeOrdinary,
                    is_final: false,
                    is_intrinsic: false,
                },
                visibility: MemberVisibility::Public,
                source: span.clone(),
                source_member_index: 0,
                default_present: false,
                default_source: None,
                origin: TraitRequirementOrigin::Declared,
            },
        );
        surfaces.insert(std::sync::Arc::new(surface));

        let impl_id = ImplId::new(module.clone(), ImplLocalId(0));
        let head_id = crate::identity::ConformanceHeadId::new(impl_id.clone(), 0);
        let mut conformance_index = ConformanceIndex::new();
        conformance_index.insert(ConformanceContribution {
            head_id: head_id.clone(),
            impl_id: impl_id.clone(),
            source_module: module.clone(),
            trait_ref: TraitRef::new(trait_decl.clone(), Vec::new()),
            target: ConformanceTarget::Declaration(target_decl.clone()),
            target_head: target_ty,
            generic_signature: None,
            authorized: true,
            eligible: true,
            source: span,
            diagnostics: Box::new([]),
        });
        let plans = ConformanceWitnessPlans::default();
        let derived_rules = DerivedConformanceRuleIndex::default();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();

        let bucket_key = super::TraitDispatchBucketKey {
            target_family: super::TraitDispatchTargetFamily::Declaration(target_decl.clone()),
            selector: sel.clone(),
            side: DispatchSide::Instance,
        };
        let contrib = super::TraitDispatchContribution {
            head_id,
            trait_declaration: trait_decl,
            target_family: super::TraitDispatchTargetFamily::Declaration(target_decl),
            selector: sel.clone(),
            side: DispatchSide::Instance,
            requirement: req_id,
        };
        let mut ordered = crate::ordered_map::OrderedMap::default();
        ordered.insert(bucket_key, vec![contrib].into_boxed_slice());
        let index = super::TraitDispatchIndex {
            buckets: ordered,
            fingerprint: super::TraitDispatchIndex::default().fingerprint(),
        };

        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let mut budget = QueryBudget::default();
        let res = super::resolve_trait_evidenced_candidates_with_reads(
            &index,
            &conformance_index,
            &plans,
            &surfaces,
            &derived_rules,
            None,
            &declarations,
            &mut store,
            &hierarchy,
            target_ty,
            &sel,
            DispatchSide::Instance,
            None,
            Some((&mut budget, &cancelled)),
        );
        assert_eq!(res, super::TraitDispatchResolution::Cancelled);
        assert_eq!(budget.steps_taken, 0);

        let mut zero_budget = QueryBudget::new(0);
        let active = CancellationToken::new();
        let res = super::resolve_trait_evidenced_candidates_with_reads(
            &index,
            &conformance_index,
            &plans,
            &surfaces,
            &derived_rules,
            None,
            &declarations,
            &mut store,
            &hierarchy,
            target_ty,
            &sel,
            DispatchSide::Instance,
            None,
            Some((&mut zero_budget, &active)),
        );
        assert!(
            matches!(res, super::TraitDispatchResolution::BudgetExceeded(ref r) if r.kind() == BudgetKind::Steps && r.limit() == 0 && r.used() == 1),
            "expected BudgetExceeded(Steps, limit=0, used=1), got {res:?}"
        );
        assert_eq!(zero_budget.steps_taken, 1);

        let mut normal_budget = QueryBudget::default();
        let _ = super::resolve_trait_evidenced_candidates_with_reads(
            &index,
            &conformance_index,
            &plans,
            &surfaces,
            &derived_rules,
            None,
            &declarations,
            &mut store,
            &hierarchy,
            target_ty,
            &sel,
            DispatchSide::Instance,
            None,
            Some((&mut normal_budget, &active)),
        );
        assert!(normal_budget.steps_taken > 0, "controlled trait dispatch must charge caller budget");
    }
}
