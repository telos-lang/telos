//! VM-owned control continuations, activation records, and transfer routing.
//!
//! Language-level control operations (`on`, `ensure`, `whileTrue`, `Bool`/`Option`
//! fallbacks) represent their semantic continuations in VM/Fiber-owned control
//! activations ([`ControlActivation`]) rather than holding Rust call stack frames
//! across arbitrary guest code execution.

use crate::data::RuntimeDataDescriptorId;
use crate::error::VmDriveResult;
use crate::error::{PhError, PhResult, RuntimeError};
use crate::frame::FrameToken;
use crate::heap::ObjRef;
use crate::interner::Symbol;
use crate::method::{ArgumentView, CallOutcome, InvocationLayout};
use crate::typing::RuntimeTypeRef;
use crate::value::Value;
use crate::vm::{RuntimeRepresentationId, VM};
use std::collections::VecDeque;
use telos_common::range::SourceRange;

/// Unique monotonic identifier for a control activation within a fiber.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ControlId(pub u64);

/// Explicit destination where a control callback or resumed value/error should be delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlDestination {
    /// Deliver into the caller's operand stack window at the specified index.
    StackOperand { target_index: usize },
    /// Deliver to the enclosing or target control activation.
    ControlActivation { id: ControlId },
}

/// Kind of Boolean conditional branch being executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolBranchKind {
    IfTrue,
    IfFalse,
    IfTrueOption,
    IfFalseOption,
    IfTrueIfFalse,
}

/// Semantic control transfer representing value return, exception raise, or non-local return.
#[derive(Debug, Clone)]
pub enum Transfer {
    /// Normal return of a value.
    Returned(Value),
    /// Exception raised during execution.
    Raise(PhError),
    /// Non-local return unwinding to an enclosing method frame token.
    NonLocalReturn { target: FrameToken, value: Value },
    /// Private refusal targeted at one active bilateral candidate probe.
    OperatorDecline { target: ControlId },
}

impl Transfer {
    /// Traces GC heap references inside this transfer.
    pub fn trace_roots(&self, push: &mut impl FnMut(ObjRef)) {
        match self {
            Transfer::Returned(val) | Transfer::NonLocalReturn { value: val, .. } => {
                if let Some(obj) = val.gc_obj_ref() {
                    push(obj);
                }
            }
            Transfer::Raise(err) => err.trace_raise(push),
            Transfer::OperatorDecline { .. } => {}
        }
    }
}

/// Target storage for one `StorageRepresentation.initialize(_)` field initialization.
#[derive(Debug, Clone, Copy)]
pub enum RepresentationInitTarget {
    InstanceField { owner: ObjRef, slot: u16 },
    StaticField { class: crate::heap::ClassId, slot: u16 },
}

/// Execution phase of a VM-owned control activation.
#[derive(Debug, Clone)]
pub enum ControlPhase {
    /// Protected body of `Block.on(class, handler)`.
    OnBody {
        class: Value,
        target: Option<RuntimeTypeRef>,
        handler: Value,
        with_occurrence: bool,
    },
    /// Non-dispatching membership check after the protected frames unwind.
    OnMatch {
        class: Value,
        handler: Value,
        with_occurrence: bool,
        error: Value,
        original_err: PhError,
    },
    /// Handler invocation phase for `Block.on`.
    OnHandler { original_error: PhError },
    /// Protected body of `Block.ensure(cleanup)`.
    EnsureBody { cleanup: Value },
    /// Cleanup block execution phase for `Block.ensure`. Holds the saved prior transfer.
    EnsureCleanup { saved_transfer: Box<Transfer> },
    /// Condition block evaluation of `Block.whileTrue(body)`.
    WhileCondition { condition: Value, body: Value },
    /// Loop body evaluation of `Block.whileTrue(body)`.
    WhileBody { condition: Value, body: Value },
    /// Boolean conditional callback execution.
    BoolBranch { kind: BoolBranchKind, branch: Value },
    /// Option pattern matching callback execution.
    OptionBranch { branch: Value },
    /// Ordering comparison reversal callback.
    OrderingReverse { reverse_selector: Symbol },
    /// Candidate boundary; `decline_ip` is in the owning caller frame.
    BilateralProbe { decline_ip: usize },
    /// Generated-proxy handler activation; owns the post-handler checks.
    InterceptionHandler {
        /// Captured call the handler was delivered.
        call: std::sync::Arc<crate::heap::InterceptionCall>,
        /// Result authority the handler's value is checked against.
        expected: crate::typing::RuntimeTypeRef,
    },
    /// Fresh target send of `proceed`/`forward`; owns the continuation token
    /// and the post-target checks and releases the token on every exit.
    InterceptionProceed {
        /// Captured call being resumed.
        call: std::sync::Arc<crate::heap::InterceptionCall>,
        /// Continuation token pushed for this activation.
        token: crate::heap::ContinuationToken,
        /// Trace correlation id of the proceed selection, when tracing.
        proceed_id: Option<String>,
    },
    /// Lazy initializer evaluation for `LayoutSlot.getOrInit(receiver, initializer)`.
    AttributeLayoutSlotInit { slot: Value, receiver: Value },
    /// Validates both result contracts before returning to the forwarding mediator.
    AttributeForwardResult {
        target_result: crate::frame::CheckedReturnBoundary,
        invocation_result: crate::frame::CheckedReturnBoundary,
    },
    /// Lazy initialization of a dynamic attribute hidden slot (`layoutGetOrInit`).
    AttributeHiddenSlotInit {
        /// Hidden nominal receiver whose slot will be populated on return.
        receiver: Value,
        /// Owning attribute application identity.
        application: telos_semantic::attribute_analysis::AttributeApplicationId,
        /// Interned local key symbol.
        key: Symbol,
        /// Declared slot value type `T`, when available.
        expected_type: Option<crate::typing::RuntimeTypeRef>,
    },
    /// First initialization of a represented class instance/static field via
    /// `StorageRepresentation.initialize(logical) -> Physical`.
    RepresentationInitialize {
        target: RepresentationInitTarget,
        receiver: Value,
        value_to_assign: Value,
        exact_physical: RuntimeTypeRef,
    },
    /// Checked `StorageRepresentation.read(cell) -> T` callback boundary.
    RepresentationRead { cell: ObjRef },
    /// Checked `StorageRepresentation.write(cell, value) -> Unit` callback boundary.
    RepresentationWrite { cell: ObjRef, assigned_value: Value },
    /// Multi-component physical `DataObject` initialization through
    /// `StorageRepresentation.initialize` hooks before allocating the data value.
    RepresentedDataBuild {
        descriptor: RuntimeDataDescriptorId,
        behavior_class: crate::heap::ClassId,
        slot_values: Vec<Value>,
        pending: VecDeque<(usize, RuntimeRepresentationId, RuntimeTypeRef, Value)>,
        active_slot: usize,
        active_exact_physical: RuntimeTypeRef,
        source_range: SourceRange,
    },
}

