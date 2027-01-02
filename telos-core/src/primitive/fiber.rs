//! Native primitives for `Fiber` — the sole cooperative-concurrency primitive
//! ([ADR-0030](../../../docs/adr/0030-fibers-and-futures-cooperative-concurrency.md)).
//!
//! A fiber switch (`call`/`try`/`yield`) is an O(1) pointer-free handoff: the
//! parking fiber's live `VM::frames`/`VM::stack`/`VM::open_upvalues` are
//! moved into its [`crate::heap::FiberObject`], the resuming fiber's own
//! parked state is moved back in, and `VM::switch_pending` tells
//! `VM::call_method`'s `Primitive` arm to skip the ordinary post-call stack
//! reconciliation (D5). Every switch is legal only when
//! `VM::native_reentry_depth` is `0` (ADR-0030 §4, the restricted-yield
//! guard) — a nested re-entrant `run_until` (`block_call` and friends) has
//! its own `base_frames` computed against the *currently* running fiber,
//! which a switch underneath it would corrupt.

use crate::error::{PhResult, RuntimeError};
use crate::frame::CallContext;
use crate::heap::{FiberConsumer, FiberConsumerMode, FiberStatus, InstanceObject, ObjRef, Object};
use crate::parameters::{ArgumentShape, RestKind};
use crate::value::Value;
use crate::vm::VM;

/// Consecutive spawns at the same source byte share a line lookup. The weak
/// reference keeps the allocation identity unique without retaining the text
/// or any guest objects. A replacement REPL source is a different allocation.
#[derive(Default)]
pub(crate) struct SpawnLine {
    source: std::sync::Weak<String>,
    offset: usize,
    line: u32,
}

impl SpawnLine {
    fn resolve(&mut self, text: &std::sync::Arc<String>, offset: usize) -> u32 {
        if self.offset != offset || !std::ptr::eq(self.source.as_ptr(), std::sync::Arc::as_ptr(text)) {
            self.source = std::sync::Arc::downgrade(text);
            self.offset = offset;
            self.line = crate::diagnostics::line_col(text, offset).0 as u32;
        }
        self.line
    }
}

/// Moves `vm`'s live stacks (`frames`/`stack`/`open_upvalues`) into the
/// parked [`FiberObject`] behind `fiber_ref` (ADR-0030 §3).
///
/// Called on the fiber giving up the CPU, just before [`VM::current`] is
/// repointed at the fiber taking over. `mem::take` leaves the VM's live
/// mirror empty — the counterpart [`load_live_from`] fills it back in for
/// whichever fiber runs next.
pub(crate) fn store_live_into(vm: &mut VM, fiber_ref: ObjRef) {
    let frames = std::mem::take(&mut vm.frames);
    let stack = std::mem::take(&mut vm.stack);
    let open_upvalues = std::mem::take(&mut vm.open_upvalues);
    let control_stack = std::mem::take(&mut vm.control_stack);
    let bilateral_dispatch_world = vm.bilateral_dispatch_world.take().map(Box::new);
    // `checking` (ADR-0052 Fix 1, U-ANNOT-CONTRACTS) swaps alongside the
    // three fields above for the same reason: an `@invariant`-guarded call
    // can `yield` mid-body, so this fiber's in-flight guard bookkeeping must
    // park with it rather than leak into whichever fiber runs next.
    let fiber = vm.heap.fiber_mut(fiber_ref);
    fiber.frames = frames;
    fiber.stack = stack;
    fiber.open_upvalues = open_upvalues;
    fiber.control_stack = control_stack;
    fiber.bilateral_dispatch_world = bilateral_dispatch_world;
    debug_assert!(fiber.checking.is_empty());
    std::mem::swap(&mut fiber.checking, &mut vm.checking);
}

/// Moves the parked [`FiberObject`] behind `fiber_ref`'s stacks back into
/// `vm`'s live mirror (`frames`/`stack`/`open_upvalues`/`control_stack`/`checking`) — the
/// reverse of [`store_live_into`], run on the fiber that is about to become
/// [`VM::current`].
pub(crate) fn load_live_from(vm: &mut VM, fiber_ref: ObjRef) -> usize {
    let fiber = vm.heap.fiber_mut(fiber_ref);
    let frames = std::mem::take(&mut fiber.frames);
    let stack = std::mem::take(&mut fiber.stack);
    let open_upvalues = std::mem::take(&mut fiber.open_upvalues);
    let control_stack = std::mem::take(&mut fiber.control_stack);
    let bilateral_dispatch_world = fiber.bilateral_dispatch_world.take().map(|lease| *lease);
    // On a terminal return the outgoing activation has no parked mirror.
    // Discard its guards before reusing the empty set, just as for its frames.
    vm.checking.clear();
    std::mem::swap(&mut vm.checking, &mut fiber.checking);
    vm.frames = frames;
    vm.stack = stack;
    vm.open_upvalues = open_upvalues;
    vm.control_stack = control_stack;
    vm.bilateral_dispatch_world = bilateral_dispatch_world;
    fiber.resume_slot
}

