//! Runtime intrinsic lowering tests for `opt.bytecode.scratch-free-hot-lowering` (`NumberMul`).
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
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile NumberMul fixture");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("execute NumberMul fixture");
    (vm, program)
}

fn pin_number_mul_coverage(program: &mut CompiledProgram) {
    use telos_common::runtime_intrinsic::{RuntimeIntrinsicCoverage, RuntimeIntrinsicOperation};
    let lowering = Arc::make_mut(&mut program.modules.get_mut(&program.entry).unwrap().lowering);
    for spec in lowering.runtime_intrinsics.values_mut() {
        if spec.operation == RuntimeIntrinsicOperation::NumberMul {
            spec.coverage = RuntimeIntrinsicCoverage::FastShapeOnly;
        }
    }
}

fn run_inline_number_mul_control(source: &str) -> (VM, CompiledProgram) {
    let mut program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile NumberMul control");
    pin_number_mul_coverage(&mut program);
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("execute NumberMul control");
    (vm, program)
}

fn read_global(vm: &VM, program: &CompiledProgram, name: &str) -> Value {
    let mod_obj = vm.module_registry.get(&program.entry).expect("entry module info").object;
    let sym = vm.interner.find(name).unwrap_or_else(|| panic!("missing global symbol `{name}`"));
    let slot = vm.heap.module(mod_obj).slot_of(sym).unwrap_or_else(|| panic!("missing global slot `{name}`"));
    vm.heap.module(mod_obj).globals[slot]
}

#[test]
fn number_mul_int_mul_evaluation_once_parity_on_hit_and_cold_miss() {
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
    let (mut vm, program) = run_inline_number_mul_control(source);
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
fn number_mul_multiple_sites_nested_scopes_and_open_upvalues_across_cold_miss() {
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
    let (mut vm, program) = run_inline_number_mul_control(source);
    assert_eq!(read_global(&vm, &program, "hitResult").as_int(), Some(42));
    let miss = read_global(&vm, &program, "missResult");
    assert_eq!(miss.to_display_string(&mut vm).expect("render result"), "200000000000000000000");
}

#[test]
fn number_mul_bilateral_dispatch_world_lease_loop_mixed_hit_and_miss() {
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
    let (mut vm, program) = run_inline_number_mul_control(source);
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
        let rif = vm.runtime_counters.runtime_intrinsic.operation("NumberMul").expect("multiplication bucket");
        assert_eq!(rif.attempts, 10);
        assert_eq!(rif.fast_hits, 5);
        assert_eq!(rif.representation_misses, 5);
        assert_eq!(rif.generic_fallbacks, 5);
        assert_eq!(total.to_display_string(&mut vm).expect("render result"), "2500000000000000000060");
    }
}

