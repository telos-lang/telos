use std::sync::Arc;

use telos_modules::{ModuleId, ModuleLinker, SourceId, SourceLocation, SourceRevision, WorkspaceModuleSession};
use telos_semantic::{SemanticAnalysis, SemanticWorkspaceInput, analyze_workspace};

/// Analyze a client against the Universe's symbolic module interfaces.
/// Runtime initialization cycles do not prevent semantic name resolution.
pub(crate) fn analyze_universe_client(source: impl Into<Arc<str>>) -> (SemanticAnalysis, ModuleId) {
    let root = tempfile::tempdir().expect("temporary client project");
    std::fs::write(root.path().join(".telos"), "").expect("client package marker");
    let path = root.path().join("main.telos");
    let location = SourceLocation {
        source_id: SourceId(path.to_string_lossy().into_owned().into()),
        display_path: path,
    };
    let mut modules = WorkspaceModuleSession::new();
    let update = modules
        .set_overlay(location.clone(), source.into(), SourceRevision(1))
        .expect("resolve client and Universe sources");
    let module = modules.module_for_source(&location.source_id).expect("client module").clone();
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
