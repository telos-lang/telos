//! Multi-root workspace topology and loader for Archon.
//!
//! Conforms to WS-I1 through WS-I6:
//! A workspace is defined by a virtual `Archon.toml` declaring `[workspace]`.
//! It manages a bounded set of member packages discovered via explicit paths
//! or deterministic single-segment globs (`packages/*`), enforcing that
//! members do not nest, escape the workspace root, contain symlinks, or duplicate
//! package identities.

use crate::diagnostics::{ArchonDiagnostic, suggest_closest_name};
use crate::lockfile::LOCKFILE_NAME;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::ops::Range;
use std::path::{Component, Path, PathBuf};
use telos_modules::manifest::{
    ArchonDocument, Manifest, ManifestResolutionDigest, PackageName, WorkspaceManifest, WorkspaceMemberPattern,
};
use thiserror::Error;

/// Stable identifier for a workspace member in deterministic order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
pub struct WorkspaceMemberId(pub u32);

impl WorkspaceMemberId {
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// A resolved member package within a workspace.
#[derive(Clone, Debug)]
pub struct WorkspaceMember {
    pub id: WorkspaceMemberId,
    pub relative_root: PathBuf,
    pub canonical_root: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: Manifest,
    pub resolution_digest: ManifestResolutionDigest,
    pub declared_span: Option<Range<usize>>,
}

/// Loaded workspace authority model.
#[derive(Clone, Debug)]
pub struct Workspace {
    pub root_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: WorkspaceManifest,
    pub members: Box<[WorkspaceMember]>,
    pub by_name: BTreeMap<PackageName, WorkspaceMemberId>,
    pub by_root: HashMap<PathBuf, WorkspaceMemberId>,
}

impl Workspace {
    /// Returns the root directory of the workspace.
    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// Returns the path to the workspace `Archon.toml`.
    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    /// Accesses a member by its ID.
    pub fn get_member(&self, id: WorkspaceMemberId) -> &WorkspaceMember {
        &self.members[id.index()]
    }

    /// Finds a member by its normalized package name.
    pub fn find_member_by_name(&self, name: &PackageName) -> Option<&WorkspaceMember> {
        self.by_name.get(name).map(|&id| self.get_member(id))
    }

    /// Finds a member by its canonical root directory.
    pub fn find_member_by_root(&self, root: &Path) -> Option<&WorkspaceMember> {
        self.by_root.get(root).map(|&id| self.get_member(id))
    }
}

/// Errors occurring during workspace manifest parsing or topology loading.
#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("workspace manifest at `{manifest_path}` is invalid: {message}")]
    ManifestInvalid {
        manifest_path: PathBuf,
        manifest_source: Option<String>,
        message: String,
        span: Option<Range<usize>>,
    },

    #[error("workspace member `{pattern}` was not found")]
    MemberNotFound {
        workspace_manifest: PathBuf,
        pattern: String,
        span: Option<Range<usize>>,
        suggestion: Option<String>,
    },

    #[error("workspace member at `{member_manifest}` is not a valid package: {reason}")]
    MemberNotPackage {
        workspace_manifest: PathBuf,
        member_manifest: PathBuf,
        span: Option<Range<usize>>,
        reason: String,
    },

    #[error("workspace member `{pattern}` escapes workspace root: {reason}")]
    MemberOutsideRoot {
        workspace_manifest: PathBuf,
        pattern: String,
        span: Option<Range<usize>>,
        reason: String,
    },

    #[error("workspace member path `{path}` contains or is a symlink")]
    MemberSymlink {
        workspace_manifest: PathBuf,
        path: PathBuf,
        span: Option<Range<usize>>,
    },

    #[error("workspace member at `{canonical_root}` declared multiple times")]
    MemberDuplicate {
        workspace_manifest: PathBuf,
        canonical_root: PathBuf,
        first_pattern: String,
        second_pattern: String,
        span: Option<Range<usize>>,
    },

    #[error("duplicate package `{package_name}` declared in workspace")]
    PackageDuplicate {
        workspace_manifest: PathBuf,
        package_name: String,
        first_manifest: PathBuf,
        second_manifest: PathBuf,
        span: Option<Range<usize>>,
    },