impl ControlPhase {
    /// Traces GC heap references inside this control phase.
    pub fn trace_roots(&self, push: &mut impl FnMut(ObjRef)) {
        match self {
            ControlPhase::OnBody { class, handler, .. } => {
                if let Some(obj) = class.gc_obj_ref() {
                    push(obj);
                }
                if let Some(obj) = handler.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::OnMatch {
                class,
                handler,
                error,
                original_err,
                ..
            } => {
                if let Some(obj) = class.gc_obj_ref() {
                    push(obj);
                }
                if let Some(obj) = handler.gc_obj_ref() {
                    push(obj);
                }
                if let Some(obj) = error.gc_obj_ref() {
                    push(obj);
                }
                original_err.trace_raise(push);
            }
            ControlPhase::OnHandler { original_error } => original_error.trace_raise(push),
            ControlPhase::EnsureBody { cleanup } => {
                if let Some(obj) = cleanup.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::EnsureCleanup { saved_transfer } => {
                saved_transfer.trace_roots(push);
            }
            ControlPhase::WhileCondition { condition, body } | ControlPhase::WhileBody { condition, body } => {
                if let Some(obj) = condition.gc_obj_ref() {
                    push(obj);
                }
                if let Some(obj) = body.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::BoolBranch { branch, .. } | ControlPhase::OptionBranch { branch } => {
                if let Some(obj) = branch.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::OrderingReverse { .. } | ControlPhase::BilateralProbe { .. } => {}
            ControlPhase::InterceptionHandler { call, .. } | ControlPhase::InterceptionProceed { call, .. } => {
                if let Some(obj) = call.target.gc_obj_ref() {
                    push(obj);
                }
                for argument in call.arguments.iter() {
                    if let Some(obj) = argument.gc_obj_ref() {
                        push(obj);
                    }
                }
            }
            ControlPhase::AttributeLayoutSlotInit { slot, receiver } => {
                if let Some(obj) = slot.gc_obj_ref() {
                    push(obj);
                }
                if let Some(obj) = receiver.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::AttributeHiddenSlotInit { receiver, .. } => {
                if let Some(obj) = receiver.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::AttributeForwardResult {
                target_result,
                invocation_result,
            } => {
                for module in [target_result.viewer_module, invocation_result.viewer_module].into_iter().flatten() {
                    push(module);
                }
            }
            ControlPhase::RepresentationInitialize {
                target,
                receiver,
                value_to_assign,
                ..
            } => {
                match target {
                    RepresentationInitTarget::InstanceField { owner, .. } => push(*owner),
                    RepresentationInitTarget::StaticField { class, .. } => push(*class),
                }
                if let Some(obj) = receiver.gc_obj_ref() {
                    push(obj);
                }
                if let Some(obj) = value_to_assign.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::RepresentationRead { cell } => {
                push(*cell);
            }
            ControlPhase::RepresentationWrite { cell, assigned_value } => {
                push(*cell);
                if let Some(obj) = assigned_value.gc_obj_ref() {
                    push(obj);
                }
            }
            ControlPhase::RepresentedDataBuild {
                behavior_class,
                slot_values,
                pending,
                ..
            } => {
                push(*behavior_class);
                for value in slot_values {
                    if let Some(obj) = value.gc_obj_ref() {
                        push(obj);
                    }
                }
                for (_, _, _, value) in pending {
                    if let Some(obj) = value.gc_obj_ref() {
                        push(obj);
                    }
                }
            }
        }
    }
}

/// A bilateral probe armed for the next source frame push.
///
/// Holds no heap handle, so it needs no GC tracing. It is consumed by the
/// first frame pushed at exactly `frames_before` depth and cleared by
/// `DisarmBilateralCandidate` and by any raise.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PendingCandidateProbe {
    /// Absolute resume point in the attempting frame on decline.
    pub(crate) decline_ip: usize,
    /// Stack height restored on decline (the candidate receiver slot).
    pub(crate) stack_base: usize,
    /// Frame depth of the attempting frame.
    pub(crate) frames_before: usize,
    /// Source span of the candidate invocation.
    pub(crate) source_range: SourceRange,
}

/// A VM-owned control activation record.
#[derive(Debug, Clone)]
pub struct ControlActivation {
    pub id: ControlId,
    pub owner: Option<FrameToken>,
    pub stack_base: usize,
    pub callback_floor: usize,
    pub caller_authority: (Option<ObjRef>, crate::method::RuntimeAccessOrigin),
    pub source_range: SourceRange,
    pub destination: ControlDestination,
    pub phase: ControlPhase,
    pub checked_return: Option<crate::frame::CheckedReturnBoundary>,
}

impl ControlActivation {
    /// Traces GC heap references inside this control activation.
    pub fn trace_roots(&self, push: &mut impl FnMut(ObjRef)) {
        if let (Some(auth), _) = self.caller_authority {
            push(auth);
        }
        if let Some(module) = self.caller_authority.1.module {
            push(module);
        }
        if let Some(package) = self.caller_authority.1.package {
            push(package);
        }
        if let Some(boundary) = self.checked_return {
            if let Some(module) = boundary.viewer_module {
                push(module);
            }
        }
        self.phase.trace_roots(push);
    }
}

/// A routed transfer paired with an optional target destination.
#[derive(Debug, Clone)]
pub struct RoutedTransfer {
    pub transfer: Transfer,
    pub destination: Option<ControlDestination>,
}

impl RoutedTransfer {
    pub fn trace_roots(&self, push: &mut impl FnMut(ObjRef)) {
        self.transfer.trace_roots(push);
    }
}

/// A per-fiber stack of control activations and pending routed transfers.
#[derive(Debug, Clone, Default)]
pub struct ControlStack {
    pub records: Vec<ControlActivation>,
    pub pending: Option<RoutedTransfer>,
    pub next_id: u64,
}

impl ControlStack {
    /// Creates an empty control stack.
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
            pending: None,
            next_id: 1,
        }
    }

    /// Pushes a new control activation and returns its unique [`ControlId`].
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &mut self,
        owner: Option<FrameToken>,
        stack_base: usize,
        callback_floor: usize,
        caller_authority: (Option<ObjRef>, crate::method::RuntimeAccessOrigin),
        source_range: SourceRange,
        destination: ControlDestination,
        phase: ControlPhase,
    ) -> ControlId {
        let id = ControlId(self.next_id);
        self.next_id += 1;
        self.records.push(ControlActivation {
            id,
            owner,
            stack_base,
            callback_floor,
            caller_authority,
            source_range,
            destination,
            phase,
            checked_return: None,
        });
        id
    }

    /// Pops the topmost control activation record.
    pub fn pop(&mut self) -> Option<ControlActivation> {
        self.records.pop()
    }

    /// Returns a reference to the topmost control activation.
    pub fn top(&self) -> Option<&ControlActivation> {
        self.records.last()
    }

    /// Returns a mutable reference to the topmost control activation.
    pub fn top_mut(&mut self) -> Option<&mut ControlActivation> {
        self.records.last_mut()
    }

    /// Finds a control activation by its [`ControlId`].
    pub fn find_control(&self, id: ControlId) -> Option<&ControlActivation> {
        self.records.iter().find(|r| r.id == id)
    }

    /// Finds the live bilateral probe owned by exactly `candidate`, searching
    /// from the innermost control outwards.
    ///
    /// Ownership is by candidate invocation identity, never by position: the
    /// topmost probe is not authority, so a refusal from an outer lexical member
    /// cannot be captured by an unrelated inner probe, nor the reverse.
    pub fn find_probe_owned_by(&self, candidate: FrameToken) -> Option<ControlId> {
        self.records
            .iter()
            .rev()
            .find(|record| record.owner == Some(candidate) && matches!(record.phase, ControlPhase::BilateralProbe { .. }))
            .map(|record| record.id)
    }

    /// Finds a mutable control activation by its [`ControlId`].
    pub fn find_control_mut(&mut self, id: ControlId) -> Option<&mut ControlActivation> {
        self.records.iter_mut().find(|r| r.id == id)
    }

    /// Returns true if there are no active control records.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Number of active control records.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Clears all control records and pending transfers.
    pub fn clear(&mut self) {
        self.records.clear();
        self.pending = None;
    }

    /// Traces all heap roots in this control stack.
    pub fn trace_roots(&self, push: &mut impl FnMut(ObjRef)) {
        for record in &self.records {
            record.trace_roots(push);
        }
        if let Some(pending) = &self.pending {
            pending.trace_roots(push);
        }
    }
}

/// Outcome of stepping a control activation through the reducer.
#[derive(Debug)]
pub enum ControlStepOutcome {
    /// A new guest frame/control was entered or fiber switched; continue dispatch loop.
    Continued,
    /// The control completed with a return value delivered to its destination.
    Completed(Value),
    /// The control completed with a transfer that must be propagated outwards.
    Propagate(Transfer),
}

/// Where a bottom-intrinsic refusal (`unsupported()`) is delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeclineRoute {
    /// A live probe on the executing fiber is owned by the lexical member's
    /// exact invocation and consumes the refusal as a private decline.
    Probe(ControlId),
    /// No valid probe exists: the refusal is an ordinary `Unsupported::Member`
    /// raised from the retained lexical receiver and selector. Covers escaped
    /// closures, foreign-fiber execution, recycled frame slots, and ordinary
    /// helpers running under a probe they do not own.
    Ordinary,
}

impl VM {
    /// Whether `token` names an activation that is live on the executing fiber.
    ///
    /// Generations are minted VM-wide and never reused, so a recycled frame
    /// slot or a frame of another fiber fails the generation comparison.
    pub(crate) fn frame_token_is_live(&self, token: FrameToken) -> bool {
        self.frames.get(token.frame_index).is_some_and(|frame| frame.generation == token.generation)
    }

    /// Establishes the bilateral probe that owns one candidate invocation.
    ///
    /// `candidate` is the candidate member's frame token. `decline_ip` is the
    /// resume point in the frame that attempted the candidate, and
    /// `stack_base`/`callback_floor` are the stack and frame depths restored
    /// when the probe consumes a decline.
    pub(crate) fn push_bilateral_probe(
        &mut self,
        candidate: FrameToken,
        decline_ip: usize,
        stack_base: usize,
        callback_floor: usize,
        destination: ControlDestination,
        source_range: SourceRange,
    ) -> ControlId {
        let authority = (self.current_access_class(), self.current_access_origin());
        self.control_stack.push(
            Some(candidate),
            stack_base,
            callback_floor,
            authority,
            source_range,
            destination,
            ControlPhase::BilateralProbe { decline_ip },
        )
    }

    /// Lexical member context for a bottom intrinsic executing in `closure`.
    ///
    /// A block carries the context it inherited from its member. A member body
    /// mints it from its own live frame, so `home` is the exact invocation that
    /// may own a bilateral probe.
    pub(crate) fn intrinsic_member_context(&self, closure: ObjRef, stack_offset: usize) -> crate::heap::IntrinsicContext {
        let object = self.heap.closure(closure);
        object.intrinsic_context.unwrap_or(crate::heap::IntrinsicContext {
            receiver: self.stack.get(stack_offset).copied().unwrap_or_else(Value::nil),
            selector: object.callable.name_sym,
            home: self.current_frame_token(),
        })
    }

    /// Executes `unsupported()`: declines the owning bilateral probe when this
    /// invocation owns one, otherwise raises `Unsupported::Member` for the
    /// lexical member. Returns the transfer outcome when a probe consumed it.
    pub(crate) fn execute_unsupported_intrinsic(&mut self, closure: ObjRef, stack_offset: usize) -> VmDriveResult<ControlStepOutcome> {
        let context = self.intrinsic_member_context(closure, stack_offset);
        match self.route_operator_decline(&context) {
            DeclineRoute::Probe(target) => self.step_control_transfer(Transfer::OperatorDecline { target }),
            DeclineRoute::Ordinary => Err(self.unsupported_member_error(context.receiver, context.selector)?.into()),
        }
    }

    /// Decides where an `unsupported()` executed under `context` is delivered.
    ///
    /// Only the probe owned by the context's exact home invocation can consume
    /// a private decline, and only while that invocation is live on this fiber.
    /// Every other case is an ordinary refusal; no private control value ever
    /// leaves the control stack.
    pub(crate) fn route_operator_decline(&self, context: &crate::heap::IntrinsicContext) -> DeclineRoute {
        let Some(home) = context.home else {
            return DeclineRoute::Ordinary;
        };
        if !self.frame_token_is_live(home) {
            return DeclineRoute::Ordinary;
        }
        match self.control_stack.find_probe_owned_by(home) {
            Some(id) => DeclineRoute::Probe(id),
            None => DeclineRoute::Ordinary,
        }
    }

    /// Helper to activate a callable receiver with positional arguments on top of the stack.
    pub(crate) fn enter_callable_activation(&mut self, callable: Value, args: &[Value], source_range: SourceRange) -> VmDriveResult<CallOutcome> {
        let receiver_idx = self.stack.len();
        self.stack.push(callable);
        self.stack.extend_from_slice(args);
        let layout = InvocationLayout::ordinary(args.len(), []);
        let view = ArgumentView::from_layout(receiver_idx, layout, self.current_access_class(), self.current_access_origin());
        self.activate_function(callable, view, source_range)
    }

    /// Drives the control reducer when a callback returns, raises, or non-locally returns.
    pub(crate) fn step_control_transfer(&mut self, transfer: Transfer) -> VmDriveResult<ControlStepOutcome> {
        self.step_control_transfer_above(transfer, None)
    }

    /// [`Self::step_control_transfer`] restricted to the control records a
    /// nested drive owns.
    ///
    /// With `Some(base_frames)`, only records whose protected owner frame lies
    /// at or above frame index `base_frames` (`callback_floor > base_frames`)
    /// are consumed. Older records belong to frames below the native re-entry
    /// and are left for the drive that runs those frames, so the transfer is
    /// propagated to it once the owned records are exhausted.
    pub(crate) fn step_control_transfer_above(&mut self, mut transfer: Transfer, base_frames: Option<usize>) -> VmDriveResult<ControlStepOutcome> {
        // Any raise abandons an armed-but-unconsumed candidate probe, so a
        // later unrelated frame push can never inherit it.
        if matches!(transfer, Transfer::Raise(_)) {
            self.pending_candidate_probe = None;
            crate::vm_counter!(self, frame.exception_unwinds);
        }
        // A fatal fault is never delivered to the reducer: no `on` handler,
        // `ensure` cleanup, or probe may observe it. Pending controls are dropped
        // unrun.
        if let Transfer::Raise(error) = &transfer
            && self.fatal_fault().is_some()
        {
            let fatal = self.fatal_authority(error.clone());
            self.clear_control_stack_revoking_cells();
            self.interception_state.clear_active_continuations();
            return Err(fatal);
        }
        // A valid `System.exit(code)` is non-catchable and immediate: neither
        // `Block.on` nor `Block.ensure` runs during exit unwind.
        if self.exit_status().is_some() {
            self.clear_control_stack_revoking_cells();
            self.interception_state.clear_active_continuations();
            return Ok(ControlStepOutcome::Completed(self.unit_value()));
        }
        while let Some(top) = self.control_stack.records.last() {
            if base_frames.is_some_and(|base| top.callback_floor <= base) {
                break;
            }
            if let Transfer::NonLocalReturn { target, .. } = &transfer {
                // A non-local return stays within any enclosing control region
                // whose protected frame sits below `target.frame_index`.
                if target.frame_index > top.callback_floor {
                    break;
                }
            }
            let mut control = self.control_stack.pop().expect("checked control_stack top");
            let stack_base = control.stack_base;
            let callback_floor = control.callback_floor;
            let source_range = control.source_range;
            let destination = control.destination;
            let checked_return = control.checked_return;

            match &mut control.phase {
                ControlPhase::OnBody {
                    class,
                    target,
                    handler,
                    with_occurrence,
                } => {
                    match transfer {
                        Transfer::Returned(val) => {
                            return self.complete_control_activation(destination, checked_return, val, base_frames);
                        }
                        Transfer::Raise(err) => {
                            let error_val = self.try_capture_error_value(&err)?;
                            let err = self.capture_guest_raise(err, error_val, callback_floor);
                            self.unwind_to(stack_base, callback_floor);

                            let viewer = control.caller_authority.1.module;
                            let (carrier, verified) = (*class, *target);
                            control.phase = ControlPhase::OnMatch {
                                class: carrier,
                                handler: *handler,
                                with_occurrence: *with_occurrence,
                                error: error_val,
                                original_err: err,
                            };
                            self.control_stack.records.push(control);
                            let matched = crate::typing::membership::handler_matches(self, carrier, verified, error_val, viewer)?;
                            transfer = Transfer::Returned(Value::bool(matched));
                            continue;
                        }
                        Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                            // Non-local return unwinds through `on` without catching.
                            // Continue outward transfer propagation.
                            continue;
                        }
                    }
                }
                ControlPhase::OnMatch {
                    class: _,
                    handler,
                    with_occurrence,
                    error,
                    original_err,
                } => {
                    match transfer {
                        Transfer::Returned(matched) => {
                            if matched.as_bool() == Some(true) {
                                // Matched! Transition to OnHandler and invoke handler with caught error.
                                let err_val = *error;
                                let h_val = *handler;
                                let captured = if *with_occurrence {
                                    Some(
                                        original_err
                                            .occurrence()
                                            .cloned()
                                            .ok_or_else(|| RuntimeError::Internal("handler lost its occurrence".into()))?,
                                    )
                                } else {
                                    None
                                };
                                control.phase = ControlPhase::OnHandler {
                                    original_error: original_err.clone(),
                                };
                                self.control_stack.records.push(control);

                                if let Some(captured) = captured {
                                    let raised = crate::primitive::error::handler_occurrence(self, captured)?;
                                    self.enter_callable_activation(h_val, &[err_val, raised], source_range)?;
                                } else {
                                    self.enter_callable_activation(h_val, &[err_val], source_range)?;
                                }
                                return Ok(ControlStepOutcome::Continued);
                            } else {
                                // Match failed: re-raise original error to outer controls.
                                transfer = Transfer::Raise(original_err.clone());
                                continue;
                            }
                        }
                        Transfer::Raise(e) => {
                            // Error during `is` dispatch overrides.
                            transfer = Transfer::Raise(e);
                            continue;
                        }
                        Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                            continue;
                        }
                    }
                }
                ControlPhase::OnHandler { .. } => {
                    // Handler outcome passes straight through (matching/handler errors are not caught by same region).
                    match transfer {
                        Transfer::Returned(val) => {
                            return self.complete_control_activation(destination, checked_return, val, base_frames);
                        }
                        Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                            continue;
                        }
                    }
                }
                ControlPhase::EnsureBody { cleanup } => {
                    let cleanup_val = *cleanup;
                    // Cleanup may be the first destructive unwind. Capture
                    // the original producer while its frames are still live.
                    let saved = match transfer {
                        Transfer::Raise(error) => {
                            let payload = self.try_capture_error_value(&error)?;
                            Transfer::Raise(self.capture_guest_raise(error, payload, callback_floor))
                        }
                        other => other,
                    };
                    self.unwind_to(stack_base, callback_floor);
                    control.phase = ControlPhase::EnsureCleanup {
                        saved_transfer: Box::new(saved),
                    };
                    self.control_stack.records.push(control);

                    self.enter_callable_activation(cleanup_val, &[], source_range)?;
                    return Ok(ControlStepOutcome::Continued);
                }
                ControlPhase::EnsureCleanup { saved_transfer } => {
                    match transfer {
                        Transfer::Returned(_) => {
                            // Cleanup completed normally: restore and resume saved prior transfer!
                            let saved = *saved_transfer.clone();
                            match saved {
                                Transfer::Returned(v) => {
                                    return self.complete_control_activation(destination, checked_return, v, base_frames);
                                }
                                Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                                    transfer = saved;
                                    continue;
                                }
                            }
                        }
                        Transfer::Raise(cleanup_err) => {
                            // A replacement failure owns the displaced occurrence,
                            // never a mutation of the reusable Error payload.
                            let payload = self.try_capture_error_value(&cleanup_err)?;
                            let mut replacement = self.capture_guest_raise(cleanup_err, payload, callback_floor);
                            if let Transfer::Raise(previous) = saved_transfer.as_ref()
                                && let Some(displaced) = previous.occurrence()
                                && let PhError::Runtime(RuntimeError::Raise { traceback: Some(current), .. }) = &mut replacement
                            {
                                crate::error::DiagnosticOccurrence::displace(current, displaced, &mut self.heap);
                            }
                            transfer = Transfer::Raise(replacement);
                            continue;
                        }
                        Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                            // Cleanup non-locally returned: supersedes prior transfer.
                            continue;
                        }
                    }
                }
                ControlPhase::WhileCondition { condition, body } => match transfer {
                    Transfer::Returned(cond_val) => {
                        let Some(cond_bool) = cond_val.as_bool() else {
                            transfer = Transfer::Raise(
                                RuntimeError::Type {
                                    expected: "Bool",
                                    found: cond_val.type_name(),
                                }
                                .into(),
                            );
                            continue;
                        };
                        if !cond_bool {
                            let none_val = self.none_value();
                            return self.complete_control_activation(destination, checked_return, none_val, base_frames);
                        }
                        let cond_block = *condition;
                        let body_block = *body;
                        control.phase = ControlPhase::WhileBody {
                            condition: cond_block,
                            body: body_block,
                        };
                        self.control_stack.records.push(control);

                        self.enter_callable_activation(body_block, &[], source_range)?;
                        return Ok(ControlStepOutcome::Continued);
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
                ControlPhase::WhileBody { condition, body } => match transfer {
                    Transfer::Returned(_) => {
                        let cond_block = *condition;
                        let body_block = *body;
                        control.phase = ControlPhase::WhileCondition {
                            condition: cond_block,
                            body: body_block,
                        };
                        self.control_stack.records.push(control);

                        self.enter_callable_activation(cond_block, &[], source_range)?;
                        return Ok(ControlStepOutcome::Continued);
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
                ControlPhase::BoolBranch { kind, branch: _ } => match transfer {
                    Transfer::Returned(branch_val) => {
                        let delivered = match kind {
                            BoolBranchKind::IfTrue | BoolBranchKind::IfFalse | BoolBranchKind::IfTrueIfFalse => branch_val,
                            BoolBranchKind::IfTrueOption | BoolBranchKind::IfFalseOption => branch_val.wrap_some()?,
                        };
                        return self.complete_control_activation(destination, checked_return, delivered, base_frames);
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
                ControlPhase::OptionBranch { .. } => match transfer {
                    Transfer::Returned(val) => {
                        return self.complete_control_activation(destination, checked_return, val, base_frames);
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
                ControlPhase::OrderingReverse { .. } => match transfer {
                    Transfer::Returned(val) => {
                        return self.complete_control_activation(destination, checked_return, val, base_frames);
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
                ControlPhase::AttributeLayoutSlotInit { slot, receiver } => match transfer {
                    Transfer::Returned(val) => {
                        let (slot, receiver) = (*slot, *receiver);
                        match self.finish_attribute_layout_slot_init(slot, receiver, val) {
                            Ok(()) => {
                                return self.complete_control_activation(destination, checked_return, val, base_frames);
                            }
                            Err(error) => {
                                transfer = Transfer::Raise(error);
                                continue;
                            }
                        }
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        self.release_hidden_slot_init_for_layout_slot(*slot, *receiver);
                        continue;
                    }
                },
                ControlPhase::AttributeForwardResult {
                    target_result,
                    invocation_result,
                } => match transfer {
                    Transfer::Returned(value) => match self.check_attribute_forward_result(*target_result, *invocation_result, value) {
                        Ok(value) => {
                            return self.complete_control_activation(destination, checked_return, value, base_frames);
                        }
                        Err(error) => transfer = Transfer::Raise(error),
                    },
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => continue,
                },
                ControlPhase::InterceptionHandler { call, expected } => match transfer {
                    Transfer::Returned(val) => {
                        let (call, expected) = (std::sync::Arc::clone(call), *expected);
                        match self.finish_interception_handler(&call, expected, val) {
                            Ok(()) => {
                                return self.complete_control_activation(destination, checked_return, val, base_frames);
                            }
                            Err(error) => {
                                transfer = Transfer::Raise(error);
                                continue;
                            }
                        }
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
                ControlPhase::InterceptionProceed { call, token, proceed_id } => {
                    // The activation ends on every exit, so its token leaves
                    // the active stack whatever the transfer is.
                    let (call, token, proceed_id) = (std::sync::Arc::clone(call), *token, proceed_id.clone());
                    self.interception_state.release_continuation(token);
                    match transfer {
                        Transfer::Returned(val) => match self.finish_interception_proceed(&call, token, proceed_id, val) {
                            Ok(()) => {
                                return self.complete_control_activation(destination, checked_return, val, base_frames);
                            }
                            Err(error) => {
                                transfer = Transfer::Raise(error);
                                continue;
                            }
                        },
                        Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                            continue;
                        }
                    }
                }
                ControlPhase::BilateralProbe { decline_ip } => match transfer {
                    Transfer::Returned(value) => {
                        return self.complete_control_activation(destination, checked_return, value, base_frames);
                    }
                    Transfer::OperatorDecline { target } if target == control.id => {
                        self.unwind_to(stack_base, callback_floor);
                        let frame = self
                            .frames
                            .last_mut()
                            .ok_or_else(|| RuntimeError::Internal("bilateral probe has no owner frame".into()))?;
                        frame.ip = *decline_ip;
                        crate::vm_counter!(self, bilateral.outcome_fallback);
                        return Ok(ControlStepOutcome::Continued);
                    }
                    _ => continue,
                },
                ControlPhase::AttributeHiddenSlotInit {
                    receiver,
                    application,
                    key,
                    expected_type,
                } => match transfer {
                    Transfer::Returned(val) => {
                        let (receiver, application, key, expected_type) = (*receiver, application.clone(), *key, *expected_type);
                        match self.finish_attribute_hidden_slot_init(receiver, &application, key, expected_type, val) {
                            Ok(()) => {
                                return self.complete_control_activation(destination, checked_return, val, base_frames);
                            }
                            Err(error) => {
                                transfer = Transfer::Raise(error);
                                continue;
                            }
                        }
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        let key_str = self.resolve_symbol(*key).to_owned();
                        self.release_hidden_slot_init_for_application(*receiver, application, &key_str);
                        continue;
                    }
                },
                ControlPhase::RepresentationInitialize {
                    target,
                    receiver: _,
                    value_to_assign,
                    exact_physical,
                } => match transfer {
                    Transfer::Returned(physical_value) => {
                        let (target, value_to_assign, exact_physical) = (*target, *value_to_assign, *exact_physical);
                        match self.finish_representation_initialize(target, exact_physical, physical_value) {
                            Ok(()) => {
                                return self.complete_control_activation(destination, checked_return, value_to_assign, base_frames);
                            }
                            Err(error) => {
                                transfer = Transfer::Raise(error);
                                continue;
                            }
                        }
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
                ControlPhase::RepresentationRead { cell } => {
                    self.revoke_storage_cell(*cell);
                    match transfer {
                        Transfer::Returned(val) => {
                            return self.complete_control_activation(destination, checked_return, val, base_frames);
                        }
                        Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                            continue;
                        }
                    }
                }
                ControlPhase::RepresentationWrite { cell, assigned_value } => {
                    self.revoke_storage_cell(*cell);
                    match transfer {
                        Transfer::Returned(_) => {
                            let assigned = *assigned_value;
                            return self.complete_control_activation(destination, checked_return, assigned, base_frames);
                        }
                        Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                            continue;
                        }
                    }
                }
                ControlPhase::RepresentedDataBuild {
                    descriptor,
                    behavior_class,
                    slot_values,
                    pending,
                    active_slot,
                    active_exact_physical,
                    source_range: build_source_range,
                } => match transfer {
                    Transfer::Returned(physical_val) => {
                        let slot = *active_slot;
                        let exact_physical = *active_exact_physical;
                        let build_descriptor = *descriptor;
                        let build_range = *build_source_range;
                        if !self.value_has_exact_type(physical_val, exact_physical) {
                            transfer = Transfer::Raise(
                                RuntimeError::Type {
                                    expected: "StorageRepresentation::Physical",
                                    found: physical_val.type_name(),
                                }
                                .into(),
                            );
                            continue;
                        }
                        slot_values[slot] = physical_val;
                        if let Some((next_slot, next_rep, next_exact, next_logical)) = pending.pop_front() {
                            *active_slot = next_slot;
                            *active_exact_physical = next_exact;
                            match self.activate_represented_data_component_init(build_descriptor, next_rep, next_logical, stack_base, build_range) {
                                Ok(()) => {
                                    self.control_stack.records.push(control);
                                    return Ok(ControlStepOutcome::Continued);
                                }
                                Err(crate::error::VmDriveError::Guest(err)) => {
                                    transfer = Transfer::Raise(err);
                                    continue;
                                }
                                Err(error) => return Err(error),
                            }
                        } else {
                            let slot_values = std::mem::take(slot_values);
                            let _ = behavior_class;
                            match self.construct_data_value_from_physical_slots(build_descriptor, slot_values) {
                                Ok(data_value) => {
                                    return self.complete_control_activation(destination, checked_return, data_value, base_frames);
                                }
                                Err(error) => {
                                    transfer = Transfer::Raise(error.into());
                                    continue;
                                }
                            }
                        }
                    }
                    Transfer::Raise(_) | Transfer::NonLocalReturn { .. } | Transfer::OperatorDecline { .. } => {
                        continue;
                    }
                },
            }
        }

        // No more controls on the control stack. Propagate to fiber floor / caller.
        Ok(ControlStepOutcome::Propagate(transfer))
    }

    fn complete_control_activation(
        &mut self,
        destination: ControlDestination,
        checked_return: Option<crate::frame::CheckedReturnBoundary>,
        value: Value,
        base_frames: Option<usize>,
    ) -> VmDriveResult<ControlStepOutcome> {
        let value = match checked_return {
            Some(boundary) => self.check_checked_return_boundary(boundary, value)?,
            None => value,
        };
        // A same-floor outer control directly beneath (a stacked interception
        // layer) consumes the value through its own phase, keeping the
        // activation order LIFO without host recursion per layer.
        if let ControlDestination::ControlActivation { id } = destination
            && self.control_stack.top().is_some_and(|top| top.id == id)
        {
            return self.step_control_transfer_above(Transfer::Returned(value), base_frames);
        }
        self.deliver_control_value(destination, value)?;
        Ok(ControlStepOutcome::Completed(value))
    }

    /// Delivers a completed control value into its designated target.
    fn deliver_control_value(&mut self, destination: ControlDestination, value: Value) -> PhResult<()> {
        match destination {
            ControlDestination::StackOperand { target_index } => {
                self.stack.truncate(target_index);
                self.stack.push(value);
                Ok(())
            }
            ControlDestination::ControlActivation { id } => {
                if let Some(control) = self.control_stack.find_control(id) {
                    let dest = control.destination;
                    self.deliver_control_value(dest, value)
                } else {
                    Ok(())
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::Object;
    use crate::method::RuntimeAccessOrigin;
    use crate::value::Value;

    #[test]
    fn decline_passes_ordinary_error_handler_without_matching() {
        let mut vm = VM::new_kernel();
        vm.control_stack.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::OnBody {
                target: None,
                with_occurrence: false,
                class: Value::nil(),
                handler: Value::nil(),
            },
        );
        let target = ControlId(123);
        assert!(matches!(
            vm.step_control_transfer(Transfer::OperatorDecline { target }).unwrap(),
            ControlStepOutcome::Propagate(Transfer::OperatorDecline { target: actual }) if actual == target
        ));
    }

    /// A closure with an empty body; frames over it are never executed.
    fn test_closure(vm: &mut VM, module: ObjRef) -> ObjRef {
        let name_sym = vm.interner.intern("probe_test");
        let callable = std::rc::Rc::new(crate::callable::Callable {
            chunk: crate::chunk::Chunk::new(),
            max_slots: 1,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 0,
            parameter_shape: crate::parameters::ParameterShape::closure(0, false),
            name_sym,
            local_names: Vec::new(),
        });
        vm.heap.alloc(Object::Closure(Box::new(crate::heap::ClosureObject {
            callable,
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        })))
    }

    /// Builds a VM with `depth` live frames over a dummy heap object, returning
    /// each frame's token. Routing and reducer tests never execute the frames.
    fn vm_with_frames(depth: usize) -> (VM, Vec<FrameToken>) {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("probe_test", "probe_test");
        let dummy = test_closure(&mut vm, module);
        let mut tokens = Vec::new();
        for index in 0..depth {
            let frame = vm.new_call_frame(dummy, crate::frame::CallContext::Module { module }, index * 10, 0, None);
            tokens.push(frame.token(vm.frames.len()));
            vm.frames.push(frame);
        }
        (vm, tokens)
    }

    fn probe(vm: &mut VM, owner: FrameToken, decline_ip: usize, frames_floor: usize) -> ControlId {
        vm.push_bilateral_probe(
            owner,
            decline_ip,
            0,
            frames_floor,
            ControlDestination::StackOperand { target_index: 0 },
            SourceRange::default(),
        )
    }

    fn context(vm: &mut VM, home: Option<FrameToken>) -> crate::heap::IntrinsicContext {
        crate::heap::IntrinsicContext {
            receiver: Value::nil(),
            selector: vm.interner.intern("+(_)"),
            home,
        }
    }

    #[test]
    fn matching_probe_consumes_decline_and_resumes_at_its_decline_ip() {
        let (mut vm, tokens) = vm_with_frames(2);
        let id = probe(&mut vm, tokens[1], 77, 1);
        let outcome = vm.step_control_transfer(Transfer::OperatorDecline { target: id }).unwrap();
        assert!(matches!(outcome, ControlStepOutcome::Continued));
        assert_eq!(vm.frames.len(), 1, "the candidate frame is unwound");
        assert_eq!(vm.frames[0].ip, 77, "the attempting frame resumes at the decline destination");
        assert!(vm.control_stack.is_empty(), "the consumed probe is gone");
        #[cfg(feature = "runtime-counters")]
        {
            assert_eq!(vm.runtime_counters.bilateral.outcome_fallback, 1);
            assert_eq!(vm.runtime_counters.frame.exception_unwinds, 0);
        }
    }

    #[test]
    fn unrelated_inner_probe_does_not_consume_an_outer_probes_decline() {
        let (mut vm, tokens) = vm_with_frames(3);
        let outer = probe(&mut vm, tokens[1], 11, 1);
        let _inner = probe(&mut vm, tokens[2], 22, 2);
        let outcome = vm.step_control_transfer(Transfer::OperatorDecline { target: outer }).unwrap();
        assert!(matches!(outcome, ControlStepOutcome::Continued));
        assert_eq!(vm.frames[0].ip, 11, "the outer probe's destination wins");
        assert!(vm.control_stack.is_empty(), "the inner probe is discarded on the way out");
    }

    #[test]
    fn decline_without_a_live_target_propagates_to_the_floor() {
        let (mut vm, tokens) = vm_with_frames(2);
        let _other = probe(&mut vm, tokens[1], 5, 1);
        let outcome = vm.step_control_transfer(Transfer::OperatorDecline { target: ControlId(9_999) }).unwrap();
        assert!(matches!(outcome, ControlStepOutcome::Propagate(Transfer::OperatorDecline { target }) if target == ControlId(9_999)));
    }

    #[test]
    fn member_and_nested_block_decline_the_owning_probe_even_under_an_inner_probe() {
        let (mut vm, tokens) = vm_with_frames(3);
        let outer = probe(&mut vm, tokens[1], 1, 1);
        let _inner = probe(&mut vm, tokens[2], 2, 2);
        // A block created in member `tokens[1]` keeps that member as `home`,
        // wherever it later runs.
        let block_context = context(&mut vm, Some(tokens[1]));
        assert_eq!(vm.route_operator_decline(&block_context), DeclineRoute::Probe(outer));
    }

    #[test]
    fn ordinary_helper_under_an_active_probe_cannot_decline() {
        let (mut vm, tokens) = vm_with_frames(3);
        let _probe = probe(&mut vm, tokens[1], 1, 1);
        // The helper's own member invocation (`tokens[2]`) owns no probe, even
        // though a probe is active on the fiber.
        let helper = context(&mut vm, Some(tokens[2]));
        assert_eq!(vm.route_operator_decline(&helper), DeclineRoute::Ordinary);
    }

    #[test]
    fn escaped_closure_cannot_decline() {
        let (mut vm, tokens) = vm_with_frames(2);
        let _probe = probe(&mut vm, tokens[1], 1, 1);
        let escaped = context(&mut vm, Some(tokens[1]));
        vm.frames.truncate(1);
        assert_eq!(vm.route_operator_decline(&escaped), DeclineRoute::Ordinary);
        let untokened = context(&mut vm, None);
        assert_eq!(vm.route_operator_decline(&untokened), DeclineRoute::Ordinary);
    }

    #[test]
    fn reused_frame_slot_cannot_resurrect_decline_authority() {
        let (mut vm, tokens) = vm_with_frames(2);
        let stale = context(&mut vm, Some(tokens[1]));
        vm.frames.truncate(1);
        let dummy = vm.frames[0].closure;
        let module = vm.heap.closure(dummy).module;
        let frame = vm.new_call_frame(dummy, crate::frame::CallContext::Module { module }, 0, 0, None);
        let reused = frame.token(vm.frames.len());
        vm.frames.push(frame);
        assert_eq!(reused.frame_index, tokens[1].frame_index, "same slot");
        assert_ne!(reused.generation, tokens[1].generation, "new activation, new generation");
        // A probe now owned by the reused slot's new activation must not answer
        // to the dead activation's context.
        let _probe = probe(&mut vm, reused, 1, 1);
        assert_eq!(vm.route_operator_decline(&stale), DeclineRoute::Ordinary);
    }

    #[test]
    fn foreign_fiber_frame_token_cannot_decline_a_local_probe() {
        let (mut vm, tokens) = vm_with_frames(2);
        let _probe = probe(&mut vm, tokens[1], 1, 1);
        // A token minted on another fiber has the same index space but a
        // generation that is not live in this fiber's frames.
        let foreign = FrameToken::new(tokens[1].frame_index, tokens[1].generation + 1_000);
        let context = context(&mut vm, Some(foreign));
        assert_eq!(vm.route_operator_decline(&context), DeclineRoute::Ordinary);
    }

    #[test]
    fn control_stack_lifecycle_and_lookup() {
        let mut cs = ControlStack::new();
        assert!(cs.is_empty());
        assert_eq!(cs.len(), 0);

        let id1 = cs.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::WhileCondition {
                condition: Value::nil(),
                body: Value::nil(),
            },
        );
        let id2 = cs.push(
            None,
            1,
            1,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::ControlActivation { id: id1 },
            ControlPhase::EnsureBody { cleanup: Value::nil() },
        );

        assert_eq!(cs.len(), 2);
        assert!(!cs.is_empty());
        assert_eq!(cs.find_control(id1).map(|c| c.id), Some(id1));
        assert_eq!(cs.find_control(id2).map(|c| c.id), Some(id2));
        assert_eq!(cs.top().map(|c| c.id), Some(id2));

        let popped = cs.pop();
        assert_eq!(popped.map(|c| c.id), Some(id2));
        assert_eq!(cs.len(), 1);

        cs.clear();
        assert!(cs.is_empty());
    }

    #[test]
    fn control_phase_root_tracing_covers_all_variants() {
        use crate::heap::Object;

        let mut vm = VM::new_kernel();
        let on_class = vm.heap.alloc_list(Vec::new());
        let on_handler = vm.heap.alloc_list(Vec::new());
        let match_class = vm.heap.alloc_list(Vec::new());
        let match_handler = vm.heap.alloc_list(Vec::new());
        let match_err = vm.heap.alloc_list(Vec::new());
        let match_orig = vm.heap.alloc_list(Vec::new());
        let handler_orig = vm.heap.alloc_list(Vec::new());
        let displaced_val = vm.heap.alloc_list(Vec::new());
        let cleanup_err = vm.heap.alloc_list(Vec::new());
        let nlr_val = vm.heap.alloc_list(Vec::new());

        let displaced_raise = vm.capture_guest_raise(
            VM::raise_structured(Value::obj(displaced_val), "displaced".into()).into(),
            Value::obj(displaced_val),
            0,
        );
        let mut cleanup_raise = vm.capture_guest_raise(
            VM::raise_structured(Value::obj(cleanup_err), "cleanup".into()).into(),
            Value::obj(cleanup_err),
            0,
        );
        if let (Some(prev), PhError::Runtime(RuntimeError::Raise { traceback: Some(winner), .. })) =
            (displaced_raise.occurrence(), &mut cleanup_raise)
        {
            crate::error::DiagnosticOccurrence::displace(winner, prev, &mut vm.heap);
        }
        let displaced_handle = cleanup_raise.occurrence().unwrap().displaced.expect("displaced handle");

        let mut cs = ControlStack::new();
        cs.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::OnBody {
                target: None,
                with_occurrence: false,
                class: Value::obj(on_class),
                handler: Value::obj(on_handler),
            },
        );
        cs.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::OnMatch {
                with_occurrence: true,
                class: Value::obj(match_class),
                handler: Value::obj(match_handler),
                error: Value::obj(match_err),
                original_err: VM::raise_structured(Value::obj(match_orig), "orig".into()).into(),
            },
        );
        cs.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::OnHandler {
                original_error: VM::raise_structured(Value::obj(handler_orig), "handler".into()).into(),
            },
        );
        cs.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::EnsureCleanup {
                saved_transfer: Box::new(Transfer::Raise(cleanup_raise)),
            },
        );
        cs.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            ControlPhase::EnsureCleanup {
                saved_transfer: Box::new(Transfer::NonLocalReturn {
                    target: FrameToken::new(0, 0),
                    value: Value::obj(nlr_val),
                }),
            },
        );

        let mut roots = Vec::new();
        cs.trace_roots(&mut |obj| roots.push(obj));
        for expected in [
            on_class,
            on_handler,
            match_class,
            match_handler,
            match_err,
            match_orig,
            handler_orig,
            cleanup_err,
            displaced_handle,
            nlr_val,
        ] {
            assert!(roots.contains(&expected), "missing root {expected:?}");
        }
        // Verify the displaced occurrence handle itself traces the original payload.
        let mut inner_roots = Vec::new();
        if let Object::Raised(occ) = vm.heap.get(displaced_handle) {
            occ.trace_roots(&mut |obj| inner_roots.push(obj));
        } else {
            panic!("displaced handle must reference Object::Raised");
        }
        assert!(inner_roots.contains(&displaced_val), "displaced occurrence must trace its payload");
    }

    fn push_control(vm: &mut VM, phase: ControlPhase) {
        vm.control_stack.push(
            None,
            0,
            0,
            (None, RuntimeAccessOrigin::none()),
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: 0 },
            phase,
        );
    }

    #[test]
    fn cleanup_roots_native_wrapped_guest_values_during_collection() {
        let mut vm = VM::new_kernel();
        let payload = vm.alloc_string_value("owned by saved transfer".into());
        let failure = PhError::Runtime(VM::raise_structured(payload, "test".into())).with_native_origin(crate::error::NativeFrameIdentity {
            class: vm.get_or_intern("Fault"),
            selector: vm.get_or_intern("raise()"),
        });
        push_control(&mut vm, ControlPhase::EnsureCleanup {
            saved_transfer: Box::new(Transfer::Raise(failure)),
        });
        vm.force_gc();
        assert_eq!(vm.heap.string(payload.as_obj().unwrap()).as_str(), "owned by saved transfer");
    }

    #[test]
    fn control_and_occurrence_roots_preserve_some_and_existential_values_across_gc() {
        use crate::heap::{ExistentialCarrierObject, Object};
        use crate::typing::conformance_environment::RuntimeExistentialEvidenceId;

        let mut vm = VM::new_kernel();

        let mk_existential = |vm: &mut VM, label: &str| -> (Value, ObjRef, ObjRef) {
            let inner = vm.heap.alloc_string(label.to_string());
            let carrier = vm.heap.alloc(Object::Existential(Box::new(ExistentialCarrierObject {
                underlying: Value::obj(inner),
                evidence: RuntimeExistentialEvidenceId::EMPTY,
            })));
            (Value::existential(carrier), carrier, inner)
        };

        let ret_some_inner = vm.heap.alloc_string("returned-some".into());
        let ret_some = Value::obj(ret_some_inner).wrap_some().expect("wrap Some(obj)");

        let (nlr_exist, nlr_carrier, nlr_inner) = mk_existential(&mut vm, "nlr-existential");
        let (match_exist, match_carrier, match_inner) = mk_existential(&mut vm, "match-existential");
        let (orig_exist, orig_carrier, orig_inner) = mk_existential(&mut vm, "orig-existential");
        let (occ_exist, occ_carrier, occ_inner) = mk_existential(&mut vm, "occ-existential");

        let captured_occ = vm.capture_guest_raise(VM::raise_structured(occ_exist, "occ".into()).into(), occ_exist, 0);

        push_control(
            &mut vm,
            ControlPhase::EnsureCleanup {
                saved_transfer: Box::new(Transfer::Returned(ret_some)),
            },
        );
        push_control(
            &mut vm,
            ControlPhase::EnsureCleanup {
                saved_transfer: Box::new(Transfer::NonLocalReturn {
                    target: FrameToken::new(0, 0),
                    value: nlr_exist,
                }),
            },
        );
        push_control(
            &mut vm,
            ControlPhase::OnMatch {
                class: Value::nil(),
                handler: Value::nil(),
                with_occurrence: true,
                error: match_exist,
                original_err: VM::raise_structured(orig_exist, "orig".into()).into(),
            },
        );
        push_control(
            &mut vm,
            ControlPhase::EnsureCleanup {
                saved_transfer: Box::new(Transfer::Raise(captured_occ)),
            },
        );

        vm.force_gc();

        for (name, handle) in [
            ("ret_some_inner", ret_some_inner),
            ("nlr_carrier", nlr_carrier),
            ("nlr_inner", nlr_inner),
            ("match_carrier", match_carrier),
            ("match_inner", match_inner),
            ("orig_carrier", orig_carrier),
            ("orig_inner", orig_inner),
            ("occ_carrier", occ_carrier),
            ("occ_inner", occ_inner),
        ] {
            assert!(vm.heap.try_get(handle).is_some(), "GC prematurely swept live root {name}");
        }

        vm.control_stack.clear();
        vm.force_gc();
        for (name, handle) in [
            ("ret_some_inner", ret_some_inner),
            ("nlr_carrier", nlr_carrier),
            ("match_carrier", match_carrier),
            ("orig_carrier", orig_carrier),
            ("occ_carrier", occ_carrier),
        ] {
            assert!(vm.heap.try_get(handle).is_none(), "GC failed to reclaim dropped root {name}");
        }
    }

    // Enter through EnsureBody so the collection runs while the real
    // cleanup activation is live and its control owns the pending transfer.
    fn cleanup_across_private_transfer(decline: bool, raises: bool) {
        let (mut vm, frames) = vm_with_frames(4);
        let module = vm.create_module("cleanup", "cleanup");
        let cleanup = Value::obj(test_closure(&mut vm, module));
        let original_ips = [vm.frames[0].ip, vm.frames[1].ip];
        let value = vm.alloc_string_value("return to caller".into());
        let pending = if decline {
            let target = probe(&mut vm, frames[1], 73, 1);
            probe(&mut vm, frames[2], 91, 2);
            Transfer::OperatorDecline { target }
        } else {
            Transfer::NonLocalReturn { target: frames[0], value }
        };
        if !raises {
            // A match would try to enter the deliberately invalid callback.
            let class = Value::obj(vm.universe.classes.error_class);
            push_control(
                &mut vm,
                ControlPhase::OnBody {
                    class,
                    target: None,
                    handler: Value::nil(),
                    with_occurrence: false,
                },
            );
            vm.control_stack.records.last_mut().unwrap().callback_floor = 3;
        }
        push_control(&mut vm, ControlPhase::EnsureBody { cleanup });
        vm.control_stack.records.last_mut().unwrap().callback_floor = 3;
        assert!(matches!(vm.step_control_transfer(pending).unwrap(), ControlStepOutcome::Continued));
        assert!(matches!(vm.control_stack.records.last().unwrap().phase, ControlPhase::EnsureCleanup { .. }));
        vm.force_gc();

        if raises {
            let winner = vm.alloc_string_value("cleanup won".into());
            let raised = VM::raise_structured(winner, "cleanup".into());
            let ControlStepOutcome::Propagate(Transfer::Raise(error)) = vm.step_control_transfer(Transfer::Raise(raised.into())).unwrap() else {
                panic!("cleanup must replace the pending transfer")
            };
            assert_eq!(error.raised_value(), Some(winner));
            assert!(error.occurrence().unwrap().displaced.is_none());
            assert_eq!([vm.frames[0].ip, vm.frames[1].ip], original_ips);
        } else {
            let outcome = vm.step_control_transfer(Transfer::Returned(Value::nil())).unwrap();
            if decline {
                assert!(matches!(outcome, ControlStepOutcome::Continued));
                assert_eq!(vm.frames.len(), 1);
                assert_eq!(vm.frames[0].ip, 73);
            } else {
                let ControlStepOutcome::Propagate(Transfer::NonLocalReturn { target, value: restored }) = outcome else {
                    panic!("cleanup must resume the non-local return")
                };
                assert_eq!(target, frames[0]);
                assert_eq!(target, vm.frames[0].token(0));
                assert_eq!(restored, value);
                assert_eq!(vm.heap.string(restored.as_obj().unwrap()).as_str(), "return to caller");
            }
        }
        assert!(vm.control_stack.is_empty());
    }

    #[test]
    fn cleanup_restores_only_the_owning_decline_or_supersedes_it() {
        cleanup_across_private_transfer(true, false);
        cleanup_across_private_transfer(true, true);
    }

    #[test]
    fn cleanup_restores_a_live_nonlocal_return_or_supersedes_it() {
        cleanup_across_private_transfer(false, false);
        cleanup_across_private_transfer(false, true);
    }

    #[test]
    fn controlled_exit_bypasses_handlers_and_cleanup() {
        let (mut vm, _) = vm_with_frames(1);
        push_control(
            &mut vm,
            ControlPhase::OnBody {
                class: Value::nil(),
                target: None,
                handler: Value::nil(),
                with_occurrence: false,
            },
        );
        push_control(&mut vm, ControlPhase::EnsureBody { cleanup: Value::nil() });
        vm.force_gc();
        let status = vm.enter_exit(crate::error::VmExitStatus::new(17));
        let pending = VM::raise_structured(Value::nil(), "pending".into());
        assert!(matches!(
            vm.step_control_transfer(Transfer::Raise(pending.into())).unwrap(),
            ControlStepOutcome::Completed(_)
        ));
        assert_eq!(vm.exit_status(), Some(status));
        assert!(vm.control_stack.is_empty());
    }

    #[test]
    fn cleanup_captures_guest_origin_before_unwind_and_keeps_it_through_a_miss() {
        let (mut vm, _) = vm_with_frames(3);
        let payload = vm.alloc_string_value("failure".into());
        let origin = crate::error::NativeFrameIdentity {
            class: vm.get_or_intern("Fault"),
            selector: vm.get_or_intern("raise()"),
        };
        let failure = PhError::Runtime(VM::raise_structured(payload, "test".into())).with_native_origin(origin);
        let module = vm.create_module("cleanup_test", "cleanup_test");
        let cleanup = Value::obj(test_closure(&mut vm, module));
        push_control(&mut vm, ControlPhase::EnsureBody { cleanup });
        vm.control_stack.records.last_mut().unwrap().callback_floor = 1;
        assert!(matches!(vm.step_control_transfer(Transfer::Raise(failure)).unwrap(), ControlStepOutcome::Continued));
        let ControlPhase::EnsureCleanup { saved_transfer } = &vm.control_stack.records.last().unwrap().phase else {
            panic!("expected the saved body transfer")
        };
        let Transfer::Raise(saved) = saved_transfer.as_ref() else { panic!("lost body failure") };
        let saved = saved.clone();
        assert_eq!(saved.raised_value(), Some(payload));
        let recaptured = vm.capture_guest_raise(saved, payload, 0);
        let PhError::Runtime(RuntimeError::Raise { traceback: Some(records), .. }) = recaptured else {
            panic!("lost the original traceback")
        };
        assert_eq!(records.len(), 3, "two body frames and one native producer");
        assert!(matches!(records.last(), Some(crate::error::FrameRecord::Native { class, selector })
            if *class == origin.class && *selector == origin.selector));
    }

    #[test]
    fn occurrence_identity_belongs_to_an_unwind_not_a_payload_or_span() {
        use crate::error::DiagnosticOccurrence;
        use std::sync::Arc;

        let (mut vm, _) = vm_with_frames(96);
        let payload = vm.alloc_string_value("reused".into());
        let raise = || PhError::Runtime(VM::raise_structured(payload, "reused".into()));
        let first = vm.capture_guest_raise(raise(), payload, 94);
        let a = first.occurrence().unwrap();
        assert_eq!(a.len(), 2);
        assert_eq!(a[0], a[1], "recursive activations sharing one source range survive");
        assert!(!a.truncated);
        let again = vm.capture_guest_raise(first.clone(), payload, 0);
        assert!(Arc::ptr_eq(a, again.occurrence().unwrap()), "a miss must not recapture the producer");
        let second = vm.capture_guest_raise(raise(), payload, 0);
        let b = second.occurrence().unwrap();
        assert!(!Arc::ptr_eq(&a.site, &b.site));
        assert_eq!(b.len(), DiagnosticOccurrence::MAX_FRAMES);
        assert!(b.truncated);
        assert_eq!(a.site.origin, b.site.origin);
        vm.diagnostic_frame_limit = 0;
        let disabled = vm.capture_guest_raise(raise(), payload, 94);
        let disabled_occ = disabled.occurrence().unwrap();
        assert_eq!(disabled_occ.limit, 0);
        assert!(disabled_occ.is_empty());
        assert_eq!(disabled_occ.site.origin, a.site.origin);
        let json = crate::diagnostics::traceback::render_json_traceback(&mut vm, &disabled);
        assert!(
            json.contains("\"traceUnavailable\":\"trace capture disabled\""),
            "expected disabled reason in JSON traceback, got: {json}"
        );
        let human = crate::diagnostics::traceback::render_human_traceback(
            &mut vm,
            &disabled,
            &crate::diagnostics::style::RenderConfig::default(),
            false,
        );
        assert!(
            human.contains("[trace capture disabled]"),
            "expected disabled reason in human traceback, got: {human}"
        );
    }

    #[test]
    fn occurrence_roots_survive_cleanup_handler_parking_and_terminal_handoff_then_release() {
        use crate::heap::{FiberObject, Object};
        let mut vm = VM::new_kernel();
        let original = Value::obj(vm.heap.alloc_list(Vec::new()));
        let replacement = Value::obj(vm.heap.alloc_list(Vec::new()));
        let first = vm.capture_guest_raise(VM::raise_structured(original, "body".into()).into(), original, 0);
        push_control(
            &mut vm,
            ControlPhase::EnsureCleanup {
                saved_transfer: Box::new(Transfer::Raise(first)),
            },
        );
        let cleanup = VM::raise_structured(replacement, "cleanup".into());
        let result = vm.step_control_transfer(Transfer::Raise(cleanup.into())).unwrap();
        let ControlStepOutcome::Propagate(Transfer::Raise(error)) = result else {
            panic!("cleanup must win")
        };
        let occurrence = error.occurrence().unwrap().clone();
        let displaced = occurrence.displaced.expect("body occurrence");
        assert_eq!(occurrence.site.error, replacement);
        push_control(&mut vm, ControlPhase::OnHandler { original_error: error });
        vm.force_gc();
        let mut parked = FiberObject::root();
        parked.control_stack = std::mem::take(&mut vm.control_stack);
        let fiber = vm.heap.alloc(Object::Fiber(Box::new(parked)));
        vm.stack.push(Value::obj(fiber));
        vm.force_gc();
        let Some(Object::Raised(body)) = vm.heap.try_get(displaced) else {
            panic!("lost displaced occurrence")
        };
        assert_eq!(body.site.error, original);
        vm.heap.fiber_mut(fiber).control_stack.clear();
        vm.heap.fiber_mut(fiber).occurrence = Some(occurrence.clone());
        vm.force_gc();
        let view = vm.heap.alloc(Object::Raised(occurrence));
        vm.stack.pop();
        vm.stack.push(Value::obj(view));
        vm.force_gc();
        assert!(vm.heap.try_get(fiber).is_none());
        for handle in [original.as_obj().unwrap(), replacement.as_obj().unwrap(), displaced] {
            assert!(vm.heap.try_get(handle).is_some());
        }
        vm.stack.pop();
        vm.force_gc();
        for handle in [original.as_obj().unwrap(), replacement.as_obj().unwrap(), displaced, view] {
            assert!(vm.heap.try_get(handle).is_none());
        }
    }

    #[test]
    fn fatal_bypasses_on_handler_and_drops_controls_unrun() {
        let (mut vm, _) = vm_with_frames(2);
        push_control(
            &mut vm,
            ControlPhase::OnBody {
                target: None,
                with_occurrence: false,
                class: Value::nil(),
                handler: Value::nil(),
            },
        );
        vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, None);
        let error = vm
            .step_control_transfer(Transfer::Raise(RuntimeError::Internal("terminal".into()).into()))
            .expect_err("fatal must propagate as an error");
        assert!(error.is_fatal());
        assert!(vm.control_stack.is_empty(), "no handler phase may remain to observe the fault");
        assert_eq!(vm.frames.len(), 2, "no handler or cleanup frame was entered");
    }

    #[test]
    fn fatal_does_not_run_ensure_cleanup() {
        let (mut vm, _) = vm_with_frames(1);
        push_control(&mut vm, ControlPhase::EnsureBody { cleanup: Value::nil() });
        vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, None);
        let error = vm
            .step_control_transfer(Transfer::Raise(RuntimeError::Internal("terminal".into()).into()))
            .expect_err("fatal propagates");
        assert!(error.is_fatal());
        assert_eq!(vm.frames.len(), 1, "cleanup block was not activated");
        assert!(vm.control_stack.is_empty());
    }

    #[test]
    fn fatal_does_not_resume_at_bilateral_candidate_decline() {
        let (mut vm, tokens) = vm_with_frames(2);
        probe(&mut vm, tokens[1], 77, 1);
        vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, None);
        vm.step_control_transfer(Transfer::Raise(RuntimeError::Internal("terminal".into()).into()))
            .expect_err("fatal propagates");
        assert_eq!(vm.frames.len(), 2, "no reflected fallback: the candidate frame is not unwound");
        assert_eq!(vm.frames[0].ip, 0);
    }

    /// P09 bilateral lease: both halves of one operator dispatch resolve in
    /// the world captured at operation start, even after a publication; a
    /// child frame and the next independent operation capture the newer world.
    #[test]
    fn bilateral_dispatch_world_lease_pins_one_world_until_the_operation_ends() {
        use crate::heap::{ClassObject, Object};
        use crate::method::{MethodKind, MethodObject, Signature, SignatureKind};

        let (mut vm, _) = vm_with_frames(2);
        let range = SourceRange::default();
        let class = vm.heap.alloc_class(ClassObject::bare("BilateralWorld"));
        let selector = vm.get_or_intern("value");
        let method = |vm: &mut VM| {
            vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
                Signature::new(selector, SignatureKind::Getter, 0),
                MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::nil()))),
            ))))
        };

        let v0 = method(&mut vm);
        vm.heap.class_mut(class).add_method(selector, v0);
        vm.publish_dispatch_class(class);

        // The owning frame (index 0) starts the bilateral operation in W0.
        let child = vm.frames.pop().expect("child frame");
        let lease = vm.begin_bilateral_dispatch_world(range);
        vm.frames.push(child);
        let w0_generation = lease.generation();

        // Publication of W1 happens between the two candidate halves.
        let v1 = method(&mut vm);
        vm.heap.class_mut(class).add_method(selector, v1);
        vm.publish_dispatch_class(class);
        assert!(!vm.dispatch_world_capture_is_current(&lease), "W0 lease is historical after publication");

        // A child frame never matches the owner token: independent capture of W1.
        let from_child = vm.capture_dispatch_world_for_send_site(range);
        assert!(from_child.generation() > w0_generation);
        assert_eq!(from_child.world().lookup_method(&vm.heap, class, selector).map(|b| b.head()), Some(v1));

        // The owning frame's second half reuses W0 and still sees the old binding.
        let child = vm.frames.pop().expect("child frame");
        let second_half = vm.capture_dispatch_world_for_send_site(range);
        assert_eq!(second_half.generation(), w0_generation, "both halves share one world");
        assert_eq!(second_half.world().lookup_method(&vm.heap, class, selector).map(|b| b.head()), Some(v0));

        // Ending the operation releases the pin; the next send captures W1.
        vm.finish_bilateral_dispatch_world(range);
        let next = vm.capture_dispatch_world_for_send_site(range);
        assert!(next.generation() > w0_generation);
        assert_eq!(next.world().lookup_method(&vm.heap, class, selector).map(|b| b.head()), Some(v1));
        vm.frames.push(child);
    }

    #[test]
    fn terminal_vm_rejects_every_drive_without_running_guest_code() {
        let (mut vm, _) = vm_with_frames(1);
        let ip_before = vm.frames[0].ip;
        vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, None);
        for base in [0usize, 1] {
            let error = vm.run_until(base).expect_err("terminal VM must refuse to run");
            assert!(error.is_fatal(), "base {base}");
        }
        assert_eq!(vm.frames[0].ip, ip_before, "no bytecode executed");
        assert!(matches!(vm.drive(), Err(crate::error::VmDriveError::Fatal(_))));
    }

    #[test]
    fn terminal_state_overrides_rewritten_errors() {
        let mut vm = VM::new_kernel();
        let ordinary: PhError = RuntimeError::Internal("rewritten".into()).into();
        assert!(!vm.fatal_authority(ordinary.clone()).is_fatal(), "live VM leaves ordinary errors alone");
        vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, None);
        assert!(vm.fatal_authority(ordinary).is_fatal(), "terminal VM never reports a guest error");
    }

    #[test]
    fn fatal_fault_records_member_trace_and_first_fault_wins() {
        let (mut vm, _) = vm_with_frames(3);
        let range = SourceRange::default();
        let first = vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, Some(range));
        let crate::error::VmDriveError::Fatal(fault) = first else {
            panic!("expected fatal")
        };
        assert_eq!(fault.source, Some(range));
        assert!(fault.member.is_some(), "executing member recorded from VM metadata");
        assert_eq!(fault.trace.len(), 3);
        assert!(fault.trace.len() <= crate::error::FatalVmFault::MAX_TRACE);
        let second = vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, None);
        let crate::error::VmDriveError::Fatal(again) = second else {
            panic!("expected fatal")
        };
        assert_eq!(again, fault, "the first fault is authoritative");
    }

    #[test]
    fn drive_error_classification_separates_planes() {
        let guest: PhError = RuntimeError::Internal("x".into()).into();
        assert!(matches!(crate::error::VmDriveError::classify(guest), crate::error::VmDriveError::Guest(_)));
        let mut vm = VM::new_kernel();
        let fatal = vm.enter_fatal(crate::error::FatalFaultKind::Unreachable, None);
        assert!(matches!(fatal, crate::error::VmDriveError::Fatal(_)));
    }

    fn closure_with_code(vm: &mut VM, module: ObjRef, name: &str, code: Vec<crate::bytecode::Bytecode>) -> ObjRef {
        let name_sym = vm.interner.intern(name);
        let mut chunk = crate::chunk::Chunk::new();
        for op in code {
            chunk.add_instruction(op, SourceRange::default());
        }
        let callable = std::rc::Rc::new(crate::callable::Callable {
            chunk,
            max_slots: 1,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 0,
            parameter_shape: crate::parameters::ParameterShape::closure(0, false),
            name_sym,
            local_names: Vec::new(),
        });
        vm.heap.alloc(Object::Closure(Box::new(crate::heap::ClosureObject {
            callable,
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        })))
    }

    #[test]
    fn unreachable_intrinsic_is_fatal_and_bypasses_pending_ensure() {
        use crate::bytecode::Bytecode;
        use telos_semantic::bottom_intrinsic::BottomIntrinsic;
        let mut vm = VM::new_kernel();
        let module = vm.create_module("fatal_exec", "fatal_exec");
        let body = closure_with_code(&mut vm, module, "member", vec![Bytecode::BottomIntrinsic(BottomIntrinsic::Unreachable)]);
        let outer = test_closure(&mut vm, module);
        let outer_frame = vm.new_call_frame(outer, crate::frame::CallContext::Module { module }, 0, 0, None);
        vm.frames.push(outer_frame);
        let frame = vm.new_call_frame(body, crate::frame::CallContext::Module { module }, 0, 0, None);
        vm.frames.push(frame);
        push_control(&mut vm, ControlPhase::EnsureBody { cleanup: Value::nil() });
        let error = vm.run_until(1).expect_err("unreachable() must be fatal");
        assert!(error.is_fatal());
        assert_eq!(vm.fatal_fault().and_then(|fault| fault.member.as_deref()), Some("member"));
        assert_eq!(vm.frames.len(), 2, "no cleanup frame was entered; the pending ensure never ran");
        assert!(vm.run_until(1).expect_err("terminal").is_fatal());
    }

    #[test]
    fn unsupported_intrinsic_declines_only_its_own_candidate_probe() {
        use crate::bytecode::Bytecode;
        use telos_semantic::bottom_intrinsic::BottomIntrinsic;
        let mut vm = VM::new_kernel();
        let module = vm.create_module("decline_exec", "decline_exec");
        let mut caller_code = vec![Bytecode::Nil; 5];
        caller_code.push(Bytecode::Return);
        let caller = closure_with_code(&mut vm, module, "caller", caller_code);
        let candidate = closure_with_code(&mut vm, module, "candidate", vec![Bytecode::BottomIntrinsic(BottomIntrinsic::Unsupported)]);
        let caller_frame = vm.new_call_frame(caller, crate::frame::CallContext::Module { module }, 0, 0, None);
        vm.frames.push(caller_frame);
        let candidate_frame = vm.new_call_frame(candidate, crate::frame::CallContext::Module { module }, 0, 0, None);
        vm.frames.push(candidate_frame);
        let token = vm.current_frame_token().expect("candidate frame");
        probe(&mut vm, token, 5, 1);
        let result = vm
            .run_until(1)
            .expect("the candidate declines to its caller's decline point and the caller returns");
        let _ = result;
        assert!(vm.control_stack.is_empty(), "the consumed probe is gone");
        #[cfg(feature = "runtime-counters")]
        {
            assert_eq!(vm.runtime_counters.bilateral.outcome_fallback, 1);
            assert_eq!(vm.runtime_counters.frame.exception_unwinds, 0);
        }
        assert!(vm.fatal_fault().is_none());
    }

    #[test]
    fn armed_probe_attaches_to_the_next_frame_at_the_armed_depth_only() {
        let (mut vm, _) = vm_with_frames(1);
        let armed = PendingCandidateProbe {
            decline_ip: 9,
            stack_base: 0,
            frames_before: 1,
            source_range: SourceRange::default(),
        };
        vm.pending_candidate_probe = Some(armed);
        let module = vm.create_module("armed", "armed");
        let closure = test_closure(&mut vm, module);
        let frame = vm.new_call_frame(closure, crate::frame::CallContext::Module { module }, 0, 0, None);
        vm.push_frame(frame).expect("push");
        assert!(vm.pending_candidate_probe.is_none(), "consumed by the first frame push");
        let owner = vm.current_frame_token().expect("candidate frame");
        assert!(vm.control_stack.find_probe_owned_by(owner).is_some(), "the new frame owns the probe");

        // A frame pushed at a different depth never inherits an armed probe.
        vm.pending_candidate_probe = Some(PendingCandidateProbe { frames_before: 5, ..armed });
        let frame = vm.new_call_frame(closure, crate::frame::CallContext::Module { module }, 0, 0, None);
        vm.push_frame(frame).expect("push");
        let other = vm.current_frame_token().expect("frame");
        assert!(vm.control_stack.find_probe_owned_by(other).is_none());
    }

    #[test]
    fn any_raise_clears_an_armed_probe() {
        let (mut vm, _) = vm_with_frames(1);
        vm.pending_candidate_probe = Some(PendingCandidateProbe {
            decline_ip: 0,
            stack_base: 0,
            frames_before: 1,
            source_range: SourceRange::default(),
        });
        let _ = vm.step_control_transfer(Transfer::Raise(RuntimeError::Internal("x".into()).into()));
        #[cfg(feature = "runtime-counters")]
        assert_eq!(vm.runtime_counters.frame.exception_unwinds, 1);
        assert!(vm.pending_candidate_probe.is_none());
    }

    #[test]
    fn uncaught_root_fiber_raise_propagates_error_even_with_queued_work() {
        use crate::bytecode::Bytecode;
        use crate::heap::{FiberObject, FiberStatus};

        let mut vm = VM::new_native();
        let module = vm.create_module("root_raise", "root_raise");
        let bg_closure = closure_with_code(&mut vm, module, "bg", vec![Bytecode::Nil, Bytecode::Return]);
        let bg_fiber = vm.heap.alloc(Object::Fiber(Box::new(FiberObject::new_entry(bg_closure))));
        vm.heap.fiber_mut(bg_fiber).status = FiberStatus::Queued;
        vm.ready_queue.push_back(bg_fiber);

        let root_closure = closure_with_code(&mut vm, module, "main", vec![Bytecode::RaiseNonIterableStarOperand]);
        let root_frame = vm.new_call_frame(root_closure, crate::frame::CallContext::Module { module }, 0, 0, None);
        vm.frames.push(root_frame);

        let err = vm
            .run_until(0)
            .expect_err("uncaught root-fiber raise must return Err even when scheduled work is queued");
        assert!(!err.is_fatal(), "expected ordinary guest error, got fatal: {err:?}");
        assert_eq!(
            vm.heap.fiber(bg_fiber).status,
            FiberStatus::Queued,
            "queued background fiber must not run after an uncaught root-fiber raise"
        );
        assert_eq!(
            vm.report_unhandled_scheduler_failures().expect("flush"),
            0,
            "uncaught root-fiber raise must not be recorded as a detached scheduler failure"
        );
    }

    #[test]
    fn non_guest_internal_and_host_errors_refuse_guest_capture_and_escape_handlers() {
        let mut vm = VM::new_native();
        let module = vm.create_module("capture_boundary", "capture_boundary");

        let internal: PhError = RuntimeError::Internal("vm invariant broken".into()).into();
        let io_err: PhError = crate::error::IoError::BrokenPipe("broken pipe".into()).into();
        assert!(!internal.is_catchable_guest_failure());
        assert!(!io_err.is_catchable_guest_failure());
        assert!(!PhError::NativeDecline.is_catchable_guest_failure());

        assert!(vm.try_capture_error_value(&internal).is_err());
        assert!(vm.try_capture_error_value(&io_err).is_err());
        assert!(vm.try_capture_error_value(&PhError::NativeDecline).is_err());

        // Classified guest errors still materialize an Error instance with kind metadata.
        let div_zero: PhError = RuntimeError::DivideByZero.into();
        assert!(div_zero.is_catchable_guest_failure());
        let captured = vm.try_capture_error_value(&div_zero).expect("guest DivideByZero captures");
        let inst = vm.heap.instance(captured.as_obj().expect("Error instance"));
        assert_eq!(inst.class, vm.universe.classes.error_class);
        assert_eq!(inst.slots[1].symbol_value(), Some(vm.interner.intern("divideByZero")));

        // An active OnBody / EnsureBody control record must NOT swallow RuntimeError::Internal.
        let handler = Value::obj(test_closure(&mut vm, module));
        let error_class = Value::obj(vm.universe.classes.error_class);
        let record = ControlActivation {
            id: ControlId(1),
            owner: None,
            phase: ControlPhase::OnBody {
                class: error_class,
                target: None,
                handler,
                with_occurrence: false,
            },
            destination: ControlDestination::StackOperand { target_index: 0 },
            stack_base: 0,
            callback_floor: 0,
            source_range: SourceRange::default(),
            checked_return: None,
            caller_authority: (None, crate::method::RuntimeAccessOrigin::none()),
        };
        vm.control_stack.records.push(record);
        let err = vm
            .step_control_transfer(Transfer::Raise(internal))
            .expect_err("OnBody must refuse to capture RuntimeError::Internal");
        assert!(
            matches!(err, crate::error::VmDriveError::Guest(PhError::Runtime(RuntimeError::Internal(_)))),
            "expected preserved RuntimeError::Internal, got {err:?}"
        );
    }
}
