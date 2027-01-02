use crate::advisory::AdvisoryWorkspace;
use crate::checker::incident::InternalSemanticIncident;
use crate::declarations::DeclarationTypeTable;
use crate::diagnostic::{DiagnosticSeverity, SemanticDiagnostic};
use crate::dispatch::SurfaceDispatchResolver;
use crate::identity::{CallableId, DeclarationId, ModuleId, SemanticRevision, SnapshotId, SourceSiteId, SourceSiteRef, TypeId, WorkspaceId};
use crate::impls::{ConformanceEvidence, ConformanceIndex, ConformanceResolution, EffectiveCallableDefinition};
use crate::module_bindings::ModuleStaticBindingIndex;
use crate::module_functions::ModuleFunctionTable;
use crate::presentation::{FormalFactRef, FormalFactSite, FormalSemanticProjection, SemanticSiteView};
use crate::semantic_shard::ModuleSemanticStructureShard;
use crate::signature::{CallableDeclarationContractTable, CallableSignatureTable, ConstructorInitializationTable, FieldSignatureTable};
use crate::source::ParsedModuleUnit;
use crate::source_index::{OccurrenceView, SourceSemanticIndex, SourceSite};
use crate::static_constant::{StaticConstantId, StaticConstantProduct, StaticConstantTable};
use crate::static_definition::{StaticDefinitionProduct, StaticDefinitionTable};
use crate::static_value::StaticValueStore;
use crate::surface::DeclarationSurface;
use crate::trait_dispatch::{TraitDispatchIndex, TraitDispatchResolution};
use crate::traits::{TraitHeaderTable, TraitRef, TraitSurfaceTable};
use crate::type_alias::TypeAliasTable;
use crate::types::relation::MapTypeHierarchy;
use crate::types::store::TypeStore;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use telos_common::selector::Selector;
use telos_modules::authority::{ModuleAuthorityMap, ModuleAuthoritySet};
use telos_modules::canonical_products::CanonicalExternalModuleWorld;
use telos_modules::graph::SemanticGraph;
use telos_modules::identity::{SourceId, SourceLocation};
use telos_modules::interface::{LinkedModuleInterface, UnlinkedModuleInterface};
use telos_modules::project::ProjectUniverse;
use telos_modules::query::ModuleQueryFacade;
use telos_modules::stabilization::ResolverGeneration;
use telos_modules::topology::ModuleTopology;

fn collect_internal_incidents(callable_analyses: impl IntoIterator<Item = Arc<crate::checker::CallableAnalysis>>) -> Arc<[InternalSemanticIncident]> {
    let mut incidents = Vec::new();
    for analysis in callable_analyses {
        incidents.extend(analysis.internal_incidents.iter().cloned());
    }
    incidents.sort_by_key(|incident| (incident.callable.clone(), incident.id));
    Arc::from(incidents.into_boxed_slice())
}

/// Retained module query products for pure read queries over immutable snapshot.
#[derive(Clone, Debug)]
pub struct ModuleQueryProducts {
    pub universe: Arc<ProjectUniverse>,
    pub unlinked: Arc<BTreeMap<ModuleId, UnlinkedModuleInterface>>,
    pub linked: Arc<BTreeMap<ModuleId, LinkedModuleInterface>>,
    /// Exact canonical import-resolution products retained for semantic and
    /// integration queries. The flattened target map below is a convenience
    /// projection and must not replace these products as evidence.
    pub import_products: Arc<BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>>,
    pub resolved_imports: Arc<BTreeMap<(ModuleId, String), ModuleId>>,
    pub sources: Arc<BTreeMap<ModuleId, SourceLocation>>,
    pub source_modules: Arc<BTreeMap<SourceId, ModuleId>>,
    pub display_path_modules: Arc<BTreeMap<PathBuf, ModuleId>>,
    pub topology: Arc<ModuleTopology>,
    pub reverse_imports: Arc<BTreeMap<ModuleId, BTreeSet<ModuleId>>>,
    /// Shared immutable artifact module base. Source workspaces keep their
    /// mutable interface maps in the fields above; artifact publication reads
    /// this canonical owner directly and retains only its mutable overlays.
    pub external_modules: Option<Arc<CanonicalExternalModuleWorld>>,
    /// Frozen artifact import indexes, used when the canonical module base is
    /// present. Source snapshots continue to use the BTreeMap fields above.
    pub resolved_imports_authority: Option<ModuleAuthorityMap<(ModuleId, String), ModuleId>>,
    pub reverse_imports_authority: Option<ModuleAuthorityMap<ModuleId, ModuleAuthoritySet<ModuleId>>>,
}

pub struct ModuleQueryProductsInputs {
    pub universe: Arc<ProjectUniverse>,
    pub unlinked: Arc<BTreeMap<ModuleId, UnlinkedModuleInterface>>,
    pub linked: Arc<BTreeMap<ModuleId, LinkedModuleInterface>>,
    pub import_products: Arc<BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>>,
    pub resolved_imports: Arc<BTreeMap<(ModuleId, String), ModuleId>>,
    pub sources: Arc<BTreeMap<ModuleId, SourceLocation>>,
    pub topology: Arc<ModuleTopology>,
    pub reverse_imports: Arc<BTreeMap<ModuleId, BTreeSet<ModuleId>>>,
}

#[derive(Debug)]
pub enum ModuleQueryProductsBuildError {
    Allocation(telos_type_meta::allocation::AllocationError),
    DuplicateKey,
}

impl From<telos_type_meta::allocation::AllocationError> for ModuleQueryProductsBuildError {
    fn from(error: telos_type_meta::allocation::AllocationError) -> Self {
        Self::Allocation(error)
    }
}

impl ModuleQueryProducts {
    pub fn new(inputs: ModuleQueryProductsInputs) -> Self {
        let ModuleQueryProductsInputs {
            universe,
            unlinked,
            linked,
            import_products,
            resolved_imports,
            sources,
            topology,
            reverse_imports,
        } = inputs;
        let source_modules = Arc::new(sources.iter().map(|(module, location)| (location.source_id.clone(), module.clone())).collect());
        let display_path_modules = Arc::new(
            sources
                .iter()
                .map(|(module, location)| (location.display_path.clone(), module.clone()))
                .collect(),
        );
        Self {
            universe,
            unlinked,
            linked,
            import_products,
            resolved_imports,
            sources,
            source_modules,
            display_path_modules,
            topology,
            reverse_imports,
            external_modules: None,
            resolved_imports_authority: None,
            reverse_imports_authority: None,
        }
    }

    pub fn empty() -> Self {
        let universe = Arc::new(ProjectUniverse::new());
        let topology = Arc::new(ModuleTopology::from_parts(ResolverGeneration(0), &universe, &BTreeMap::new(), &BTreeMap::new()));
        Self {
            universe,
            unlinked: Arc::new(BTreeMap::new()),
            linked: Arc::new(BTreeMap::new()),
            import_products: Arc::new(BTreeMap::new()),
            resolved_imports: Arc::new(BTreeMap::new()),
            sources: Arc::new(BTreeMap::new()),
            source_modules: Arc::new(BTreeMap::new()),
            display_path_modules: Arc::new(BTreeMap::new()),
            topology,
            reverse_imports: Arc::new(BTreeMap::new()),
            external_modules: None,
            resolved_imports_authority: None,
            reverse_imports_authority: None,
        }
    }

    pub fn empty_with_allocation_budget(
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        let universe = allocations.arc(ProjectUniverse::new())?;
        let topology = allocations.arc(ModuleTopology::from_parts(ResolverGeneration(0), &universe, &BTreeMap::new(), &BTreeMap::new()))?;
        Ok(Self {
            universe,
            unlinked: allocations.arc(BTreeMap::new())?,
            linked: allocations.arc(BTreeMap::new())?,
            import_products: allocations.arc(BTreeMap::new())?,
            resolved_imports: allocations.arc(BTreeMap::new())?,
            sources: allocations.arc(BTreeMap::new())?,
            source_modules: allocations.arc(BTreeMap::new())?,
            display_path_modules: allocations.arc(BTreeMap::new())?,
            topology,
            reverse_imports: allocations.arc(BTreeMap::new())?,
            external_modules: None,
            resolved_imports_authority: None,
            reverse_imports_authority: None,
        })
    }

