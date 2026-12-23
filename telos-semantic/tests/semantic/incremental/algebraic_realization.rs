//! Incremental invalidation for contextual algebraic realization capabilities.

use std::sync::Arc;
use telos_common::selector::Selector;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::interface::LinkedModuleInterface;
use telos_modules::linker::{GlobalBindingId, ImportBindingId, LinkedModule, LinkedProgram, LinkedReadSpec, ModuleBindingLayout, SymbolId};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::source::ModuleKind;
use telos_semantic::checker::ContextualRealization;
use telos_semantic::db::{CancellationToken, QueryBudget};
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::{SemanticWorkspaceSession, SemanticWorkspaceUpdate};
use telos_semantic::snapshot::SemanticSnapshot;

fn module() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(310),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").expect("module component")]),
    )
}

fn source(my_type_conformance: bool, other_type_conformance: bool) -> String {
    let mut source = String::from(
        r#"
from universe.numeric import RealizeBasis, Basis, I

data MyType(_ real: Int, _ imag: Int)
data OtherType(_ real: Int, _ imag: Int)
class Probe {
  Self.build() -> MyType { 1i }
}
"#,
    );
    if my_type_conformance {
        source.push_str(
            r#"
impl RealizeBasis<Basis<I>> for MyType {
  type Scalar = Int
  Self.along(_ coefficient: Int, _ basis: Basis<I>) -> MyType { MyType(coefficient, 0) }
}
"#,
        );
    }
    if other_type_conformance {
        source.push_str(
            r#"
impl RealizeBasis<Basis<I>> for OtherType {
  type Scalar = Int
  Self.along(_ coefficient: Int, _ basis: Basis<I>) -> OtherType { OtherType(coefficient, 0) }
}
"#,
        );
    }
    source
}

fn input(module: ModuleId, source: &str, generation: u64) -> telos_semantic::workspace::SemanticWorkspaceInput {
    let parsed = telos_ast::parse(source, 0);
    assert!(parsed.errors.is_empty(), "fixture parse errors: {:#?}\n{source}", parsed.errors);
    let program = Arc::new(parsed.program);
    let globals = telos_modules::interface::InterfaceBuilder::build(module.clone(), ModuleKind::Module, &program)
        .expect("fixture interface")
        .declarations
        .keys()
        .enumerate()
        .map(|(index, name)| (name.clone().into_boxed_str(), GlobalBindingId(index as u32)))
        .collect();
    let algebra = ModuleId::universe(ModulePath::from_components(vec![
        ModuleComponent::from_identifier("numeric").expect("module component"),
        ModuleComponent::from_identifier("algebra").expect("module component"),
    ]));
    let algebra_source = include_str!("../../../../packages/universe/src/numeric/algebra.telos");
    let algebra_parsed = telos_ast::parse(algebra_source, 0);
    assert!(
        algebra_parsed.errors.is_empty(),
        "canonical algebra module parse errors: {:#?}",
        algebra_parsed.errors
    );
    let algebra_program = Arc::new(algebra_parsed.program);
    let algebra_globals = telos_modules::interface::InterfaceBuilder::build(algebra.clone(), ModuleKind::Module, &algebra_program)
        .expect("canonical algebra interface")
        .declarations
        .keys()
        .enumerate()
        .map(|(index, name)| (name.clone().into_boxed_str(), GlobalBindingId(index as u32)))
        .collect();
    let export = |name: &str| {
        (
            name.into(),
            crate::route_fixture::binding_getter(
                name,
                SymbolId {
                    module: algebra.clone(),
                    name: name.into(),
                },
                telos_modules::interface::ModuleBindingSemantics::Declaration,
                telos_common::range::SourceRange::default(),
            ),
        )
    };
    let algebra_module = LinkedModule {
        interface: LinkedModuleInterface {
            module: algebra.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(
                ["RealizeBasis", "Basis", "I"].into_iter().map(export).collect(),
            )),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: algebra_globals,
            ..ModuleBindingLayout::default()
        },
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let client = LinkedModule {
        interface: LinkedModuleInterface {
            module: module.clone(),
            kind: ModuleKind::Module,
            routes: Default::default(),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: globals,
            imports: [
                ("RealizeBasis".into(), ImportBindingId(0)),
                ("Basis".into(), ImportBindingId(1)),
                ("I".into(), ImportBindingId(2)),
            ]
            .into_iter()
            .collect(),
            import_writes: Default::default(),
        },
        linked_reads: ["RealizeBasis", "Basis", "I"]
            .into_iter()
            .map(|name| {
                LinkedReadSpec::Binding(SymbolId {
                    module: algebra.clone(),
                    name: name.into(),
                })
            })
            .collect(),
        runtime_dependencies: vec![algebra.clone()],
    };
    let linked = Arc::new(LinkedProgram {
        universe: Arc::new(telos_modules::project::ProjectUniverse::new()),
        modules: [(algebra.clone(), algebra_module), (module.clone(), client)].into_iter().collect(),
        graphs: telos_modules::graph::ModuleGraphs::default(),
        entry: module.clone(),
        initialization_order: vec![algebra.clone(), module.clone()],
    });
    let parsed_unit = Arc::new(telos_semantic::source::ParsedModuleUnit::new(
        module.clone(),
        ModuleKind::Module,
        None,
        Arc::from(source),
        program,
    ));
    let algebra_unit = Arc::new(telos_semantic::source::ParsedModuleUnit::new(
        algebra.clone(),
        ModuleKind::Module,
        None,
        Arc::from(algebra_source),
        algebra_program,
    ));
    telos_semantic::workspace::SemanticWorkspaceInput::new(linked, [(algebra, algebra_unit), (module, parsed_unit)].into_iter().collect(), generation)
}

