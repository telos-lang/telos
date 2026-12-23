//! Fatal VM faults and the terminal VM lifecycle.
//!
//! A fatal fault (for example `unreachable()`) is a distinct control plane from
//! guest errors. Once observed, the VM is terminal: no further guest bytecode
//! runs, no other fiber is scheduled, and no handler or `ensure` cleanup can
//! intercept the fault. The lifecycle state, not the error value, is the
//! authority, so a native layer that mistakenly rewrites a fatal error into an
//! ordinary one still cannot let guest execution continue.

use crate::error::{
    FatalFaultKind, FatalTraceEntry, FatalVmFault, PhError, RuntimeError, VmDriveError, VmDriveResult, VmExecutionOutcome, VmExecutionResult, VmExitStatus,
};
use crate::value::Value;
use crate::vm::VM;
use telos_common::range::SourceRange;

/// Whether the VM may still execute guest code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum VmLifecycle {
    /// Guest code may run.
    Live,
    /// Guest code requested process exit via `System.exit(code)`.
    /// Shutdown has already run once; no further guest code may run.
    Exited(VmExitStatus),
    /// A fatal fault was observed; no guest code may ever run again.
    Terminal(FatalVmFault),
}

impl VM {
    /// Records a fatal fault, marks the VM terminal, and returns the error to
    /// propagate.
    ///
    /// Creates no Telos object and sends no guest message: the fault is built
    /// from VM metadata only. The first fault wins; a later one returns the
    /// original.
    pub(crate) fn enter_fatal(&mut self, kind: FatalFaultKind, source: Option<SourceRange>) -> VmDriveError {
        if let VmLifecycle::Terminal(fault) = &self.lifecycle {
            return VmDriveError::Fatal(fault.clone());
        }
        let member = self.frames.last().map(|frame| {
            let closure = self.heap.closure(frame.closure);
            let selector = closure
                .intrinsic_context
                .as_ref()
                .map(|context| context.selector)
                .unwrap_or(closure.callable.name_sym);
            self.resolve_symbol(selector).to_owned()
        });
        let trace = self
            .frames
            .iter()
            .rev()
            .take(FatalVmFault::MAX_TRACE)
            .map(|frame| FatalTraceEntry {
                callable: self.resolve_symbol(self.heap.closure(frame.closure).callable.name_sym).to_owned(),
                call_site: frame.caller_source,
            })
            .collect();
        let fault = FatalVmFault { kind, source, member, trace };
        self.lifecycle = VmLifecycle::Terminal(fault.clone());
        VmDriveError::Fatal(fault)
    }

    /// Transitions the VM into the controlled `Exited(status)` lifecycle state
    /// and executes runtime shutdown owners (`Reactor::shutdown`, leak
    /// reporting, `ResourceTable::drain`, and `RuntimeIo` flush) exactly once.
    ///
    /// Process exit is immediate and non-catchable: pending `Block.on` handlers,
    /// `Block.ensure` cleanups, and queued fibers are discarded without running.
    pub(crate) fn enter_exit(&mut self, status: VmExitStatus) -> VmExitStatus {
        match &self.lifecycle {
            VmLifecycle::Exited(existing) => return *existing,
            VmLifecycle::Terminal(_) => return status,
            VmLifecycle::Live => {}
        }
        self.lifecycle = VmLifecycle::Exited(status);
        self.pending_candidate_probe = None;
        self.clear_control_stack_revoking_cells();
        self.interception_state.clear_active_continuations();
        self.ready_queue.clear();

        // Collect leak diagnostics before shutting down the reactor and draining resources.
        let mut leak_lines = Vec::new();
        for (_idx, kind, site) in self.resources.leaks_detail() {
            let site_str = site.map(|s| format!("{}:{}", s.start, s.end)).unwrap_or_else(|| "unknown".to_string());
            leak_lines.push(format!("Unclosed resource kind: {kind} opened at {site_str}"));
        }
        leak_lines.extend(self.reactor.leak_report());

        self.reactor.shutdown();
        self.resources.drain();

        if !leak_lines.is_empty() {
            for line in leak_lines {
                let _ = self.io.stderr.write(format!("{line}\n").as_bytes());
            }
        }
        let _ = self.io.stdout.flush();
        let _ = self.io.stderr.flush();
        status
    }

    /// Returns the terminal fault, if the VM has observed one.
    pub fn fatal_fault(&self) -> Option<&FatalVmFault> {
        match &self.lifecycle {
            VmLifecycle::Terminal(fault) => Some(fault),
            VmLifecycle::Live | VmLifecycle::Exited(_) => None,
        }
    }

    /// Returns the requested process exit status, if `System.exit` was called.
    pub fn exit_status(&self) -> Option<VmExitStatus> {
        match &self.lifecycle {
            VmLifecycle::Exited(status) => Some(*status),
            VmLifecycle::Live | VmLifecycle::Terminal(_) => None,
        }
    }

    /// Rejects entry into guest execution once the VM is terminal.
    pub(crate) fn reject_if_terminal(&self) -> VmDriveResult<()> {
        match &self.lifecycle {
            VmLifecycle::Live | VmLifecycle::Exited(_) => Ok(()),
            VmLifecycle::Terminal(fault) => Err(VmDriveError::Fatal(fault.clone())),
        }
    }