    #[error("workspace member `{inner_root}` is nested inside `{outer_root}`")]
    NestedMember {
        workspace_manifest: PathBuf,
        outer_root: PathBuf,
        inner_root: PathBuf,
        span: Option<Range<usize>>,
    },

    #[error("workspace member `{member_name}` has a local lockfile at `{lockfile_path}`")]
    MemberLockfile {
        workspace_manifest: PathBuf,
        member_name: String,
        lockfile_path: PathBuf,
    },

    #[error("default member `{package_name}` is not a declared workspace member")]
    DefaultMemberNotFound {
        workspace_manifest: PathBuf,
        package_name: String,
        span: Option<Range<usize>>,
        suggestion: Option<String>,
    },

    #[error("I/O error loading workspace: {0}")]
    Io(#[from] std::io::Error),
}

impl WorkspaceError {
    /// Stable ARCHON-* diagnostic code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::ManifestInvalid { .. } => "ARCHON-WORKSPACE-MANIFEST-INVALID",
            Self::MemberNotFound { .. } => "ARCHON-WORKSPACE-MEMBER-NOT-FOUND",
            Self::MemberNotPackage { .. } => "ARCHON-WORKSPACE-MEMBER-NOT-PACKAGE",
            Self::MemberOutsideRoot { .. } => "ARCHON-WORKSPACE-MEMBER-OUTSIDE-ROOT",
            Self::MemberSymlink { .. } => "ARCHON-WORKSPACE-MEMBER-SYMLINK",
            Self::MemberDuplicate { .. } => "ARCHON-WORKSPACE-MEMBER-DUPLICATE",
            Self::PackageDuplicate { .. } => "ARCHON-WORKSPACE-PACKAGE-DUPLICATE",
            Self::NestedMember { .. } => "ARCHON-WORKSPACE-NESTED-MEMBER",
            Self::MemberLockfile { .. } => "ARCHON-WORKSPACE-MEMBER-LOCKFILE",
            Self::DefaultMemberNotFound { .. } => "ARCHON-WORKSPACE-MANIFEST-INVALID",
            Self::Io(_) => "ARCHON-WORKSPACE-IO",
        }
    }

    /// Converts this error into a rich structured [`ArchonDiagnostic`].
    pub fn to_diagnostic(&self) -> ArchonDiagnostic {
        match self {
            Self::ManifestInvalid {
                manifest_path,
                manifest_source,
                message,
                span,
            } => {
                let mut diag = ArchonDiagnostic::new(self.code(), format!("workspace manifest is invalid: {message}"))
                    .with_manifest(manifest_path);
                if let Some(src) = manifest_source {
                    diag = diag.with_manifest_source(src);
                }
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                diag
            }
            Self::MemberNotFound {
                workspace_manifest,
                pattern,
                span,
                suggestion,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!("workspace member path `{pattern}` was not found"),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                if let Some(sugg) = suggestion {
                    diag = diag.with_help(format!("did you mean `{sugg}`?"));
                }
                diag
            }
            Self::MemberNotPackage {
                workspace_manifest,
                member_manifest,
                span,
                reason,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!(
                        "workspace member at `{}` is not a valid package: {reason}",
                        member_manifest.display()
                    ),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                diag
            }
            Self::MemberOutsideRoot {
                workspace_manifest,
                pattern,
                span,
                reason,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!("workspace member `{pattern}` escapes workspace root: {reason}"),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                diag
            }
            Self::MemberSymlink {
                workspace_manifest,
                path,
                span,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!(
                        "workspace member path `{}` contains or is a symlink, which is prohibited",
                        path.display()
                    ),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                diag
            }
            Self::MemberDuplicate {
                workspace_manifest,
                canonical_root,
                first_pattern,
                second_pattern,
                span,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!(
                        "directory `{}` is declared multiple times as a workspace member (by `{first_pattern}` and `{second_pattern}`)",
                        canonical_root.display()
                    ),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                diag
            }
            Self::PackageDuplicate {
                workspace_manifest,
                package_name,
                first_manifest,
                second_manifest,
                span,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!(
                        "duplicate package `{package_name}` declared in workspace (in `{}` and `{}`)",
                        first_manifest.display(),
                        second_manifest.display()
                    ),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                diag
            }
            Self::NestedMember {
                workspace_manifest,
                outer_root,
                inner_root,
                span,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!(
                        "workspace member `{}` is nested inside member `{}`",
                        inner_root.display(),
                        outer_root.display()
                    ),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                diag
            }
            Self::MemberLockfile {
                workspace_manifest,
                member_name,
                lockfile_path,
            } => ArchonDiagnostic::new(
                self.code(),
                format!(
                    "member package `{member_name}` has a local `Archon.lock` at `{}`; workspace members must use the root workspace `Archon.lock`",
                    lockfile_path.display()
                ),
            )
            .with_manifest(workspace_manifest)
            .with_help(format!(
                "remove `{}` and run archon from the workspace root",
                lockfile_path.display()
            )),
            Self::DefaultMemberNotFound {
                workspace_manifest,
                package_name,
                span,
                suggestion,
            } => {
                let mut diag = ArchonDiagnostic::new(
                    self.code(),
                    format!("default member package `{package_name}` is not a declared workspace member"),
                )
                .with_manifest(workspace_manifest);
                if let Some(sp) = span {
                    diag = diag.with_span(sp.clone());
                }
                if let Some(sugg) = suggestion {
                    diag = diag.with_help(format!("did you mean `{sugg}`?"));
                }
                diag
            }
            Self::Io(io_err) => ArchonDiagnostic::new(self.code(), format!("I/O error loading workspace: {io_err}")),
        }
    }
}

