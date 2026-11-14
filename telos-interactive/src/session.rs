//! Presentation-neutral interactive session state machine.

use crate::cell::CellOutcome;
use crate::diagnostic::InteractiveFailure;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_ast::ast::{DependencyDecl, ImportDecl, ImportRoot, Program, Statement};
use telos_ast::parse_source;
use telos_core::compiler::lib::UnitKind;
use telos_core::error::{FatalVmFault, RuntimeError, VmBootstrapError, VmDriveError};
use telos_core::heap::{ModuleKind, ObjRef};
use telos_core::modules::canonical_artifact::LoadedUniverseArtifact;
use telos_core::modules::registry::ModuleState;
use telos_core::modules::{EntrySelection, ModuleExecutionContext, ProgramCompiler};
use telos_core::vm::VM;
use telos_core::vm::execution_control::{ExecutionBudget, ExecutionCancellation};
use telos_modules::{
    FilesystemSourceProvider, ModuleId, ModuleResolver, ProjectIdentity, SourceProvider,
    discover_owning_project,
};

/// Owns a live Telos VM, interactive workspace module, and cell history
/// without writing directly to stdout or stderr.
pub struct InteractiveSession {
    pub vm: VM,
    pub module: ObjRef,
    pub context: ModuleExecutionContext,
    pub cwd: PathBuf,
    pub next_cell: usize,
    pub history: Vec<String>,
    pub faulted: Option<FatalVmFault>,
    universe_artifact: Option<Arc<LoadedUniverseArtifact>>,
}

fn init_project_context(cwd: &Path) -> ModuleExecutionContext {
    let mut context = ModuleExecutionContext::new(cwd.to_path_buf(), "__repl_session");
    if let Ok(Some(project_root)) = discover_owning_project(cwd)
        && let Some(ref mut universe) = context.project_universe
        && let Ok(root_id) = universe.load_root(&project_root)
    {
        context.session_id = ModuleId::resolved(root_id, context.session_id.path.clone());
    }
    context
}

impl InteractiveSession {
    fn from_vm(
        cwd: PathBuf,
        mut vm: VM,
        universe_artifact: Option<Arc<LoadedUniverseArtifact>>,
    ) -> Self {
        let context = init_project_context(&cwd);
        let abs_path = cwd.display().to_string();
        let module = vm.create_module_with_id(
            context.session_id.clone(),
            ModuleKind::Module,
            "main",
            &abs_path,
        );
        Self {
            vm,
            module,
            context,
            cwd,
            next_cell: 1,
            history: Vec::new(),
            faulted: None,
            universe_artifact,
        }
    }

    /// Starts a fresh interactive session rooted at `cwd`.
    pub fn start(cwd: PathBuf) -> Self {
        Self::from_vm(cwd, VM::new(), None)
    }

    /// Starts a fresh interactive session rooted at `cwd` using an explicit Universe artifact.
    pub fn start_with_universe(
        cwd: PathBuf,
        universe_artifact: Arc<LoadedUniverseArtifact>,
    ) -> Result<Self, VmBootstrapError> {
        let vm = universe_artifact.new_vm()?;
        Ok(Self::from_vm(cwd, vm, Some(universe_artifact)))
    }

    /// Constructs an interactive session around an already-initialized VM and module.
    pub fn from_parts(
        vm: VM,
        module: ObjRef,
        context: ModuleExecutionContext,
        cwd: PathBuf,
    ) -> Self {
        Self {
            vm,
            module,
            context,
            cwd,
            next_cell: 1,
            history: Vec::new(),
            faulted: None,
            universe_artifact: None,
        }
    }

    /// Evaluates one cell without resource bounds.
    pub fn eval(&mut self, src: &str) -> CellOutcome {
        self.eval_internal(src, None)
    }

    /// Evaluates one cell under a cooperative VM execution budget and cancellation token.
    pub fn eval_bounded(
        &mut self,
        src: &str,
        budget: ExecutionBudget,
        cancellation: ExecutionCancellation,
    ) -> CellOutcome {
        self.eval_internal(src, Some((budget, cancellation)))
    }

    fn eval_internal(
        &mut self,
        src: &str,
        control: Option<(ExecutionBudget, ExecutionCancellation)>,
    ) -> CellOutcome {
        if let Some(ref fault) = self.faulted {
            return CellOutcome::Failed(InteractiveFailure::Fatal(fault.clone()));
        }

        let src_norm = if src.ends_with('\n') {
            src.to_string()
        } else {
            format!("{src}\n")
        };

        self.history.push(src_norm.clone());
        self.next_cell += 1;

        let program = match parse_source(&src_norm, 0) {
            Ok(p) => p,
            Err(e) => return CellOutcome::Failed(InteractiveFailure::Syntax(e)),
        };

        let is_expr_cell = matches!(program.statements.last(), Some(Statement::Expr { .. }));

        if let Err(failure) = self.prepare_user_dependencies(&program, control.as_ref()) {
            return CellOutcome::Failed(failure);
        }

        if let Err(err) = self
            .context
            .process_cell_dependencies(&mut self.vm, self.module, &program)
        {
            return match err {
                VmDriveError::Guest(err) => CellOutcome::Failed(InteractiveFailure::Dependency(err)),
                VmDriveError::Resource(termination) => {
                    CellOutcome::Failed(InteractiveFailure::Resource(termination))
                }
                VmDriveError::Fatal(fault) => {
                    self.faulted = Some(fault.clone());
                    CellOutcome::Failed(InteractiveFailure::Fatal(fault))
                }
            };
        }

        let closure = match self.vm.compile_closure_as_with_bindings(
            self.module,
            &src_norm,
            UnitKind::Repl,
            Some(self.context.bindings.clone()),
        ) {
            Ok(c) => c,
            Err(err) => {
                let source_id = (self
                    .vm
                    .heap
                    .module(self.module)
                    .sources
                    .len()
                    .saturating_sub(1)) as u32;
                return CellOutcome::Failed(InteractiveFailure::Compile {
                    error: err,
                    source_id,
                });
            }
        };

        if let Some((budget, cancellation)) = control {
            self.vm.set_execution_control(budget, cancellation);
        }
        let drive_res = self.vm.run_cell_quiet(self.module, closure);
        self.vm.clear_execution_control();

        match drive_res {
            Ok(val) => {
                if is_expr_cell {
                    let underscore_sym = self.vm.get_or_intern("_");
                    let _ = self.vm.define_global(self.module, underscore_sym, val);
                    CellOutcome::Value(val)
                } else {
                    CellOutcome::Unit
                }
            }
            Err(VmDriveError::Guest(err)) => CellOutcome::Failed(InteractiveFailure::Runtime(err)),
            Err(VmDriveError::Resource(termination)) => {
                CellOutcome::Failed(InteractiveFailure::Resource(termination))
            }
            Err(VmDriveError::Fatal(fault)) => {
                self.faulted = Some(fault.clone());
                CellOutcome::Failed(InteractiveFailure::Fatal(fault))
            }
        }
    }