#[cfg(feature = "runtime-counters")]
#[test]
fn number_mul_hot_int_mul_repeated_calls_structural_zero_counts() {
    // Repeat a single source multiplication through the exact callable entry.
    // Loop control stays in the host: guest addition/comparison still use generic
    // dispatch in Campaign 1 and would contaminate the zero-count assertions.
    let source = r#"
fn hotMul(_ a: Int, _ b: Int) -> Int { a * b }
let warmup = hotMul(1, 3)
let largeOperand = 100000000000000000000
"#;
    let (mut vm, program) = run_inline_number_mul_control(source);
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
fn number_mul_generic_corpus_fixture_parity() {
    use telos_core::vm::BufferedOutput;
    for (source, expected) in [
        (
            include_str!("../../../fixtures/language/arithmetic/arithmetic_bilateral_custom.telos"),
            b"CustomVal(30)\nCustomVal(15)\nCustomVal(90)\nCustomVal(10)\nCustomVal(999)\n".as_slice(),
        ),
        (
            include_str!("../../../fixtures/language/arithmetic/arithmetic_ordering_spaceship.telos"),
            b"Ordering.less\nOrdering.greater\nOrdering.equal\nOrdering.greater\nOrdering.less\ntrue\ntrue\ntrue\nfalse\n".as_slice(),
        ),
    ] {
        let mut program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile generic arithmetic fixture");
        Arc::make_mut(&mut program.modules.get_mut(&program.entry).expect("entry").lowering)
            .runtime_intrinsics
            .clear();
        let mut vm = VM::new();
        let output = BufferedOutput::new();
        let handle = output.handle();
        vm.set_output(Box::new(output));
        vm.run_compiled(&program).expect("execute generic arithmetic fixture");
        assert_eq!(handle.bytes(), expected);
    }
}

#[test]
fn number_mul_same_binary_generic_differential() {
    use telos_core::vm::BufferedOutput;
    let source = r#"
fn multiply(_ a: Int, _ b: Int) -> Int { a * b }
System.print(multiply(7, 9))
System.print(multiply(-7, 9))
System.print(multiply(4611686018427387904, 4))
System.print(multiply(100000000000000000000, 3))
System.print(multiply(3, 100000000000000000000))
"#;
    let mut program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile differential");
    pin_number_mul_coverage(&mut program);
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
fn number_mul_generic_layout_control_has_no_intrinsic_projections() {
    let fixture = include_str!("../../../../../benchmarks/vm/rif-layout-control/src/control.telos");
    let (_, body) = fixture.split_once("class Toggle").expect("layout control declaration");
    let (body, _) = body.split_once("@test").expect("layout control registration");
    // Preserve the pinned M6 benchmark; use control flow rather than the now-eligible BoolNot in this post-M8 control.
    let body = body.replace("_state = not _state", "_state = if _state { false } else { true }");
    let source = format!("class Toggle{body}\nlet result = exercise()\n");
    let (vm, program) = run_inline(&source);
    assert!(program.modules[&program.entry].lowering.runtime_intrinsics.is_empty());
    assert_eq!(read_global(&vm, &program, "result").as_bool(), Some(true));
    #[cfg(feature = "runtime-counters")]
    {
        let mut vm = vm;
        let callable = program.modules[&program.entry]
            .lowering
            .detached_methods
            .values()
            .find(|spec| spec.callable.selector.encode() == "exercise()")
            .expect("layout control callable")
            .callable
            .clone();
        vm.runtime_counters.reset();
        assert_eq!(vm.invoke_callable(&callable, None, &[]).expect("layout control").as_bool(), Some(true));
        assert_eq!(vm.runtime_counters.runtime_intrinsic.attempts, 0);
        assert!(vm.runtime_counters.send.invoke_total >= 16385, "control must execute the user sends");
    }
}

/// M7: the newly admitted arithmetic arms must preserve the same generic
/// semantics for immediate hits, promotion, and both LargeInt miss positions.
#[test]
fn add_sub_guarded_arithmetic_differential() {
    use telos_common::runtime_intrinsic::{RuntimeIntrinsicOperation as Op, RuntimeRepresentationProof};
    use telos_core::vm::BufferedOutput;
    let source = r#"
fn add(_ a: Int, _ b: Int) -> Int { a + b }
fn subtract(_ a: Int, _ b: Int) -> Int { a - b }
System.print(add(7, -9))
System.print(add(9223372036854775807, 1))
System.print(add(100000000000000000000, 3))
System.print(add(3, 100000000000000000000))
System.print(subtract(7, 9))
System.print(subtract(-9223372036854775807, 2))
System.print(subtract(100000000000000000000, 3))
System.print(subtract(3, 100000000000000000000))
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile M7 fixture");
    let sites = &program.modules[&program.entry].lowering.runtime_intrinsics;
    // Negative literal expressions may themselves have projected operations in
    // later campaigns; check exact add/sub authority rather than total count.
    for operation in [Op::NumberAdd, Op::NumberSub] {
        let matches: Vec<_> = sites.values().filter(|spec| spec.operation == operation).collect();
        assert_eq!(matches.len(), 1, "{operation:?}: {sites:?}");
        assert!(matches!(matches[0].representation, RuntimeRepresentationProof::Guarded(_)));
        assert_eq!(matches[0].native_key.expect("native authority").arm, "Int");
    }
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).expect("entry").lowering)
        .runtime_intrinsics
        .clear();
    let execute = |program: &CompiledProgram, optimized: bool| {
        let mut vm = VM::new();
        let output = BufferedOutput::new();
        let handle = output.handle();
        vm.set_output(Box::new(output));
        vm.run_compiled(program).expect("execute arithmetic");
        #[cfg(feature = "runtime-counters")]
        for op in ["NumberAdd", "NumberSub"] {
            let counts = vm.runtime_counters.runtime_intrinsic.operation(op);
            if optimized {
                let counts = counts.expect("operation attribution");
                assert_eq!(counts.attempts, 4);
                assert_eq!(counts.fast_hits, 2);
                assert_eq!(counts.overflow_promotions, 1);
                assert_eq!(counts.allocations, 3);
                assert_eq!(counts.slow_lane_hits, 2);
                assert_eq!(counts.representation_misses, 0);
                assert_eq!(counts.generic_fallbacks, 0);
            } else {
                assert!(counts.is_none());
            }
        }
        let _ = optimized;
        handle.bytes()
    };
    let actual = execute(&program, true);
    assert_eq!(actual, execute(&generic, false));
    assert_eq!(
        actual,
        b"-2\n9223372036854775808\n100000000000000000003\n100000000000000000003\n-2\n-9223372036854775809\n99999999999999999997\n-99999999999999999997\n"
    );
}

