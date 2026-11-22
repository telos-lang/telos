//! `Archon.toml`: the package manifest, strictly parsed and validated.
//!
//! One schema serves both Archon (dependency resolution, target selection,
//! builds) and the compiler-side project loader (LSP, `telos` CLI, tests).
//! Parsing rejects unknown fields and conflicting declarations instead of
//! normalizing them, and keeps the package name (a registry identity) apart
//! from the module namespace (a compiler identity).
//!
//! A manifest declares one production module world (the package namespace,
//! sourced from `src/`) and up to three development worlds (`[tests]`,
//! `[examples]`, `[benches]`), each with its own declared namespace and source
//! directory. [`Manifest::world_view`] projects one world into the
//! [`ValidatedProjectManifest`] the project loader consumes.
//!
//! Physical names (package names, dependency aliases) may be spelled any way
//! that normalizes to an identifier: see [`ModuleComponent::from_physical`].

use crate::error::ProjectError;
use crate::identity::{ModuleComponent, ModulePath};
use semver::{Version, VersionReq};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::path::{Component, Path, PathBuf};
use telos_common::identity::BUILTIN_UNIVERSE;
use thiserror::Error;

/// File name of a package manifest.
pub const MANIFEST_FILE_NAME: &str = "Archon.toml";

/// Directory below a package root that holds its production sources.
pub const SOURCE_DIRECTORY: &str = "src";

/// Namespaces that name compiler-owned import roots.
const RESERVED_NAMESPACES: [&str; 3] = ["core", "universe", "std"];

/// Authority level under which a manifest is parsed and validated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ManifestAuthority {
    /// Normal package. Reserved namespaces (`core`, `universe`, `std`) are strictly rejected.
    #[default]
    Ordinary,
    /// Compiler-owned built-in package authorized by compiler/toolchain infrastructure.
    /// Only matching `BUILTIN_UNIVERSE` identity may claim `namespace = "universe"`.
    CompilerBuiltin,
}

/// Why a manifest is not a valid package declaration.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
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
    /// Development targets are declared without the table naming their module world.
    #[error("`[[{target}]]` targets need a `[{table}]` table declaring their module world namespace")]
    MissingDevelopmentWorld {
        /// The target array (`test`, `example`, `bench`).
        target: &'static str,
        /// The missing world table (`tests`, `examples`, `benches`).
        table: &'static str,
    },
    /// Multi-package workspaces are reserved and not yet supported.
    #[error("multi-package `[workspace]` is not yet supported")]
    WorkspaceNotYetSupported,
    /// An explicit and inferred integration target share one normalized identity.
    #[error("explicit and inferred test targets collide at `{name}`")]
    TestTargetCollision { name: String },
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

impl TargetKind {
    /// The development world a target of this kind belongs to, if any.
    pub const fn development_kind(self) -> Option<DevelopmentKind> {
        match self {
            Self::Test => Some(DevelopmentKind::Tests),
            Self::Example => Some(DevelopmentKind::Examples),
            Self::Bench => Some(DevelopmentKind::Benches),
            Self::Lib | Self::Bin => None,
        }
    }
}

impl fmt::Display for TargetKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Lib => "lib",
            Self::Bin => "bin",
            Self::Test => "test",
            Self::Example => "example",
            Self::Bench => "bench",
        })
    }
}

/// Kinds of development module worlds.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DevelopmentKind {
    /// `[tests]`, holding `[[test]]` targets.
    Tests,
    /// `[examples]`, holding `[[example]]` targets.
    Examples,
    /// `[benches]`, holding `[[bench]]` targets.
    Benches,
}

impl DevelopmentKind {
    /// Every development kind, in manifest order.
    pub const ALL: [Self; 3] = [Self::Tests, Self::Examples, Self::Benches];

    /// The manifest table declaring this world.
    pub const fn table(self) -> &'static str {
        match self {
            Self::Tests => "tests",
            Self::Examples => "examples",
            Self::Benches => "benches",
        }
    }

    /// The target kind whose targets live in this world.
    pub const fn target_kind(self) -> TargetKind {
        match self {
            Self::Tests => TargetKind::Test,
            Self::Examples => TargetKind::Example,
            Self::Benches => TargetKind::Bench,
        }
    }

    /// Source directory used when the world table omits `path`.
    pub const fn default_path(self) -> &'static str {
        self.table()
    }
}

/// One module world of a package: the production world or a development world.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum World {
    /// The package namespace, sourced from `src/`.
    Production,
    /// A declared development world.
    Development(DevelopmentKind),
}

/// A canonical module identity such as `atlas.server`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleIdentity(Vec<ModuleComponent>);

impl ModuleIdentity {
    pub(crate) fn from_components(components: Vec<ModuleComponent>) -> Self {
        Self(components)
    }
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

impl fmt::Display for ModuleIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for component in &self.0 {
            if !first {
                formatter.write_str(".")?;
            }
            first = false;
            formatter.write_str(component.as_str())?;
        }
        Ok(())
    }
}

/// A package name: written in any spelling that normalizes to an identifier.
///
/// Identity is the normalized form, so `parse-tools`, `parse_tools`, and
/// `ParseTools` are one package. The spelling is kept for display only.
#[derive(Clone, Debug)]
pub struct PackageName {
    spelling: Box<str>,
    identity: ModuleComponent,
}

impl PackageName {
    /// Validates and normalizes a package name.
    ///
    /// # Errors
    ///
    /// Fails when the spelling cannot be turned into an identifier.
    pub fn parse(spelling: &str) -> Result<Self, crate::error::InvalidModuleNameError> {
        Ok(Self {
            spelling: spelling.into(),
            identity: ModuleComponent::from_physical(spelling)?,
        })
    }

    /// Convenience constructor for valid package name spellings.
    pub fn new(spelling: &str) -> Self {
        Self::parse(spelling).unwrap_or_else(|_| Self {
            spelling: spelling.into(),
            identity: ModuleComponent::from_physical(spelling).unwrap_or_else(|_| ModuleComponent::from_identifier("pkg").unwrap()),
        })
    }

    /// The name as written.
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// The normalized identity, as a component.
    pub fn identity(&self) -> &ModuleComponent {
        &self.identity
    }

    /// The normalized identity, as text: the form compilers and registries compare.
    pub fn as_str(&self) -> &str {
        self.identity.as_str()
    }
}

impl PartialEq for PackageName {
    fn eq(&self, other: &Self) -> bool {
        self.identity == other.identity
    }
}

impl Eq for PackageName {}

impl Hash for PackageName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.identity.hash(state);
    }
}

impl PartialOrd for PackageName {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PackageName {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.identity.cmp(&other.identity)
    }
}

impl fmt::Display for PackageName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.spelling)
    }
}

impl serde::Serialize for PackageName {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.spelling)
    }
}

impl<'de> serde::Deserialize<'de> for PackageName {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// Descriptive `[package]` fields; none of them affect resolution.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PackageMetadata {
    /// `authors`.
    pub authors: Vec<String>,
    /// `description`.
    pub description: Option<String>,
    /// `license`.
    pub license: Option<String>,
    /// `homepage`.
    pub homepage: Option<String>,
    /// `repository`.
    pub repository: Option<String>,
}

