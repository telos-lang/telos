use std::ops::{Deref, DerefMut};
use std::path::PathBuf;
use telos_core::heap::Object;
use telos_core::value::Value;
use telos_core::vm::VM;
use telos_interactive::{CellOutcome as InteractiveOutcome, InteractiveFailure, InteractiveSession};

/// Outcome of evaluating a single REPL cell.
#[derive(Debug)]
pub enum CellOutcome {
    /// An expression cell; render `// => {0}` (§S4 value echo).
    Value(Value),
    /// A statement cell; render nothing.
    Unit,
    /// Compile or runtime failure; diagnostic has already been printed.
    Failed,
}

/// Helper trait for error-guarded string rendering of REPL cell evaluation results.
pub trait ValueExt {
    /// Renders `self` for value echo by **sending `toString`**, degrading to the
    /// receiver's class name if that send raises (U-REPL §S4,
    /// [PDR-0008](../../../docs/decisions/0008-cell-boundary-diagnostics-and-state-hygiene.md) §4).
    fn to_string_guarded(&self, vm: &mut VM) -> String;
}

impl ValueExt for Value {
    fn to_string_guarded(&self, vm: &mut VM) -> String {
        match self.to_display_string(vm) {
            Ok(rendered) => rendered,
            Err(_) => {
                vm.unwind_cell();
                degraded_render(*self, vm)
            }
        }
    }
}

/// Renders `value` without dispatching, for use when `toString` itself raised.
fn degraded_render(value: Value, vm: &VM) -> String {
    if let Some(id) = value.as_obj() {
        match vm.heap.get(id) {
            Object::Instance(inst) => format!("<instance of {}>", vm.heap.class(inst.class).name_copy()),
            Object::Class(c) => c.name_copy(),
            _ => value.to_string(vm),
        }
    } else {
        value.to_string(vm)
    }
}

/// Holds per-session state for one Telos REPL invocation, delegating core
/// evaluation and state management to [`InteractiveSession`].
pub struct ReplSession {
    pub inner: InteractiveSession,
}

impl Deref for ReplSession {
    type Target = InteractiveSession;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for ReplSession {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl ReplSession {
    /// Starts a new REPL session rooted at the given working directory.
    pub fn start(cwd: PathBuf) -> ReplSession {
        ReplSession {
            inner: InteractiveSession::start(cwd),
        }
    }

    /// Evaluates one input cell and renders any failures to stderr.
    pub fn eval(&mut self, src: &str) -> CellOutcome {
        let src_norm = if src.ends_with('\n') {
            src.to_string()
        } else {
            format!("{src}\n")
        };
        match self.inner.eval(src) {
            InteractiveOutcome::Value(val) => CellOutcome::Value(val),
            InteractiveOutcome::Unit => CellOutcome::Unit,
            InteractiveOutcome::Failed(failure) => {
                self.render_failure(&src_norm, &failure);
                CellOutcome::Failed
            }
        }
    }

    fn render_failure(&mut self, src_norm: &str, failure: &InteractiveFailure) {
        let config = telos_core::diagnostics::active_render_config();
        match failure {
            InteractiveFailure::Syntax(e) => {
                let source = telos_core::diagnostics::syntax::SyntaxDiagnosticSource {
                    path: None,
                    text: src_norm,
                };
                eprint!(
                    "{}",
                    telos_core::diagnostics::syntax::render_syntax_diagnostic(e, Some(source), &config)
                );
            }
            InteractiveFailure::Dependency(err) => {
                eprintln!("Dependency resolution error: {err}");
            }
            InteractiveFailure::Compile { error, source_id } => {
                let module = self.inner.vm.heap.module(self.inner.module);
                let source = module.source_at(*source_id).map(|source| source.as_str());
                let source = source.map(|text| telos_core::diagnostics::compiler::DiagnosticSource {
                    path: Some(module.path.as_str()),
                    text,
                });
                let rendered = telos_core::diagnostics::compiler::render_compile_failure(error, source, &config);
                eprint!("{rendered}");
            }
            InteractiveFailure::Runtime(err) => {
                self.inner.vm.report_runtime_error(err);
            }
            InteractiveFailure::Resource(termination) => {
                eprintln!("{termination}");
            }
            InteractiveFailure::Fatal(fault) => {
                eprintln!("{fault}");
            }
        }
    }

    /// Discards session state and re-runs accumulated cell history in order.
    pub fn reload(&mut self) -> bool {
        match self.inner.reload() {
            Ok(()) => true,
            Err((cell_num, failure)) => {
                let src = self
                    .inner
                    .history
                    .get(cell_num.saturating_sub(1))
                    .cloned()
                    .unwrap_or_default();
                self.render_failure(&src, &failure);
                eprintln!("Reload halted at cell {cell_num}: evaluation failed.");
                false
            }
        }
    }
}
