//! Package-owned runtime test topology.

use crate::identity::ModuleComponent;
use crate::layout::SOURCE_SUFFIX;
use crate::manifest::{DevelopmentKind, Manifest, ManifestError, ModuleIdentity, Target};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TestWorldProvenance {
    Authored,
    DerivedDefault,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveTestsWorld {
    pub namespace: ModuleComponent,
    pub path: PathBuf,
    pub provenance: TestWorldProvenance,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TestTargetProvenance {
    Explicit,
    Inferred,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageTestTarget {
    pub target: Target,
    pub provenance: TestTargetProvenance,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnitTestTargetKind {
    Library,
    Binary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageUnitTestTarget {
    pub kind: UnitTestTargetKind,
    pub target: Target,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageTestTopology {
    pub tests_world: Option<EffectiveTestsWorld>,
    pub unit_variants: Vec<PackageUnitTestTarget>,
    pub integration_targets: Vec<PackageTestTarget>,
    pub source_test_root: PathBuf,
}

impl Manifest {
    pub fn test_topology(&self, package_root: impl AsRef<Path>) -> Result<PackageTestTopology, ManifestError> {
        let package_root = package_root.as_ref();
        let mut unit_variants = Vec::new();
        if self.lib.is_some() {
            unit_variants.push(PackageUnitTestTarget {
                kind: UnitTestTargetKind::Library,
                target: Target {
                    name: self.package.name.to_string(),
                    entry: ModuleIdentity::from_components(vec![self.package.namespace.clone()]),
                },
            });
        }
        for bin in &self.bins {
            unit_variants.push(PackageUnitTestTarget {
                kind: UnitTestTargetKind::Binary,
                target: bin.clone(),
            });
        }
        // Unit-test variants do not require an integration-test development
        // world. Materialize the effective world only when an explicit target
        // exists or automatic discovery has a conventional integration root.
        // In particular, a package with only unit tests (or tests/source
        // fixtures) must not fail because an unused derived tests namespace
        // would collide.
        let discovery_root = self
            .development_world(DevelopmentKind::Tests)
            .map(|world| package_root.join(&world.path))
            .unwrap_or_else(|| package_root.join("tests"));
        let needs_integration_world =
            !self.tests.is_empty() || (self.package.autotests && has_integration_root_candidate(&discovery_root)?);
        let world = if needs_integration_world {
            self.effective_tests_world()?
        } else {
            None
        };
        let mut targets = self
            .tests
            .iter()
            .cloned()
            .map(|target| PackageTestTarget {
                target,
                provenance: TestTargetProvenance::Explicit,
            })
            .collect::<Vec<_>>();
        if self.package.autotests {
            if let Some(world) = &world {
                let mut inferred = discover_roots(&package_root.join(&world.path), &world.namespace)?;
                inferred.sort_by(|a, b| a.name.cmp(&b.name));

                // Target equality is physical-name identity, not raw display
                // spelling. This catches both explicit/inferred collisions and
                // two inferred roots such as `foo-bar.telos` + `foo_bar/.telos`.
                let mut identities = BTreeSet::new();
                for existing in &targets {
                    let identity = ModuleComponent::from_physical(&existing.target.name).map_err(|error| ManifestError::Invalid {
                        field: "test.name".into(),
                        reason: format!("invalid test target name `{}`: {error}", existing.target.name),
                    })?;
                    identities.insert(identity);
                }
                for target in inferred {
                    let identity = ModuleComponent::from_physical(&target.name).map_err(|error| ManifestError::Invalid {
                        field: "test.name".into(),
                        reason: format!("invalid inferred test target `{}`: {error}", target.name),
                    })?;
                    if !identities.insert(identity) {
                        return Err(ManifestError::TestTargetCollision { name: target.name });
                    }
                    targets.push(PackageTestTarget {
                        target,
                        provenance: TestTargetProvenance::Inferred,
                    });
                }
            }
        }
        targets.sort_by(|a, b| a.target.name.cmp(&b.target.name));
        Ok(PackageTestTopology {
            tests_world: world,
            unit_variants,
            integration_targets: targets,
            source_test_root: package_root.join("tests/source"),
        })
    }

    pub fn effective_tests_world(&self) -> Result<Option<EffectiveTestsWorld>, ManifestError> {
        if let Some(world) = self.development_world(DevelopmentKind::Tests) {
            return Ok(Some(EffectiveTestsWorld {
                namespace: world.namespace.clone(),
                path: world.path.clone(),
                provenance: TestWorldProvenance::Authored,
            }));
        }
        let namespace = ModuleComponent::from_identifier(&format!("{}_tests", self.package.namespace)).map_err(|error| ManifestError::Invalid {
            field: "tests.namespace".into(),
            reason: error.to_string(),
        })?;
        if self.package.namespace == namespace
            || self.dependencies.contains_key(&namespace)
            || self.dev_dependencies.contains_key(&namespace)
            || self.development_worlds.values().any(|world| world.namespace == namespace)
            || self.development_worlds.iter().any(|(kind, world)| {
                *kind != DevelopmentKind::Tests
                    && (world.path.starts_with(Path::new("tests")) || Path::new("tests").starts_with(&world.path))
            })
        {
            return Err(ManifestError::Invalid {
                field: "tests.namespace".into(),
                reason: format!("derived test namespace `{namespace}` collides with an existing namespace or dependency alias"),
            });
        }
        Ok(Some(EffectiveTestsWorld {
            namespace,
            path: PathBuf::from("tests"),
            provenance: TestWorldProvenance::DerivedDefault,
        }))
    }
}

fn has_integration_root_candidate(root: &Path) -> Result<bool, ManifestError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(ManifestError::Invalid {
                field: "tests.path".into(),
                reason: error.to_string(),
            });
        }
    };
    for entry in entries {
        let entry = entry.map_err(|error| ManifestError::Invalid {
            field: "tests.path".into(),
            reason: error.to_string(),
        })?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "source" || name == ".telos" {
            continue;
        }
        let kind = entry.file_type().map_err(|error| ManifestError::Invalid {
            field: "tests.path".into(),
            reason: error.to_string(),
        })?;
        if kind.is_file() && name.ends_with(SOURCE_SUFFIX) {
            return Ok(true);
        }
        if kind.is_dir() && entry.path().join(".telos").is_file() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn discover_roots(root: &Path, namespace: &ModuleComponent) -> Result<Vec<Target>, ManifestError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(ManifestError::Invalid {
                field: "tests.path".into(),
                reason: error.to_string(),
            });
        }
    };
    let mut roots = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| ManifestError::Invalid {
            field: "tests.path".into(),
            reason: error.to_string(),
        })?;
        let name = entry.file_name().to_string_lossy().into_owned();
        // `.telos` is the world marker for a directory, never a target root.
        if name == "source" || name == ".telos" {
            continue;
        }
        let path = entry.path();
        let physical = if entry
            .file_type()
            .map_err(|error| ManifestError::Invalid {
                field: "tests.path".into(),
                reason: error.to_string(),
            })?
            .is_file()
        {
            name.strip_suffix(SOURCE_SUFFIX).map(str::to_owned)
        } else if path.join(".telos").is_file() {
            Some(name)
        } else {
            None
        };
        let Some(physical) = physical else { continue };
        if physical == "source" {
            continue;
        }
        let component = ModuleComponent::from_physical(&physical).map_err(|error| ManifestError::Invalid {
            field: "tests.path".into(),
            reason: format!("invalid inferred target `{physical}`: {error}"),
        })?;
        roots.push(Target {
            name: component.as_str().to_owned(),
            entry: ModuleIdentity::from_components(vec![namespace.clone(), component]),
        });
    }
    Ok(roots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_does_not_materialize_unused_default_test_world() {
        let scratch = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(scratch.path().join("tests/source/case")).expect("source fixture dir");

        let manifest = Manifest::parse(
            "[package]\nname = \"alpha\"\nnamespace = \"alpha\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\nalpha_tests = { path = \"../unused\" }\n",
        )
        .expect("manifest");
        let topology = manifest.test_topology(scratch.path()).expect("unit-only topology must not validate unused derived test namespace");
        assert!(topology.tests_world.is_none());
        assert!(topology.integration_targets.is_empty());
        assert_eq!(topology.unit_variants.len(), 1);
    }

    #[test]
    fn topology_synthesizes_unit_variants_and_keeps_them_when_autotests_disabled() {
        let scratch = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(scratch.path().join("tests")).expect("tests dir");
        std::fs::write(scratch.path().join("tests/smoke.telos"), "").expect("smoke test");

        let manifest = Manifest::parse(
            "[package]\nname = \"alpha\"\nnamespace = \"alpha\"\nversion = \"0.1.0\"\nautotests = false\n\n[lib]\n\n[[bin]]\nname = \"cli\"\nentry = \"alpha.cli\"\n",
        )
        .expect("manifest");
        let topology = manifest.test_topology(scratch.path()).expect("topology");
        assert!(topology.integration_targets.is_empty(), "autotests = false suppresses inferred integration targets");
        assert_eq!(topology.unit_variants.len(), 2);
        assert_eq!(topology.unit_variants[0].kind, UnitTestTargetKind::Library);
        assert_eq!(topology.unit_variants[0].target.name, "alpha");
        assert_eq!(topology.unit_variants[0].target.entry.to_string(), "alpha");
        assert_eq!(topology.unit_variants[1].kind, UnitTestTargetKind::Binary);
        assert_eq!(topology.unit_variants[1].target.name, "cli");
        assert_eq!(topology.unit_variants[1].target.entry.to_string(), "alpha.cli");
    }
}