fn update(session: &mut SemanticWorkspaceSession, module: ModuleId, source: &str, generation: u64) -> SemanticWorkspaceUpdate {
    session
        .update_with_budget_and_cancel(input(module, source, generation), QueryBudget::default(), &CancellationToken::new())
        .unwrap_or_else(|error| {
            let blocked = session
                .db()
                .query_keys()
                .filter_map(|key| {
                    session
                        .db()
                        .query_state(key)
                        .filter(|state| matches!(state, telos_semantic::db::QueryState::Blocked { .. }))
                        .map(|state| (key, state))
                })
                .collect::<Vec<_>>();
            panic!("semantic update failed at generation {generation}: {error:?}; blocked queries={blocked:#?}\n{source}")
        })
}

fn build_callable(module: &ModuleId) -> CallableId {
    CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("build", []).expect("build selector"),
        DispatchSide::Class,
    )
}

fn build_analysis<'a>(snapshot: &'a SemanticSnapshot, module: &ModuleId) -> &'a Arc<telos_semantic::checker::CallableAnalysis> {
    snapshot.callable_analyses.get(&build_callable(module)).expect("Probe.build analysis")
}

fn realization<'a>(snapshot: &'a SemanticSnapshot, module: &ModuleId, source: &str) -> Option<&'a ContextualRealization> {
    build_analysis(snapshot, module)
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("1i"))
        .expect("imaginary literal expression")
        .contextual_realization
        .as_deref()
}

#[test]
fn generic_union_admission_does_not_demand_class_side_embedding() {
    let module = module();
    let mut source = source(true, false);
    source.push_str(
        r#"
class UnionAdmission {
    Self.admit<K>(_ value: K) -> K | Int | String { value }
}
"#,
    );
    let result = update(&mut SemanticWorkspaceSession::new(), module.clone(), &source, 1);
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "UnionAdmission".into()),
        Selector::method("admit", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let analysis = result.snapshot.callable_analyses.get(&callable).expect("published generic union admission");
    assert!(analysis.diagnostics.is_empty(), "union admission diagnostics: {:?}", analysis.diagnostics);
    assert!(analysis.internal_incidents.is_empty());
    assert!(
        !analysis.semantic_dependencies.iter().any(|dep| matches!(
            dep, telos_semantic::checker::analysis::SemanticDependency::GenericConformance(key)
                if key.trait_ref.declaration.name.as_ref() == "EmbedReal"
        )),
        "ordinary union admission must not publish a speculative global EmbedReal demand"
    );
    assert!(analysis.expressions.values().all(|expression| expression.contextual_realization.is_none()));
}

