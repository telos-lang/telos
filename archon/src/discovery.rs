//! Locating the `Archon.toml` and workspace context a command operates on.
//!
//! Conforms to WS-I1 through WS-I6:
//! Distinguishes between standalone packages and virtual multi-root workspaces.
//! Discovers the enclosing workspace when invoked from within a member directory
//! or with `--manifest-path <member>/Archon.toml`, while preserving standalone
//! semantics for unmanaged standalone packages.

use crate::diagnostics::suggest_closest_name;
use crate::workspace::{Workspace, WorkspaceError, WorkspaceLoader, WorkspaceMemberId};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use telos_modules::manifest::{ArchonDocument, Manifest, PackageName};
use thiserror::Error;

/// File name of a package manifest.
pub const MANIFEST_NAME: &str = telos_modules::manifest::MANIFEST_FILE_NAME;

/// Why no manifest could be located or selected.
#[derive(Debug, Error)]
pub enum DiscoveryError {
    /// `--manifest-path` names something that is not a manifest file.
    #[error("manifest path {0} is not a file")]
    ExplicitPathMissing(PathBuf),

    /// `--manifest-path` does not point to an `Archon.toml`.
    #[error("manifest path `{0}` does not end with {MANIFEST_NAME}")]
    InvalidManifestPath(PathBuf),

    /// No ancestor directory holds an `Archon.toml`.
    #[error("no {MANIFEST_NAME} found in `{0}` or any parent directory")]
    NotFound(PathBuf),

    /// Error loading workspace topology.
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),

    /// Error reading manifest.
    #[error(transparent)]
    Manifest(#[from] telos_modules::error::ProjectError),

    /// Package selection error.
    #[error(transparent)]
    Selection(#[from] SelectionError),

    /// I/O error during discovery.
    #[error("I/O error during discovery: {0}")]
    Io(#[from] std::io::Error),
}

impl DiscoveryError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::ExplicitPathMissing(_) | Self::InvalidManifestPath(_) => "ARCHON-DISCOVERY-INVALID-MANIFEST-PATH",
            Self::NotFound(_) => "ARCHON-DISCOVERY-NOT-FOUND",
            Self::Workspace(w) => w.code(),
            Self::Manifest(_) => "ARCHON-MANIFEST-INVALID",
            Self::Selection(s) => s.code(),
            Self::Io(_) => "ARCHON-DISCOVERY-IO",
        }
    }
}

/// Errors occurring during member package selection.
#[derive(Debug, Error)]
pub enum SelectionError {
    #[error("`--package` and `--workspace` are mutually exclusive")]
    ConflictingSelection,

    #[error("package `{0}` was not found in the workspace")]
    UnknownMember(String, Option<String>),

    #[error("this command requires a package selection when run from a virtual workspace root; pass `-p <package>`")]
    PackageRequired,
}

impl SelectionError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::ConflictingSelection => "ARCHON-CLI-CONFLICTING-ARGUMENTS",
            Self::UnknownMember(_, _) => "ARCHON-WORKSPACE-MEMBER-NOT-FOUND",
            Self::PackageRequired => "ARCHON-WORKSPACE-PACKAGE-REQUIRED",
        }
    }
}

/// A discovered standalone package.
#[derive(Clone, Debug)]
pub struct DiscoveredPackage {
    pub root_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: Manifest,
}

/// A discovered workspace.
#[derive(Clone, Debug)]
pub struct DiscoveredWorkspace {
    pub workspace: Workspace,
}

/// Invocation context determined during discovery.
#[derive(Clone, Debug)]
pub enum InvocationContext {
    Standalone(DiscoveredPackage),
    Workspace {
        workspace: Workspace,
        selected_member: Option<WorkspaceMemberId>,
        invoked_dir: PathBuf,
    },
}

/// Package selection requested by the user or invocation context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PackageSelection {
    CurrentMember,
    One(PackageName),
    DefaultMembers,
    AllMembers,
}

