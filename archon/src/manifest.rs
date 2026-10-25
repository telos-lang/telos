//! `Archon.toml`: the package-manager manifest, strictly parsed and validated.
//!
//! This is Archon's own schema. It is deliberately not the legacy
//! `project.toml` model of `phalcom-modules`, and nothing here reaches the
//! compiler: Archon turns a validated manifest into resolved authority.
//!
//! Parsing rejects unknown fields and conflicting declarations instead of
//! normalizing them, and keeps the package name (a registry identity) apart
//! from the module namespace (a compiler identity).

use phalcom_modules::{ModuleComponent, ModulePath};
use semver::{Version, VersionReq};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;
use thiserror::Error;

/// Namespaces that name compiler-owned import roots.
const RESERVED_NAMESPACES: [&str; 3] = ["core", "universe", "std"];

/// Why a manifest is not a valid package declaration.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ManifestError {
    /// The text is not TOML of the expected shape (includes unknown fields).
    #[error("malformed manifest: {0}")]
    Syntax(String),
    /// A required field is absent.
    #[error("missing `{0}`")]
    Missing(&'static str),
    /// A field has an invalid value.
    #[error("invalid `{field}`: {reason}")]
    Invalid {
        /// The offending manifest field.
        field: String,
        /// The violated rule.
        reason: String,
    },
    /// Neither a library nor a binary is declared.
    #[error("a package needs at least one production target: `[lib]` or `[[bin]]`")]
    NoProductionTarget,
    /// Two targets of one kind share a name.
    #[error("duplicate {kind} target `{name}`")]
    DuplicateTarget {
        /// Target kind.
        kind: TargetKind,
        /// Repeated name.
        name: String,
    },
    /// `default-run` does not name a declared binary.
    #[error("`default-run` names `{0}`, which is not a declared binary")]
    UnknownDefaultRun(String),
    /// An alias is declared both as a normal and a development dependency.
    #[error("dependency `{0}` is declared both in `[dependencies]` and `[dev-dependencies]`")]
    AmbiguousDependency(String),
}

fn invalid(field: impl Into<String>, reason: impl Into<String>) -> ManifestError {
    ManifestError::Invalid {
        field: field.into(),
        reason: reason.into(),
    }
}

/// Kinds of declared targets.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TargetKind {
    /// The package library.
    Lib,
    /// A binary.
    Bin,
    /// An integration test.
    Test,
    /// An example.
    Example,
    /// A benchmark.
    Bench,
}

impl std::fmt::Display for TargetKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Lib => "lib",
            Self::Bin => "bin",
            Self::Test => "test",
            Self::Example => "example",
            Self::Bench => "bench",
        })
    }
}

/// A canonical module identity such as `atlas.server`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleIdentity(Vec<ModuleComponent>);

impl ModuleIdentity {
    fn parse(field: &str, text: &str) -> Result<Self, ManifestError> {
        let components = text
            .split('.')
            .map(|part| ModuleComponent::from_identifier(part).map_err(|error| invalid(field, format!("`{text}` is not a canonical module identity: {error}"))))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self(components))
    }

    /// The root namespace component.
    pub fn namespace(&self) -> &ModuleComponent {
        &self.0[0]
    }

    /// The path below the namespace root.
    pub fn path_below_namespace(&self) -> ModulePath {
        ModulePath::from_components(self.0[1..].to_vec())
    }
}

/// `[package]`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDecl {
    /// Registry/package-manager name.
    pub name: String,
    /// Canonical module namespace.
    pub namespace: ModuleComponent,
    /// Release version.
    pub version: Version,
    /// Binary selected by a bare `archon run`.
    pub default_run: Option<String>,
}

/// One declared target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    /// Name within its kind.
    pub name: String,
    /// Entry module identity.
    pub entry: ModuleIdentity,
}

/// How a dependency is acquired.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DependencySpec {
    /// Mutable development source at a local path.
    Path {
        /// Path as written, relative to the manifest directory unless absolute.
        path: PathBuf,
    },
    /// A registry release satisfying a version requirement.
    Registry {
        /// Registry package name (may differ from the alias).
        package: String,
        /// Requested versions.
        requirement: VersionReq,
    },
}