#[test]
fn selected_relational_predicates_use_scratch_free_cold_send() {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation as Op;
    use telos_core::{bytecode::Bytecode, method::MethodKind};
    let source = r#"
fn less(_ a: Int, _ b: Int) -> Bool { a < b }
fn lessEqual(_ a: Int, _ b: Int) -> Bool { a <= b }
fn greater(_ a: Int, _ b: Int) -> Bool { a > b }
fn greaterEqual(_ a: Int, _ b: Int) -> Bool { a >= b }
fn mixed(_ a: Int, _ b: Number) -> Bool { a < b }
fn open(_ a: Number, _ b: Number) -> Bool { a < b }
fn floating(_ a: Float, _ b: Float) -> Bool { a < b }
let large: Int = 100000000000000000000
"#;
    let (mut vm, program) = run_inline(source);
    let lowering = &program.modules[&program.entry].lowering;
    let sites = &lowering.runtime_intrinsics;
    assert_eq!(sites.len(), 6, "only proven Int/Float receiver calls: {sites:?}");
    assert!(sites.values().all(|spec| spec.orientation.is_none() && spec.representation.is_guarded()));
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).unwrap().lowering)
        .runtime_intrinsics
        .clear();
    let mut generic_vm = VM::new();
    generic_vm.run_compiled(&generic).expect("generic program");
    let big = read_global(&vm, &program, "large");
    let generic_big = read_global(&generic_vm, &generic, "large");
    for (name, operation, answers) in [
        ("less(_,_)", Op::NumberLess, [true, false, false, true, false]),
        ("lessEqual(_,_)", Op::NumberLessEqual, [true, true, false, true, false]),
        ("greater(_,_)", Op::NumberGreater, [false, false, true, false, true]),
        ("greaterEqual(_,_)", Op::NumberGreaterEqual, [false, true, true, false, true]),
    ] {
        let callable = lowering
            .detached_methods
            .values()
            .find(|s| s.callable.selector.encode() == name)
            .expect(name)
            .callable
            .clone();
        let method = vm.detached_method(&callable).expect("detached callable");
        let MethodKind::Closure(closure) = &vm.heap.method(method).kind else {
            panic!("closure expected")
        };
        let chunk = &vm.heap.closure(*closure).callable.chunk;
        let code = &chunk.code;
        let ip = code
            .iter()
            .position(|op| matches!(op, Bytecode::TryRuntimeIntrinsic { .. }))
            .expect("selected intrinsic");
        let Bytecode::TryRuntimeIntrinsic {
            site,
            operands: 2,
            miss_offset,
        } = code[ip]
        else {
            panic!("two operands")
        };
        assert_eq!(
            chunk.resolved_runtime_intrinsics.get(site as usize).expect("resolved").executor.operation(),
            operation
        );
        let cold = (ip as i32 + 1 + miss_offset) as usize;
        assert!(matches!(code[ip + 1], Bytecode::Return));
        assert!(matches!(code[cold], Bytecode::Invoke(1, _)));
        assert!(matches!(code[cold+1], Bytecode::Jump(offset) if cold as i32 + 2 + offset == ip as i32 + 1));
        assert!(
            !code
                .iter()
                .any(|op| matches!(op, Bytecode::ReserveScratchLocal(_) | Bytecode::ReleaseScratchLocal(_)))
        );
        #[cfg(feature = "runtime-counters")]
        vm.runtime_counters.reset();
        for (idx, (a, b)) in [
            (Value::int(-7), Value::int(3)),
            (Value::int(3), Value::int(3)),
            (Value::int(9), Value::int(3)),
            (Value::int(9), big),
            (big, Value::int(9)),
        ]
        .into_iter()
        .enumerate()
        {
            let ga = if a == big { generic_big } else { a };
            let gb = if b == big { generic_big } else { b };
            let hit = vm.invoke_callable(&callable, None, &[a, b]).expect("selected call");
            let baseline = generic_vm.invoke_callable(&callable, None, &[ga, gb]).expect("generic call");
            assert_eq!(hit.as_bool(), Some(answers[idx]));
            assert_eq!(hit, baseline);
        }
        #[cfg(feature = "runtime-counters")]
        {
            let counts = vm.runtime_counters.runtime_intrinsic.operation(operation.name()).expect("predicate count");
            assert_eq!(counts.attempts, 5);
            assert_eq!(counts.fast_hits, 3);
            assert_eq!(counts.slow_lane_hits, 2);
            assert_eq!(counts.representation_misses, 0);
            assert_eq!(counts.generic_fallbacks, 0);
            assert_eq!(counts.allocations, 0);
            assert_eq!(vm.runtime_counters.runtime_intrinsic.scratch_reserve_ops, 0);
            assert_eq!(vm.runtime_counters.runtime_intrinsic.scratch_release_ops, 0);
        }
    }
    let mixed = lowering
        .detached_methods
        .values()
        .find(|s| s.callable.selector.encode() == "mixed(_,_)")
        .unwrap()
        .callable
        .clone();
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    assert_eq!(
        vm.invoke_callable(&mixed, None, &[Value::int(3), Value::float(3.5)]).unwrap().as_bool(),
        Some(true)
    );
    assert_eq!(
        vm.invoke_callable(&mixed, None, &[Value::int(3), Value::float(f64::NAN)]).unwrap().as_bool(),
        Some(false)
    );
    #[cfg(feature = "runtime-counters")]
    {
        let c = vm.runtime_counters.runtime_intrinsic.operation("NumberLess").unwrap();
        assert_eq!(c.attempts, 2);
        assert_eq!(c.representation_misses, 2);
        assert_eq!(c.generic_fallbacks, 2);
        assert_eq!(c.slow_lane_hits, 0);
    }
}

#[test]
fn ordering_singleton_differential() {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation as Op;
    use telos_core::vm::BufferedOutput;
    let source = r#"
fn compareInts(_ a: Int, _ b: Int) -> Ordering { a <=> b }
System.print(compareInts(2, 3))
System.print(compareInts(-7, -7))
System.print(compareInts(3, 2))
System.print(compareInts(100000000000000000000, 3))
System.print(compareInts(3, 100000000000000000000))
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile Ordering fixture");
    let sites = &program.modules[&program.entry].lowering.runtime_intrinsics;
    assert_eq!(
        sites.values().filter(|s| s.operation == Op::NumberCompare).count(),
        1,
        "comparison projection: {sites:?}"
    );
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).unwrap().lowering)
        .runtime_intrinsics
        .clear();
    let execute = |program: &CompiledProgram, optimized: bool| {
        let mut vm = VM::new();
        let output = BufferedOutput::new();
        let handle = output.handle();
        vm.set_output(Box::new(output));
        vm.run_compiled(program).expect("compare");
        #[cfg(feature = "runtime-counters")]
        if optimized {
            let counts = vm
                .runtime_counters
                .runtime_intrinsic
                .operation("NumberCompare")
                .expect("comparison attribution");
            assert_eq!(counts.attempts, 5);
            assert_eq!(counts.fast_hits, 3);
            assert_eq!(counts.slow_lane_hits, 2);
            assert_eq!(counts.representation_misses, 0);
            assert_eq!(counts.generic_fallbacks, 0);
            assert_eq!(counts.allocations, 0);
        }
        let _ = optimized;
        handle.bytes()
    };
    assert_eq!(execute(&program, true), execute(&generic, false));
}