/// A located project and its context (for backwards compatibility).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscoveredProject {
    /// Root directory of the package (parent of `Archon.toml`).
    pub root_dir: PathBuf,
    /// Absolute or relative path to `Archon.toml`.
    pub manifest_path: PathBuf,
    /// Working directory from which the command was invoked.
    pub invoked_dir: PathBuf,
}

/// The nearest `Archon.toml` at or above `start`, if any.
pub fn discover(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|directory| directory.join(MANIFEST_NAME))
        .find(|candidate| candidate.is_file())
}

/// Discovers the full invocation context (either standalone package or workspace with optional selected member).
pub fn discover_context(
    start_dir: &Path,
    explicit_manifest: Option<&Path>,
) -> Result<InvocationContext, DiscoveryError> {
    match explicit_manifest {
        Some(path) => {
            let candidate = if path.is_relative() {
                start_dir.join(path)
            } else {
                path.to_path_buf()
            };

            if !candidate.is_file() {
                return Err(DiscoveryError::ExplicitPathMissing(path.to_path_buf()));
            }

            if candidate.file_name().and_then(|n| n.to_str()) != Some(MANIFEST_NAME) {
                return Err(DiscoveryError::InvalidManifestPath(path.to_path_buf()));
            }

            let canonical_manifest = candidate.canonicalize()?;
            let root_dir = canonical_manifest
                .parent()
                .ok_or_else(|| DiscoveryError::ExplicitPathMissing(canonical_manifest.clone()))?
                .to_path_buf();

            let doc = ArchonDocument::load_file(&canonical_manifest)?;
            match doc {
                ArchonDocument::Workspace(_) => {
                    let workspace = WorkspaceLoader::load_from_root(&root_dir)?;
                    Ok(InvocationContext::Workspace {
                        workspace,
                        selected_member: None,
                        invoked_dir: start_dir.to_path_buf(),
                    })
                }
                ArchonDocument::Package(manifest) => {
                    // Check if an enclosing ancestor directory is a workspace
                    for ancestor in root_dir.ancestors().skip(1) {
                        let ws_cand = ancestor.join(MANIFEST_NAME);
                        if ws_cand.is_file() {
                            if let Ok(ArchonDocument::Workspace(_)) = ArchonDocument::load_file(&ws_cand) {
                                let workspace = WorkspaceLoader::load_from_root(ancestor)?;
                                if let Some(&member_id) = workspace.by_root.get(&root_dir) {
                                    return Ok(InvocationContext::Workspace {
                                        workspace,
                                        selected_member: Some(member_id),
                                        invoked_dir: root_dir,
                                    });
                                }
                            }
                        }
                    }

                    Ok(InvocationContext::Standalone(DiscoveredPackage {
                        root_dir,
                        manifest_path: canonical_manifest,
                        manifest,
                    }))
                }
            }
        }
        None => {
            let canonical_start = start_dir.canonicalize()?;
            let first_manifest = discover(&canonical_start)
                .ok_or_else(|| DiscoveryError::NotFound(start_dir.to_path_buf()))?;
            let first_dir = first_manifest
                .parent()
                .expect("manifest has parent")
                .to_path_buf();

            let doc = ArchonDocument::load_file(&first_manifest)?;
            match doc {
                ArchonDocument::Workspace(_) => {
                    let workspace = WorkspaceLoader::load_from_root(&first_dir)?;
                    Ok(InvocationContext::Workspace {
                        workspace,
                        selected_member: None,
                        invoked_dir: start_dir.to_path_buf(),
                    })
                }
                ArchonDocument::Package(manifest) => {
                    for ancestor in first_dir.ancestors().skip(1) {
                        let ws_cand = ancestor.join(MANIFEST_NAME);
                        if ws_cand.is_file() {
                            if let Ok(ArchonDocument::Workspace(_)) = ArchonDocument::load_file(&ws_cand) {
                                let workspace = WorkspaceLoader::load_from_root(ancestor)?;
                                if let Some(&member_id) = workspace.by_root.get(&first_dir) {
                                    return Ok(InvocationContext::Workspace {
                                        workspace,
                                        selected_member: Some(member_id),
                                        invoked_dir: start_dir.to_path_buf(),
                                    });
                                }
                            }
                        }
                    }

                    Ok(InvocationContext::Standalone(DiscoveredPackage {
                        root_dir: first_dir,
                        manifest_path: first_manifest,
                        manifest,
                    }))
                }
            }
        }
    }
}

