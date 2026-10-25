//! Target selection: the ambiguity Archon resolves before the compiler runs.
//!
//! The compiler is never asked to read `default-run` or to pick among
//! binaries. Selection ends here with one exact [`TargetId`] and entry.

use crate::manifest::{Manifest, Target, TargetKind};
use phalcom_core::toolchain::{RequestedTarget, TargetName};
use phalcom_modules::ModulePath;
use thiserror::Error;

/// Fully qualified target identity; a name alone is not globally unique.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct TargetId {
    /// Owning package name.
    pub package: String,
    /// Target kind.
    pub kind: TargetKind,
    /// Name within the kind (the package name for a library).
    pub name: String,
}

/// One exact selected target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectedBuildTarget {
    /// Identity of the target.
    pub id: TargetId,
    /// The target as the compiler's request names it.
    pub requested: RequestedTarget,
    /// Entry module, relative to the package namespace.
    pub entry: ModulePath,
}

/// Why a target could not be selected.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TargetError {
    /// `--bin` names no binary.
    #[error("package `{package}` has no binary `{name}`")]
    UnknownBinary {
        /// Package name.
        package: String,
        /// Requested binary.
        name: String,
    },
    /// The package declares no binary to run.
    #[error("package `{0}` declares no binary to run")]
    NoBinary(String),
    /// Several binaries and no way to choose.
    #[error("package `{package}` has several binaries ({candidates}); pass `--bin <name>` or set `default-run`")]
    AmbiguousBinary {
        /// Package name.
        package: String,
        /// Comma-separated binary names.
        candidates: String,
    },
}

fn bin_target(manifest: &Manifest, bin: &Target) -> SelectedBuildTarget {
    SelectedBuildTarget {
        id: TargetId {
            package: manifest.package.name.clone(),
            kind: TargetKind::Bin,
            name: bin.name.clone(),
        },
        requested: RequestedTarget::Binary(TargetName(bin.name.clone())),
        entry: bin.entry.path_below_namespace(),
    }
}

/// The library target of `manifest`, if it declares one.
pub fn library_target(manifest: &Manifest) -> Option<SelectedBuildTarget> {
    manifest.lib.as_ref().map(|_| SelectedBuildTarget {
        id: TargetId {
            package: manifest.package.name.clone(),
            kind: TargetKind::Lib,
            name: manifest.package.name.clone(),
        },
        requested: RequestedTarget::Library,
        entry: ModulePath::root(),
    })
}

/// The binary `archon run` runs: `--bin`, else `default-run`, else the only one.
///
/// # Errors
///
/// Fails when no binary can be chosen unambiguously.
pub fn select_run_target(manifest: &Manifest, bin: Option<&str>) -> Result<SelectedBuildTarget, TargetError> {
    let package = &manifest.package.name;
    let chosen = match bin.or(manifest.package.default_run.as_deref()) {
        Some(name) => manifest
            .bins
            .iter()
            .find(|candidate| candidate.name == name)
            .ok_or_else(|| TargetError::UnknownBinary { package: package.clone(), name: name.into() })?,
        None => match manifest.bins.as_slice() {
            [] => return Err(TargetError::NoBinary(package.clone())),
            [only] => only,
            several => {
                return Err(TargetError::AmbiguousBinary {
                    package: package.clone(),
                    candidates: several.iter().map(|candidate| candidate.name.as_str()).collect::<Vec<_>>().join(", "),
                });
            }
        },
    };
    Ok(bin_target(manifest, chosen))
}

/// The target `check` and `build` act on: `--bin`, else the library, else the
/// run binary.
///
/// # Errors
///
/// Fails when a named binary does not exist or the choice is ambiguous.
pub fn select_build_target(manifest: &Manifest, bin: Option<&str>) -> Result<SelectedBuildTarget, TargetError> {
    if bin.is_none()
        && let Some(library) = library_target(manifest)
    {
        return Ok(library);
    }
    select_run_target(manifest, bin)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(extra: &str) -> Manifest {
        Manifest::parse(&format!("[package]\nname = \"atlas\"\nnamespace = \"atlas\"\nversion = \"1.0.0\"\n{extra}")).expect("manifest")
    }

    const BIN_A: &str = "[[bin]]\nname = \"a\"\nentry = \"atlas.a\"\n";
    const BIN_B: &str = "[[bin]]\nname = \"b\"\nentry = \"atlas.sub.b\"\n";

    #[test]
    fn a_single_binary_is_selected_without_naming_it() {
        let selected = select_run_target(&manifest(BIN_A), None).expect("select");
        assert_eq!(selected.id.name, "a");
        assert_eq!(selected.requested, RequestedTarget::Binary(TargetName("a".into())));
    }

    #[test]
    fn several_binaries_need_default_run_or_an_explicit_name() {
        let both = format!("{BIN_A}{BIN_B}");
        assert!(matches!(select_run_target(&manifest(&both), None), Err(TargetError::AmbiguousBinary { .. })));
        let explicit = select_run_target(&manifest(&both), Some("b")).expect("explicit");
        assert_eq!(explicit.id.name, "b");
        assert_eq!(explicit.entry, ModulePath::from_components(vec![phalcom_modules::ModuleComponent::from_identifier("sub").unwrap(), phalcom_modules::ModuleComponent::from_identifier("b").unwrap()]));
        let defaulted = select_run_target(&manifest(&format!("default-run = \"b\"\n{both}")), None).expect("default-run");
        assert_eq!(defaulted.id.name, "b");
        assert!(matches!(select_run_target(&manifest(&both), Some("ghost")), Err(TargetError::UnknownBinary { .. })));
    }

    #[test]
    fn explicit_names_override_default_run() {
        let both = format!("default-run = \"a\"\n{BIN_A}{BIN_B}");
        assert_eq!(select_run_target(&manifest(&both), Some("b")).expect("explicit wins").id.name, "b");
    }

    #[test]
    fn library_only_packages_have_nothing_to_run() {
        let library = manifest("[lib]\nroot = \"atlas\"\n");
        assert_eq!(select_run_target(&library, None), Err(TargetError::NoBinary("atlas".into())));
        let built = select_build_target(&library, None).expect("build selects the library");
        assert_eq!(built.id.kind, TargetKind::Lib);
        assert_eq!(built.entry, ModulePath::root());
    }
}
