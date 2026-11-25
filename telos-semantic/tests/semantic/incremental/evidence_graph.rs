//! ARTF003 S3: incremental evidence graph format (IG-01 through IG-05).

use super::support::single_module_input;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::project::ProjectUniverse;
use telos_semantic::SemanticWorkspaceSession;
use telos_semantic::incremental::{
    INCREMENTAL_GRAPH_SCHEMA_V1, IncrementalGraphBudget, IncrementalGraphError, IncrementalQueryGraphV1, capture_incremental_graph,
};

const PRODUCER: [u8; 32] = [0x7e; 32];

const SOURCE: &str = r#"
class Api {
  Self.value() -> Int { 1 }
}

class Consumer {
  Self.read() -> Int {
    Api.value()
  }
}
"#;

/// Loads a real package project so stable identity can name it portably.
fn project() -> (tempfile::TempDir, ProjectUniverse, ResolvedProjectId) {
    let temp = tempfile::TempDir::new().expect("project root");
    let root = temp.path().join("graph-package");
    std::fs::create_dir_all(root.join("src")).expect("source root");
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"graph-package\"\nnamespace = \"graph_package\"\nversion = \"1.0.0\"\n[lib]\n",
    )
    .expect("manifest");
    std::fs::write(root.join("src/.telos"), "").expect("package source");
    std::fs::write(root.join("src/main.telos"), "").expect("module source");
    let mut projects = ProjectUniverse::new();
    let id = projects.load_root(root.join("Archon.toml")).expect("load project");
    (temp, projects, id)
}

fn graph_after(prelude: Option<&str>, source: &str) -> IncrementalQueryGraphV1 {
    let (_temp, projects, project) = project();
    graph_in(&projects, project, prelude, source)
}

fn graph_in(projects: &ProjectUniverse, project: ResolvedProjectId, prelude: Option<&str>, source: &str) -> IncrementalQueryGraphV1 {
    let module = ModuleId::resolved(project, ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]));
    let mut session = SemanticWorkspaceSession::new();
    let mut generation = 1;
    if let Some(prelude) = prelude {
        session
            .update(single_module_input(module.clone(), prelude, generation))
            .expect("prelude update");
        generation += 1;
    }
    session.update(single_module_input(module, source, generation)).expect("source update");
    capture_incremental_graph(session.db(), projects, PRODUCER)
}

#[test]
fn ig_01_graph_round_trips() {
    let graph = graph_after(None, SOURCE);
    assert!(
        graph.nodes.iter().any(|node| !node.dependencies.is_empty()),
        "a checked program must record evidence with dependency edges"
    );
    let decoded = IncrementalQueryGraphV1::decode(&graph.encode(), &PRODUCER, IncrementalGraphBudget::default()).expect("decode");
    assert_eq!(decoded, graph);
    for node in graph.nodes.iter() {
        assert_eq!(graph.get(&node.key), Some(node));
    }
}