/// Resolves the selected workspace members based on CLI flags and invocation context.
pub fn resolve_selection(
    context: &InvocationContext,
    package_flag: Option<&str>,
    workspace_flag: bool,
    exclude_flags: &[String],
    is_single_package_cmd: bool,
) -> Result<Vec<WorkspaceMemberId>, SelectionError> {
    if package_flag.is_some() && workspace_flag {
        return Err(SelectionError::ConflictingSelection);
    }

    match context {
        InvocationContext::Standalone(_) => Ok(Vec::new()),
        InvocationContext::Workspace {
            workspace,
            selected_member,
            ..
        } => {
            if let Some(pkg_str) = package_flag {
                let parsed_name = PackageName::parse(pkg_str);
                if let Ok(name) = parsed_name {
                    if let Some(&id) = workspace.by_name.get(&name) {
                        return Ok(vec![id]);
                    }
                }

                let candidates = workspace.by_name.keys().map(|p| p.as_str());
                let sugg = suggest_closest_name(pkg_str, candidates);
                return Err(SelectionError::UnknownMember(pkg_str.to_string(), sugg));
            }

            let excluded: HashSet<String> = exclude_flags
                .iter()
                .map(|s| PackageName::parse(s).map(|p| p.as_str().to_string()).unwrap_or_else(|_| s.clone()))
                .collect();

            if workspace_flag {
                let members = workspace
                    .members
                    .iter()
                    .filter(|m| !excluded.contains(m.manifest.package.name.as_str()))
                    .map(|m| m.id)
                    .collect();
                return Ok(members);
            }

            if let Some(id) = selected_member {
                return Ok(vec![*id]);
            }

            // Virtual workspace root invocation
            if is_single_package_cmd {
                return Err(SelectionError::PackageRequired);
            }

            if !workspace.manifest.default_members.is_empty() {
                let members = workspace
                    .manifest
                    .default_members
                    .iter()
                    .filter(|p| !excluded.contains(p.as_str()))
                    .filter_map(|p| workspace.by_name.get(p).copied())
                    .collect();
                Ok(members)
            } else {
                let members = workspace
                    .members
                    .iter()
                    .filter(|m| !excluded.contains(m.manifest.package.name.as_str()))
                    .map(|m| m.id)
                    .collect();
                Ok(members)
            }
        }
    }
}

/// Locates the project and its `Archon.toml` for a command (backwards compatibility).
pub fn locate_project(explicit: Option<&Path>, current_dir: &Path) -> Result<DiscoveredProject, DiscoveryError> {
    let manifest_path = match explicit {
        Some(path) => {
            let candidate = if path.is_relative() {
                current_dir.join(path)
            } else {
                path.to_path_buf()
            };
            if !candidate.is_file() {
                return Err(DiscoveryError::ExplicitPathMissing(path.to_path_buf()));
            }
            candidate
        }
        None => discover(current_dir).ok_or_else(|| DiscoveryError::NotFound(current_dir.to_path_buf()))?,
    };
    let root_dir = manifest_path.parent().unwrap_or(Path::new("")).to_path_buf();
    Ok(DiscoveredProject {
        root_dir,
        manifest_path,
        invoked_dir: current_dir.to_path_buf(),
    })
}

