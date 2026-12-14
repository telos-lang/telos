//! In-process continuation for an explicit standalone manifest and target.
//! The command-line dispatcher remains on Builder::run.

use super::{BuildError, Builder, BuiltPackage, ProjectGraph, ResolvedPackageSource, RootRequest, Toolchain, package_state_dir};
use crate::cli::ArchonError;
use crate::discovery::{InvocationContext, MANIFEST_NAME, discover_context};
use crate::project_session::resolve_standalone;
use crate::target::select_build_target;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use telos_core::toolchain::{BuildAction, CheckDisposition, OutputRequest, PackageOrigin, RetainedPackageCheck, ValidatedBuildPlan};

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileWitness {
    len: u64,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    modified: Option<std::time::SystemTime>,
    blake3: [u8; 32],
}

impl FileWitness {
    fn from_path_and_bytes(path: &Path, bytes: &[u8]) -> io::Result<Self> {
        let meta = fs::metadata(path)?;
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        Ok(Self {
            len: meta.len(),
            #[cfg(unix)]
            dev: meta.dev(),
            #[cfg(unix)]
            ino: meta.ino(),
            modified: meta.modified().ok(),
            blake3: *blake3::hash(bytes).as_bytes(),
        })
    }

    fn matches(&self, path: &Path) -> bool {
        let Ok(meta) = fs::metadata(path) else {
            return false;
        };
        if meta.len() != self.len {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.dev() == self.dev && meta.ino() == self.ino && meta.modified().ok() == self.modified {
                return true;
            }
        }
        #[cfg(not(unix))]
        if meta.modified().ok() == self.modified {
            return true;
        }
        let Ok(mut file) = fs::File::open(path) else {
            return false;
        };
        let mut hasher = blake3::Hasher::new();
        let mut buffer = [0u8; 32768];
        loop {
            match file.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    hasher.update(&buffer[..n]);
                }
                Err(_) => return false,
            }
        }
        *hasher.finalize().as_bytes() == self.blake3
    }
}

/// The definition and the stat/BLAKE3 witness of the bytes that the normal loader actually consumed.
pub struct ResidentToolchain {
    toolchain: Toolchain,
    canonical: PathBuf,
    definition: String,
    universe_witness: FileWitness,
}

fn same_file(path: &Path, expected: &[u8]) -> io::Result<bool> {
    let mut file = fs::File::open(path)?;
    let mut buffer = [0; 32768];
    for chunk in expected.chunks(buffer.len()) {
        file.read_exact(&mut buffer[..chunk.len()])?;
        if &buffer[..chunk.len()] != chunk {
            return Ok(false);
        }
    }
    Ok(file.read(&mut buffer[..1])? == 0)
}

impl ResidentToolchain {
    /// Load the selected toolchain once per owner lifetime.
    pub fn load(directory: &Path) -> Result<Self, ArchonError> {
        let canonical = directory.canonicalize().map_err(|error| ArchonError::Run(error.to_string()))?;
        let (toolchain, definition, universe) = Toolchain::load_inner(directory)?;
        let universe_witness = FileWitness::from_path_and_bytes(&toolchain.universe_authority.path, &universe)
            .map_err(|error| ArchonError::Run(error.to_string()))?;
        Ok(Self {
            toolchain,
            canonical,
            definition,
            universe_witness,
        })
    }

    fn current(&self) -> bool {
        let directory = &self.toolchain.directory;
        directory.canonicalize().ok().as_ref() == Some(&self.canonical)
            && same_file(&directory.join(crate::toolchain::TOOLCHAIN_FILE), self.definition.as_bytes()).unwrap_or(false)
            && self.universe_witness.matches(&self.toolchain.universe_authority.path)
    }
}

/// One serialized source-check client group. No locks survive a request.
pub struct StandaloneCheck<'a> {
    resident: &'a ResidentToolchain,
    manifest: PathBuf,
    output: PathBuf,
    successful: Option<Generation<'a>>,
}

struct Generation<'a> {
    graph: ProjectGraph,
    built: BTreeMap<usize, BuiltPackage>,
    check: RetainedPackageCheck<'a>,
}

fn same_graph(left: &ProjectGraph, right: &ProjectGraph) -> bool {
    left.root() == right.root() && left.nodes == right.nodes && left.resolved.normal_topo_order == right.resolved.normal_topo_order
}

// Retain only unambiguous source trees. Follow path dependencies through the
// normal resolver, but leave nested filesystem aliases to one-shot checks.
fn plain_tree(path: &Path) -> io::Result<bool> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Ok(false);
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if !kind.is_file() && !(kind.is_dir() && plain_tree(&entry.path())?) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn eligible(graph: &ProjectGraph) -> bool {
    let root = &graph.nodes[graph.root()];
    // A build-backed check must still run the ordinary prior probe.
    let state_dir = root.root_dir.join(".telos");
    let current = state_dir.join("current");
    // Run layout and staging maintenance just like the ordinary prior probe.
    let state = if state_dir.exists() {
        let Ok(state) = telos_core::incremental::PackageStateDir::open(&state_dir) else {
            return false;
        };
        Some(state)
    } else {
        None
    };
    let _lock = match &state {
        Some(state) => match state.lock() {
            Ok(lock) => Some(lock),
            Err(_) => return false,
        },
        None => None,
    };
    let no_prior = match fs::read_dir(current) {
        Ok(mut entries) => entries.next().is_none(),
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    };
    drop(_lock);
    no_prior
        && graph.nodes.iter().all(|node| {
            matches!(node.source, ResolvedPackageSource::StandaloneRoot { .. } | ResolvedPackageSource::Path { .. })
                && !RetainedPackageCheck::requires_framework_build(
                    node.manifest.package.name.as_str(),
                    node.manifest.package.namespace.as_str(),
                    &node.root_dir.join(super::SOURCE_DIRECTORY),
                )
                && plain_tree(&node.root_dir.join(super::SOURCE_DIRECTORY)).unwrap_or(false)
        })
}