/// Builds and raises a `CannotYieldAcrossNativeFrame` instance carrying
/// `rendered` as its message, mirroring
/// [`crate::primitive::object::object_does_not_understand`]'s build-then-raise
/// pattern. Shared by [`cannot_yield_across_native_frame`] and
/// [`cannot_resume_across_native_frame`], whose only difference is the
/// message text — the surface class (and thus what a `catch` clause matches
/// on) stays the same for both restricted-switch violations (D-FIB-1).
fn cannot_switch_across_native_frame(vm: &mut VM, rendered: String) -> crate::error::PhError {
    let class = vm.universe.classes.cannot_yield_across_native_frame_class;
    let field_count = vm.heap.class(class).field_count;
    let mut inst = InstanceObject::new(class, field_count);
    inst.slots[0] = vm.alloc_string_value(rendered.clone());
    let error = Value::obj(vm.heap.alloc(Object::Instance(inst)));
    RuntimeError::Raise {
        error,
        rendered,
        traceback: None,
        help: None,
    }
    .into()
}

/// Builds and raises the `CannotYieldAcrossNativeFrame` error (D-FIB-1) for a
/// `Fiber::yield` that finds `VM::native_reentry_depth` has grown past the
/// fiber's recorded `floor_depth` since it was last resumed — a *yield*
/// attempted underneath a native re-entrant `run_until` (a `block_call` and
/// friends) on the Rust call stack.
fn cannot_yield_across_native_frame(vm: &mut VM) -> crate::error::PhError {
    cannot_switch_across_native_frame(
        vm,
        "cannot switch fibers across a native call frame (e.g. inside an .on(_) handler or .ensure(_) cleanup)".to_string(),
    )
}

/// Builds and raises the `CannotYieldAcrossNativeFrame` error (D-FIB-1) for a
/// `Fiber#call`/`try` attempted while any native re-entrant `run_until` (a
/// `block_call` and friends) is on the Rust call stack
/// (`VM::native_reentry_depth != 0`). This is a *resume*, not a *yield* —
/// spec §6's restriction table only forecloses yielding underneath a native
/// frame, so this is a deliberately wider, sound over-restriction (a
/// nested `run_until`'s `base_frames` is computed against the currently
/// running fiber, which any switch underneath it — resume or yield alike —
/// would corrupt). The message names the actual violated action instead of
/// reusing [`cannot_yield_across_native_frame`]'s yield-specific wording.
fn cannot_resume_across_native_frame(vm: &mut VM) -> crate::error::PhError {
    cannot_switch_across_native_frame(
        vm,
        "cannot resume a fiber across a native call frame (e.g. inside an .on(_) handler or .ensure(_) cleanup)".to_string(),
    )
}

/// Resolves `receiver` to the [`FiberObject`] handle it refers to.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `receiver` is not a `Fiber`.
fn expect_fiber(vm: &VM, receiver: &Value) -> PhResult<ObjRef> {
    if let Some(id) = receiver.as_obj() {
        if vm.heap.as_fiber(id).is_some() {
            return Ok(id);
        }
    }
    Err(RuntimeError::Type {
        expected: "Fiber",
        found: receiver.type_name(),
    }
    .into())
}

