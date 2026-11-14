//! Immutable static world construction for a single selected root package.

use crate::build::Builder;
use crate::cli::ArchonError;
use crate::graph::ResolvedPackageGraph;
use crate::system::catalog::{CatalogRootPackage, EnvironmentEntry};
use crate::system::identity::{ArtifactProductTarget, StaticIdentityRegistry};
use crate::system::protocol::{
    BrowserDeclarationDto, BrowserMemberDto, BrowserRelationKindDto, BrowserSnapshotDto,
};
use crate::system::static_projection::project_static_browser_snapshot;
use crate::target::{library_target, select_run_target};
use serde_json::{Value as JsonValue, json};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use telos_core::modules::package_image::PackageCompilerImage;
use telos_semantic::api_surface::ApiSurfaceProjection;

/// Canonical static declarations and field member identities bridged safely into the runtime inspector.
#[derive(Debug, Clone, Default)]
pub struct RuntimeStaticLinks {
    pub declarations: Vec<(telos_modules::DeclarationId, Option<String>, Option<String>)>,
    pub field_member_keys: HashMap<(String, String), String>,
}

/// Complete immutable semantic + artifact world for one system browser session.
pub struct StaticWorld {
    pub snapshot_version: String,
    pub root_package_identity_key: String,
    pub root_project_id: telos_modules::ResolvedProjectId,
    pub closure_node_ids: Vec<crate::graph::NodeId>,
    pub image: Arc<PackageCompilerImage>,
    pub api_surface: ApiSurfaceProjection,
    pub identity: StaticIdentityRegistry,
    pub browser_snapshot: BrowserSnapshotDto,
    pub declaration_by_key: HashMap<String, BrowserDeclarationDto>,
    pub member_by_key: HashMap<String, BrowserMemberDto>,
    pub relation_edges: HashSet<(BrowserRelationKindDto, String, String)>,
    pub conformance_pairs: HashMap<(String, String), bool>,
    pub artifact_products: HashMap<String, (ArtifactProductTarget, JsonValue)>,
    pub runtime_links: Arc<RuntimeStaticLinks>,
}

impl StaticWorld {
    /// Builds one isolated static world for `root_pkg` using `Builder::analyze` without
    /// instantiating a VM or executing any package initializers.
    pub fn build_for_root(
        env: &EnvironmentEntry,
        root_pkg: &CatalogRootPackage,
        session_id: &str,
    ) -> Result<Arc<Self>, ArchonError> {
        let closure_node_ids = env.resolved_graph.production_closure(&[root_pkg.node_id]);
        let closure_filter: BTreeSet<crate::graph::NodeId> =
            closure_node_ids.iter().copied().collect();

        let root_node = env
            .graph
            .nodes
            .get(root_pkg.node_index)
            .ok_or_else(|| ArchonError::Run("missing root graph node".to_string()))?;

        let selected_target = if let Some(lib) = library_target(&root_node.manifest) {
            lib
        } else {
            select_run_target(&root_node.manifest, None)?
        };

        let mut builder =
            Builder::new(&env.toolchain, &env.graph, env.output_dir.clone());
        let image = Arc::new(builder.analyze(root_pkg.node_index, &selected_target)?);

        project_static_browser_snapshot(
            Arc::clone(&image),
            &env.resolved_graph,
            &closure_node_ids,
            &closure_filter,
            image.project,
            session_id,
        )
    }
}

pub fn build_artifact_product_payloads(
    image: &PackageCompilerImage,
    api_surface: &ApiSurfaceProjection,
    closure_node_ids: &[crate::graph::NodeId],
    resolved_graph: &ResolvedPackageGraph,
) -> Vec<(String, String, JsonValue)> {
    let closure_names: Vec<String> = closure_node_ids
        .iter()
        .filter_map(|nid| resolved_graph.nodes.get(nid.index()))
        .map(|n| format!("{}@{}", n.name, n.version))
        .collect();

    vec![
        (
            "semanticSnapshot".to_string(),
            "Semantic Snapshot".to_string(),
            json!({
                "sourceDigest": format!("{:?}", image.source_digest),
                "ownedModules": image.snapshot.module_products.linked.len(),
                "declarations": image.snapshot.declarations.len(),
                "callableSignatures": image.snapshot.callable_signatures().len(),
                "hasErrors": image.snapshot.has_errors(),
                "closurePackages": closure_names,
            }),
        ),
        (
            "apiSurface".to_string(),
            "API Surface".to_string(),
            json!({
                "symbolCount": api_surface.symbols.len(),
                "signatureCount": api_surface.signatures.len(),
                "relationshipCount": api_surface.relationships.len(),
                "totalEligible": api_surface.total_eligible,
            }),
        ),
        (
            "canonicalQueries".to_string(),
            "Canonical Query Image".to_string(),
            json!({
                "scopeModules": image.scope.owned_modules().map_or(0, |m| m.len()),
                "sourceDigest": format!("{:?}", image.source_digest),
                "hasCanonicalQueries": true,
            }),
        ),
        (
            "dependencyFingerprints".to_string(),
            "Dependency Fingerprints".to_string(),
            json!({
                "hasFingerprints": true,
                "closureSize": closure_node_ids.len(),
            }),
        ),
        (
            "documentationIndex".to_string(),
            "Documentation Index".to_string(),
            json!({
                "entries": image.documentation.len(),
            }),
        ),
        (
            "executableProgram".to_string(),
            "Linked Executable".to_string(),
            json!({
                "linkedModuleCount": image.linked.modules.len(),
            }),
        ),
    ]
}
