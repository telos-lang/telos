//! Shared one-module workspace fixture for incremental semantic tests.

use std::collections::BTreeMap;
use std::sync::Arc;
use telos_modules::identity::ModuleId;
use telos_modules::interface::{InterfaceBuilder, LinkedModuleInterface};
use telos_modules::linker::{GlobalBindingId, LinkedModule, LinkedProgram, ModuleBindingLayout};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::source::ModuleKind;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::workspace::SemanticWorkspaceInput;

/// Build minimal linked input while keeping source parsing identical across
/// every incremental scenario.
pub(crate) fn single_module_input(module: ModuleId, source: &str, generation: u64) -> SemanticWorkspaceInput {
    multi_module_input(vec![(module, source.to_owned())], generation)
}

/// Build minimal linked input for several source modules.
/// All ordinary semantic fixtures must parse without recovery.
pub(crate) fn multi_module_input(modules: Vec<(ModuleId, String)>, generation: u64) -> SemanticWorkspaceInput {
    let mut linked_modules = BTreeMap::new();
    let mut sources = BTreeMap::new();
    for (module, source) in modules {
        let program = Arc::new(
            telos_ast::parse_source(&source, 0).unwrap_or_else(|error| panic!("incremental semantic fixture for {module:?} must parse cleanly: {error}")),
        );
        let local_globals = InterfaceBuilder::build(module.clone(), ModuleKind::Module, &program)
            .map(|interface| {
                interface
                    .declarations
                    .keys()
                    .enumerate()
                    .map(|(index, name)| (name.clone().into_boxed_str(), GlobalBindingId(index as u32)))
                    .collect()
            })
            .unwrap_or_default();

        linked_modules.insert(
            module.clone(),
            LinkedModule {
                interface: LinkedModuleInterface {
                    module: module.clone(),
                    kind: ModuleKind::Module,
                    routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
                    metadata: ModuleMetadata::default(),
                },
                bindings: ModuleBindingLayout {
                    local_globals,
                    ..ModuleBindingLayout::default()
                },
                linked_reads: Vec::new(),
                runtime_dependencies: Vec::new(),
            },
        );
        sources.insert(
            module.clone(),
            Arc::new(ParsedModuleUnit::new(module, ModuleKind::Module, None, Arc::from(source), program)),
        );
    }

    let linked = Arc::new(LinkedProgram {
        universe: Arc::new(telos_modules::project::ProjectUniverse::new()),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(linked_modules),
        graphs: telos_modules::graph::ModuleGraphs::default(),
        entry: sources.keys().next().cloned().expect("multi-module fixture requires one module"),
        initialization_order: sources.keys().cloned().collect(),
    });

    SemanticWorkspaceInput::new(linked, sources, generation)
}

/// A semantic body can remain reusable while its absolute source coordinates
/// move. A fresh provenance-bearing Arc must preserve the old snapshot, all
/// semantic fingerprints, and exact expression/source correspondence.
pub(crate) fn assert_relocated_body(
    before: &Arc<telos_semantic::checker::CallableAnalysis>,
    after: &Arc<telos_semantic::checker::CallableAnalysis>,
    previous: &telos_semantic::snapshot::SemanticSnapshot,
    current: &telos_semantic::snapshot::SemanticSnapshot,
) {
    assert_eq!(before.callable, after.callable);
    assert_eq!(before.dependency_fingerprint, after.dependency_fingerprint);
    assert_ne!(before.body_range, after.body_range, "fixture must actually move the body");
    assert!(!Arc::ptr_eq(before, after), "a moved body needs current absolute provenance");
    let old_source = &previous.sources.get(before.callable.module()).expect("previous source").text;
    let new_source = &current.sources.get(after.callable.module()).expect("current source").text;
    let old_body = old_source.get(before.body_range.start..before.body_range.end).expect("previous body source");
    let new_body = new_source.get(after.body_range.start..after.body_range.end).expect("current body source");
    assert_eq!(old_body, new_body, "relocation must not change the source body");
    assert_eq!(before.expressions.len(), after.expressions.len());
    for (id, expression) in before.expressions.iter() {
        let relocated = after.expressions.get(id).expect("stable expression identity");
        assert_eq!(
            expression.range.start.checked_sub(before.body_range.start),
            relocated.range.start.checked_sub(after.body_range.start),
        );
        assert_eq!(
            expression.range.end.checked_sub(before.body_range.start),
            relocated.range.end.checked_sub(after.body_range.start),
        );
        assert_eq!(
            old_source
                .get(expression.range.start..expression.range.end)
                .expect("previous expression source"),
            new_source.get(relocated.range.start..relocated.range.end).expect("current expression source"),
        );
    }
}