#[test]
fn float_binary_ieee_differential() {
    use telos_common::runtime_intrinsic::{RuntimeIntrinsicFastShape, RuntimeRepresentationProof};
    let source = r#"
fn addF(_ a: Float, _ b: Float) -> Float { a + b }
fn subF(_ a: Float, _ b: Float) -> Float { a - b }
fn mulF(_ a: Float, _ b: Float) -> Float { a * b }
fn ltF(_ a: Float, _ b: Float) -> Bool { a < b }
fn leF(_ a: Float, _ b: Float) -> Bool { a <= b }
fn gtF(_ a: Float, _ b: Float) -> Bool { a > b }
fn geF(_ a: Float, _ b: Float) -> Bool { a >= b }
fn cmpF(_ a: Float, _ b: Float) -> Ordering { a <=> b }
fn mixedF(_ a: Float, _ b: Number) -> Bool { a < b }
"#;
    let (mut vm, program) = run_inline(source);
    let lowering = &program.modules[&program.entry].lowering;
    assert_eq!(lowering.runtime_intrinsics.len(), 9, "all Float sites: {:?}", lowering.runtime_intrinsics);
    assert!(
        lowering
            .runtime_intrinsics
            .values()
            .all(|s| s.representation == RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::FloatFloat))
    );
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).unwrap().lowering)
        .runtime_intrinsics
        .clear();
    let mut baseline = VM::new();
    baseline.run_compiled(&generic).unwrap();
    let inputs = [
        0.0,
        -0.0,
        1.0,
        -2.5,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::MAX,
        f64::MIN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(0x7ff8000000000001),
    ];
    for name in ["addF", "subF", "mulF", "ltF", "leF", "gtF", "geF", "cmpF"] {
        let callable = lowering
            .detached_methods
            .values()
            .find(|s| s.callable.selector.encode() == format!("{name}(_,_)"))
            .expect(name)
            .callable
            .clone();
        #[cfg(feature = "runtime-counters")]
        vm.runtime_counters.reset();
        for a in inputs {
            for b in inputs {
                let args = [Value::float(a), Value::float(b)];
                let actual = vm.invoke_callable(&callable, None, &args).unwrap();
                let expected = baseline.invoke_callable(&callable, None, &args).unwrap();
                if let Some(f) = actual.as_float() {
                    let g = expected.as_float().expect("float result");
                    // IEEE arithmetic leaves NaN payload choice implementation-defined;
                    // all non-NaNs, notably signed zero, must match bit-for-bit.
                    assert!(
                        if g.is_nan() { f.is_nan() } else { f.to_bits() == g.to_bits() },
                        "{name}: {a:?}, {b:?}: {f:?} != {g:?}"
                    );
                } else if let Some(flag) = actual.as_bool() {
                    assert_eq!(Some(flag), expected.as_bool());
                } else {
                    assert!(actual.is_adt_singleton() && expected.is_adt_singleton());
                    // Compare semantic identities, not rendering: the source-authored
                    // Ordering.toRepr itself executes a match and reserves scratch.
                    assert_eq!(
                        vm.adt_registry.variant_descriptor(actual.as_adt_singleton().unwrap()).unwrap().semantic_id,
                        baseline
                            .adt_registry
                            .variant_descriptor(expected.as_adt_singleton().unwrap())
                            .unwrap()
                            .semantic_id
                    );
                }
            }
        }
        #[cfg(feature = "runtime-counters")]
        {
            let counters = &vm.runtime_counters.runtime_intrinsic;
            assert_eq!(counters.attempts, (inputs.len() * inputs.len()) as u64);
            assert_eq!(counters.fast_hits, counters.attempts);
            assert_eq!(counters.representation_misses, 0);
            assert_eq!(counters.generic_fallbacks, 0);
            assert_eq!(counters.allocations, 0);
            assert_eq!(counters.scratch_reserve_ops, 0);
        }
    }
    let mixed = lowering
        .detached_methods
        .values()
        .find(|s| s.callable.selector.encode() == "mixedF(_,_)")
        .unwrap()
        .callable
        .clone();
    #[cfg(feature = "runtime-counters")]
    vm.runtime_counters.reset();
    let args = [Value::float(2.5), Value::int(3)];
    assert_eq!(vm.invoke_callable(&mixed, None, &args).unwrap().as_bool(), Some(true));
    #[cfg(feature = "runtime-counters")]
    assert_eq!(vm.runtime_counters.runtime_intrinsic.representation_misses, 1);
}

