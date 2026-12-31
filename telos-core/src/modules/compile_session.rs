//! Incremental compilation session for standalone modules and language corpus fixtures.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
#[cfg(any(test, feature = "test-timings"))]
use std::time::{Duration, Instant};

use telos_modules::{
    ModuleId, ModulePath, SourceId, SourceLocation, SourceRevision, SyntheticProjectIdAllocator, WorkspaceModuleSessionError, WorkspaceSourceBatchMutation,
};
use telos_semantic::SemanticWorkspaceSession;

use super::compile::{AnalyzedProgram, CompiledProgram, ModuleLoweringCache, ProgramCompileError, ProgramCompiler};

/// A persistent compilation session that replaces one fixture module at a time.
///
/// The module ID and source ID are allocated once per session. Each fixture
/// mutation updates the source location and text under those retained identities,
/// allowing the module and semantic sessions to invalidate prior fixture facts.
pub struct ProgramCompilationSession {
    semantic_session: SemanticWorkspaceSession,
    generation: u64,
    fixture_module_id: ModuleId,
    fixture_source_id: SourceId,
    lowering_cache: ModuleLoweringCache,
    #[cfg(any(test, feature = "test-timings"))]
    last_fixture_timing: crate::instrumentation::FixtureTiming,
    #[cfg(any(test, feature = "test-timings"))]
    pending_session_init: Duration,
}

impl ProgramCompilationSession {
    /// Creates a standalone session backed by the configured or canonical Universe formal image.
    pub fn standalone() -> Result<Self, ProgramCompileError> {
        #[cfg(any(test, feature = "test-timings"))]
        let init_started = Instant::now();
        let image = if let Some(artifact) = crate::modules::universe_artifact_store::configured_universe_artifact() {
            Arc::clone(&artifact.formal_image)
        } else {
            Arc::clone(
                telos_semantic::canonical_image::canonical_universe_formal_image()
                    .map_err(|error| ProgramCompileError::ExternalSemanticAuthority(error.to_string()))?,
            )
        };
        let mut semantic_session = SemanticWorkspaceSession::from_image(telos_semantic::identity::WorkspaceId::from_raw(1), image)
            .with_query_budget(super::compile::package_semantic_query_budget());
        semantic_session.module_session_mut().set_admit_testing_headers(true);
        #[cfg(any(test, feature = "test-timings"))]
        let pending_session_init = init_started.elapsed();
        let mut synthetic_ids = SyntheticProjectIdAllocator;
        let fixture_module_id = ModuleId::synthetic(synthetic_ids.allocate(), ModulePath::root());
        let fixture_source_id = SourceId(format!("telos-perf003-fixture:{fixture_module_id}").into());
        Ok(Self {
            semantic_session,
            generation: 0,
            fixture_module_id,
            fixture_source_id,
            lowering_cache: ModuleLoweringCache::new(),
            #[cfg(any(test, feature = "test-timings"))]
            last_fixture_timing: crate::instrumentation::FixtureTiming::default(),
            #[cfg(any(test, feature = "test-timings"))]
            pending_session_init,
        })
    }

    /// Replaces the current fixture source and compiles it through the retained
    /// module and semantic sessions.
    pub fn compile_fixture(&mut self, path: &Path, source_text: &str) -> Result<CompiledProgram, ProgramCompileError> {
        self.compile_fixture_with_mode(path, source_text, crate::compiler::attributes::CompileMode::Debug)
    }

    /// Replaces a fixture while keeping semantic projection and VM guard mode
    /// aligned. Executable requirements use the same finalizer as fresh entry analysis.
    pub fn compile_fixture_with_mode(
        &mut self,
        path: &Path,
        source_text: &str,
        compile_mode: crate::compiler::attributes::CompileMode,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        self.compile_fixture_with_mode_and_options(path, source_text, compile_mode, &super::compile::ProgramCompilationOptions::default())
    }

    /// Replaces a fixture with explicit compilation options (such as `observe_expectations`).
    pub fn compile_fixture_with_options(
        &mut self,
        path: &Path,
        source_text: &str,
        compile_mode: crate::compiler::attributes::CompileMode,
        options: &super::compile::ProgramCompilationOptions,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        self.compile_fixture_with_mode_and_options(path, source_text, compile_mode, options)
    }