/// Validates `entry` as a `Block`/`Closure`, builds a new, not-yet-started
/// [`crate::heap::FiberObject`] wrapping it
/// ([`crate::heap::FiberObject::new_entry`]), and allocates it on the heap.
///
/// Shared construction path behind both `Fiber.call(_)` ([`fiber_new`]) and
/// `System.schedule(_)` ([`crate::primitive::system::system_schedule`]) —
/// extracted so the ready-queue's enqueue reuses the exact same validation
/// and allocation as an ordinary `Fiber.call` (U-SCHED).
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `entry` is not a `Block`/`Closure`.
pub(crate) fn new_fiber_ref(vm: &mut VM, entry: Value) -> PhResult<ObjRef> {
    let entry_id = if let Some(id) = entry.as_obj() {
        match vm.heap.get(id) {
            Object::Block(_) | Object::Closure(_) => id,
            _ => {
                return Err(RuntimeError::Type {
                    expected: "Function",
                    found: entry.type_name(),
                }
                .into());
            }
        }
    } else {
        return Err(RuntimeError::Type {
            expected: "Function",
            found: entry.type_name(),
        }
        .into());
    };
    #[cfg(feature = "fiber-pool")]
    let mut fiber = {
        let (stack, frames) = vm.fiber_pool.pop().unwrap_or_else(|| (Vec::new(), Vec::new()));
        crate::heap::FiberObject::new_entry_with_buffers(entry_id, stack, frames)
    };
    #[cfg(not(feature = "fiber-pool"))]
    let mut fiber = crate::heap::FiberObject::new_entry(entry_id);
    // Display id (traceback implementation spec §6): the constructor above
    // leaves `seq` at its `0` placeholder, since it has no `VM` to draw from.
    // This is the one seam every spawn — `Fiber(...)` and `System.schedule` alike
    // — funnels through, so it is the only place that needs to touch the
    // counter.
    fiber.seq = vm.next_fiber_seq;
    vm.next_fiber_seq += 1;
    let (spawn_file, spawn_line) = if let Some(caller_frame) = vm.frames.last() {
        let closure = vm.heap.closure(caller_frame.closure);
        let module = vm.heap.module(closure.module);
        let span_index = caller_frame.ip.saturating_sub(1);
        let span = closure.callable.chunk.span_at(span_index);
        let source = module.source_at(closure.callable.chunk.source_id);
        let line = source.map_or(0, |text| vm.fiber_spawn_line.resolve(text, span.start));
        (Some(module.symbol()), line)
    } else {
        (None, 0)
    };
    fiber.spawn_file = spawn_file;
    fiber.spawn_line = spawn_line;

    if vm.trace_fibers {
        let fiber_seq = fiber.seq;
        let parent_seq = vm.heap.fiber(vm.current).seq;

        let entry_name = match vm.heap.get(entry_id) {
            Object::Block(block) => {
                let closure = vm.heap.closure(block.closure);
                format!("<closure in {}>", vm.resolve_symbol(closure.callable.name_sym))
            }
            Object::Closure(closure) => vm.resolve_symbol(closure.callable.name_sym).to_string(),
            _ => "<unknown>".to_string(),
        };

        let file_str = spawn_file.map_or(String::new(), |s| vm.resolve_symbol(s).to_string());
        if vm.trace_format_json {
            let mut escaped_name = String::new();
            // simple escaping for json
            for ch in entry_name.chars() {
                match ch {
                    '"' => escaped_name.push_str("\\\""),
                    '\\' => escaped_name.push_str("\\\\"),
                    c => escaped_name.push(c),
                }
            }
            tracing::debug!(
                target: "fibers",
                "{{\"ev\":\"spawn\",\"fiber\":{},\"parent\":{},\"name\":\"{}\",\"at\":{{\"file\":\"{}.telos\",\"line\":{}}}}}",
                fiber_seq, parent_seq, escaped_name, file_str, spawn_line
            );
        } else {
            tracing::debug!(
                target: "fibers",
                "[fiber] spawn   #{} {}  parent=#{}  at {}.telos:{}",
                fiber_seq, entry_name, parent_seq, file_str, spawn_line
            );
        }
    }

    Ok(vm.heap.alloc(Object::Fiber(Box::new(fiber))))
}

/// Signature: `Fiber.call(_)` — builds a new, not-yet-started fiber wrapping
/// `args[0]` as its entry callable ([`crate::heap::FiberObject::new_entry`]).
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `args[0]` is not a `Block`/`Closure`.
#[telos_native_macros::primitive(Fiber, "call(_)" , side = class)]
pub fn fiber_new(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(new_fiber_ref(vm, args[0])?))
}

/// Signature: `Fiber::current` — the currently-running fiber (`VM::current`).
#[telos_native_macros::primitive(Fiber, "current", side = class)]
pub fn fiber_current(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(vm.current))
}

/// Signature: `Fiber#isDone` — `true` once the receiver is `Done` or `Failed`.
///
/// A pure read over [`crate::heap::FiberObject::status`] — no scheduler or
/// suspension dependency, callable from anywhere (including under a native
/// re-entrant frame, unlike `call`/`try`/`yield`) ([U-FIBER-REFLECT]).
///
/// [U-FIBER-REFLECT]: ../../../docs/forge/units/U-SCHED-FIBER/U-FIBER-REFLECT/plan.md
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `receiver` is not a `Fiber`.
#[telos_native_macros::primitive(Fiber, "isDone")]
pub fn fiber_is_done(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fiber_ref = expect_fiber(vm, receiver)?;
    let status = vm.heap.fiber(fiber_ref).status;
    Ok(Value::bool(matches!(status, FiberStatus::Done | FiberStatus::Failed)))
}