#[test]
fn float_unary_selected_getters_differential() {
    use telos_common::runtime_intrinsic::{RuntimeIntrinsicFastShape, RuntimeRepresentationProof};
    let source = r#"
fn finiteF(_ a: Float) -> Bool { a.isFinite }
fn nanF(_ a: Float) -> Bool { a.isNaN }
fn infiniteF(_ a: Float) -> Bool { a.isInfinite }
fn absF(_ a: Float) -> Float { a.abs }
"#;
    let (mut vm, program) = run_inline(source);
    let lowering = &program.modules[&program.entry].lowering;
    assert_eq!(
        lowering.runtime_intrinsics.len(),
        4,
        "unary Float projections: {:?}",
        lowering.runtime_intrinsics
    );
    assert!(lowering.runtime_intrinsics.values().all(|s| s.representation
        == RuntimeRepresentationProof::Guaranteed {
            shape: RuntimeIntrinsicFastShape::Float,
            basis: telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis::CanonicalDomain
        }));
    let mut guarded = program.clone();
    for spec in Arc::make_mut(&mut guarded.modules.get_mut(&guarded.entry).unwrap().lowering)
        .runtime_intrinsics
        .values_mut()
    {
        spec.representation = telos_common::runtime_intrinsic::RuntimeRepresentationProof::Guarded(spec.representation.shape());
    }
    let mut guarded_vm = VM::new();
    guarded_vm.run_compiled(&guarded).unwrap();
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).unwrap().lowering)
        .runtime_intrinsics
        .clear();
    let mut baseline = VM::new();
    baseline.run_compiled(&generic).unwrap();
    let inputs = [
        0.0,
        -0.0,
        -2.5,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::MAX,
        f64::MIN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(0xfff8000000000001),
    ];
    for name in ["finiteF", "nanF", "infiniteF", "absF"] {
        let callable = lowering
            .detached_methods
            .values()
            .find(|s| s.callable.selector.encode() == format!("{name}(_)"))
            .expect(name)
            .callable
            .clone();
        let method = vm.detached_method(&callable).unwrap();
        let telos_core::method::MethodKind::Closure(closure) = vm.heap.method(method).kind else {
            panic!("source closure")
        };
        let code = &vm.heap.closure(closure).callable.chunk.code;
        assert_eq!(
            code.iter()
                .filter(|op| matches!(op, telos_core::bytecode::Bytecode::RuntimeIntrinsic { operands: 1, .. }))
                .count(),
            1
        );
        assert!(!code.iter().any(|op| matches!(
            op,
            telos_core::bytecode::Bytecode::TryRuntimeIntrinsic { .. } | telos_core::bytecode::Bytecode::Invoke(..)
        )));
        #[cfg(feature = "runtime-counters")]
        vm.runtime_counters.reset();
        for a in inputs {
            let args = [Value::float(a)];
            let actual = vm.invoke_callable(&callable, None, &args).unwrap();
            let expected = baseline.invoke_callable(&callable, None, &args).unwrap();
            let checked = guarded_vm.invoke_callable(&callable, None, &args).unwrap();
            if let Some(value) = actual.as_float() {
                assert_eq!(value.to_bits(), checked.as_float().unwrap().to_bits());
            } else {
                assert_eq!(actual, checked);
            }
            if let Some(f) = actual.as_float() {
                assert_eq!(
                    f.to_bits(),
                    expected.as_float().unwrap().to_bits(),
                    "Float.abs canonicalizes NaN and preserves expected bits"
                );
            } else {
                assert_eq!(actual.as_bool(), expected.as_bool());
            }
        }
        #[cfg(feature = "runtime-counters")]
        {
            let counters = &vm.runtime_counters.runtime_intrinsic;
            assert_eq!(counters.attempts, inputs.len() as u64);
            assert_eq!(counters.fast_hits, counters.attempts);
            assert_eq!(counters.representation_misses, 0);
            assert_eq!(counters.allocations, 0);
            assert_eq!(
                counters.guaranteed_guard_elisions, counters.attempts,
                "{name} must execute through opt.proof.guaranteed-representation-proofs checked-entry zero-guard path"
            );
            assert_eq!(counters.scratch_reserve_ops, 0);
        }
    }
}

