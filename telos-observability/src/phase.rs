use serde::{Deserialize, Serialize};

/// Runtime collection level for one isolated profiling run.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservabilityLevel {
    Off,
    Summary,
    Detailed,
    Trace,
}

impl ObservabilityLevel {
    pub fn collects_summary(self) -> bool {
        self >= Self::Summary
    }

    pub fn collects_details(self) -> bool {
        self >= Self::Detailed
    }
}

/// Stable top-level and canonical-work phases.
///
/// Serialized spellings are part of the report schema. Additions are compatible;
/// renames require an explicit schema decision.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum PerfPhase {
    #[serde(rename = "compilation")]
    Compilation,
    #[serde(rename = "archon.command")]
    ArchonCommand,
    #[serde(rename = "archon.project_discovery")]
    ArchonProjectDiscovery,
    #[serde(rename = "archon.dependency_resolution")]
    ArchonDependencyResolution,
    #[serde(rename = "archon.toolchain_load.total")]
    ArchonToolchainLoad,
    #[serde(rename = "archon.toolchain_load.definition")]
    ArchonToolchainDefinition,
    #[serde(rename = "archon.toolchain_load.universe_digest")]
    ArchonUniverseDigest,
    #[serde(rename = "archon.toolchain_load.universe")]
    ArchonUniverseLoad,
    #[serde(rename = "archon.workspace.realization")]
    ArchonWorkspaceRealization,
    #[serde(rename = "archon.workspace.dependency_build")]
    ArchonDependencyBuild,
    #[serde(rename = "archon.root_action")]
    ArchonRootAction,
    #[serde(rename = "package.graph_realization")]
    PackageGraphRealization,
    #[serde(rename = "package.check")]
    PackageCheck,
    #[serde(rename = "package.dependency_admission")]
    PackageDependencyAdmission,
    #[serde(rename = "package.capture.total")]
    PackageCapture,
    #[serde(rename = "package.identity")]
    PackageIdentity,
    #[serde(rename = "package.query_freeze")]
    PackageQueryFreeze,
    #[serde(rename = "package.dependency_fingerprints")]
    PackageDependencyFingerprints,
    #[serde(rename = "package.documentation")]
    PackageDocumentation,
    #[serde(rename = "package.incremental_graph")]
    PackageIncrementalGraph,
    #[serde(rename = "package.type_root_registration")]
    PackageTypeRootRegistration,
    #[serde(rename = "metadata.callable_index_build")]
    MetadataCallableIndexBuild,
    #[serde(rename = "package.compiler_projection")]
    PackageCompilerProjection,
    #[serde(rename = "package.vm_create")]
    PackageVmCreate,
    #[serde(rename = "package.prefix_install")]
    PackagePrefixInstall,
    #[serde(rename = "package.executable_capture")]
    PackageExecutableCapture,
    #[serde(rename = "package.executable_validate")]
    PackageExecutableValidate,
    #[serde(rename = "package.executable_attach")]
    PackageExecutableAttach,
    #[serde(rename = "package.publication_admission")]
    PackagePublicationAdmission,
    #[serde(rename = "package.executable_finalize")]
    PackageExecutableFinalize,
    #[serde(rename = "incremental_graph.node_capture")]
    IncrementalGraphNodeCapture,
    #[serde(rename = "incremental_graph.canonicalization")]
    IncrementalGraphCanonicalization,
    #[serde(rename = "universe_artifact.file_read")]
    UniverseArtifactFileRead,
    #[serde(rename = "universe_artifact.container_validation")]
    UniverseArtifactContainerValidation,
    #[serde(rename = "universe_artifact.section_validation")]
    UniverseArtifactSectionValidation,
    #[serde(rename = "universe_artifact.section_staging")]
    UniverseArtifactSectionStaging,
    #[serde(rename = "universe_artifact.module_world.decode")]
    UniverseArtifactModuleDecode,
    #[serde(rename = "universe_artifact.module_world.materialize")]
    UniverseArtifactModuleMaterialize,
    #[serde(rename = "universe_artifact.semantic_world.decode")]
    UniverseArtifactSemanticDecode,
    #[serde(rename = "universe_artifact.semantic_world.execution_authority")]
    UniverseArtifactExecutionAuthority,
    #[serde(rename = "universe_artifact.attributes.decode")]
    UniverseArtifactAttributesDecode,
    #[serde(rename = "universe_artifact.query_image.decode")]
    UniverseArtifactQueryDecode,
    #[serde(rename = "universe_artifact.query_image.validate")]
    UniverseArtifactQueryValidate,
    #[serde(rename = "universe_artifact.query_image.product_references")]
    UniverseArtifactQueryReferences,
    #[serde(rename = "universe_artifact.query_image.structural_fingerprints")]
    UniverseArtifactQueryFingerprints,
    #[serde(rename = "universe_artifact.semantic_world.validate_and_import")]
    UniverseArtifactSemanticImport,
    #[serde(rename = "artifact.admission.set")]
    ArtifactAdmissionSet,
    #[serde(rename = "artifact.admission.decode")]
    ArtifactAdmissionDecode,
    #[serde(rename = "artifact.admission.semantic_generation")]
    ArtifactAdmissionSemanticGeneration,
    #[serde(rename = "artifact.semantic_import.wire_validation")]
    ArtifactSemanticImportWireValidation,
    #[serde(rename = "artifact.semantic_import.execution_authority")]
    ArtifactSemanticImportExecutionAuthority,
    #[serde(rename = "artifact.semantic_import.type_graph")]
    ArtifactSemanticImportTypeGraph,
    #[serde(rename = "artifact.semantic_import.structural_contracts")]
    ArtifactSemanticImportStructuralContracts,
    #[serde(rename = "artifact.semantic_import.static_values")]
    ArtifactSemanticImportStaticValues,
    #[serde(rename = "artifact.semantic_import.callable_signatures")]
    ArtifactSemanticImportCallableSignatures,
    #[serde(rename = "artifact.semantic_import.trait_surfaces")]
    ArtifactSemanticImportTraitSurfaces,
    #[serde(rename = "artifact.semantic_import.dispatch_and_fields")]
    ArtifactSemanticImportDispatchAndFields,
    #[serde(rename = "artifact.semantic_import.conditional_inherent")]
    ArtifactSemanticImportConditionalInherent,
    #[serde(rename = "artifact.semantic_import.conformance_heads")]
    ArtifactSemanticImportConformanceHeads,
    #[serde(rename = "artifact.semantic_import.witness_plans")]
    ArtifactSemanticImportWitnessPlans,
    #[serde(rename = "artifact.semantic_import.callable_analyses")]
    ArtifactSemanticImportCallableAnalyses,
    #[serde(rename = "artifact.semantic_import.derived_conformance")]
    ArtifactSemanticImportDerivedConformance,
    #[serde(rename = "artifact.semantic_import.constructors")]
    ArtifactSemanticImportConstructors,
    #[serde(rename = "artifact.semantic_import.associated_and_static")]
    ArtifactSemanticImportAssociatedAndStatic,
    #[serde(rename = "artifact.semantic_import.formal_projection")]
    ArtifactSemanticImportFormalProjection,
    #[serde(rename = "artifact.semantic_import.snapshot")]
    ArtifactSemanticImportSnapshot,
    #[serde(rename = "artifact.semantic_import.owner_indexes")]
    ArtifactSemanticImportOwnerIndexes,
    #[serde(rename = "artifact.semantic_import.completion")]
    ArtifactSemanticImportCompletion,
    #[serde(rename = "universe_artifact.metadata.decode")]
    UniverseArtifactMetadataDecode,
    #[serde(rename = "universe_artifact.query_image.reconstruct")]
    UniverseArtifactQueryReconstruct,
    #[serde(rename = "universe_artifact.metadata.materialize")]
    UniverseArtifactMetadataMaterialize,
    #[serde(rename = "universe_artifact.formal_image")]
    UniverseArtifactFormalImage,
    #[serde(rename = "universe_artifact.executable.decode")]
    UniverseArtifactExecutableDecode,
    #[serde(rename = "universe_artifact.executable.validate")]
    UniverseArtifactExecutableValidate,
    #[serde(rename = "semantic.signature.baseline.traversal")]
    SignatureBaselineTraversal,
    #[serde(rename = "semantic.signature.bootstrap.request")]
    SignatureBootstrapRequest,
    #[serde(rename = "semantic.signature.contract.request")]
    SignatureContractRequest,
    #[serde(rename = "semantic.signature.field.request")]
    SignatureFieldRequest,
    #[serde(rename = "semantic.signature.preparation")]
    SignaturePreparation,
    #[serde(rename = "semantic.signature.source_lookup")]
    SignatureSourceLookup,
    #[serde(rename = "semantic.signature.input_fingerprint")]
    SignatureInputFingerprint,
    #[serde(rename = "semantic.signature.initializer_discovery")]
    SignatureInitializerDiscovery,
    #[serde(rename = "semantic.signature.reuse_validation")]
    SignatureReuseValidation,
    #[serde(rename = "semantic.signature.formation")]
    SignatureFormation,
    #[serde(rename = "semantic.signature.context_setup")]
    SignatureContextSetup,
    #[serde(rename = "checker.context.native_dispatch")]
    CheckerNativeDispatch,
    #[serde(rename = "checker.context.native_dispatch_reuse")]
    CheckerNativeDispatchReuse,
    #[serde(rename = "checker.context.native_availability")]
    CheckerNativeAvailability,
    #[serde(rename = "checker.context.initialize")]
    CheckerContextInitialize,
    #[serde(rename = "artifact.executable_validation.wire")]
    ExecutableWireValidation,
    #[serde(rename = "artifact.executable_validation.context")]
    ExecutableContext,
    #[serde(rename = "artifact.executable_validation.coverage")]
    ExecutableCoverage,
    #[serde(rename = "artifact.executable_validation.classes")]
    ExecutableClasses,
    #[serde(rename = "artifact.executable_validation.prototypes")]
    ExecutablePrototypes,
    #[serde(rename = "artifact.executable_validation.provenance")]
    ExecutableProvenance,
    #[serde(rename = "artifact.executable_validation.semantic_roots")]
    ExecutableSemanticRoots,
    #[serde(rename = "artifact.executable_validation.sites")]
    ExecutableSites,
    #[serde(rename = "artifact.executable_validation.routes")]
    ExecutableRoutes,
    #[serde(rename = "artifact.executable_validation.wrappers")]
    ExecutableWrappers,
    #[serde(rename = "semantic.runtime_intrinsic.registry_initialize")]
    RuntimeIntrinsicRegistryInitialize,
    #[serde(rename = "semantic.canonical_universe_baseline.build")]
    CanonicalUniverseBaselineBuild,
    #[serde(rename = "artifact.executable_validation.wrappers.candidates")]
    ExecutableWrapperCandidates,
    #[serde(rename = "artifact.executable_validation.wrappers.activation_match")]
    ExecutableWrapperActivationMatch,
    #[serde(rename = "artifact.executable_validation.wrappers.normalize")]
    ExecutableWrapperNormalize,
    #[serde(rename = "artifact.executable_validation.provenance.setup")]
    ExecutableProvenanceSetup,
    #[serde(rename = "artifact.executable_validation.provenance.dataflow")]
    ExecutableProvenanceDataflow,
    #[serde(rename = "artifact.executable_validation.provenance.forwarded_authority")]
    ExecutableProvenanceForwardedAuthority,
    #[serde(rename = "artifact.executable_validation.provenance.installation_check")]
    ExecutableProvenanceInstallationCheck,
    #[serde(rename = "artifact.executable_validation.static_getters")]
    ExecutableStaticGetters,
    #[serde(rename = "semantic.signature.publication")]
    SignaturePublication,
    #[serde(rename = "universe_artifact.relocation")]
    UniverseArtifactRelocation,
    #[serde(rename = "universe_artifact.publication")]
    UniverseArtifactPublication,
    #[serde(rename = "source_discovery")]
    SourceDiscovery,
    #[serde(rename = "source_load")]
    SourceLoad,
    #[serde(rename = "parse")]
    Parse,
    #[serde(rename = "interface_build")]
    InterfaceBuild,
    #[serde(rename = "import_resolution")]
    ImportResolution,
    #[serde(rename = "link")]
    Link,
    #[serde(rename = "canonical_image.cache_lookup")]
    CanonicalImageCacheLookup,
    #[serde(rename = "canonical_image.build")]
    CanonicalImageBuild,
    #[serde(rename = "canonical_image.bootstrap_semantic_update")]
    CanonicalImageBootstrap,
    #[serde(rename = "canonical_image.transaction_commit")]
    CanonicalImageTransactionCommit,
    #[serde(rename = "canonical_image.snapshot_validate")]
    CanonicalImageValidate,
    #[serde(rename = "canonical_image.query_freeze")]
    CanonicalImageQueryFreeze,
    #[serde(rename = "canonical_image.core_consumer")]
    CanonicalImageCoreConsumer,
    #[serde(rename = "canonical_universe.total")]
    CanonicalUniverse,
    #[serde(rename = "canonical_universe.build")]
    CanonicalUniverseBuild,
    #[serde(rename = "canonical_universe.source_index")]
    CanonicalSourceIndex,
    #[serde(rename = "canonical_universe.native_verification")]
    CanonicalNativeVerification,
    #[serde(rename = "canonical_universe.interface_loading")]
    CanonicalInterfaceLoading,
    #[serde(rename = "canonical_universe.import_resolution")]
    CanonicalImportResolution,
    #[serde(rename = "canonical_universe.linking")]
    CanonicalLinking,
    #[serde(rename = "canonical_universe.semantic.total")]
    CanonicalSemanticAnalysis,
    #[serde(rename = "canonical_universe.match_validation")]
    CanonicalMatchValidation,
    #[serde(rename = "canonical_universe.compiler_projection.total")]
    CanonicalCompilerProjection,
    #[serde(rename = "canonical_universe.bootstrap_planning")]
    CanonicalBootstrapPlanning,
    #[serde(rename = "canonical_universe.product_validation")]
    CanonicalProductValidation,
    #[serde(rename = "semantic.canonical_baseline.total")]
    CanonicalSemanticBaseline,
    #[serde(rename = "semantic.canonical_baseline.linked_world")]
    CanonicalBaselineLinkedWorld,
    #[serde(rename = "semantic.canonical_baseline.native_surfaces")]
    CanonicalBaselineNativeSurfaces,
    #[serde(rename = "semantic.canonical_baseline.predeclaration")]
    CanonicalBaselinePredeclaration,
    #[serde(rename = "semantic.canonical_baseline.trait_census")]
    CanonicalBaselineTraitCensus,
    #[serde(rename = "semantic.canonical_baseline.hierarchy")]
    CanonicalBaselineHierarchy,
    #[serde(rename = "semantic.canonical_baseline.class_surfaces")]
    CanonicalBaselineClassSurfaces,
    #[serde(rename = "semantic.canonical_baseline.callable_signatures")]
    CanonicalBaselineCallableSignatures,
    #[serde(rename = "semantic.canonical_baseline.data")]
    CanonicalBaselineData,
    #[serde(rename = "semantic.canonical_baseline.enums")]
    CanonicalBaselineEnums,
    #[serde(rename = "semantic.canonical_baseline.inherent_impls")]
    CanonicalBaselineInherentImpls,
    #[serde(rename = "semantic.canonical_baseline.effective_surfaces")]
    CanonicalBaselineEffectiveSurfaces,
    #[serde(rename = "semantic.canonical_baseline.enum_behavior")]
    CanonicalBaselineEnumBehavior,
    #[serde(rename = "semantic.canonical_baseline.enum_requirements")]
    CanonicalBaselineEnumRequirements,
    #[serde(rename = "semantic.canonical_baseline.associated_surfaces")]
    CanonicalBaselineAssociatedSurfaces,
    #[serde(rename = "semantic.canonical_baseline.type_members")]
    CanonicalBaselineTypeMembers,
    #[serde(rename = "semantic.session_init")]
    SemanticSessionInit,
    #[serde(rename = "semantic.update.total")]
    SemanticUpdate,
    #[serde(rename = "semantic.update.inputs")]
    SemanticUpdateInputs,
    #[serde(rename = "semantic.update.invalidation")]
    SemanticUpdateInvalidation,
    #[serde(rename = "semantic.update.structural_shards")]
    SemanticUpdateStructuralShards,
    #[serde(rename = "semantic.update.dependency_graphs")]
    SemanticUpdateDependencyGraphs,
    #[serde(rename = "semantic.update.generic_headers")]
    SemanticUpdateGenericHeaders,
    #[serde(rename = "semantic.update.declarations")]
    SemanticUpdateDeclarations,
    #[serde(rename = "semantic.update.aliases")]
    SemanticUpdateAliases,
    #[serde(rename = "semantic.update.hierarchy")]
    SemanticUpdateHierarchy,
    #[serde(rename = "semantic.update.callable_signatures")]
    SemanticUpdateCallableSignatures,
    #[serde(rename = "semantic.update.field_signatures")]
    SemanticUpdateFieldSignatures,
    #[serde(rename = "semantic.update.declaration_surfaces")]
    SemanticUpdateDeclarationSurfaces,
    #[serde(rename = "semantic.update.data")]
    SemanticUpdateData,
    #[serde(rename = "semantic.update.enums")]
    SemanticUpdateEnums,
    #[serde(rename = "semantic.update.conformances")]
    SemanticUpdateConformances,
    #[serde(rename = "semantic.update.associated")]
    SemanticUpdateAssociated,
    #[serde(rename = "semantic.update.type_members")]
    SemanticUpdateTypeMembers,
    #[serde(rename = "semantic.update.callable_bodies.initial")]
    SemanticUpdateCallableBodiesInitial,
    #[serde(rename = "semantic.update.callable_bodies.initial.setup")]
    SemanticUpdateCallableBodiesInitialSetup,
    #[serde(rename = "semantic.update.callable_bodies.initial.first_pass")]
    SemanticUpdateCallableBodiesInitialFirstPass,
    #[serde(rename = "semantic.update.callable_bodies.initial.convergence")]
    SemanticUpdateCallableBodiesInitialConvergence,
    #[serde(rename = "semantic.update.callable_bodies.initial.main")]
    SemanticUpdateCallableBodiesInitialMain,
    #[serde(rename = "semantic.callable_signature_snapshot")]
    SemanticCallableSignatureSnapshot,
    #[serde(rename = "semantic.callable_signature_snapshot.drop")]
    SemanticCallableSignatureSnapshotDrop,
    #[serde(rename = "semantic.body_session.revalidation")]
    SemanticBodySessionRevalidation,
    #[serde(rename = "semantic.body_session.witness_revalidation")]
    SemanticBodySessionWitnessRevalidation,
    #[serde(rename = "semantic.body_session.validation_publication")]
    SemanticBodySessionValidationPublication,
    #[serde(rename = "semantic.body_session.effective_signature_publication")]
    SemanticBodySessionEffectiveSignaturePublication,
    #[serde(rename = "semantic.body_session.field_lifecycle")]
    SemanticBodySessionFieldLifecycle,
    #[serde(rename = "semantic.body_session.conformance_settlement")]
    SemanticBodySessionConformanceSettlement,
    #[serde(rename = "semantic.body_session.generic_barrier")]
    SemanticBodySessionGenericBarrier,
    #[serde(rename = "semantic.body_session.witness_plans")]
    SemanticBodySessionWitnessPlans,

    #[serde(rename = "callable_body.request")]
    CallableBodyRequest,
    #[serde(rename = "callable_body.checker")]
    CallableBodyChecker,
    #[serde(rename = "callable_body.post_checker")]
    CallableBodyPostChecker,
    #[serde(rename = "callable_body.contract_currentness")]
    CallableBodyContractCurrentness,
    #[serde(rename = "callable_body.dependency_replay.query")]
    CallableBodyQueryDependencyReplay,
    #[serde(rename = "callable_body.dependency_replay.session")]
    CallableBodySessionDependencyReplay,
    #[serde(rename = "callable_body.wake_roots")]
    CallableBodyWakeRoots,
    #[serde(rename = "callable_body.preparation")]
    CallableBodyPreparation,
    #[serde(rename = "callable_body.reuse_validation")]
    CallableBodyReuseValidation,
    #[serde(rename = "callable_body.relocation")]
    CallableBodyRelocation,
    #[serde(rename = "callable_body.recompute_lifecycle")]
    CallableBodyRecomputeLifecycle,
    #[serde(rename = "callable_body.fingerprint")]
    CallableBodyFingerprint,
    #[serde(rename = "callable_body.declaration_contract")]
    CallableBodyDeclarationContract,
    #[serde(rename = "semantic.update.callable_bodies.downstream")]
    SemanticUpdateCallableBodiesDownstream,
    #[serde(rename = "semantic.update.callable_bodies.cycle")]
    SemanticUpdateCallableBodiesCycle,
    #[serde(rename = "semantic.update.callable_bodies.conformance")]
    SemanticUpdateCallableBodiesConformance,
    #[serde(rename = "semantic.update.callable_bodies.final_revalidation")]
    SemanticUpdateCallableBodiesFinalRevalidation,
    #[serde(rename = "semantic.update.module_bodies")]
    SemanticUpdateModuleBodies,
    #[serde(rename = "semantic.update.module_bindings")]
    SemanticUpdateModuleBindings,
    #[serde(rename = "semantic.update.module_initializers")]
    SemanticUpdateModuleInitializers,
    #[serde(rename = "semantic.update.module_publication_prep")]
    SemanticUpdateModulePublicationPrep,
    #[serde(rename = "semantic.update.static_definitions")]
    SemanticUpdateStaticDefinitions,
    #[serde(rename = "semantic.update.static_constants")]
    SemanticUpdateStaticConstants,
    #[serde(rename = "semantic.update.source_index")]
    SemanticUpdateSourceIndex,
    #[serde(rename = "semantic.update.formal_projection")]
    SemanticUpdateFormalProjection,
    #[serde(rename = "semantic.update.advisory")]
    SemanticUpdateAdvisory,
    #[serde(rename = "semantic.update.diagnostics")]
    SemanticUpdateDiagnostics,
    #[serde(rename = "semantic.update.snapshot_publication")]
    SemanticSnapshotPublication,
    #[serde(rename = "semantic.update.effects")]
    SemanticUpdateEffects,
    #[serde(rename = "semantic.db.scheduler_snapshot")]
    SemanticDbSchedulerSnapshot,
    #[serde(rename = "semantic.type_store.baseline_fork")]
    TypeStoreBaselineFork,
    #[serde(rename = "compiler_projection.total")]
    CompilerProjection,
    #[serde(rename = "compiler_projection.runtime_root_discovery")]
    CompilerProjectionRuntimeRootDiscovery,
    #[serde(rename = "compiler_projection.metadata_export")]
    CompilerProjectionMetadataExport,
    #[serde(rename = "compiler_projection.runtime_type_recipes")]
    CompilerProjectionRuntimeTypeRecipes,
    #[serde(rename = "compiler_projection.generic_evidence")]
    CompilerProjectionGenericEvidence,
    #[serde(rename = "compiler_projection.conditional_calls")]
    CompilerProjectionConditionalCalls,
    #[serde(rename = "compiler_projection.trait_environments")]
    CompilerProjectionTraitEnvironments,
    #[serde(rename = "compiler_projection.module_lowering")]
    CompilerProjectionModuleLowering,
    #[serde(rename = "compiler_projection.materialization_plans")]
    CompilerProjectionMaterializationPlans,
    #[serde(rename = "metadata_export.total")]
    MetadataExport,
    #[serde(rename = "metadata_export.project_identity_validation")]
    MetadataExportProjectIdentityValidation,
    #[serde(rename = "metadata_export.declarations")]
    MetadataExportDeclarations,
    #[serde(rename = "metadata_export.aliases")]
    MetadataExportAliases,
    #[serde(rename = "metadata_export.callables")]
    MetadataExportCallables,
    #[serde(rename = "metadata_export.fields")]
    MetadataExportFields,
    #[serde(rename = "metadata_export.runtime_roots")]
    MetadataExportRuntimeRoots,
    #[serde(rename = "metadata_export.static_domains")]
    MetadataExportStaticDomains,
    #[serde(rename = "metadata_export.fingerprints")]
    MetadataExportFingerprints,
    #[serde(rename = "semantic_lowering.total")]
    SemanticLowering,
    #[serde(rename = "vm.bootstrap")]
    VmBootstrap,
    #[serde(rename = "vm.kernel")]
    VmKernel,
    #[serde(rename = "vm.native")]
    VmNative,
    #[serde(rename = "universe.vm_compilation")]
    UniverseVmCompilation,
    #[serde(rename = "universe.initializer_execution")]
    UniverseInitializerExecution,
    #[serde(rename = "user_execution")]
    UserExecution,
    #[serde(rename = "other")]
    Other,
}

/// Result of one measured phase.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerfOutcome {
    Success,
    SemanticError,
    ParseError,
    LinkError,
    BootstrapError,
    Cancelled,
    BudgetExceeded,
    Blocked,
    PanicBoundary,
    OtherFailure,
}

/// Workload scope for attribution without depending on compiler-owned IDs.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerfScope {
    Universe,
    CurrentProject,
    DependencyProject,
    SyntheticStandalone,
    Workspace,
}

/// Lightweight attribution keys supplied by the owning compiler layer.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct PerfAttribution {
    pub scope: PerfScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
}

impl PerfAttribution {
    pub fn workspace() -> Self {
        Self {
            scope: PerfScope::Workspace,
            module: None,
            entity: None,
        }
    }

    pub fn module(scope: PerfScope, module: impl Into<String>) -> Self {
        Self {
            scope,
            module: Some(module.into()),
            entity: None,
        }
    }

    pub fn entity(scope: PerfScope, module: Option<String>, entity: impl Into<String>) -> Self {
        Self {
            scope,
            module,
            entity: Some(entity.into()),
        }
    }
}