/// Resolves the manifest for a command (backwards compatibility).
pub fn locate(explicit: Option<&Path>, current_dir: &Path) -> Result<PathBuf, DiscoveryError> {
    locate_project(explicit, current_dir).map(|proj| proj.manifest_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_test_pkg(dir: &Path, name: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        let ns = name.replace('-', "_");
        fs::write(
            dir.join(MANIFEST_NAME),
            format!("[package]\nname = \"{name}\"\nnamespace = \"{ns}\"\nversion = \"0.1.0\"\n\n[lib]\n"),
        )
        .unwrap();
        fs::write(dir.join("src/lib.telos"), "export fn test() -> Int { 0 }\n").unwrap();
    }

    #[test]
    fn root_discovers_workspace_no_member() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join(MANIFEST_NAME), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();
        write_test_pkg(&ws_root.join("packages/pkg_a"), "pkg_a");

        let ctx = discover_context(ws_root, None).unwrap();
        match ctx {
            InvocationContext::Workspace {
                workspace,
                selected_member,
                ..
            } => {
                assert_eq!(workspace.members.len(), 1);
                assert!(selected_member.is_none());
            }
            _ => panic!("expected workspace context"),
        }
    }

    #[test]
    fn member_root_discovers_workspace_and_member() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join(MANIFEST_NAME), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();
        let member_dir = ws_root.join("packages/pkg_a");
        write_test_pkg(&member_dir, "pkg_a");

        let ctx = discover_context(&member_dir, None).unwrap();
        match ctx {
            InvocationContext::Workspace {
                workspace,
                selected_member,
                ..
            } => {
                assert_eq!(workspace.members.len(), 1);
                assert_eq!(selected_member, Some(WorkspaceMemberId(0)));
            }
            _ => panic!("expected workspace context with member"),
        }
    }

    #[test]
    fn deep_member_source_discovers_member() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join(MANIFEST_NAME), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();
        let member_dir = ws_root.join("packages/pkg_a");
        write_test_pkg(&member_dir, "pkg_a");
        let deep_dir = member_dir.join("src/sub/nested");
        fs::create_dir_all(&deep_dir).unwrap();

        let ctx = discover_context(&deep_dir, None).unwrap();
        match ctx {
            InvocationContext::Workspace { selected_member, .. } => {
                assert_eq!(selected_member, Some(WorkspaceMemberId(0)));
            }
            _ => panic!("expected workspace context with member"),
        }
    }

    #[test]
    fn explicit_member_manifest_retains_workspace_authority() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join(MANIFEST_NAME), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();
        let member_dir = ws_root.join("packages/pkg_a");
        write_test_pkg(&member_dir, "pkg_a");

        let outside_dir = tmp.path().join("outside");
        fs::create_dir_all(&outside_dir).unwrap();

        let ctx = discover_context(&outside_dir, Some(&member_dir.join(MANIFEST_NAME))).unwrap();
        match ctx {
            InvocationContext::Workspace { selected_member, .. } => {
                assert_eq!(selected_member, Some(WorkspaceMemberId(0)));
            }
            _ => panic!("expected workspace context with member"),
        }
    }

    #[test]
    fn unmanaged_fixture_discovers_as_standalone() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join(MANIFEST_NAME), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();
        let member_dir = ws_root.join("packages/pkg_a");
        write_test_pkg(&member_dir, "pkg_a");

        let fixture_dir = member_dir.join("tests/fixtures/unmanaged");
        write_test_pkg(&fixture_dir, "unmanaged");

        let ctx = discover_context(&fixture_dir, None).unwrap();
        match ctx {
            InvocationContext::Standalone(pkg) => {
                assert_eq!(pkg.manifest.package.name.as_str(), "unmanaged");
            }
            _ => panic!("expected standalone context"),
        }
    }

    #[test]
    fn member_selection_uses_package_name_not_directory_name() {
        let tmp = tempdir().unwrap();
        let ws_root = tmp.path();
        fs::write(ws_root.join(MANIFEST_NAME), "[workspace]\nmembers = [\"packages/*\"]\n").unwrap();
        let member_dir = ws_root.join("packages/telogue");
        write_test_pkg(&member_dir, "prolog");

        let ctx = discover_context(ws_root, None).unwrap();

        // Selecting by package name works
        let sel = resolve_selection(&ctx, Some("prolog"), false, &[], true).unwrap();
        assert_eq!(sel.len(), 1);

        // Selecting by directory name fails with unknown member
        let err = resolve_selection(&ctx, Some("telogue"), false, &[], true).unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-MEMBER-NOT-FOUND");
    }
}