#[test]
fn bool_char_immediate_differential() {
    use telos_common::runtime_intrinsic::{RuntimeIntrinsicFastShape as Shape, RuntimeRepresentationProof as Proof};
    let source = r#"
fn negate(_ a: Bool) -> Bool { not a }
fn point(_ a: Char) -> Int { a.codePoint }
fn width(_ a: Char) -> Int { a.utf8Length }
fn ascii(_ a: Char) -> Bool { a.isAscii }
fn digit(_ a: Char) -> Bool { a.isAsciiDigit }
fn alphabetic(_ a: Char) -> Bool { a.isAsciiAlphabetic }
fn lower(_ a: Char) -> Bool { a.isAsciiLowercase }
fn upper(_ a: Char) -> Bool { a.isAsciiUppercase }
fn alphanumeric(_ a: Char) -> Bool { a.isAsciiAlphanumeric }
fn hexDigit(_ a: Char) -> Bool { a.isAsciiHexDigit }
fn whitespace(_ a: Char) -> Bool { a.isWhitespace }
fn control(_ a: Char) -> Bool { a.isControl }
fn hashChar(_ a: Char) -> Int { a.hash }
"#;
    let (mut vm, program) = run_inline(source);
    let lowering = &program.modules[&program.entry].lowering;
    assert_eq!(
        lowering.runtime_intrinsics.len(),
        13,
        "immediate projections: {:?}",
        lowering.runtime_intrinsics
    );
    assert!(lowering.runtime_intrinsics.values().all(|s| matches!(
        s.representation,
        Proof::Guaranteed {
            shape: Shape::Bool | Shape::Char,
            basis: telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis::CanonicalDomain
        }
    )));
    let mut guarded = program.clone();
    for spec in Arc::make_mut(&mut guarded.modules.get_mut(&guarded.entry).unwrap().lowering)
        .runtime_intrinsics
        .values_mut()
    {
        spec.representation = telos_common::runtime_intrinsic::RuntimeRepresentationProof::Guarded(spec.representation.shape());
    }
    let mut guarded_vm = VM::new();
    guarded_vm.run_compiled(&guarded).unwrap();
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).unwrap().lowering)
        .runtime_intrinsics
        .clear();
    let mut baseline = VM::new();
    baseline.run_compiled(&generic).unwrap();
    for name in [
        "negate",
        "point",
        "width",
        "ascii",
        "digit",
        "alphabetic",
        "lower",
        "upper",
        "alphanumeric",
        "hexDigit",
        "whitespace",
        "control",
        "hashChar",
    ] {
        let callable = lowering
            .detached_methods
            .values()
            .find(|s| s.callable.selector.encode() == format!("{name}(_)"))
            .expect(name)
            .callable
            .clone();
        let values = if name == "negate" {
            vec![Value::bool(false), Value::bool(true)]
        } else {
            [
                '\0',
                '\t',
                '\n',
                ' ',
                '0',
                '9',
                'a',
                'F',
                'Z',
                'g',
                '\u{7f}',
                'é',
                '\u{a0}',
                '中',
                '\u{1f600}',
                '\u{10ffff}',
            ]
            .into_iter()
            .map(Value::char)
            .collect()
        };
        let method = vm.detached_method(&callable).unwrap();
        let telos_core::method::MethodKind::Closure(closure) = vm.heap.method(method).kind else {
            panic!("source closure")
        };
        let code = &vm.heap.closure(closure).callable.chunk.code;
        assert_eq!(
            code.iter()
                .filter(|op| matches!(op, telos_core::bytecode::Bytecode::RuntimeIntrinsic { operands: 1, .. }))
                .count(),
            1
        );
        assert!(!code.iter().any(|op| matches!(
            op,
            telos_core::bytecode::Bytecode::TryRuntimeIntrinsic { .. } | telos_core::bytecode::Bytecode::Invoke(..)
        )));
        #[cfg(feature = "runtime-counters")]
        vm.runtime_counters.reset();
        for value in &values {
            let actual = vm.invoke_callable(&callable, None, &[*value]).unwrap();
            let expected = baseline.invoke_callable(&callable, None, &[*value]).unwrap();
            assert_eq!(actual, guarded_vm.invoke_callable(&callable, None, &[*value]).unwrap());
            assert_eq!(actual, expected, "{name} {value:?}");
        }
        #[cfg(feature = "runtime-counters")]
        {
            let counts = &vm.runtime_counters.runtime_intrinsic;
            assert_eq!(counts.attempts, values.len() as u64, "{name}");
            assert_eq!(counts.fast_hits, counts.attempts);
            assert_eq!(counts.generic_fallbacks, 0);
            assert_eq!(counts.allocations, 0);
            assert_eq!(
                counts.guaranteed_guard_elisions, counts.attempts,
                "{name} must execute through opt.proof.guaranteed-representation-proofs checked-entry zero-guard path"
            );
            assert_eq!(counts.scratch_reserve_ops, 0);
            assert_eq!(vm.runtime_counters.frame.native_activations, 0);
        }
    }
}

#[test]
fn floor_div_and_mod_immediate_and_largeint_differential() {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation as Op;
    use telos_core::vm::BufferedOutput;
    let source = r#"
fn floorDivide(_ a: Int, _ b: Int) -> Int { a ~/ b }
fn remainder(_ a: Int, _ b: Int) -> Int { a % b }
System.print(floorDivide(-7, 3))
System.print(floorDivide(7, -3))
System.print(floorDivide(-7, -3))
System.print(floorDivide(-9223372036854775808, -1))
System.print(floorDivide(100000000000000000000, -3))
System.print(remainder(-7, 3))
System.print(remainder(7, -3))
System.print(remainder(-7, -3))
System.print(remainder(-9223372036854775808, -1))
System.print(remainder(100000000000000000000, -3))
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile floor/mod");
    let lowering = &program.modules[&program.entry].lowering;
    for op in [Op::NumberFloorDiv, Op::NumberMod] {
        assert_eq!(
            lowering.runtime_intrinsics.values().filter(|s| s.operation == op).count(),
            1,
            "{op:?}: {:?}",
            lowering.runtime_intrinsics
        );
    }
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).unwrap().lowering)
        .runtime_intrinsics
        .clear();
    let execute = |program: &CompiledProgram, optimized: bool| {
        let mut vm = VM::new();
        let output = BufferedOutput::new();
        let handle = output.handle();
        vm.set_output(Box::new(output));
        vm.run_compiled(program).expect("floor/mod");
        #[cfg(feature = "runtime-counters")]
        if optimized {
            for op in ["NumberFloorDiv", "NumberMod"] {
                let c = vm.runtime_counters.runtime_intrinsic.operation(op).unwrap();
                assert_eq!(c.attempts, 5);
                assert_eq!(c.fast_hits, 4);
                assert_eq!(c.generic_fallbacks, 1);
                assert_eq!(c.overflow_promotions, u64::from(op == "NumberFloorDiv"));
            }
        }
        let _ = optimized;
        handle.bytes()
    };
    assert_eq!(execute(&program, true), execute(&generic, false));
    assert_eq!(
        execute(&program, true),
        b"-3\n-3\n2\n9223372036854775808\n-33333333333333333334\n2\n-2\n-1\n0\n-2\n"
    );
}