    pub fn from_external_modules_with_allocation_budget(
        modules: Arc<telos_modules::canonical_products::CanonicalExternalModuleWorld>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, ModuleQueryProductsBuildError> {
        let linked_modules = &modules.linked().modules;
        let import_count = linked_modules
            .values()
            .map(|linked_module| {
                linked_module
                    .bindings
                    .imports
                    .values()
                    .filter(|import_id| linked_module.linked_reads.get(import_id.0 as usize).is_some())
                    .count()
            })
            .try_fold(0usize, |total, count| total.checked_add(count))
            .ok_or(telos_type_meta::allocation::AllocationError::Overflow)?;

        let mut resolved_entries = allocations.vector::<((ModuleId, String), ModuleId)>(import_count)?;
        for (module, linked_module) in linked_modules {
            for (name, import_id) in &linked_module.bindings.imports {
                let Some(read_spec) = linked_module.linked_reads.get(import_id.0 as usize) else {
                    continue;
                };
                let target = match read_spec {
                    telos_modules::linker::LinkedReadSpec::Binding(symbol) => &symbol.module,
                    telos_modules::linker::LinkedReadSpec::Module(target) => target,
                };
                resolved_entries.push((
                    (module.clone_with_allocation_budget(allocations)?, allocations.string(name)?),
                    target.clone_with_allocation_budget(allocations)?,
                ));
            }
        }
        let resolved_imports_authority = ModuleAuthorityMap::from_budgeted_entries(resolved_entries, allocations).map_err(|error| match error {
            telos_modules::authority::ModuleAuthorityBuildError::Allocation(error) => ModuleQueryProductsBuildError::Allocation(error),
            telos_modules::authority::ModuleAuthorityBuildError::Entries(_) | telos_modules::authority::ModuleAuthorityBuildError::SetEntries(_) => {
                ModuleQueryProductsBuildError::DuplicateKey
            }
        })?;

        let mut reverse_pairs = allocations.vector::<(ModuleId, ModuleId)>(resolved_imports_authority.len())?;
        for ((importer, _), target) in resolved_imports_authority.iter() {
            reverse_pairs.push((
                target.clone_with_allocation_budget(allocations)?,
                importer.clone_with_allocation_budget(allocations)?,
            ));
        }
        reverse_pairs.sort_unstable();
        reverse_pairs.dedup();
        let reverse_group_count = reverse_pairs
            .iter()
            .enumerate()
            .filter(|(index, pair)| *index == 0 || reverse_pairs[*index - 1].0 != pair.0)
            .count();
        let mut reverse_group_lengths = allocations.vector::<usize>(reverse_group_count)?;
        let mut cursor = 0;
        while cursor < reverse_pairs.len() {
            let start = cursor;
            let target = &reverse_pairs[cursor].0;
            cursor += 1;
            while cursor < reverse_pairs.len() && &reverse_pairs[cursor].0 == target {
                cursor += 1;
            }
            reverse_group_lengths.push(cursor - start);
        }
        let mut reverse_entries = allocations.vector::<(ModuleId, ModuleAuthoritySet<ModuleId>)>(reverse_group_count)?;
        let mut reverse_pairs = reverse_pairs.into_iter();
        for group_len in reverse_group_lengths {
            let (target, first_importer) = reverse_pairs.next().ok_or(ModuleQueryProductsBuildError::DuplicateKey)?;
            let mut importers = allocations.vector::<ModuleId>(group_len)?;
            importers.push(first_importer);
            for _ in 1..group_len {
                let (_, importer) = reverse_pairs.next().ok_or(ModuleQueryProductsBuildError::DuplicateKey)?;
                importers.push(importer);
            }
            let importers = ModuleAuthoritySet::from_budgeted_sorted_entries(importers, allocations).map_err(|error| match error {
                telos_modules::authority::ModuleAuthorityBuildError::Allocation(error) => ModuleQueryProductsBuildError::Allocation(error),
                telos_modules::authority::ModuleAuthorityBuildError::Entries(_) | telos_modules::authority::ModuleAuthorityBuildError::SetEntries(_) => {
                    ModuleQueryProductsBuildError::DuplicateKey
                }
            })?;
            reverse_entries.push((target, importers));
        }
        let reverse_imports_authority = ModuleAuthorityMap::from_budgeted_sorted_entries(reverse_entries, allocations).map_err(|error| match error {
            telos_modules::authority::ModuleAuthorityBuildError::Allocation(error) => ModuleQueryProductsBuildError::Allocation(error),
            telos_modules::authority::ModuleAuthorityBuildError::Entries(_) | telos_modules::authority::ModuleAuthorityBuildError::SetEntries(_) => {
                ModuleQueryProductsBuildError::DuplicateKey
            }
        })?;

        Ok(Self {
            universe: modules.linked().universe.clone(),
            unlinked: allocations.arc(BTreeMap::new())?,
            linked: allocations.arc(BTreeMap::new())?,
            import_products: allocations.arc(BTreeMap::new())?,
            resolved_imports: allocations.arc(BTreeMap::new())?,
            sources: allocations.arc(BTreeMap::new())?,
            source_modules: allocations.arc(BTreeMap::new())?,
            display_path_modules: allocations.arc(BTreeMap::new())?,
            topology: modules.topology().clone(),
            reverse_imports: allocations.arc(BTreeMap::new())?,
            external_modules: Some(modules),
            resolved_imports_authority: Some(resolved_imports_authority),
            reverse_imports_authority: Some(reverse_imports_authority),
        })
    }

    pub fn linked_interface(&self, module: &ModuleId) -> Option<&LinkedModuleInterface> {
        self.linked.get(module).or_else(|| {
            self.external_modules
                .as_ref()
                .and_then(|external| external.linked().modules.get(module).map(|linked| &linked.interface))
        })
    }

    pub fn linked_module_keys(&self) -> Box<dyn Iterator<Item = &ModuleId> + '_> {
        if let Some(external) = &self.external_modules {
            Box::new(
                external
                    .linked()
                    .modules
                    .keys()
                    .filter(|module| !self.linked.contains_key(*module))
                    .chain(self.linked.keys()),
            )
        } else {
            Box::new(self.linked.keys())
        }
    }
}

impl Default for ModuleQueryProducts {
    fn default() -> Self {
        Self::empty()
    }
}

/// Semantic completeness status of a snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SnapshotStatus {
    Complete,
    Partial { blocked_modules: u32 },
}

impl SnapshotStatus {
    pub fn is_complete(&self) -> bool {
        matches!(self, Self::Complete)
    }

    pub fn is_partial(&self) -> bool {
        matches!(self, Self::Partial { .. })
    }
}

use crate::associated::AssociatedFamilyTable;
use crate::data_semantics::DataSemanticTable;
use crate::enum_requirements::EnumRequirementTable;
use crate::enum_semantics::EnumSemanticTable;

