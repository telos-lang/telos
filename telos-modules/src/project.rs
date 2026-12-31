//! Project universe, resolved projects, and project dependency graph management.

use crate::error::ProjectError;
use crate::identity::{
    ImportRootTarget, ModuleComponent, ModulePath, ProjectIdNamespace, ProjectSourceIdentity, ResolvedProjectId, SyntheticProjectId,
    SyntheticProjectIdAllocator,
};
use crate::layout::PACKAGE_ROOT_FILE;
use crate::manifest::{ArchonDocument, DependencyProvider, DependencySpec, DevelopmentKind, MANIFEST_FILE_NAME, Manifest, NullDependencyProvider, World};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use telos_common::identity::BUILTIN_UNIVERSE;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::StableProjectRef;

fn update_revision_hash(state: &mut u128, bytes: &[u8]) {
    for byte in bytes {
        *state ^= u128::from(*byte);
        *state = state.wrapping_mul(0x1000000000000000000013b);
    }
}

/// A fully resolved project in the `ProjectUniverse`.
#[derive(Debug, Clone)]
pub struct ResolvedProject {
    pub id: ResolvedProjectId,
    pub name: String,                                                      // original name for diagnostics
    pub namespace: ModuleComponent,                                        // canonical snake_case namespace
    pub root_dir: PathBuf,                                                 // world root: the manifest directory, or a development world's directory
    pub source_root: PathBuf,                                              // directory containing source code (e.g. root_dir/src)
    pub entry: Option<ModulePath>,                                         // project-relative entry module path
    pub dependencies: BTreeMap<ModuleComponent, ResolvedProjectId>,        // alias -> resolved project id
    pub import_roots: BTreeMap<ModuleComponent, (ImportRootTarget, bool)>, // root table
    pub source_identity: ProjectSourceIdentity,
    /// True only for a persistent `Archon.toml` world. Synthetic resolved
    /// roots are standalone Package compatibility contexts, not Projects.
    pub persistent_project: bool,
    /// The validated manifest world view, if loaded from an `Archon.toml`.
    pub manifest: Option<crate::manifest::ValidatedProjectManifest>,
}

/// A package resolver's validated authority statement for a persistent project.
///
/// The caller must obtain receipts from its configured trusted package resolver.
/// The receipt binds the full stable package identity to the validated artifact
/// digest and an existing project ID. The artifact importer still checks these
/// fields against the artifact and current project universe before registration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatedPackageAuthorityReceipt {
    stable_project: StableProjectRef,
    artifact_digest: ArtifactDigest,
    project_id: ResolvedProjectId,
    testing_framework: Option<TestingFrameworkPackage>,
}

impl ValidatedPackageAuthorityReceipt {
    /// Creates a receipt at the trusted resolver boundary.
    ///
    /// Callers must not construct receipts from artifact contents alone. The
    /// resolver is responsible for authenticating the package and verifying
    /// the artifact digest before issuing this value.
    pub fn from_trusted_resolver(stable_project: StableProjectRef, artifact_digest: ArtifactDigest, project_id: ResolvedProjectId) -> Option<Self> {
        matches!(&stable_project, StableProjectRef::Package { .. }).then_some(Self {
            stable_project,
            artifact_digest,
            project_id,
            testing_framework: None,
        })
    }

    /// Designates this receipt as an authenticated canonical testing framework
    /// package at the trusted resolver boundary.
    pub fn with_testing_framework(mut self, kind: TestingFrameworkPackage) -> Self {
        self.testing_framework = Some(kind);
        self
    }

    pub fn testing_framework(&self) -> Option<TestingFrameworkPackage> {
        self.testing_framework
    }

    pub fn stable_project(&self) -> &StableProjectRef {
        &self.stable_project
    }

    pub fn artifact_digest(&self) -> ArtifactDigest {
        self.artifact_digest
    }

    pub fn project_id(&self) -> ResolvedProjectId {
        self.project_id
    }
}

/// Trusted capability for obtaining package authority receipts during import.
///
/// The capability implementation is supplied by the caller's configured
/// package resolver. A missing receipt is a hard failure for package owners.
pub trait TrustedPackageResolver {
    fn package_authority_receipt(&self, stable_project: &StableProjectRef) -> Option<ValidatedPackageAuthorityReceipt>;
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum PackageAuthorityRegistrationError {
    #[error("trusted package resolver did not provide an authority receipt")]
    MissingReceipt,
    #[error("package authority receipt names a different stable project")]
    ReceiptProjectMismatch,
    #[error("package authority receipt digest does not match the validated artifact")]
    ArtifactDigestMismatch,
    #[error("package authority receipt targets an unknown project")]
    UnknownProject,
    #[error("package authority receipt targets a non-persistent project")]
    NonPersistentProject,
    #[error("package authority receipt conflicts with an existing binding")]
    ConflictingBinding,
}

impl ResolvedProject {
    /// Returns the directory holding this project's `Archon.toml`, against which
    /// manifest-relative paths (such as path dependencies) resolve.
    ///
    /// For the production world this is [`Self::root_dir`]. A development world
    /// is rooted at its own source directory, so the manifest directory is that
    /// directory with the world's manifest-relative source path removed. Returns
    /// `None` for a project that was not loaded from a manifest, or whose source
    /// path is not a plain relative path.
    pub fn manifest_dir(&self) -> Option<PathBuf> {
        let manifest = self.manifest.as_ref()?;
        match manifest.world {
            World::Production => Some(self.root_dir.clone()),
            World::Development(_) => {
                let mut dir = self.source_root.clone();
                for component in manifest.source.components() {
                    match component {
                        std::path::Component::Normal(_) => {
                            if !dir.pop() {
                                return None;
                            }
                        }
                        std::path::Component::CurDir => {}
                        _ => return None,
                    }
                }
                Some(dir)
            }
        }
    }

    /// Returns whether this resolved project is a synthetic standalone package rather than a persistent project.
    pub const fn is_standalone_package(&self) -> bool {
        !self.persistent_project
    }

    /// Returns the precomputed import root table for this project:
    /// Maps each recognized root component (Universe, self namespace, and dependency aliases) to (ImportRootTarget, is_self).
    pub fn import_roots(&self) -> &BTreeMap<ModuleComponent, (ImportRootTarget, bool)> {
        &self.import_roots
    }

    /// Computes a deterministic fingerprint from the project's source tree.
    ///
    /// File paths are sorted before hashing so filesystem enumeration order and
    /// project-graph allocation order cannot affect durable identity.
    pub fn revision_fingerprint(&self) -> crate::identity::ProjectRevisionFingerprint {
        revision_fingerprint_for_source_root(&self.source_root).0
    }

