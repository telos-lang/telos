use crate::semantic::support::{Fixture, WorkspaceFixture};
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_semantic::checker::analysis::{AnalysisStatus, CallableAnalysisStatus};
use telos_semantic::checker::causal::CausalInvalidity;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::{TypeKnowledge, UnknownReason};

fn is_ready_unresolved_name(analysis: &telos_semantic::checker::analysis::ExpressionAnalysis) -> bool {
    matches!(analysis.status, AnalysisStatus::Ready)
        && matches!(analysis.knowledge, TypeKnowledge::Unknown(UnknownReason::UnresolvedName(_)))
        && analysis.causal_invalidity == CausalInvalidity::Clean
}

fn name_unresolved_diagnostics(fixture: &Fixture) -> Vec<&telos_semantic::diagnostic::SemanticDiagnostic> {
    fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::NameUnresolved)
        .collect()
}

#[test]
fn reachable_unresolved_local_does_not_survive_as_ready_authority() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/reachable_unresolved_local_does_not_survive_as_ready_authority.telos"),
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);

    assert_eq!(run.status, CallableAnalysisStatus::Complete);
    assert!(
        !run.expressions.values().any(is_ready_unresolved_name),
        "complete callable analysis must not publish a ready unresolved lexical expression: {run:#?}",
    );
    let diagnostics = name_unresolved_diagnostics(&fixture);
    assert_eq!(
        diagnostics.len(),
        1,
        "one unresolved source occurrence should own one diagnostic: {diagnostics:#?}"
    );
    assert_eq!(diagnostics[0].primary_range, fixture.expression(run, "missing").range);
}

#[test]
fn unreachable_unresolved_local_does_not_create_a_final_name_diagnostic() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/unreachable_unresolved_local_does_not_create_a_final_name_diagnostic.telos"),
    );

    assert!(name_unresolved_diagnostics(&fixture).is_empty());
}

#[test]
fn unresolved_type_annotation_keeps_its_existing_diagnostic_owner() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/unresolved_type_annotation_keeps_its_existing_diagnostic_owner.telos"),
    );

    assert!(name_unresolved_diagnostics(&fixture).is_empty());
    assert!(
        !fixture.diagnostics(DiagnosticCode::AnnotationUnresolved).is_empty(),
        "type-form unresolved names remain owned by annotation diagnostics"
    );
}

#[test]
fn unresolved_operand_and_derived_expression_report_only_the_name_owner() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/unresolved_operand_and_derived_expression_report_only_the_name_owner.telos"),
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let diagnostics = name_unresolved_diagnostics(&fixture);

    assert_eq!(
        diagnostics.len(),
        1,
        "derived expressions must not duplicate the source name failure: {diagnostics:#?}"
    );
    assert_eq!(diagnostics[0].primary_range, fixture.expression(run, "missing").range);
}

#[test]
fn unresolved_match_branch_invalidates_its_derived_result() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/unresolved_match_branch_invalidates_its_derived_result.telos"),
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert!(
        !run.expressions.values().any(is_ready_unresolved_name),
        "the matched result must inherit the root lexical invalidity: {run:#?}"
    );
    let diagnostics = name_unresolved_diagnostics(&fixture);
    assert_eq!(diagnostics.len(), 1, "only the branch's direct name owns the diagnostic: {diagnostics:#?}");
    assert_eq!(diagnostics[0].primary_range, fixture.expression(run, "missing").range);
}

#[test]
fn unresolved_unqualified_call_reports_the_written_name_span() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/unresolved_unqualified_call_reports_the_written_name_span.telos"),
    );
    let source_start = fixture.source.find("missing").expect("source name");
    let expected = telos_common::range::SourceRange {
        start: source_start,
        end: source_start + "missing".len(),
    };
    let diagnostics = name_unresolved_diagnostics(&fixture);
    assert_eq!(diagnostics.len(), 1, "one call-site lexical miss owns one diagnostic: {diagnostics:#?}");
    assert_eq!(diagnostics[0].primary_range, expected);
}

