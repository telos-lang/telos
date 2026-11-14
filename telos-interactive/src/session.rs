//! Presentation-neutral interactive session state machine.

use crate::cell::CellOutcome;
use crate::diagnostic::InteractiveFailure;
use std::path::PathBuf;
use telos_ast::ast::Statement;
use telos_ast::parse_source;
use telos_core::compiler::lib::UnitKind;
use telos_core::error::{FatalVmFault, VmDriveError};
use telos_core::heap::{ModuleKind, ObjRef};
use telos_core::modules::ModuleExecutionContext;
use telos_core::vm::VM;
use telos_core::vm::execution_control::{ExecutionBudget, ExecutionCancellation};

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
}

impl InteractiveSession {
    /// Starts a fresh interactive session rooted at `cwd`.
    pub fn start(cwd: PathBuf) -> Self {
        let mut vm = VM::new();
        let context = ModuleExecutionContext::new(cwd.clone(), "main");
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
        }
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

    /// Discards session state and re-runs accumulated cell history in order.
    /// Stops at the first failing cell and returns its 1-based index and failure.
    pub fn reload(&mut self) -> Result<(), (usize, InteractiveFailure)> {
        let old_history = std::mem::take(&mut self.history);
        let abs_path = self.cwd.display().to_string();
        let mut new_vm = VM::new();
        let new_context = ModuleExecutionContext::new(self.cwd.clone(), "main");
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
