use telos_common::range::SourceRange;
use telos_modules::identity::ModuleId;
use telos_semantic::checker::analysis::NormalReturnFact;
use telos_semantic::checker::context::CheckingContext;
use telos_semantic::declarations::DeclarationTypeTable;
use telos_semantic::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use telos_semantic::identity::DeclarationId;
use telos_semantic::types::annotation::SimpleTypeResolver;
use telos_semantic::types::evidence::{EvidenceOrigin, TypeKnowledge};
use telos_semantic::types::relation::MapTypeHierarchy;
use telos_semantic::types::store::TypeStore;

#[test]
fn flow_probe_isolates_diagnostics_explanations_and_exits() {
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::default();
    let resolver = SimpleTypeResolver::new();
    let declarations = DeclarationTypeTable::new();
    let module_id = ModuleId::universe_root();

    let int_ty = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Int".into()));
    let string_ty = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "String".into()));
    let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, module_id);

    let binding_id = ctx.alloc_binding();
    ctx.flow.declare(
        binding_id,
        "x",
        SourceRange::default(),
        None,
        TypeKnowledge::established(int_ty, EvidenceOrigin::Flow),
        true,
    );

    let initial_diag_count = ctx.diagnostics.len();
    let initial_exit_count = ctx.normal_return_exits().len();
    let initial_flow = ctx.flow.clone();

    let probe_result = ctx.run_flow_probe(initial_flow.clone(), |probe_ctx| {
        // Emit diagnostic in probe
        probe_ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ModuleId::universe_root(),
            DiagnosticCode::TypeMismatch,
            "probe error",
            SourceRange::default(),
        ));

        // Record normal return in probe
        let summary = probe_ctx.current_flow_summary();
        probe_ctx.record_return_exit(NormalReturnFact {
            knowledge: TypeKnowledge::established(int_ty, EvidenceOrigin::Flow),
            flow: summary,
            status: telos_semantic::checker::analysis::AnalysisStatus::Ready,
            causal_invalidity: telos_semantic::checker::causal::CausalInvalidity::Clean,
            direct_result_dependency: None,
        });

        // Mutate flow in probe
        probe_ctx.flow.write(
            binding_id,
            TypeKnowledge::established(string_ty, EvidenceOrigin::Flow),
            None,
            telos_semantic::checker::BindingConsistency::Unconstrained,
            telos_semantic::checker::causal::CausalInvalidity::Clean,
        );

        42
    });

    assert_eq!(probe_result.value, 42);
    assert_eq!(ctx.diagnostics.len(), initial_diag_count, "parent diagnostics must not be polluted");
    assert_eq!(ctx.normal_return_exits().len(), initial_exit_count, "parent return exits must not be polluted");
    assert_eq!(ctx.flow, initial_flow, "parent flow must not be mutated");
    assert_eq!(
        probe_result.flow.get_binding(binding_id).unwrap().current.ty(),
        Some(string_ty),
        "probe flow transfer must be returned"
    );
}

#[test]
fn flow_graph_attaches_transfer_sources_for_all_node_kinds() {
    use telos_semantic::checker::flow::graph::{FlowGraph, FlowNodeKind, FlowTransferSource};

    let mut graph = FlowGraph::new();
    let entry = graph.add_node(FlowNodeKind::Entry, SourceRange::new(0, 1)).unwrap();
    let stmt = graph.add_node(FlowNodeKind::Statement(0), SourceRange::new(2, 10)).unwrap();
    let cond = graph.add_node(FlowNodeKind::BranchCondition, SourceRange::new(11, 20)).unwrap();
    let header = graph.add_node(FlowNodeKind::LoopHeader, SourceRange::new(21, 30)).unwrap();
    let exit = graph.add_node(FlowNodeKind::Exit, SourceRange::new(31, 32)).unwrap();

    assert_eq!(graph.transfer_source(entry), Some(&FlowTransferSource::Entry));
    assert_eq!(graph.transfer_source(stmt), Some(&FlowTransferSource::Statement(SourceRange::new(2, 10))));
    assert_eq!(
        graph.transfer_source(cond),
        Some(&FlowTransferSource::BranchCondition(SourceRange::new(11, 20)))
    );
    assert_eq!(graph.transfer_source(header), Some(&FlowTransferSource::LoopHeader(SourceRange::new(21, 30))));
    assert_eq!(graph.transfer_source(exit), Some(&FlowTransferSource::Exit));
}

#[test]
fn monolithic_scanner_shaped_nested_loops_succeed_under_default_budget() {
    let source = r#"
class Scanner {
  Self.scan(_ args: List<String>) -> Int {
    let mut i = 0
    let mut count = 0
    let mut restMode = false
    while i < args.len {
      let arg = args.at(i)
      if restMode {
        count = count + 1
        i = i + 1
        continue
      }
      if arg == "--" {
        restMode = true
        i = i + 1
        continue
      }
      if arg.startsWith("--") {
        count = count + 2
        i = i + 1
        continue
      }
      if arg.startsWith("-") and arg.len > 1 {
        let mut j = 1
        while j < arg.len {
          count = count + 1
          j = j + 1
        }
        i = i + 1
        continue
      }
      let mut k = 0
      while k < 2 {
        count = count + 1
        k = k + 1
      }
      i = i + 1
    }
    count
  }
}
export Scanner
"#;
    let fixture = crate::semantic::support::WorkspaceFixture::new().module("main", source).analyze();
    assert!(
        !fixture.analysis.snapshot.has_errors(),
        "unexpected semantic errors: {:?}",
        fixture.analysis.snapshot.diagnostics
    );
}