    /// Computes the same revision fingerprint, with file and successful-read
    /// byte counts for bounded capture diagnostics.
    pub fn revision_fingerprint_with_stats(&self) -> (crate::identity::ProjectRevisionFingerprint, u64, u64) {
        revision_fingerprint_for_source_root(&self.source_root)
    }
}

fn revision_fingerprint_for_source_root(source_root: &Path) -> (crate::identity::ProjectRevisionFingerprint, u64, u64) {
    let mut files = Vec::new();
    collect_source_files(source_root, &mut files);
    files.sort();

    let mut state = 0x6c62272e07bb014262b821756295c58du128;
    let file_count = files.len() as u64;
    let mut bytes_read = 0u64;
    for path in files {
        let relative = path.strip_prefix(source_root).unwrap_or(&path);
        update_revision_hash(&mut state, relative.to_string_lossy().as_bytes());
        if let Ok(bytes) = std::fs::read(&path) {
            bytes_read = bytes_read.saturating_add(bytes.len() as u64);
            update_revision_hash(&mut state, &bytes);
        } else {
            update_revision_hash(&mut state, b"<unreadable>");
        }
    }
    (
        crate::identity::ProjectRevisionFingerprint::from_bytes(state.to_be_bytes()),
        file_count,
        bytes_read,
    )
}

fn collect_source_files(root: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_source_files(&path, files);
        } else if path.is_file() {
            files.push(path);
        }
    }
}

/// How one node of an already-resolved project graph is realized.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedProjectRealization {
    /// Compiled from this source tree.
    Source {
        /// Directory identifying the project (its source identity).
        root_dir: PathBuf,
        /// Directory holding the .telos package-root source and module tree.
        source_root: PathBuf,
        /// Project-relative entry module, when the node has one.
        entry: Option<ModulePath>,
    },
    /// Imported from an artifact that was already admitted into the universe.
    Artifact,
}

/// One node of an already-resolved project graph handed to
/// [`ProjectUniverse::register_resolved_project_graph`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedProjectSpec {
    /// Package name.
    pub name: String,
    /// Exact package version.
    pub version: String,
    /// Canonical module namespace.
    pub namespace: ModuleComponent,
    /// Source or artifact realization.
    pub realization: ResolvedProjectRealization,
    /// Exact dependency edges as `(import alias, node position in the same spec list)`.
    pub dependencies: Vec<(ModuleComponent, usize)>,
}

/// Compiler-recognized testing framework packages whose registration keys carry
/// static testing authority when resolved canonically.
///
/// The core testing module (`universe.testing`) lives in the builtin Universe
/// and is authorized directly via [`ProjectIdentity::Universe`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TestingFrameworkPackage {
    Hypothesis,
}

impl TestingFrameworkPackage {
    fn package_name(self) -> &'static str {
        match self {
            Self::Hypothesis => "hypothesis",
        }
    }
}

fn canonical_testing_framework_root(kind: TestingFrameworkPackage) -> Option<PathBuf> {
    let packages_dir = crate::builtin::universe_source_root().parent()?.parent()?.to_path_buf();
    packages_dir.join(kind.package_name()).canonicalize().ok()
}

fn canonical_testing_framework_for_source(root_dir: &Path, source_root: &Path, name: &str, namespace: &ModuleComponent) -> Option<TestingFrameworkPackage> {
    for kind in [TestingFrameworkPackage::Hypothesis] {
        let expected = kind.package_name();
        if name != expected || namespace.as_str() != expected {
            continue;
        }
        let Some(canonical_pkg) = canonical_testing_framework_root(kind) else {
            continue;
        };
        let canonical_src = canonical_pkg.join("src").canonicalize().ok();
        let root_matches = root_dir.canonicalize().ok().is_some_and(|dir| dir == canonical_pkg);
        let src_matches = canonical_src.is_some_and(|src| source_root.canonicalize().ok().is_some_and(|dir| dir == src));
        if root_matches || src_matches {
            return Some(kind);
        }
    }
    None
}

/// Returns the canonical `src` directory of the toolchain's built-in testing
/// framework package (`hypothesis`), when present.
pub fn canonical_testing_framework_source_root(kind: TestingFrameworkPackage) -> Option<PathBuf> {
    let canonical_src = canonical_testing_framework_root(kind)?.join("src");
    canonical_src.is_dir().then_some(canonical_src)
}

/// The set of all resolved projects participating in a compilation or analysis session.
#[derive(Debug, Clone)]
pub struct ProjectUniverse {
    projects: Vec<ResolvedProject>,
    roots: BTreeMap<ProjectSourceIdentity, ResolvedProjectId>,
    package_authorities: BTreeMap<StableProjectRef, ValidatedPackageAuthorityReceipt>,
    testing_framework_projects: BTreeMap<TestingFrameworkPackage, BTreeSet<ResolvedProjectId>>,
    // Exact local registration provenance, not resolver authority for export.
    artifact_registrations: BTreeMap<ProjectSourceIdentity, (String, String)>,
    synthetic_ids: SyntheticProjectIdAllocator,
}

impl Default for ProjectUniverse {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectUniverse {
    pub fn new() -> Self {
        Self {
            projects: Vec::new(),
            roots: BTreeMap::new(),
            package_authorities: BTreeMap::new(),
            testing_framework_projects: BTreeMap::new(),
            artifact_registrations: BTreeMap::new(),
            synthetic_ids: SyntheticProjectIdAllocator,
        }
    }

    /// Every project whose id is in the [`ProjectIdNamespace::Ephemeral`]
    /// namespace, in registration order.
    ///
    /// Such an id is a load-order slot, so a hash of it is not reproducible
    /// across sessions and the project can never be persisted. Synthetic and
    /// standalone-package roots and unversioned manifests are always here.
    pub fn ephemeral_projects(&self) -> impl Iterator<Item = &ResolvedProject> {
        self.projects.iter().filter(|project| project.id.namespace() == ProjectIdNamespace::Ephemeral)
    }

    /// Whether every project in this universe has a
    /// [`ProjectIdNamespace::Stable`] id, without proving durable identity authority.
    ///
    /// An empty universe is durable. Artifact export additionally checks that
    /// the serialized identity derives each ID.
    pub fn is_durable_numbered(&self) -> bool {
        self.ephemeral_projects().next().is_none()
    }