/// Signature: `Fiber#isRoot` — `true` if the receiver is the root fiber.
///
/// This is the *predicate form* of [`fiber_yield`]'s first refusal: a root
/// fiber cannot yield, because there is nowhere to yield to. Exposing it as a
/// getter lets `.telos` code ask the question **before** attempting a switch.
///
/// That distinction is the whole reason this primitive exists. `Future#await`
/// (`core/core.telos`) previously discovered its own root-ness by wrapping a
/// `Fiber.yield` in `{ … }.attempt()` and inspecting the failure — but
/// `.attempt()` is itself two nested native re-entrant frames (`block_on` +
/// `block_call`, each bumping `native_reentry_depth`), so the
/// probe tripped the restricted-yield guard it was probing for and `await`
/// could never suspend any fiber at all ([E004]). Attempt-and-inspect cannot
/// work when the attempt changes the answer; a predicate can.
///
/// Like `isDone`/`error`, a pure read with no scheduler or suspension
/// dependency — callable from anywhere, including under a native re-entrant
/// frame ([U-FIBER-REFLECT]).
///
/// [U-FIBER-REFLECT]: ../../../docs/forge/units/U-SCHED-FIBER/U-FIBER-REFLECT/plan.md
/// [E004]: ../../../docs/errors/E004-await-cannot-suspend.md
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `receiver` is not a `Fiber`.
#[telos_native_macros::primitive(Fiber, "isRoot")]
pub fn fiber_is_root(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fiber_ref = expect_fiber(vm, receiver)?;
    Ok(Value::bool(vm.heap.fiber(fiber_ref).is_root))
}

/// Signature: `Fiber#error` — the captured `AnyError` as `Option`, if the
/// receiver is `Failed`; `None` otherwise (including `Done`, where
/// [`crate::heap::FiberObject::result`] holds the return value, not an
/// `Error`) ([U-FIBER-REFLECT]).
///
/// [U-FIBER-REFLECT]: ../../../docs/forge/units/U-SCHED-FIBER/U-FIBER-REFLECT/plan.md
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `receiver` is not a `Fiber`.
#[telos_native_macros::primitive(Fiber, "error")]
pub fn fiber_error(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fiber_ref = expect_fiber(vm, receiver)?;
    let fiber = vm.heap.fiber(fiber_ref);
    if fiber.status == FiberStatus::Failed {
        // Keep the raw result for Fiber.try. Project the same payload using
        // the checked opening used by the bytecode and by Raised.witnessed.
        let value = fiber.result;
        let error = vm
            .try_pack_runtime_existential(value, &telos_semantic::core_surface::registered_error_trait())?
            .ok_or_else(|| RuntimeError::Type {
                expected: "AnyError",
                found: value.type_name(),
            })?;
        Ok(crate::primitive::option::wrap_some(vm, error)?)
    } else {
        Ok(vm.none_value())
    }
}

/// Materialize a handle only when the terminal failure is observed.
#[telos_native_macros::primitive(Fiber, "failureOccurrence", visibility = internal)]
pub fn fiber_failure_occurrence(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fiber = expect_fiber(vm, receiver)?;
    let occurrence = vm.heap.fiber(fiber).occurrence.clone();
    crate::primitive::error::wrap_occurrence(vm, occurrence)
}

/// Internal durable completion binding. The observer is retained by the
/// Fiber until terminal handoff, so it remains connected across scheduler
/// parks and resumer changes.
#[telos_native_macros::primitive(Fiber, "onComplete(_)", visibility = internal)]
pub fn fiber_on_complete(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let fiber_ref = expect_fiber(vm, receiver)?;
    let observer = args.first().copied().ok_or(RuntimeError::Type {
        expected: "Function",
        found: "missing",
    })?;
    let observer_ref = observer
        .as_obj()
        .filter(|id| matches!(vm.heap.get(*id), Object::Block(_) | Object::Closure(_)))
        .ok_or_else(|| RuntimeError::Type {
            expected: "Function",
            found: observer.type_name(),
        })?;
    let fiber = vm.heap.fiber(fiber_ref);
    if matches!(fiber.status, FiberStatus::Done | FiberStatus::Failed) {
        return Err(RuntimeError::NotAllowed("cannot attach an observer to a finished fiber".to_string()).into());
    }
    if fiber.completion_observer.is_some() {
        return Err(RuntimeError::NotAllowed("fiber already has a completion observer".to_string()).into());
    }
    vm.heap.fiber_mut(fiber_ref).completion_observer = Some(observer_ref);
    Ok(*receiver)
}

/// Internal terminal-result access for a durable completion observer.
#[telos_native_macros::primitive(Fiber, "terminalValue", visibility = internal)]
pub fn fiber_terminal_value(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fiber_ref = expect_fiber(vm, receiver)?;
    let fiber = vm.heap.fiber(fiber_ref);
    if !matches!(fiber.status, FiberStatus::Done | FiberStatus::Failed) {
        return Err(RuntimeError::NotAllowed("fiber has not completed".to_string()).into());
    }
    Ok(fiber.result)
}