/// `[package]`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDecl {
    /// Registry/package-manager name.
    pub name: PackageName,
    /// Canonical module namespace.
    pub namespace: ModuleComponent,
    /// Release version.
    pub version: Version,
    /// Binary selected by a bare `archon run`.
    pub default_run: Option<String>,
    /// Whether conventional integration-test roots are inferred.
    pub autotests: bool,
    /// Descriptive fields.
    pub metadata: PackageMetadata,
}

/// `[tests]`, `[examples]`, or `[benches]`: one development module world.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevelopmentWorld {
    /// Root namespace of the world's modules (for example `parse_tests`).
    pub namespace: ModuleComponent,
    /// Source directory, relative to the package root.
    pub path: PathBuf,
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
        package: PackageName,
        /// Requested versions.
        requirement: VersionReq,
    },
}

/// A declared dependency entry preserving the raw written key and byte span.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencyEntry {
    /// Raw TOML key as written in `Archon.toml` (e.g., `"parse-tools"`).
    pub raw_key: Box<str>,
    /// Normalized module root imported by Telos source (`parse_tools`).
    pub binding: ModuleComponent,
    /// Path or Registry specification.
    pub spec: DependencySpec,
    /// Byte span of the entry in `Archon.toml` for diagnostics.
    pub span: Option<std::ops::Range<usize>>,
}

/// A member or exclusion pattern in `[workspace]`, preserving raw string and source span.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceMemberPattern {
    /// Raw member/exclude pattern as written (e.g. `"packages/*"` or `"packages/slotmap"`).
    pub raw: Box<str>,
    /// Byte span of the pattern in `Archon.toml` for diagnostics.
    pub span: Option<std::ops::Range<usize>>,
}

impl WorkspaceMemberPattern {
    /// Creates a pattern without a source span.
    pub fn new(raw: impl Into<Box<str>>) -> Self {
        Self { raw: raw.into(), span: None }
    }

    /// Returns the raw pattern string.
    pub fn as_str(&self) -> &str {
        &self.raw
    }
}

/// A validated virtual `[workspace]` manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceManifest {
    /// Positive member path/glob declarations.
    pub members: Vec<WorkspaceMemberPattern>,
    /// Paths subtracted from `members` expansion.
    pub exclude: Vec<WorkspaceMemberPattern>,
    /// Default member package identities for bare set commands at the workspace root.
    pub default_members: Vec<PackageName>,
    /// Default member entries preserving byte spans for diagnostics.
    pub default_member_spans: Vec<(PackageName, Option<std::ops::Range<usize>>)>,
}

/// Top-level `Archon.toml` document: either a package manifest or a virtual workspace manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArchonDocument {
    /// A package manifest (`[package]`).
    Package(Manifest),
    /// A virtual workspace manifest (`[workspace]`).
    Workspace(WorkspaceManifest),
}

/// Whether a dependency requirement is normal (`[dependencies]`) or development (`[dev-dependencies]`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
pub enum DependencyKind {
    /// Normal production dependency (`[dependencies]`).
    Normal,
    /// Development-only dependency (`[dev-dependencies]`).
    Dev,
}

/// Normalized dependency acquisition authority for resolution fingerprinting.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NormalizedRequirementSource {
    /// Mutable local path dependency.
    Path {
        /// Path as written (or canonicalized relative/absolute coordinate).
        path: PathBuf,
    },
    /// Registry release dependency.
    Registry {
        /// Normalized registry package identity.
        package: PackageName,
        /// Version requirement.
        requirement: VersionReq,
    },
}

/// A single normalized dependency requirement in a [`ManifestResolutionDescriptor`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NormalizedRequirement {
    /// Normalized import alias.
    pub alias: ModuleComponent,
    /// Normal or Dev dependency kind.
    pub kind: DependencyKind,
    /// Acquisition authority.
    pub source: NormalizedRequirementSource,
}

/// Resolution-relevant semantic projection of a package [`Manifest`].
///
/// Excludes comments, formatting, target lists, and descriptive metadata (`authors`,
/// `description`, `license`, `homepage`, `repository`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestResolutionDescriptor {
    /// Normalized package identity.
    pub package: PackageName,
    /// Canonical production module namespace.
    pub namespace: ModuleComponent,
    /// Package semantic version.
    pub version: Version,
    /// Sorted normal dependencies.
    pub dependencies: Box<[NormalizedRequirement]>,
    /// Sorted development dependencies.
    pub dev_dependencies: Box<[NormalizedRequirement]>,
}

/// Domain-separated BLAKE3 digest (`blake3:<hex>`) of resolution-relevant manifest inputs.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
pub struct ManifestResolutionDigest(pub String);

impl ManifestResolutionDigest {
    const DOMAIN_PACKAGE: &'static [u8] = b"telos.archon.manifest-resolution.v1\0";
    const DOMAIN_WORKSPACE: &'static [u8] = b"telos.archon.workspace-resolution.v1\0";

    /// Returns the `blake3:<hex>` string representation.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Computes the resolution digest for a package [`ManifestResolutionDescriptor`].
    pub fn from_descriptor(desc: &ManifestResolutionDescriptor) -> Self {
        let mut hasher = blake3::Hasher::new();
        hasher.update(Self::DOMAIN_PACKAGE);
        hash_str(&mut hasher, desc.package.as_str());
        hash_str(&mut hasher, desc.namespace.as_str());
        hash_str(&mut hasher, &desc.version.to_string());
        hash_requirements(&mut hasher, &desc.dependencies);
        hash_requirements(&mut hasher, &desc.dev_dependencies);
        Self(format!("blake3:{}", hasher.finalize().to_hex()))
    }

    /// Computes the composite workspace resolution digest over sorted `(relative_member_path, member_digest)` pairs
    /// and any resolved external path package `(lock_source, digest)` pairs.
    pub fn for_workspace<'a>(
        members: impl IntoIterator<Item = (&'a str, &'a ManifestResolutionDigest)>,
        external_paths: impl IntoIterator<Item = (&'a str, &'a ManifestResolutionDigest)>,
    ) -> Self {
        let mut sorted_members: Vec<(&str, &str)> = members.into_iter().map(|(p, d)| (p, d.as_str())).collect();
        sorted_members.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(b.1)));

        let mut sorted_ext: Vec<(&str, &str)> = external_paths.into_iter().map(|(p, d)| (p, d.as_str())).collect();
        sorted_ext.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(b.1)));

        let mut hasher = blake3::Hasher::new();
        hasher.update(Self::DOMAIN_WORKSPACE);
        hasher.update(&(sorted_members.len() as u64).to_le_bytes());
        for (rel_path, digest) in sorted_members {
            hash_str(&mut hasher, rel_path);
            hash_str(&mut hasher, digest);
        }
        hasher.update(&(sorted_ext.len() as u64).to_le_bytes());
        for (source, digest) in sorted_ext {
            hash_str(&mut hasher, source);
            hash_str(&mut hasher, digest);
        }
        Self(format!("blake3:{}", hasher.finalize().to_hex()))
    }
}

impl fmt::Display for ManifestResolutionDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn hash_str(hasher: &mut blake3::Hasher, s: &str) {
    hasher.update(&(s.len() as u64).to_le_bytes());
    hasher.update(s.as_bytes());
}