    /// Allocates a stable package-derived ID when versioned manifest authority
    /// is available, otherwise an ephemeral session slot.
    fn allocate_project_id(&self, package: Option<(&str, &str)>) -> Result<ResolvedProjectId, ProjectError> {
        match package {
            Some((name, version)) => {
                let id = package_project_id(name, version);
                if self.get_project(id).is_some() {
                    return Err(ProjectError::PackageProjectIdCollision { package: name.to_owned(), id });
                }
                Ok(id)
            }
            _ => Ok(self.next_ephemeral_id()),
        }
    }

    /// The next free session-local id. Never stable: see [`ProjectIdNamespace`].
    fn next_ephemeral_id(&self) -> ResolvedProjectId {
        ResolvedProjectId::ephemeral((self.projects.len() + 1) as u32)
    }

    /// Returns a reference to all resolved projects.
    pub fn projects(&self) -> &[ResolvedProject] {
        &self.projects
    }

    /// Gets a resolved project by its non-zero graph-node ID.
    pub fn get_project(&self, id: ResolvedProjectId) -> Option<&ResolvedProject> {
        self.projects.iter().find(|project| project.id == id)
    }

    /// Resolves a stable persistent project reference by exact identity.
    ///
    /// Source references compare both logical URI and current source fingerprint.
    /// Package references require a previously registered resolver receipt.
    /// Session identities never resolve through the persistent project graph.
    pub fn resolve_stable_project(&self, stable_project: &StableProjectRef) -> Option<crate::identity::ProjectIdentity> {
        match stable_project {
            StableProjectRef::Builtin { namespace, version } if BUILTIN_UNIVERSE.matches_identity(namespace, version) => {
                Some(crate::identity::ProjectIdentity::Universe)
            }
            StableProjectRef::SourceArtifact {
                logical_uri,
                source_fingerprint,
            } => {
                let mut matches = self.projects.iter().filter(|project| {
                    project.persistent_project
                        && project.source_identity.0.to_string_lossy() == **logical_uri
                        && Fingerprint128(project.revision_fingerprint().0) == *source_fingerprint
                });
                let project_id = matches.next()?.id;
                matches.next().is_none().then_some(crate::identity::ProjectIdentity::Resolved(project_id))
            }
            StableProjectRef::Package { .. } => {
                let receipt = self.package_authorities.get(stable_project)?;
                self.get_project(receipt.project_id())
                    .filter(|project| project.persistent_project)
                    .map(|_| crate::identity::ProjectIdentity::Resolved(receipt.project_id()))
            }
            StableProjectRef::Builtin { .. } | StableProjectRef::Session { .. } => None,
        }
    }

    /// The unique trusted package identity that owns this native persistent
    /// project, if one has been registered. Receipts are indexed by full stable
    /// identity (including artifact fingerprint), never by a display name.
    ///
    /// Registration enforces the reverse uniqueness invariant: two distinct
    /// package identities cannot claim the same native project ID.
    pub fn stable_package_owner(&self, project_id: ResolvedProjectId) -> Option<&StableProjectRef> {
        self.package_authorities
            .iter()
            .find_map(|(identity, receipt)| (receipt.project_id() == project_id).then_some(identity))
    }

    /// Keeps graph slots and receipts while allowing mutable source manifests
    /// to be loaded again. Artifact projects retain their validated bindings.
    pub(crate) fn workspace_update_candidate(&self, immutable: impl Fn(ResolvedProjectId) -> bool) -> Self {
        let mut candidate = self.clone();
        candidate
            .roots
            .retain(|_, id| immutable(*id) || !self.get_project(*id).is_some_and(|project| project.persistent_project));
        candidate
    }

    /// Authorizes a persistent, stably numbered project as the canonical testing
    /// framework implementation for `kind`.
    pub fn authorize_testing_framework_project(
        &mut self,
        kind: TestingFrameworkPackage,
        project_id: ResolvedProjectId,
    ) -> Result<(), PackageAuthorityRegistrationError> {
        let project = self.get_project(project_id).ok_or(PackageAuthorityRegistrationError::UnknownProject)?;
        if !project.persistent_project || project.id.namespace() != ProjectIdNamespace::Stable {
            return Err(PackageAuthorityRegistrationError::NonPersistentProject);
        }
        self.testing_framework_projects.entry(kind).or_default().insert(project_id);
        Ok(())
    }

    /// Returns the canonically authorized project IDs for `kind`.
    pub fn testing_framework_projects(&self, kind: TestingFrameworkPackage) -> impl Iterator<Item = ResolvedProjectId> + '_ {
        self.testing_framework_projects.get(&kind).into_iter().flat_map(|ids| ids.iter().copied())
    }

    /// Checks that extending a project catalog did not rebind any existing owner
    /// or discard a validated package receipt. No filesystem access is needed.
    pub fn preserves_authority_of(&self, base: &Self) -> bool {
        base.projects.iter().all(|prior| {
            self.get_project(prior.id).is_some_and(|current| {
                current.source_identity == prior.source_identity
                    && current.persistent_project == prior.persistent_project
                    && current.namespace == prior.namespace
                    && current.dependencies == prior.dependencies
                    && current.import_roots == prior.import_roots
            })
        }) && base
            .package_authorities
            .iter()
            .all(|(owner, receipt)| self.package_authorities.get(owner) == Some(receipt))
            && base.testing_framework_projects.iter().all(|(kind, ids)| {
                self.testing_framework_projects
                    .get(kind)
                    .is_some_and(|current| ids.iter().all(|id| current.contains(id)))
            })
    }

    /// Checks a package receipt without changing this project universe.
    pub fn validate_package_authority_receipt(
        &self,
        stable_project: &StableProjectRef,
        receipt: &ValidatedPackageAuthorityReceipt,
        expected_artifact_digest: Option<ArtifactDigest>,
    ) -> Result<ResolvedProjectId, PackageAuthorityRegistrationError> {
        if !matches!(stable_project, StableProjectRef::Package { .. }) || receipt.stable_project() != stable_project {
            return Err(PackageAuthorityRegistrationError::ReceiptProjectMismatch);
        }
        if expected_artifact_digest.is_some_and(|expected| receipt.artifact_digest() != expected) {
            return Err(PackageAuthorityRegistrationError::ArtifactDigestMismatch);
        }
        let project = self
            .get_project(receipt.project_id())
            .ok_or(PackageAuthorityRegistrationError::UnknownProject)?;
        if !project.persistent_project {
            return Err(PackageAuthorityRegistrationError::NonPersistentProject);
        }
        if self.package_authorities.get(stable_project).is_some_and(|registered| registered != receipt) {
            return Err(PackageAuthorityRegistrationError::ConflictingBinding);
        }
        // Enforce a bijective persistent package-owner mapping. This prevents
        // distinct artifact identities (including different fingerprints for
        // the same package/version) from aliasing one native receiving ID.
        if self
            .stable_package_owner(receipt.project_id())
            .is_some_and(|existing| existing != stable_project)
        {
            return Err(PackageAuthorityRegistrationError::ConflictingBinding);
        }
        Ok(receipt.project_id())
    }