/// Workspace discovery and member loading orchestrator.
pub struct WorkspaceLoader;

impl WorkspaceLoader {
    /// Loads and validates a workspace from its root directory.
    pub fn load_from_root(workspace_root: &Path) -> Result<Workspace, WorkspaceError> {
        let canonical_workspace_root = workspace_root.canonicalize()?;
        let manifest_path = canonical_workspace_root.join(crate::discovery::MANIFEST_NAME);
        if !manifest_path.is_file() {
            return Err(WorkspaceError::ManifestInvalid {
                manifest_path: manifest_path.clone(),
                manifest_source: None,
                message: "Archon.toml not found at workspace root".into(),
                span: None,
            });
        }

        let manifest_text = fs::read_to_string(&manifest_path)?;
        let doc = ArchonDocument::parse(&manifest_text).map_err(|e| WorkspaceError::ManifestInvalid {
            manifest_path: manifest_path.clone(),
            manifest_source: Some(manifest_text.clone()),
            message: e.to_string(),
            span: None,
        })?;

        let ws_manifest = match doc {
            ArchonDocument::Workspace(ws) => ws,
            ArchonDocument::Package(_) => {
                return Err(WorkspaceError::ManifestInvalid {
                    manifest_path,
                    manifest_source: Some(manifest_text),
                    message: "expected virtual `[workspace]` manifest, but found `[package]`".into(),
                    span: None,
                });
            }
        };

        // 1. Expand and validate exclude patterns first
        let mut excluded_dirs = HashSet::new();
        for exclude_pat in &ws_manifest.exclude {
            validate_pattern_syntax(exclude_pat, &manifest_path)?;
            let raw = exclude_pat.as_str();

            if raw == "*" {
                if let Ok(entries) = fs::read_dir(&canonical_workspace_root) {
                    for entry in entries.flatten() {
                        if entry.path().is_dir() {
                            excluded_dirs.insert(entry.path());
                            if let Ok(canonical) = entry.path().canonicalize() {
                                excluded_dirs.insert(canonical);
                            }
                        }
                    }
                }
            } else if let Some(prefix) = raw.strip_suffix("/*") {
                let prefix_dir = canonical_workspace_root.join(prefix);
                if prefix_dir.is_dir() {
                    if let Ok(entries) = fs::read_dir(&prefix_dir) {
                        for entry in entries.flatten() {
                            if entry.path().is_dir() {
                                excluded_dirs.insert(entry.path());
                                if let Ok(canonical) = entry.path().canonicalize() {
                                    excluded_dirs.insert(canonical);
                                }
                            }
                        }
                    }
                }
            } else {
                let rel = PathBuf::from(raw);
                let abs = canonical_workspace_root.join(&rel);
                excluded_dirs.insert(rel);
                excluded_dirs.insert(abs.clone());
                if let Ok(canonical) = abs.canonicalize() {
                    excluded_dirs.insert(canonical);
                }
            }
        }

        // 2. Expand members patterns
        struct CandidateMember {
            relative_root: PathBuf,
            canonical_root: PathBuf,
            declared_span: Option<Range<usize>>,
        }

        let mut candidates = Vec::new();
        let mut seen_canonical_roots: HashMap<PathBuf, (String, Option<Range<usize>>)> = HashMap::new();

        for member_pat in &ws_manifest.members {
            validate_pattern_syntax(member_pat, &manifest_path)?;
            let raw = member_pat.as_str();

            if raw == "*" || raw.ends_with("/*") {
                let (prefix_rel, is_root_glob) = if raw == "*" {
                    (PathBuf::new(), true)
                } else {
                    (PathBuf::from(raw.strip_suffix("/*").unwrap()), false)
                };

                let prefix_abs = canonical_workspace_root.join(&prefix_rel);
                check_no_symlinks(&canonical_workspace_root, &prefix_rel, member_pat.span.clone(), &manifest_path)?;

                if !prefix_abs.is_dir() {
                    return Err(WorkspaceError::MemberNotFound {
                        workspace_manifest: manifest_path,
                        pattern: raw.to_string(),
                        span: member_pat.span.clone(),
                        suggestion: None,
                    });
                }

                let mut entries = fs::read_dir(&prefix_abs)?
                    .filter_map(|e| e.ok())
                    .collect::<Vec<_>>();
                entries.sort_by_key(|e| e.file_name());

                for entry in entries {
                    let entry_path = entry.path();
                    let file_name = entry.file_name();
                    let rel_entry = if is_root_glob {
                        PathBuf::from(&file_name)
                    } else {
                        prefix_rel.join(&file_name)
                    };

                    // Check for symlinks first
                    if let Ok(meta) = fs::symlink_metadata(&entry_path) {
                        if meta.file_type().is_symlink() {
                            let is_excluded = excluded_dirs.contains(&rel_entry)
                                || excluded_dirs.contains(&entry_path)
                                || entry_path
                                    .canonicalize()
                                    .map(|c| excluded_dirs.contains(&c))
                                    .unwrap_or(false);
                            if !is_excluded {
                                return Err(WorkspaceError::MemberSymlink {
                                    workspace_manifest: manifest_path,
                                    path: entry_path,
                                    span: member_pat.span.clone(),
                                });
                            }
                        }
                    }

                    if !entry_path.is_dir() {
                        continue;
                    }

                    // Check if excluded before loading manifest
                    if excluded_dirs.contains(&rel_entry)
                        || excluded_dirs.contains(&entry_path)
                        || entry_path
                            .canonicalize()
                            .map(|c| excluded_dirs.contains(&c))
                            .unwrap_or(false)
                    {
                        continue;
                    }

                    // For single-segment globs, subdirectories without Archon.toml are skipped
                    if !entry_path.join(crate::discovery::MANIFEST_NAME).is_file() {
                        continue;
                    }

                    let canonical_root = entry_path.canonicalize()?;
                    if !canonical_root.starts_with(&canonical_workspace_root) || canonical_root == canonical_workspace_root {
                        return Err(WorkspaceError::MemberOutsideRoot {
                            workspace_manifest: manifest_path,
                            pattern: raw.to_string(),
                            span: member_pat.span.clone(),
                            reason: "member root does not reside within workspace".into(),
                        });
                    }

                    if let Some((first_pat, _)) = seen_canonical_roots.get(&canonical_root) {
                        return Err(WorkspaceError::MemberDuplicate {
                            workspace_manifest: manifest_path,
                            canonical_root,
                            first_pattern: first_pat.clone(),
                            second_pattern: raw.to_string(),
                            span: member_pat.span.clone(),
                        });
                    }

                    seen_canonical_roots.insert(canonical_root.clone(), (raw.to_string(), member_pat.span.clone()));
                    candidates.push(CandidateMember {
                        relative_root: rel_entry,
                        canonical_root,
                        declared_span: member_pat.span.clone(),
                    });
                }
            } else {
                // Explicit member path
                let rel_path = PathBuf::from(raw);
                let abs_path = canonical_workspace_root.join(&rel_path);

                if excluded_dirs.contains(&rel_path)
                    || excluded_dirs.contains(&abs_path)
                    || abs_path
                        .canonicalize()
                        .map(|c| excluded_dirs.contains(&c))
                        .unwrap_or(false)
                {
                    continue;
                }

                check_no_symlinks(&canonical_workspace_root, &rel_path, member_pat.span.clone(), &manifest_path)?;

                if !abs_path.is_dir() {
                    let parent = abs_path.parent().unwrap_or(&canonical_workspace_root);
                    let siblings = if let Ok(entries) = fs::read_dir(parent) {
                        entries
                            .flatten()
                            .filter(|e| e.path().is_dir())
                            .filter_map(|e| e.file_name().into_string().ok())
                            .collect::<Vec<_>>()
                    } else {
                        Vec::new()
                    };
                    let bad_name = rel_path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    let sugg = suggest_closest_name(bad_name, siblings.iter().map(|s| s.as_str())).map(|s| {
                        if let Some(p) = rel_path.parent() {
                            if p.as_os_str().is_empty() {
                                s
                            } else {
                                format!("{}/{}", p.display(), s)
                            }
                        } else {
                            s
                        }
                    });

                    return Err(WorkspaceError::MemberNotFound {
                        workspace_manifest: manifest_path,
                        pattern: raw.to_string(),
                        span: member_pat.span.clone(),
                        suggestion: sugg,
                    });
                }

                let member_manifest = abs_path.join(crate::discovery::MANIFEST_NAME);
                if !member_manifest.is_file() {
                    return Err(WorkspaceError::MemberNotPackage {
                        workspace_manifest: manifest_path,
                        member_manifest,
                        span: member_pat.span.clone(),
                        reason: "directory does not contain Archon.toml".into(),
                    });
                }

                let canonical_root = abs_path.canonicalize()?;
                if !canonical_root.starts_with(&canonical_workspace_root) || canonical_root == canonical_workspace_root {
                    return Err(WorkspaceError::MemberOutsideRoot {
                        workspace_manifest: manifest_path,
                        pattern: raw.to_string(),
                        span: member_pat.span.clone(),
                        reason: "member root does not reside within workspace".into(),
                    });
                }

                if let Some((first_pat, _)) = seen_canonical_roots.get(&canonical_root) {
                    return Err(WorkspaceError::MemberDuplicate {
                        workspace_manifest: manifest_path,
                        canonical_root,
                        first_pattern: first_pat.clone(),
                        second_pattern: raw.to_string(),
                        span: member_pat.span.clone(),
                    });
                }

                seen_canonical_roots.insert(canonical_root.clone(), (raw.to_string(), member_pat.span.clone()));
                candidates.push(CandidateMember {
                    relative_root: rel_path,
                    canonical_root,
                    declared_span: member_pat.span.clone(),
                });
            }
        }

        // 3. Sort expanded candidates deterministically by relative_root
        candidates.sort_by(|a, b| a.relative_root.cmp(&b.relative_root));

        // 4. Check all pairs of member roots for nesting
        for i in 0..candidates.len() {
            for j in 0..candidates.len() {
                if i != j && candidates[j].canonical_root.starts_with(&candidates[i].canonical_root) {
                    return Err(WorkspaceError::NestedMember {
                        workspace_manifest: manifest_path,
                        outer_root: candidates[i].relative_root.clone(),
                        inner_root: candidates[j].relative_root.clone(),
                        span: candidates[j].declared_span.clone(),
                    });
                }
            }
        }

        // 5. Parse member manifests and assign WorkspaceMemberId(0..N)
        let mut members: Vec<WorkspaceMember> = Vec::with_capacity(candidates.len());
        let mut by_name: BTreeMap<PackageName, WorkspaceMemberId> = BTreeMap::new();
        let mut by_root: HashMap<PathBuf, WorkspaceMemberId> = HashMap::new();

        for (idx, candidate) in candidates.into_iter().enumerate() {
            let id = WorkspaceMemberId(idx as u32);
            let member_lockfile = candidate.canonical_root.join(LOCKFILE_NAME);
            if member_lockfile.is_file() {
                let member_name = candidate
                    .relative_root
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");
                return Err(WorkspaceError::MemberLockfile {
                    workspace_manifest: manifest_path,
                    member_name: member_name.to_string(),
                    lockfile_path: member_lockfile,
                });
            }

            let member_manifest_path = candidate.canonical_root.join(crate::discovery::MANIFEST_NAME);
            let member_doc = ArchonDocument::load_file(&member_manifest_path).map_err(|e| {
                WorkspaceError::MemberNotPackage {
                    workspace_manifest: manifest_path.clone(),
                    member_manifest: member_manifest_path.clone(),
                    span: candidate.declared_span.clone(),
                    reason: e.to_string(),
                }
            })?;

            let manifest = match member_doc {
                ArchonDocument::Package(m) => m,
                ArchonDocument::Workspace(_) => {
                    return Err(WorkspaceError::MemberNotPackage {
                        workspace_manifest: manifest_path,
                        member_manifest: member_manifest_path,
                        span: candidate.declared_span,
                        reason: "member manifest declares `[workspace]` instead of `[package]`".into(),
                    });
                }
            };

            if let Some(&existing_id) = by_name.get(&manifest.package.name) {
                let first_member = &members[existing_id.index()];
                return Err(WorkspaceError::PackageDuplicate {
                    workspace_manifest: manifest_path,
                    package_name: manifest.package.name.as_str().to_string(),
                    first_manifest: first_member.manifest_path.clone(),
                    second_manifest: member_manifest_path,
                    span: candidate.declared_span,
                });
            }

            let resolution_digest = manifest.resolution_digest();
            by_name.insert(manifest.package.name.clone(), id);
            by_root.insert(candidate.canonical_root.clone(), id);

            members.push(WorkspaceMember {
                id,
                relative_root: candidate.relative_root,
                canonical_root: candidate.canonical_root,
                manifest_path: member_manifest_path,
                manifest,
                resolution_digest,
                declared_span: candidate.declared_span,
            });
        }

        // 6. Validate default_members
        for (default_pkg, span) in &ws_manifest.default_member_spans {
            if !by_name.contains_key(default_pkg) {
                let available = by_name.keys().map(|p| p.as_str()).collect::<Vec<_>>();
                let sugg = suggest_closest_name(default_pkg.as_str(), available);
                return Err(WorkspaceError::DefaultMemberNotFound {
                    workspace_manifest: manifest_path,
                    package_name: default_pkg.as_str().to_string(),
                    span: span.clone(),
                    suggestion: sugg,
                });
            }
        }

        Ok(Workspace {
            root_dir: canonical_workspace_root,
            manifest_path,
            manifest: ws_manifest,
            members: members.into_boxed_slice(),
            by_name,
            by_root,
        })
    }
}