/// Signature: `Fiber::abort(_)` — raises `args[0]` at the fiber floor, caught
/// by `VM::run_until`'s fiber-floor capture exactly like any other raise.
///
/// # Errors
///
/// Returns [`RuntimeError::NotAllowed`] if the current fiber is the root — the
/// root fiber has nowhere to propagate a fiber-floor
/// capture to, so aborting it is illegal (spec §2 rule 7, §6). Otherwise
/// returns [`RuntimeError::Raise`] wrapping `args[0]`.
#[telos_native_macros::primitive(Fiber, "abort(_)", side = class)]
pub fn fiber_abort(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let me = vm.current;
    if vm.heap.fiber(me).is_root {
        return Err(RuntimeError::NotAllowed("cannot abort the root fiber".to_string()).into());
    }
    let error = vm.unwrap_existential(args[0]);
    let rendered = error.to_string(vm);
    Err(RuntimeError::Raise {
        error,
        rendered,
        traceback: None,
        help: None,
    }
    .into())
}

/// Signature: `Fiber#call`/`call(with)` — resumes the receiver fiber, re-raising
/// an uncaught failure into the consumer ([`FiberConsumerMode::Call`]).
#[telos_native_macros::primitive(Fiber, "call()")]
pub fn fiber_call(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    fiber_resume(vm, receiver, args, FiberConsumerMode::Call, None)
}

#[telos_native_macros::primitive(Fiber, "call(with)")]
pub fn fiber_call_with_value(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    fiber_call(vm, receiver, args)
}

/// Signature: `Fiber#try`/`try(with)` — resumes the receiver fiber, capturing an
/// uncaught failure as the delivered `Error` value ([`FiberConsumerMode::Try`]).
#[telos_native_macros::primitive(Fiber, "try()")]
pub fn fiber_try(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    fiber_resume(vm, receiver, args, FiberConsumerMode::Try, None)
}

#[telos_native_macros::primitive(Fiber, "try(with)")]
pub fn fiber_try_with_value(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    fiber_try(vm, receiver, args)
}

/// Internal scheduler-owned resume. Unlike public `call`/`try`, the receiver
/// must already be reserved in `FiberStatus::Queued` by VM queue admission.
#[telos_native_macros::primitive(Fiber, "resumeScheduled()", visibility = internal)]
pub fn fiber_resume_scheduled(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    if vm.native_reentry_depth != 0 {
        return Err(cannot_resume_across_native_frame(vm));
    }
    let callee_ref = expect_fiber(vm, receiver)?;
    if vm.heap.fiber(callee_ref).status != FiberStatus::Queued {
        return Err(RuntimeError::NotAllowed("fiber was not admitted to the scheduler".to_string()).into());
    }
    let caller_ref = vm.current;
    let receiver_idx = vm.stack.len().saturating_sub(1);
    vm.heap.fiber_mut(caller_ref).resume_slot = receiver_idx;
    vm.heap.fiber_mut(caller_ref).status = FiberStatus::BlockedOnChild;
    store_live_into(vm, caller_ref);
    vm.scheduler_drivers.push(caller_ref);

    vm.resume_queued_fiber(callee_ref)?;
    Ok(Value::nil())
}

/// Internal Future parking preparation. This validates every condition that
/// could reject a switch before the Future records a waiter, then advances the
/// fiber-local wake generation. The generation is intentionally returned to
/// Telos so the matching Future owns the eventual wake authority.
#[telos_native_macros::primitive(Fiber, "preparePark()", visibility = internal)]
pub fn fiber_prepare_park(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fiber_ref = expect_fiber(vm, receiver)?;
    if fiber_ref != vm.current {
        return Err(RuntimeError::NotAllowed("fiber park receiver is not current".to_string()).into());
    }
    let fiber = vm.heap.fiber(fiber_ref);
    if fiber.is_root {
        return Err(RuntimeError::NotAllowed("cannot park the root fiber".to_string()).into());
    }
    if fiber.status != FiberStatus::Running {
        return Err(RuntimeError::NotAllowed("fiber is not running".to_string()).into());
    }
    if vm.native_reentry_depth != fiber.floor_depth {
        return Err(cannot_yield_across_native_frame(vm));
    }
    let generation = fiber
        .park_generation
        .checked_add(1)
        .ok_or_else(|| RuntimeError::Internal("fiber park generation exhausted".to_string()))?;
    vm.heap.fiber_mut(fiber_ref).park_generation = generation;
    Ok(Value::int(generation))
}