fn hash_requirements(hasher: &mut blake3::Hasher, reqs: &[NormalizedRequirement]) {
    hasher.update(&(reqs.len() as u64).to_le_bytes());
    for req in reqs {
        hash_str(hasher, req.alias.as_str());
        match req.kind {
            DependencyKind::Normal => {
                hasher.update(&[0u8]);
            }
            DependencyKind::Dev => {
                hasher.update(&[1u8]);
            }
        }
        match &req.source {
            NormalizedRequirementSource::Path { path } => {
                hasher.update(&[0u8]);
                let normalized_path = path.to_string_lossy().replace('\\', "/");
                hash_str(hasher, &normalized_path);
            }
            NormalizedRequirementSource::Registry { package, requirement } => {
                hasher.update(&[1u8]);
                hash_str(hasher, package.as_str());
                hash_str(hasher, &requirement.to_string());
            }
        }
    }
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
    /// Declared development worlds.
    pub development_worlds: BTreeMap<DevelopmentKind, DevelopmentWorld>,
    /// `[dependencies]` keyed by import alias.
    pub dependencies: BTreeMap<ModuleComponent, DependencySpec>,
    /// `[dev-dependencies]` keyed by import alias.
    pub dev_dependencies: BTreeMap<ModuleComponent, DependencySpec>,
    /// Raw `[dependencies]` entries preserving spelling and source span.
    pub dependency_entries: Vec<DependencyEntry>,
    /// Raw `[dev-dependencies]` entries preserving spelling and source span.
    pub dev_dependency_entries: Vec<DependencyEntry>,
}

impl Manifest {
    /// Declared production dependency entries preserving written alias and source span.
    pub fn dependency_entries(&self) -> &[DependencyEntry] {
        &self.dependency_entries
    }

    /// Declared development dependency entries preserving written alias and source span.
    pub fn dev_dependency_entries(&self) -> &[DependencyEntry] {
        &self.dev_dependency_entries
    }

    /// Projects this manifest into a canonical [`ManifestResolutionDescriptor`].
    pub fn resolution_descriptor(&self) -> ManifestResolutionDescriptor {
        let project_reqs = |deps: &BTreeMap<ModuleComponent, DependencySpec>, kind: DependencyKind| -> Box<[NormalizedRequirement]> {
            deps.iter()
                .map(|(alias, spec)| {
                    let source = match spec {
                        DependencySpec::Path { path } => NormalizedRequirementSource::Path { path: path.clone() },
                        DependencySpec::Registry { package, requirement } => NormalizedRequirementSource::Registry {
                            package: package.clone(),
                            requirement: requirement.clone(),
                        },
                    };
                    NormalizedRequirement {
                        alias: alias.clone(),
                        kind,
                        source,
                    }
                })
                .collect::<Vec<_>>()
                .into_boxed_slice()
        };
        ManifestResolutionDescriptor {
            package: self.package.name.clone(),
            namespace: self.package.namespace.clone(),
            version: self.package.version.clone(),
            dependencies: project_reqs(&self.dependencies, DependencyKind::Normal),
            dev_dependencies: project_reqs(&self.dev_dependencies, DependencyKind::Dev),
        }
    }

    /// Computes the domain-separated resolution digest for this package manifest.
    pub fn resolution_digest(&self) -> ManifestResolutionDigest {
        ManifestResolutionDigest::from_descriptor(&self.resolution_descriptor())
    }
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
    tests: Option<RawWorld>,
    examples: Option<RawWorld>,
    benches: Option<RawWorld>,
    #[serde(default)]
    dependencies: BTreeMap<String, toml::Spanned<RawDependency>>,
    #[serde(default, rename = "dev-dependencies")]
    dev_dependencies: BTreeMap<String, toml::Spanned<RawDependency>>,
    workspace: Option<RawWorkspace>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWorkspace {
    members: Option<Vec<toml::Spanned<String>>>,
    #[serde(default)]
    exclude: Vec<toml::Spanned<String>>,
    #[serde(default, rename = "default-members")]
    default_members: Vec<toml::Spanned<String>>,
}

impl RawManifest {
    fn has_any_package_fields(&self) -> bool {
        self.package.is_some()
            || self.lib.is_some()
            || !self.bin.is_empty()
            || !self.test.is_empty()
            || !self.example.is_empty()
            || !self.bench.is_empty()
            || self.tests.is_some()
            || self.examples.is_some()
            || self.benches.is_some()
            || !self.dependencies.is_empty()
            || !self.dev_dependencies.is_empty()
    }
}

fn validate_workspace(raw: RawWorkspace) -> Result<WorkspaceManifest, ManifestError> {
    let raw_members = raw.members.ok_or(ManifestError::Missing("workspace.members"))?;
    let mut members = Vec::with_capacity(raw_members.len());
    for spanned in raw_members {
        let span = spanned.span();
        let value = spanned.into_inner();
        if value.trim().is_empty() {
            return Err(invalid("workspace.members", "member pattern cannot be empty"));
        }
        members.push(WorkspaceMemberPattern {
            raw: value.into_boxed_str(),
            span: Some(span),
        });
    }

    let mut exclude = Vec::with_capacity(raw.exclude.len());
    for spanned in raw.exclude {
        let span = spanned.span();
        let value = spanned.into_inner();
        if value.trim().is_empty() {
            return Err(invalid("workspace.exclude", "exclude pattern cannot be empty"));
        }
        exclude.push(WorkspaceMemberPattern {
            raw: value.into_boxed_str(),
            span: Some(span),
        });
    }

    let mut default_members = Vec::with_capacity(raw.default_members.len());
    let mut default_member_spans = Vec::with_capacity(raw.default_members.len());
    for spanned in raw.default_members {
        let span = spanned.span();
        let text = spanned.into_inner();
        let pkg = PackageName::parse(&text).map_err(|error| invalid("workspace.default-members", format!("`{text}` is not a valid package name: {error}")))?;
        if default_members.contains(&pkg) {
            return Err(invalid(
                "workspace.default-members",
                format!("duplicate default member `{text}` (normalized `{}`)", pkg.as_str()),
            ));
        }
        default_members.push(pkg.clone());
        default_member_spans.push((pkg, Some(span)));
    }

    Ok(WorkspaceManifest {
        members,
        exclude,
        default_members,
        default_member_spans,
    })
}

impl WorkspaceManifest {
    /// Parses and validates a virtual `[workspace]` manifest from `text`.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        match ArchonDocument::parse(text)? {
            ArchonDocument::Workspace(ws) => Ok(ws),
            ArchonDocument::Package(_) => Err(ManifestError::Missing("[workspace]")),
        }
    }

    /// Reads and validates the virtual `[workspace]` manifest at `path`.
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|error| ProjectError::InvalidProjectManifest(format!("Failed to read {}: {error}", path.display())))?;
        Self::parse(&text).map_err(|error| ProjectError::InvalidProjectManifest(format!("{}: {error}", path.display())))
    }
}

