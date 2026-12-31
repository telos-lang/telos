//! Matched product optimization control. Runtime counters are a distinct run.
use std::time::Instant;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::compiler::lib::ProductOptimizationMode;
use telos_core::modules::canonical_artifact::load_universe_telosc;
use telos_core::modules::compile::EntrySelection;
use telos_core::value::Value;

const SOURCE: &str = r#"
class Probe {
  fixed(_ x: Int, _ y: Int) -> Int = x
  capture(_ head: Int, ***tail: Any) -> Int = tail.size
}
fn ordinary(_ n: Int) -> Int {
  let probe = Probe()
  let mut i = 0
  let mut total = 0
  while i < n {
    total = total + probe.fixed(2, i)
    i = i + 1
  }
  total
}
fn positional(_ n: Int) -> Int {
  let mut i = 0
  let mut total = 0
  while i < n {
    let pair = (2, i)
    total = total + pair[0]
    i = i + 1
  }
  total
}
fn mixed(_ n: Int) -> Int {
  let mut i = 0
  let mut total = 0
  while i < n {
    let value = (i, 1, 2, 3, 4, 5, 6, 7, ready: true, count: 2)
    total = total + value[#count]
    i = i + 1
  }
  total
}
fn rest(_ n: Int) -> Int {
  let probe = Probe()
  let mut i = 0
  let mut total = 0
  while i < n {
    total = total + probe.capture(0, i, ready: true)
    i = i + 1
  }
  total
}
let initialized = true
"#;

#[allow(clippy::assertions_on_constants)]
fn main() {
    let counters = cfg!(feature = "runtime-counters");
    assert!(counters || !cfg!(debug_assertions), "timing requires release");
    assert!(!cfg!(any(feature = "perf-observability", feature = "opcode-histogram", feature = "vm-trace")));
    let path = std::env::var_os("TELOS_UNIVERSE_ARTIFACT").expect("explicit artifact");
    let start = Instant::now();
    let universe = load_universe_telosc(std::path::Path::new(&path), &ValidationLimits::default()).unwrap();
    let load = start.elapsed();
    let start = Instant::now();
    let program = universe.compile_user_entry(EntrySelection::Inline(SOURCE.into())).unwrap();
    let compile = start.elapsed();
    if !counters {
        println!("load_ns={} semantic_compile_ns={}", load.as_nanos(), compile.as_nanos());
    }
    let mut vms = [ProductOptimizationMode::Disabled, ProductOptimizationMode::Enabled].map(|mode| {
        let start = Instant::now();
        let mut vm = universe.new_vm().unwrap();
        vm.product_optimization_mode = mode;
        vm.run_compiled(&program).unwrap();
        if !counters {
            println!("mode={mode:?} vm_compile_and_init_ns={}", start.elapsed().as_nanos());
        }
        vm
    });
    let n = if counters { 1000 } else { 20_000 };
    for name in ["ordinary(_)", "positional(_)", "mixed(_)", "rest(_)"] {
        let id = &program.modules[&program.entry]
            .lowering
            .detached_methods
            .values()
            .find(|method| method.callable.selector.encode() == name)
            .unwrap()
            .callable;
        for round in 0..if counters { 2 } else { 10 } {
            for index in [round % 2, 1 - round % 2] {
                let vm = &mut vms[index];
                #[cfg(feature = "runtime-counters")]
                let before = vm.heap.allocation_totals();
                let start = Instant::now();
                let result = vm.invoke_callable(id, None, &[Value::int(n)]).unwrap();
                let elapsed = start.elapsed();
                assert_eq!(result.as_int(), Some(n * 2));
                let mode = vm.product_optimization_mode;
                let phase = match round {
                    0 => "first",
                    1 | 2 => "warmup",
                    _ => "warm",
                };
                if !counters {
                    println!("{name} {mode:?} {phase} {round} {n} {}", elapsed.as_nanos());
                }
                #[cfg(feature = "runtime-counters")]
                {
                    let after = vm.heap.allocation_totals();
                    println!(
                        "{name} {mode:?} round={round} n={n} allocations={} estimated_bytes={}",
                        after.0 - before.0,
                        after.1 - before.1
                    );
                }
            }
        }
    }
}