#[test]
fn generic_lexical_equality_does_not_demand_class_side_embedding() {
    let module = module();
    let mut source = source(true, false);
    source.push_str(
        r#"
class EqualityAdmission {
    Self.admit<L, R>(_ value: R) -> L where L == R { value }
}
"#,
    );
    let result = update(&mut SemanticWorkspaceSession::new(), module.clone(), &source, 1);
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "EqualityAdmission".into()),
        Selector::method("admit", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let analysis = result.snapshot.callable_analyses.get(&callable).expect("published generic equality admission");
    assert!(analysis.diagnostics.is_empty(), "equality admission diagnostics: {:?}", analysis.diagnostics);
    assert!(analysis.internal_incidents.is_empty());
    assert!(
        !analysis.semantic_dependencies.iter().any(|dep| matches!(
            dep, telos_semantic::checker::analysis::SemanticDependency::GenericConformance(key)
                if key.trait_ref.declaration.name.as_ref() == "EmbedReal"
        )),
        "lexical equality must not publish a speculative global EmbedReal demand"
    );
    assert!(analysis.expressions.values().all(|expression| expression.contextual_realization.is_none()));
}

#[test]
fn add_conformance_invalidates_negative_dispatch_bucket() {
    let module = module();
    let source_without = source(false, false);
    let source_with = source(true, false);
    let parsed = telos_ast::parse(&source_with, 0);
    assert!(parsed.errors.is_empty(), "fixture parse errors: {:#?}\n{}", parsed.errors, source_with);
    let mut session = SemanticWorkspaceSession::new();

    let first = update(&mut session, module.clone(), &source_without, 1);
    assert!(
        realization(&first.snapshot, &module, &source_without).is_none(),
        "a basis literal without a conformance must not publish a realization"
    );

    let updated = update(&mut session, module.clone(), &source_with, 2);
    let incremental = realization(&updated.snapshot, &module, &source_with).unwrap_or_else(|| {
        panic!(
            "new conformance enables realization; diagnostics={:#?}; conformance count={}; buckets={:#?}",
            updated.snapshot.all_diagnostics().collect::<Vec<_>>(),
            updated.snapshot.conformance_index.iter().count(),
            updated.snapshot.trait_dispatch_index.buckets(),
        )
    });
    assert_eq!(
        updated.snapshot.store.nominal_origin_declaration(incremental.target_type),
        Some(&DeclarationId::new(module.clone(), "MyType".into()))
    );

    let cold = update(&mut SemanticWorkspaceSession::new(), module.clone(), &source_with, 1);
    assert_eq!(
        realization(&cold.snapshot, &module, &source_with),
        Some(incremental),
        "incremental realization must agree with analysis from a fresh session"
    );
}

#[test]
fn remove_conformance_invalidates_positive_dispatch_bucket() {
    let module = module();
    let source_with = source(true, false);
    let source_without = source(false, false);
    let mut session = SemanticWorkspaceSession::new();

    let first = update(&mut session, module.clone(), &source_with, 1);
    assert!(
        realization(&first.snapshot, &module, &source_with).is_some(),
        "initial conformance must enable realization"
    );

    let updated = update(&mut session, module.clone(), &source_without, 2);
    assert!(
        realization(&updated.snapshot, &module, &source_without).is_none(),
        "removing the only matching conformance must remove the realization"
    );

    let cold = update(&mut SemanticWorkspaceSession::new(), module.clone(), &source_without, 1);
    assert_eq!(
        realization(&cold.snapshot, &module, &source_without),
        realization(&updated.snapshot, &module, &source_without),
        "incremental absence must agree with analysis from a fresh session"
    );
}