impl ArchonDocument {
    /// Parses and validates `text` as either a `[package]` or a `[workspace]` document under ordinary authority.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        Self::parse_with_authority(text, ManifestAuthority::Ordinary)
    }

    /// Parses and validates `text` as either a `[package]` or a `[workspace]` document under `authority`.
    pub fn parse_with_authority(text: &str, authority: ManifestAuthority) -> Result<Self, ManifestError> {
        let raw: RawManifest = toml::from_str(text).map_err(|error| ManifestError::Syntax(error.message().to_owned()))?;
        let has_pkg_fields = raw.has_any_package_fields();
        if let Some(raw_ws) = raw.workspace {
            if has_pkg_fields {
                return Err(invalid(
                    "workspace",
                    "virtual `[workspace]` manifests cannot declare `[package]` or package tables in V1",
                ));
            }
            return Ok(Self::Workspace(validate_workspace(raw_ws)?));
        }
        Manifest::from_raw(raw, authority).map(Self::Package)
    }

    /// Reads and validates the document at `path` under path-derived authority.
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let path = path.as_ref();
        Self::load_file_with_authority(path, manifest_authority_for(path))
    }

    /// Reads and validates the document at `path` under the specified [`ManifestAuthority`].
    pub fn load_file_with_authority(path: impl AsRef<Path>, authority: ManifestAuthority) -> Result<Self, ProjectError> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|error| ProjectError::InvalidProjectManifest(format!("Failed to read {}: {error}", path.display())))?;
        Self::parse_with_authority(&text, authority).map_err(|error| ProjectError::InvalidProjectManifest(format!("{}: {error}", path.display())))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPackage {
    name: Option<String>,
    namespace: Option<String>,
    version: Option<String>,
    #[serde(rename = "default-run")]
    default_run: Option<String>,
    #[serde(default = "default_true")]
    autotests: bool,
    #[serde(default)]
    authors: Vec<String>,
    description: Option<String>,
    license: Option<String>,
    homepage: Option<String>,
    repository: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLib {
    root: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWorld {
    namespace: Option<String>,
    path: Option<String>,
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
    /// Parses and validates manifest `text` under ordinary package authority.
    ///
    /// # Errors
    ///
    /// Returns the first violated rule, naming the manifest field.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        Self::parse_with_authority(text, ManifestAuthority::Ordinary)
    }

    /// Parses and validates manifest `text` under the specified [`ManifestAuthority`].
    ///
    /// When `authority` is [`ManifestAuthority::CompilerBuiltin`], the canonical
    /// `universe` package identity matching [`BUILTIN_UNIVERSE`] is authorized
    /// to claim the reserved `universe` namespace.
    ///
    /// # Errors
    ///
    /// Returns the first violated rule, naming the manifest field.
    pub fn parse_with_authority(text: &str, authority: ManifestAuthority) -> Result<Self, ManifestError> {
        let raw: RawManifest = toml::from_str(text).map_err(|error| ManifestError::Syntax(error.message().to_owned()))?;
        if raw.workspace.is_some() {
            if raw.has_any_package_fields() {
                return Err(invalid(
                    "workspace",
                    "virtual `[workspace]` manifests cannot declare `[package]` or package tables in V1",
                ));
            }
            return Err(invalid(
                "workspace",
                "expected a package manifest (`[package]`), found a virtual `[workspace]` manifest",
            ));
        }
        Self::from_raw(raw, authority)
    }

    fn from_raw(raw: RawManifest, authority: ManifestAuthority) -> Result<Self, ManifestError> {
        let package = validate_package(raw.package.ok_or(ManifestError::Missing("[package]"))?, authority)?;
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
        let (dependencies, dependency_entries) = validate_dependencies("dependencies", raw.dependencies, &package)?;
        let (dev_dependencies, dev_dependency_entries) = validate_dependencies("dev-dependencies", raw.dev_dependencies, &package)?;
        if let Some(alias) = dependencies.keys().find(|alias| dev_dependencies.contains_key(*alias)) {
            return Err(ManifestError::AmbiguousDependency(alias.to_string()));
        }
        let mut development_worlds = BTreeMap::new();
        for (kind, raw_world) in [
            (DevelopmentKind::Tests, raw.tests),
            (DevelopmentKind::Examples, raw.examples),
            (DevelopmentKind::Benches, raw.benches),
        ] {
            if let Some(raw_world) = raw_world {
                let world = validate_world(kind, raw_world, &package, &development_worlds, &dependencies, &dev_dependencies)?;
                development_worlds.insert(kind, world);
            }
        }
        for (kind, targets) in [
            (DevelopmentKind::Tests, &tests),
            (DevelopmentKind::Examples, &examples),
            (DevelopmentKind::Benches, &benches),
        ] {
            let target = kind.target_kind();
            let Some(world) = development_worlds.get(&kind) else {
                if !targets.is_empty() {
                    return Err(ManifestError::MissingDevelopmentWorld {
                        target: match target {
                            TargetKind::Test => "test",
                            TargetKind::Example => "example",
                            _ => "bench",
                        },
                        table: kind.table(),
                    });
                }
                continue;
            };
            for declared in targets {
                if declared.entry.namespace() != &world.namespace {
                    return Err(invalid(
                        format!("{target} `{}` entry", declared.name),
                        format!(
                            "a {target} target belongs to the development module world `{}`, not `{}`",
                            world.namespace,
                            declared.entry.namespace()
                        ),
                    ));
                }
            }
        }
        if let Some(default_run) = &package.default_run
            && !bins.iter().any(|bin| &bin.name == default_run)
        {
            return Err(ManifestError::UnknownDefaultRun(default_run.clone()));
        }
        Ok(Self {
            package,
            lib,
            bins,
            tests,
            examples,
            benches,
            development_worlds,
            dependencies,
            dev_dependencies,
            dependency_entries,
            dev_dependency_entries,
        })
    }

    /// Reads and validates the manifest at `path` under ordinary package authority.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read or is not a valid manifest.
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let path = path.as_ref();
        Self::load_file_with_authority(path, manifest_authority_for(path))
    }

    /// Reads and validates the manifest at `path` under the specified [`ManifestAuthority`].
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read or is not a valid manifest.
    pub fn load_file_with_authority(path: impl AsRef<Path>, authority: ManifestAuthority) -> Result<Self, ProjectError> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|error| ProjectError::InvalidProjectManifest(format!("Failed to read {}: {error}", path.display())))?;
        Self::parse_with_authority(&text, authority).map_err(|error| ProjectError::InvalidProjectManifest(format!("{}: {error}", path.display())))
    }

    /// The declared targets of one named kind.
    pub fn targets(&self, kind: TargetKind) -> &[Target] {
        match kind {
            TargetKind::Bin => &self.bins,
            TargetKind::Test => &self.tests,
            TargetKind::Example => &self.examples,
            TargetKind::Bench => &self.benches,
            TargetKind::Lib => &[],
        }
    }

    /// The development world of `kind`, if declared.
    pub fn development_world(&self, kind: DevelopmentKind) -> Option<&DevelopmentWorld> {
        self.development_worlds.get(&kind)
    }

    /// Source directory of `world`, relative to the package root.
    ///
    /// Returns `None` for an undeclared development world.
    pub fn source_directory(&self, world: World) -> Option<&Path> {
        match world {
            World::Production => Some(Path::new(SOURCE_DIRECTORY)),
            World::Development(DevelopmentKind::Tests) => self
                .development_world(DevelopmentKind::Tests)
                .map(|world| world.path.as_path())
                .or(Some(Path::new("tests"))),
            World::Development(kind) => self.development_world(kind).map(|world| world.path.as_path()),
        }
    }

    /// The binary a bare run selects: `default-run`, else the only binary.
    pub fn run_binary(&self) -> Option<&Target> {
        match &self.package.default_run {
            Some(name) => self.bins.iter().find(|bin| &bin.name == name),
            None => match self.bins.as_slice() {
                [only] => Some(only),
                _ => None,
            },
        }
    }

    /// Projects one module world into the view the project loader consumes.
    ///
    /// A development world is named for its namespace (so it never shares a
    /// package identity with the production world), sees the production
    /// dependencies plus the development dependencies, and imports the
    /// package's own library under the package namespace as a path dependency
    /// on the manifest directory.
    ///
    /// Returns `None` for an undeclared development world.
    pub fn world_view(&self, world: World) -> Option<ValidatedProjectManifest> {
        let package = &self.package;
        let declared = |dependencies: &BTreeMap<ModuleComponent, DependencySpec>| {
            dependencies
                .iter()
                .map(|(alias, spec)| (alias.clone(), (alias.to_string(), spec.clone())))
                .collect::<BTreeMap<_, _>>()
        };
        let default_entry = package
            .default_run
            .as_ref()
            .and_then(|name| self.bins.iter().find(|bin| &bin.name == name))
            .map(|bin| bin.entry.to_string());
        let (name, raw_name, namespace, entry, dependencies, default_entry) = match world {
            World::Production => (
                package.name.as_str().to_owned(),
                package.name.spelling().to_owned(),
                package.namespace.clone(),
                self.run_binary().map(|bin| bin.entry.to_string()),
                declared(&self.dependencies),
                default_entry,
            ),
            World::Development(kind) => {
                let effective_tests = (kind == DevelopmentKind::Tests).then(|| self.effective_tests_world().ok()?).flatten();
                let (development_namespace, _development_path) = if let Some(development) = self.development_world(kind) {
                    (development.namespace.clone(), development.path.clone())
                } else if let Some(effective) = effective_tests {
                    (effective.namespace, effective.path)
                } else {
                    return None;
                };
                let mut dependencies = declared(&self.dependencies);
                dependencies.extend(declared(&self.dev_dependencies));
                if self.lib.is_some() {
                    dependencies.insert(
                        package.namespace.clone(),
                        (package.namespace.to_string(), DependencySpec::Path { path: PathBuf::from(".") }),
                    );
                }
                let entry = match self.targets(kind.target_kind()) {
                    [only] => Some(only.entry.to_string()),
                    _ => None,
                };
                (
                    development_namespace.to_string(),
                    development_namespace.to_string(),
                    development_namespace.clone(),
                    entry,
                    dependencies,
                    None,
                )
            }
        };
        Some(ValidatedProjectManifest {
            name,
            raw_name,
            namespace,
            world,
            version: Some(package.version.to_string()),
            authors: package.metadata.authors.clone(),
            description: package.metadata.description.clone(),
            license: package.metadata.license.clone(),
            homepage: package.metadata.homepage.clone(),
            repository: package.metadata.repository.clone(),
            source: match world {
                World::Production => PathBuf::from(SOURCE_DIRECTORY),
                World::Development(DevelopmentKind::Tests) => self.effective_tests_world().ok()??.path,
                World::Development(kind) => self.source_directory(World::Development(kind))?.to_path_buf(),
            },
            entry,
            default_entry,
            dependencies,
        })
    }
}