#[test]
fn bare_names_fall_back_to_exact_implicit_self_getters_on_both_sides() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/bare_names_fall_back_to_exact_implicit_self_getters_on_both_sides.telos"),
    );
    let read = fixture.callable("Probe", "read", DispatchSide::Instance);
    let instance_getter = fixture.callable_id("Probe", "value", DispatchSide::Instance);
    assert_eq!(fixture.expression(read, "value").callable.as_ref(), Some(&instance_getter));

    let read_class = fixture.callable("Probe", "readClassValue", DispatchSide::Class);
    let class_getter = fixture.callable_id("Probe", "classValue", DispatchSide::Class);
    assert_eq!(fixture.expression(read_class, "classValue").callable.as_ref(), Some(&class_getter));
    assert!(name_unresolved_diagnostics(&fixture).is_empty());
}

#[test]
fn lexical_binding_shadows_implicit_self_getter() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/lexical_binding_shadows_implicit_self_getter.telos"),
    );
    let read = fixture.callable("Probe", "read", DispatchSide::Instance);
    let value = fixture.expression(read, "value");

    assert!(value.callable.is_none(), "lexical value must not select the getter: {value:#?}");
    assert!(value.binding_read.is_some(), "the local binding must remain the selected authority: {value:#?}");
    assert!(name_unresolved_diagnostics(&fixture).is_empty());
}

#[test]
fn invalid_lexical_binding_still_shadows_implicit_self_getter() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/invalid_lexical_binding_still_shadows_implicit_self_getter.telos"),
    );
    let read = fixture.callable("Probe", "read", DispatchSide::Instance);
    let unresolved_initializer = fixture.expression(read, "missing");
    let value_read = fixture.expression(read, "value");
    let diagnostics = name_unresolved_diagnostics(&fixture);

    assert!(value_read.callable.is_none(), "failed lexical authority must not fall through: {value_read:#?}");
    assert!(
        value_read.binding_read.is_some(),
        "the failed local is still the selected binding: {value_read:#?}"
    );
    assert_eq!(diagnostics.len(), 1, "only the original miss owns a diagnostic: {diagnostics:#?}");
    assert_eq!(diagnostics[0].primary_range, unresolved_initializer.range);
}

#[test]
fn implicit_self_bare_name_requires_a_getter_selector() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/implicit_self_bare_name_requires_a_getter_selector.telos"),
    );
    let read = fixture.callable("Probe", "read", DispatchSide::Instance);
    let work = fixture.expression(read, "work");
    let diagnostics = name_unresolved_diagnostics(&fixture);

    assert_eq!(work.callable, None, "a method selector is not a bare getter: {work:#?}");
    assert_eq!(diagnostics.len(), 1, "the missing getter remains unresolved: {diagnostics:#?}");
    assert_eq!(diagnostics[0].primary_range, work.range);
}

