//! Provider-backed builtin project interfaces and canonical virtual source identity.

use crate::error::{ModuleLoadError, ModuleResolutionError};
use crate::identity::{ModuleId, ModulePath, SourceId, universe_module_uri};
use crate::interface::UnlinkedModuleInterface;
use crate::source::ModuleKind;
use std::collections::BTreeMap;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use telos_common::source_layout::{PACKAGE_ROOT_FILE, SourceFileName, classify_source_file_name};

#[derive(Clone, Copy, Debug)]
pub struct UniverseNodeSpec {
    pub path: &'static [&'static str],
    pub kind: ModuleKind,
    #[allow(dead_code)]
    pub children: &'static [&'static str],
}

include!(concat!(env!("OUT_DIR"), "/universe_catalog.rs"));

/// Global catalog of universe nodes.
#[derive(Copy, Clone, Debug)]
pub struct UniverseNodes;

/// The canonical catalog of universe nodes.
pub static UNIVERSE_NODES: UniverseNodes = UniverseNodes;

impl std::ops::Deref for UniverseNodes {
    type Target = [UniverseNodeSpec];

    fn deref(&self) -> &Self::Target {
        UniverseSourceProvider::new().nodes()
    }
}

impl<'a> IntoIterator for &'a UniverseNodes {
    type Item = &'a UniverseNodeSpec;
    type IntoIter = std::slice::Iter<'a, UniverseNodeSpec>;

    fn into_iter(self) -> Self::IntoIter {
        self.deref().iter()
    }
}

impl IntoIterator for UniverseNodes {
    type Item = &'static UniverseNodeSpec;
    type IntoIter = std::slice::Iter<'static, UniverseNodeSpec>;

    fn into_iter(self) -> Self::IntoIter {
        UniverseSourceProvider::new().nodes().iter()
    }
}

impl AsRef<[UniverseNodeSpec]> for UniverseNodes {
    fn as_ref(&self) -> &[UniverseNodeSpec] {
        self.deref()
    }
}

/// The source mode under which the Universe was compiled into this binary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UniverseSourceMode {
    /// Universe source is embedded into the binary at compile time.
    Embedded,
    /// Universe source is read from the filesystem at runtime.
    Live,
}

impl std::fmt::Display for UniverseSourceMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Embedded => write!(f, "embedded"),
            Self::Live => write!(f, "live"),
        }
    }
}

/// Environment variable redirecting the live Universe source root.
///
/// Honored only when the binary was built in [`UniverseSourceMode::Live`]; embedded
/// binaries always serve their compiled-in source. It exists so edit fixtures can
/// mutate a copy of the Universe tree instead of the checkout.
pub const UNIVERSE_LIVE_ROOT_ENV: &str = "TELOS_UNIVERSE_LIVE_ROOT";

/// Returns the directory holding the Universe source this binary serves.
///
/// In live mode this is [`UNIVERSE_LIVE_ROOT_ENV`] when set and non-empty, else the
/// checkout's `packages/universe/src` recorded at build time.
pub fn universe_source_root() -> PathBuf {
    if universe_source_mode() == UniverseSourceMode::Live {
        if let Some(root) = std::env::var_os(UNIVERSE_LIVE_ROOT_ENV).filter(|value| !value.is_empty()) {
            return PathBuf::from(root);
        }
    }
    PathBuf::from(UNIVERSE_ROOT_PATH)
}

/// Returns the Universe source mode compiled into this binary.
pub fn universe_source_mode() -> UniverseSourceMode {
    match UNIVERSE_SOURCE_MODE {
        "live" => UniverseSourceMode::Live,
        _ => UniverseSourceMode::Embedded,
    }
}

/// Validates that the current Universe source mode is permitted for toolchain publication.
pub fn validate_toolchain_publication_source_mode() -> Result<(), ToolchainPublicationModeError> {
    if universe_source_mode() == UniverseSourceMode::Live {
        return Err(ToolchainPublicationModeError::LiveModeForbidden);
    }
    Ok(())
}

/// Error returned when publication is attempted with an ineligible source mode.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ToolchainPublicationModeError {
    /// Live mode is forbidden during publication.
    #[error("toolchain publication refused: binary was built with TELOS_UNIVERSE_SOURCE=live; publication requires embedded Universe source")]
    LiveModeForbidden,
}

#[derive(Debug)]
pub(crate) struct LiveTree {
    nodes: &'static [UniverseNodeSpec],
    sources: BTreeMap<Vec<String>, Arc<str>>,
}

