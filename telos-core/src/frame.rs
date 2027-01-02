//! Call frames and their receiver context.
//!
//! A [`CallFrame`] is a single method/closure activation. Because every link it
//! holds is now a `Copy` handle ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md))
//! the whole frame is `Copy`, so the VM keeps frames in a plain `Vec` with no
//! `Rc<RefCell<T>>` and no borrow-panic surface.

use crate::heap::ObjRef;
use crate::interner::Symbol;
use crate::value::Value;
use telos_common::range::SourceRange;

/// A token identifying a particular call-frame activation.
///
/// Realizes the frame-token infrastructure from [ADR-0013](../../docs/adr/accepted/0013-block-closure-upvalues.md).
/// A token pairs a frame index with a monotonically-assigned generation so a
/// block can later tell whether the activation it was created in is still the
/// same live frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameToken {
    /// The VM frame index the token refers to.
    pub frame_index: usize,
    /// The generation associated with that frame activation.
    pub generation: u64,
}

impl FrameToken {
    /// Creates a new frame token from `frame_index` and `generation`.
    pub fn new(frame_index: usize, generation: u64) -> Self {
        Self { frame_index, generation }
    }
}

/// The receiver a frame is executing against.
#[derive(Debug, Clone, Copy)]
pub enum CallContext {
    /// Executing a method on a user-defined instance.
    Instance {
        /// Handle to the receiver instance.
        instance: ObjRef,
    },
    /// Executing a (static) method on a class.
    Class {
        /// Handle to the receiver class.
        class: ObjRef,
    },
    /// Executing top-level module code.
    Module {
        /// Handle to the running module.
        module: ObjRef,
    },
    /// Executing a closure-backed (non-primitive) method on an **immediate**
    /// receiver (`Bool`/`Number`/`Symbol`) — e.g. a user-defined sacred
    /// selector reopened onto the kernel `Bool` class (U5, ADR-0018: needed
    /// to make the sacred-selector inliner's override-epoch deopt guard
    /// exercisable, since only a closure method — never a primitive — needs
    /// a `CallContext` at all). Carries the receiver `Value` itself, since
    /// there is no [`ObjRef`] to point at.
    Immediate {
        /// The immediate receiver value.
        value: Value,
    },
}

/// Representation guard for bytecode methods invoked on a receiver outside
/// their nominal holder hierarchy. Field bytecodes use this only on foreign
/// activations; ordinary sends keep the field fast path unchanged.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ForeignReceiverGuard {
    pub(crate) layout_owner: ObjRef,
    pub(crate) selector: Symbol,
}

/// Caller-owned return type boundary armed for a Checked send frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckedReturnBoundary {
    /// Incoming call-site selector (used for `TypeCheckSite::Result(selector)` diagnostics).
    pub selector: crate::interner::Symbol,
    /// Expected caller result type `R`, instantiated in the caller's type environment.
    pub expected: crate::typing::RuntimeTypeRef,
    /// Caller module owning the type visibility scope for reflected membership checks.
    pub viewer_module: Option<ObjRef>,
}

/// Callee-owned runtime integrity check for a resolved generic call result.
///
/// This is independent of [`CheckedReturnBoundary`]: the latter enforces a
/// caller's checked-send contract, while this boundary verifies that the
/// selected callee body actually returned a value matching its own declared
/// result after generic substitution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalleeReturnIntegrityBoundary {
    /// Resolved call selector used for `TypeCheckSite::Result` diagnostics.
    pub selector: crate::interner::Symbol,
    /// Declared result template, instantiated against the callee frame's final
    /// type environment when the frame returns.
    pub expected_template: crate::typing::RuntimeTypeRef,
    /// Caller module owning the visibility scope for reflected membership.
    pub viewer_module: Option<ObjRef>,
}

