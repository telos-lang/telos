//! `Archon.toml`: the package-manager manifest.
//!
//! The schema lives in [`phalcom_modules::manifest`] so the compiler-side
//! project loader (LSP, `phalcom` CLI) and Archon read one manifest model.
//! Archon still owns everything that turns a manifest into resolved
//! authority: target selection, dependency graph resolution, and builds.

pub use phalcom_modules::manifest::{
    DependencySpec, DevelopmentKind, DevelopmentWorld, Manifest, ManifestAuthority, ManifestError, ModuleIdentity, PackageDecl, PackageMetadata, PackageName,
    SOURCE_DIRECTORY, Target, TargetKind, World,
};
