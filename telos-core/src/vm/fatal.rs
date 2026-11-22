//! Fatal VM faults and the terminal VM lifecycle.
//!
//! A fatal fault (for example `unreachable()`) is a distinct control plane from
//! guest errors. Once observed, the VM is terminal: no further guest bytecode
//! runs, no other fiber is scheduled, and no handler or `ensure` cleanup can
//! intercept the fault. The lifecycle state, not the error value, is the
//! authority, so a native layer that mistakenly rewrites a fatal error into an
//! ordinary one still cannot let guest execution continue.

use crate::error::{FatalFaultKind, FatalTraceEntry, FatalVmFault, PhError, VmDriveError, VmDriveResult};
use crate::value::Value;
use crate::vm::VM;
use telos_common::range::SourceRange;

/// Whether the VM may still execute guest code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum VmLifecycle {
    /// Guest code may run.
    Live,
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

    /// Returns the terminal fault, if the VM has observed one.
    pub fn fatal_fault(&self) -> Option<&FatalVmFault> {
        match &self.lifecycle {
            VmLifecycle::Terminal(fault) => Some(fault),
            VmLifecycle::Live => None,
        }
    }

    /// Rejects entry into guest execution once the VM is terminal.
    pub(crate) fn reject_if_terminal(&self) -> VmDriveResult<()> {
        match &self.lifecycle {
            VmLifecycle::Live => Ok(()),
            VmLifecycle::Terminal(fault) => Err(VmDriveError::Fatal(fault.clone())),
        }
    }

    /// Replaces any error with the terminal fault when the VM is terminal.
    ///
    /// Guarantees a fatal fault is never observed as an ordinary guest error,
    /// even if an intermediate native layer rewrote it.
    pub(crate) fn fatal_authority(&self, error: PhError) -> VmDriveError {
        match &self.lifecycle {
            VmLifecycle::Live => VmDriveError::Guest(error),
            VmLifecycle::Terminal(fault) => VmDriveError::Fatal(fault.clone()),
        }
    }

    /// Host entry point: drives the VM to completion and separates guest
    /// failures from fatal faults.
    pub fn drive(&mut self) -> Result<Value, VmDriveError> {
        self.run()
    }
}