/// Returns the authority under which the manifest at `path` is validated.
///
/// Only the manifest of the compiler's own Universe source root is
/// [`ManifestAuthority::CompilerBuiltin`]. The root is compiler configuration,
/// so a copy of the Universe package at any other location stays ordinary and
/// cannot claim the reserved `universe` namespace.
pub fn manifest_authority_for(path: &Path) -> ManifestAuthority {
    let Some(builtin_root) = crate::builtin::universe_source_root().parent().and_then(|package| package.canonicalize().ok()) else {
        return ManifestAuthority::Ordinary;
    };
    match path.canonicalize() {
        Ok(canonical) if canonical == builtin_root.join(MANIFEST_FILE_NAME) => ManifestAuthority::CompilerBuiltin,
        _ => ManifestAuthority::Ordinary,
    }
}

fn validate_package(raw: RawPackage, authority: ManifestAuthority) -> Result<PackageDecl, ManifestError> {
    let name_text = raw.name.ok_or(ManifestError::Missing("package.name"))?;
    let name = PackageName::parse(&name_text).map_err(|error| invalid("package.name", format!("`{name_text}` is not a valid package name: {error}")))?;
    let namespace_text = raw.namespace.ok_or(ManifestError::Missing("package.namespace"))?;
    let version_text = raw.version.ok_or(ManifestError::Missing("package.version"))?;
    let version = Version::parse(&version_text).map_err(|error| invalid("package.version", format!("`{version_text}` is not a semantic version: {error}")))?;
    let is_authorized_builtin = authority == ManifestAuthority::CompilerBuiltin && BUILTIN_UNIVERSE.matches(&name_text, &namespace_text, &version_text);
    let namespace = validate_namespace("package.namespace", &namespace_text, is_authorized_builtin)?;
    Ok(PackageDecl {
        name,
        namespace,
        version,
        default_run: raw.default_run,
        autotests: raw.autotests,
        metadata: PackageMetadata {
            authors: raw.authors,
            description: raw.description,
            license: raw.license,
            homepage: raw.homepage,
            repository: raw.repository,
        },
    })
}

fn validate_namespace(field: &str, text: &str, is_authorized_builtin: bool) -> Result<ModuleComponent, ManifestError> {
    let namespace = ModuleComponent::from_identifier(text).map_err(|error| invalid(field, format!("`{text}` is not a valid namespace: {error}")))?;
    if !is_authorized_builtin && RESERVED_NAMESPACES.contains(&namespace.as_str()) {
        return Err(invalid(field, format!("`{namespace}` is a reserved import root")));
    }
    Ok(namespace)
}

fn validate_lib(raw: RawLib, package: &PackageDecl) -> Result<ModuleComponent, ManifestError> {
    let Some(root_text) = raw.root else {
        return Ok(package.namespace.clone());
    };
    let root =
        ModuleComponent::from_identifier(&root_text).map_err(|error| invalid("lib.root", format!("`{root_text}` is not a canonical namespace: {error}")))?;
    if root != package.namespace {
        return Err(invalid(
            "lib.root",
            format!("the library root must be the package namespace `{}`", package.namespace),
        ));
    }
    Ok(root)
}

