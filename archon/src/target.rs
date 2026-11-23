//! Target selection: the ambiguity Archon resolves before the compiler runs.
//!
//! The compiler is never asked to read `default-run` or to pick among
//! binaries. Selection ends here with one exact [`TargetId`] and entry.

use crate::manifest::{Manifest, Target, TargetKind};
use telos_core::toolchain::{RequestedTarget, TargetName};
use telos_modules::{ModuleComponent, ModulePath};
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
    /// Root namespace of the module world the entry lives in: the package
    /// namespace for production targets, the namespace the `[tests]`,
    /// `[examples]`, or `[benches]` table declares for development targets.
    pub entry_namespace: ModuleComponent,
    /// Entry module, relative to [`Self::entry_namespace`].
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
    /// An explicit `--test`/`--example`/`--bench`/`--bin` names nothing of that kind.
    #[error("package `{package}` has no {kind} target `{name}`")]
    UnknownTarget {
        /// Package name.
        package: String,
        /// Requested kind.
        kind: TargetKind,
        /// Requested name.
        name: String,
    },
    /// The library is not selected by name.
    #[error("the library target is selected by kind, not by name")]
    NamedLibrary,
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

fn declared_target(manifest: &Manifest, kind: TargetKind, target: &Target) -> SelectedBuildTarget {
    let name = TargetName(target.name.clone());
    let requested = match kind {
        TargetKind::Bin => RequestedTarget::Binary(name),
        TargetKind::Test => RequestedTarget::Test(name),
        TargetKind::Example => RequestedTarget::Example(name),
        TargetKind::Bench => RequestedTarget::Bench(name),
        TargetKind::Lib => unreachable!("the library is not a declared named target"),
    };
    SelectedBuildTarget {
        id: TargetId {
            package: manifest.package.name.to_string(),
            kind,
            name: target.name.clone(),
        },
        requested,
        entry_namespace: target.entry.namespace().clone(),
        entry: target.entry.path_below_namespace(),
    }
}

fn bin_target(manifest: &Manifest, bin: &Target) -> SelectedBuildTarget {
    declared_target(manifest, TargetKind::Bin, bin)
}

/// The declared targets of one named kind.
fn targets_of(manifest: &Manifest, kind: TargetKind) -> &[Target] {
    match kind {
        TargetKind::Bin => &manifest.bins,
        TargetKind::Test => &manifest.tests,
        TargetKind::Example => &manifest.examples,
        TargetKind::Bench => &manifest.benches,
        TargetKind::Lib => &[],
    }
}

/// The target an explicit `--bin`/`--test`/`--example`/`--bench <name>` names.
///
/// Identity is `(package, kind, name)`: `bin/server` and `example/server` are
/// distinct targets and never shadow one another.
///
/// # Errors
///
/// Fails when no target of `kind` is named `name`, or when `kind` is the
/// library (selected by kind alone).
pub fn select_named_target(manifest: &Manifest, kind: TargetKind, name: &str) -> Result<SelectedBuildTarget, TargetError> {
    select_named_target_at(manifest, kind, name, None)
}

pub fn select_named_target_at(
    manifest: &Manifest,
    kind: TargetKind,
    name: &str,
    package_root: Option<&std::path::Path>,
) -> Result<SelectedBuildTarget, TargetError> {
    if kind == TargetKind::Lib {
        return Err(TargetError::NamedLibrary);
    }
    let inferred = if kind == TargetKind::Test {
        package_root
            .map(|root| {
                manifest
                    .test_topology(root)
                    .map(|topology| topology.integration_targets.into_iter().map(|target| target.target).collect::<Vec<_>>())
            })
            .transpose()
            .map_err(|error| TargetError::UnknownTarget {
                package: manifest.package.name.to_string(),
                kind,
                name: error.to_string(),
            })?
    } else {
        None
    };
    inferred
        .as_deref()
        .unwrap_or_else(|| targets_of(manifest, kind))
        .iter()
        .find(|candidate| candidate.name == name)
        .map(|target| declared_target(manifest, kind, target))
        .ok_or_else(|| TargetError::UnknownTarget {
            package: manifest.package.name.to_string(),
            kind,
            name: name.into(),
        })
}

/// The library target of `manifest`, if it declares one.
pub fn library_target(manifest: &Manifest) -> Option<SelectedBuildTarget> {
    manifest.lib.as_ref().map(|_| SelectedBuildTarget {
        id: TargetId {
            package: manifest.package.name.to_string(),
            kind: TargetKind::Lib,
            name: manifest.package.name.to_string(),
        },
        requested: RequestedTarget::Library,
        entry_namespace: manifest.package.namespace.clone(),
        entry: ModulePath::root(),
    })
}