    fn compile_fixture_with_mode_and_options(
        &mut self,
        path: &Path,
        source_text: &str,
        compile_mode: crate::compiler::attributes::CompileMode,
        options: &super::compile::ProgramCompilationOptions,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        #[cfg(any(test, feature = "test-timings"))]
        {
            self.last_fixture_timing = crate::instrumentation::FixtureTiming {
                semantic_session_init: std::mem::take(&mut self.pending_session_init),
                ..crate::instrumentation::FixtureTiming::default()
            };
        }
        #[cfg(any(test, feature = "test-timings"))]
        let parse_started = Instant::now();
        let parsed = telos_ast::parse(source_text, 0);
        #[cfg(any(test, feature = "test-timings"))]
        {
            self.last_fixture_timing.compile_parse = parse_started.elapsed();
        }
        if let Some(error) = parsed.errors.first() {
            return Err(ProgramCompileError::Parse(error.clone()));
        }

        for dependency in &parsed.program.preamble.dependencies {
            let import_path = match dependency {
                telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(decl)) => &decl.path,
                telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(decl)) => &decl.path,
                telos_ast::ast::DependencyDecl::ReExport(decl) => &decl.path,
                telos_ast::ast::DependencyDecl::Expose(decl) => {
                    return Err(ProgramCompileError::StandaloneImportRequiresPackageContext {
                        import_name: decl.child.name.clone().into(),
                    });
                }
            };
            if !matches!(&import_path.root, telos_ast::ast::ImportRoot::Absolute(root) if root.name == "universe") {
                return Err(ProgramCompileError::StandaloneImportRequiresPackageContext {
                    import_name: import_path.to_string().into(),
                });
            }
        }

        self.generation = self.generation.saturating_add(1);
        let location = SourceLocation {
            source_id: self.fixture_source_id.clone(),
            display_path: path.to_path_buf(),
        };
        let mutation = WorkspaceSourceBatchMutation::SetOverlayForModule {
            module: self.fixture_module_id.clone(),
            source: location,
            text: Arc::from(source_text),
            revision: SourceRevision(self.generation),
            recovered_program: Some(Arc::new(parsed.program)),
        };

        #[cfg(any(test, feature = "test-timings"))]
        let link_started = Instant::now();
        let module_update = match self.semantic_session.module_session_mut().apply_batch([mutation]) {
            Ok(update) => update,
            Err(error) => {
                #[cfg(any(test, feature = "test-timings"))]
                {
                    self.last_fixture_timing.compile_link = link_started.elapsed();
                }
                return Err(map_workspace_error(error));
            }
        };
        #[cfg(any(test, feature = "test-timings"))]
        {
            self.last_fixture_timing.compile_link = link_started.elapsed();
        }
        #[cfg(any(test, feature = "test-timings"))]
        let semantic_started = Instant::now();
        let module_session = self.semantic_session.module_session();
        let project_universe = Arc::new(module_session.universe().clone());
        let mut linker = telos_modules::ModuleLinker::new(
            project_universe.clone(),
            module_session
                .interfaces()
                .iter()
                .map(|(id, (interface, _))| (id.clone(), interface.as_ref().clone()))
                .collect(),
        );
        if let Some(external) = self.semantic_session.external_modules() {
            linker = linker.with_external_modules(Arc::clone(external));
        }
        let entry = self.fixture_module_id.clone();
        let semantic_linked = Arc::new(linker.link_semantic(entry.clone(), module_session.resolved_imports())?);
        let publication = self.semantic_session.update_executable_module_workspace(
            module_update,
            semantic_linked.clone(),
            super::compile::semantic_attribute_execution_mode(compile_mode),
            &telos_semantic::db::CancellationToken::new(),
        )?;
        #[cfg(any(test, feature = "test-timings"))]
        {
            self.last_fixture_timing.semantic_update = semantic_started.elapsed();
        }
        let runtime_modules = BTreeSet::from([entry.clone()]);
        let linked = super::compile::finalize_analyzed_link(
            &linker,
            semantic_linked.as_ref(),
            &publication.snapshot,
            publication.snapshot.sources().as_ref(),
            &runtime_modules,
        )?;
        let analyzed = AnalyzedProgram {
            compile_mode,
            project_universe,
            linked,
            sources: publication.snapshot.sources().as_ref().clone(),
            semantic: publication.snapshot,
            runtime_modules,
            entry,
        };

        #[cfg(any(test, feature = "test-timings"))]
        let projection_started = Instant::now();
        let compiled = ProgramCompiler::compile_analyzed_with_cache_and_options(&analyzed, &mut self.lowering_cache, options);
        #[cfg(any(test, feature = "test-timings"))]
        {
            self.last_fixture_timing.compile_projection = projection_started.elapsed();
        }
        compiled
    }

    /// Returns the latest fixture timing breakdown when test timing support is enabled.
    #[cfg(any(test, feature = "test-timings"))]
    pub fn last_fixture_timing(&self) -> &crate::instrumentation::FixtureTiming {
        &self.last_fixture_timing
    }
}

