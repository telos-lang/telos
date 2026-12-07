use std::time::{Duration, Instant};
use telos_core::compiler::lib::UnitKind;
use telos_core::error::{VmDriveError, VmResourceTermination};
use telos_core::heap::ObjRef;
use telos_core::value::Value;
use telos_core::vm::VM;
use telos_core::vm::execution_control::{ExecutionBudget, ExecutionCancellation};

fn run_source_bounded(vm: &mut VM, module: ObjRef, src: &str, budget: ExecutionBudget, cancellation: ExecutionCancellation) -> Result<Value, VmDriveError> {
    let closure = vm.compile_closure_as_with_bindings(module, src, UnitKind::Repl, None).expect("compile cell");
    vm.set_execution_control(budget, cancellation);
    let res = vm.run_cell_quiet(module, closure);
    vm.clear_execution_control();
    res
}

#[test]
fn infinite_loop_aborts_on_step_budget_and_vm_recovers() {
    let mut vm = VM::new();
    let module = vm.create_module("bounded_step_test", "<test>");
    let res = run_source_bounded(
        &mut vm,
        module,
        "while true { }\n",
        ExecutionBudget {
            max_steps: Some(500),
            ..ExecutionBudget::default()
        },
        ExecutionCancellation::new(),
    );
    assert!(
        matches!(res, Err(VmDriveError::Resource(VmResourceTermination::StepBudgetExceeded { .. }))),
        "expected StepBudgetExceeded, got {res:?}"
    );

    let recovered = run_source_bounded(
        &mut vm,
        module,
        "40 + 2\n",
        ExecutionBudget {
            max_steps: Some(5_000),
            ..ExecutionBudget::default()
        },
        ExecutionCancellation::new(),
    )
    .expect("VM should recover cleanly after step budget termination");
    assert_eq!(recovered.as_int(), Some(42));
}

#[test]
fn pre_cancelled_token_aborts_at_safepoint() {
    let mut vm = VM::new();
    let module = vm.create_module("bounded_cancel_test", "<test>");
    let cancel = ExecutionCancellation::new();
    cancel.cancel();
    let res = run_source_bounded(&mut vm, module, "let x = 1\nx\n", ExecutionBudget::default(), cancel);
    assert!(
        matches!(res, Err(VmDriveError::Resource(VmResourceTermination::Cancelled))),
        "expected Cancelled, got {res:?}"
    );
}

#[test]
fn expired_deadline_aborts_at_exact_safepoint_and_vm_recovers() {
    let mut vm = VM::new();
    let module = vm.create_module("bounded_deadline_test", "<test>");
    let res = run_source_bounded(
        &mut vm,
        module,
        "let x = 1\nx\n",
        ExecutionBudget {
            deadline: Some(Instant::now() - Duration::from_millis(1)),
            ..ExecutionBudget::default()
        },
        ExecutionCancellation::new(),
    );
    assert!(
        matches!(res, Err(VmDriveError::Resource(VmResourceTermination::DeadlineExceeded))),
        "expected DeadlineExceeded, got {res:?}"
    );

    let recovered = run_source_bounded(
        &mut vm,
        module,
        "40 + 2\n",
        ExecutionBudget {
            max_steps: Some(5_000),
            ..ExecutionBudget::default()
        },
        ExecutionCancellation::new(),
    )
    .expect("VM should recover cleanly after deadline termination");
    assert_eq!(recovered.as_int(), Some(42));
}

#[test]
#[cfg(feature = "runtime-counters")]
fn deadline_counter_tracks_actual_clock_reads() {
    let mut vm = VM::new();
    let module = vm.create_module("deadline_counter_test", "<test>");
    let closure = vm
        .compile_closure_as_with_bindings(module, "40 + 2\n", UnitKind::Repl, None)
        .expect("compile cell");

    vm.runtime_counters.reset();
    vm.set_execution_control(
        ExecutionBudget {
            max_steps: Some(0),
            deadline: Some(Instant::now() + Duration::from_secs(60)),
            ..ExecutionBudget::default()
        },
        ExecutionCancellation::new(),
    );
    let step_result = vm.run_cell_quiet(module, closure);
    vm.clear_execution_control();
    assert!(matches!(
        step_result,
        Err(VmDriveError::Resource(VmResourceTermination::StepBudgetExceeded { .. }))
    ));
    assert_eq!(vm.runtime_counters.safepoint.deadline_checks, 0);

    let closure = vm
        .compile_closure_as_with_bindings(module, "40 + 2\n", UnitKind::Repl, None)
        .expect("compile cell");
    vm.runtime_counters.reset();
    vm.set_execution_control(
        ExecutionBudget {
            deadline: Some(Instant::now() - Duration::from_millis(1)),
            ..ExecutionBudget::default()
        },
        ExecutionCancellation::new(),
    );
    let deadline_result = vm.run_cell_quiet(module, closure);
    vm.clear_execution_control();
    assert!(matches!(deadline_result, Err(VmDriveError::Resource(VmResourceTermination::DeadlineExceeded))));
    assert_eq!(vm.runtime_counters.safepoint.deadline_checks, 1);
}

#[test]
fn allocation_loop_aborts_on_allocation_budget() {
    let mut vm = VM::new();
    let module = vm.create_module("bounded_alloc_test", "<test>");
    let res = run_source_bounded(
        &mut vm,
        module,
        "let mut s = \"abcdefgh\"\nwhile true { s = s + s }\n",
        ExecutionBudget {
            max_steps: Some(200_000),
            max_allocated_bytes: Some(8 * 1024),
            deadline: None,
        },
        ExecutionCancellation::new(),
    );
    assert!(
        matches!(res, Err(VmDriveError::Resource(VmResourceTermination::AllocationBudgetExceeded { .. }))),
        "expected AllocationBudgetExceeded, got {res:?}"
    );
}