#[test]
fn structural_string_option_source_differential() {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation as Op;
    let source = r#"
fn length(_ s: String) -> Int { s.byteCount }
fn sizeOf(_ s: String) -> Int { s.size }
fn hashOf(_ s: String) -> Int { s.hash }
fn byteOf(_ s: String, _ i: Int) -> Option<Int> { s.byte(at: i) }
fn boundary(_ s: String, _ i: Int) -> Bool { s.isCharBoundary(i) }
fn present(_ a: Option<Int>) -> Bool { a.isSome }
fn absent(_ a: Option<Int>) -> Bool { a.isNone }
"#;
    let (mut vm, program) = run_inline(source);
    let lowering = &program.modules[&program.entry].lowering;
    for op in [
        Op::StringByteCount,
        Op::StringHash,
        Op::StringByteAt,
        Op::StringIsCharBoundary,
        Op::OptionIsSome,
        Op::OptionIsNone,
    ] {
        assert!(
            lowering.runtime_intrinsics.values().any(|s| s.operation == op),
            "missing {op:?}: {:?}",
            lowering.runtime_intrinsics
        );
    }
    let mut generic = program.clone();
    Arc::make_mut(&mut generic.modules.get_mut(&generic.entry).unwrap().lowering)
        .runtime_intrinsics
        .clear();
    let mut baseline = VM::new();
    baseline.run_compiled(&generic).unwrap();
    let text = "aé😀";
    let s = Value::obj(vm.heap.alloc_string(text.into()));
    let b = Value::obj(baseline.heap.alloc_string(text.into()));
    for name in ["length", "sizeOf", "hashOf", "byteOf", "boundary", "present", "absent"] {
        let selector = if matches!(name, "byteOf" | "boundary") {
            format!("{name}(_,_)")
        } else {
            format!("{name}(_)")
        };
        let callable = lowering
            .detached_methods
            .values()
            .find(|s| s.callable.selector.encode() == selector)
            .expect(name)
            .callable
            .clone();
        let cases = match name {
            "byteOf" | "boundary" => (-1..=8).map(|i| (vec![s, Value::int(i)], vec![b, Value::int(i)])).collect::<Vec<_>>(),
            "present" | "absent" => [Value::none(), Value::int(7).wrap_some().unwrap()]
                .into_iter()
                .map(|v| (vec![v], vec![v]))
                .collect(),
            _ => vec![(vec![s], vec![b])],
        };
        #[cfg(feature = "runtime-counters")]
        vm.runtime_counters.reset();
        for (args, baseline_args) in &cases {
            let actual = vm.invoke_callable(&callable, None, args).unwrap();
            let expected = baseline.invoke_callable(&callable, None, baseline_args).unwrap();
            assert_eq!(actual, expected, "{name} {args:?}");
        }
        #[cfg(feature = "runtime-counters")]
        {
            let counts = &vm.runtime_counters.runtime_intrinsic;
            let expected_attempts = cases.len() as u64;
            assert_eq!(counts.attempts, expected_attempts, "{name}");
            assert_eq!(counts.fast_hits, counts.attempts);
            assert_eq!(counts.generic_fallbacks, 0);
            assert_eq!(counts.allocations, 0);
        }
    }
}

