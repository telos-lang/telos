//! RIF M6 same-binary timing control. Disable only projected RIF sites in a
//! cloned program, preserving semantic authority and the interpreter layout.
//! Run with `cargo run --release -p telos-core --example number_mul_bench`.
//! Compilation/materialization are outside timing; samples alternate A/B order.

use std::sync::Arc;
use std::time::{Duration, Instant};
use telos_core::bytecode::Bytecode;
use telos_core::method::MethodKind;
use telos_core::modules::compile::{CompiledProgram, EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;
use telos_semantic::identity::CallableId;

const SOURCE: &str = r#"
fn immediate(_ n: Int) -> Int {
  let mut i = 0
  let mut result = 0
  while i < n {
    result = i * 3
    i = i + 1
  }
  result
}
fn mixed(_ n: Int) -> Int {
  let mut i = 0
  let mut result = 0
  while i < n {
    let rhs: Int = if i % 2 == 0 { 3 } else { 100000000000000000000 }
    result = i * rhs
    i = i + 1
  }
  result
}
fn generic(_ n: Int) -> Int {
  let mut i = 0
  let mut result = 0
  while i < n {
    result = i + 3
    i = i + 1
  }
  result
}
let ready = true
"#;

fn callable(program: &CompiledProgram, selector: &str) -> CallableId {
    program.modules[&program.entry]
        .lowering
        .detached_methods
        .values()
        .find(|spec| spec.callable.selector.encode() == selector)
        .expect("benchmark callable")
        .callable
        .clone()
}

fn site_count(vm: &VM, callable: &CallableId) -> usize {
    let method = vm.detached_method(callable).expect("materialized method");
    let MethodKind::Closure(closure) = vm.heap.method(method).kind else {
        panic!("expected source method")
    };
    vm.heap
        .closure(closure)
        .callable
        .chunk
        .code
        .iter()
        .filter(|op| matches!(op, Bytecode::TryRuntimeIntrinsic { .. } | Bytecode::RuntimeIntrinsic { .. }))
        .count()
}

fn sample(vm: &mut VM, callable: &CallableId, iterations: i64, expected: i64) -> Duration {
    let start = Instant::now();
    let value = vm.invoke_callable(callable, None, &[Value::int(iterations)]).expect("benchmark execution");
    let elapsed = start.elapsed();
    assert_eq!(value.as_int(), Some(expected));
    elapsed
}

fn summarize(samples: &mut [Duration], iterations: i64) -> (f64, f64, f64) {
    samples.sort_unstable();
    let ns = |d: Duration| d.as_secs_f64() * 1e9 / iterations as f64;
    (ns(samples[samples.len() / 2]), ns(samples[0]), ns(samples[samples.len() - 1]))
}

#[allow(clippy::assertions_on_constants)]
fn main() {
    assert!(!cfg!(debug_assertions), "use release build");
    assert!(
        !cfg!(any(
            feature = "runtime-counters",
            feature = "opcode-histogram",
            feature = "vm-trace",
            feature = "perf-observability"
        )),
        "timing must be uninstrumented"
    );
    let mut program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(SOURCE))).expect("compile benchmark");
    // Retain the forcing-slice workload as the catalog grows.
    Arc::make_mut(&mut program.modules.get_mut(&program.entry).expect("entry").lowering)
        .runtime_intrinsics
        .retain(|_, spec| spec.operation == telos_common::runtime_intrinsic::RuntimeIntrinsicOperation::NumberMul);
    for spec in Arc::make_mut(&mut program.modules.get_mut(&program.entry).expect("entry").lowering)
        .runtime_intrinsics
        .values_mut()
    {
        spec.coverage = telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage::FastShapeOnly;
    }
    let mut control = program.clone();
    Arc::make_mut(&mut control.modules.get_mut(&control.entry).expect("entry").lowering)
        .runtime_intrinsics
        .clear();
    let mut rif = VM::new();
    rif.run_compiled(&program).expect("materialize RIF program");
    let mut generic = VM::new();
    generic.run_compiled(&control).expect("materialize generic program");
    println!("same binary; ns/iteration; median [min,max]; 2 warmups + 9 alternating samples");
    for (name, n, expected, sites) in [
        ("immediate(_)", 200_001, 600_000, 1),
        ("mixed(_)", 40_001, 120_000, 1),
        ("generic(_)", 200_001, 200_003, 0),
    ] {
        let id = callable(&program, name);
        assert_eq!(site_count(&rif, &id), sites);
        assert_eq!(site_count(&generic, &id), 0);
        for _ in 0..2 {
            sample(&mut rif, &id, n, expected);
            sample(&mut generic, &id, n, expected);
        }
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for i in 0..9 {
            if i % 2 == 0 {
                a.push(sample(&mut rif, &id, n, expected));
                b.push(sample(&mut generic, &id, n, expected));
            } else {
                b.push(sample(&mut generic, &id, n, expected));
                a.push(sample(&mut rif, &id, n, expected));
            }
        }
        let (am, alo, ahi) = summarize(&mut a, n);
        let (bm, blo, bhi) = summarize(&mut b, n);
        println!(
            "{name}: RIF {am:.2} [{alo:.2},{ahi:.2}]; generic {bm:.2} [{blo:.2},{bhi:.2}]; speedup {:.3}x",
            bm / am
        );
    }
}
