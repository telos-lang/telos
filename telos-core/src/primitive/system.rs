//! Native primitives on `System`.

use crate::error::{PhResult, RuntimeError};
use crate::primitive::int::expect_int_big;
use crate::primitive::option::wrap_some;
use crate::reactor::ReactorSource;
use crate::value::Value;
use crate::vm::VM;
use num_traits::{Signed, ToPrimitive};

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
    vm.reactor.try_register_timer(future_ref, duration).ok_or(RuntimeError::Type {
        expected: "representable timer deadline",
        found: "out-of-range Duration",
    })?;
    Ok(future)
}

/// Assign a weak diagnostic identity without invoking equality, hashing or
/// rendering on the guest object. Immediates have no object lifetime.
#[telos_native_macros::primitive(System, "observationId(_)", side = class, visibility = internal)]
pub fn system_observation_id(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let Some(target) = args.first().and_then(Value::gc_obj_ref) else {
        return Ok(Value::int(0));
    };
    Ok(Value::int(vm.observation_id(target)?))
}

/// Snapshot records contain only integer data. Nothing here drives the
/// reactor or performs a guest send, even for a deadline beyond i64 nanos.
#[telos_native_macros::primitive(System, "externalInterests()", side = class, visibility = internal)]
pub fn system_external_interests(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let interests = vm.reactor.external_interests();
    let mut values = Vec::with_capacity(interests.len() * 4);
    for interest in interests {
        let target = vm.observation_id(interest.target)?;
        if target == 0 {
            continue;
        }
        let kind = match interest.source {
            ReactorSource::Timer => 1,
            ReactorSource::Worker => 2,
            ReactorSource::Pollable => 3,
        };
        let remaining = match interest.remaining {
            None => Value::int(-1),
            Some(delay) => match i64::try_from(delay.as_nanos()) {
                Ok(nanos) => Value::int(nanos),
                Err(_) => crate::value::normalize_bigint(delay.as_nanos().into(), &mut vm.heap),
            },
        };
        values.extend([Value::int(interest.registration_id), Value::int(target), Value::int(kind), remaining]);
    }
    Ok(Value::obj(vm.heap.alloc_list(values)))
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

/// Signature: `System.class::args` — returns program arguments supplied by the
/// embedding host as a fresh `List<String>` using lossy UTF-8 conversion.
#[telos_native_macros::primitive(
    System,
    "args",
    params = [],
    returns = "List<String>",
    types = "() -> List<String>",
    side = class
)]
pub fn system_args(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let owned: Vec<String> = vm.program_args().iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
    let values = owned.into_iter().map(|s| vm.alloc_string_value(s)).collect();
    Ok(Value::obj(vm.heap.alloc_list(values)))
}

/// Encodes Windows wide argv code units into exact UTF-16LE bytes.
///
/// Losslessly preserves all UTF-16 code units including unpaired surrogates,
/// independent of Rust's undocumented internal `OsString` representation.
pub fn encode_windows_arg_bytes(wide: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(wide.len().saturating_mul(2));
    for unit in wide {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

/// Signature: `System.class::argsBytes` — returns exact program arguments
/// supplied by the embedding host as a fresh `List<Bytes>`.
///
/// Unix: raw OS bytes (`OsStrExt::as_bytes()`).
/// Windows: UTF-16LE code units (`encode_windows_arg_bytes`).
#[telos_native_macros::primitive(
    System,
    "argsBytes",
    params = [],
    returns = "List<Bytes>",
    types = "() -> List<Bytes>",
    side = class
)]
pub fn system_args_bytes(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    #[cfg(unix)]
    let owned: Vec<Vec<u8>> = {
        use std::os::unix::ffi::OsStrExt;
        vm.program_args().iter().map(|arg| arg.as_bytes().to_vec()).collect()
    };
    #[cfg(windows)]
    let owned: Vec<Vec<u8>> = {
        use std::os::windows::ffi::OsStrExt;
        vm.program_args()
            .iter()
            .map(|arg| {
                let wide: Vec<u16> = arg.encode_wide().collect();
                encode_windows_arg_bytes(&wide)
            })
            .collect()
    };
    #[cfg(not(any(unix, windows)))]
    let owned: Vec<Vec<u8>> = {
        return Err(RuntimeError::NotAllowed("System.argsBytes exact byte ABI is not specified on this platform".to_string()).into());
    };
    let values = owned
        .into_iter()
        .map(|octets| Value::obj(vm.heap.alloc_bytes(crate::heap::BytesObject::from_vec(octets))))
        .collect();
    Ok(Value::obj(vm.heap.alloc_list(values)))
}