#[test]
fn source_wrapper_bytes_size_certified_wrapper_eliminates_frames_and_preserves_fallback() {
    use telos_common::runtime_intrinsic::{RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicOperation};
    use telos_compiler_artifact::ValidationLimits;
    use telos_core::modules::canonical_artifact::load_universe_telosc_from_bytes;
    use telos_core::modules::compile::ProgramCompilationOptions;
    use telos_core::vm::execution_control::{ExecutionBudget, ExecutionCancellation};

    let source = r#"
fn sizeOf(_ bytes: Bytes) -> Int {
  bytes.size
}
"#;
    let limits = ValidationLimits::default();
    let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../artifacts/universe.telosc")));
    let universe_bytes = std::fs::read(path).expect("read canonical Universe artifact");
    let universe = load_universe_telosc_from_bytes(&universe_bytes, &limits).expect("load canonical Universe artifact");

    let optimized = universe
        .compile_user_entry_with_options(EntrySelection::Inline(Arc::from(source)), &ProgramCompilationOptions::default())
        .expect("compile certified wrapper fixture");
    let mut disabled_opts = ProgramCompilationOptions::default();
    disabled_opts.enable_certified_wrapper_intrinsics = false;
    let disabled = universe
        .compile_user_entry_with_options(EntrySelection::Inline(Arc::from(source)), &disabled_opts)
        .expect("compile disabled wrapper control");

    let opt_lowering = &optimized.modules[&optimized.entry].lowering;
    let wrapper_spec = opt_lowering
        .runtime_intrinsics
        .values()
        .find(|spec| spec.operation == RuntimeIntrinsicOperation::BytesSize)
        .expect("Bytes.size must lower to a CertifiedWrapper intrinsic");
    assert_eq!(wrapper_spec.authority, RuntimeIntrinsicAuthoritySpec::CertifiedWrapper);
    assert!(wrapper_spec.wrapper_certificate.is_some());
    assert!(wrapper_spec.representation.is_guarded());

    let dis_lowering = &disabled.modules[&disabled.entry].lowering;
    assert!(
        !dis_lowering
            .runtime_intrinsics
            .values()
            .any(|spec| spec.operation == RuntimeIntrinsicOperation::BytesSize),
        "disabled control must not emit BytesSize intrinsic"
    );

    let mut opt_vm = universe.new_vm().expect("opt VM");
    opt_vm.run_compiled(&optimized).expect("init opt VM");
    let mut dis_vm = universe.new_vm().expect("disabled VM");
    dis_vm.run_compiled(&disabled).expect("init disabled VM");

    let size_of_callable = opt_lowering
        .detached_methods
        .values()
        .find(|s| s.callable.selector.encode() == "sizeOf(_)")
        .expect("sizeOf(_)")
        .callable
        .clone();
    let dis_size_of_callable = dis_lowering
        .detached_methods
        .values()
        .find(|s| s.callable.selector.encode() == "sizeOf(_)")
        .expect("disabled sizeOf(_)")
        .callable
        .clone();

    // Prepare empty, nonempty, and mutated Bytes on both VMs.
    let make_cases = |vm: &mut VM| -> Vec<(Value, i64)> {
        let empty = Value::obj(vm.heap.alloc_bytes(telos_core::heap::BytesObject::from_vec(Vec::new())));
        let hello = Value::obj(vm.heap.alloc_bytes(telos_core::heap::BytesObject::from_vec(b"hello".to_vec())));
        let mut mutated_buf = vec![0u8; 4];
        mutated_buf[0] = 65;
        let mutated = Value::obj(vm.heap.alloc_bytes(telos_core::heap::BytesObject::from_vec(mutated_buf)));
        vec![(empty, 0), (hello, 5), (mutated, 4)]
    };

    let opt_cases = make_cases(&mut opt_vm);
    let dis_cases = make_cases(&mut dis_vm);

    for ((opt_arg, expected), (dis_arg, _)) in opt_cases.into_iter().zip(dis_cases.into_iter()) {
        #[cfg(feature = "runtime-counters")]
        {
            opt_vm.runtime_counters.reset();
            dis_vm.runtime_counters.reset();
        }
        let actual = opt_vm.invoke_callable(&size_of_callable, None, &[opt_arg]).expect("opt sizeOf");
        let control = dis_vm.invoke_callable(&dis_size_of_callable, None, &[dis_arg]).expect("dis sizeOf");
        assert_eq!(actual.as_int(), Some(expected));
        assert_eq!(actual, control);

        #[cfg(feature = "runtime-counters")]
        {
            let rif = &opt_vm.runtime_counters.runtime_intrinsic;
            assert_eq!(rif.attempts, 1);
            assert_eq!(rif.fast_hits, 1);
            assert_eq!(rif.wrapper_elisions, 1);
            assert_eq!(rif.wrapper_policy_denials, 0);
            assert_eq!(rif.representation_misses, 0);
            assert_eq!(rif.generic_fallbacks, 0);
            assert_eq!(rif.allocations, 0);
            assert_eq!(rif.scratch_reserve_ops, 0);
            assert_eq!(rif.scratch_release_ops, 0);
            // Bytes.size wrapper frame is eliminated (0 nested sends, 0 native activations).
            assert_eq!(opt_vm.runtime_counters.send.invoke_total, 0);
            assert_eq!(opt_vm.runtime_counters.frame.native_activations, 0);

            // Control executes Bytes.size wrapper + delegated rawSize (2 sends, 0 wrapper elisions).
            assert_eq!(dis_vm.runtime_counters.send.invoke_total, 2);
            assert_eq!(dis_vm.runtime_counters.runtime_intrinsic.wrapper_elisions, 0);
        }
    }

    // Policy-denied execution under active ExecutionBudget falls back to public Bytes.size wrapper.
    let bytes_arg = Value::obj(opt_vm.heap.alloc_bytes(telos_core::heap::BytesObject::from_vec(vec![1, 2, 3, 4, 5, 6])));
    opt_vm.set_execution_control(
        ExecutionBudget {
            max_steps: Some(1000),
            ..Default::default()
        },
        ExecutionCancellation::new(),
    );
    #[cfg(feature = "runtime-counters")]
    opt_vm.runtime_counters.reset();
    let policy_denied = opt_vm.invoke_callable(&size_of_callable, None, &[bytes_arg]).expect("policy denied fallback");
    assert_eq!(policy_denied.as_int(), Some(6));
    #[cfg(feature = "runtime-counters")]
    {
        let rif = &opt_vm.runtime_counters.runtime_intrinsic;
        assert_eq!(rif.attempts, 1);
        assert_eq!(rif.fast_hits, 0);
        assert_eq!(rif.wrapper_elisions, 0);
        assert_eq!(rif.wrapper_policy_denials, 1);
        assert_eq!(rif.representation_misses, 0);
        assert_eq!(rif.generic_fallbacks, 1);
        assert_eq!(opt_vm.runtime_counters.send.invoke_total, 2);
    }
    opt_vm.clear_execution_control();
}

#[test]
fn structural_collection_collection_indexing_source_differential() {
    let source = r#"
fn readAll -> Int {
    let bytes = Bytes.fromString("ABC")
    let list: List<Int> = [10, 20, 30]
    let array: Array<Int> = [40, 50, 60]
    let vec: Vector<Int, 3> = <Int, 3>[70, 80, 90]
    let slice = array.slice(1..3)
    let v = vec.at(1).match(some: |x| x, none: || 0)
    bytes.at(1) + list.at(2) + array.at(0) + v + slice.at(1) + slice[0]
}
"#;
    let (mut vm, program) = run_inline(source);

    let entry_lowering = &program.modules[&program.entry].lowering;
    let read_all = entry_lowering
        .detached_methods
        .values()
        .find(|s| s.callable.selector.encode() == "readAll")
        .expect("readAll")
        .callable
        .clone();

    let result = vm.invoke_callable(&read_all, None, &[]).expect("readAll");
    assert_eq!(result.as_int(), Some(66 + 30 + 40 + 80 + 60 + 50));
}
