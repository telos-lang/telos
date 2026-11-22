use crate::checker::analysis_map::AnalysisMap;
use crate::db::key::ProductFingerprint;
use crate::diagnostic::SemanticSourceSpan;
use crate::identity::{ConformanceHeadId, DeclarationId, ImplId, ModuleId, TypeId};
use crate::impls::{ConformanceAssociatedTypePlan, RequirementSelectionTemplate};
use crate::traits::{InstantiatedTraitRequirement, TraitRef, TraitRequirementId};
use crate::types::id::TypeParameterId;
use crate::types::parameter::GenericSignature;
use crate::types::store::TypeStore;
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

/// Resolved head of a guarded generic-target conformance `impl<I> Trait for I where ...`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDerivedConformanceRuleHead {
    pub head_id: ConformanceHeadId,
    pub impl_id: ImplId,
    pub source_module: ModuleId,
    pub target_parameter: TypeParameterId,
    pub target_template: TypeId,
    pub trait_ref: TraitRef,
    pub generic_signature: GenericSignature,
    pub source: SemanticSourceSpan,
}

/// First-class guarded derived conformance rule product.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DerivedConformanceRule {
    pub head_id: ConformanceHeadId,
    pub impl_id: ImplId,
    pub source_module: ModuleId,
    pub target_parameter: TypeParameterId,
    pub target_template: TypeId,
    pub trait_ref: TraitRef,
    pub generic_signature: GenericSignature,
    pub associated_type_plan: ConformanceAssociatedTypePlan,
    pub requirement_views: AnalysisMap<TraitRequirementId, InstantiatedTraitRequirement>,
    pub requirements: AnalysisMap<TraitRequirementId, RequirementSelectionTemplate>,
    pub fingerprint: ProductFingerprint,
    pub source: SemanticSourceSpan,
}

impl DerivedConformanceRule {
    pub fn new(
        head_id: ConformanceHeadId,
        impl_id: ImplId,
        source_module: ModuleId,
        target_parameter: TypeParameterId,
        target_template: TypeId,
        trait_ref: TraitRef,
        generic_signature: GenericSignature,
        associated_type_plan: ConformanceAssociatedTypePlan,
        requirement_views: BTreeMap<TraitRequirementId, InstantiatedTraitRequirement>,
        requirements: BTreeMap<TraitRequirementId, RequirementSelectionTemplate>,
        source: SemanticSourceSpan,
        store: &TypeStore,
    ) -> Self {
        Self::from_frozen_parts(
            head_id,
            impl_id,
            source_module,
            target_parameter,
            target_template,
            trait_ref,
            generic_signature,
            associated_type_plan,
            requirement_views.into(),
            requirements.into(),
            source,
            store,
        )
    }

    /// Builds an imported rule around already-frozen map fields.
    pub(crate) fn from_frozen_parts(
        head_id: ConformanceHeadId,
        impl_id: ImplId,
        source_module: ModuleId,
        target_parameter: TypeParameterId,
        target_template: TypeId,
        trait_ref: TraitRef,
        generic_signature: GenericSignature,
        associated_type_plan: ConformanceAssociatedTypePlan,
        requirement_views: AnalysisMap<TraitRequirementId, InstantiatedTraitRequirement>,
        requirements: AnalysisMap<TraitRequirementId, RequirementSelectionTemplate>,
        source: SemanticSourceSpan,
        store: &TypeStore,
    ) -> Self {
        let mut rule = Self {
            head_id,
            impl_id,
            source_module,
            target_parameter,
            target_template,
            trait_ref,
            generic_signature,
            associated_type_plan,
            requirement_views,
            requirements,
            fingerprint: ProductFingerprint::default(),
            source,
        };
        rule.fingerprint = derived_conformance_rule_fingerprint_uncached(&rule, store);
        rule
    }
}