    fn prepare_user_dependencies(
        &mut self,
        program: &Program,
        control: Option<&(ExecutionBudget, ExecutionCancellation)>,
    ) -> Result<(), InteractiveFailure> {
        if program.preamble.dependencies.is_empty() {
            return Ok(());
        }
        let Some(ref universe) = self.context.project_universe else {
            return Ok(());
        };
        let fs_provider = FilesystemSourceProvider::new();
        let mut resolver = ModuleResolver::new(universe, &fs_provider);
        let mut units_to_init = Vec::new();
        for dep in &program.preamble.dependencies {
            let import_path = match dep {
                DependencyDecl::Import(ImportDecl::Module(m)) => &m.path,
                DependencyDecl::Import(ImportDecl::Selective(s)) => &s.path,
                _ => continue,
            };
            if matches!(
                &import_path.root,
                ImportRoot::Absolute(seg)
                    if matches!(seg.name.as_str(), "universe" | "core" | "std")
            ) {
                continue;
            }
            let Ok(resolved) = resolver.resolve_import(&self.context.session_id, import_path)
            else {
                continue;
            };
            if let ProjectIdentity::Resolved(proj_id) = resolved.id.project {
                let already_init = self
                    .vm
                    .module_registry
                    .get(&resolved.id)
                    .is_some_and(|rec| rec.state == ModuleState::Initialized);
                if already_init {
                    continue;
                }
                if let Some(proj) = universe.get_project(proj_id)
                    && let Ok(unit) = fs_provider.locate(proj, &resolved.id.path)
                {
                    units_to_init.push(unit.source.display_path);
                }
            }
        }
        for path in units_to_init {
            let compiled = if let Some(ref artifact) = self.universe_artifact {
                artifact.compile_user_entry(EntrySelection::Module(path.clone()))
            } else {
                ProgramCompiler::compile_entry_selection_with_mode(
                    EntrySelection::Module(path.clone()),
                    self.vm.compile_mode,
                )
            };
            let compiled = match compiled {
                Ok(compiled) => compiled,
                Err(err) => {
                    return Err(InteractiveFailure::Dependency(
                        RuntimeError::Internal(format!(
                            "failed to compile dependency {}: {err}",
                            path.display()
                        ))
                        .into(),
                    ));
                }
            };
            if let Some((budget, cancellation)) = control {
                self.vm
                    .set_execution_control(budget.clone(), cancellation.clone());
            }
            let run_res = self.vm.run_compiled(&compiled);
            self.vm.clear_execution_control();
            if let Err(err) = run_res {
                return Err(match err {
                    VmDriveError::Guest(err) => InteractiveFailure::Dependency(err),
                    VmDriveError::Resource(termination) => {
                        InteractiveFailure::Resource(termination)
                    }
                    VmDriveError::Fatal(fault) => {
                        self.faulted = Some(fault.clone());
                        InteractiveFailure::Fatal(fault)
                    }
                });
            }
        }
        Ok(())
    }

    /// Discards session state and re-runs accumulated cell history in order.
    /// Stops at the first failing cell and returns its 1-based index and failure.
    pub fn reload(&mut self) -> Result<(), (usize, InteractiveFailure)> {
        let old_history = std::mem::take(&mut self.history);
        let abs_path = self.cwd.display().to_string();
        let mut new_vm = match self.universe_artifact {
            Some(ref artifact) => artifact.new_vm().map_err(|err| {
                (
                    0,
                    InteractiveFailure::Dependency(
                        RuntimeError::Internal(format!(
                            "failed to reload VM from toolchain Universe: {err}"
                        ))
                        .into(),
                    ),
                )
            })?,
            None => VM::new(),
        };
        let new_context = init_project_context(&self.cwd);
        let new_module = new_vm.create_module_with_id(
            new_context.session_id.clone(),
            ModuleKind::Module,
            "main",
            &abs_path,
        );

        self.vm = new_vm;
        self.module = new_module;
        self.context = new_context;
        self.next_cell = 1;
        self.history = Vec::new();
        self.faulted = None;

        for (idx, cell_src) in old_history.iter().enumerate() {
            if let CellOutcome::Failed(failure) = self.eval(cell_src) {
                return Err((idx + 1, failure));
            }
        }
        Ok(())
    }
}