/// Relinquish the current scheduled turn without allocating a helper
/// fiber, timer or Future. A manual yield belongs to a different consumer.
#[telos_native_macros::primitive(Fiber, "relinquish()", side = class, visibility = internal)]
pub fn fiber_relinquish(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let me = vm.current;
    let fiber = vm.heap.fiber(me);
    if fiber.is_root || fiber.status != FiberStatus::Running || fiber.consumer.is_some() {
        return Err(RuntimeError::NotAllowed("expected a scheduled fiber".to_string()).into());
    }
    if vm.native_reentry_depth != fiber.floor_depth {
        return Err(cannot_yield_across_native_frame(vm).into());
    }
    vm.heap.fiber_mut(me).resume_slot = vm.stack.len() - 1;
    vm.heap.fiber_mut(me).status = FiberStatus::Queued;
    store_live_into(vm, me);
    vm.ready_queue.push_back(me);
    if let Some(driver) = vm.scheduler_drivers.pop() {
        vm.switch_to_fiber_and_deliver(driver, vm.none_value());
        vm.switch_pending = true;
    } else {
        let next = vm.wait_for_queued_work()?.expect("the yielding fiber holds a queue reservation");
        vm.resume_queued_fiber(next)?;
    }
    Ok(Value::nil())
}

/// Internal Future park commit. A valid call changes the current fiber to
/// `Parked(generation)` and transfers execution to the next queued work or executor driver.
/// The active coroutine consumer (if any) is preserved.
#[telos_native_macros::primitive(Fiber, "park(_)", visibility = internal)]
pub fn fiber_park(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let fiber_ref = expect_fiber(vm, receiver)?;
    let generation = args.first().and_then(|value| value.as_int()).ok_or_else(|| RuntimeError::Type {
        expected: "Int",
        found: args.first().map_or("missing", Value::type_name),
    })?;
    if fiber_ref != vm.current {
        return Err(RuntimeError::NotAllowed("fiber park receiver is not current".to_string()).into());
    }
    let fiber = vm.heap.fiber(fiber_ref);
    if fiber.is_root {
        return Err(RuntimeError::NotAllowed("cannot park the root fiber".to_string()).into());
    }
    if fiber.status != FiberStatus::Running {
        return Err(RuntimeError::NotAllowed("fiber is not running".to_string()).into());
    }
    if fiber.park_generation != generation {
        return Err(RuntimeError::NotAllowed("fiber park generation is stale".to_string()).into());
    }
    if vm.native_reentry_depth != fiber.floor_depth {
        return Err(cannot_yield_across_native_frame(vm).into());
    }

    let receiver_idx = vm.stack.len() - 1 - args.len();
    vm.heap.fiber_mut(fiber_ref).resume_slot = receiver_idx;
    vm.heap.fiber_mut(fiber_ref).status = FiberStatus::Parked(generation);
    store_live_into(vm, fiber_ref);

    // A scheduled turn stops at a park. Only the implicit host pump may
    // choose work here, and a manual coroutine retains its consumer.
    if let Some(driver) = vm.scheduler_drivers.pop() {
        vm.switch_to_fiber_and_deliver(driver, vm.none_value());
        vm.switch_pending = true;
        return Ok(Value::nil());
    }

    if let Some(next) = vm.wait_for_queued_work()? {
        vm.resume_queued_fiber(next)?;
        return Ok(Value::nil());
    }

    if let Some(leaf) = vm.find_root_blocking_parked_leaf() {
        vm.restore_quiescent_wait(leaf);
    } else {
        // The root already returned and this is the last detached turn.
        // Do not mistake an empty live stack for its terminal result.
        let root = vm.root_fiber;
        load_live_from(vm, root);
        vm.current = root;
    }
    vm.switch_pending = true;
    Ok(Value::nil())
}

/// Redeems a private continuation. Both arguments belong to the primitive
/// call window. Only the signal crosses a suspended call, never the ticket.
#[telos_native_macros::primitive(Fiber, "driveExecution(_,_)", visibility = internal)]
pub fn fiber_drive_execution(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let generation = args[0].as_int().ok_or_else(|| RuntimeError::NotAllowed("invalid continuation".to_string()))?;
    fiber_resume(vm, receiver, args, FiberConsumerMode::Try, Some(generation))
}

/// The argument slice belongs to the current primitive call. No intermediate
/// vector or cloned parameter layout is needed for a fixed-arity entry.
pub(crate) struct FiberEntry<'a> {
    receiver: Value,
    frame: crate::frame::CallFrame,
    fixed: &'a [Value],
    rest: Option<Value>,
}