impl<'a> StandaloneCheck<'a> {
    /// Select one explicit standalone project. Each call repeats resolution
    /// with normal lockfile maintenance and offline local dependencies.
    pub fn new(resident: &'a ResidentToolchain, manifest: PathBuf, output: PathBuf) -> Self {
        Self {
            resident,
            manifest,
            output,
            successful: None,
        }
    }

    fn resolve(&self) -> Result<ProjectGraph, ArchonError> {
        let cwd = std::env::current_dir().map_err(|e| ArchonError::Run(e.to_string()))?;
        if !matches!(discover_context(&cwd, Some(&self.manifest))?, InvocationContext::Standalone(_)) {
            return Err(ArchonError::Run("standalone check requires a standalone manifest".into()));
        }
        let graph = resolve_standalone(Some(&self.manifest), None, false, true)?;
        let root = &graph.nodes[graph.root()];
        if telos_modules::manifest_authority_for(&root.root_dir.join(MANIFEST_NAME)) == telos_modules::ManifestAuthority::CompilerBuiltin {
            return Err(ArchonError::Run("compiler-owned Universe uses its dedicated check".into()));
        }
        Ok(graph)
    }

    /// Check the production target, retrying one unstable view before
    /// falling back to ordinary execution. Never issue a root build.
    pub fn check(&mut self, bin: Option<&str>) -> Result<CheckDisposition, ArchonError> {
        self.check_cancellable(bin, &telos_semantic::db::CancellationToken::new())
    }

    /// Cooperate between package scans and during retained semantic updates.
    /// A lock acquisition or an ordinary freeze already in progress finishes.
    pub fn check_cancellable(&mut self, bin: Option<&str>, cancel: &telos_semantic::db::CancellationToken) -> Result<CheckDisposition, ArchonError> {
        let checkpoint = || cancel.check().map_err(|_| ArchonError::Run("standalone check cancelled".into()));
        for attempt in 0..=2 {
            checkpoint()?;
            let graph = self.resolve()?;
            let root = graph.root();
            let target = select_build_target(&graph.nodes[root].manifest, bin)?;
            let request = RootRequest {
                action: BuildAction::Check,
                target,
            };
            let resident = self.resident;
            if attempt == 2 || !resident.current() || !eligible(&graph) {
                checkpoint()?;
                let fresh = Toolchain::load(&resident.toolchain.directory)?;
                Builder::new(&fresh, &graph, self.output.clone()).run(&request)?;
                return Ok(CheckDisposition::Cold);
            }
            let mut builder = Builder::new(&resident.toolchain, &graph, self.output.clone());
            builder.decodes = Default::default();
            let _scope = builder.decodes.enter();
            let mut candidate = None;
            let result = if let Some(generation) = self.successful.as_mut().filter(|old| same_graph(&graph, &old.graph)) {
                builder.built = generation.built.clone();
                let plans = builder.dependency_plans()?;
                let root_plan = builder.check_plan(&request)?;
                generation.check.resume_if_current(&root_plan, &plans, cancel)
            } else {
                None
            };
            let result = match result {
                Some(result) => result,
                None => {
                    checkpoint()?;
                    builder.built.clear();
                    let mut builds = Vec::new();
                    builder.build_libraries_recording(builder.closure(root), PackageOrigin::Workspace, |pos, plan, report| {
                        builds.push((plan, package_state_dir(&graph.nodes[pos], &self.output), report));
                    })?;
                    checkpoint()?;
                    let plan = builder.check_plan(&request)?;
                    let mut check = RetainedPackageCheck::new(&resident.toolchain.universe, resident.toolchain.limits);
                    let result = check.check(&plan);
                    checkpoint()?;
                    if result.is_ok() && check.bind_freezes(builds) {
                        checkpoint()?;
                        candidate = Some(Generation {
                            graph: graph.clone(),
                            built: builder.built,
                            check,
                        });
                    } else if result.is_ok() && !matches!(result, Ok(CheckDisposition::Cold)) {
                        continue;
                    }
                    result
                }
            };
            let resolved = self.resolve();
            if !resident.current() || !eligible(&graph) || !resolved.as_ref().is_ok_and(|new| same_graph(&graph, new)) {
                self.successful = None;
                continue;
            }
            let disposition = result.map_err(|error| BuildError::Compile {
                package: graph.nodes[root].manifest.package.name.to_string(),
                error: Box::new(error),
            })?;
            if candidate.is_some() {
                self.successful = candidate;
            }
            return Ok(disposition);
        }
        unreachable!("last attempt uses ordinary execution")
    }
}

impl Builder<'_> {
    pub(super) fn check_plan(&self, request: &RootRequest) -> Result<ValidatedBuildPlan, BuildError> {
        Ok(ValidatedBuildPlan::new(self.plan(
            self.graph.root(),
            BuildAction::Check,
            &request.target,
            OutputRequest::CheckOnly,
            PackageOrigin::Workspace,
        ))?)
    }

    fn dependency_plans(&self) -> Result<Vec<(ValidatedBuildPlan, PathBuf)>, BuildError> {
        self.library_order(&self.closure(self.graph.root()))
            .into_iter()
            .map(|pos| {
                let plan = self.library_plan(pos, &PackageOrigin::Workspace)?;
                Ok((plan, package_state_dir(&self.graph.nodes[pos], &self.output_dir)))
            })
            .collect()
    }
}