    /// Registers a receipt after the importer has validated its package artifact.
    pub fn register_package_authority_receipt(
        &mut self,
        stable_project: &StableProjectRef,
        receipt: ValidatedPackageAuthorityReceipt,
        expected_artifact_digest: Option<ArtifactDigest>,
    ) -> Result<ResolvedProjectId, PackageAuthorityRegistrationError> {
        let project_id = self.validate_package_authority_receipt(stable_project, &receipt, expected_artifact_digest)?;
        let testing_framework = receipt.testing_framework();
        self.package_authorities.entry(stable_project.clone()).or_insert(receipt);
        if let Some(kind) = testing_framework
            && let StableProjectRef::Package { package, .. } = stable_project
            && let Some(project) = self.get_project(project_id)
            && project.persistent_project
            && project.id.namespace() == ProjectIdNamespace::Stable
            && package.as_ref() == kind.package_name()
            && project.namespace.as_str() == kind.package_name()
        {
            self.testing_framework_projects.entry(kind).or_default().insert(project_id);
        }
        Ok(project_id)
    }

    /// Obtains and registers package authority through the caller's trusted resolver.
    ///
    /// `expected_artifact_digest` must be supplied for the package artifact currently
    /// being imported. External package owners may use `None`: their receipt is still
    /// checked against the exact stable identity and an existing persistent project.
    pub fn register_trusted_package_authority(
        &mut self,
        stable_project: &StableProjectRef,
        expected_artifact_digest: Option<ArtifactDigest>,
        resolver: &dyn TrustedPackageResolver,
    ) -> Result<ResolvedProjectId, PackageAuthorityRegistrationError> {
        let receipt = resolver
            .package_authority_receipt(stable_project)
            .ok_or(PackageAuthorityRegistrationError::MissingReceipt)?;
        self.register_package_authority_receipt(stable_project, receipt, expected_artifact_digest)
    }

    /// Registers a persistent package project that exists only as an artifact.
    ///
    /// No manifest or source tree is read: the project's source identity is
    /// the local artifact locator, it has no source root, and its only import
    /// roots are Universe and its own namespace. Package authority is still
    /// granted only by a trusted-resolver receipt bound to this project id.
    /// The artifact locator identifies a local realization, not a durable source URI.
    /// Re-registering the same locator and package identity returns the existing id; a
    /// new package takes its package-identity id, so it is numbered the same
    /// in every session whatever else that session admits.
    ///
    /// # Errors
    ///
    /// Fails when another project already holds the derived id.
    pub fn register_artifact_package(
        &mut self,
        name: &str,
        version: &str,
        namespace: ModuleComponent,
        artifact_locator: &str,
    ) -> Result<ResolvedProjectId, ProjectError> {
        let source_identity = ProjectSourceIdentity::from_path(artifact_locator);
        if let Some(&id) = self.roots.get(&source_identity) {
            let project = self.get_project(id).expect("registered root has a project");
            if self
                .artifact_registrations
                .get(&source_identity)
                .is_none_or(|(registered_name, registered_version)| registered_name != name || registered_version != version)
                || project.namespace != namespace
            {
                return Err(ProjectError::InvalidResolvedGraph(format!(
                    "artifact locator {artifact_locator:?} is already bound to another package identity"
                )));
            }
            return Ok(id);
        }
        let id = self.allocate_project_id(Some((name, version)))?;
        let mut import_roots = BTreeMap::new();
        import_roots.insert(
            ModuleComponent::from_identifier("universe").expect("valid identifier"),
            (ImportRootTarget::Universe, false),
        );
        import_roots.insert(namespace.clone(), (ImportRootTarget::Resolved(id), true));
        self.projects.push(ResolvedProject {
            id,
            name: name.to_owned(),
            namespace,
            root_dir: PathBuf::new(),
            source_root: PathBuf::new(),
            entry: None,
            dependencies: BTreeMap::new(),
            import_roots,
            source_identity: source_identity.clone(),
            persistent_project: true,
            manifest: None,
        });
        self.artifact_registrations
            .insert(source_identity.clone(), (name.to_owned(), version.to_owned()));
        self.roots.insert(source_identity, id);
        Ok(id)
    }

    /// Finds a package project registered by [`Self::register_artifact_package`]
    /// under the exact package `name`.
    pub fn artifact_package_named(&self, name: &str) -> Option<ResolvedProjectId> {
        self.projects
            .iter()
            .find(|project| project.manifest.is_none() && project.root_dir.as_os_str().is_empty() && project.name == name)
            .map(|project| project.id)
    }

    /// Binds a manifest dependency to an already-registered artifact package.
    ///
    /// A precompiled dependency supersedes its source: a package dependency
    /// matches by package name, and a path dependency by the name in the
    /// dependency's manifest (or by `alias` when no manifest is present).
    /// Only that manifest is read, never the dependency's source tree.
    fn artifact_dependency(&self, alias: &ModuleComponent, spec: &DependencySpec, root_dir: &Path) -> Result<Option<ResolvedProjectId>, ProjectError> {
        let name = match spec {
            DependencySpec::Registry { package, .. } => package.as_str().to_owned(),
            DependencySpec::Path { path } => {
                let dep_dir = if path.is_absolute() { path.clone() } else { root_dir.join(path) };
                let dep_manifest = dep_dir.join(MANIFEST_FILE_NAME);
                if dep_manifest.is_file() {
                    Manifest::load_file(&dep_manifest)?.package.name.as_str().to_owned()
                } else {
                    alias.to_string()
                }
            }
        };
        Ok(self.artifact_package_named(&name))
    }

    /// Allocates a fresh synthetic execution identity for inline/standalone code.
    pub fn allocate_synthetic_id(&mut self) -> SyntheticProjectId {
        self.synthetic_ids.allocate()
    }

    /// Loads and resolves a project world and its full dependency graph.
    ///
    /// `location` is an `Archon.toml` path, a package root holding one, or the
    /// directory of a development world an ancestor manifest declares (see
    /// [`locate_project`]).
    pub fn load_root(&mut self, location: impl AsRef<Path>) -> Result<ResolvedProjectId, ProjectError> {
        let dep_provider = NullDependencyProvider;
        self.load_root_with_provider(location, &dep_provider)
    }