/// Immutable semantic snapshot representing a consistent view of the workspace.
#[derive(Clone, Debug)]
pub struct SemanticSnapshot {
    pub id: SnapshotId,
    pub generation: u64,
    pub store: Arc<TypeStore>,
    pub sources: Arc<BTreeMap<ModuleId, Arc<ParsedModuleUnit>>>,
    /// Read-only compiler-generated source documents used solely for semantic
    /// provenance and editor presentation. They are never analysis inputs.
    pub presentation_sources: Arc<BTreeMap<ModuleId, Arc<str>>>,
    /// Immutable compiler-owned documentation index attached to canonical semantic identities.
    pub documentation: Arc<crate::documentation::DocumentationIndex>,
    pub surfaces: Arc<crate::parent_map::ParentMap<DeclarationId, DeclarationSurface>>,
    pub dispatch: Arc<SurfaceDispatchResolver>,
    pub callable_declaration_contracts: Arc<CallableDeclarationContractTable>,
    pub callable_signatures: Arc<CallableSignatureTable>,
    /// Canonical class-side factory to instance-initializer construction paths.
    pub constructor_initializations: Arc<ConstructorInitializationTable>,
    /// Canonical accepted callable-definition provenance, keyed by the
    /// target-owned callable identity. Backend lowering consumes this map
    /// directly and must not reconstruct acceptance from source locations.
    pub callable_definitions: Arc<crate::parent_map::ParentMap<crate::identity::CallableId, EffectiveCallableDefinition>>,
    /// Explicit conformance heads published for this exact semantic snapshot.
    /// The index contains source-head matches only, never witness evidence.
    pub conformance_index: Arc<ConformanceIndex>,
    /// Source witness/default selections, keyed by the declaring conformance
    /// identity. Exact evidence is derived only from this canonical plan.
    pub conformance_witness_plans: Arc<crate::impls::ConformanceWitnessPlans>,
    /// Source-owned admission inputs retained between editable revisions.
    /// Imported immutable plans do not require source admission reconstruction.
    pub conformance_admission: Arc<crate::impls::ConformanceAdmissionFacts>,
    /// Guarded derived conformance rules published for this semantic snapshot.
    pub derived_conformance_rules: Arc<crate::derived_conformance::DerivedConformanceRuleIndex>,
    /// Bounded ordinary receiver/selector discovery for trait evidence.
    pub trait_dispatch_index: Arc<TraitDispatchIndex>,
    pub field_signatures: Arc<FieldSignatureTable>,
    pub declarations: Arc<DeclarationTypeTable>,
    pub type_aliases: Arc<TypeAliasTable>,
    /// Generic contract headers for first-class traits. Traits deliberately
    /// do not appear in `declarations` as nominal/class-object type entries.
    pub trait_headers: Arc<TraitHeaderTable>,
    /// Complete body-independent behavioral contract surfaces for traits.
    pub trait_surfaces: Arc<TraitSurfaceTable>,
    pub hierarchy: Arc<MapTypeHierarchy>,
    pub diagnostics: Arc<BTreeMap<ModuleId, Arc<[SemanticDiagnostic]>>>,
    pub semantic_graph: Arc<SemanticGraph>,
    pub callable_analyses: Arc<crate::checker::CallableAnalysisTable>,
    /// Checked runtime attribute constructions, retained for ordinary executable lowering.
    pub attribute_analyses: Arc<BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_analysis::AttributeArgumentAnalysis>>>,
    /// Staging products of privileged attribute applications (ATTR-STATIC-CONFIG).
    pub privileged_attributes: Arc<BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>>,
    /// Canonical declaration-scoped attribute publications (reflection, artifacts, and incremental reuse).
    pub attribute_publications: Arc<BTreeMap<DeclarationId, Arc<crate::attribute_publication::AttributePublicationProduct>>>,
    /// Validated `@deprecated` metadata keyed by canonical semantic identity.
    pub deprecations: Arc<crate::deprecation::DeprecationTable>,
    /// Canonical typed testing registrations emitted by completed attribute hooks.
    pub testing_registrations: Arc<crate::testing_attribute::TestRegistrationProduct>,
    /// Imported attribute publication input fingerprints preserved across source-free artifacts.
    pub attribute_input_fingerprints: Arc<BTreeMap<DeclarationId, crate::db::InputFingerprint>>,
    /// Canonical declaration Pack contracts for attribute targets, by exact callable.
    pub attribute_argument_packs: Arc<BTreeMap<CallableId, TypeId>>,
    /// Effective interceptable callables for each class-wide attribute host.
    pub class_wide_attribute_targets: Arc<BTreeMap<DeclarationId, BTreeSet<CallableId>>>,
    /// Exact declaration-only callables deferred to implementation derivation.
    pub pending_attribute_providers: Arc<crate::attribute_staging::PendingAttributeProviders>,
    /// Internal analyzer incidents, kept separate from source diagnostics.
    pub internal_incidents: Arc<[InternalSemanticIncident]>,
    pub formal_projection: Arc<FormalSemanticProjection>,
    pub source_index: Arc<SourceSemanticIndex>,
    /// Immutable advisory runtime-shape products for this exact snapshot.
    pub advisory: Arc<AdvisoryWorkspace>,
    pub module_products: Arc<ModuleQueryProducts>,
    pub data_semantics: Arc<DataSemanticTable>,
    pub enum_semantics: Arc<EnumSemanticTable>,
    pub enum_requirements: Arc<EnumRequirementTable>,
    /// Canonical class abstractness: declared modifier plus unresolved
    /// abstract-member requirements. A missing row is unavailable, never concrete.
    pub class_instantiation: Arc<crate::class_instantiation::ClassInstantiationTable>,
    pub associated_surfaces: Arc<AssociatedFamilyTable>,
    /// Checked source type-member contracts keyed by stable declaration identity.
    /// Associated namespace selection remains exclusively in `associated_surfaces`.
    pub type_member_declarations:
        Arc<crate::parent_map::ParentMap<crate::types::type_member::TypeMemberDeclarationId, Arc<crate::db::product::TypeMemberDeclarationProduct>>>,
    /// Checked associated static-domain declarations keyed by stable owner/name identity.
    pub associated_static_domains: Arc<
        crate::ordered_map::OrderedMap<crate::identity::AssociatedStaticDomainDeclarationId, Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>>,
    >,
    /// Source-structural static case membership, independent of payload validity.
    pub static_case_catalogs:
        Arc<crate::ordered_map::OrderedMap<crate::identity::StaticDomainDeclarationId, Arc<crate::static_case::StaticDomainCaseCatalogProduct>>>,
    /// Checked constructor contracts keyed by stable static-case identity.
    pub static_case_signatures: Arc<crate::ordered_map::OrderedMap<crate::identity::StaticCaseId, Arc<crate::static_case::StaticCaseSignatureProduct>>>,
    /// Checked static definitions keyed by declaration identity.
    pub static_definitions: Arc<StaticDefinitionTable>,
    /// Checked compile-time constants keyed by canonical static constant identity.
    pub static_constants: Arc<StaticConstantTable>,
    /// Canonical executable callable bodies shared by source and artifact evaluation.
    pub static_callable_programs: Arc<crate::static_callable::StaticCallableProgramTable>,
    /// Immutable static-value arena shared by semantic products in this store lineage.
    pub static_values: Arc<StaticValueStore>,
    /// Ordinary-checker facts keyed by stable module binding identity.
    pub module_static_bindings: Arc<crate::parent_map::ParentMap<ModuleId, Arc<ModuleStaticBindingIndex>>>,
    /// Retained source-local semantic structure shards for incremental reuse.
    pub semantic_structure_shards: Arc<BTreeMap<ModuleId, Arc<ModuleSemanticStructureShard>>>,
    /// Canonical module-function selector products keyed by source module.
    /// Callable signatures remain authoritative in `callable_signatures`.
    pub module_function_tables: Arc<BTreeMap<ModuleId, Arc<ModuleFunctionTable>>>,
    /// Certified typed route sets of multi-arm module-function entries.
    /// Declaration-owned routes live on their surface rows instead.
    pub module_routes: Arc<BTreeMap<crate::identity::DispatchEntryId, Arc<crate::routes::DeclaredRouteSet>>>,
    /// Observed and inferred dependency use-phases for each imported source binding.
    pub import_phase_products: Arc<telos_modules::authority::ModuleAuthorityMap<ModuleId, telos_modules::linker::ModuleImportPhaseProduct>>,
    /// Runtime dependency requirements discovered during semantic analysis.
    pub generated_runtime_requirements: Arc<[telos_modules::RuntimeDependencyRequirement]>,
    /// Validated `deriving CliArguments` plans keyed by canonical target declaration.
    pub cli_derivation_plans: Arc<BTreeMap<DeclarationId, crate::cli_derive_plan::CliDerivationPlan>>,
    /// Fully checked ordinary witnesses and exact source recipe projections.
    pub error_recipes: Arc<BTreeMap<DeclarationId, crate::error_recipe::ErrorRecipe>>,
    pub recipe_aliases: Arc<BTreeMap<ModuleId, Vec<crate::error_recipe::RecipeAlias>>>,
    /// Synthetic `cli` root module alias bindings injected during `CliArguments` elaboration.
    pub cli_derivation_aliases: Arc<BTreeMap<ModuleId, crate::cli_derive::CliDerivationAliasBinding>>,
    pub status: SnapshotStatus,
}

