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
        let program = Arc::new(telos_ast::parse_source(&source, 0).unwrap_or_else(|error| {
            panic!("incremental semantic fixture for {module:?} must parse cleanly: {error}")
        }));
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
