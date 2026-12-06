//! Native primitives on `System`.

use crate::error::{PhResult, RuntimeError};
use crate::primitive::int::expect_int_big;
use crate::primitive::option::wrap_some;
use crate::value::Value;
use crate::vm::VM;
use num_traits::{Signed, ToPrimitive};

/// Signature: `System.class::print(_)` — prints its arguments, then a newline,
/// and returns the canonical `Unit` value.
#[telos_native_macros::primitive(
    System,
    "print(_)",
    params = [Any],
    returns = "()",
    types = "(Any) -> ()",
    side = class
)]
pub fn system_class_print(vm: &mut VM, _receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    for arg in args {
        let text = arg.to_display_string(vm)?;
        vm.write_output(text.as_bytes())?;
    }
    vm.write_output(b"\n")?;
    vm.flush_output()?;
    Ok(vm.unit_value())
}

/// Signature: `System.class::call()` — always an error; `System` is not instantiable.
#[telos_native_macros::primitive(
    System,
    "call()",
    params = [],
    returns = Never,
    types = "() -> Never",
    side = class,
    flow = never
)]
pub fn system_class_new(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(RuntimeError::NotAllowed("System instances cannot be created".to_string()).into())
}

/// Signature: `System::schedule(_)` — wraps `args[0]` (a `Function`) as a
#[telos_native_macros::primitive(
    System,
    "schedule(_)",
    params = [Object],
    returns = Fiber,
    types = "(Object) -> Fiber",
    side = class
)]
pub fn system_schedule(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let fiber_ref = if let Some(id) = args[0].as_obj() {
        if matches!(vm.heap.get(id), crate::heap::Object::Fiber(_)) {
            id
        } else {
            crate::primitive::fiber::new_fiber_ref(vm, args[0])?
        }
    } else {
        crate::primitive::fiber::new_fiber_ref(vm, args[0])?
    };
    vm.enqueue_unowned_fiber(fiber_ref)?;
    Ok(Value::obj(fiber_ref))
}

/// Internal implementation for `System.sleep(Duration)`. The Telos wrapper
/// passes the signed nanosecond payload after validating the public type.
#[telos_native_macros::primitive(System, "sleepRaw(_)", side = class, visibility = internal)]
pub fn system_sleep(vm: &mut VM, _receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let nanos = expect_int_big(
        args.first().ok_or(RuntimeError::Type {
            expected: "Int",
            found: "missing",
        })?,
        vm,
    )?;
    if nanos.is_negative() {
        return Err(RuntimeError::Type {
            expected: "non-negative Duration",
            found: "negative Duration",
        }
        .into());
    }
    let nanos = nanos.to_u64().ok_or(RuntimeError::Type {
        expected: "Duration within runtime timer range",
        found: "out-of-range Duration",
    })?;
    let duration = std::time::Duration::from_nanos(nanos);
    let future = vm.create_pending_future()?;
    let future_ref = future.as_obj().ok_or_else(|| RuntimeError::Internal("Future must be an object".to_string()))?;
    vm.reactor.register_timer(future_ref, duration);
    Ok(future)
}

/// Signature: `System.class::hostVariable(_)` — reads a string variable the
/// embedding host (for example Archon) provided to this VM, or `None`.
#[telos_native_macros::primitive(
    System,
    "hostVariable(_)",
    params = [String],
    returns = "Option<String>",
    types = "(String) -> Option<String>",
    side = class
)]
pub fn system_host_variable(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let found = {
        let name = crate::primitive::expect_str(&vm.heap, &args[0])?;
        vm.host_variables.get(name).cloned()
    };
    match found {
        Some(value) => {
            let text = vm.alloc_string_value(value);
            Ok(wrap_some(vm, text)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Signature: `System.class::hostEmit(_,_)` — sends one structured event to the
/// embedding host's event sink. Returns `true` when delivered and `false` when
/// the host installed no sink (the caller should fall back to plain output).
#[telos_native_macros::primitive(
    System,
    "hostEmit(_,_)",
    params = [String, String],
    returns = "Bool",
    types = "(String, String) -> Bool",
    side = class
)]
pub fn system_host_emit(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let channel = crate::primitive::expect_str(&vm.heap, &args[0])?;
    let payload = crate::primitive::expect_str(&vm.heap, &args[1])?;
    match vm.host_event_sink.as_mut() {
        Some(sink) => {
            sink.emit(channel, payload);
            Ok(Value::bool(true))
        }
        None => Ok(Value::bool(false)),
    }
}

/// Internal scheduler dequeue. The `Queued` reservation remains owned by the
/// scheduler until the scheduler resume primitive consumes it.
#[telos_native_macros::primitive(System, "nextScheduled", side = class, visibility = internal)]
pub fn system_next_scheduled_internal(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    vm.drain_and_deliver_reactor_completions()?;
    if vm.ready_queue.is_empty() && vm.reactor.has_pending_progress() {
        vm.reactor_idle_wait()?;
    }
    match vm.pop_next_queued() {
        Some(fiber_ref) => Ok(wrap_some(vm, Value::obj(fiber_ref))?),
        None => Ok(vm.none_value()),
    }
}

/// Internal root-await cursor for the VM-owned unhandled scheduler-failure
/// channel. The cursor is a boundary, not a queue index; records are consumed
/// exactly once by the matching safe-boundary primitive.
#[telos_native_macros::primitive(
    System,
    "schedulerFailureCursor",
    returns = Int,
    types = "() -> Int",
    side = class,
    visibility = internal
)]
pub fn system_scheduler_failure_cursor(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let cursor =
        i64::try_from(vm.scheduler_failure_cursor()).map_err(|_| RuntimeError::Internal("scheduler failure sequence exceeded Int range".to_string()))?;
    Ok(Value::int(cursor))
}