impl LiveTree {
    pub(crate) fn discover(root: &Path) -> Result<Self, String> {
        let mut raw_nodes = Vec::new();
        walk_live(root, Vec::new(), &mut raw_nodes)?;
        raw_nodes.sort_by(|a, b| a.path.cmp(&b.path));

        let mut sources = BTreeMap::new();
        let mut specs = Vec::with_capacity(raw_nodes.len());

        for node in raw_nodes {
            let path_parts: Vec<&'static str> = node
                .path
                .iter()
                .map(|p| {
                    let leaked: &'static str = Box::leak(p.clone().into_boxed_str());
                    leaked
                })
                .collect();
            let static_path: &'static [&'static str] = Box::leak(path_parts.into_boxed_slice());

            let child_parts: Vec<&'static str> = node
                .children
                .iter()
                .map(|c| {
                    let leaked: &'static str = Box::leak(c.clone().into_boxed_str());
                    leaked
                })
                .collect();
            let static_children: &'static [&'static str] = Box::leak(child_parts.into_boxed_slice());

            let kind = if node.package { ModuleKind::Package } else { ModuleKind::Module };

            specs.push(UniverseNodeSpec {
                path: static_path,
                kind,
                children: static_children,
            });

            sources.insert(node.path, Arc::from(node.source));
        }

        let nodes: &'static [UniverseNodeSpec] = Box::leak(specs.into_boxed_slice());
        Ok(Self { nodes, sources })
    }
}

struct LiveRawNode {
    path: Vec<String>,
    package: bool,
    source: String,
    children: Vec<String>,
}

fn walk_live(dir: &Path, path: Vec<String>, nodes: &mut Vec<LiveRawNode>) -> Result<(), String> {
    let package_file = dir.join(PACKAGE_ROOT_FILE);
    let package_source = std::fs::read_to_string(&package_file).map_err(|e| format!("cannot read package file {}: {e}", package_file.display()))?;

    let mut subdirs = Vec::new();
    let mut names = Vec::new();
    let mut physical_names = BTreeMap::<String, PathBuf>::new();

    let read_dir = std::fs::read_dir(dir).map_err(|e| format!("cannot read universe directory {}: {e}", dir.display()))?;

    for entry in read_dir {
        let entry = entry.map_err(|e| format!("universe directory entry error: {e}"))?.path();
        let name = entry.file_name().unwrap().to_string_lossy().into_owned();

        if entry.is_dir() {
            if name == ".telos" || name.starts_with('.') {
                continue;
            }
            let normalized = component_name(&name);
            record_name_live(&mut physical_names, &normalized, &entry, dir)?;
            names.push(normalized.clone());
            subdirs.push((normalized, entry));
        } else if entry.is_file() {
            let source_stem = match classify_source_file_name(&name) {
                SourceFileName::PackageRoot => continue,
                SourceFileName::Main => "main",
                SourceFileName::Module(stem) => stem,
                SourceFileName::ForbiddenPackageRoot(forbidden) => {
                    return Err(format!("forbidden package-root source filename `{forbidden}` under {}", dir.display()));
                }
                SourceFileName::NotSource => continue,
            };
            let stem = component_name(source_stem);
            record_name_live(&mut physical_names, &stem, &entry, dir)?;
            names.push(stem.clone());
            let source = std::fs::read_to_string(&entry).map_err(|e| format!("cannot read module file {}: {e}", entry.display()))?;
            nodes.push(LiveRawNode {
                path: [path.clone(), vec![stem]].concat(),
                package: false,
                source,
                children: Vec::new(),
            });
        }
    }

    let children = ordered_live(names, &package_source);
    nodes.push(LiveRawNode {
        path: path.clone(),
        package: true,
        source: package_source,
        children,
    });

    for (name, sub) in subdirs {
        walk_live(&sub, [path.clone(), vec![name]].concat(), nodes)?;
    }

    Ok(())
}

fn component_name(name: &str) -> String {
    name.replace('-', "_")
}

fn ordered_live(mut found: Vec<String>, package_source: &str) -> Vec<String> {
    found.sort();
    let mut out = Vec::new();
    for line in package_source.lines() {
        if let Some(rest) = line.trim().strip_prefix("expose .") {
            let name = rest.split_whitespace().next().unwrap_or("").to_string();
            if let Some(index) = found.iter().position(|candidate| *candidate == name) {
                out.push(found.remove(index));
            }
        }
    }
    out.extend(found);
    out
}

