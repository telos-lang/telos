//! M6 Forcing Gate verification tests for `RIF-009` (`NumberMul`).
//!
//! Covers:
//! - operand side-effect evaluation-once parity on fast hit, `i64` overflow promotion,
//!   `LargeInt` miss, and generic Float/custom reflected dispatch parity;
//! - multiple RIF sites in one function, nested lexical scopes inside operands, and
//!   preservation of open upvalues across deferred `ReserveScratchLocal`/`ReleaseScratchLocal`;
//! - bilateral dispatch-world lease loop regression across mixed hit and miss iterations;
//! - structural zero-count assertions under `--features runtime-counters`.

use std::sync::Arc;
use telos_core::modules::compile::{CompiledProgram, EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

fn run_inline(source: &str) -> (VM, CompiledProgram) {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile M6 fixture");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("execute M6 fixture");
    (vm, program)
}

fn read_global(vm: &VM, program: &CompiledProgram, name: &str) -> Value {
    let mod_obj = vm.module_registry.get(&program.entry).expect("entry module info").object;
    let sym = vm.interner.find(name).unwrap_or_else(|| panic!("missing global symbol `{name}`"));
    let slot = vm.heap.module(mod_obj).slot_of(sym).unwrap_or_else(|| panic!("missing global slot `{name}`"));
    vm.heap.module(mod_obj).globals[slot]
}

#[test]
fn m6_int_mul_evaluation_once_parity_on_hit_and_cold_miss() {
    let source = r#"
class Counter {
  mut _count: Int
  init Self() { _count = 0 }
  bump(_ value: Int) -> Int { _count = _count + 1; value }
  count -> Int { _count }
  multiply(_ a: Int, _ b: Int) -> Int { self.bump(a) * self.bump(b) }
}
class CustomNum {
  mut _v: Int
  init Self(_ v: Int) { _v = v }
  *(from other: Int) -> Int { other * _v + 100 }
}
let counter = Counter()
let hit = counter.multiply(6, 7)
let hitCount = counter.count
let overflow = counter.multiply(4611686018427387904, 4)
let overflowCount = counter.count
let largeRes = counter.multiply(100000000000000000000, 3)
let largeCount = counter.count
let dynRes = 2.5 * 4
let customRes = 3 * CustomNum(5)
"#;
    let (mut vm, program) = run_inline(source);
    assert_eq!(read_global(&vm, &program, "hit").as_int(), Some(42));
    assert_eq!(read_global(&vm, &program, "hitCount").as_int(), Some(2));
    let overflow = read_global(&vm, &program, "overflow");
    assert_eq!(overflow.to_display_string(&mut vm).expect("render result"), "18446744073709551616");
    assert_eq!(read_global(&vm, &program, "overflowCount").as_int(), Some(4));
    let large_res = read_global(&vm, &program, "largeRes");
    assert_eq!(large_res.to_display_string(&mut vm).expect("render result"), "300000000000000000000");
    assert_eq!(read_global(&vm, &program, "largeCount").as_int(), Some(6));
    assert_eq!(read_global(&vm, &program, "dynRes").as_float(), Some(10.0));
    assert_eq!(read_global(&vm, &program, "customRes").as_int(), Some(115));
}

#[test]
fn m6_multiple_sites_nested_scopes_and_open_upvalues_across_cold_miss() {
    let source = r#"
fn compute(_ x: Int, _ y: Int) -> Int {
  let mut captured = 10
  let bumpCaptured = || { captured = captured + 1; captured }
  let first = if true { let a = 3; a * 4 } else { 0 }
  let second = if true { let b = x; b * y } else { 0 }
  let third = 2 * captured
  if first != 12 { unreachable() }
  if third != 20 { unreachable() }
  if bumpCaptured() != 11 { unreachable() }
  second
}
let hitResult = compute(6, 7)
let missResult = compute(100000000000000000000, 2)
"#;
    let (mut vm, program) = run_inline(source);
    assert_eq!(read_global(&vm, &program, "hitResult").as_int(), Some(42));
    let miss = read_global(&vm, &program, "missResult");
    assert_eq!(miss.to_display_string(&mut vm).expect("render result"), "200000000000000000000");
}

#[test]
fn m6_bilateral_dispatch_world_lease_loop_mixed_hit_and_miss() {
    let source = r#"
fn mixedLoop(_ n: Int) -> Int {
  let mut acc = 0
  let mut i = 0
  while i < n {
    let rhs: Int = if i % 2 == 0 { 3 } else { 100000000000000000000 }
    acc = acc + (i * rhs)
    i = i + 1
  }
  acc
}
let total = mixedLoop(10)
"#;
    let (mut vm, program) = run_inline(source);
    let total = read_global(&vm, &program, "total");
    assert_eq!(total.to_display_string(&mut vm).expect("render result"), "2500000000000000000060");

    #[cfg(feature = "runtime-counters")]
    {
        let callable = program.modules[&program.entry]
            .lowering
            .detached_methods
            .values()
            .find(|spec| spec.callable.selector.encode() == "mixedLoop(_)")
            .expect("mixedLoop callable")
            .callable
            .clone();
        vm.runtime_counters.reset();
        let total = vm.invoke_callable(&callable, None, &[Value::int(10)]).expect("mixed loop");
        let rif = &vm.runtime_counters.runtime_intrinsic;
        assert_eq!(rif.attempts, 10);
        assert_eq!(rif.fast_hits, 5);
        assert_eq!(rif.representation_misses, 5);
        assert_eq!(rif.generic_fallbacks, 5);
        assert_eq!(total.to_display_string(&mut vm).expect("render result"), "2500000000000000000060");
    }
}

#[cfg(feature = "runtime-counters")]
#[test]
fn m6_hot_int_mul_repeated_calls_structural_zero_counts() {
    // Repeat a single source multiplication through the exact callable entry.
    // Loop control stays in the host: guest addition/comparison still use generic
    // dispatch in Campaign 1 and would contaminate the zero-count assertions.
    let source = r#"
fn hotMul(_ a: Int, _ b: Int) -> Int { a * b }
let warmup = hotMul(1, 3)
let largeOperand = 100000000000000000000
"#;
    let (mut vm, program) = run_inline(source);
    let callable = program.modules[&program.entry]
        .lowering
        .detached_methods
        .values()
        .find(|spec| spec.callable.selector.encode() == "hotMul(_,_)")
        .expect("hotMul callable")
        .callable
        .clone();
    vm.runtime_counters = Default::default();
    let live_before = vm.heap.live_count();
    for i in 0..100 {
        let result = vm
            .invoke_callable(&callable, None, &[Value::int(i), Value::int(3)])
            .expect("hotMul should succeed");
        assert_eq!(result.as_int(), Some(i * 3));
    }
    let counters = &vm.runtime_counters;
    let rif = &counters.runtime_intrinsic;
    assert_eq!(rif.attempts, 100);
    assert_eq!(rif.fast_hits, 100);
    assert_eq!(rif.representation_misses, 0);
    assert_eq!(rif.generic_fallbacks, 0);
    assert_eq!(rif.scratch_reserve_ops, 0);
    assert_eq!(rif.scratch_release_ops, 0);
    assert_eq!(rif.allocations, 0);
    assert_eq!(counters.bilateral.prefer_reflected, 0);
    assert_eq!(counters.bilateral.disarm_candidate, 0);
    assert_eq!(counters.bilateral.jump_if_unsupported, 0);
    assert_eq!(counters.bilateral.raise_unsupported, 0);
    assert_eq!(counters.bilateral.validate_ordering, 0);
    assert_eq!(counters.bilateral.arm_candidate, 0);
    assert_eq!(counters.bilateral.try_invoke_exact, 0);
    assert_eq!(counters.frame.native_activations, 0);
    assert_eq!(vm.heap.live_count(), live_before);

    // Positive control: the *same callable and site* must record a miss,
    // perform the cold scratch traffic and invoke the canonical native arm.
    let large = read_global(&vm, &program, "largeOperand");
    vm.runtime_counters.reset();
    let result = vm.invoke_callable(&callable, None, &[large, Value::int(3)]).expect("cold multiplication");
    let counters = &vm.runtime_counters;
    let rif = &counters.runtime_intrinsic;
    assert_eq!(rif.attempts, 1);
    assert_eq!(rif.fast_hits, 0);
    assert_eq!(rif.representation_misses, 1);
    assert_eq!(rif.generic_fallbacks, 1);
    assert_eq!(rif.scratch_reserve_ops, 2);
    assert_eq!(rif.scratch_release_ops, 2);
    assert!(counters.bilateral.arm_candidate + counters.bilateral.try_invoke_exact > 0);
    assert!(counters.frame.native_activations > 0);
    assert_eq!(result.to_display_string(&mut vm).expect("render result"), "300000000000000000000");
}

#[test]
fn m6_generic_corpus_fixture_parity() {
    use telos_core::vm::BufferedOutput;
    for (source, expected) in [
        (
            include_str!("../../../fixtures/language/arithmetic/arithmetic_bilateral_custom.telos"),
            include_bytes!("../../../fixtures/language/arithmetic/arithmetic_bilateral_custom.expected").as_slice(),
        ),
        (
            include_str!("../../../fixtures/language/arithmetic/arithmetic_ordering_spaceship.telos"),
            include_bytes!("../../../fixtures/language/arithmetic/arithmetic_ordering_spaceship.expected").as_slice(),
        ),
    ] {
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile generic arithmetic fixture");
        assert!(
            program.modules[&program.entry].lowering.runtime_intrinsics.is_empty(),
            "generic control must not lower a RIF site"
        );
        let mut vm = VM::new();
        let output = BufferedOutput::new();
        let handle = output.handle();
        vm.set_output(Box::new(output));
        vm.run_compiled(&program).expect("execute generic arithmetic fixture");
        assert_eq!(handle.bytes(), expected);
    }
}

#[test]
fn m6_same_binary_generic_differential() {
    use telos_core::vm::BufferedOutput;
    let source = r#"
fn multiply(_ a: Int, _ b: Int) -> Int { a * b }
System.print(multiply(7, 9))
System.print(multiply(-7, 9))
System.print(multiply(4611686018427387904, 4))
System.print(multiply(100000000000000000000, 3))
System.print(multiply(3, 100000000000000000000))
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile differential");
    assert!(!program.modules[&program.entry].lowering.runtime_intrinsics.is_empty());
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).expect("entry").lowering)
        .runtime_intrinsics
        .clear();
    let execute = |program: &CompiledProgram| {
        let mut vm = VM::new();
        let output = BufferedOutput::new();
        let handle = output.handle();
        vm.set_output(Box::new(output));
        vm.run_compiled(program).expect("execute differential");
        #[cfg(feature = "runtime-counters")]
        {
            let intrinsic = &vm.runtime_counters.runtime_intrinsic;
            if program.modules[&program.entry].lowering.runtime_intrinsics.is_empty() {
                assert_eq!(intrinsic.attempts, 0);
            } else {
                assert_eq!(intrinsic.attempts, 5);
                assert_eq!(intrinsic.fast_hits, 3);
                assert_eq!(intrinsic.representation_misses, 2);
                assert_eq!(intrinsic.overflow_promotions, 1);
            }
        }
        handle.bytes()
    };
    let optimized = execute(&program);
    let baseline = execute(&generic);
    assert_eq!(optimized, baseline);
    assert_eq!(optimized, b"63\n-63\n18446744073709551616\n300000000000000000000\n300000000000000000000\n");
}