    /// Loads and resolves a project world with a custom dependency provider.
    pub fn load_root_with_provider(&mut self, location: impl AsRef<Path>, dep_provider: &dyn DependencyProvider) -> Result<ResolvedProjectId, ProjectError> {
        let (manifest_path, world) = locate_project(location.as_ref())?;
        self.load_world_with_provider(&manifest_path, world, dep_provider)
    }

    /// Loads one world of the manifest at `manifest_path` and its dependency graph.
    pub fn load_world_with_provider(
        &mut self,
        manifest_path: &Path,
        world: World,
        dep_provider: &dyn DependencyProvider,
    ) -> Result<ResolvedProjectId, ProjectError> {
        let canonical_manifest = manifest_path
            .canonicalize()
            .map_err(|e| ProjectError::InvalidProjectManifest(format!("Failed to canonicalize {}: {}", manifest_path.display(), e)))?;
        let mut visiting = Vec::new();
        let mut visited_stack = HashSet::new();
        self.resolve_project_recursive(&canonical_manifest, world, dep_provider, &mut visiting, &mut visited_stack)
    }

    fn resolve_project_recursive(
        &mut self,
        manifest_path: &Path,
        world: World,
        dep_provider: &dyn DependencyProvider,
        visiting: &mut Vec<(String, PathBuf)>, // (display_name, world root)
        visited_stack: &mut HashSet<PathBuf>,
    ) -> Result<ResolvedProjectId, ProjectError> {
        let canonical_manifest = manifest_path
            .canonicalize()
            .map_err(|e| ProjectError::InvalidProjectManifest(format!("Failed to canonicalize {}: {}", manifest_path.display(), e)))?;

        let package_dir = canonical_manifest
            .parent()
            .ok_or_else(|| ProjectError::InvalidProjectManifest("Manifest path has no parent directory".to_string()))?
            .to_path_buf();

        let manifest = Manifest::load_file(&canonical_manifest)?;
        let validated = manifest
            .world_view(world)
            .ok_or_else(|| ProjectError::InvalidProjectManifest(format!("{} declares no {world:?} world", canonical_manifest.display())))?;

        let source_root = package_dir.join(&validated.source);
        let source_root = source_root.canonicalize().map_err(|_| ProjectError::InvalidSourceRoot(source_root.clone()))?;
        if !source_root.is_dir() {
            return Err(ProjectError::InvalidSourceRoot(source_root));
        }

        // The production world is rooted at the package directory; a development
        // world at its own source directory, so each world has its own identity.
        let root_dir = match world {
            World::Production => package_dir.clone(),
            World::Development(_) => source_root.clone(),
        };
        let source_identity = ProjectSourceIdentity::from_path(&root_dir);

        if visited_stack.contains(&root_dir) {
            let start_idx = visiting.iter().position(|(_, path)| path == &root_dir).unwrap_or(0);
            let mut chain = Vec::new();
            for (name, _) in &visiting[start_idx..] {
                chain.push(name.clone());
            }
            chain.push(visiting[start_idx].0.clone());
            return Err(ProjectError::ProjectDependencyCycle { chain: chain.join(" → ") });
        }

        if let Some(&existing_id) = self.roots.get(&source_identity) {
            return Ok(existing_id);
        }

        let root_package_file = source_root.join(PACKAGE_ROOT_FILE);
        if !root_package_file.is_file() {
            return Err(ProjectError::MissingRootPackage(source_root));
        }

        let entry = if let Some(ref entry_str) = validated.entry {
            let parts: Vec<&str> = entry_str.split('.').collect();
            // First part is namespace; remainder are relative components
            let mut components = Vec::new();
            for part in &parts[1..] {
                let comp = ModuleComponent::from_identifier(part).map_err(|e| ProjectError::InvalidEntry(entry_str.clone(), e.to_string()))?;
                components.push(comp);
            }
            Some(ModulePath::from_components(components))
        } else {
            None
        };

        visiting.push((validated.raw_name.clone(), root_dir.clone()));
        visited_stack.insert(root_dir.clone());

        let mut resolved_dependencies = BTreeMap::new();

        for (alias, (_raw_alias, spec)) in &validated.dependencies {
            // Dependency paths are relative to the manifest, whatever the world.
            if let Some(dep_id) = self.artifact_dependency(alias, spec, &package_dir)? {
                resolved_dependencies.insert(alias.clone(), dep_id);
                continue;
            }
            let dep_manifest_path = match spec {
                DependencySpec::Path { path } => {
                    let dep_dir = if path.is_absolute() { path.clone() } else { package_dir.join(path) };
                    let dep_manifest = dep_dir.join(MANIFEST_FILE_NAME);
                    if !dep_manifest.is_file() {
                        return Err(ProjectError::PathDependencyNotFound(dep_manifest));
                    }
                    dep_manifest
                }
                DependencySpec::Registry { package, requirement } => {
                    let res = dep_provider.resolve_package(package.as_str(), &requirement.to_string())?;
                    res.manifest_path
                }
            };

            let dep_id = self.resolve_project_recursive(&dep_manifest_path, World::Production, dep_provider, visiting, visited_stack)?;

            resolved_dependencies.insert(alias.clone(), dep_id);
        }

        visiting.pop();
        visited_stack.remove(&root_dir);

        // A workspace update can reload a mutable manifest while retaining its
        // graph slot. New projects still allocate monotonically after all slots.
        let existing = self
            .projects
            .iter()
            .find(|project| project.persistent_project && project.source_identity == source_identity)
            .map(|project| project.id);
        let next_id = match existing {
            Some(id) => id,
            None => self.allocate_project_id(validated.version.as_deref().map(|version| (validated.raw_name.as_str(), version)))?,
        };

        let mut import_roots = BTreeMap::new();
        let universe_comp = ModuleComponent::from_identifier("universe").expect("valid identifier");
        import_roots.insert(universe_comp, (ImportRootTarget::Universe, false));
        import_roots.insert(validated.namespace.clone(), (ImportRootTarget::Resolved(next_id), true));
        for (alias, dep_id) in &resolved_dependencies {
            import_roots.insert(alias.clone(), (ImportRootTarget::Resolved(*dep_id), false));
        }

        let framework_kind = (validated.world == World::Production && next_id.namespace() == ProjectIdNamespace::Stable)
            .then(|| canonical_testing_framework_for_source(&root_dir, &source_root, &validated.name, &validated.namespace))
            .flatten();

        let resolved_project = ResolvedProject {
            id: next_id,
            name: validated.name.clone(),
            namespace: validated.namespace.clone(),
            root_dir,
            source_root,
            entry,
            dependencies: resolved_dependencies,
            import_roots,
            source_identity: source_identity.clone(),
            persistent_project: true,
            manifest: Some(validated),
        };

        if let Some(existing) = existing {
            let slot = self
                .projects
                .iter()
                .position(|project| project.id == existing)
                .expect("existing project has a graph slot");
            self.projects[slot] = resolved_project;
        } else {
            self.projects.push(resolved_project);
        }
        if let Some(kind) = framework_kind {
            self.testing_framework_projects.entry(kind).or_default().insert(next_id);
        }
        self.roots.insert(source_identity, next_id);

        Ok(next_id)
    }