impl SemanticSnapshot {
    /// All ordinary bodies and retained runtime attribute constructor bodies.
    pub fn executable_analyses(&self) -> impl Iterator<Item = (&CallableId, &Arc<crate::checker::CallableAnalysis>)> {
        self.callable_analyses.iter().chain(
            self.attribute_analyses
                .values()
                .filter(|product| product.id.is_construction())
                .map(|product| (&product.analysis.callable, &product.analysis)),
        )
    }

    pub fn is_source_free_artifact_complete(&self) -> bool {
        self.status.is_complete() && self.has_source_free_artifact_contents()
    }

    pub fn has_source_free_artifact_contents(&self) -> bool {
        let has_callable_body_facts = self.callable_analyses.values().any(|analysis| {
            !analysis.expressions.is_empty()
                || !analysis.bindings.is_empty()
                || !analysis.associated_resolutions.is_empty()
                || !analysis.callable_reference_resolutions.is_empty()
                || !analysis.family_applications.is_empty()
                || !analysis.match_resolutions.is_empty()
                || !analysis.pattern_site_resolutions.is_empty()
        });
        let callable_analyses_are_complete = self.callable_analyses.values().all(|analysis| analysis.status.is_complete());
        let has_module_query_authority = self
            .module_products
            .external_modules
            .as_ref()
            .is_some_and(|modules| !modules.interfaces().is_empty() && !modules.linked().modules.is_empty())
            || (!self.module_products.unlinked.is_empty() && !self.module_products.linked.is_empty());
        self.sources.is_empty()
            && self.presentation_sources.is_empty()
            && !self.callable_analyses.is_empty()
            && callable_analyses_are_complete
            && has_callable_body_facts
            && !self.callable_signatures.is_empty()
            && !self.callable_definitions.is_empty()
            && !self.constructor_initializations.is_empty()
            && !self.field_signatures.is_empty()
            && !self.trait_surfaces.is_empty()
            && !self.trait_headers.is_empty()
            && !self.declarations.is_empty()
            && !self.hierarchy.is_empty()
            && !self.dispatch.surfaces().is_empty()
            && !self.data_semantics.data_decls.is_empty()
            && !self.enum_semantics.enums.is_empty()
            && !self.enum_requirements.requirements.is_empty()
            && !self.type_aliases.is_empty()
            && self.conformance_index.iter().next().is_some()
            && !self.conformance_witness_plans.is_empty()
            && !self.derived_conformance_rules.is_empty()
            && !self.trait_dispatch_index.is_empty()
            && self.associated_surfaces.surfaces.iter().next().is_some()
            && self.type_member_declarations.iter().next().is_some()
            && !self.static_definitions.is_empty()
            && !self.static_constants.is_empty()
            && self.module_static_bindings.iter().next().is_some()
            && has_module_query_authority
    }