#[test]
fn final_authority_validator_rejects_injected_ready_unresolved_name_but_allows_partial_analysis() {
    let fixture = Fixture::new(
        include_str!("../../fixtures/name_authority/final_authority_validator_rejects_injected_ready_unresolved_name_but_allows_partial_analysis.telos"),
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let mut complete = run.clone();
    let (expression, row) = complete
        .expressions
        .iter()
        .find(|(_, row)| matches!(row.status, AnalysisStatus::Ready))
        .map(|(expression, row)| (*expression, row.clone()))
        .expect("ready expression row");
    let mut injected = row;
    injected.knowledge = TypeKnowledge::Unknown(UnknownReason::UnresolvedName("injected".into()));
    complete.expressions.insert_source(expression, injected).expect("source analysis is mutable");

    let violation = telos_semantic::checker::analysis::validate_executable_semantic_authority(&complete)
        .expect_err("complete authority must reject a ready unresolved lexical row");
    assert_eq!(violation.expression, expression);
    assert_eq!(&*violation.name, "injected");

    complete.status = CallableAnalysisStatus::Partial;
    telos_semantic::checker::analysis::validate_executable_semantic_authority(&complete).expect("provisional callable analysis may retain unresolved names");
}

#[test]
fn imported_missing_name_finalizes_and_incremental_export_changes_match_cold_analysis() {
    let provider = module_id("provider");
    let client = module_id("client");
    let provider_missing = "let other = 1\nexport other\n";
    let provider_present = "let value = 1\nexport value\n";
    let client_source = r#"
from .provider import value
class Probe {
  Self.run() -> Int { value }
}
"#;
    let run_id = telos_semantic::identity::CallableId::method(
        telos_semantic::identity::DeclarationId::new(client.clone(), "Probe".into()),
        telos_common::selector::Selector::method("run", []).expect("run selector"),
        DispatchSide::Class,
    );

    let mut incremental = telos_semantic::session::SemanticWorkspaceSession::new();
    let missing = incremental
        .update(imported_value_input(&provider, provider_missing, &client, client_source, 1))
        .expect("workspace with a missing imported export should analyze");
    let missing_run = missing.snapshot.callable_analyses.get(&run_id).expect("consumer callable");
    assert!(
        !missing_run.expressions.values().any(is_ready_unresolved_name),
        "a completed imported-name failure must not remain ready: {:#?}",
        missing_run.expressions
    );
    assert_eq!(
        missing
            .snapshot
            .all_diagnostics()
            .filter(|diagnostic| diagnostic.code == DiagnosticCode::NameUnresolved)
            .count(),
        1,
        "the unresolved imported use has one source diagnostic"
    );

    let resolved = incremental
        .update(imported_value_input(&provider, provider_present, &client, client_source, 2))
        .expect("adding the provider export should refine the import");
    assert!(
        resolved
            .snapshot
            .all_diagnostics()
            .all(|diagnostic| diagnostic.code != DiagnosticCode::NameUnresolved),
        "a resolved import must clear the provisional lexical failure"
    );
    let resolved_run = resolved.snapshot.callable_analyses.get(&run_id).expect("resolved consumer callable");
    assert!(
        resolved_run
            .expressions
            .values()
            .any(|analysis| matches!(analysis.knowledge, TypeKnowledge::Known(_)) && analysis.status.is_ready()),
        "the imported read resolves to ready semantic knowledge"
    );

    let removed = incremental
        .update(imported_value_input(&provider, provider_missing, &client, client_source, 3))
        .expect("removing the provider export should invalidate the import");
    let mut cold = telos_semantic::session::SemanticWorkspaceSession::new();
    let cold_missing = cold
        .update(imported_value_input(&provider, provider_missing, &client, client_source, 1))
        .expect("cold missing-import workspace should analyze");
    assert_eq!(
        removed.snapshot.diagnostics, cold_missing.snapshot.diagnostics,
        "incremental removal agrees with a cold analysis"
    );
    let removed_run = removed.snapshot.callable_analyses.get(&run_id).expect("removed-export consumer callable");
    assert!(!removed_run.expressions.values().any(is_ready_unresolved_name));
}

#[test]
fn static_checked_body_uses_the_same_final_name_boundary() {
    let fixture = WorkspaceFixture::new()
        .module("app", "type Broken: Int { missing + 1 }\n")
        .entry("app")
        .analyze();
    let diagnostics = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::NameUnresolved)
        .collect::<Vec<_>>();
    assert_eq!(
        diagnostics.len(),
        1,
        "checked static body reports its required lexical miss once: {diagnostics:#?}"
    );
    let broken = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("app", "Broken"))
        .expect("static definition product");
    let checked = broken.checked_body.as_ref().expect("checked static body");
    assert!(
        !checked.expressions.values().any(is_ready_unresolved_name),
        "checked static bodies must not retain ready unresolved authority: {:#?}",
        checked.expressions
    );
}

#[test]
fn unresolved_type_form_in_static_body_keeps_its_existing_diagnostic_owner() {
    let fixture = WorkspaceFixture::new()
        .module("app", "type Broken: Int { let value: MissingType = 1; 1 }\n")
        .entry("app")
        .analyze();
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(
        diagnostics.iter().all(|diagnostic| diagnostic.code != DiagnosticCode::NameUnresolved),
        "a type-form failure must not become a value-name diagnostic: {diagnostics:#?}"
    );
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.code == DiagnosticCode::AnnotationUnresolved),
        "the existing annotation diagnostic owns unresolved type names: {diagnostics:#?}"
    );
}