#[test]
fn ig_02_encoding_is_deterministic() {
    let (_temp, projects, project) = project();
    let first = graph_in(&projects, project, None, SOURCE);
    let second = graph_in(&projects, project, None, SOURCE);
    assert_eq!(first.encode(), first.encode());
    let differing = first
        .nodes
        .iter()
        .filter(|node| second.get(&node.key) != Some(node))
        .map(|node| {
            let other = second.get(&node.key);
            format!(
                "{:?} {} input_eq={} product_eq={} deps={:?} vs {:?}",
                node.key.kind,
                node.key.owner.rsplit("\"path\"").next().unwrap_or(""),
                other.is_some_and(|o| o.input_fingerprint == node.input_fingerprint),
                other.is_some_and(|o| o.product_fingerprint == node.product_fingerprint),
                node.dependencies.len(),
                other.map(|o| o.dependencies.len())
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(differing, Vec::<String>::new(), "evidence differing between independent sessions");
    assert_eq!(first.encode(), second.encode(), "independent sessions over the same source must agree");
}

#[test]
fn ig_03_graph_bytes_are_allocation_order_independent() {
    // The prelude allocates unrelated types first, shifting every arena slot
    // the final program uses.
    let prelude = r#"
class Noise {
  Self.a() -> String { "a" }
  Self.b() -> Float { 1.5 }
}
"#;
    let (_temp, projects, project) = project();
    let direct = graph_in(&projects, project, None, SOURCE);
    let shifted = graph_in(&projects, project, Some(prelude), SOURCE);
    let only_in = |left: &IncrementalQueryGraphV1, right: &IncrementalQueryGraphV1| {
        left.nodes
            .iter()
            .filter(|node| right.get(&node.key) != Some(node))
            .map(|node| format!("{:?} {}", node.key.kind, node.key.owner))
            .collect::<Vec<_>>()
    };
    assert_eq!(only_in(&shifted, &direct), Vec::<String>::new(), "evidence differing after prelude");
    assert_eq!(only_in(&direct, &shifted), Vec::<String>::new(), "evidence missing after prelude");
    assert_eq!(direct.encode(), shifted.encode());
}

#[test]
fn ig_04_corrupted_graph_is_rejected() {
    let bytes = graph_after(None, SOURCE).encode();
    let budget = IncrementalGraphBudget::default();
    for cut in [0, 7, 12, bytes.len() / 2, bytes.len() - 1] {
        assert!(
            IncrementalQueryGraphV1::decode(&bytes[..cut], &PRODUCER, budget).is_err(),
            "truncation at {cut} must be rejected"
        );
    }
    let mut bad_magic = bytes.clone();
    bad_magic[0] ^= 0xff;
    assert!(matches!(
        IncrementalQueryGraphV1::decode(&bad_magic, &PRODUCER, budget),
        Err(IncrementalGraphError::InvalidMagic)
    ));
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(matches!(
        IncrementalQueryGraphV1::decode(&trailing, &PRODUCER, budget),
        Err(IncrementalGraphError::TrailingBytes(1))
    ));
    assert!(matches!(
        IncrementalQueryGraphV1::decode(&bytes, &[0; 32], budget),
        Err(IncrementalGraphError::ProducerMismatch)
    ));
    let tight = IncrementalGraphBudget { max_nodes: 1, ..budget };
    assert!(matches!(
        IncrementalQueryGraphV1::decode(&bytes, &PRODUCER, tight),
        Err(IncrementalGraphError::BudgetExceeded { .. })
    ));
}

#[test]
fn ig_05_unknown_schema_is_rejected() {
    let mut bytes = graph_after(None, SOURCE).encode();
    bytes[8..12].copy_from_slice(&(INCREMENTAL_GRAPH_SCHEMA_V1 + 1).to_le_bytes());
    let result = IncrementalQueryGraphV1::decode(&bytes, &PRODUCER, IncrementalGraphBudget::default());
    assert!(matches!(result, Err(IncrementalGraphError::UnsupportedSchema { .. })), "{result:?}");
}

/// ARTF003 S4 T2: initial persistence policy.
#[test]
fn s4_persistence_policy_table() {
    use telos_semantic::db::QueryKind;
    use telos_semantic::incremental::{IncrementalQueryPersistence as P, incremental_query_persistence as policy};
    for kind in [
        QueryKind::DeclarationShell,
        QueryKind::DeclarationSurface,
        QueryKind::CallableSignature,
        QueryKind::FieldSignature,
        QueryKind::CallableDefinition,
        QueryKind::HierarchyEdge,
    ] {
        assert_eq!(policy(kind), P::ValueAndEvidence, "{kind:?}");
    }
    for kind in [QueryKind::ParsedModule, QueryKind::SourceStructure, QueryKind::SourceFormalAttachment] {
        assert_eq!(policy(kind), P::EvidenceOnly, "{kind:?}");
    }
    for kind in [
        QueryKind::CallableBody,
        QueryKind::CallableResultCycle,
        QueryKind::ConformanceDispatch,
        QueryKind::ConformanceCandidateCatalog,
        QueryKind::AdvisoryCallable,
        QueryKind::AdvisoryModule,
    ] {
        assert_eq!(policy(kind), P::SessionOnly, "{kind:?}");
    }
}

/// ARTF003 S4 T3/T4: evidence-only families persist evidence without
/// becoming canonical roots, and no session-only query leaks into the graph.
#[test]
fn s4_evidence_only_families_persist_without_canonical_roots() {
    use telos_compiler_artifact::query::PortableQueryKindV1 as K;
    use telos_semantic::canonical_image::{CanonicalQueryPersistence, canonical_query_persistence};
    use telos_semantic::db::QueryKind;
    use telos_semantic::incremental::incremental_query_persistence;

    let graph = graph_after(None, SOURCE);
    let kinds = graph.nodes.iter().map(|node| node.key.kind).collect::<std::collections::BTreeSet<_>>();
    for kind in [
        K::ParsedModule,
        K::SourceStructure,
        K::SourceFormalAttachment,
        K::DeclarationShell,
        K::CallableSignature,
    ] {
        assert!(kinds.contains(&kind), "{kind:?} evidence must persist; captured {kinds:?}");
    }
    for kind in [K::CallableBody, K::ConformanceDispatch, K::AdvisoryCallable, K::AdvisoryModule] {
        assert!(!kinds.contains(&kind), "session-only {kind:?} leaked into the graph");
        assert!(
            graph.nodes.iter().all(|node| node.dependencies.iter().all(|edge| edge.dependency.kind != kind)),
            "a node depending on session-only {kind:?} must be excluded"
        );
    }
    // The canonical artifact classification is untouched by evidence policy.
    for kind in [QueryKind::SourceStructure, QueryKind::SourceFormalAttachment] {
        assert!(incremental_query_persistence(kind).persists_evidence());
        assert_ne!(canonical_query_persistence(kind), CanonicalQueryPersistence::EligibleStructural, "{kind:?}");
    }
    assert_eq!(
        incremental_query_persistence(QueryKind::ConformanceCandidateCatalog),
        telos_semantic::incremental::IncrementalQueryPersistence::SessionOnly
    );
    assert_eq!(
        canonical_query_persistence(QueryKind::ConformanceCandidateCatalog),
        CanonicalQueryPersistence::Unsupported
    );
}