fn record_name_live(names: &mut BTreeMap<String, PathBuf>, normalized: &str, path: &Path, parent: &Path) -> Result<(), String> {
    if let Some(previous) = names.insert(normalized.to_owned(), path.to_path_buf()) {
        return Err(format!(
            "canonical Universe source paths normalize to the same module `{normalized}` under {}: {} and {}",
            parent.display(),
            previous.display(),
            path.display()
        ));
    }
    Ok(())
}

#[derive(Clone, Debug)]
enum Source {
    Embedded,
    Live { root: PathBuf, tree: Arc<OnceLock<Arc<LiveTree>>> },
}

static GLOBAL_LIVE_TREE: std::sync::LazyLock<Arc<OnceLock<Arc<LiveTree>>>> = std::sync::LazyLock::new(|| Arc::new(OnceLock::new()));

/// Toolchain-owned source/interface authority for the Universe package.
#[derive(Clone, Debug)]
pub struct UniverseSourceProvider {
    source: Source,
    #[cfg(feature = "test-support")]
    test_source_overrides: Arc<BTreeMap<ModuleId, Arc<str>>>,
}

impl Default for UniverseSourceProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl UniverseSourceProvider {
    pub fn new() -> Self {
        let source = match universe_source_mode() {
            UniverseSourceMode::Embedded => Source::Embedded,
            UniverseSourceMode::Live => Source::Live {
                root: universe_source_root(),
                tree: Arc::clone(&GLOBAL_LIVE_TREE),
            },
        };
        Self {
            source,
            #[cfg(feature = "test-support")]
            test_source_overrides: Arc::new(BTreeMap::new()),
        }
    }

    /// Creates a provider backed by a live tree discovered at `root`.
    pub fn with_live_root(root: PathBuf) -> Self {
        Self {
            source: Source::Live {
                root,
                tree: Arc::new(OnceLock::new()),
            },
            #[cfg(feature = "test-support")]
            test_source_overrides: Arc::new(BTreeMap::new()),
        }
    }

    /// Creates a test-only provider that overrides source text for one canonical
    /// Universe module while preserving its existing module/source identity.
    ///
    /// This is a fixture seam, not a production source customization API.
    #[cfg(feature = "test-support")]
    pub fn with_test_source_override(module: ModuleId, text: Arc<str>) -> Result<Self, ModuleLoadError> {
        let provider = Self {
            source: match universe_source_mode() {
                UniverseSourceMode::Embedded => Source::Embedded,
                UniverseSourceMode::Live => Source::Live {
                    root: universe_source_root(),
                    tree: Arc::clone(&GLOBAL_LIVE_TREE),
                },
            },
            test_source_overrides: Arc::new(BTreeMap::from([(module.clone(), text)])),
        };
        provider.validate_id(&module)?;
        Ok(provider)
    }

    pub fn is_canonical(&self) -> bool {
        !self.has_test_source_overrides()
    }

    pub(crate) fn has_test_source_overrides(&self) -> bool {
        #[cfg(feature = "test-support")]
        {
            !self.test_source_overrides.is_empty()
        }
        #[cfg(not(feature = "test-support"))]
        {
            false
        }
    }

    /// Canonical virtual identity used by diagnostics/LSP for builtin documents.
    pub fn source_id(&self, id: &ModuleId) -> Result<SourceId, ModuleLoadError> {
        self.validate_id(id)?;
        let uri = universe_module_uri(id).ok_or_else(|| ModuleResolutionError::ModuleNotFound(format!("{id} is not a Universe module")))?;
        Ok(SourceId(uri.into()))
    }

    /// Loads immutable public interface of builtin node derived from canonical source.
    pub fn load_interface(&self, id: &ModuleId) -> Result<UnlinkedModuleInterface, ModuleLoadError> {
        self.validate_id(id)?;
        crate::builtin_interface::BuiltinInterfaceBuilder::build(self, id)
    }

    /// Loads the parsed module unit for a builtin node.
    pub fn load_parsed(&self, id: &ModuleId) -> Result<std::sync::Arc<crate::source::ParsedModuleUnit>, ModuleLoadError> {
        self.validate_id(id)?;
        crate::builtin_interface::BuiltinInterfaceBuilder::load_parsed(self, id)
    }