fn validate_pattern_syntax(pattern: &WorkspaceMemberPattern, ws_manifest: &Path) -> Result<(), WorkspaceError> {
    let raw = pattern.as_str();

    if raw.is_empty() || Path::new(raw).is_absolute() || raw.starts_with('/') || raw.starts_with('\\') {
        return Err(WorkspaceError::MemberOutsideRoot {
            workspace_manifest: ws_manifest.to_path_buf(),
            pattern: raw.to_string(),
            span: pattern.span.clone(),
            reason: "absolute paths are not allowed".into(),
        });
    }

    let p = Path::new(raw);
    for comp in p.components() {
        match comp {
            Component::ParentDir => {
                return Err(WorkspaceError::MemberOutsideRoot {
                    workspace_manifest: ws_manifest.to_path_buf(),
                    pattern: raw.to_string(),
                    span: pattern.span.clone(),
                    reason: "parent directory escape `..` is not allowed".into(),
                });
            }
            Component::CurDir => {
                return Err(WorkspaceError::MemberOutsideRoot {
                    workspace_manifest: ws_manifest.to_path_buf(),
                    pattern: raw.to_string(),
                    span: pattern.span.clone(),
                    reason: "current directory `.` is not allowed in member patterns".into(),
                });
            }
            _ => {}
        }
    }

    if raw.contains("**") || raw.contains('?') || raw.contains('[') || raw.contains(']') {
        return Err(WorkspaceError::ManifestInvalid {
            manifest_path: ws_manifest.to_path_buf(),
            manifest_source: None,
            message: format!("unsupported glob syntax in pattern `{raw}`"),
            span: pattern.span.clone(),
        });
    }

    if raw.contains('*') {
        if raw != "*" && !raw.ends_with("/*") {
            return Err(WorkspaceError::ManifestInvalid {
                manifest_path: ws_manifest.to_path_buf(),
                manifest_source: None,
                message: format!("wildcard `*` is only supported as the entire pattern (`*`) or as a final segment (`/*`) in `{raw}`"),
                span: pattern.span.clone(),
            });
        }
        if raw.chars().filter(|&c| c == '*').count() > 1 {
            return Err(WorkspaceError::ManifestInvalid {
                manifest_path: ws_manifest.to_path_buf(),
                manifest_source: None,
                message: format!("multiple wildcards are not allowed in pattern `{raw}`"),
                span: pattern.span.clone(),
            });
        }
    }

    Ok(())
}