#[test]
fn conformance_witness_body_reads_module_binding() {
    let fixture = WorkspaceFixture::new()
        .module(
            "app",
            r#"
let base = 41

trait Named {
  value -> Int
}

data Probe()

impl Named for Probe {
  value -> Int { base + 1 }
}
"#,
        )
        .entry("app")
        .analyze();
    let diagnostics = workspace_name_unresolved_diagnostics(&fixture);
    assert!(diagnostics.is_empty(), "a witness body sees module bindings: {diagnostics:#?}");
    let witness = fixture
        .analysis
        .snapshot
        .callable_analyses
        .iter()
        .find(|(callable, _)| matches!(callable.owner, telos_semantic::identity::CallableOwnerId::Conformance(_)))
        .map(|(_, analysis)| analysis)
        .expect("conformance witness analysis");
    assert!(
        witness.expressions.values().all(|analysis| analysis.knowledge.ty().is_some()),
        "every witness expression is typed once module bindings are visible: {witness:#?}"
    );
}

#[test]
fn module_alias_receiver_is_not_a_lexical_value_miss() {
    let fixture = WorkspaceFixture::new()
        .module("consts", "let pi = 3.0\n\nexport pi\n")
        .module("app", "import .consts as math\n\nlet half = math.pi / 2.0\n")
        .entry("app")
        .analyze();
    let diagnostics = workspace_name_unresolved_diagnostics(&fixture);
    assert!(diagnostics.is_empty(), "a module alias receiver is a namespace, not a value: {diagnostics:#?}");
}

fn workspace_name_unresolved_diagnostics(fixture: &crate::semantic::support::WorkspaceAnalysisFixture) -> Vec<&telos_semantic::diagnostic::SemanticDiagnostic> {
    fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::NameUnresolved)
        .collect()
}

fn module_id(name: &str) -> telos_modules::identity::ModuleId {
    use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
    ModuleId::resolved(
        ResolvedProjectId::from_raw(4102),
        ModulePath::from_components(vec![ModuleComponent::from_identifier(name).expect("module component")]),
    )
}

fn imported_value_input(
    provider: &telos_modules::identity::ModuleId,
    provider_source: &str,
    client: &telos_modules::identity::ModuleId,
    client_source: &str,
    generation: u64,
) -> telos_semantic::workspace::SemanticWorkspaceInput {
    use telos_modules::interface::LinkedModuleInterface;
    use telos_modules::linker::{GlobalBindingId, ImportBindingId, LinkedModule, LinkedReadSpec, ModuleBindingLayout, SymbolId};
    use telos_modules::metadata::ModuleMetadata;
    use telos_modules::source::{ModuleKind, ParsedModuleUnit};

    let mut sources = BTreeMap::new();
    for (module, source) in [(provider, provider_source), (client, client_source)] {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "fixture parse errors: {:#?}", parsed.errors);
        let program = Arc::new(parsed.program);
        sources.insert(
            module.clone(),
            Arc::new(ParsedModuleUnit::new(module.clone(), ModuleKind::Module, None, Arc::from(source), program)),
        );
    }
    let provider_binding = if provider_source.contains("let value") { "value" } else { "other" };
    let provider_export = crate::route_fixture::binding_getter(
        provider_binding,
        SymbolId {
            module: provider.clone(),
            name: provider_binding.into(),
        },
        telos_modules::interface::ModuleBindingSemantics::Declaration,
        Default::default(),
    );
    let provider_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: provider.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(
                provider_binding.into(),
                provider_export,
            )]))),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(provider_binding.into(), GlobalBindingId(0))])),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            import_writes: Default::default(),
        },
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let client_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: client.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("value".into(), ImportBindingId(0))])),
            import_writes: Default::default(),
        },
        linked_reads: vec![LinkedReadSpec::Binding(SymbolId {
            module: provider.clone(),
            name: "value".into(),
        })],
        runtime_dependencies: vec![provider.clone()],
    };
    let linked = Arc::new(telos_modules::linker::LinkedProgram {
        universe: Arc::new(telos_modules::project::ProjectUniverse::new()),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(provider.clone(), provider_linked), (client.clone(), client_linked)])),
        graphs: Default::default(),
        entry: client.clone(),
        initialization_order: vec![provider.clone(), client.clone()],
    });
    telos_semantic::workspace::SemanticWorkspaceInput::new(linked, sources, generation)
}