    /// Registers an already-resolved package graph without reading any manifest.
    ///
    /// The caller (the toolchain's build-plan executor) has already decided
    /// every package, version, and dependency alias; this method only builds
    /// the matching native graph. It never loads `Archon.toml`, resolves a
    /// dependency, or chooses between source and artifact: each spec says which.
    ///
    /// Returns the native project id of every spec, in `specs` order. Spec
    /// indices (including those in [`ResolvedProjectSpec::dependencies`]) are
    /// positions in this call only and are never stored.
    ///
    /// Every node takes its package-identity id (see [`package_project_id`]),
    /// the id it has when the same package is loaded as an artifact, so
    /// numbering does not depend on the order or size of the spec list.
    /// [`ResolvedProjectRealization::Artifact`] nodes must already be admitted
    /// (their artifact imported) and are only looked up, never created. An
    /// artifact node's own dependencies are closed inside its artifact, so its
    /// edges are validated but not mirrored into the native graph.
    ///
    /// # Errors
    ///
    /// Fails, leaving the universe unchanged, on a dangling or cyclic edge, a
    /// duplicate or reserved alias, two specs deriving one id, an id owned by a
    /// different project, a source root that is not a directory with a
    /// .telos package-root source, or an artifact node that has not been admitted.
    pub fn register_resolved_project_graph(&mut self, specs: &[ResolvedProjectSpec]) -> Result<Vec<ResolvedProjectId>, ProjectError> {
        let invalid = |message: String| ProjectError::InvalidResolvedGraph(message);
        let universe_root = ModuleComponent::from_identifier("universe").expect("valid identifier");

        let mut ids = Vec::with_capacity(specs.len());
        let mut claimed = BTreeMap::new();
        for spec in specs {
            let id = package_project_id(&spec.name, &spec.version);
            if claimed.insert(id, &spec.name).is_some() {
                return Err(ProjectError::PackageProjectIdCollision {
                    package: spec.name.clone(),
                    id,
                });
            }
            ids.push(id);
        }

        for (index, spec) in specs.iter().enumerate() {
            let mut aliases = HashSet::new();
            for (alias, target) in &spec.dependencies {
                if *target >= specs.len() {
                    return Err(invalid(format!("package '{}' depends on absent node {target}", spec.name)));
                }
                if *alias == universe_root || *alias == spec.namespace {
                    return Err(ProjectError::ImportRootCollision {
                        alias: alias.to_string(),
                        reason: format!("a reserved or own root of package '{}'", spec.name),
                    });
                }
                if !aliases.insert(alias) {
                    return Err(invalid(format!("package '{}' declares alias '{alias}' twice", spec.name)));
                }
            }
            if let ResolvedProjectRealization::Artifact = spec.realization
                && !self.projects.iter().any(|project| project.id == ids[index] && project.persistent_project)
            {
                return Err(invalid(format!("artifact package '{}' {} has not been admitted", spec.name, spec.version)));
            }
        }

        // Depth-first cycle check over every edge, artifact edges included.
        let mut state = vec![0u8; specs.len()]; // 0 new, 1 active, 2 done
        fn visit(specs: &[ResolvedProjectSpec], index: usize, state: &mut [u8]) -> Result<(), ProjectError> {
            state[index] = 1;
            for (_, target) in &specs[index].dependencies {
                match state[*target] {
                    1 => {
                        return Err(ProjectError::ProjectDependencyCycle {
                            chain: format!("{} → {}", specs[index].name, specs[*target].name),
                        });
                    }
                    0 => visit(specs, *target, state)?,
                    _ => {}
                }
            }
            state[index] = 2;
            Ok(())
        }
        for index in 0..specs.len() {
            if state[index] == 0 {
                visit(specs, index, &mut state)?;
            }
        }

        // Build every new project before mutating, so failure leaves `self` unchanged.
        let mut additions = Vec::new();
        for (index, spec) in specs.iter().enumerate() {
            let id = ids[index];
            let ResolvedProjectRealization::Source { root_dir, source_root, entry } = &spec.realization else {
                continue;
            };
            let root_dir = root_dir.canonicalize().map_err(|_| ProjectError::InvalidSourceRoot(root_dir.clone()))?;
            let source_root = source_root.canonicalize().map_err(|_| ProjectError::InvalidSourceRoot(source_root.clone()))?;
            if !source_root.is_dir() {
                return Err(ProjectError::InvalidSourceRoot(source_root));
            }
            if !source_root.join(PACKAGE_ROOT_FILE).is_file() {
                return Err(ProjectError::MissingRootPackage(source_root));
            }
            let source_identity = ProjectSourceIdentity::from_path(&root_dir);
            if let Some(existing) = self.projects.iter().find(|project| project.id == id) {
                if existing.source_identity == source_identity && existing.persistent_project {
                    continue;
                }
                return Err(ProjectError::PackageProjectIdCollision {
                    package: spec.name.clone(),
                    id,
                });
            }
            let dependencies = spec
                .dependencies
                .iter()
                .map(|(alias, target)| (alias.clone(), ids[*target]))
                .collect::<BTreeMap<_, _>>();
            let mut import_roots = BTreeMap::new();
            import_roots.insert(universe_root.clone(), (ImportRootTarget::Universe, false));
            import_roots.insert(spec.namespace.clone(), (ImportRootTarget::Resolved(id), true));
            for (alias, target) in &dependencies {
                import_roots.insert(alias.clone(), (ImportRootTarget::Resolved(*target), false));
            }
            additions.push(ResolvedProject {
                id,
                name: spec.name.clone(),
                namespace: spec.namespace.clone(),
                root_dir,
                source_root,
                entry: entry.clone(),
                dependencies,
                import_roots,
                source_identity,
                persistent_project: true,
                manifest: None,
            });
        }
        for project in additions {
            let framework_kind = (project.id.namespace() == ProjectIdNamespace::Stable)
                .then(|| canonical_testing_framework_for_source(&project.root_dir, &project.source_root, &project.name, &project.namespace))
                .flatten();
            if let Some(kind) = framework_kind {
                self.testing_framework_projects.entry(kind).or_default().insert(project.id);
            }
            self.roots.insert(project.source_identity.clone(), project.id);
            self.projects.push(project);
        }
        Ok(ids)
    }