fn map_workspace_error(error: WorkspaceModuleSessionError) -> ProgramCompileError {
    match error {
        WorkspaceModuleSessionError::Project(error) => error.into(),
        WorkspaceModuleSessionError::Module(error) => (*error).into(),
        WorkspaceModuleSessionError::Resolution(error) => error.into(),
        WorkspaceModuleSessionError::Interface(error) => error.into(),
        WorkspaceModuleSessionError::Link(error) => error.into(),
        WorkspaceModuleSessionError::Source(error) => error.into(),
        WorkspaceModuleSessionError::Parse { error, .. } => ProgramCompileError::Parse(error),
        WorkspaceModuleSessionError::UnknownSource(source) => ProgramCompileError::Io(format!("unknown source {source}")),
        WorkspaceModuleSessionError::InvalidSourcePath(path) => ProgramCompileError::Io(format!("invalid source path {}", path.display())),
        other => ProgramCompileError::Io(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::compile::{EntrySelection, ProgramCompileError};

    fn semantic_error(result: Result<CompiledProgram, ProgramCompileError>) -> crate::modules::compile::ProgramSemanticDiagnostics {
        match result {
            Err(ProgramCompileError::Semantic(diagnostics)) => diagnostics,
            Ok(_) => panic!("expected semantic failure, compilation succeeded"),
            Err(error) => panic!("expected semantic failure, got {error}"),
        }
    }

    fn write_fixture(path: &Path, source: &str) {
        std::fs::write(path, source).unwrap();
    }

    fn declared_type_shape(fact: &telos_semantic::DeclaredTypeFact, presenter: &telos_semantic::TypePresenter<'_>) -> String {
        use telos_semantic::{DeclaredTypeState, types::TypeTerm};

        let state = match &fact.state {
            DeclaredTypeState::Known(TypeTerm::Canonical(ty)) => {
                format!("Known({})", presenter.present_type(*ty))
            }
            DeclaredTypeState::Known(TypeTerm::SelfType(_)) => "Known(SelfType)".to_owned(),
            DeclaredTypeState::Known(TypeTerm::Infer(_)) => "Known(Infer)".to_owned(),
            DeclaredTypeState::Dynamic(reason) => format!("Dynamic({reason:?})"),
            DeclaredTypeState::Unknown(reason) => format!("Unknown({reason:?})"),
        };
        format!("{:?}:{state}", fact.basis)
    }

    fn signature_shape(module: &crate::modules::compile::CompiledModule, store: &telos_semantic::TypeStore) -> Vec<String> {
        let presenter = telos_semantic::TypePresenter::new(store);
        let mut shape = module
            .lowering
            .callable_signatures
            .iter()
            .filter(|(_, signature)| signature.owner.module == module.id)
            .map(|(_, signature)| {
                let parameters = signature
                    .parameters
                    .iter()
                    .map(|parameter| {
                        format!(
                            "{}:{:?}:{:?}:{}",
                            parameter.local_name,
                            parameter.external_label,
                            parameter.rest,
                            declared_type_shape(&parameter.declared_type, &presenter)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    "{}|{}|{:?}|[{parameters}]|{}",
                    signature.owner.name,
                    signature.selector.encode(),
                    signature.side,
                    declared_type_shape(&signature.declared_return, &presenter)
                )
            })
            .collect::<Vec<_>>();
        shape.sort();
        shape
    }

    fn declaration_shape(module: &crate::modules::compile::CompiledModule) -> Vec<String> {
        let mut shape = module
            .plan
            .declarations
            .iter()
            .map(|declaration| match declaration {
                crate::modules::artifact::RuntimeDeclarationBlueprint::Class(class) => format!(
                    "class:{}:{:?}:{}:{}",
                    class.symbol.name,
                    class.superclass.as_ref().map(|symbol| symbol.name.as_ref()),
                    class.fields.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(","),
                    class.methods.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(",")
                ),
                crate::modules::artifact::RuntimeDeclarationBlueprint::Enum(enumeration) => format!(
                    "enum:{}:{}",
                    enumeration.symbol.name,
                    enumeration
                        .variants
                        .iter()
                        .map(|variant| format!("{}:{:?}:{}", variant.name, variant.shape, variant.payload_arity))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                crate::modules::artifact::RuntimeDeclarationBlueprint::Global { symbol, mutable } => {
                    format!("global:{}:{mutable}", symbol.name)
                }
            })
            .collect::<Vec<_>>();
        shape.sort();
        shape
    }

    #[test]
    fn retained_fixture_mode_transitions_preserve_the_selected_execution_policy() {
        use crate::compiler::attributes::CompileMode;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("mode.telos");
        let source = "class Probe { @requires(true) @ensures(true) value() -> Int = 42 }\n";
        let mut session = ProgramCompilationSession::standalone().unwrap();
        let mut entry = None;
        for mode in [CompileMode::Debug, CompileMode::Release, CompileMode::Unchecked, CompileMode::Debug] {
            let program = session
                .compile_fixture_with_mode(&path, source, mode)
                .expect("retained mode transition compiles");
            assert_eq!(program.compile_mode(), mode);
            if let Some(previous) = &entry {
                assert_eq!(&program.entry, previous, "mode transitions keep the fixture identity");
            }
            entry = Some(program.entry);
        }
    }

    #[test]
    fn replacement_keeps_module_identity_and_publishes_fixture_path() {
        let directory = tempfile::tempdir().unwrap();
        let first_path = directory.path().join("first.telos");
        let second_path = directory.path().join("second.telos");
        let mut session = ProgramCompilationSession::standalone().unwrap();

        let first = session.compile_fixture(&first_path, "const first: Int = 1\n").unwrap();
        let second = session.compile_fixture(&second_path, "const second: Int = 2\n").unwrap();

        assert_eq!(first.entry, second.entry, "fixture replacement retains its module identity");
        let first_source = first.modules[&first.entry].source.as_ref().unwrap();
        let second_source = second.modules[&second.entry].source.as_ref().unwrap();
        assert_eq!(first_source.source_id, second_source.source_id);
        assert_eq!(first_source.display_path, telos_modules::source::canonicalize_path(&first_path));
        assert_eq!(second_source.display_path, telos_modules::source::canonicalize_path(&second_path));
        assert_eq!(second.modules.len(), 1, "standalone result contains only the current fixture module");
    }

    #[test]
    fn retained_random_fixture_replacement_publishes_current_source() {
        let mut session = ProgramCompilationSession::standalone().unwrap();
        let path = Path::new("random-retained.telos");
        let first = "from universe.random import Xoshiro256PlusPlus\nlet result = Xoshiro256PlusPlus.seed(42).nextU64\n";
        let second = "from universe.random import Xoshiro256PlusPlus\nlet result = Xoshiro256PlusPlus.seed(7).nextU64\n";
        for source in [
            first,
            second,
            "const result: Int = 17\n",
            second,
            include_str!("../../tests/fixtures/language/random/random_foundation.telos"),
            include_str!("../../tests/fixtures/language/random/random_syntax.telos"),
            first,
        ] {
            let program = session.compile_fixture(path, source).unwrap();
            assert_eq!(program.modules[&program.entry].source_text.as_deref(), Some(source));
            let warm_store = &session.semantic_session.last_snapshot().unwrap().store;

            let mut cold_session = ProgramCompilationSession::standalone().unwrap();
            let cold = cold_session.compile_fixture(path, source).unwrap();
            let cold_store = &cold_session.semantic_session.last_snapshot().unwrap().store;

            assert_eq!(
                program.modules[&program.entry].lowering.associated.len(),
                cold.modules[&cold.entry].lowering.associated.len()
            );
            assert_eq!(
                signature_shape(&program.modules[&program.entry], warm_store),
                signature_shape(&cold.modules[&cold.entry], cold_store)
            );
        }
    }

    #[test]
    fn replaced_fixture_does_not_leak_declarations_or_bindings() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.telos");
        let mut session = ProgramCompilationSession::standalone().unwrap();

        session.compile_fixture(&path, "class FixtureOnly {}\n").unwrap();
        let declaration = session.compile_fixture(&path, "class UsesFixtureOnly is FixtureOnly {}\n");
        assert!(declaration.is_err(), "a later fixture must not inherit the prior class declaration");
        assert!(declaration.unwrap_err().to_string().contains("FixtureOnly"));

        session.compile_fixture(&path, "const fixture_binding: Int = 1\n").unwrap();
        // The binding exists only in the replaced fixture: an unresolved read in
        // the next replacement must fail name resolution rather than rebind to
        // the declaration left behind by the preceding fixture.
        let binding = session.compile_fixture(&path, "fixture_binding\n");
        let message = binding.expect_err("a replaced fixture must not keep the prior binding").to_string();
        assert!(message.contains("fixture_binding"), "the unresolved name must be reported, got {message}");
    }

    #[test]
    fn replacement_removes_imports_and_recovers_with_cold_compile_parity() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.telos");
        let source_a = "import universe.selector\nclass FixtureShape { value -> Int = 42 }\n";
        let mut session = ProgramCompilationSession::standalone().unwrap();

        write_fixture(&path, source_a);
        let first = session.compile_fixture(&path, source_a).unwrap();
        let module_id = first.entry.clone();
        let first_module = &first.modules[&module_id];
        assert!(!session.semantic_session.module_session().interface(&module_id).unwrap().imports.is_empty());

        let source_b = "const broken: String = 1\n";
        write_fixture(&path, source_b);
        let reused_error = semantic_error(session.compile_fixture(&path, source_b));
        assert!(
            session.semantic_session.module_session().interface(&module_id).unwrap().imports.is_empty(),
            "replacement must remove imports that disappeared from the fixture"
        );
        let cold_error = semantic_error(ProgramCompiler::compile_entry_selection(EntrySelection::Module(path.clone())));
        let reused_diagnostics = reused_error.for_module(&module_id);
        let cold_snapshot = cold_error.snapshot.as_ref().unwrap();
        let cold_module = cold_snapshot
            .sources
            .iter()
            .find(|(_, unit)| {
                unit.source
                    .as_ref()
                    .is_some_and(|source| source.display_path == telos_modules::source::canonicalize_path(&path))
            })
            .map(|(module, _)| module)
            .expect("cold compile source path");
        let cold_diagnostics = cold_error.for_module(cold_module);
        assert_eq!(reused_diagnostics.len(), 1);
        assert_eq!(cold_diagnostics.len(), 1);
        assert_eq!(reused_diagnostics[0].code, cold_diagnostics[0].code);
        assert_eq!(reused_diagnostics[0].message, cold_diagnostics[0].message);
        assert_eq!(reused_diagnostics[0].primary_range, cold_diagnostics[0].primary_range);
        assert_eq!(
            reused_error.snapshot.as_ref().unwrap().sources[&module_id]
                .source
                .as_ref()
                .unwrap()
                .display_path,
            telos_modules::source::canonicalize_path(&path)
        );

        let source_c = "import universe.selector\nclass FixtureShape { value -> Int = 42 }\n";
        write_fixture(&path, source_c);
        let last = session.compile_fixture(&path, source_c).unwrap();
        let warm_store = &session.semantic_session.last_snapshot().unwrap().store;

        let mut cold_session = ProgramCompilationSession::standalone().unwrap();
        let cold = cold_session.compile_fixture(&path, source_c).unwrap();
        let cold_store = &cold_session.semantic_session.last_snapshot().unwrap().store;

        assert_eq!(first.modules[&module_id].plan.declarations, last.modules[&module_id].plan.declarations);
        assert_eq!(first_module.lowering.callable_signatures, last.modules[&module_id].lowering.callable_signatures);
        assert_eq!(
            signature_shape(&last.modules[&module_id], warm_store),
            signature_shape(&cold.modules[&cold.entry], cold_store),
            "reused and cold compilation preserve callable declaration signatures"
        );
        assert_eq!(
            declaration_shape(&last.modules[&module_id]),
            declaration_shape(&cold.modules[&cold.entry]),
            "reused and cold compilation preserve declaration shapes"
        );
    }

    #[test]
    fn retained_fixture_finalizes_canonical_reads_and_removes_stale_requirements() {
        fn reads(program: &CompiledProgram) -> BTreeSet<telos_modules::LinkedReadSpec> {
            program.linked.runtime_reads_for(&program.entry).map(|(target, _)| target.clone()).collect()
        }
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("fixture.telos");
        let source = "System.gc()\n";
        let mut session = ProgramCompilationSession::standalone().unwrap();
        let first = session.compile_fixture(&path, source).unwrap();
        let system = telos_modules::LinkedReadSpec::Binding(telos_modules::SymbolId {
            module: telos_semantic::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::System).module,
            name: "System".into(),
        });
        assert!(reads(&first).contains(&system), "emitted class reads must have a finalized canonical slot");
        let without_system = session.compile_fixture(&path, "let value = 1\n").unwrap();
        assert_eq!(first.entry, without_system.entry);
        assert!(!reads(&without_system).contains(&system), "removed source reads must not survive finalization");
        let restored = session.compile_fixture(&path, source).unwrap();
        let mut cold = ProgramCompilationSession::standalone().unwrap();
        let cold = cold.compile_fixture(&path, source).unwrap();
        assert_eq!(reads(&restored), reads(&cold), "retained and cold executable targets must agree");
        assert!(reads(&restored).contains(&system));
    }
}
