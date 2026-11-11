//! PDR-0007 — bounded call depth and native re-entrancy.
//!
//! Before these limits existed, unbounded `.telos` recursion did not fail at all:
//! frames live in a heap `Vec`, so it grew until the OS killed the process —
//! measured at over five minutes with no diagnostic, which is strictly worse than
//! a stack overflow because there is no defined outcome to catch.

use telos_core::compiler::lib::UnitKind;
use telos_core::error::{PhError, RuntimeError, VmDriveError};
use telos_core::value::Value;
use telos_core::vm::{MAX_CALL_DEPTH, MAX_NATIVE_ACTIVATION_DEPTH, VM};

/// Runs `source` as a module and returns the outcome.
fn run(source: &str) -> Result<(), VmDriveError> {
    let mut vm = VM::new();
    let module = vm.create_module("main", "<test>");
    let closure = vm.compile_closure_as(module, source, UnitKind::File)?;
    vm.run_in_module(module, closure)
}

/// Asserts the error is a `DepthExceeded` naming `what`, with the ceiling `limit`.
fn assert_depth_exceeded(err: VmDriveError, what: &str, limit: usize) {
    match err {
        VmDriveError::Guest(PhError::Runtime(RuntimeError::DepthExceeded {
            what: got_what,
            limit: got_limit,
        })) => {
            assert_eq!(got_what, what, "wrong counter tripped");
            assert_eq!(got_limit, limit, "message must name the actual ceiling");
        }
        other => panic!("expected DepthExceeded, got {other:?}"),
    }
}

#[test]
fn ph_call_depth_is_bounded() {
    // Unbounded `.telos` recursion: the case that used to hang.
    let err = run("class Boom {\n\ninit Self() {}\n  go(_ n: Int) -> Unit { return self.go(n + 1) }\n}\nBoom().go(0)\n")
        .expect_err("infinite recursion must fail, not hang");
    assert_depth_exceeded(err, "call depth", MAX_CALL_DEPTH);
}

#[test]
fn native_reentry_is_bounded() {
    // Retained native callback surfaces (such as Map/Set hashing/equality probing)
    // use synchronous host re-entry. Nesting that probe recursively
    // must trip the native re-entry ceiling, not the ordinary frame ceiling.
    let source = "class Probe {\n\ninit Self() {}\n  hash -> Int {\n    let s = Set()\n    s.add(Probe())\n    1\n  }\n}\nlet s = Set()\ns.add(Probe())\n";
    let err = run(source).expect_err("unbounded native re-entrancy must fail");
    assert_depth_exceeded(err, "native activation depth", MAX_NATIVE_ACTIVATION_DEPTH);
}

#[test]
fn dnu_chain_trips_the_ph_counter_not_the_native_one() {
    // A `doesNotUnderstand` chain looks like it should be native re-entrancy, but
    // it pushes ordinary `.telos` frames and trips the call-depth ceiling instead.
    // Pinning this stops someone "fixing" the native counter to catch a case that
    // was never on its path.
    let err = run("class Deep {\n\ninit Self() {}\n  doesNotUnderstand(_ msg: Dynamic) -> Dynamic { return self.alsoMissing() }\n}\nDeep().missing()\n")
        .expect_err("a runaway dNU chain must fail");
    assert_depth_exceeded(err, "call depth", MAX_CALL_DEPTH);
}

#[test]
fn depth_error_is_an_ordinary_catchable_raise() {
    // PDR-0007 §2 — it must be catchable, so ADR-0008's terminating unwind applies
    // and `ensure` still runs.
    //
    // This nearly did not hold. `Block#on` ran its `isA` probe — a full dynamic
    // send needing a frame of its own — *before* unwinding the failed block's
    // frames, so at the call-depth ceiling the handler could never get a frame and
    // the depth error escaped uncatchable. The unwind now happens first.
    let mut vm = VM::new();
    let module = vm.create_module("main", "<test>");
    let source = "class Boom {\n\ninit Self() {}\n  go(_ n: Int) -> Unit { return self.go(n + 1) }\n}\n\
                  let caught = false\n\
                  try {\n  Boom().go(0)\n} catch e {\n  caught = true\n}\n";
    let closure = vm.compile_closure_as(module, source, UnitKind::File).expect("compiles");
    vm.run_in_module(module, closure).expect("the depth error must be caught, not propagate");

    let caught_sym = vm.get_or_intern("caught");
    let module_obj = vm.heap.module(module);
    let slot = module_obj.slot_of(caught_sym).expect("`caught` must be bound");
    assert_eq!(module_obj.globals[slot], Value::bool(true), "the handler must have run");
}

#[test]
fn traceback_survives_a_frame_that_executed_nothing() {
    // Regression guard for the traceback walk at native re-entry depth.
    let source = "class Probe {\n\ninit Self() {}\n  hash -> Int {\n    let s = Set()\n    s.add(Probe())\n    1\n  }\n}\nlet s = Set()\ns.add(Probe())\n";
    let err = run(source).expect_err("must raise");
    // Reaching this line at all means the traceback walk did not panic.
    assert_depth_exceeded(err, "native activation depth", MAX_NATIVE_ACTIVATION_DEPTH);
}