fn validate_world(
    kind: DevelopmentKind,
    raw: RawWorld,
    package: &PackageDecl,
    declared: &BTreeMap<DevelopmentKind, DevelopmentWorld>,
    dependencies: &BTreeMap<ModuleComponent, DependencySpec>,
    dev_dependencies: &BTreeMap<ModuleComponent, DependencySpec>,
) -> Result<DevelopmentWorld, ManifestError> {
    let table = kind.table();
    let namespace_field = format!("{table}.namespace");
    let namespace_text = raw.namespace.ok_or(ManifestError::Missing(match kind {
        DevelopmentKind::Tests => "tests.namespace",
        DevelopmentKind::Examples => "examples.namespace",
        DevelopmentKind::Benches => "benches.namespace",
    }))?;
    let namespace = validate_namespace(&namespace_field, &namespace_text, false)?;
    if namespace == package.namespace {
        return Err(invalid(&namespace_field, "a development world cannot share the production namespace"));
    }
    if dependencies.contains_key(&namespace) || dev_dependencies.contains_key(&namespace) {
        return Err(invalid(&namespace_field, format!("`{namespace}` is already a dependency alias")));
    }
    if let Some((other, _)) = declared.iter().find(|(_, world)| world.namespace == namespace) {
        return Err(invalid(
            &namespace_field,
            format!("`{namespace}` is already the `[{}]` namespace", other.table()),
        ));
    }
    let path_field = format!("{table}.path");
    let path = PathBuf::from(raw.path.as_deref().unwrap_or(kind.default_path()));
    if path.as_os_str().is_empty() || !path.components().all(|component| matches!(component, Component::Normal(_))) {
        return Err(invalid(
            &path_field,
            format!("`{}` must be a relative path below the package root", path.display()),
        ));
    }
    let production = Path::new(SOURCE_DIRECTORY);
    if path.starts_with(production) || production.starts_with(&path) {
        return Err(invalid(
            &path_field,
            format!("`{}` overlaps the production source directory `{SOURCE_DIRECTORY}`", path.display()),
        ));
    }
    if let Some((other, _)) = declared
        .iter()
        .find(|(_, world)| world.path.starts_with(&path) || path.starts_with(&world.path))
    {
        return Err(invalid(
            &path_field,
            format!("`{}` overlaps the `[{}]` source directory", path.display(), other.table()),
        ));
    }
    Ok(DevelopmentWorld { namespace, path })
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

fn validate_dependencies(
    table: &str,
    raw: BTreeMap<String, toml::Spanned<RawDependency>>,
    package: &PackageDecl,
) -> Result<(BTreeMap<ModuleComponent, DependencySpec>, Vec<DependencyEntry>), ManifestError> {
    let mut resolved: BTreeMap<ModuleComponent, DependencyEntry> = BTreeMap::new();
    for (alias_text, spanned_dep) in raw {
        let span = spanned_dep.span();
        let dependency = spanned_dep.into_inner();
        let field = format!("{table}.{alias_text}");
        let alias =
            ModuleComponent::from_physical(&alias_text).map_err(|error| invalid(&field, format!("`{alias_text}` is not a valid dependency alias: {error}")))?;
        if RESERVED_NAMESPACES.contains(&alias.as_str()) {
            return Err(invalid(&field, format!("`{alias}` is a reserved import root")));
        }
        if alias == package.namespace {
            return Err(invalid(&field, format!("`{alias}` collides with the package namespace")));
        }
        let spec = match dependency {
            RawDependency::Requirement(requirement) => registry(&field, &alias_text, &requirement)?,
            RawDependency::Table(RawDependencyTable {
                path: Some(path),
                version,
                package,
            }) => {
                if version.is_some() || package.is_some() {
                    return Err(invalid(
                        &field,
                        "`path` cannot be combined with `version` or `package`: they are competing acquisition authorities",
                    ));
                }
                DependencySpec::Path { path: PathBuf::from(path) }
            }
            RawDependency::Table(RawDependencyTable { path: None, version, package }) => {
                let requirement = version.ok_or_else(|| invalid(&field, "a registry dependency needs a `version` requirement"))?;
                registry(&field, package.as_deref().unwrap_or(&alias_text), &requirement)?
            }
        };
        if let Some(existing) = resolved.get(&alias) {
            return Err(invalid(
                &field,
                format!(
                    "duplicate dependency alias: `{alias_text}` and `{}` both normalize to `{alias}`",
                    existing.raw_key
                ),
            ));
        }
        resolved.insert(
            alias.clone(),
            DependencyEntry {
                raw_key: alias_text.into(),
                binding: alias,
                spec,
                span: Some(span),
            },
        );
    }
    let map = resolved.iter().map(|(alias, entry)| (alias.clone(), entry.spec.clone())).collect();
    let entries = resolved.into_values().collect();
    Ok((map, entries))
}

fn registry(field: &str, package: &str, requirement: &str) -> Result<DependencySpec, ManifestError> {
    let package = PackageName::parse(package).map_err(|error| invalid(field, format!("`{package}` is not a valid package name: {error}")))?;
    let requirement = VersionReq::parse(requirement).map_err(|error| invalid(field, format!("`{requirement}` is not a version requirement: {error}")))?;
    Ok(DependencySpec::Registry { package, requirement })
}

/// One module world of a validated manifest, as the project loader sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedProjectManifest {
    /// Normalized package identity (the world namespace for a development world).
    pub name: String,
    /// Package name as written (the world namespace for a development world).
    pub raw_name: String,
    /// Root namespace of the world.
    pub namespace: ModuleComponent,
    /// Which world of the manifest this view projects.
    pub world: World,
    /// Package version.
    pub version: Option<String>,
    /// `package.authors`.
    pub authors: Vec<String>,
    /// `package.description`.
    pub description: Option<String>,
    /// `package.license`.
    pub license: Option<String>,
    /// `package.homepage`.
    pub homepage: Option<String>,
    /// `package.repository`.
    pub repository: Option<String>,
    /// Source directory of the world, relative to the package root.
    pub source: PathBuf,
    /// Dotted entry module of the world's run target, when one is unambiguous.
    pub entry: Option<String>,
    /// Dotted entry module of the `default-run` binary, when declared.
    pub default_entry: Option<String>,
    /// Import alias to (alias text, acquisition) for every dependency the world sees.
    pub dependencies: BTreeMap<ModuleComponent, (String, DependencySpec)>,
}

/// Resolved dependency source location from an external dependency provider.
#[derive(Debug, Clone)]
pub struct ResolvedDependencySource {
    /// The resolved package's `Archon.toml`.
    pub manifest_path: PathBuf,
}

/// Package acquisition / registry resolution boundary.
pub trait DependencyProvider {
    /// Locates a registry package release satisfying `version_requirement`.
    fn resolve_package(&self, package: &str, version_requirement: &str) -> Result<ResolvedDependencySource, ProjectError>;
}

/// A dependency provider that rejects every registry package dependency.
pub struct NullDependencyProvider;

impl DependencyProvider for NullDependencyProvider {
    fn resolve_package(&self, package: &str, version_requirement: &str) -> Result<ResolvedDependencySource, ProjectError> {
        Err(ProjectError::UnresolvedPackageDependency {
            package: package.to_string(),
            version_requirement: version_requirement.to_string(),
        })
    }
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
authors = ["Ada <ada@example.com>"]
license = "MIT"

[lib]
root = "parse_tools"

[[bin]]
name = "parse"
entry = "parse_tools.cli"

[[bin]]
name = "parse-server"
entry = "parse_tools.server"

[tests]
namespace = "parse_tools_tests"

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

    fn component(text: &str) -> ModuleComponent {
        ModuleComponent::from_identifier(text).unwrap()
    }