    /// Returns the source text for a canonical Universe module.
    pub fn source_text(&self, id: &ModuleId) -> Result<std::sync::Arc<str>, ModuleLoadError> {
        if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_some() {
            panic!("UniverseSourceProvider::source_text attempted while source bootstrap is denied by TELOS_DENY_SOURCE_BOOTSTRAP");
        }
        self.validate_id(id)?;
        let _node = self
            .node_spec(&id.path)
            .ok_or_else(|| ModuleResolutionError::ModuleNotFound(format!("Universe module {id} is not part of the Universe graph")))?;

        #[cfg(feature = "test-support")]
        if let Some(text) = self.test_source_overrides.get(id) {
            return Ok(text.clone());
        }

        match &self.source {
            Source::Embedded => {
                let components = id.path.components();
                let content = embedded_source(&components.iter().map(|component| component.as_str()).collect::<Vec<_>>())
                    .ok_or_else(|| ModuleResolutionError::ModuleNotFound(format!("builtin source for {id} not found")))?;
                Ok(Arc::from(content))
            }
            Source::Live { root, tree } => {
                let live = tree.get_or_init(|| {
                    Arc::new(LiveTree::discover(root).unwrap_or_else(|e| panic!("failed to discover universe live tree at {}: {e}", root.display())))
                });
                let key: Vec<String> = id.path.components().iter().map(|c| c.as_str().to_string()).collect();
                let content = live
                    .sources
                    .get(&key)
                    .ok_or_else(|| ModuleResolutionError::ModuleNotFound(format!("builtin live source for {id} not found")))?;
                Ok(content.clone())
            }
        }
    }

    /// Build-time source identity is available only for an unmodified
    /// embedded provider. It does not read source or initialize the live tree.
    pub fn embedded_source_digest(&self) -> Option<telos_compiler_artifact::digest::ArtifactDigest> {
        if self.is_canonical() && matches!(&self.source, Source::Embedded) {
            EMBEDDED_UNIVERSE_SOURCE_DIGEST.map(telos_compiler_artifact::digest::ArtifactDigest::from_bytes)
        } else {
            None
        }
    }

    /// Exact digest of the complete immutable provider snapshot, using the
    /// Universe artifact's source framing. Source read failures cannot turn
    /// into a partial source identity. Honors the source-bootstrap guard.
    pub fn source_digest(&self) -> Result<telos_compiler_artifact::digest::ArtifactDigest, ModuleLoadError> {
        use telos_compiler_artifact::digest::{ArtifactHasher, DOMAIN_SOURCE};
        let mut sources = BTreeMap::new();
        for node in self.nodes() {
            let path = ModulePath::from_components(
                node.path
                    .iter()
                    .map(|part| crate::identity::ModuleComponent::from_identifier(part).expect("canonical Universe component"))
                    .collect::<Vec<_>>(),
            );
            let module = ModuleId::universe(path);
            let source = self.source_text(&module)?;
            sources.insert(module, source);
        }
        let mut hash = ArtifactHasher::new_domain(DOMAIN_SOURCE);
        for (module, source) in sources {
            let module = module.to_string();
            hash.write_u64(module.len() as u64);
            hash.write(module.as_bytes());
            hash.write_u64(source.len() as u64);
            hash.write(source.as_bytes());
        }
        Ok(hash.finalize())
    }

    /// Returns whether a canonical module path exists in this builtin graph.
    pub fn contains(&self, path: &ModulePath) -> bool {
        self.node_spec(path).is_some()
    }

    /// Returns the source-unit kind for a canonical builtin path.
    pub fn kind(&self, path: &ModulePath) -> Option<ModuleKind> {
        self.node_spec(path).map(|node| node.kind)
    }

    fn node_spec(&self, path: &ModulePath) -> Option<&'static UniverseNodeSpec> {
        let expected = path.components().iter().map(|component| component.as_str()).collect::<Vec<_>>();
        self.nodes().iter().find(|node| node.path == expected.as_slice())
    }

    pub fn nodes(&self) -> &'static [UniverseNodeSpec] {
        match &self.source {
            Source::Embedded => EMBEDDED_UNIVERSE_NODES,
            Source::Live { root, tree } => {
                let live = tree.get_or_init(|| {
                    Arc::new(LiveTree::discover(root).unwrap_or_else(|e| panic!("failed to discover universe live tree at {}: {e}", root.display())))
                });
                live.nodes
            }
        }
    }

    fn validate_id(&self, id: &ModuleId) -> Result<(), ModuleLoadError> {
        if !id.project.is_universe() {
            return Err(ModuleResolutionError::ModuleNotFound(format!("{id} does not belong to Universe package")).into());
        }
        Ok(())
    }
}
