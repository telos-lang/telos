//! Environment catalog discovery, opaque package identity issuance, and generation tracking.

use crate::cli::ArchonError;
use crate::graph::{NodeId, ProjectGraph, ResolvedPackageGraph};
use crate::project_session::{ProjectContext, open_project_context_with_details};
use crate::system::identity::IdentityBimap;
use crate::system::protocol::{EnvironmentCatalogDto, EnvironmentDto, PackageChoiceDto};
use crate::toolchain::Toolchain;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

/// Configuration used when opening or refreshing the system environment catalog.
#[derive(Debug, Clone)]
pub struct CatalogSourceConfig {
    pub manifest_path: Option<PathBuf>,
    pub toolchain: Option<PathBuf>,
    pub target_dir: Option<PathBuf>,
    pub registry: Option<PathBuf>,
    pub locked: bool,
    pub offline: bool,
}

#[derive(Debug, Clone)]
pub struct CatalogRootPackage {
    pub node_id: NodeId,
    pub node_index: usize,
    pub identity_key: String,
    pub name: String,
    pub version: String,
}

#[derive(Clone)]
pub struct EnvironmentEntry {
    pub environment_id: String,
    pub label: String,
    pub generation: u64,
    pub graph: ProjectGraph,
    pub resolved_graph: Arc<ResolvedPackageGraph>,
    pub toolchain: Arc<Toolchain>,
    pub output_dir: PathBuf,
    pub root_packages: Vec<CatalogRootPackage>,
    root_by_key: IdentityBimap<NodeId>,
}

impl EnvironmentEntry {
    pub fn resolve_root_package(&self, root_key: &str) -> Option<&CatalogRootPackage> {
        let node_id = self.root_by_key.resolve(root_key)?;
        self.root_packages.iter().find(|p| p.node_id == *node_id)
    }

    pub fn to_dto(&self) -> EnvironmentDto {
        EnvironmentDto {
            environment_id: self.environment_id.clone(),
            label: self.label.clone(),
            packages: self
                .root_packages
                .iter()
                .map(|p| PackageChoiceDto {
                    identity_key: p.identity_key.clone(),
                    name: p.name.clone(),
                    version: p.version.clone(),
                })
                .collect(),
        }
    }
}

/// Snapshot of known workspace/project environments under one catalog generation.
#[derive(Clone)]
pub struct EnvironmentCatalogState {
    pub generation: u64,
    pub environments: Vec<EnvironmentEntry>,
}

impl EnvironmentCatalogState {
    pub fn discover(config: &CatalogSourceConfig, generation: u64) -> Result<Self, ArchonError> {
        let context = open_project_context_with_details(
            config.manifest_path.as_deref(),
            config.toolchain.as_deref(),
            config.target_dir.as_deref(),
            config.registry.as_deref(),
            config.locked,
            config.offline,
        )?;
        Ok(Self::from_project_context(context, generation))
    }

    pub fn from_project_context(context: ProjectContext, generation: u64) -> Self {
        let resolved = Arc::clone(&context.graph.resolved);
        let mut seen = BTreeSet::new();
        let mut candidate_ids = Vec::new();
        if let Some(standalone) = resolved.standalone_root {
            if seen.insert(standalone) {
                candidate_ids.push(standalone);
            }
        }
        for &member in resolved.member_roots.values() {
            if seen.insert(member) {
                candidate_ids.push(member);
            }
        }
        if candidate_ids.is_empty() && !resolved.nodes.is_empty() {
            let root = resolved.root();
            if seen.insert(root) {
                candidate_ids.push(root);
            }
        }

        let mut root_by_key = IdentityBimap::new("catpkg");
        let mut root_packages = Vec::new();
        for node_id in candidate_ids {
            let Some(node) = resolved.nodes.get(node_id.index()) else {
                continue;
            };
            let key = root_by_key.get_or_insert(node_id);
            let node_index = context
                .graph
                .nodes
                .iter()
                .position(|gn| gn.manifest.package.name == node.name)
                .unwrap_or_else(|| node_id.index());
            root_packages.push(CatalogRootPackage {
                node_id,
                node_index,
                identity_key: key,
                name: node.name.to_string(),
                version: node.version.to_string(),
            });
        }

        let root_node = resolved.nodes.get(resolved.root().index());
        let label = root_node
            .map(|n| format!("{} ({})", n.name, n.version))
            .unwrap_or_else(|| "Workspace".to_string());
        let env_hash = blake3::hash(format!("env:{generation}:{label}").as_bytes());
        let env_id = format!("env_{}_{generation}", &env_hash.to_hex()[..12]);

        let entry = EnvironmentEntry {
            environment_id: env_id,
            label,
            generation,
            graph: context.graph,
            resolved_graph: resolved,
            toolchain: Arc::new(context.toolchain),
            output_dir: context.output_dir,
            root_packages,
            root_by_key,
        };

        Self {
            generation,
            environments: vec![entry],
        }
    }

    pub fn to_dto(&self) -> EnvironmentCatalogDto {
        EnvironmentCatalogDto {
            environments: self.environments.iter().map(EnvironmentEntry::to_dto).collect(),
        }
    }

    pub fn find_environment(&self, environment_id: &str) -> Option<&EnvironmentEntry> {
        self.environments
            .iter()
            .find(|env| env.environment_id == environment_id)
    }

    /// Detects if a key structurally looks like a known environment or catalog package from an earlier generation.
    pub fn contains_package_key_anywhere(&self, key: &str) -> bool {
        self.environments
            .iter()
            .any(|env| env.resolve_root_package(key).is_some())
    }
}