    /// Loads a legacy synthetic compatibility context without an `Archon.toml`.
    ///
    /// This helper does not establish filesystem package ownership and must not
    /// be used for package consumers. Use [`Self::load_standalone_package`] when
    /// package-root source semantics are required.
    pub fn load_synthetic_root(&mut self, name: &str, source_root: impl AsRef<Path>, entry_component: &str) -> Result<ResolvedProjectId, ProjectError> {
        let source_root = source_root.as_ref();
        let canonical_root = source_root
            .canonicalize()
            .map_err(|e| ProjectError::InvalidProjectManifest(format!("Failed to canonicalize {}: {}", source_root.display(), e)))?;

        let source_identity = ProjectSourceIdentity::from_path(&canonical_root);
        if let Some(&id) = self.roots.get(&source_identity) {
            return Ok(id);
        }

        let namespace = ModuleComponent::from_physical(name).map_err(|e| ProjectError::InvalidProjectManifest(format!("Invalid project identifier: {e}")))?;
        let entry_comp =
            ModuleComponent::from_physical(entry_component).map_err(|e| ProjectError::InvalidProjectManifest(format!("Invalid entry identifier: {e}")))?;
        let entry = Some(ModulePath::from_components(vec![entry_comp]));

        let next_id = self.next_ephemeral_id();

        let mut import_roots = BTreeMap::new();
        let universe_comp = ModuleComponent::from_identifier("universe").expect("valid identifier");
        import_roots.insert(universe_comp, (ImportRootTarget::Universe, false));
        import_roots.insert(namespace.clone(), (ImportRootTarget::Resolved(next_id), true));

        let resolved_project = ResolvedProject {
            id: next_id,
            name: name.to_string(),
            namespace,
            root_dir: canonical_root.clone(),
            source_root: canonical_root,
            entry,
            dependencies: BTreeMap::new(),
            import_roots,
            source_identity: source_identity.clone(),
            persistent_project: false,
            manifest: None,
        };

        self.projects.push(resolved_project);
        self.roots.insert(source_identity, next_id);
        Ok(next_id)
    }

    /// Loads a standalone package rooted at `package_root`.
    ///
    /// Requires a .telos source file to exist in package_root. With no manifest to
    /// declare it, the namespace is generated from the directory name.
    pub fn load_standalone_package(&mut self, package_root: impl AsRef<Path>, entry: Option<&str>) -> Result<ResolvedProjectId, ProjectError> {
        self.load_standalone_package_as(package_root, entry, None)
    }

    /// Loads a standalone package under an explicit `namespace`, as supplied by
    /// a driver flag, or under one generated from the directory name.
    ///
    /// The generated namespace is the directory name normalized by
    /// [`ModuleComponent::from_physical`], or `package` when the name cannot be
    /// turned into an identifier.
    pub fn load_standalone_package_as(
        &mut self,
        package_root: impl AsRef<Path>,
        entry: Option<&str>,
        namespace: Option<ModuleComponent>,
    ) -> Result<ResolvedProjectId, ProjectError> {
        let package_root = package_root.as_ref();
        let canonical_root = package_root
            .canonicalize()
            .map_err(|e| ProjectError::InvalidProjectManifest(format!("Failed to canonicalize {}: {}", package_root.display(), e)))?;

        let pkg_file = canonical_root.join(PACKAGE_ROOT_FILE);
        if !pkg_file.is_file() {
            return Err(ProjectError::MissingRootPackage(canonical_root));
        }

        let source_identity = ProjectSourceIdentity::from_path(&canonical_root);
        if let Some(&id) = self.roots.get(&source_identity) {
            return Ok(id);
        }

        let raw_name = canonical_root.file_name().and_then(|n| n.to_str()).unwrap_or("package");
        let namespace = namespace.unwrap_or_else(|| {
            ModuleComponent::from_physical(raw_name).unwrap_or_else(|_| ModuleComponent::from_identifier("package").expect("valid identifier"))
        });

        let entry_path = if let Some(entry_name) = entry {
            let entry_comp =
                ModuleComponent::from_physical(entry_name).map_err(|e| ProjectError::InvalidProjectManifest(format!("Invalid entry identifier: {e}")))?;
            Some(ModulePath::from_components(vec![entry_comp]))
        } else {
            None
        };

        let next_id = self.next_ephemeral_id();

        let mut import_roots = BTreeMap::new();
        let universe_comp = ModuleComponent::from_identifier("universe").expect("valid identifier");
        import_roots.insert(universe_comp, (ImportRootTarget::Universe, false));
        import_roots.insert(namespace.clone(), (ImportRootTarget::Resolved(next_id), true));

        let resolved_project = ResolvedProject {
            id: next_id,
            name: raw_name.to_string(),
            namespace,
            root_dir: canonical_root.clone(),
            source_root: canonical_root,
            entry: entry_path,
            dependencies: BTreeMap::new(),
            import_roots,
            source_identity: source_identity.clone(),
            persistent_project: false,
            manifest: None,
        };

        self.projects.push(resolved_project);
        self.roots.insert(source_identity, next_id);
        Ok(next_id)
    }
}

/// Derives the session-independent id of package `name` at `version`.
///
/// The id is a 32-bit FNV-1a hash of the name and version with the top bit
/// set, so it never meets the small ephemeral ids of ordinary source
/// projects. Every session admitting the same package numbers it the same.
///
/// This is the [`ProjectIdNamespace::Stable`] id of
/// [`StableProjectRef::Package`], and equals
/// [`stable_project_id`] of any package reference with this name and version.
pub fn package_project_id(name: &str, version: &str) -> ResolvedProjectId {
    ResolvedProjectId::stable(fnv1a(name.bytes().chain(std::iter::once(0)).chain(version.bytes())))
}

/// Why a [`StableProjectRef`] has no stable project id.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum StableProjectIdError {
    /// Builtin and session identities are not allocated from the project
    /// universe (the Universe is its own variant of
    /// [`crate::identity::ProjectIdentity`]; a session identity is by
    /// definition not stable).
    #[error("this kind of project identity has no stable project id")]
    NotAllocated,
    /// The logical URI names a physical location (a filesystem path, absolute
    /// or `file:`), which differs between machines and breaks relocation.
    #[error("source project uri '{0}' is not a logical uri: it names a physical filesystem location or has no scheme")]
    PhysicalLocation(String),
}