/// Signature: `System.class::env(_)` — reads a variable from this VM's
/// immutable launch environment snapshot, or `None` when absent.
#[telos_native_macros::primitive(
    System,
    "env(_)",
    params = [String],
    returns = "Option<String>",
    types = "(String) -> Option<String>",
    side = class
)]
pub fn system_env(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let found = {
        let name = crate::primitive::expect_str(&vm.heap, &args[0])?;
        vm.env_var(name).map(|value| value.to_string_lossy().into_owned())
    };
    match found {
        Some(value) => {
            let text = vm.alloc_string_value(value);
            Ok(wrap_some(vm, text)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Signature: `System.class::exit(_)` — validates an integral status in
/// `0..=255`, then transitions the VM into controlled non-catchable exit and
/// runs runtime shutdown owners once. Never calls `std::process::exit`.
#[telos_native_macros::primitive(
    System,
    "exit(_)",
    params = [Int],
    returns = Never,
    types = "(Int) -> Never",
    side = class,
    flow = never
)]
pub fn system_exit(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let code_big = expect_int_big(
        args.first().ok_or(RuntimeError::Type {
            expected: "Int",
            found: "missing",
        })?,
        vm,
    )?;
    let code = code_big.to_u8().ok_or(RuntimeError::Type {
        expected: "Int in 0..=255",
        found: "out-of-range Int",
    })?;
    vm.enter_exit(crate::error::VmExitStatus::new(code));
    Ok(vm.unit_value())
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

/// Retire the private timer of a settled timeout without touching its source.
#[telos_native_macros::primitive(System, "cancelTimer(_)", side = class, visibility = internal)]
pub fn system_cancel_timer(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(Value::bool(args[0].as_obj().is_some_and(|target| vm.reactor.cancel_timer_for(target))))
}

/// Deliver exactly one available external event without claiming a scheduled
/// reservation. An unrelated runnable cannot keep an idle driver spinning.
#[telos_native_macros::primitive(System, "deliverEvent()", side = class, visibility = internal)]
pub fn system_deliver_event(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if vm.native_reentry_depth != 0 {
        return Err(RuntimeError::NotAllowed("cannot drive the scheduler across a native frame".to_string()).into());
    }
    Ok(Value::bool(vm.deliver_events(1)? != 0))
}

/// Execute one policy decision behind the same suspension boundary as other
/// native callbacks. An attempted transfer is refused before a queue claim.
#[telos_native_macros::primitive(System, "withoutSuspension(_)", side = class, visibility = internal)]
pub fn system_without_suspension(vm: &mut VM, _receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    crate::primitive::block::block_call(vm, &args[0], &[])
}

/// Poll once without consuming a ready turn. A short wait may return with
/// live registrations even when no delivery has been made yet.
#[telos_native_macros::primitive(System, "serviceEvents(_)", side = class, visibility = internal)]
pub fn system_service_events(vm: &mut VM, _receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let wait = args[0].as_bool().ok_or(RuntimeError::Type {
        expected: "Bool",
        found: args[0].type_name(),
    })?;
    if vm.native_reentry_depth != 0 {
        return Err(RuntimeError::NotAllowed("cannot drive the scheduler across a native frame".to_string()).into());
    }
    Ok(Value::bool(vm.service_events(wait)?))
}

/// Internal scheduler dequeue. The `Queued` reservation remains owned by the
/// scheduler until the scheduler resume primitive consumes it.
#[telos_native_macros::primitive(System, "nextScheduled", side = class, visibility = internal)]
pub fn system_next_scheduled_internal(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    // Reject a nested drive before removing the reservation from its queue.
    if vm.native_reentry_depth != 0 {
        return Err(RuntimeError::NotAllowed("cannot drive the scheduler across a native frame".to_string()).into());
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

#[cfg(test)]
mod tests {
    use super::{ReactorSource, VM, Value, encode_windows_arg_bytes, system_external_interests, system_observation_id};
    use std::time::Duration;

    fn observation(vm: &mut VM, value: Value) -> i64 {
        system_observation_id(vm, &Value::int(0), &[value]).unwrap().as_int().unwrap()
    }

    fn interests(vm: &mut VM) -> (crate::heap::ObjRef, Vec<i64>) {
        let list = system_external_interests(vm, &Value::int(0), &[]).unwrap().as_obj().unwrap();
        let records = vm.heap.list(list).elements().iter().map(|v| v.as_int().unwrap()).collect();
        (list, records)
    }

    #[test]
    fn observation_identity_is_weak_and_never_reassigned_after_collection() {
        let mut vm = VM::new_kernel();
        assert_eq!(observation(&mut vm, Value::int(42)), 0);
        let target = vm.heap.alloc_list(Vec::new());
        let original = observation(&mut vm, Value::obj(target));
        assert!(original > 0);
        let mark = vm.temp_root_depth();
        vm.push_temp_root(Value::obj(target));
        vm.force_gc();
        assert_eq!(observation(&mut vm, Value::obj(target)), original);
        vm.truncate_temp_roots(mark);
        vm.force_gc();
        assert!(vm.heap.try_get(target).is_none());
        assert!(!vm.observation_ids.contains_key(&target));
        let replacement = vm.heap.alloc_list(Vec::new());
        assert_ne!(replacement, target);
        assert!(observation(&mut vm, Value::obj(replacement)) > original);
        assert_eq!(observation(&mut vm, Value::obj(target)), 0);
    }

    #[test]
    fn external_interests_are_fresh_plain_data_and_do_not_dispatch_or_retain_targets() {
        let mut vm = VM::new_kernel();
        let target = vm.heap.alloc_list(Vec::new());
        let id = observation(&mut vm, Value::obj(target));
        let timer = vm.reactor.register_timer(target, Duration::ZERO);
        let worker = vm.reactor.registry.allocate(target, ReactorSource::Worker);
        let pollable = vm.reactor.registry.allocate(target, ReactorSource::Pollable);
        let (first, rows) = interests(&mut vm);
        let (second, again) = interests(&mut vm);
        assert_ne!(first, second);
        assert_eq!(rows, again);
        assert_eq!(rows.len(), 12);
        assert!(0 < rows[0] && rows[0] < rows[4] && rows[4] < rows[8]);
        assert_eq!(rows[1..4], [id, 1, 0]);
        assert_eq!(rows[5..8], [id, 2, -1]);
        assert_eq!(rows[9..12], [id, 3, -1]);
        assert_eq!(vm.reactor.active_count(), 3);
        assert!(vm.reactor.registry.cancel(timer));
        assert!(vm.reactor.registry.cancel(worker));
        assert!(vm.reactor.registry.cancel(pollable));
        vm.push_temp_root(Value::obj(first));
        vm.force_gc();
        assert!(vm.heap.try_get(target).is_none());
        assert_eq!(vm.heap.list(first).len(), 12);
        assert!(interests(&mut vm).1.is_empty());
    }

    #[test]
    fn windows_utf16le_encoder_preserves_ascii_unicode_and_unpaired_surrogates() {
        assert_eq!(encode_windows_arg_bytes(&[]), Vec::<u8>::new());
        // "A" + unpaired high surrogate 0xD800 + "z"
        let wide = [0x0041u16, 0xD800u16, 0x007Au16];
        assert_eq!(encode_windows_arg_bytes(&wide), vec![0x41, 0x00, 0x00, 0xD8, 0x7A, 0x00]);
    }
}