impl<'a> FiberEntry<'a> {
    /// Bind before switching. An arity or pack error must leave the owner,
    /// stack, and continuation generation intact.
    pub(crate) fn prepare(vm: &mut VM, entry: ObjRef, args: &'a [Value], signature: &'static str) -> PhResult<Self> {
        let receiver = Value::obj(entry);
        let (closure_id, home) = crate::primitive::block::resolve_callable(vm, &receiver)?;
        let closure = vm.heap.closure(closure_id);
        let shape = &closure.callable.parameter_shape;
        if !shape.accepts(&ArgumentShape::positional(args.len())) {
            return Err(RuntimeError::Arity {
                signature,
                expected: shape.fixed_positionals,
                found: args.len(),
            }
            .into());
        }
        let count = shape.fixed_positionals;
        let positional_rest = matches!(shape.rest, Some(RestKind::Positional));
        let foreign_guard = closure.foreign_receiver_guard;
        let rest = if positional_rest {
            Some(vm.capture_positional_rest_pack(&args[count..])?)
        } else {
            None
        };
        let mut frame = vm.new_call_frame(closure_id, CallContext::Instance { instance: entry }, 0, 0, None);
        frame.home_frame_token = home;
        frame.foreign_receiver_guard = foreign_guard;
        if let Object::Block(block) = vm.heap.get(entry) {
            frame.type_environment = block.type_environment;
            frame.conformance_environment = block.conformance_environment;
        }
        Ok(Self {
            receiver,
            frame,
            fixed: &args[..count],
            rest,
        })
    }

    pub(crate) fn install(self, vm: &mut VM) -> PhResult<()> {
        debug_assert!(vm.stack.is_empty() && vm.frames.is_empty());
        vm.stack.push(self.receiver);
        vm.stack.extend_from_slice(self.fixed);
        if let Some(rest) = self.rest {
            vm.stack.push(rest);
        }
        vm.push_frame(self.frame)
    }
}

/// Shared engine behind [`fiber_call`]/[`fiber_try`] (ADR-0030 §3/§4).
///
/// Parks the caller, sets the callee's `consumer` to `(caller, mode)`,
/// and switches `VM::current` to the callee.
fn fiber_resume(vm: &mut VM, receiver: &Value, args: &[Value], mode: FiberConsumerMode, generation: Option<i64>) -> PhResult<Value> {
    if vm.native_reentry_depth != 0 {
        return Err(cannot_resume_across_native_frame(vm));
    }
    let callee_ref = expect_fiber(vm, receiver)?;
    let callee = vm.heap.fiber(callee_ref);
    match callee.status {
        FiberStatus::Done | FiberStatus::Failed => {
            return Err(RuntimeError::NotAllowed("cannot resume a finished fiber".to_string()).into());
        }
        FiberStatus::Running => {
            return Err(RuntimeError::NotAllowed("fiber is already running".to_string()).into());
        }
        FiberStatus::BlockedOnChild => {
            return Err(RuntimeError::NotAllowed("fiber is blocked on a child".to_string()).into());
        }
        FiberStatus::Parked(_) => {
            return Err(RuntimeError::NotAllowed("fiber is parked on a Future".to_string()).into());
        }
        FiberStatus::Queued => {
            return Err(RuntimeError::NotAllowed("fiber is queued for scheduler resume".to_string()).into());
        }
        FiberStatus::New | FiberStatus::Yielded => {}
    }

    let current = callee.execution_generation;
    let call_width = args.len();
    let (next, args) = match generation {
        Some(ticket) if ticket == current && (ticket > 0 || !callee.started) => {
            let next = ticket
                .checked_add(1)
                .ok_or_else(|| RuntimeError::NotAllowed("continuation exhausted".to_string()))?;
            (next, if ticket == 0 { &args[..0] } else { &args[1..] })
        }
        Some(_) => return Err(RuntimeError::NotAllowed("stale continuation".to_string()).into()),
        None if current != 0 => return Err(RuntimeError::NotAllowed("execution requires its continuation".to_string()).into()),
        None => (0, args),
    };

    let entry_call = if callee.started {
        None
    } else {
        let entry = callee.entry.expect("non-root fiber always has an entry");
        let signature = match mode {
            FiberConsumerMode::Call => "call",
            FiberConsumerMode::Try => "try",
        };
        Some(FiberEntry::prepare(vm, entry, args, signature)?)
    };

    let caller_ref = vm.current;
    let caller = vm.heap.fiber_mut(caller_ref);
    debug_assert_eq!(caller.status, FiberStatus::Running);
    caller.resume_slot = vm.stack.len() - 1 - call_width;
    caller.status = FiberStatus::BlockedOnChild;
    store_live_into(vm, caller_ref);

    {
        let callee = vm.heap.fiber_mut(callee_ref);
        callee.execution_generation = next;
        callee.consumer = Some(FiberConsumer { fiber: caller_ref, mode });
    }
    if let Some(entry) = entry_call {
        entry.install(vm)?;
    } else {
        let slot = load_live_from(vm, callee_ref);
        let delivered = args.first().copied().unwrap_or_else(|| vm.none_value());
        vm.stack.truncate(slot);
        vm.stack.push(delivered);
    }

    let callee = vm.heap.fiber_mut(callee_ref);
    callee.started = true;
    callee.status = FiberStatus::Running;
    callee.floor_depth = vm.native_reentry_depth;
    crate::vm_counter!(vm, frame.fiber_switches);
    vm.current = callee_ref;
    vm.switch_pending = true;
    Ok(Value::nil())
}