/// A validated `Archon.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Manifest {
    /// `[package]`.
    pub package: PackageDecl,
    /// `[lib]` root namespace, when a library is declared.
    pub lib: Option<ModuleComponent>,
    /// `[[bin]]` targets in declaration order.
    pub bins: Vec<Target>,
    /// `[[test]]` targets.
    pub tests: Vec<Target>,
    /// `[[example]]` targets.
    pub examples: Vec<Target>,
    /// `[[bench]]` targets.
    pub benches: Vec<Target>,
    /// `[dependencies]` keyed by import alias.
    pub dependencies: BTreeMap<ModuleComponent, DependencySpec>,
    /// `[dev-dependencies]` keyed by import alias.
    pub dev_dependencies: BTreeMap<ModuleComponent, DependencySpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    package: Option<RawPackage>,
    lib: Option<RawLib>,
    #[serde(default)]
    bin: Vec<RawTarget>,
    #[serde(default)]
    test: Vec<RawTarget>,
    #[serde(default)]
    example: Vec<RawTarget>,
    #[serde(default)]
    bench: Vec<RawTarget>,
    #[serde(default)]
    dependencies: BTreeMap<String, RawDependency>,
    #[serde(default, rename = "dev-dependencies")]
    dev_dependencies: BTreeMap<String, RawDependency>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPackage {
    name: Option<String>,
    namespace: Option<String>,
    version: Option<String>,
    #[serde(rename = "default-run")]
    default_run: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLib {
    root: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTarget {
    name: Option<String>,
    entry: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawDependency {
    Requirement(String),
    Table(RawDependencyTable),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDependencyTable {
    version: Option<String>,
    package: Option<String>,
    path: Option<String>,
}

impl Manifest {
    /// Parses and validates manifest `text`.
    ///
    /// # Errors
    ///
    /// Returns the first violated rule, naming the manifest field.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let raw: RawManifest = toml::from_str(text).map_err(|error| ManifestError::Syntax(error.message().to_owned()))?;
        let package = validate_package(raw.package.ok_or(ManifestError::Missing("[package]"))?)?;
        let lib = raw.lib.map(|lib| validate_lib(lib, &package)).transpose()?;
        let bins = validate_targets("bin", TargetKind::Bin, raw.bin)?;
        let tests = validate_targets("test", TargetKind::Test, raw.test)?;
        let examples = validate_targets("example", TargetKind::Example, raw.example)?;
        let benches = validate_targets("bench", TargetKind::Bench, raw.bench)?;
        if lib.is_none() && bins.is_empty() {
            return Err(ManifestError::NoProductionTarget);
        }
        for bin in &bins {
            if bin.entry.namespace() != &package.namespace {
                return Err(invalid(
                    format!("bin `{}` entry", bin.name),
                    format!("a binary belongs to the production module world `{}`", package.namespace),
                ));
            }
        }
        for (kind, targets, suffix) in [("test", &tests, "tests"), ("example", &examples, "examples"), ("bench", &benches, "benches")] {
            let world = development_world(&package.namespace, suffix)?;
            for target in targets {
                if target.entry.namespace() != &world {
                    return Err(invalid(
                        format!("{kind} `{}` entry", target.name),
                        format!("a {kind} target belongs to the development module world `{world}`, not `{}`", target.entry.namespace()),
                    ));
                }
            }
        }
        if let Some(default_run) = &package.default_run
            && !bins.iter().any(|bin| &bin.name == default_run)
        {
            return Err(ManifestError::UnknownDefaultRun(default_run.clone()));
        }
        let dependencies = validate_dependencies("dependencies", raw.dependencies)?;
        let dev_dependencies = validate_dependencies("dev-dependencies", raw.dev_dependencies)?;
        if let Some(alias) = dependencies.keys().find(|alias| dev_dependencies.contains_key(*alias)) {
            return Err(ManifestError::AmbiguousDependency(alias.to_string()));
        }
        Ok(Self {
            package,
            lib,
            bins,
            tests,
            examples,
            benches,
            dependencies,
            dev_dependencies,
        })
    }
}

/// The development module world `<namespace>_<suffix>` of a package.
///
/// Test, example, and bench entries live in their own world so they are
/// development overlays and can never shadow the production package.
///
/// # Errors
///
/// Fails when the combined name is not a canonical namespace.
pub fn development_world(namespace: &ModuleComponent, suffix: &str) -> Result<ModuleComponent, ManifestError> {
    ModuleComponent::from_identifier(&format!("{namespace}_{suffix}"))
        .map_err(|error| invalid("package.namespace", format!("`{namespace}_{suffix}` is not a valid development namespace: {error}")))
}

fn validate_package(raw: RawPackage) -> Result<PackageDecl, ManifestError> {
    let name = raw.name.ok_or(ManifestError::Missing("package.name"))?;
    ModuleComponent::from_kebab(&name).map_err(|error| invalid("package.name", format!("`{name}` is not a valid package name: {error}")))?;
    let namespace_text = raw.namespace.ok_or(ManifestError::Missing("package.namespace"))?;
    let namespace =
        ModuleComponent::from_identifier(&namespace_text).map_err(|error| invalid("package.namespace", format!("`{namespace_text}` is not a valid namespace: {error}")))?;
    if RESERVED_NAMESPACES.contains(&namespace.as_str()) {
        return Err(invalid("package.namespace", format!("`{namespace}` is a reserved import root")));
    }
    let version_text = raw.version.ok_or(ManifestError::Missing("package.version"))?;
    let version = Version::parse(&version_text).map_err(|error| invalid("package.version", format!("`{version_text}` is not a semantic version: {error}")))?;
    Ok(PackageDecl {
        name,
        namespace,
        version,
        default_run: raw.default_run,
    })
}

fn validate_lib(raw: RawLib, package: &PackageDecl) -> Result<ModuleComponent, ManifestError> {
    let root_text = raw.root.ok_or(ManifestError::Missing("lib.root"))?;
    let root = ModuleComponent::from_identifier(&root_text).map_err(|error| invalid("lib.root", format!("`{root_text}` is not a canonical namespace: {error}")))?;
    if root != package.namespace {
        return Err(invalid("lib.root", format!("the library root must be the package namespace `{}`", package.namespace)));
    }
    Ok(root)
}

fn validate_targets(table: &'static str, kind: TargetKind, raw: Vec<RawTarget>) -> Result<Vec<Target>, ManifestError> {
    let mut targets: Vec<Target> = Vec::with_capacity(raw.len());
    for raw in raw {
        let name = raw.name.ok_or(ManifestError::Missing(match kind {
            TargetKind::Bin => "bin.name",
            TargetKind::Test => "test.name",
            TargetKind::Example => "example.name",
            _ => "bench.name",
        }))?;
        if name.is_empty() {
            return Err(invalid(format!("{table}.name"), "a target name cannot be empty"));
        }
        let entry_text = raw.entry.ok_or(ManifestError::Missing(match kind {
            TargetKind::Bin => "bin.entry",
            TargetKind::Test => "test.entry",
            TargetKind::Example => "example.entry",
            _ => "bench.entry",
        }))?;
        let entry = ModuleIdentity::parse(&format!("{table}.entry"), &entry_text)?;
        if targets.iter().any(|existing| existing.name == name) {
            return Err(ManifestError::DuplicateTarget { kind, name });
        }
        targets.push(Target { name, entry });
    }
    Ok(targets)
}

fn validate_dependencies(table: &str, raw: BTreeMap<String, RawDependency>) -> Result<BTreeMap<ModuleComponent, DependencySpec>, ManifestError> {
    let mut resolved = BTreeMap::new();
    for (alias_text, dependency) in raw {
        let field = format!("{table}.{alias_text}");
        let alias =
            ModuleComponent::from_kebab(&alias_text).map_err(|error| invalid(&field, format!("`{alias_text}` is not a valid dependency alias: {error}")))?;
        if RESERVED_NAMESPACES.contains(&alias.as_str()) {
            return Err(invalid(&field, format!("`{alias}` is a reserved import root")));
        }
        let spec = match dependency {
            RawDependency::Requirement(requirement) => registry(&field, alias_text.clone(), &requirement)?,
            RawDependency::Table(RawDependencyTable { path: Some(path), version, package }) => {
                if version.is_some() || package.is_some() {
                    return Err(invalid(&field, "`path` cannot be combined with `version` or `package`: they are competing acquisition authorities"));
                }
                DependencySpec::Path { path: PathBuf::from(path) }
            }
            RawDependency::Table(RawDependencyTable { path: None, version, package }) => {
                let requirement = version.ok_or_else(|| invalid(&field, "a registry dependency needs a `version` requirement"))?;
                registry(&field, package.unwrap_or_else(|| alias_text.clone()), &requirement)?
            }
        };
        if resolved.insert(alias, spec).is_some() {
            return Err(invalid(&field, "duplicate dependency alias"));
        }
    }
    Ok(resolved)
}

fn registry(field: &str, package: String, requirement: &str) -> Result<DependencySpec, ManifestError> {
    ModuleComponent::from_kebab(&package).map_err(|error| invalid(field, format!("`{package}` is not a valid package name: {error}")))?;
    let requirement =
        VersionReq::parse(requirement).map_err(|error| invalid(field, format!("`{requirement}` is not a version requirement: {error}")))?;
    Ok(DependencySpec::Registry { package, requirement })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = r#"
[package]
name = "parse-tools"
namespace = "parse_tools"
version = "1.2.0"
default-run = "parse"

[lib]
root = "parse_tools"

[[bin]]
name = "parse"
entry = "parse_tools.cli"

[[bin]]
name = "parse-server"
entry = "parse_tools.server"

[[test]]
name = "parser"
entry = "parse_tools_tests.parser"

[dependencies]
text = "^1.0"
parser = { package = "parse", version = "^2.0" }
util = { path = "../util" }

[dev-dependencies]
test-support = "0.3"
"#;

    fn error(text: &str) -> ManifestError {
        Manifest::parse(text).expect_err("manifest must be rejected")
    }

    fn with_package(rest: &str) -> String {
        format!("[package]\nname = \"atlas\"\nnamespace = \"atlas\"\nversion = \"1.0.0\"\n{rest}")
    }

    #[test]
    fn parses_a_complete_manifest_keeping_name_and_namespace_apart() {
        let manifest = Manifest::parse(FULL).expect("valid manifest");
        assert_eq!(manifest.package.name, "parse-tools");
        assert_eq!(manifest.package.namespace.as_str(), "parse_tools");
        assert_eq!(manifest.bins.len(), 2);
        assert_eq!(manifest.package.default_run.as_deref(), Some("parse"));
        assert_eq!(manifest.dependencies.len(), 3);
        assert!(matches!(manifest.dependencies[&ModuleComponent::from_identifier("util").unwrap()], DependencySpec::Path { .. }));
        let parser = &manifest.dependencies[&ModuleComponent::from_identifier("parser").unwrap()];
        assert!(matches!(parser, DependencySpec::Registry { package, .. } if package == "parse"));
        assert_eq!(manifest.dev_dependencies.len(), 1);
    }

    #[test]
    fn rejects_structural_errors() {
        assert_eq!(error("[lib]\nroot = \"x\"\n"), ManifestError::Missing("[package]"));
        assert_eq!(error(&with_package("")), ManifestError::NoProductionTarget);
        assert!(matches!(error(&with_package("[lib]\nroot = \"atlas\"\n[lib]\nroot = \"atlas\"\n")), ManifestError::Syntax(_)));
        assert!(matches!(error(&with_package("bogus = 1\n[lib]\nroot = \"atlas\"\n")), ManifestError::Syntax(_)), "unknown fields are rejected");
        assert_eq!(
            error(&with_package("[[bin]]\nname = \"a\"\nentry = \"atlas.a\"\n[[bin]]\nname = \"a\"\nentry = \"atlas.b\"\n")),
            ManifestError::DuplicateTarget { kind: TargetKind::Bin, name: "a".into() }
        );
        assert_eq!(error(&with_package("[[bin]]\nname = \"a\"\n")), ManifestError::Missing("bin.entry"));
        assert_eq!(error(&with_package("[[bin]]\nentry = \"atlas.a\"\n")), ManifestError::Missing("bin.name"));
    }

    #[test]
    fn rejects_invalid_identities() {
        let package = |name: &str, namespace: &str, version: &str| format!("[package]\nname = \"{name}\"\nnamespace = \"{namespace}\"\nversion = \"{version}\"\n[lib]\nroot = \"{namespace}\"\n");
        assert!(matches!(error(&package("Bad_Name", "ok", "1.0.0")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&package("ok", "Not-Snake", "1.0.0")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&package("ok", "universe", "1.0.0")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&package("ok", "ok", "one")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&with_package("[[bin]]\nname = \"a\"\nentry = \"atlas..a\"\n")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&with_package("[lib]\nroot = \"other\"\n")), ManifestError::Invalid { .. }));
        assert!(
            matches!(error(&with_package("[[bin]]\nname = \"a\"\nentry = \"elsewhere.a\"\n")), ManifestError::Invalid { .. }),
            "binary entries live in the production module world"
        );
    }

    #[test]
    fn validates_default_run() {
        assert_eq!(
            error(&with_package("default-run = \"ghost\"\n[[bin]]\nname = \"a\"\nentry = \"atlas.a\"\n")),
            ManifestError::UnknownDefaultRun("ghost".into())
        );
        let tests_only = "[package]\nname = \"a\"\nnamespace = \"a\"\nversion = \"1.0.0\"\ndefault-run = \"t\"\n[lib]\nroot = \"a\"\n[[test]]\nname = \"t\"\nentry = \"a_tests.t\"\n";
        assert_eq!(error(tests_only), ManifestError::UnknownDefaultRun("t".into()), "default-run cannot select a test");
    }

    #[test]
    fn development_targets_must_live_in_their_own_module_world() {
        let manifest = |kind: &str, entry: &str| {
            format!("[package]\nname = \"a\"\nnamespace = \"a\"\nversion = \"1.0.0\"\n[lib]\nroot = \"a\"\n[[{kind}]]\nname = \"t\"\nentry = \"{entry}\"\n")
        };
        for (kind, world) in [("test", "a_tests"), ("example", "a_examples"), ("bench", "a_benches")] {
            assert!(Manifest::parse(&manifest(kind, &format!("{world}.t"))).is_ok(), "{kind} accepts `{world}`");
            for wrong in ["a.t", "a_other.t"] {
                assert!(matches!(error(&manifest(kind, wrong)), ManifestError::Invalid { .. }), "{kind} rejects `{wrong}`");
            }
        }
        assert!(matches!(error(&manifest("test", "a_examples.t")), ManifestError::Invalid { .. }), "a test is not an example");
    }

    #[test]
    fn rejects_dependency_conflicts() {
        let manifest = |dependencies: &str| with_package(&format!("[lib]\nroot = \"atlas\"\n{dependencies}"));
        assert!(matches!(error(&manifest("[dependencies]\nx = { path = \"../x\", version = \"1\" }\n")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&manifest("[dependencies]\nx = { path = \"../x\", package = \"y\" }\n")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&manifest("[dependencies]\nx = { package = \"y\" }\n")), ManifestError::Invalid { .. }), "registry needs a version");
        assert!(matches!(error(&manifest("[dependencies]\nx = \"not a requirement\"\n")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&manifest("[dependencies]\nuniverse = \"1\"\n")), ManifestError::Invalid { .. }));
        assert_eq!(error(&manifest("[dependencies]\nx = \"1\"\n[dev-dependencies]\nx = \"1\"\n")), ManifestError::AmbiguousDependency("x".into()));
        assert!(matches!(error(&manifest("[dependencies]\nx_y = \"1\"\n")), ManifestError::Invalid { .. }), "physical aliases are kebab-case");
    }
}