/// Derives the [`ProjectIdNamespace::Stable`] id of a stable project identity.
///
/// A pure function of the identity, so every session numbers the same project
/// the same:
///
/// - [`StableProjectRef::Package`] hashes `(package, version)`; the artifact
///   fingerprint is deliberately not part of the id, matching
///   [`package_project_id`].
/// - [`StableProjectRef::SourceArtifact`] hashes the *logical* URI only, never
///   the source fingerprint (an edit must not renumber the project) and never
///   a filesystem path. A URI that has no scheme or uses `file:` is rejected
///   with [`StableProjectIdError::PhysicalLocation`].
///
/// Ids are 31 bits of digest, so unrelated identities can collide; callers
/// that admit identities must check the universe for an existing owner, as
/// [`ProjectUniverse::register_resolved_project_graph`] does.
///
/// # Errors
///
/// Fails for builtin and session identities, and for physical source URIs.
pub fn stable_project_id(project: &StableProjectRef) -> Result<ResolvedProjectId, StableProjectIdError> {
    match project {
        StableProjectRef::Package { package, version, .. } => Ok(package_project_id(package, version)),
        StableProjectRef::SourceArtifact { logical_uri, .. } => {
            if !is_logical_uri(logical_uri) {
                return Err(StableProjectIdError::PhysicalLocation(logical_uri.to_string()));
            }
            // 0xFF never starts valid UTF-8, so no package `name\0version`
            // input can equal a source input: the two domains are disjoint.
            Ok(ResolvedProjectId::stable(fnv1a(std::iter::once(0xFF).chain(logical_uri.bytes()))))
        }
        StableProjectRef::Builtin { .. } | StableProjectRef::Session { .. } => Err(StableProjectIdError::NotAllocated),
    }
}

/// Whether `uri` is a scheme-qualified logical identifier rather than a
/// filesystem location. Two-letter minimum for the scheme so a Windows drive
/// (`C:\...`) is not mistaken for one; `file:` is physical by definition.
fn is_logical_uri(uri: &str) -> bool {
    let Some((scheme, rest)) = uri.split_once(':') else {
        return false;
    };
    let well_formed = scheme.len() >= 2
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    well_formed && !scheme.eq_ignore_ascii_case("file") && !rest.is_empty()
}

/// 32-bit FNV-1a over `bytes`.
fn fnv1a(bytes: impl IntoIterator<Item = u8>) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// Resolves a project location to its manifest and module world.
///
/// `location` may be an `Archon.toml` file, a package root holding one, or a
/// directory inside a package that is (or contains) the source directory of a
/// development world the package manifest declares, for example
/// `packages/parse/tests`.
pub fn locate_project(location: &Path) -> Result<(PathBuf, World), ProjectError> {
    if location.file_name().is_some_and(|name| name == MANIFEST_FILE_NAME) && location.is_file() {
        return Ok((location.to_path_buf(), World::Production));
    }
    let directory = crate::source::canonicalize_path(location);
    if directory.join(MANIFEST_FILE_NAME).is_file() {
        return Ok((directory.join(MANIFEST_FILE_NAME), World::Production));
    }
    for package_dir in directory.ancestors().skip(1) {
        let manifest_path = package_dir.join(MANIFEST_FILE_NAME);
        if !manifest_path.is_file() {
            continue;
        }
        let ArchonDocument::Package(manifest) = ArchonDocument::load_file(&manifest_path)? else {
            break;
        };
        for kind in DevelopmentKind::ALL {
            if let Some(world) = manifest.development_world(kind)
                && package_dir.join(&world.path).starts_with(&directory)
            {
                return Ok((manifest_path, World::Development(kind)));
            }
        }
        break;
    }
    Err(ProjectError::InvalidProjectManifest(format!(
        "no {MANIFEST_FILE_NAME} in {} and no ancestor manifest declares it as a development world",
        directory.display()
    )))
}

/// Discovers the root of the project world owning `source_path`.
///
/// The nearest ancestor `Archon.toml` decides: a path inside one of its
/// declared development worlds belongs to that world (whose root is its source
/// directory); any other path belongs to the production world (rooted at the
/// manifest directory). The returned root is accepted by
/// [`ProjectUniverse::load_root`].
pub fn discover_owning_project(source_path: &Path) -> Result<Option<PathBuf>, ProjectError> {
    let mut current = if source_path.is_file() {
        source_path.parent().map(|p| p.to_path_buf())
    } else {
        Some(source_path.to_path_buf())
    };

    while let Some(dir) = current {
        let manifest_path = dir.join(MANIFEST_FILE_NAME);
        if manifest_path.is_file() {
            let ArchonDocument::Package(manifest) = ArchonDocument::load_file(&manifest_path)? else {
                return Ok(None);
            };
            let canonical = crate::source::canonicalize_path(source_path);
            let canonical_dir = crate::source::canonicalize_path(&dir);
            for kind in DevelopmentKind::ALL {
                if let Some(world) = manifest.development_world(kind) {
                    let world_root = canonical_dir.join(&world.path);
                    if canonical.starts_with(&world_root) {
                        return Ok(Some(world_root));
                    }
                }
            }
            return Ok(Some(dir));
        }
        current = dir.parent().map(|p| p.to_path_buf());
    }

    Ok(None)
}

/// Discovers the root directory of an enclosing standalone package.
///
/// A standalone package hierarchy is established only by contiguous .telos source files
/// files. It walks up directory ancestors starting from `source_path`'s parent
/// (or `source_path` itself if it is a directory), continuing as long as each
/// directory contains .telos and does not encounter an Archon.toml boundary.
pub fn discover_standalone_package_root(source_path: &Path) -> Option<PathBuf> {
    let canonical = crate::source::canonicalize_path(source_path);
    let mut current_dir = if canonical.is_dir() {
        if !canonical.join(PACKAGE_ROOT_FILE).is_file() {
            return None;
        }
        canonical
    } else if canonical.file_name().is_some_and(|n| n == PACKAGE_ROOT_FILE) {
        canonical.parent()?.to_path_buf()
    } else {
        let parent = canonical.parent()?;
        if !parent.join(PACKAGE_ROOT_FILE).is_file() {
            return None;
        }
        parent.to_path_buf()
    };

    let mut root = current_dir.clone();
    while let Some(parent) = current_dir.parent() {
        if parent.join(MANIFEST_FILE_NAME).is_file() {
            break;
        }
        if parent.join(PACKAGE_ROOT_FILE).is_file() {
            root = parent.to_path_buf();
            current_dir = parent.to_path_buf();
        } else {
            break;
        }
    }

    Some(root)
}