/// The synthesized unit-test variant of `manifest`'s library, if it declares `[lib]`.
pub fn unit_library_target(manifest: &Manifest) -> Option<SelectedBuildTarget> {
    manifest.lib.as_ref().map(|_| SelectedBuildTarget {
        id: TargetId {
            package: manifest.package.name.to_string(),
            kind: TargetKind::Lib,
            name: manifest.package.name.to_string(),
        },
        requested: RequestedTarget::LibraryUnit,
        entry_namespace: manifest.package.namespace.clone(),
        entry: ModulePath::root(),
    })
}

/// The synthesized unit-test variant of one named binary target in `manifest`.
pub fn unit_binary_target(manifest: &Manifest, name: &str) -> Result<SelectedBuildTarget, TargetError> {
    let bin = manifest
        .bins
        .iter()
        .find(|candidate| candidate.name == name)
        .ok_or_else(|| TargetError::UnknownBinary {
            package: manifest.package.name.to_string(),
            name: name.into(),
        })?;
    Ok(SelectedBuildTarget {
        id: TargetId {
            package: manifest.package.name.to_string(),
            kind: TargetKind::Bin,
            name: bin.name.clone(),
        },
        requested: RequestedTarget::BinaryUnit(TargetName(bin.name.clone())),
        entry_namespace: bin.entry.namespace().clone(),
        entry: bin.entry.path_below_namespace(),
    })
}

/// All synthesized production unit-test variants of `manifest` (library + binaries).
pub fn unit_test_targets(manifest: &Manifest) -> Vec<SelectedBuildTarget> {
    let mut targets = Vec::new();
    if let Some(lib) = unit_library_target(manifest) {
        targets.push(lib);
    }
    for bin in &manifest.bins {
        targets.push(SelectedBuildTarget {
            id: TargetId {
                package: manifest.package.name.to_string(),
                kind: TargetKind::Bin,
                name: bin.name.clone(),
            },
            requested: RequestedTarget::BinaryUnit(TargetName(bin.name.clone())),
            entry_namespace: bin.entry.namespace().clone(),
            entry: bin.entry.path_below_namespace(),
        });
    }
    targets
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
            .ok_or_else(|| TargetError::UnknownBinary {
                package: package.to_string(),
                name: name.into(),
            })?,
        None => match manifest.bins.as_slice() {
            [] => return Err(TargetError::NoBinary(package.to_string())),
            [only] => only,
            several => {
                return Err(TargetError::AmbiguousBinary {
                    package: package.to_string(),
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
        assert_eq!(
            explicit.entry,
            ModulePath::from_components(vec![
                telos_modules::ModuleComponent::from_identifier("sub").unwrap(),
                telos_modules::ModuleComponent::from_identifier("b").unwrap()
            ])
        );
        let defaulted = select_run_target(&manifest(&format!("default-run = \"b\"\n{both}")), None).expect("default-run");
        assert_eq!(defaulted.id.name, "b");
        assert!(matches!(
            select_run_target(&manifest(&both), Some("ghost")),
            Err(TargetError::UnknownBinary { .. })
        ));
    }

    #[test]
    fn explicit_names_override_default_run() {
        let both = format!("default-run = \"a\"\n{BIN_A}{BIN_B}");
        assert_eq!(select_run_target(&manifest(&both), Some("b")).expect("explicit wins").id.name, "b");
    }

    #[test]
    fn same_name_in_different_kinds_is_distinct_identity() {
        let text = format!(
            "{BIN_A}[examples]\nnamespace = \"atlas_examples\"\n[tests]\nnamespace = \"atlas_tests\"\n[[example]]\nname = \"a\"\nentry = \"atlas_examples.a\"\n[[test]]\nname = \"a\"\nentry = \"atlas_tests.a\"\n"
        );
        let manifest = manifest(&text);
        let bin = select_named_target(&manifest, TargetKind::Bin, "a").expect("bin");
        let example = select_named_target(&manifest, TargetKind::Example, "a").expect("example");
        let test = select_named_target(&manifest, TargetKind::Test, "a").expect("test");
        assert_ne!(bin.id, example.id);
        assert_ne!(example.id, test.id);
        assert_eq!(example.requested, RequestedTarget::Example(TargetName("a".into())));
        assert_eq!(
            example.entry_namespace.as_str(),
            "atlas_examples",
            "development entries keep their own module world"
        );
        assert_eq!(bin.entry_namespace.as_str(), "atlas");
        assert!(matches!(
            select_named_target(&manifest, TargetKind::Bench, "a"),
            Err(TargetError::UnknownTarget { kind: TargetKind::Bench, .. })
        ));
        assert_eq!(select_named_target(&manifest, TargetKind::Lib, "atlas"), Err(TargetError::NamedLibrary));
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
