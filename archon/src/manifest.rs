//! `Archon.toml`: the package-manager manifest.
//!
//! The schema lives in [`telos_modules::manifest`] so the compiler-side
//! project loader (LSP, `telos` CLI) and Archon read one manifest model.
//! Archon still owns everything that turns a manifest into resolved
//! authority: target selection, dependency graph resolution, and builds.

pub use telos_modules::manifest::{
    ArchonDocument, DependencyEntry, DependencyKind, DependencySpec, DevelopmentKind, DevelopmentWorld, MANIFEST_FILE_NAME, Manifest, ManifestAuthority,
    ManifestError, ManifestResolutionDescriptor, ManifestResolutionDigest, ModuleIdentity, NormalizedRequirement, NormalizedRequirementSource, PackageDecl,
    PackageMetadata, PackageName, SOURCE_DIRECTORY, Target, TargetKind, WorkspaceManifest, WorkspaceMemberPattern, World, manifest_authority_for,
};