    #[test]
    fn parses_a_complete_manifest_keeping_name_and_namespace_apart() {
        let manifest = Manifest::parse(FULL).expect("valid manifest");
        assert_eq!(manifest.package.name.spelling(), "parse-tools");
        assert_eq!(manifest.package.name.as_str(), "parse_tools");
        assert_eq!(manifest.package.namespace.as_str(), "parse_tools");
        assert_eq!(manifest.package.metadata.license.as_deref(), Some("MIT"));
        assert_eq!(manifest.bins.len(), 2);
        assert_eq!(manifest.package.default_run.as_deref(), Some("parse"));
        assert_eq!(manifest.dependencies.len(), 3);
        assert!(matches!(manifest.dependencies[&component("util")], DependencySpec::Path { .. }));
        let parser = &manifest.dependencies[&component("parser")];
        assert!(matches!(parser, DependencySpec::Registry { package, .. } if package.as_str() == "parse"));
        assert_eq!(manifest.dev_dependencies.len(), 1);
        assert!(manifest.dev_dependencies.contains_key(&component("test_support")));
        let tests = manifest.development_world(DevelopmentKind::Tests).expect("tests world");
        assert_eq!(tests.namespace.as_str(), "parse_tools_tests");
        assert_eq!(tests.path, PathBuf::from("tests"), "the path defaults to the table name");
    }

    #[test]
    fn package_names_accept_any_spelling_and_compare_normalized() {
        for spelling in ["parse", "parse-tools", "parse_tools", "ParseTools", "Parse Tools"] {
            let manifest = Manifest::parse(&format!("[package]\nname = \"{spelling}\"\nnamespace = \"p\"\nversion = \"1.0.0\"\n[lib]\n")).expect(spelling);
            assert_eq!(manifest.package.name.spelling(), spelling);
        }
        assert_eq!(PackageName::parse("parse-tools").unwrap(), PackageName::parse("ParseTools").unwrap());
        assert_ne!(PackageName::parse("parse-tools").unwrap(), PackageName::parse("parsetools").unwrap());
        assert!(matches!(
            error("[package]\nname = \"9lives\"\nnamespace = \"p\"\nversion = \"1.0.0\"\n[lib]\n"),
            ManifestError::Invalid { .. }
        ));
    }

    #[test]
    fn rejects_structural_errors() {
        assert_eq!(error("[lib]\nroot = \"x\"\n"), ManifestError::Missing("[package]"));
        assert_eq!(error(&with_package("")), ManifestError::NoProductionTarget);
        assert!(matches!(
            error(&with_package("[lib]\nroot = \"atlas\"\n[lib]\nroot = \"atlas\"\n")),
            ManifestError::Syntax(_)
        ));
        assert!(
            matches!(error(&with_package("bogus = 1\n[lib]\nroot = \"atlas\"\n")), ManifestError::Syntax(_)),
            "unknown fields are rejected"
        );
        assert_eq!(
            error(&with_package(
                "[[bin]]\nname = \"a\"\nentry = \"atlas.a\"\n[[bin]]\nname = \"a\"\nentry = \"atlas.b\"\n"
            )),
            ManifestError::DuplicateTarget {
                kind: TargetKind::Bin,
                name: "a".into()
            }
        );
        assert_eq!(error(&with_package("[[bin]]\nname = \"a\"\n")), ManifestError::Missing("bin.entry"));
        assert_eq!(error(&with_package("[[bin]]\nentry = \"atlas.a\"\n")), ManifestError::Missing("bin.name"));
    }

    #[test]
    fn rejects_invalid_identities() {
        let package = |name: &str, namespace: &str, version: &str| {
            format!("[package]\nname = \"{name}\"\nnamespace = \"{namespace}\"\nversion = \"{version}\"\n[lib]\nroot = \"{namespace}\"\n")
        };
        assert!(matches!(error(&package("bad.name", "ok", "1.0.0")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&package("ok", "Not-Snake", "1.0.0")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&package("ok", "universe", "1.0.0")), ManifestError::Invalid { .. }));
        assert!(matches!(error(&package("ok", "ok", "one")), ManifestError::Invalid { .. }));
        assert_eq!(
            error("[package]\nname = \"a\"\nversion = \"1.0.0\"\n[lib]\n"),
            ManifestError::Missing("package.namespace")
        );
        assert!(matches!(
            error(&with_package("[[bin]]\nname = \"a\"\nentry = \"atlas..a\"\n")),
            ManifestError::Invalid { .. }
        ));
        assert!(matches!(error(&with_package("[lib]\nroot = \"other\"\n")), ManifestError::Invalid { .. }));
        assert_eq!(
            Manifest::parse(&with_package("[lib]\n")).expect("an empty [lib] roots at the namespace").lib,
            Some(component("atlas"))
        );
        assert!(
            matches!(
                error(&with_package("[[bin]]\nname = \"a\"\nentry = \"elsewhere.a\"\n")),
                ManifestError::Invalid { .. }
            ),
            "binary entries live in the production module world"
        );
    }

    #[test]
    fn validates_default_run() {
        assert_eq!(
            error(&with_package("default-run = \"ghost\"\n[[bin]]\nname = \"a\"\nentry = \"atlas.a\"\n")),
            ManifestError::UnknownDefaultRun("ghost".into())
        );
        let tests_only = "[package]\nname = \"a\"\nnamespace = \"a\"\nversion = \"1.0.0\"\ndefault-run = \"t\"\n[lib]\nroot = \"a\"\n[tests]\nnamespace = \"a_tests\"\n[[test]]\nname = \"t\"\nentry = \"a_tests.t\"\n";
        assert_eq!(
            error(tests_only),
            ManifestError::UnknownDefaultRun("t".into()),
            "default-run cannot select a test"
        );
    }

    #[test]
    fn development_targets_live_in_their_declared_world() {
        let manifest = |kind: &str, world: &str, entry: &str| {
            format!(
                "[package]\nname = \"a\"\nnamespace = \"a\"\nversion = \"1.0.0\"\n[lib]\n[{kind}s]\nnamespace = \"{world}\"\n[[{kind}]]\nname = \"t\"\nentry = \"{entry}\"\n"
            )
        };
        for kind in ["test", "example"] {
            assert!(
                Manifest::parse(&manifest(kind, "checks", "checks.t")).is_ok(),
                "{kind} accepts its declared world"
            );
            for wrong in ["a.t", "a_tests.t"] {
                assert!(
                    matches!(error(&manifest(kind, "checks", wrong)), ManifestError::Invalid { .. }),
                    "{kind} rejects `{wrong}`"
                );
            }
        }
        let bench = "[package]\nname = \"a\"\nnamespace = \"a\"\nversion = \"1.0.0\"\n[lib]\n[benches]\nnamespace = \"perf\"\n[[bench]]\nname = \"t\"\nentry = \"perf.t\"\n";
        assert!(Manifest::parse(bench).is_ok());
        let undeclared = "[package]\nname = \"a\"\nnamespace = \"a\"\nversion = \"1.0.0\"\n[lib]\n[[test]]\nname = \"t\"\nentry = \"a_tests.t\"\n";
        assert_eq!(
            error(undeclared),
            ManifestError::MissingDevelopmentWorld {
                target: "test",
                table: "tests"
            },
            "worlds are declared, never derived"
        );
    }