/// Signature: `Fiber::yield`/`yield(_)` — suspends the current fiber and
/// hands control back to its consumer, delivering `args[0]` (or `None`) as the
/// consumer's `call`/`try` result.
///
/// # Errors
///
/// Returns [`RuntimeError::NotAllowed`] if the current fiber is the root,
/// or if it has no active coroutine consumer, or if its consumer is not blocked on this child.
#[telos_native_macros::primitive(Fiber, "yield()", side = class)]
pub fn fiber_yield(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if vm.heap.fiber(vm.current).execution_generation != 0 {
        return Err(RuntimeError::NotAllowed("use Execution.suspend() inside a driven execution".to_string()).into());
    }
    yield_to_consumer(vm, args)
}

#[telos_native_macros::primitive(Fiber, "suspendExecution()", side = class, visibility = internal)]
pub fn fiber_suspend_execution(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if vm.heap.fiber(vm.current).execution_generation == 0 {
        return Err(RuntimeError::NotAllowed("no active execution".to_string()).into());
    }
    yield_to_consumer(vm, args)
}

fn yield_to_consumer(vm: &mut VM, args: &[Value]) -> PhResult<Value> {
    let me = vm.current;
    let fiber = vm.heap.fiber(me);
    if fiber.is_root {
        return Err(RuntimeError::NotAllowed("cannot yield the root fiber".to_string()).into());
    }
    let Some(consumer) = fiber.consumer else {
        return Err(RuntimeError::NotAllowed("scheduled fiber cannot yield without a coroutine consumer".to_string()).into());
    };
    let resumer = consumer.fiber;
    if vm.heap.fiber(resumer).status != FiberStatus::BlockedOnChild {
        return Err(RuntimeError::NotAllowed("fiber resumer is not blocked on this child".to_string()).into());
    };
    if vm.native_reentry_depth != fiber.floor_depth {
        return Err(cannot_yield_across_native_frame(vm));
    }

    let receiver_idx = vm.stack.len() - 1 - args.len();
    let value = args.first().copied().unwrap_or_else(|| vm.none_value());

    if vm.trace_fibers {
        let fiber_seq = vm.heap.fiber(me).seq;
        let mut file_str = String::new();
        let mut line = 0;
        if let Some(top) = vm.frames.last() {
            let closure = vm.heap.closure(top.closure);
            let module = vm.heap.module(closure.module);
            let span_index = top.ip.saturating_sub(1);
            line = closure
                .callable
                .chunk
                .line_at(span_index, module.source_at(closure.callable.chunk.source_id).map_or("", |s| s.as_str()));
            file_str = vm.resolve_symbol(module.name_sym).to_string();
        }
        let val_str = value.to_string(vm);

        if vm.trace_format_json {
            let mut escaped_val = String::new();
            for ch in val_str.chars() {
                match ch {
                    '"' => escaped_val.push_str("\\\""),
                    '\\' => escaped_val.push_str("\\\\"),
                    c => escaped_val.push(c),
                }
            }
            tracing::debug!(
                target: "fibers",
                "{{\"ev\":\"yield\",\"fiber\":{},\"at\":{{\"file\":\"{}.telos\",\"line\":{}}},\"value\":\"{}\"}}",
                fiber_seq, file_str, line, escaped_val
            );
        } else {
            tracing::debug!(
                target: "fibers",
                "[fiber] yield   #{} @ {}.telos:{}  value={}",
                fiber_seq, file_str, line, val_str
            );
        }
    }

    let fiber = vm.heap.fiber_mut(me);
    fiber.consumer = None;
    fiber.resume_slot = receiver_idx;
    fiber.status = FiberStatus::Yielded;
    store_live_into(vm, me);

    vm.switch_to_fiber_and_deliver(resumer, value);
    vm.switch_pending = true;
    Ok(Value::nil())
}

#[telos_native_macros::primitive(Fiber, "yield(_)", side = class)]
pub fn fiber_yield_with_value(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    fiber_yield(vm, receiver, args)
}

#[cfg(test)]
mod tests {
    use super::SpawnLine;
    use std::sync::Arc;

    #[test]
    fn spawn_lines_follow_the_instruction_and_source_cell_without_retaining_text() {
        let mut site = SpawnLine::default();
        let first = Arc::new("x\ny\nz".to_string());
        let next = Arc::new("abcd\nz".to_string());
        assert_eq!(site.resolve(&first, 2), 2);
        assert_eq!(site.resolve(&first, 2), 2);
        assert_eq!(site.resolve(&first, 4), 3);
        assert_eq!(Arc::strong_count(&first), 1);
        drop(first);
        assert_eq!(site.resolve(&next, 4), 1);
        assert_eq!(site.resolve(&next, 5), 2);
        assert_eq!(site.resolve(&next, 99), 2);
    }
}