#[test]
fn unrelated_conformance_keeps_realization_consumer_reusable() {
    let module = module();
    let source_before = source(true, false);
    let source_after = source(true, true);
    let mut session = SemanticWorkspaceSession::new();

    let first = update(&mut session, module.clone(), &source_before, 1);
    let callable = build_callable(&module);
    let initial_analysis = first.snapshot.callable_analyses.get(&callable).expect("initial consumer analysis");
    let key = telos_semantic::db::QueryKey::CallableBody(callable.clone());
    let initial_revision = session
        .db()
        .query_state(&key)
        .and_then(|state| state.revision())
        .expect("initial consumer revision");
    let initial_product = session.db().ready_product_fingerprint(&key).expect("initial consumer fingerprint");
    assert!(realization(&first.snapshot, &module, &source_before).is_some());
    let witness = first
        .snapshot
        .callable_definitions
        .iter()
        .find_map(|(id, _)| (id.module() == &module && matches!(&id.owner, telos_semantic::identity::CallableOwnerId::Conformance(_))).then(|| id.clone()))
        .expect("initial explicit conformance witness");
    let witness_key = telos_semantic::db::QueryKey::CallableBody(witness);
    let witness_revision = session
        .db()
        .query_state(&witness_key)
        .and_then(|state| state.revision())
        .expect("initial witness revision");
    let witness_product = session.db().ready_product_fingerprint(&witness_key).expect("initial witness fingerprint");
    let bucket_edges = session
        .db()
        .index()
        .dependencies_of(&key)
        .expect("consumer dependencies")
        .iter()
        .filter(|edge| matches!(&edge.dependency, telos_semantic::db::QueryKey::TraitDispatchBucket(_)))
        .map(|edge| (edge.dependency.clone(), edge.observed_fingerprint))
        .collect::<Vec<_>>();
    assert!(!bucket_edges.is_empty(), "realization must observe an exact dispatch bucket");

    let updated = update(&mut session, module.clone(), &source_after, 2);
    assert_eq!(
        session.db().query_state(&witness_key).and_then(|state| state.revision()),
        Some(witness_revision)
    );
    assert_eq!(session.db().ready_product_fingerprint(&witness_key), Some(witness_product));
    assert!(!updated.recomputed.contains(&witness_key), "retained witness must not execute");
    for (bucket, fingerprint) in bucket_edges {
        assert_eq!(
            session.db().ready_product_fingerprint(&bucket),
            Some(fingerprint),
            "unrelated conformance must not alter {bucket:?}"
        );
    }
    let updated_analysis = updated.snapshot.callable_analyses.get(&callable).expect("updated consumer analysis");
    assert_eq!(
        session.db().query_state(&key).and_then(|state| state.revision()),
        Some(initial_revision),
        "consumer computation must remain unchanged"
    );
    assert_eq!(session.db().ready_product_fingerprint(&key), Some(initial_product));
    assert!(Arc::ptr_eq(initial_analysis, updated_analysis), "unchanged consumer must retain its analysis");
    assert!(
        !updated.recomputed.contains(&telos_semantic::db::QueryKey::CallableBody(callable.clone())),
        "a conformance in another target-family bucket must not re-execute this consumer; recomputed={:?}",
        updated.recomputed
    );
    assert!(realization(&updated.snapshot, &module, &source_after).is_some());
    let cold = update(&mut SemanticWorkspaceSession::new(), module.clone(), &source_after, 2);
    assert_eq!(
        realization(&updated.snapshot, &module, &source_after),
        realization(&cold.snapshot, &module, &source_after)
    );
}