    #[test]
    fn rejects_conflicting_development_worlds() {
        let worlds = |body: &str| with_package(&format!("[lib]\n{body}"));
        assert_eq!(error(&worlds("[tests]\npath = \"t\"\n")), ManifestError::Missing("tests.namespace"));
        assert!(
            matches!(error(&worlds("[tests]\nnamespace = \"atlas\"\n")), ManifestError::Invalid { .. }),
            "production namespace"
        );
        assert!(
            matches!(
                error(&worlds("[tests]\nnamespace = \"x\"\n[examples]\nnamespace = \"x\"\n")),
                ManifestError::Invalid { .. }
            ),
            "shared namespace"
        );
        assert!(
            matches!(
                error(&worlds("[tests]\nnamespace = \"x\"\npath = \"src/tests\"\n")),
                ManifestError::Invalid { .. }
            ),
            "inside src"
        );
        assert!(
            matches!(error(&worlds("[tests]\nnamespace = \"x\"\npath = \"../x\"\n")), ManifestError::Invalid { .. }),
            "escapes the package"
        );
        assert!(
            matches!(
                error(&worlds(
                    "[tests]\nnamespace = \"x\"\n[examples]\nnamespace = \"y\"\npath = \"tests/examples\"\n"
                )),
                ManifestError::Invalid { .. }
            ),
            "nested worlds"
        );
        assert!(
            matches!(
                error(&worlds("[dependencies]\nx = { path = \"../x\" }\n[tests]\nnamespace = \"x\"\n")),
                ManifestError::Invalid { .. }
            ),
            "dependency alias"
        );
        let custom = Manifest::parse(&worlds("[tests]\nnamespace = \"checks\"\npath = \"tests/runtime/src\"\n")).expect("custom path");
        assert_eq!(
            custom.source_directory(World::Development(DevelopmentKind::Tests)),
            Some(Path::new("tests/runtime/src"))
        );
    }

    #[test]
    fn rejects_dependency_conflicts() {
        let manifest = |dependencies: &str| with_package(&format!("[lib]\nroot = \"atlas\"\n{dependencies}"));
        assert!(matches!(
            error(&manifest("[dependencies]\nx = { path = \"../x\", version = \"1\" }\n")),
            ManifestError::Invalid { .. }
        ));
        assert!(matches!(
            error(&manifest("[dependencies]\nx = { path = \"../x\", package = \"y\" }\n")),
            ManifestError::Invalid { .. }
        ));
        assert!(
            matches!(error(&manifest("[dependencies]\nx = { package = \"y\" }\n")), ManifestError::Invalid { .. }),
            "registry needs a version"
        );
        assert!(matches!(
            error(&manifest("[dependencies]\nx = \"not a requirement\"\n")),
            ManifestError::Invalid { .. }
        ));
        assert!(matches!(error(&manifest("[dependencies]\nuniverse = \"1\"\n")), ManifestError::Invalid { .. }));
        assert!(
            matches!(error(&manifest("[dependencies]\natlas = { path = \"../a\" }\n")), ManifestError::Invalid { .. }),
            "self namespace"
        );
        assert_eq!(
            error(&manifest("[dependencies]\nx = \"1\"\n[dev-dependencies]\nx = \"1\"\n")),
            ManifestError::AmbiguousDependency("x".into())
        );
        assert!(
            matches!(error(&manifest("[dependencies]\nx-y = \"1\"\nx_y = \"1\"\n")), ManifestError::Invalid { .. }),
            "aliases collide after normalization"
        );
        let spelled = Manifest::parse(&manifest("[dependencies]\nTextUtils = { path = \"../t\" }\n")).expect("any alias spelling");
        assert!(spelled.dependencies.contains_key(&component("text_utils")));
    }

    #[test]
    fn world_views_project_production_and_development_worlds() {
        let manifest = Manifest::parse(FULL).expect("valid manifest");
        let production = manifest.world_view(World::Production).expect("production");
        assert_eq!(production.name, "parse_tools");
        assert_eq!(production.raw_name, "parse-tools");
        assert_eq!(production.source, PathBuf::from("src"));
        assert_eq!(production.entry.as_deref(), Some("parse_tools.cli"), "default-run selects the entry");
        assert_eq!(production.dependencies.len(), 3);
        let tests = manifest.world_view(World::Development(DevelopmentKind::Tests)).expect("tests");
        assert_eq!(tests.name, "parse_tools_tests");
        assert_eq!(tests.namespace.as_str(), "parse_tools_tests");
        assert_eq!(tests.source, PathBuf::from("tests"));
        assert_eq!(tests.entry.as_deref(), Some("parse_tools_tests.parser"));
        assert_eq!(tests.dependencies.len(), 5, "dependencies + dev-dependencies + the package library");
        assert!(matches!(&tests.dependencies[&component("parse_tools")].1, DependencySpec::Path { path } if path == Path::new(".")));
        assert!(manifest.world_view(World::Development(DevelopmentKind::Examples)).is_none());
    }

    #[test]
    fn workspace_only_manifest_parses() {
        let text = r#"
[workspace]
members = [
    "packages/*",
]
exclude = [
    "packages/immer",
]
default-members = [
    "parse-tools",
    "slotmap",
]
"#;
        let doc = ArchonDocument::parse(text).expect("valid workspace manifest");
        let ArchonDocument::Workspace(ws) = doc else {
            panic!("expected Workspace document");
        };
        assert_eq!(ws.members.len(), 1);
        assert_eq!(ws.members[0].as_str(), "packages/*");
        assert!(ws.members[0].span.is_some());
        assert_eq!(ws.exclude.len(), 1);
        assert_eq!(ws.exclude[0].as_str(), "packages/immer");
        assert_eq!(ws.default_members.len(), 2);
        assert_eq!(ws.default_members[0].as_str(), "parse_tools");
        assert_eq!(ws.default_members[1].as_str(), "slotmap");

        // Manifest::parse still requires a package manifest
        assert!(matches!(Manifest::parse(text), Err(ManifestError::Invalid { field, .. }) if field == "workspace"));
    }

    #[test]
    fn workspace_and_package_rejected_v1() {
        let text = r#"
[workspace]
members = ["packages/*"]

[package]
name = "root"
namespace = "root"
version = "0.1.0"

[lib]
"#;
        assert!(matches!(ArchonDocument::parse(text), Err(ManifestError::Invalid { field, .. }) if field == "workspace"));
        assert!(matches!(Manifest::parse(text), Err(ManifestError::Invalid { field, .. }) if field == "workspace"));
    }

    #[test]
    fn resolution_digest_ignores_metadata_and_formatting() {
        let m1 = Manifest::parse(
            r#"
[package]
name = "parse-tools"
namespace = "parse_tools"
version = "1.2.0"
description = "Original description"
authors = ["Ada"]

[lib]

[dependencies]
text = "^1.0"
"#,
        )
        .unwrap();
        let m2 = Manifest::parse(
            r#"
# extra comment
[package]
name = "ParseTools"
namespace = "parse_tools"
version = "1.2.0"
description = "Updated description that should not change resolution digest"
license = "MIT"
homepage = "https://example.com"

[lib]
root = "parse_tools"

[[bin]]
name = "cli"
entry = "parse_tools.cli"

[dependencies]
text = "^1.0"
"#,
        )
        .unwrap();
        assert_eq!(m1.resolution_digest(), m2.resolution_digest());

        let m3 = Manifest::parse(
            r#"
[package]
name = "parse-tools"
namespace = "parse_tools"
version = "1.2.0"

[lib]

[dependencies]
text = "^2.0"
"#,
        )
        .unwrap();
        assert_ne!(m1.resolution_digest(), m3.resolution_digest());
    }
}
