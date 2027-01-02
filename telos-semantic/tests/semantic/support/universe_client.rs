use std::sync::Arc;

use telos_modules::{ModuleId, ModuleLinker, SourceId, SourceLocation, SourceRevision, WorkspaceModuleSession};
use telos_semantic::{SemanticAnalysis, SemanticWorkspaceInput, analyze_workspace};

/// Analyze a client against the Universe's symbolic module interfaces.
/// Runtime initialization cycles do not prevent semantic name resolution.
pub(crate) fn analyze_universe_client(source: impl Into<Arc<str>>) -> (SemanticAnalysis, ModuleId) {
    let source = source.into();
    analyze_universe_client_modules(&[("main.telos", source.as_ref())], "main.telos")
}

/// Analyze a multi-module client package against the Universe's symbolic module interfaces.
pub(crate) fn analyze_universe_client_modules(files: &[(&str, &str)], entry: &str) -> (SemanticAnalysis, ModuleId) {
    let root = tempfile::tempdir().expect("temporary client project");
    std::fs::write(root.path().join(".telos"), "").expect("client package marker");
    let mut modules = WorkspaceModuleSession::new();
    let mut entry_location = None;
    let mut last_update = None;
    for &(rel_path, content) in files {
        let path = root.path().join(rel_path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create client module parent dir");
        }
        std::fs::write(&path, content).expect("write client module");
        let location = SourceLocation {
            source_id: SourceId(path.to_string_lossy().into_owned().into()),
            display_path: path,
        };
        let update = modules
            .set_overlay(location.clone(), Arc::from(content), SourceRevision(1))
            .expect("resolve client and Universe sources");
        if rel_path == entry {
            entry_location = Some(location);
        }
        last_update = Some(update);
    }
    let entry_location = entry_location.expect("entry file present in client modules");
    let update = last_update.expect("at least one client module");
    let module = modules.module_for_source(&entry_location.source_id).expect("client module").clone();
    let interfaces = update.interfaces.iter().map(|(id, interface)| (id.clone(), (**interface).clone())).collect();
    let symbolic = Arc::new(
        ModuleLinker::new(Arc::new(modules.universe().clone()), interfaces)
            .link_semantic(module.clone(), modules.resolved_imports())
            .expect("symbolically link client and Universe"),
    );
    let input = SemanticWorkspaceInput::new(symbolic.to_unfinalized_program(), update.sources, 1)
        .with_semantic_linked(symbolic)
        .with_import_products(update.import_products)
        .with_canonical_import_products();
    (analyze_workspace(input).expect("analyze client and Universe"), module)
}