/// Deterministic index of guarded derived conformance rules, keyed by consequent trait declaration.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DerivedConformanceRuleIndex {
    parent: Option<Arc<Self>>,
    rules_by_trait: crate::ordered_map::OrderedMap<DeclarationId, Vec<Arc<DerivedConformanceRule>>>,
    rules_by_impl: crate::ordered_map::OrderedMap<ConformanceHeadId, Arc<DerivedConformanceRule>>,
}

#[derive(Debug)]
pub(crate) enum FrozenDerivedConformanceRuleIndexError {
    Allocation(AllocationError),
    DuplicateKey,
}

impl FrozenDerivedConformanceRuleIndexError {
    fn from_ordered_map(error: crate::ordered_map::FrozenOrderedMapError) -> Self {
        match error {
            crate::ordered_map::FrozenOrderedMapError::Allocation(error) => Self::Allocation(error),
            crate::ordered_map::FrozenOrderedMapError::DuplicateKey => Self::DuplicateKey,
        }
    }
}

/// Borrowed canonical-first trait bucket with indexed and iterable access.
/// Both slices remain in their owning tables; constructing the view copies no rules.
pub struct DerivedRuleView<'a> {
    parent: &'a [Arc<DerivedConformanceRule>],
    local: &'a [Arc<DerivedConformanceRule>],
}

impl DerivedRuleView<'_> {
    /// Number of rules visible across the canonical and local buckets.
    pub fn len(&self) -> usize {
        self.parent.len() + self.local.len()
    }

    /// Whether neither bucket contains a rule.
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty() && self.local.is_empty()
    }

    /// Exact indexed rule without materializing either bucket.
    pub fn get(&self, index: usize) -> Option<&Arc<DerivedConformanceRule>> {
        if index < self.parent.len() {
            self.parent.get(index)
        } else {
            self.local.get(index - self.parent.len())
        }
    }

    /// Iterates canonical rules followed by workspace rules.
    pub fn iter(&self) -> impl Iterator<Item = &Arc<DerivedConformanceRule>> {
        self.parent.iter().chain(self.local.iter())
    }
}

impl std::ops::Index<usize> for DerivedRuleView<'_> {
    type Output = Arc<DerivedConformanceRule>;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("derived conformance rule index out of bounds")
    }
}

impl<'a> IntoIterator for DerivedRuleView<'a> {
    type Item = &'a Arc<DerivedConformanceRule>;
    type IntoIter = std::iter::Chain<std::slice::Iter<'a, Arc<DerivedConformanceRule>>, std::slice::Iter<'a, Arc<DerivedConformanceRule>>>;

    fn into_iter(self) -> Self::IntoIter {
        self.parent.iter().chain(self.local.iter())
    }
}