    // Snapshot construction intentionally mirrors its immutable field layout.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        workspace: WorkspaceId,
        revision: SemanticRevision,
        generation: u64,
        store: Arc<TypeStore>,
        sources: Arc<BTreeMap<ModuleId, Arc<ParsedModuleUnit>>>,
        surfaces: Arc<crate::parent_map::ParentMap<DeclarationId, DeclarationSurface>>,
        dispatch: Arc<SurfaceDispatchResolver>,
        callable_signatures: Arc<CallableSignatureTable>,
        declarations: Arc<DeclarationTypeTable>,
        hierarchy: Arc<MapTypeHierarchy>,
        diagnostics: Arc<BTreeMap<ModuleId, Arc<[SemanticDiagnostic]>>>,
        semantic_graph: Arc<SemanticGraph>,
    ) -> Self {
        let store_id = store.id();
        let id = SnapshotId::new(workspace, revision, store_id);
        Self {
            id,
            generation,
            store,
            sources,
            presentation_sources: Arc::new(BTreeMap::new()),
            documentation: Arc::new(crate::documentation::DocumentationIndex::new()),
            surfaces,
            dispatch,
            callable_declaration_contracts: Arc::new(CallableDeclarationContractTable::new()),
            callable_signatures,
            attribute_analyses: Arc::new(BTreeMap::new()),
            privileged_attributes: Arc::new(BTreeMap::new()),
            attribute_publications: Arc::new(BTreeMap::new()),
            deprecations: Arc::new(crate::deprecation::DeprecationTable::default()),
            testing_registrations: Arc::new(crate::testing_attribute::TestRegistrationProduct::default()),
            attribute_input_fingerprints: Arc::new(BTreeMap::new()),
            attribute_argument_packs: Arc::new(BTreeMap::new()),
            class_wide_attribute_targets: Arc::default(),
            pending_attribute_providers: Arc::new(BTreeMap::new()),
            constructor_initializations: Arc::new(ConstructorInitializationTable::default()),
            callable_definitions: Arc::new(crate::parent_map::ParentMap::default()),
            conformance_index: Arc::new(ConformanceIndex::new()),
            conformance_witness_plans: Arc::new(crate::parent_map::ParentMap::default()),
            conformance_admission: Arc::new(crate::impls::ConformanceAdmissionFacts::default()),
            derived_conformance_rules: Arc::new(crate::derived_conformance::DerivedConformanceRuleIndex::new()),
            trait_dispatch_index: Arc::new(TraitDispatchIndex::default()),
            field_signatures: Arc::new(FieldSignatureTable::new()),
            declarations,
            type_aliases: Arc::new(TypeAliasTable::new()),
            trait_headers: Arc::new(TraitHeaderTable::new()),
            trait_surfaces: Arc::new(TraitSurfaceTable::new()),
            hierarchy,
            diagnostics,
            semantic_graph,
            callable_analyses: Arc::new(crate::checker::CallableAnalysisTable::new()),
            internal_incidents: Arc::from([]),
            formal_projection: Arc::new(FormalSemanticProjection::default()),
            source_index: Arc::new(SourceSemanticIndex::default()),
            advisory: Arc::new(AdvisoryWorkspace::default()),
            module_products: Arc::new(ModuleQueryProducts::empty()),
            data_semantics: Arc::new(DataSemanticTable::new()),
            enum_semantics: Arc::new(EnumSemanticTable::new()),
            enum_requirements: Arc::new(EnumRequirementTable::new()),
            class_instantiation: Arc::new(crate::class_instantiation::ClassInstantiationTable::new()),
            associated_surfaces: Arc::new(AssociatedFamilyTable::new()),
            type_member_declarations: Arc::new(crate::parent_map::ParentMap::default()),
            associated_static_domains: Arc::new(crate::ordered_map::OrderedMap::default()),
            static_case_catalogs: Arc::new(crate::ordered_map::OrderedMap::default()),
            static_case_signatures: Arc::new(crate::ordered_map::OrderedMap::default()),
            static_definitions: Arc::new(StaticDefinitionTable::new()),
            static_constants: Arc::new(StaticConstantTable::new()),
            static_callable_programs: Arc::new(crate::static_callable::StaticCallableProgramTable::default()),
            static_values: Arc::new(StaticValueStore::new()),
            module_static_bindings: Arc::new(crate::parent_map::ParentMap::default()),
            semantic_structure_shards: Arc::new(BTreeMap::new()),
            module_function_tables: Arc::new(BTreeMap::new()),
            module_routes: Arc::new(BTreeMap::new()),
            import_phase_products: Arc::new(telos_modules::authority::ModuleAuthorityMap::new()),
            generated_runtime_requirements: Arc::from([]),
            cli_derivation_plans: Arc::new(BTreeMap::new()),
            error_recipes: Arc::default(),
            recipe_aliases: Arc::default(),
            cli_derivation_aliases: Arc::new(BTreeMap::new()),
            status: SnapshotStatus::Complete,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_callable_analyses(
        workspace: WorkspaceId,
        revision: SemanticRevision,
        generation: u64,
        store: Arc<TypeStore>,
        sources: Arc<BTreeMap<ModuleId, Arc<ParsedModuleUnit>>>,
        surfaces: Arc<crate::parent_map::ParentMap<DeclarationId, DeclarationSurface>>,
        dispatch: Arc<SurfaceDispatchResolver>,
        callable_signatures: Arc<CallableSignatureTable>,
        declarations: Arc<DeclarationTypeTable>,
        hierarchy: Arc<MapTypeHierarchy>,
        diagnostics: Arc<BTreeMap<ModuleId, Arc<[SemanticDiagnostic]>>>,
        semantic_graph: Arc<SemanticGraph>,
        callable_analyses: HashMap<crate::identity::CallableId, Arc<crate::checker::CallableAnalysis>>,
    ) -> Self {
        let formal_projection = Arc::new(FormalSemanticProjection::from_callable_analyses(&callable_analyses));
        Self::new_with_callable_analyses_and_projection(
            workspace,
            revision,
            generation,
            store,
            sources,
            surfaces,
            dispatch,
            callable_signatures,
            declarations,
            hierarchy,
            diagnostics,
            semantic_graph,
            callable_analyses,
            formal_projection,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_callable_analyses_and_projection(
        workspace: WorkspaceId,
        revision: SemanticRevision,
        generation: u64,
        store: Arc<TypeStore>,
        sources: Arc<BTreeMap<ModuleId, Arc<ParsedModuleUnit>>>,
        surfaces: Arc<crate::parent_map::ParentMap<DeclarationId, DeclarationSurface>>,
        dispatch: Arc<SurfaceDispatchResolver>,
        callable_signatures: Arc<CallableSignatureTable>,
        declarations: Arc<DeclarationTypeTable>,
        hierarchy: Arc<MapTypeHierarchy>,
        diagnostics: Arc<BTreeMap<ModuleId, Arc<[SemanticDiagnostic]>>>,
        semantic_graph: Arc<SemanticGraph>,
        callable_analyses: HashMap<crate::identity::CallableId, Arc<crate::checker::CallableAnalysis>>,
        formal_projection: Arc<FormalSemanticProjection>,
    ) -> Self {
        let store_id = store.id();
        let id = SnapshotId::new(workspace, revision, store_id);
        let internal_incidents = collect_internal_incidents(callable_analyses.values().cloned());
        let callable_analyses = crate::checker::CallableAnalysisTable::from(callable_analyses);
        Self {
            id,
            generation,
            store,
            sources,
            presentation_sources: Arc::new(BTreeMap::new()),
            documentation: Arc::new(crate::documentation::DocumentationIndex::new()),
            surfaces,
            dispatch,
            callable_declaration_contracts: Arc::new(CallableDeclarationContractTable::new()),
            callable_signatures,
            attribute_analyses: Arc::new(BTreeMap::new()),
            privileged_attributes: Arc::new(BTreeMap::new()),
            attribute_publications: Arc::new(BTreeMap::new()),
            deprecations: Arc::new(crate::deprecation::DeprecationTable::default()),
            testing_registrations: Arc::new(crate::testing_attribute::TestRegistrationProduct::default()),
            attribute_input_fingerprints: Arc::new(BTreeMap::new()),
            attribute_argument_packs: Arc::new(BTreeMap::new()),
            class_wide_attribute_targets: Arc::default(),
            pending_attribute_providers: Arc::new(BTreeMap::new()),
            constructor_initializations: Arc::new(ConstructorInitializationTable::default()),
            callable_definitions: Arc::new(crate::parent_map::ParentMap::default()),
            conformance_index: Arc::new(ConformanceIndex::new()),
            conformance_witness_plans: Arc::new(crate::parent_map::ParentMap::default()),
            conformance_admission: Arc::new(crate::impls::ConformanceAdmissionFacts::default()),
            derived_conformance_rules: Arc::new(crate::derived_conformance::DerivedConformanceRuleIndex::new()),
            trait_dispatch_index: Arc::new(TraitDispatchIndex::default()),
            field_signatures: Arc::new(FieldSignatureTable::new()),
            declarations,
            type_aliases: Arc::new(TypeAliasTable::new()),
            trait_headers: Arc::new(TraitHeaderTable::new()),
            trait_surfaces: Arc::new(TraitSurfaceTable::new()),
            hierarchy,
            diagnostics,
            semantic_graph,
            callable_analyses: Arc::new(callable_analyses),
            internal_incidents,
            formal_projection,
            source_index: Arc::new(SourceSemanticIndex::default()),
            advisory: Arc::new(AdvisoryWorkspace::default()),
            module_products: Arc::new(ModuleQueryProducts::empty()),
            data_semantics: Arc::new(DataSemanticTable::new()),
            enum_semantics: Arc::new(EnumSemanticTable::new()),
            enum_requirements: Arc::new(EnumRequirementTable::new()),
            class_instantiation: Arc::new(crate::class_instantiation::ClassInstantiationTable::new()),
            associated_surfaces: Arc::new(AssociatedFamilyTable::new()),
            type_member_declarations: Arc::new(crate::parent_map::ParentMap::default()),
            associated_static_domains: Arc::new(crate::ordered_map::OrderedMap::default()),
            static_case_catalogs: Arc::new(crate::ordered_map::OrderedMap::default()),
            static_case_signatures: Arc::new(crate::ordered_map::OrderedMap::default()),
            static_definitions: Arc::new(StaticDefinitionTable::new()),
            static_constants: Arc::new(StaticConstantTable::new()),
            static_callable_programs: Arc::new(crate::static_callable::StaticCallableProgramTable::default()),
            static_values: Arc::new(StaticValueStore::new()),
            module_static_bindings: Arc::new(crate::parent_map::ParentMap::default()),
            semantic_structure_shards: Arc::new(BTreeMap::new()),
            module_function_tables: Arc::new(BTreeMap::new()),
            module_routes: Arc::new(BTreeMap::new()),
            import_phase_products: Arc::new(telos_modules::authority::ModuleAuthorityMap::new()),
            generated_runtime_requirements: Arc::from([]),
            cli_derivation_plans: Arc::new(BTreeMap::new()),
            error_recipes: Arc::default(),
            recipe_aliases: Arc::default(),
            cli_derivation_aliases: Arc::new(BTreeMap::new()),
            status: SnapshotStatus::Complete,
        }
    }

    pub fn with_status(mut self, status: SnapshotStatus) -> Self {
        self.status = status;
        self
    }

    pub fn with_data_semantics(mut self, data_semantics: Arc<DataSemanticTable>) -> Self {
        self.data_semantics = data_semantics;
        self
    }

    pub fn with_enum_semantics(mut self, enum_semantics: Arc<EnumSemanticTable>) -> Self {
        self.enum_semantics = enum_semantics;
        self
    }

    pub fn with_enum_requirements(mut self, enum_requirements: Arc<EnumRequirementTable>) -> Self {
        self.enum_requirements = enum_requirements;
        self
    }

    pub fn with_class_instantiation(mut self, class_instantiation: Arc<crate::class_instantiation::ClassInstantiationTable>) -> Self {
        self.class_instantiation = class_instantiation;
        self
    }

    pub fn with_associated_surfaces(mut self, associated_surfaces: Arc<AssociatedFamilyTable>) -> Self {
        self.associated_surfaces = associated_surfaces;
        self
    }

    pub fn with_type_member_declarations(
        mut self,
        declarations: Arc<
            crate::parent_map::ParentMap<crate::types::type_member::TypeMemberDeclarationId, Arc<crate::db::product::TypeMemberDeclarationProduct>>,
        >,
    ) -> Self {
        self.type_member_declarations = declarations;
        self
    }

    pub fn with_associated_static_domains(
        mut self,
        domains: Arc<
            crate::ordered_map::OrderedMap<
                crate::identity::AssociatedStaticDomainDeclarationId,
                Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>,
            >,
        >,
    ) -> Self {
        self.associated_static_domains = domains;
        self
    }

    pub fn with_static_case_catalogs(
        mut self,
        catalogs: Arc<crate::ordered_map::OrderedMap<crate::identity::StaticDomainDeclarationId, Arc<crate::static_case::StaticDomainCaseCatalogProduct>>>,
    ) -> Self {
        self.static_case_catalogs = catalogs;
        self
    }

    pub fn with_static_case_signatures(
        mut self,
        signatures: Arc<crate::ordered_map::OrderedMap<crate::identity::StaticCaseId, Arc<crate::static_case::StaticCaseSignatureProduct>>>,
    ) -> Self {
        self.static_case_signatures = signatures;
        self
    }

    pub fn with_static_definitions(mut self, static_definitions: Arc<StaticDefinitionTable>) -> Self {
        self.static_definitions = static_definitions;
        self
    }

    pub fn with_static_constants(mut self, static_constants: Arc<StaticConstantTable>) -> Self {
        self.static_constants = static_constants;
        self
    }

    /// Publishes canonical callable programs without retaining their source syntax.
    pub fn with_static_callable_programs(mut self, programs: Arc<crate::static_callable::StaticCallableProgramTable>) -> Self {
        self.static_callable_programs = programs;
        self
    }

    /// Publishes the session-owned static-value arena for this snapshot.
    pub fn with_static_values(mut self, static_values: Arc<StaticValueStore>) -> Self {
        self.static_values = static_values;
        self
    }

    /// Publishes ordinary checker facts for stable module binding identities.
    pub fn with_module_static_bindings(mut self, bindings: Arc<crate::parent_map::ParentMap<ModuleId, Arc<ModuleStaticBindingIndex>>>) -> Self {
        self.module_static_bindings = bindings;
        self
    }

    /// Attaches retained source-local semantic structure shards.
    pub fn with_semantic_structure_shards(mut self, shards: Arc<BTreeMap<ModuleId, Arc<ModuleSemanticStructureShard>>>) -> Self {
        self.semantic_structure_shards = shards;
        self
    }

    /// Publishes canonical module-function selector products by source module.
    pub fn with_module_routes(mut self, routes: Arc<BTreeMap<crate::identity::DispatchEntryId, Arc<crate::routes::DeclaredRouteSet>>>) -> Self {
        self.module_routes = routes;
        self
    }

    pub fn with_module_function_tables(mut self, tables: Arc<BTreeMap<ModuleId, Arc<ModuleFunctionTable>>>) -> Self {
        self.module_function_tables = tables;
        self
    }

    pub fn with_type_aliases(mut self, aliases: Arc<TypeAliasTable>) -> Self {
        self.type_aliases = aliases;
        self
    }

    pub fn with_trait_headers(mut self, trait_headers: Arc<TraitHeaderTable>) -> Self {
        self.trait_headers = trait_headers;
        self
    }

    pub fn with_trait_surfaces(mut self, trait_surfaces: Arc<TraitSurfaceTable>) -> Self {
        self.trait_surfaces = trait_surfaces;
        self
    }

    pub fn with_field_signatures(mut self, field_signatures: Arc<FieldSignatureTable>) -> Self {
        self.field_signatures = field_signatures;
        self
    }

    /// Replaces the snapshot's canonical constructor/initializer products.
    pub fn with_constructor_initializations(mut self, products: Arc<ConstructorInitializationTable>) -> Self {
        self.constructor_initializations = products;
        self
    }

    /// Attaches the accepted callable definitions for this exact snapshot.
    pub fn with_callable_definitions(
        mut self,
        definitions: Arc<crate::parent_map::ParentMap<crate::identity::CallableId, EffectiveCallableDefinition>>,
    ) -> Self {
        self.callable_definitions = definitions;
        self
    }

    /// Attaches the immutable explicit-conformance head index for this snapshot.
    pub fn with_conformance_index(mut self, conformance_index: Arc<ConformanceIndex>) -> Self {
        self.conformance_index = conformance_index;
        self
    }

    pub fn with_conformance_witness_plans(mut self, plans: Arc<crate::impls::ConformanceWitnessPlans>) -> Self {
        self.conformance_witness_plans = plans;
        self
    }

    pub fn with_derived_conformance_rules(mut self, rules: Arc<crate::derived_conformance::DerivedConformanceRuleIndex>) -> Self {
        self.derived_conformance_rules = rules;
        self
    }

    pub fn with_trait_dispatch_index(mut self, index: Arc<TraitDispatchIndex>) -> Self {
        self.trait_dispatch_index = index;
        self
    }

    /// Resolves a receiver/selector lookup through exact P1/P2 trait evidence
    /// after ordinary inherent lookup has missed.
    pub fn resolve_trait_evidenced_candidates(&self, receiver: TypeId, selector: &Selector, side: crate::identity::DispatchSide) -> TraitDispatchResolution {
        let mut store = self.store.fork_query_overlay();
        self.resolve_trait_evidenced_candidates_in(&mut store, receiver, selector, side)
    }

    /// Resolves trait-evidenced candidates using a caller-supplied query
    /// overlay store so loops over selectors share one overlay allocation.
    pub(crate) fn resolve_trait_evidenced_candidates_in(
        &self,
        store: &mut crate::types::TypeStore,
        receiver: TypeId,
        selector: &Selector,
        side: crate::identity::DispatchSide,
    ) -> TraitDispatchResolution {
        crate::trait_dispatch::resolve_trait_evidenced_candidates(
            &self.trait_dispatch_index,
            &self.conformance_index,
            &self.conformance_witness_plans,
            &self.trait_surfaces,
            &self.derived_conformance_rules,
            None,
            &self.declarations,
            store,
            self.hierarchy.as_ref(),
            receiver,
            selector,
            side,
        )
    }

    /// Resolves exact conformance evidence from the immutable source plan.
    /// This query is intentionally pure: it forks a lightweight query overlay
    /// and cannot mutate the published snapshot or reselect witnesses.
    pub fn resolve_conformance_evidence(&self, target: TypeId, trait_ref: &TraitRef) -> ConformanceResolution {
        let mut store = self.store.fork_query_overlay();
        if !self.trait_surfaces.contains(&trait_ref.declaration) {
            return ConformanceResolution::InternalFailure("trait surface is unavailable for conformance evidence".into());
        }
        crate::impls::resolve_conformance_evidence_with_surfaces(
            &self.conformance_index,
            &self.conformance_witness_plans,
            &self.trait_surfaces,
            &self.declarations,
            &mut store,
            self.hierarchy.as_ref(),
            target,
            trait_ref,
        )
    }

    pub fn conformance_evidence_for(&self, target: TypeId, trait_ref: &TraitRef) -> Option<Arc<ConformanceEvidence>> {
        match self.resolve_conformance_evidence(target, trait_ref) {
            ConformanceResolution::Proven(evidence) => Some(evidence),
            _ => None,
        }
    }

    /// A selected conditional implementation needs the proofs for its own
    /// constraints. A raw witness head alone cannot authorize those slots.
    pub fn checked_implementation_evidence(
        &self,
        head: &Arc<ConformanceEvidence>,
        caller: Option<&crate::generic_evidence::GenericEvidenceEnvironment>,
    ) -> Option<crate::generic_evidence::GenericConformanceEvidence> {
        use crate::generic_evidence::{GenericConformanceEvidence, GenericConformanceProof, query_generic_conformance_proof};
        let plan = self.conformance_witness_plans.get(&head.source_head)?;
        if plan.generic_signature.as_ref().is_none_or(|sig| sig.constraints.is_empty()) {
            return Some(GenericConformanceEvidence::Exact(Arc::clone(head)));
        }
        let mut store = self.store.fork_query_overlay();
        let proof = query_generic_conformance_proof(
            &crate::types::parameter::TypeTerm::Canonical(head.exact_target),
            &head.exact_trait_ref,
            caller,
            Some(&self.conformance_index),
            Some(&self.conformance_witness_plans),
            Some(&self.trait_surfaces),
            Some(&self.derived_conformance_rules),
            Some(&self.declarations),
            Some(self.hierarchy.as_ref()),
            Some(&mut store),
        );
        match proof {
            GenericConformanceProof::Proven(GenericConformanceEvidence::Derived(derived))
                if derived.exact_source().is_some_and(|source| source.source_head == head.source_head) =>
            {
                Some(GenericConformanceEvidence::Derived(derived))
            }
            GenericConformanceProof::Proven(GenericConformanceEvidence::Exact(exact)) if exact.source_head == head.source_head => {
                Some(GenericConformanceEvidence::Exact(exact))
            }
            _ => None,
        }
    }

    /// A forwarding proxy can expose the registered final route of its
    /// checked T::Surface. This grants no conformance to the surface itself.
    pub fn proxy_final_route(&self, call: &crate::checker::analysis::CallSpecialization) -> Option<crate::identity::CallableId> {
        use crate::types::store::StaticArgument;
        let binding = |index| {
            call.bindings.iter().find_map(|(parameter, argument)| match argument {
                StaticArgument::Term(ty) if self.store.type_parameter(*parameter).index == index => Some(*ty),
                _ => None,
            })
        };
        let surface = binding(crate::core_surface::proxy_of_surface_parameter(&call.callable)?)?;
        let target = binding(crate::core_surface::proxy_of_target_parameter(&call.callable)?)?;
        if crate::types::projection::behavioral_surface_subject(&self.store, surface) != Some(target) {
            return None;
        }
        let proof = self.conformance_evidence_for(target, &crate::core_surface::registered_error_trait())?;
        let registered = crate::core_surface::trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT).ok()?;
        // Match ordinary send precedence. A nominal route (including an
        // inherited one) already has a stub and must keep its own contract.
        let owner = self.store.nominal_origin_declaration(target)?;
        if self
            .dispatch
            .resolve_callable_id(self.hierarchy.as_ref(), owner, registered.side, &registered.selector)
            .is_some()
        {
            return None;
        }
        proof.requirements.iter().find_map(|(requirement, selection)| match selection {
            crate::impls::RequirementSelectionTemplate::TraitDefault { callable } if *callable == registered && requirement.source_callable() == registered => {
                Some(callable.clone())
            }
            _ => None,
        })
    }

    /// Normalizes a canonical type through exact published conformance
    /// evidence using the same semantic projection normalizer as all other
    /// consumers.
    pub fn normalize_projection_type(&self, ty: TypeId) -> crate::types::ProjectionNormalizationResult {
        let mut store = self.store.fork_query_overlay();
        let mut budget = crate::types::QueryBudget::default();
        let cancel = crate::types::CancellationToken::new();
        let mut context = crate::types::ProjectionNormalizationContext::new(
            crate::types::ProjectionNormalizationMode::Exact {
                conformance_index: &self.conformance_index,
                witness_plans: &self.conformance_witness_plans,
                trait_surfaces: &self.trait_surfaces,
                derived_rules: Some(&self.derived_conformance_rules),
                declarations: &self.declarations,
                hierarchy: self.hierarchy.as_ref(),
            },
            &mut budget,
            &cancel,
        )
        .with_snapshot_inhabitance(&self.data_semantics, &self.enum_semantics);
        crate::types::normalize_type(&mut store, ty, &mut context)
    }

    pub fn with_callable_analyses(mut self, callable_analyses: Arc<crate::checker::CallableAnalysisTable>) -> Self {
        self.internal_incidents = collect_internal_incidents(callable_analyses.values().cloned());
        self.callable_analyses = callable_analyses;
        self
    }

    pub fn with_formal_projection(mut self, formal_projection: Arc<FormalSemanticProjection>) -> Self {
        self.formal_projection = formal_projection;
        self
    }

    /// Attaches read-only compiler presentation sources. These documents
    /// provide source coordinates for canonical declaration provenance but do
    /// not participate in linking or semantic analysis.
    pub fn with_presentation_sources(mut self, sources: Arc<BTreeMap<ModuleId, Arc<str>>>) -> Self {
        self.presentation_sources = sources;
        self
    }

    /// Returns exact compiler-owned presentation text for one virtual source.
    pub fn presentation_source(&self, module: &ModuleId) -> Option<&str> {
        self.presentation_sources.get(module).map(AsRef::as_ref)
    }

    /// Attaches an immutable compiler-owned documentation index.
    pub fn with_documentation(mut self, documentation: Arc<crate::documentation::DocumentationIndex>) -> Self {
        self.documentation = documentation;
        self
    }

    /// Returns the snapshot's immutable documentation index.
    pub fn documentation(&self) -> &Arc<crate::documentation::DocumentationIndex> {
        &self.documentation
    }

    /// Returns the documentation record for a specific canonical semantic owner, if any.
    pub fn documentation_of(&self, owner: &crate::documentation::DocumentationOwnerId) -> Option<&crate::documentation::DocumentationRecord> {
        self.documentation.get(owner)
    }

    /// Attaches one immutable compiler-owned source semantic index.
    pub fn with_source_index(mut self, source_index: Arc<SourceSemanticIndex>) -> Self {
        self.source_index = source_index;
        self
    }

    /// Attaches immutable advisory products built from this snapshot's source
    /// and formal inputs.
    pub fn with_advisory(mut self, advisory: Arc<AdvisoryWorkspace>) -> Self {
        self.advisory = advisory;
        self
    }

    pub fn with_module_products(mut self, module_products: Arc<ModuleQueryProducts>) -> Self {
        self.module_products = module_products;
        self
    }

    pub fn module_queries(&self) -> ModuleQueryFacade<'_> {
        use telos_modules::authority::{ModuleAuthorityMapRef, ReverseImportsRef};

        let resolved_imports = self
            .module_products
            .resolved_imports_authority
            .as_ref()
            .map(ModuleAuthorityMapRef::from)
            .unwrap_or_else(|| ModuleAuthorityMapRef::from(&self.module_products.resolved_imports));
        let reverse_imports = self
            .module_products
            .reverse_imports_authority
            .as_ref()
            .map(ReverseImportsRef::from)
            .unwrap_or_else(|| ReverseImportsRef::from(&self.module_products.reverse_imports));
        let facade = if let Some(external_modules) = &self.module_products.external_modules {
            ModuleQueryFacade::new_with_external_modules_and_overlays(
                &self.module_products.universe,
                external_modules,
                &self.module_products.unlinked,
                &self.module_products.linked,
                resolved_imports,
                &self.module_products.sources,
                &self.module_products.source_modules,
                &self.module_products.display_path_modules,
            )
        } else {
            ModuleQueryFacade::new(
                &self.module_products.universe,
                &self.module_products.unlinked,
                &self.module_products.linked,
                resolved_imports,
                &self.module_products.sources,
                &self.module_products.source_modules,
                &self.module_products.display_path_modules,
            )
        };
        facade.with_topology(&self.module_products.topology).with_reverse_imports(reverse_imports)
    }

    /// Returns true if this snapshot's module query facade is backed by precomputed indexed products.
    pub fn is_module_queries_indexed(&self) -> bool {
        self.module_queries().is_fully_indexed()
    }

    /// Returns the protocol-neutral editor query facade for this snapshot.
    pub fn editor(&self) -> crate::editor::EditorSemanticQuery<'_> {
        crate::editor::EditorSemanticQuery::new(self)
    }

    /// Returns the canonical module associated with a source-provider identity.
    pub fn module_for_source(&self, source: &SourceId) -> Option<&ModuleId> {
        self.module_products.topology.module_for_source(source)
    }

    /// Returns the canonical module associated with an already-produced display path.
    /// This query performs no filesystem work or path canonicalization.
    pub fn module_for_display_path(&self, path: &std::path::Path) -> Option<&ModuleId> {
        self.module_products.display_path_modules.get(path)
    }

    pub fn id(&self) -> SnapshotId {
        self.id
    }

    pub fn status(&self) -> &SnapshotStatus {
        &self.status
    }

    pub fn store(&self) -> &Arc<TypeStore> {
        &self.store
    }

    pub fn sources(&self) -> &Arc<BTreeMap<ModuleId, Arc<ParsedModuleUnit>>> {
        &self.sources
    }

    pub fn surfaces(&self) -> &Arc<crate::parent_map::ParentMap<DeclarationId, DeclarationSurface>> {
        &self.surfaces
    }

    pub fn dispatch(&self) -> &Arc<SurfaceDispatchResolver> {
        &self.dispatch
    }

    pub fn callable_declaration_contracts(&self) -> &Arc<CallableDeclarationContractTable> {
        &self.callable_declaration_contracts
    }

    pub fn with_callable_declaration_contracts(mut self, contracts: Arc<CallableDeclarationContractTable>) -> Self {
        self.callable_declaration_contracts = contracts;
        self
    }

    pub fn callable_signatures(&self) -> &Arc<CallableSignatureTable> {
        &self.callable_signatures
    }

    /// Returns canonical source and generated constructor/initializer paths.
    pub fn constructor_initializations(&self) -> &Arc<ConstructorInitializationTable> {
        &self.constructor_initializations
    }

    pub fn declarations(&self) -> &Arc<DeclarationTypeTable> {
        &self.declarations
    }

    pub fn static_definitions(&self) -> &Arc<StaticDefinitionTable> {
        &self.static_definitions
    }

    pub fn static_definition(&self, declaration: &DeclarationId) -> Option<&Arc<StaticDefinitionProduct>> {
        self.static_definitions.get(declaration)
    }

    pub fn static_values(&self) -> &Arc<StaticValueStore> {
        &self.static_values
    }

    pub fn static_constants(&self) -> &Arc<StaticConstantTable> {
        &self.static_constants
    }

    pub fn static_constant(&self, id: &StaticConstantId) -> Option<&Arc<StaticConstantProduct>> {
        self.static_constants.get(id)
    }

    pub fn static_constant_by_symbol(&self, symbol: &telos_modules::linker::SymbolId) -> Option<&Arc<StaticConstantProduct>> {
        self.static_constants.get_by_symbol(symbol)
    }

    pub fn module_static_binding(&self, symbol: &telos_modules::linker::SymbolId) -> Option<&crate::module_bindings::ModuleBindingFact> {
        self.module_static_bindings.get(&symbol.module)?.get(symbol)
    }

    pub fn hierarchy(&self) -> &Arc<MapTypeHierarchy> {
        &self.hierarchy
    }

    pub fn diagnostics(&self) -> &Arc<BTreeMap<ModuleId, Arc<[SemanticDiagnostic]>>> {
        &self.diagnostics
    }

    pub fn semantic_graph(&self) -> &Arc<SemanticGraph> {
        &self.semantic_graph
    }

    pub fn callable_analyses(&self) -> &Arc<crate::checker::CallableAnalysisTable> {
        &self.callable_analyses
    }

    /// Returns source semantic products published with this snapshot.
    pub fn source_index(&self) -> &Arc<SourceSemanticIndex> {
        &self.source_index
    }

    /// Returns machine-readable formal source projection.
    pub fn formal_projection(&self) -> &Arc<FormalSemanticProjection> {
        &self.formal_projection
    }

    /// Returns compiler-owned advisory products for this snapshot.
    pub fn advisory(&self) -> &Arc<AdvisoryWorkspace> {
        &self.advisory
    }

    /// Returns the read-only advisory query facade for this snapshot.
    pub fn advisory_queries(&self) -> crate::advisory::AdvisoryQuery<'_> {
        crate::advisory::AdvisoryQuery::new(&self.advisory)
    }

    /// Retrieves formal expression product by exact callable/expression key.
    /// The callable qualifies the local body coordinate; equal expression IDs
    /// can occur under different callables.
    ///
    /// Architecture: `docs/spec/arch/semantic/foundations/semantic-identity.md`.
    pub fn formal_expression(
        &self,
        callable: &crate::identity::CallableId,
        expression: crate::identity::ExpressionId,
    ) -> Option<&crate::checker::ExpressionAnalysis> {
        self.callable_analyses.get(callable)?.expressions.get(&expression)
    }

    /// Retrieves formal binding product by exact callable/binding key.
    /// The binding coordinate alone is not globally unique.
    pub fn formal_binding(&self, callable: &crate::identity::CallableId, binding: crate::identity::BindingId) -> Option<&crate::checker::BindingState> {
        self.callable_analyses.get(callable)?.bindings.get(&binding)
    }

    /// Retrieves machine-readable formal fact attachment at a source position.
    pub fn formal_fact_at(&self, module: &ModuleId, offset: usize) -> Option<&FormalFactSite> {
        self.formal_projection.fact_at(module, offset)
    }

    /// Retrieves a machine-readable formal site by canonical fact identity.
    pub fn formal_fact(&self, fact: &FormalFactRef) -> Option<&FormalFactSite> {
        self.formal_projection.get(fact)
    }

    /// Resolves a source-site handle only against its owning snapshot.
    /// A matching snapshot is necessary but the site must also exist.
    pub fn resolve_site_ref(&self, site: &SourceSiteRef) -> Option<&SourceSite> {
        site.resolve_for(self.id).and_then(|site| self.source_site(site))
    }

    /// Returns an immutable source site by canonical snapshot-local identity.
    pub fn source_site(&self, site: &SourceSiteId) -> Option<&SourceSite> {
        self.source_index.source_site(site)
    }

    /// Returns source site selected by indexed byte position.
    pub fn source_site_at(&self, module: &ModuleId, offset: usize) -> Option<&SourceSite> {
        self.source_index.source_site_at(module, offset)
    }

    /// Returns occurrence and exact target selected by indexed byte position.
    pub fn occurrence_at(&self, module: &ModuleId, offset: usize) -> Option<OccurrenceView<'_>> {
        self.source_index.occurrence_at(module, offset)
    }

    /// Returns exact source sites for one canonical target.
    pub fn occurrences_for_target(&self, target: &crate::identity::SemanticTargetId) -> Option<&[SourceSiteId]> {
        self.source_index.occurrences_for_target(target)
    }

    /// Returns formal expression product attached to one source site.
    pub fn formal_expression_at(&self, site: &SourceSiteId) -> Option<&crate::checker::ExpressionAnalysis> {
        self.formal_fact_for_site(site).as_ref().and_then(|fact| match fact {
            FormalFactRef::Expression { callable, expression } => self.formal_expression(callable, *expression),
            _ => None,
        })
    }

    /// Returns formal binding product attached to one source site.
    pub fn formal_binding_at(&self, site: &SourceSiteId) -> Option<&crate::checker::BindingState> {
        self.formal_fact_for_site(site).as_ref().and_then(|fact| match fact {
            FormalFactRef::Binding { callable, binding } => self.formal_binding(callable, *binding),
            _ => None,
        })
    }

    /// Returns advisory expression/binding fact attached to one source site.
    pub fn advisory_fact(&self, site: &SourceSiteId) -> Option<&crate::advisory::AdvisoryFact> {
        self.advisory.expression(site).or_else(|| self.advisory.binding(site))
    }

    /// Returns advisory parameter fact for one canonical callable slot.
    pub fn advisory_binding(&self, slot: &crate::advisory::AdvisoryParameterSlot) -> Option<&crate::advisory::AdvisoryFact> {
        self.advisory.parameter(slot)
    }

    /// Returns advisory callable summary for one canonical callable.
    pub fn advisory_callable(&self, callable: &crate::identity::CallableId) -> Option<&crate::advisory::AdvisoryCallableSummary> {
        self.advisory.callable(callable)
    }

    /// Composes indexed source, formal, and advisory products without
    /// triggering analysis or scanning callable bodies.
    pub fn semantic_site_at(&self, module: &ModuleId, offset: usize) -> SemanticSiteView<'_> {
        let source_site = self.source_index.occurrence_at(module, offset).map(|view| view.occurrence.site.clone());
        let formal = self.formal_projection.fact_at(module, offset);
        let advisory = source_site
            .as_ref()
            .and_then(|site| self.advisory.expression(site).or_else(|| self.advisory.binding(site)));
        let target = source_site.as_ref().and_then(|site| self.advisory.target(site));
        SemanticSiteView {
            source_site,
            formal,
            advisory,
            target,
        }
    }

    pub(crate) fn formal_fact_for_site(&self, site: &SourceSiteId) -> Option<FormalFactRef> {
        let module = self.source_index.module_for_site(site)?;
        module.formal_fact_for_site(site)
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .values()
            .any(|diags| diags.iter().any(|d| d.severity == DiagnosticSeverity::Error))
    }

    pub fn all_diagnostics(&self) -> impl Iterator<Item = &SemanticDiagnostic> {
        self.diagnostics.values().flat_map(|diags| diags.iter())
    }

    /// Iterates the error-severity diagnostics of every module, in module order.
    pub fn error_diagnostics(&self) -> impl Iterator<Item = &SemanticDiagnostic> {
        self.all_diagnostics().filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
    }

    pub fn diagnostics_for(&self, module: &ModuleId) -> Option<&[SemanticDiagnostic]> {
        self.diagnostics.get(module).map(|d| d.as_ref())
    }
}