fn check_no_symlinks(
    root: &Path,
    rel: &Path,
    span: Option<Range<usize>>,
    ws_manifest: &Path,
) -> Result<(), WorkspaceError> {
    let mut current = root.to_path_buf();
    for comp in rel.components() {
        if let Component::Normal(segment) = comp {
            current.push(segment);
            if let Ok(meta) = fs::symlink_metadata(&current) {
                if meta.file_type().is_symlink() {
                    return Err(WorkspaceError::MemberSymlink {
                        workspace_manifest: ws_manifest.to_path_buf(),
                        path: current,
                        span,
                    });
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn write_pkg(dir: &Path, name: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        let ns = name.replace('-', "_");
        fs::write(
            dir.join("Archon.toml"),
            format!("[package]\nname = \"{name}\"\nnamespace = \"{ns}\"\nversion = \"0.1.0\"\n\n[lib]\n"),
        )
        .unwrap();
        fs::write(dir.join("src/lib.telos"), "export fn test() -> Int { 0 }\n").unwrap();
    }

    #[test]
    fn workspace_only_manifest_parses() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(
            ws_root.join("Archon.toml"),
            "[workspace]\nmembers = [\"packages/*\"]\nexclude = [\"packages/ignored\"]\ndefault-members = [\"pkg_a\"]\n",
        )
        .unwrap();

        write_pkg(&ws_root.join("packages/pkg_a"), "pkg_a");
        write_pkg(&ws_root.join("packages/pkg_b"), "pkg_b");
        write_pkg(&ws_root.join("packages/ignored"), "ignored");

        let ws = WorkspaceLoader::load_from_root(ws_root).expect("workspace should load");
        assert_eq!(ws.members.len(), 2);
        assert_eq!(ws.members[0].manifest.package.name.as_str(), "pkg_a");
        assert_eq!(ws.members[1].manifest.package.name.as_str(), "pkg_b");
        assert!(ws.by_name.contains_key(&PackageName::new("pkg_a")));
        assert!(ws.by_name.contains_key(&PackageName::new("pkg_b")));
        assert!(!ws.by_name.contains_key(&PackageName::new("ignored")));
    }

    #[test]
    fn single_segment_glob_expands_deterministically() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join("Archon.toml"), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();

        write_pkg(&ws_root.join("packages/zeta"), "zeta");
        write_pkg(&ws_root.join("packages/alpha"), "alpha");
        write_pkg(&ws_root.join("packages/beta"), "beta");

        let ws = WorkspaceLoader::load_from_root(ws_root).unwrap();
        assert_eq!(ws.members.len(), 3);
        assert_eq!(ws.members[0].manifest.package.name.as_str(), "alpha");
        assert_eq!(ws.members[1].manifest.package.name.as_str(), "beta");
        assert_eq!(ws.members[2].manifest.package.name.as_str(), "zeta");
    }

    #[test]
    fn excluded_glob_member_not_loaded() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(
            ws_root.join("Archon.toml"),
            "[workspace]\nmembers = [\"packages/*\"]\nexclude = [\"packages/bad\"]\n",
        )
        .unwrap();

        write_pkg(&ws_root.join("packages/good"), "good");
        // Invalid/empty package
        let bad_dir = ws_root.join("packages/bad");
        fs::create_dir_all(&bad_dir).unwrap();
        fs::write(bad_dir.join("Archon.toml"), "").unwrap();

        let ws = WorkspaceLoader::load_from_root(ws_root).expect("bad package is excluded so load succeeds");
        assert_eq!(ws.members.len(), 1);
        assert_eq!(ws.members[0].manifest.package.name.as_str(), "good");
    }

    #[test]
    fn absolute_member_rejected() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join("Archon.toml"), "[workspace]\nmembers = [\"/etc/passwd\"]\n").unwrap();

        let err = WorkspaceLoader::load_from_root(ws_root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-MEMBER-OUTSIDE-ROOT");
    }

    #[test]
    fn parent_escape_rejected() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join("Archon.toml"), "[workspace]\nmembers = [\"../other\"]\n").unwrap();

        let err = WorkspaceLoader::load_from_root(ws_root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-MEMBER-OUTSIDE-ROOT");
    }

    #[test]
    #[cfg(unix)]
    fn symlink_member_rejected() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join("Archon.toml"), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();

        let real_pkg = tmp.path().join("outside/real_pkg");
        write_pkg(&real_pkg, "real_pkg");

        let packages_dir = ws_root.join("packages");
        fs::create_dir_all(&packages_dir).unwrap();
        std::os::unix::fs::symlink(&real_pkg, packages_dir.join("symlinked_pkg")).unwrap();

        let err = WorkspaceLoader::load_from_root(ws_root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-MEMBER-SYMLINK");
    }

    #[test]
    fn duplicate_canonical_root_rejected() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(
            ws_root.join("Archon.toml"),
            "[workspace]\nmembers = [\"packages/pkg_a\", \"packages/*\"]\n",
        )
        .unwrap();

        write_pkg(&ws_root.join("packages/pkg_a"), "pkg_a");

        let err = WorkspaceLoader::load_from_root(ws_root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-MEMBER-DUPLICATE");
    }

    #[test]
    fn duplicate_normalized_package_name_rejected() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(
            ws_root.join("Archon.toml"),
            "[workspace]\nmembers = [\"packages/pkg1\", \"packages/pkg2\"]\n",
        )
        .unwrap();

        write_pkg(&ws_root.join("packages/pkg1"), "foo-bar");
        write_pkg(&ws_root.join("packages/pkg2"), "foo_bar");

        let err = WorkspaceLoader::load_from_root(ws_root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-PACKAGE-DUPLICATE");
    }

    #[test]
    fn nested_declared_member_rejected() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(
            ws_root.join("Archon.toml"),
            "[workspace]\nmembers = [\"packages/outer\", \"packages/outer/inner\"]\n",
        )
        .unwrap();

        write_pkg(&ws_root.join("packages/outer"), "outer");
        write_pkg(&ws_root.join("packages/outer/inner"), "inner");

        let err = WorkspaceLoader::load_from_root(ws_root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-NESTED-MEMBER");
    }

    #[test]
    fn unmanaged_nested_package_is_not_topology_error() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join("Archon.toml"), "[workspace]\nmembers = [\"packages/outer\"]\n").unwrap();

        write_pkg(&ws_root.join("packages/outer"), "outer");
        write_pkg(&ws_root.join("packages/outer/tests/fixtures/unmanaged"), "unmanaged");

        let ws = WorkspaceLoader::load_from_root(ws_root).expect("unmanaged fixture does not trigger nested member error");
        assert_eq!(ws.members.len(), 1);
    }

    #[test]
    fn member_local_lockfile_rejected() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join("Archon.toml"), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();

        let pkg_dir = ws_root.join("packages/foo");
        write_pkg(&pkg_dir, "foo");
        fs::write(pkg_dir.join("Archon.lock"), "version = 1\n").unwrap();

        let err = WorkspaceLoader::load_from_root(ws_root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-MEMBER-LOCKFILE");
    }

    #[test]
    fn telogue_directory_loads_package_identity_prolog() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join("Archon.toml"), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();

        write_pkg(&ws_root.join("packages/telogue"), "prolog");

        let ws = WorkspaceLoader::load_from_root(ws_root).unwrap();
        assert_eq!(ws.members.len(), 1);
        assert_eq!(ws.members[0].relative_root, PathBuf::from("packages/telogue"));
        assert_eq!(ws.members[0].manifest.package.name.as_str(), "prolog");
        assert!(ws.find_member_by_name(&PackageName::new("prolog")).is_some());
        assert!(ws.find_member_by_name(&PackageName::new("telogue")).is_none());
    }
}
