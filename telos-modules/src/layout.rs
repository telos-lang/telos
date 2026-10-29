//! Canonical Telos source-file classification and filesystem namespace mapping.

use crate::identity::{ModuleComponent, ModulePath};
use std::ffi::OsStr;
use std::fmt;
use std::path::{Component, Path};
pub use telos_common::source_layout::{MAIN_SOURCE_FILE, PACKAGE_ROOT_FILE, PROJECT_STATE_DIRECTORY, SOURCE_EXTENSION, SOURCE_SUFFIX};
use telos_common::source_layout::{SourceFileName, classify_source_file_name};

/// The semantic role of a Telos source file within a source root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceFileRole {
    /// The zero-component namespace source for the containing directory.
    PackageRoot,
    /// The conventional entry source directly under a source root.
    Main,
    /// An ordinary namespace component source.
    Module,
}

/// A physical path component contributing to a source module path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhysicalSourceComponent {
    /// Filesystem spelling of the component.
    pub spelling: String,
    /// Normalized semantic module component.
    pub logical: ModuleComponent,
    /// Whether the spelling came from a directory or the source filename.
    pub kind: PhysicalSourceComponentKind,
}

/// The filesystem part that contributed a physical source component.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhysicalSourceComponentKind {
    /// A directory between the source root and source file.
    Directory,
    /// The stem of an ordinary source filename.
    File,
}

/// Canonical mapping of a path relative to a Telos source root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourcePathMapping {
    /// Whether the file is a package root, executable entry, or ordinary module.
    pub role: SourceFileRole,
    /// Semantic namespace path represented by the source file.
    pub module_path: ModulePath,
    /// Physical components used to form the semantic namespace path.
    pub physical_components: Vec<PhysicalSourceComponent>,
}

/// Failure to classify or map a path as Telos source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceLayoutError {
    /// The path has no valid UTF-8 filename.
    InvalidFileName,
    /// The filename is a retired or forbidden package-root spelling.
    ForbiddenPackageRootName(String),
    /// The path does not name a Telos source file.
    NotTelosSource(String),
    /// A directory or file stem cannot be normalized to a module component.
    InvalidComponent { physical: String, reason: String },
    /// The path is absolute or contains an invalid relative component.
    InvalidRelativePath(String),
}

impl fmt::Display for SourceLayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFileName => formatter.write_str("source path has no valid UTF-8 filename"),
            Self::ForbiddenPackageRootName(name) => write!(formatter, "forbidden package-root filename '{name}'"),
            Self::NotTelosSource(path) => write!(formatter, "source file must end in {SOURCE_SUFFIX}: {path}"),
            Self::InvalidComponent { physical, reason } => write!(formatter, "invalid source path component '{physical}': {reason}"),
            Self::InvalidRelativePath(path) => write!(formatter, "invalid source-root-relative path '{path}'"),
        }
    }
}

impl std::error::Error for SourceLayoutError {}

/// Returns whether a filename is a package-root source file.
pub fn is_package_root_file(name: &OsStr) -> bool {
    name == OsStr::new(PACKAGE_ROOT_FILE)
}

/// Returns the normalized module component contributed by an ordinary source filename.
///
/// The package-root file contributes no filename component. Invalid or
/// non-source filenames are ignored by directory indexing.
pub fn module_component_for_source_file(name: &str) -> Result<Option<ModuleComponent>, SourceLayoutError> {
    let stem = match classify_source_file_name(name) {
        SourceFileName::PackageRoot => return Ok(None),
        SourceFileName::Main => "main",
        SourceFileName::Module(stem) => stem,
        SourceFileName::ForbiddenPackageRoot(name) => {
            return Err(SourceLayoutError::ForbiddenPackageRootName(name.to_string()));
        }
        SourceFileName::NotSource => return Ok(None),
    };
    let logical = ModuleComponent::from_physical(stem).map_err(|error| SourceLayoutError::InvalidComponent {
        physical: stem.to_string(),
        reason: error.to_string(),
    })?;
    Ok(Some(logical))
}

/// Maps a path relative to its source root into its canonical module path.
///
/// A .telos file contributes no filename component. Ordinary .telos files
/// contribute their normalized stem; only a root-level main.telos receives
/// the distinguished Main role. The caller remains responsible for path
/// confinement and physical-spelling collision checks.
pub fn map_relative_source_path(relative: &Path) -> Result<SourcePathMapping, SourceLayoutError> {
    if relative.is_absolute() {
        return Err(SourceLayoutError::InvalidRelativePath(relative.display().to_string()));
    }
    let file_name = relative.file_name().and_then(OsStr::to_str).ok_or(SourceLayoutError::InvalidFileName)?;

    let mut physical_components = Vec::new();
    let mut logical_components = Vec::new();
    if let Some(parent) = relative.parent() {
        for component in parent.components() {
            let Component::Normal(spelling) = component else {
                return Err(SourceLayoutError::InvalidRelativePath(relative.display().to_string()));
            };
            let spelling = spelling
                .to_str()
                .ok_or_else(|| SourceLayoutError::InvalidRelativePath(relative.display().to_string()))?;
            let logical = ModuleComponent::from_physical(spelling).map_err(|error| SourceLayoutError::InvalidComponent {
                physical: spelling.to_string(),
                reason: error.to_string(),
            })?;
            logical_components.push(logical.clone());
            physical_components.push(PhysicalSourceComponent {
                spelling: spelling.to_string(),
                logical,
                kind: PhysicalSourceComponentKind::Directory,
            });
        }
    }

    let role = match classify_source_file_name(file_name) {
        SourceFileName::PackageRoot => SourceFileRole::PackageRoot,
        SourceFileName::ForbiddenPackageRoot(name) => {
            return Err(SourceLayoutError::ForbiddenPackageRootName(name.to_string()));
        }
        SourceFileName::Main | SourceFileName::Module(_) => {
            let stem = file_name.strip_suffix(SOURCE_SUFFIX).unwrap_or_default();
            let main_at_root = file_name == MAIN_SOURCE_FILE && relative.parent().is_none_or(|parent| parent.as_os_str().is_empty());
            let logical = ModuleComponent::from_physical(stem).map_err(|error| SourceLayoutError::InvalidComponent {
                physical: stem.to_string(),
                reason: error.to_string(),
            })?;
            logical_components.push(logical.clone());
            physical_components.push(PhysicalSourceComponent {
                spelling: file_name.to_string(),
                logical,
                kind: PhysicalSourceComponentKind::File,
            });
            if main_at_root { SourceFileRole::Main } else { SourceFileRole::Module }
        }
        SourceFileName::NotSource => {
            return Err(SourceLayoutError::NotTelosSource(relative.display().to_string()));
        }
    };

    Ok(SourcePathMapping {
        role,
        module_path: ModulePath::from_components(logical_components),
        physical_components,
    })
}