impl DerivedConformanceRuleIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shares canonical rules without cloning trait buckets or impl entries.
    pub fn with_parent(parent: Arc<Self>) -> Self {
        assert!(parent.parent.is_none(), "derived rule parent must be a canonical root");
        Self {
            parent: Some(parent),
            ..Self::default()
        }
    }

    /// Publishes artifact-owned rules from charged contiguous buffers.
    ///
    /// Source sessions continue to use the mutable local `OrderedMap` overlay
    /// through [`Self::insert`]. Artifact imports use this constructor so the
    /// canonical rule index does not allocate native tree nodes and then copy
    /// them into a second representation.
    pub(crate) fn from_frozen_rules_with_allocation_budget(
        rules: Vec<DerivedConformanceRule>,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, FrozenDerivedConformanceRuleIndexError> {
        let mut rules_by_impl_entries = allocations
            .vector::<(ConformanceHeadId, Arc<DerivedConformanceRule>)>(rules.len())
            .map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;
        let mut rules_by_trait_flat = allocations
            .vector::<(DeclarationId, Arc<DerivedConformanceRule>)>(rules.len())
            .map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;

        for rule in rules {
            let rule = allocations.arc(rule).map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;
            let impl_id = rule
                .head_id
                .clone_with_allocation_budget(allocations)
                .map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;
            let trait_declaration = rule
                .trait_ref
                .declaration
                .clone_with_allocation_budget(allocations)
                .map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;
            rules_by_impl_entries.push((impl_id, Arc::clone(&rule)));
            rules_by_trait_flat.push((trait_declaration, rule));
        }

        rules_by_trait_flat.sort_unstable_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.head_id.cmp(&right.1.head_id)));
        let bucket_count = rules_by_trait_flat
            .windows(2)
            .filter(|pair| pair[0].0 != pair[1].0)
            .count()
            .checked_add(usize::from(!rules_by_trait_flat.is_empty()))
            .ok_or(FrozenDerivedConformanceRuleIndexError::Allocation(AllocationError::Overflow))?;
        let mut rules_by_trait_entries = allocations
            .vector::<(DeclarationId, Vec<Arc<DerivedConformanceRule>>)>(bucket_count)
            .map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;
        let mut offset = 0;
        while offset < rules_by_trait_flat.len() {
            let end = rules_by_trait_flat[offset..]
                .iter()
                .position(|(trait_declaration, _)| trait_declaration != &rules_by_trait_flat[offset].0)
                .map_or(rules_by_trait_flat.len(), |relative| offset + relative);
            let trait_declaration = rules_by_trait_flat[offset]
                .0
                .clone_with_allocation_budget(allocations)
                .map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;
            let mut bucket = allocations
                .vector::<Arc<DerivedConformanceRule>>(end - offset)
                .map_err(FrozenDerivedConformanceRuleIndexError::Allocation)?;
            for (_, rule) in &rules_by_trait_flat[offset..end] {
                bucket.push(Arc::clone(rule));
            }
            rules_by_trait_entries.push((trait_declaration, bucket));
            offset = end;
        }

        let rules_by_trait = crate::ordered_map::OrderedMap::from_frozen_entries_with_allocation_budget(rules_by_trait_entries, allocations)
            .map_err(FrozenDerivedConformanceRuleIndexError::from_ordered_map)?;
        let rules_by_impl = crate::ordered_map::OrderedMap::from_frozen_entries_with_allocation_budget(rules_by_impl_entries, allocations)
            .map_err(FrozenDerivedConformanceRuleIndexError::from_ordered_map)?;
        Ok(Self {
            parent: None,
            rules_by_trait,
            rules_by_impl,
        })
    }

    pub fn insert(&mut self, rule: DerivedConformanceRule) {
        assert!(
            !self.parent.as_ref().is_some_and(|parent| parent.get_rule(&rule.head_id).is_some()),
            "cannot overwrite a canonical derived conformance rule"
        );
        self.remove_head(&rule.head_id);
        let rule_arc = Arc::new(rule);
        if let Some(bucket) = self.rules_by_trait.get_mut(&rule_arc.trait_ref.declaration) {
            bucket.push(rule_arc.clone());
        } else {
            self.rules_by_trait.insert(rule_arc.trait_ref.declaration.clone(), vec![rule_arc.clone()]);
        }
        self.rules_by_impl.insert(rule_arc.head_id.clone(), rule_arc);
    }

    pub fn rules_for_trait(&self, trait_declaration: &DeclarationId) -> DerivedRuleView<'_> {
        DerivedRuleView {
            parent: self
                .parent
                .as_ref()
                .and_then(|parent| parent.rules_by_trait.get(trait_declaration))
                .map_or(&[], Vec::as_slice),
            local: self.rules_by_trait.get(trait_declaration).map_or(&[], Vec::as_slice),
        }
    }

    pub fn get_rule(&self, impl_id: &ConformanceHeadId) -> Option<&Arc<DerivedConformanceRule>> {
        self.rules_by_impl
            .get(impl_id)
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.get_rule(impl_id)))
    }

    pub fn remove(&mut self, impl_id: &ImplId) {
        let heads = self
            .rules_by_impl
            .keys()
            .filter(|head| &head.source_impl == impl_id)
            .cloned()
            .collect::<Vec<_>>();
        for head in heads {
            self.remove_head(&head);
        }
    }

    fn remove_head(&mut self, head_id: &ConformanceHeadId) {
        let Some(rule) = self.rules_by_impl.remove(head_id) else {
            return;
        };
        let remove_trait_bucket = if let Some(rules) = self.rules_by_trait.get_mut(&rule.trait_ref.declaration) {
            rules.retain(|candidate| candidate.head_id != *head_id);
            rules.is_empty()
        } else {
            false
        };
        if remove_trait_bucket {
            self.rules_by_trait.remove(&rule.trait_ref.declaration);
        }
    }

    pub fn remove_source(&mut self, module: &ModuleId) {
        let removed = self
            .rules_by_impl
            .iter()
            .filter(|(_, rule)| &rule.source_module == module)
            .map(|(head_id, _)| head_id.clone())
            .collect::<Vec<_>>();
        for head_id in removed {
            self.remove_head(&head_id);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arc<DerivedConformanceRule>> {
        let mut canonical = self
            .parent
            .as_ref()
            .map(|parent| parent.rules_by_impl.values())
            .into_iter()
            .flatten()
            .peekable();
        let mut local = self.rules_by_impl.values().peekable();
        std::iter::from_fn(move || match (canonical.peek(), local.peek()) {
            (Some(left), Some(right)) if left.head_id <= right.head_id => canonical.next(),
            (Some(_), Some(_)) => local.next(),
            (Some(_), None) => canonical.next(),
            (None, Some(_)) => local.next(),
            (None, None) => None,
        })
    }

    /// Number of workspace-owned rules.
    pub fn local_len(&self) -> usize {
        self.rules_by_impl.len()
    }

    /// Number of rules in the immutable canonical parent.
    pub fn parent_len(&self) -> usize {
        self.parent.as_ref().map_or(0, |parent| parent.len())
    }

    pub fn len(&self) -> usize {
        self.local_len() + self.parent_len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Computes the canonical semantic fingerprint for a derived conformance rule.
///
/// Type ids are digested by the structure they denote, and parameter names
/// and source ranges are abstracted, so alpha-equivalent rules built in
/// different stores have identical fingerprints.
pub fn derived_conformance_rule_fingerprint(rule: &DerivedConformanceRule, store: &TypeStore) -> ProductFingerprint {
    crate::conformance_identity::derived_rule_identity(rule, store)
}

pub(crate) fn derived_conformance_rule_fingerprint_uncached(rule: &DerivedConformanceRule, store: &TypeStore) -> ProductFingerprint {
    crate::conformance_identity::derived_rule_identity_uncached(rule, store)
}

#[cfg(test)]
mod parent_tests {
    use super::*;
    use crate::identity::ImplLocalId;
    use crate::types::id::KindId;
    use crate::types::parameter::TypeParameterOwner;
    use crate::types::store::{TypeData, TypeStore};

    fn rule(module: ModuleId, ordinal: u32, trait_declaration: DeclarationId) -> DerivedConformanceRule {
        let store = TypeStore::new();
        let impl_id = ImplId::new(module.clone(), ImplLocalId(ordinal));
        DerivedConformanceRule::new(
            ConformanceHeadId::new(impl_id.clone(), 0),
            impl_id.clone(),
            module.clone(),
            TypeParameterId(0),
            store.unit(),
            TraitRef::new(trait_declaration, Vec::new()),
            GenericSignature {
                owner: TypeParameterOwner::Impl(impl_id.clone()),
                parameters: Box::new([]),
                parameter_kinds: Box::new([]),
                parameter_kind_shapes: Box::new([]),
                parameter_variances: Box::new([]),
                parameter_modes: Box::new([]),
                constraint_shapes: Box::new([]),
                constraints: Box::new([]),
            },
            ConformanceAssociatedTypePlan::empty(impl_id, &store),
            BTreeMap::new(),
            BTreeMap::new(),
            SemanticSourceSpan::new(module, telos_common::range::SourceRange::default()),
            &store,
        )
    }

    #[test]
    fn layered_rule_queries_preserve_canonical_and_local_evidence() {
        let canonical_module = ModuleId::universe_root();
        let local_module = ModuleId::resolved(telos_modules::ResolvedProjectId::from_raw(99), telos_modules::ModulePath::root());
        let trait_id = DeclarationId::new(canonical_module.clone(), "T".into());
        let canonical_rule = rule(canonical_module.clone(), 0, trait_id.clone());
        let local_rule = rule(local_module.clone(), 1, trait_id.clone());
        let mut parent = DerivedConformanceRuleIndex::new();
        parent.insert(canonical_rule.clone());
        let parent = Arc::new(parent);
        let mut overlay = DerivedConformanceRuleIndex::with_parent(parent.clone());
        assert_eq!(overlay.rules_for_trait(&trait_id).len(), 1);
        overlay.insert(local_rule.clone());
        let ids = overlay
            .rules_for_trait(&trait_id)
            .into_iter()
            .map(|rule| rule.impl_id.clone())
            .collect::<Vec<_>>();
        assert_eq!(ids, vec![canonical_rule.impl_id.clone(), local_rule.impl_id.clone()]);
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(overlay.iter().map(|rule| rule.impl_id.clone()).collect::<Vec<_>>(), sorted);
        assert_eq!(overlay.local_len(), 1);
        overlay.remove_source(&canonical_module);
        assert_eq!(overlay.rules_for_trait(&trait_id).len(), 2);
        overlay.remove_source(&local_module);
        assert_eq!(overlay.rules_for_trait(&trait_id).len(), 1);
        assert_eq!(parent.rules_for_trait(&trait_id).len(), 1);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| overlay.insert(canonical_rule))).is_err());
    }

    #[test]
    fn derived_rule_fingerprint_is_independent_of_requirement_map_backing() {
        use crate::checker::analysis_map::AnalysisMap;
        use crate::identity::{CallableId, DispatchSide};
        use crate::impls::RequirementSelectionTemplate;
        use crate::types::id::TypeId;
        use telos_common::selector::Selector;
        use telos_type_meta::allocation::AllocationBudget;

        let module = ModuleId::universe_root();
        let trait_declaration = DeclarationId::new(module.clone(), "FrozenRuleTrait".into());
        let impl_id = ImplId::new(module.clone(), ImplLocalId(22));
        let requirement = TraitRequirementId::new(trait_declaration.clone(), Selector::getter("value").expect("selector"), DispatchSide::Instance);
        let callable = CallableId::method(trait_declaration.clone(), requirement.selector.clone(), DispatchSide::Instance);
        let selection = RequirementSelectionTemplate::TraitDefault { callable };
        let owner = TypeParameterOwner::Impl(impl_id.clone());
        let generic_signature = GenericSignature {
            owner,
            parameters: Box::new([]),
            parameter_kinds: Box::new([]),
            parameter_kind_shapes: Box::new([]),
            parameter_variances: Box::new([]),
            parameter_modes: Box::new([]),
            constraint_shapes: Box::new([]),
            constraints: Box::new([]),
        };
        let source_module = module.clone();
        let store = TypeStore::new();
        let target_template = store.unit();
        let source = SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::default());
        let source_rule = DerivedConformanceRule::new(
            ConformanceHeadId::new(impl_id.clone(), 0),
            impl_id.clone(),
            source_module.clone(),
            TypeParameterId(0),
            target_template,
            TraitRef::new(trait_declaration, Box::<[TypeId]>::default()),
            generic_signature.clone(),
            ConformanceAssociatedTypePlan::empty(impl_id.clone(), &store),
            BTreeMap::new(),
            BTreeMap::from([(requirement.clone(), selection.clone())]),
            source.clone(),
            &store,
        );

        let mut budget = AllocationBudget::new(2048);
        let mut entries = budget.vector(1).expect("map entries are charged");
        entries.push((requirement, selection));
        let frozen_requirements = AnalysisMap::from_budgeted_entries(entries, &mut budget).expect("sorted map and shared owner fit");
        let frozen_rule = DerivedConformanceRule::from_frozen_parts(
            ConformanceHeadId::new(impl_id.clone(), 0),
            impl_id,
            source_module,
            TypeParameterId(0),
            target_template,
            source_rule.trait_ref.clone(),
            generic_signature,
            source_rule.associated_type_plan.clone(),
            AnalysisMap::new(),
            frozen_requirements,
            source,
            &store,
        );

        assert_eq!(source_rule, frozen_rule);
        assert_eq!(source_rule.fingerprint, frozen_rule.fingerprint);
    }

    /// Builds one guarded rule whose trait argument and target are nominal
    /// types interned into `store`, so their arena ids depend on the store.
    fn renumbering_rule(store: &mut TypeStore, argument_name: &str) -> DerivedConformanceRule {
        let module = ModuleId::universe_root();
        let impl_id = ImplId::new(module.clone(), ImplLocalId(7));
        let trait_declaration = DeclarationId::new(module.clone(), "RenumberedTrait".into());
        let argument = store.intern_with_kind(
            TypeData::Nominal {
                declaration: DeclarationId::new(module.clone(), argument_name.into()),
            },
            KindId::TYPE,
        );
        let target_template = store.intern_with_kind(
            TypeData::Nominal {
                declaration: DeclarationId::new(module.clone(), "RenumberedTarget".into()),
            },
            KindId::TYPE,
        );
        DerivedConformanceRule::new(
            ConformanceHeadId::new(impl_id.clone(), 0),
            impl_id.clone(),
            module.clone(),
            TypeParameterId(0),
            target_template,
            TraitRef::new(trait_declaration, vec![argument].into_boxed_slice()),
            GenericSignature {
                owner: TypeParameterOwner::Impl(impl_id.clone()),
                parameters: Box::new([]),
                parameter_kinds: Box::new([]),
                parameter_kind_shapes: Box::new([]),
                parameter_variances: Box::new([]),
                parameter_modes: Box::new([]),
                constraint_shapes: Box::new([]),
                constraints: Box::new([]),
            },
            ConformanceAssociatedTypePlan::empty(impl_id, store),
            BTreeMap::new(),
            BTreeMap::new(),
            SemanticSourceSpan::new(module, telos_common::range::SourceRange::default()),
            store,
        )
    }

    #[test]
    fn derived_rule_fingerprint_is_invariant_under_arena_renumbering() {
        let mut compact = TypeStore::new();
        let compact_rule = renumbering_rule(&mut compact, "RenumberedArgument");

        // Interning unrelated types first moves every id the rule refers to.
        let mut shifted = TypeStore::new();
        for filler in ["RenumberedFillerOne", "RenumberedFillerTwo"] {
            shifted.intern_with_kind(
                TypeData::Nominal {
                    declaration: DeclarationId::new(ModuleId::universe_root(), filler.into()),
                },
                KindId::TYPE,
            );
        }
        let shifted_rule = renumbering_rule(&mut shifted, "RenumberedArgument");

        assert_ne!(compact_rule.trait_ref.arguments, shifted_rule.trait_ref.arguments);
        assert_ne!(compact_rule.target_template, shifted_rule.target_template);
        assert_eq!(compact_rule.fingerprint, shifted_rule.fingerprint);
    }

    #[test]
    fn derived_rule_fingerprint_separates_semantically_different_rules() {
        let mut store = TypeStore::new();
        let baseline = renumbering_rule(&mut store, "RenumberedArgument");
        let other_argument = renumbering_rule(&mut store, "OtherArgument");

        assert_ne!(baseline.fingerprint, other_argument.fingerprint);
    }
}
