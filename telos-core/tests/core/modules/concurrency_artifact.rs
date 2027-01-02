//! A package-owned generic closure must retain its type argument across
//! suspension even when neither package has source at VM installation.

use super::modules_package_chain_support::{full_universe, package, remove_package_source};
use std::path::Path;
use std::process::Command;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::BufferedOutput;

#[test]
fn generic_job_resumes_after_source_denied_package_loading() {
    const CHILD_ROOT: &str = "TELOS_TEST_FIBER_ARTIFACT_ROOT";
    if let Some(root) = std::env::var_os(CHILD_ROOT) {
        run_loaded_jobs(Path::new(&root));
        println!("FIBER_ARTIFACT_OK");
        return;
    }

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "fiber_provider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from universe.concurrency import Executor, Future, FutureView, Generator
export class Relay<T> {
  _value: T
  init Self(_ value: T) { _value = value }

  recovered(_ fallback: T) -> T {
    try { throw Error("recover") }
    catch error { return _value }
    ensure { System.gc }
    fallback
  }

  items() -> Generator<T, Int> {
    Generator<T, Int>(|out| {
      let values: List<T> = [_value, _value]
      out.yieldAll(values)
      2
    })
  }

  failingItems(_ cause: Error) -> Generator<T, Unit> {
    Generator<T, Unit>(|out| {
      out.yield(_value)
      throw cause
    })
  }

  failing(_ driver: Executor, _ gate: Future<Unit>, _ failure: Error) -> FutureView<T> {
    driver.spawn<T>(|turn| {
      gate.await
      throw failure
    })
  }

  submit(_ driver: Executor) -> FutureView<T> {
    driver.spawn(|turn| {
      let saved: Any = _value
      turn.yield()
      if saved is T { return saved }
      throw Error("lost generic evidence during suspension")
    })
  }
}
"#,
            ),
        ],
    );
    let library = build_full_package_telosc(&provider, &universe, &[], &limits).expect("compile generic job provider");
    // Leave the manifest in place for path dependency resolution.
    std::fs::remove_dir_all(provider.join("src")).unwrap();
    let client = package(
        &root,
        "fiber_consumer",
        &["fiber_provider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from fiber_provider.main import Relay
import universe.concurrency as concurrent
from universe.concurrency import CoroutineStop, Executor, Future, Runnable, Scheduler, Task
from universe.iteration import Iter, Iterate
from universe.diagnostic.error import Raised
let driver = Executor.fifo()
let number = Relay<Int>(42).submit(driver)
let text = Relay<String>("resumed").submit(driver)
print(driver.runReady(2))
print(number.isReady)
print(text.isReady)
System.gc
print(driver.runUntil(number))
print(driver.runUntil(text))
print(driver.close())

// A package-defined policy still owns the turn order in a fresh VM.
let tickets = List<Runnable>()
let policy = Scheduler(enqueue: |ticket| { tickets.append(ticket) }, next: || { tickets.popLast })
let custom = Executor(policy, budget: 2)
let earlier = Relay<String>("first").submit(custom)
let later = Relay<Int>(17).submit(custom)
print(custom.runUntil(later))
print(earlier.isReady)
print(custom.runUntil(earlier))
print(custom.close())

// A consumer can inspect a suspended provider and observe the same
// occurrence after collection without resolving the provider source.
let owner = Executor.fifo()
let gate = Future<Unit>()
let cause = Error("provider")
let failed = Relay<Int>(0).failing(owner, gate, cause)
owner.runOne()
let before = owner.inspect
print(before.waits.size)
gate.settleValue(())
owner.runUntilIdle()
System.gc
let observed = Raised.capture(|| { failed.await }).unwrapErr
print(failed.raised.unwrap.sameOccurrence(observed))
print(observed.error === cause)
print(before.waits.size)
print(owner.inspect.waits.size)

let source = Relay<Int>(21).items()
let values = source.withItems |items| {
  items.inspect(|n| { System.gc; () }).map(|n| { n * 2 }).toList
}
print(values.toString)
print(match source.terminal.unwrap {
  CoroutineStop::Returned(n) => n
  _ => -1
})
let broken = Relay<String>("first").failingItems(cause)
let failure = Raised.capture(|| { broken.withItems(|items| { items.toList }) }).unwrapErr
System.gc
print(failure.error === cause and broken.raised.unwrap.sameOccurrence(failure))

let batch = Relay<String>("job").items()
let mapped = batch.withItems |items| {
  concurrent.mapConcurrent(items, limit: 2,
    transform: |value, stop| {
      Task.yield()
      System.gc
      stop.checkpoint()
      value + "!"
    },
    consume: |results| { results.join(",") })
}
print(mapped)

let total: Int = concurrent.mapConcurrent([3, 4], limit: 2,
  transform: |n, stop| { Relay<Int>(n * 2).recovered(0) },
  consume: |results| { results.fold(initial: 0, using: |sum, n| { sum + n }) })
print(total)
print(Relay<String>("handled").recovered("fallthrough"))
"#,
            ),
        ],
    );
    let dependencies = std::slice::from_ref(&library.bytes);
    let consumer = build_full_package_telosc(&client, &universe, dependencies, &limits).expect("compile against provider artifact");
    remove_package_source(&client);
    remove_package_source(&provider);
    std::fs::write(scratch.path().join("provider.telosc"), library.bytes).unwrap();
    std::fs::write(scratch.path().join("consumer.telosc"), consumer.bytes).unwrap();
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "modules_concurrency_artifact::generic_job_resumes_after_source_denied_package_loading",
            "--exact",
            "--nocapture",
        ])
        .env(CHILD_ROOT, scratch.path())
        .env("TELOS_DENY_SOURCE_BOOTSTRAP", "1")
        .output()
        .expect("spawn fresh artifact process");
    let stdout = String::from_utf8_lossy(&child.stdout);
    assert!(
        child.status.success() && stdout.contains("FIBER_ARTIFACT_OK"),
        "child stdout={stdout} stderr={}",
        String::from_utf8_lossy(&child.stderr)
    );
}

fn run_loaded_jobs(root: &Path) {
    let limits = ValidationLimits::default();
    let universe = full_universe(&limits, root);
    let provider = std::fs::read(root.join("provider.telosc")).unwrap();
    let client = std::fs::read(root.join("consumer.telosc")).unwrap();
    let loaded = load_package_telosc_from_bytes(&client, &universe, &[provider], &limits).expect("load suspended job program");
    let mut vm = universe.new_vm().expect("fresh VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute both specializations after GC");
    assert_eq!(
        captured.bytes(),
        b"2\nfalse\nfalse\n42\nresumed\ntrue\n17\nfalse\nfirst\ntrue\n1\ntrue\ntrue\n1\n0\n[42, 42]\n2\ntrue\njob!,job!\n14\nhandled\n"
    );
}