    /// Rejects new host-level execution entry once the VM has exited or faulted.
    pub(crate) fn reject_if_not_live(&self) -> VmDriveResult<()> {
        match &self.lifecycle {
            VmLifecycle::Live => Ok(()),
            VmLifecycle::Exited(status) => Err(VmDriveError::Guest(
                RuntimeError::NotAllowed(format!("VM has already exited with status {}", status.code())).into(),
            )),
            VmLifecycle::Terminal(fault) => Err(VmDriveError::Fatal(fault.clone())),
        }
    }

    /// Replaces any error with the terminal fault when the VM is terminal.
    ///
    /// Guarantees a fatal fault is never observed as an ordinary guest error,
    /// even if an intermediate native layer rewrote it.
    pub(crate) fn fatal_authority(&self, error: PhError) -> VmDriveError {
        match &self.lifecycle {
            VmLifecycle::Live | VmLifecycle::Exited(_) => VmDriveError::Guest(error),
            VmLifecycle::Terminal(fault) => VmDriveError::Fatal(fault.clone()),
        }
    }

    /// Host entry point: drives the VM to completion and separates guest
    /// failures from fatal faults.
    pub fn drive(&mut self) -> Result<Value, VmDriveError> {
        self.reject_if_not_live()?;
        self.run()
    }

    /// Process-aware host entry point: drives the VM and distinguishes normal
    /// completion, requested `System.exit(code)`, and drive failures.
    pub fn drive_execution(&mut self) -> VmExecutionResult<Value> {
        self.reject_if_not_live()?;
        let result = self.run();
        if let Some(fault) = self.fatal_fault() {
            return Err(VmDriveError::Fatal(fault.clone()));
        }
        if let Some(status) = self.exit_status() {
            return Ok(VmExecutionOutcome::Exit(status));
        }
        result.map(VmExecutionOutcome::Completed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::RuntimeError;
    use crate::primitive::system::system_exit;
    use crate::resource::ResourceKind;
    use crate::vm::output::{RuntimeIo, RuntimeOutput};
    use std::sync::{Arc, Mutex};

    struct BufferOutput(Arc<Mutex<Vec<u8>>>);
    impl RuntimeOutput for BufferOutput {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(())
        }
    }

    #[test]
    fn system_exit_validates_bounds_without_exiting_vm() {
        let mut vm = VM::new();
        let recv = Value::nil();
        for invalid in [-1_i64, -128, 256, 1000] {
            let err = system_exit(&mut vm, &recv, &[Value::int(invalid)])
                .expect_err("out-of-range status must raise ordinary argument error");
            assert!(
                matches!(err, PhError::Runtime(RuntimeError::Type { .. })),
                "expected RuntimeError::Type for {invalid}, got {err:?}"
            );
            assert_eq!(vm.exit_status(), None, "invalid status {invalid} must not mark VM exited");
            assert!(vm.reject_if_not_live().is_ok(), "VM must remain live after invalid exit({invalid})");
        }
    }

    #[test]
    fn system_exit_zero_and_nonzero_distinguish_from_completion_and_block_reentry() {
        for code in [0_u8, 2, 42, 255] {
            let mut vm = VM::new();
            let recv = Value::nil();
            system_exit(&mut vm, &recv, &[Value::int(i64::from(code))])
                .expect("valid status in 0..=255 must succeed");
            assert_eq!(vm.exit_status(), Some(VmExitStatus::new(code)));
            // Idempotent: a second enter_exit preserves the first status.
            let again = vm.enter_exit(VmExitStatus::new(99));
            assert_eq!(again, VmExitStatus::new(code));
            assert_eq!(vm.exit_status(), Some(VmExitStatus::new(code)));
            // Re-entering drive / drive_execution on an exited VM is rejected.
            let reentry = vm.drive_execution().expect_err("exited VM must reject re-entry");
            assert!(matches!(reentry, VmDriveError::Guest(PhError::Runtime(RuntimeError::NotAllowed(_)))));
        }
    }

    #[test]
    fn system_exit_drains_resources_and_reports_leaks_once() {
        let stdout_buf = Arc::new(Mutex::new(Vec::new()));
        let stderr_buf = Arc::new(Mutex::new(Vec::new()));
        let mut vm = VM::new();
        vm.io = RuntimeIo::new(
            Box::new(BufferOutput(Arc::clone(&stdout_buf))),
            Box::new(BufferOutput(Arc::clone(&stderr_buf))),
        );
        let _handle = vm.resources.open(ResourceKind::Custom("file".to_string()), None).unwrap();
        assert_eq!(vm.resources.leaks_detail().len(), 1);

        let recv = Value::nil();
        system_exit(&mut vm, &recv, &[Value::int(2)]).expect("exit(2) succeeds");
        assert_eq!(vm.exit_status(), Some(VmExitStatus::new(2)));
        assert!(vm.resources.leaks_detail().is_empty(), "resources must be drained on exit");

        let stderr_first = String::from_utf8(stderr_buf.lock().unwrap().clone()).unwrap();
        assert!(stderr_first.contains("Unclosed resource kind"), "expected leak report on stderr, got: {stderr_first}");

        // Second enter_exit must not duplicate leak report.
        vm.enter_exit(VmExitStatus::new(7));
        let stderr_second = String::from_utf8(stderr_buf.lock().unwrap().clone()).unwrap();
        assert_eq!(stderr_first, stderr_second, "shutdown and leak reporting must execute exactly once");
    }
}