/// Internal root-await consumption boundary. Failures produced since the
/// supplied cursor become a compact diagnostic fragment; older failures are
/// reported normally but are not attributed to the current await.
#[telos_native_macros::primitive(
    System,
    "takeUnhandledScheduledFailures(_)",
    params = [Int],
    returns = Option,
    types = "(Int) -> Option",
    side = class,
    visibility = internal
)]
pub fn system_take_unhandled_scheduled_failures(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let cursor = args.first().and_then(|value| value.as_int()).ok_or_else(|| RuntimeError::Type {
        expected: "Int",
        found: args.first().map_or("missing", Value::type_name),
    })?;
    let cursor = u64::try_from(cursor).map_err(|_| RuntimeError::Type {
        expected: "non-negative Int",
        found: "negative Int",
    })?;
    match vm.take_unhandled_scheduler_failures_since(cursor)? {
        Some(summary) => {
            let summary = vm.alloc_string_value(summary);
            Ok(wrap_some(vm, summary)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Internal `System.runScheduled` reporting boundary. It drains the pending
/// detached-failure records without propagating a guest error through the
/// scheduler caller.
#[telos_native_macros::primitive(
    System,
    "reportUnhandledScheduledFailures",
    returns = "()",
    types = "() -> ()",
    side = class,
    visibility = internal
)]
pub fn system_report_unhandled_scheduled_failures(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.report_unhandled_scheduler_failures()?;
    Ok(vm.unit_value())
}

/// Internal Future wake. Only an exact `Parked(generation)` state can be
/// admitted, so stale and duplicate waiter entries are harmless no-ops.
#[telos_native_macros::primitive(System, "wake(_,_)", side = class, visibility = internal)]
pub fn system_wake(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let fiber_ref = args
        .first()
        .and_then(Value::as_obj)
        .filter(|id| vm.heap.as_fiber(*id).is_some())
        .ok_or_else(|| RuntimeError::Type {
            expected: "Fiber",
            found: args.first().map_or("missing", Value::type_name),
        })?;
    let generation = args.get(1).and_then(|value| value.as_int()).ok_or_else(|| RuntimeError::Type {
        expected: "Int",
        found: args.get(1).map_or("missing", Value::type_name),
    })?;
    Ok(Value::bool(vm.wake_parked_fiber(fiber_ref, generation)))
}

/// Signature: `System.gc` — forces one full mark-sweep and returns `Unit`.
#[telos_native_macros::primitive(
    System,
    "gc",
    params = [],
    returns = "()",
    types = "() -> ()",
    side = class
)]
pub fn system_gc(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.force_gc();
    Ok(vm.unit_value())
}

/// Signature: `System.rawWrite(_)` — raw stdout write of an already-formed `String`.
#[telos_native_macros::primitive(
    System,
    "rawWrite(_)",
    params = [String],
    returns = "()",
    types = "(String) -> ()",
    side = class,
    visibility = internal
)]
pub fn system_raw_write(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let s = if let Some(id) = args[0].as_obj() {
        if vm.heap.as_string(id).is_some() {
            vm.heap.string(id).as_str().to_string()
        } else {
            return Err(RuntimeError::Type {
                expected: "String",
                found: args[0].type_name(),
            }
            .into());
        }
    } else {
        return Err(RuntimeError::Type {
            expected: "String",
            found: args[0].type_name(),
        }
        .into());
    };
    vm.write_output(s.as_bytes())?;
    Ok(vm.unit_value())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{PhError, VmDriveError};
    use crate::vm::{BufferedOutput, RuntimeOutput, VM};
    use std::io;

    struct FailingOutput;

    impl RuntimeOutput for FailingOutput {
        fn write(&mut self, _bytes: &[u8]) -> io::Result<()> {
            Err(io::Error::other("synthetic output failure"))
        }
    }

    #[test]
    fn raw_write_and_print_share_vm_output_sink() {
        let sink = BufferedOutput::new();
        let handle = sink.handle();
        let mut vm = VM::new_native_with_output(Box::new(sink));
        let receiver = Value::obj(vm.universe.classes.system_class);
        let raw = vm.alloc_string_value("raw".to_owned());

        system_raw_write(&mut vm, &receiver, &[raw]).expect("raw write succeeds");
        system_class_print(&mut vm, &receiver, &[Value::int(1)]).expect("print succeeds");

        assert_eq!(handle.bytes(), b"raw1\n");
    }

    #[test]
    fn output_sink_failure_returns_io_error() {
        let mut vm = VM::new_native_with_output(Box::new(FailingOutput));
        let receiver = Value::obj(vm.universe.classes.system_class);

        let error = system_class_print(&mut vm, &receiver, &[Value::int(1)]).expect_err("output failure must be returned");
        assert!(matches!(error, VmDriveError::Guest(PhError::Io(_))));
    }
}