/// A single closure activation: its code handle, receiver, and stack window.
#[derive(Debug, Clone, Copy)]
pub struct CallFrame {
    /// Handle to the [`ClosureObject`](crate::heap::ClosureObject) executing.
    pub closure: ObjRef,
    /// The receiver context (`self`) for this activation.
    pub context: CallContext,
    /// Instruction pointer: an index into the closure's bytecode chunk.
    pub ip: usize,
    /// Index into the VM value stack where this frame's window begins (receiver
    /// then arguments).
    pub stack_offset: usize,
    /// Source span of the call site, for stack traces.
    pub caller_source: Option<SourceRange>,
    /// Checked at dispatch against the selected method. Only this activation
    /// can use its caller_source as the primary extraction label.
    pub(crate) extraction_helper: Option<crate::typing::RuntimeCallableRef>,
    /// Monotonically-assigned generation for this activation.
    pub generation: u64,
    /// The home-frame token this activation returns *through* on a non-local
    /// `return`, or `None` for an ordinary method/closure activation.
    ///
    /// Populated **only** when the frame is a block invocation: [`block_call`](crate::primitive::block::block_call)
    /// copies it from the invoked [`BlockObject`](crate::heap::BlockObject)'s
    /// `home_frame_token`, so the [`Bytecode::ReturnNonLocal`](crate::bytecode::Bytecode::ReturnNonLocal)
    /// handler can read "what activation am I unwinding to" straight off the
    /// currently-executing frame (the `BlockObject` that carried the token is not
    /// otherwise reachable from a live `CallFrame`, which only stores the
    /// `ClosureObject` handle). Ordinary method/closure calls leave this `None`;
    /// their `return` compiles to [`Bytecode::Return`](crate::bytecode::Bytecode::Return) and never reads it
    /// ([ADR-0013](../../docs/adr/accepted/0013-block-closure-upvalues.md), blocks.md §5).
    /// Because [`FrameToken`] is `Copy`, `Option<FrameToken>` keeps [`CallFrame`]
    /// `Copy`.
    pub home_frame_token: Option<FrameToken>,
    /// Optional layout check required by a transplanted bytecode Method.
    pub(crate) foreign_receiver_guard: Option<ForeignReceiverGuard>,
    /// Compact identifier for the active generic runtime type substitution environment.
    pub type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
    /// Constructor type bindings opened by unpacking a generic/existential ADT case in this frame.
    pub case_type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
    /// Compact active conformance environment for trait-default calls.
    pub conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    /// If this frame was invoked via an existential requirement that erases `Self` to `any Tr`,
    /// the returned value is packed with this evidence before reaching caller.
    pub erases_self_result_with_evidence: Option<crate::typing::conformance_environment::RuntimeExistentialEvidenceId>,
    /// Caller return boundary armed when this frame was entered through a Checked send site.
    pub checked_return: Option<CheckedReturnBoundary>,
    /// Independent callee result-integrity boundary for a resolved generic call.
    pub callee_return_integrity: Option<CalleeReturnIntegrityBoundary>,
}

impl CallFrame {
    pub(crate) fn extraction_range(&self) -> Option<SourceRange> {
        self.extraction_helper?;
        self.caller_source.filter(|range| !range.is_empty())
    }

    /// Creates a frame for `closure` with receiver `context`, starting at `ip`
    /// over the stack window at `stack_offset`.
    pub fn new(closure: ObjRef, context: CallContext, ip: usize, stack_offset: usize, caller_source: Option<SourceRange>) -> Self {
        Self {
            closure,
            context,
            ip,
            stack_offset,
            caller_source,
            extraction_helper: None,
            generation: 0,
            home_frame_token: None,
            foreign_receiver_guard: None,
            type_environment: crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            case_type_environment: crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment: crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            erases_self_result_with_evidence: None,
            checked_return: None,
            callee_return_integrity: None,
        }
    }

    /// Returns this frame's receiver context.
    pub fn context(&self) -> &CallContext {
        &self.context
    }

    /// Returns the frame token for this activation at `frame_index`.
    pub fn token(&self, frame_index: usize) -> FrameToken {
        FrameToken::new(frame_index, self.generation)
    }
}
