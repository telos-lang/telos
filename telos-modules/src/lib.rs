//! `telos-modules` — logical module system, project manifests, source identity, and path visibility for Telos.
#![allow(clippy::result_large_err)]

pub mod artifact;
pub mod authority;
pub mod builtin;
pub mod builtin_interface;
pub mod canonical_products;
pub mod external_authority;
pub use external_authority::{ExternalModuleAuthority, ExternalModuleAuthoritySet, ExternalModuleOrigin};
pub mod compiler_artifact;
pub mod declaration;
pub mod diagnostic;
pub mod dunder;
pub mod error;
pub mod fingerprint;
pub mod graph;
pub mod identity;
pub mod interface;
pub mod layout;
pub mod linker;
pub mod manifest;
pub mod manifest_edit;
pub mod metadata;
pub mod package_info;
pub mod project;
pub mod query;
pub mod resolver;
pub mod session;
pub mod source;
pub mod stabilization;
pub mod testing;
pub mod testing_header;
pub mod topology;

// Re-export common types
pub use artifact::{PackageArtifactProvider, ResolvedPackageArtifact, ResolvedPackageId as PublishedPackageId};
pub use builtin::{
    ToolchainPublicationModeError, UNIVERSE_NODES, UniverseNodeSpec, UniverseSourceMode, UniverseSourceProvider, universe_source_mode,
    validate_toolchain_publication_source_mode,
};
pub use canonical_products::{CanonicalExternalModuleWorld, CanonicalModuleProducts};
pub use compiler_artifact::{
    load_module_world, load_module_world_v4_with_allocation_budget, load_module_world_v6, load_module_world_v6_with_prefix_authority,
    load_module_world_v6_with_project_catalog_and_allocation_budget, load_module_world_with_allocation_budget, load_module_world_with_prefix_authority,
    load_module_world_with_project_catalog_and_allocation_budget, project_executable_module_world, project_executable_module_world_v4, project_module_world,
    project_package_module_world_v5, project_package_module_world_v7, stage_artifact_project_authorities,
};
pub use declaration::{DeclarationBlueprint, DeclarationId, DeclarationKind, DeclarationRealizationError, DeclarationShell, DeclarationShellTable, ShellState};
pub use diagnostic::{ModuleDiagnostic, ModuleDiagnosticCode, ModuleDiagnosticKind};
pub use dunder::{DunderCategory, DunderPolicy, DunderPolicyError, DunderRole};
pub use error::{InterfaceError, ModuleGraphError, ModuleLoadError, ModuleResolutionError, ProjectError, SourceError};
pub use fingerprint::{
    InterfaceFingerprint, LinkedInterfaceFingerprint, hash_linked_interface, hash_unlinked_interface, interface_fingerprint, linked_interface_fingerprint,
    linked_interface_input_fingerprint, unlinked_interface_input_fingerprint,
};
pub use graph::{
    DependencyPhase, ModuleGraphs, ReferenceEdge, ReferenceGraph, ReferenceKind, RuntimeDependencyEdge, RuntimeDependencyGraph, RuntimeDependencyReason,
    RuntimeRequirementProducer, RuntimeRequirementProduct, RuntimeRequirementProvenance, RuntimeRequirementTarget, RuntimeRequirementTiming, SemanticEdge,
    SemanticEdgeKind, SemanticGraph, SemanticNodeId, strongly_connected_components,
};
pub use identity::{
    ImportBindingLocalId, ImportRootTarget, ImportSiteId, ImportSiteLocalId, ModuleComponent, ModuleId, ModulePath, ProjectIdNamespace, ProjectIdentity,
    ProjectRevisionFingerprint, ProjectSourceIdentity, ResolvedProjectId, SourceId, SourceImportBindingId, SourceLocation, StableModuleKey, StableProjectKey,
    SyntheticProjectId, SyntheticProjectIdAllocator, universe_module_from_uri, universe_module_uri,
};
pub use interface::{
    DeclarationSurface, ImportSurface, InterfaceBuilder, LinkedModuleInterface, LinkedModuleRoute, LinkedModuleRouteTarget, ModuleBindingAccess,
    ModuleBindingSemantics, ModuleSourceContribution, ModuleSourceContributionCollection, ModuleSourceContributionCollision, ModuleSourceContributionKind,
    PackagePathSurface, UnlinkedModuleInterface, UnlinkedModuleRoute, UnlinkedModuleRouteTarget, UnlinkedRoutePatternExport, module_source_contributions,
};
pub use layout::{
    MAIN_SOURCE_FILE, PACKAGE_ROOT_FILE, PROJECT_STATE_DIRECTORY, PhysicalSourceComponent, PhysicalSourceComponentKind, SOURCE_EXTENSION, SOURCE_SUFFIX,
    SourceFileRole, SourceLayoutError, SourcePathMapping, is_package_root_file, map_relative_source_path, module_component_for_source_file,
};
pub use linker::{
    AvailabilityAuthority, AvailabilityContract, AvailabilityProof, ExecutableLinkedProgram, GlobalBindingId, ImportBindingId, ImportPhaseSummary, LinkError,
    LinkedModule, LinkedProgram, LinkedReadSpec, ModuleBindingLayout, ModuleImportPhaseProduct, ModuleLinker, PhaseEvidenceCoverage,
    RuntimeAvailabilityWitness, RuntimeDependencyObligationKey, RuntimeDependencyRequirement, SemanticLinkedModule, SemanticLinkedProgram, SymbolId,
    SymbolicImportBinding, SymbolicImportTable, SymbolicImportTarget, dependency_phase, module_path, resolution_key,
};
pub use manifest::{
    ArchonDocument, DependencyEntry, DependencyKind, DependencyProvider, DependencySpec, DevelopmentKind, DevelopmentWorld, MANIFEST_FILE_NAME, Manifest,
    ManifestAuthority, ManifestError, ManifestResolutionDescriptor, ManifestResolutionDigest, NormalizedRequirement, NormalizedRequirementSource,
    NullDependencyProvider, PackageName, ValidatedProjectManifest, WorkspaceManifest, WorkspaceMemberPattern, World, manifest_authority_for,
};
pub use manifest_edit::{ManifestDocument, MutationOutcome, WorkspaceManifestDocument};
pub use metadata::{MetadataTarget, ModuleMetadata, ModuleMetadataAttribute};
pub use package_info::{
    PackageArtifactIdentity, PackageAuthorDescriptor, PackageInfoDescriptor, PackageOrigin, PackageRequirementDescriptor, ResolvedProjectDependencyDescriptor,
};
pub use project::{
    PackageAuthorityRegistrationError, ProjectUniverse, ResolvedProject, ResolvedProjectRealization, ResolvedProjectSpec, StableProjectIdError,
    TestingFrameworkPackage, TrustedPackageResolver, ValidatedPackageAuthorityReceipt, canonical_testing_framework_source_root, discover_owning_project,
    discover_standalone_package_root, locate_project, package_project_id, stable_project_id,
};
pub use query::{ModuleQueryFacade, query_fallback_scan_count, reset_query_fallback_scan_count};
pub use resolver::{
    AbsentCandidateFact, ImportPathIdentity, ImportResolutionProduct, ImportResolutionTrace, ModuleResolver, ResolutionFingerprint,
    ResolutionTopologyDependencies, ResolvedImportPrefix,
};
pub use session::{
    SourceRevision, WorkspaceModuleSession, WorkspaceModuleSessionError, WorkspaceModuleStats, WorkspaceModuleUpdate, WorkspaceSourceBatchMutation,
    WorkspaceSourceMutation, WorkspaceSourceState,
};
pub use source::{
    DirEntryKind, DirectorySnapshot, EntryOwnership, FilesystemSourceProvider, ModuleKind, ParsedModuleUnit, SourceProvider, SourceUnit,
    classify_entry_ownership,
};
pub use stabilization::{ResolvedDocumentIdentity, ResolverGeneration};
pub use testing::{
    EffectiveTestsWorld, PackageTestTarget, PackageTestTopology, PackageUnitTestTarget, TestTargetProvenance, TestWorldProvenance, UnitTestTargetKind,
};
pub use topology::{ModuleTopology, TopologyDelta, TopologyFingerprint, TopologyNode};