/// The cross-binary layout control deliberately contains no eligible numeric
/// operation. Exercise the same guest code without the package's testkit
/// registration wrapper; this does not substitute for Archon bench admission.
#[test]
fn m6_generic_layout_control_has_no_intrinsic_projections() {
    let fixture = include_str!("../../../../../benchmarks/vm/rif-layout-control/src/control.telos");
    let (_, body) = fixture.split_once("class Toggle").expect("layout control declaration");
    let (body, _) = body.split_once("@test").expect("layout control registration");
    let source = format!("class Toggle{body}\nlet result = exercise()\n");
    let (vm, program) = run_inline(&source);
    assert!(program.modules[&program.entry].lowering.runtime_intrinsics.is_empty());
    assert_eq!(read_global(&vm, &program, "result").as_bool(), Some(true));
    #[cfg(feature = "runtime-counters")]
    {
        let mut vm = vm;
        let callable = program.modules[&program.entry].lowering.detached_methods.values()
            .find(|spec| spec.callable.selector.encode() == "exercise()")
            .expect("layout control callable").callable.clone();
        vm.runtime_counters.reset();
        assert_eq!(vm.invoke_callable(&callable, None, &[]).expect("layout control").as_bool(), Some(true));
        assert_eq!(vm.runtime_counters.runtime_intrinsic.attempts, 0);
        assert!(vm.runtime_counters.send.invoke_total >= 16385, "control must execute the user sends");
    }

}
