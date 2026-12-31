//! Integrated Universe iteration tests (RIT-C1/C2/C3 + VersionedIter).
//!
//! Covers all 17 `@test` cases (15 baseline + 2 `VersionedIter`) ported from
//! `docs/workflow/plans/universe/iteration/source/tests/` against the live
//! `universe.iteration` facade, plus inferred generic `unfold` coverage.

use super::vm_support;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;

fn run_passed(source: &str, description: &str) {
    let dir = tempfile::tempdir().expect("temp project dir");
    std::fs::write(
        dir.path().join("Archon.toml"),
        "[package]\nname = \"itertest\"\nnamespace = \"itertest\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"itertest\"\nentry = \"itertest.main\"\n",
    )
    .expect("write manifest");
    std::fs::create_dir_all(dir.path().join("src")).expect("create src");
    std::fs::write(dir.path().join("src/.telos"), "expose .main\n").expect("write root module");
    std::fs::write(dir.path().join("src/main.telos"), source).expect("write main.telos");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(dir.path().to_path_buf()))
        .unwrap_or_else(|err| panic!("{description} (compile): {err:?}"));
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).unwrap_or_else(|err| panic!("{description} (run): {err:?}"));
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    let sym = vm.interner.find("passed").expect("`passed` is interned");
    let value: Value = vm.heap.module(module).get(sym).expect("`passed` binding exists");
    assert!(value.as_bool().unwrap_or(false), "{description}: expected `passed == true`, got {value:?}");
}

#[test]
fn base_final_next_owns_exhaustion() {
    run_passed(
        r#"
from universe.iteration import Iter, Cursor

class ProbeCursor() is Cursor<Int>() {
  mut calls: Int = 0

  protected pull() -> Option<Int> {
    calls = calls + 1
    if calls == 2 { return None }
    Option::Some(calls)
  }
}

impl Iter for ProbeCursor {
  type Item = Int
}

let cursor = ProbeCursor()
let passed = cursor.next.unwrap == 1 and cursor.next.isNone and cursor.next.isNone and cursor.calls == 2
"#,
        "final next owns exhaustion and stops invoking pull once None is observed",
    );
}

#[test]
fn base_stateful_commits_replacement_state() {
    run_passed(
        r#"
from universe.iteration import Iter, StatefulCursor

class CountingStateCursor() is StatefulCursor<Int, Int>(state: 0) {
  protected step(_ state: Int) -> Option<(value: Int, state: Int)> {
    if state == 2 { return None }
    Option::Some((value: state, state: state + 1))
  }
}

impl Iter for CountingStateCursor {
  type Item = Int
}

let cursor = CountingStateCursor()
let passed = cursor.next.unwrap == 0 and cursor.next.unwrap == 1 and cursor.next.isNone and cursor.next.isNone
"#,
        "StatefulCursor commits replacement state and stays sticky after exhaustion",
    );
}

#[test]
fn construction_pull_is_lazy_and_sticky() {
    run_passed(
        r#"
import universe.iteration as iter

let mut calls = 0
let cursor = iter.fromNext<Int>(|| {
  calls = calls + 1
  if calls == 2 { return None }
  Option::Some(calls)
})

let c0 = calls == 0
let v1 = cursor.next.unwrap == 1
let e1 = cursor.next.isNone
let e2 = cursor.next.isNone
let c2 = calls == 2
let passed = c0 and v1 and e1 and e2 and c2
"#,
        "fromNext is lazy until first next and sticky on exhaustion",
    );
}

#[test]
fn construction_once_preserves_nested_option() {
    run_passed(
        r#"
import universe.iteration as iter

let missing: Option<Int> = None
let cursor = iter.once<Option<Int>>(missing)

let first: Option<Option<Int>> = cursor.next
let passed = first.isSome and first.unwrap.isNone and cursor.next.isNone
"#,
        "once preserves nested Option::None as a yielded item",
    );
}

#[test]
fn construction_empty_and_repeat() {
    run_passed(
        r#"
import universe.iteration as iter

let empty = iter.empty<Int>()
let e1 = empty.next.isNone and empty.next.isNone

let repeated = iter.repeat<Int>(7).take(3)
let r1 = repeated.next.unwrap == 7 and repeated.next.unwrap == 7 and repeated.next.unwrap == 7 and repeated.next.isNone
let passed = e1 and r1
"#,
        "empty yields nothing and repeat yields repeated values",
    );
}

#[test]
fn construction_generate_is_lazy_and_preserves_absent_items() {
    run_passed(
        r#"
import universe.iteration as iter

let mut calls = 0
let generated = iter.generate<Option<Int>>(|| {
  calls = calls + 1
  None
})

let bounded = generated.take(0)
let zeroOk = bounded.next.isNone and calls == 0

let step: Option<Option<Int>> = generated.next
let passed = zeroOk and step.isSome and step.unwrap.isNone and calls == 1
"#,
        "generate is lazy and preserves Option::None items",
    );
}

#[test]
fn construction_unfold_advances_explicit_state() {
    run_passed(
        r#"
import universe.iteration as iter

let cursor = iter.unfold<Int, Int>(0, |state| {
  if state >= 3 { return None }
  Option::Some((value: state * 2, state: state + 1))
})

let passed = cursor.next.unwrap == 0 and cursor.next.unwrap == 2 and cursor.next.unwrap == 4 and cursor.next.isNone and cursor.next.isNone
"#,
        "unfold advances explicit state and terminates cleanly",
    );
}

#[test]
fn construction_unfold_infers_generic_arguments_without_explicit_type_args() {
    run_passed(
        r#"
import universe.iteration as iter

let a = iter.unfold(0, |n| if n >= 3 { None } else { Option::Some((value: n, state: n + 1)) })
let b = iter.unfold(0, |n| {
  if n >= 3 { return None }
  Option::Some((value: n * 10, state: n + 1))
})

let aOk = a.next.unwrap == 0 and a.next.unwrap == 1 and a.next.unwrap == 2 and a.next.isNone
let bOk = b.next.unwrap == 0 and b.next.unwrap == 10 and b.next.unwrap == 20 and b.next.isNone
let passed = aOk and bOk
"#,
        "unfold infers generic arguments for both if/else and early-return closures",
    );
}

#[test]
fn construction_indexed_source_stops_at_first_hole() {
    run_passed(
        r#"
import universe.iteration as iter

let mut calls = 0
let source: List<Int> = [10, 20, 30]
let cursor = iter.fromIndex<List<Int>, Int>(source, |values, index| {
  calls = calls + 1
  if index == 1 { return None }
  Option::Some(values[index])
})

let passed = calls == 0 and cursor.next.unwrap == 10 and cursor.next.isNone and cursor.next.isNone and calls == 2
"#,
        "fromIndex(_, _) stops permanently at first None hole",
    );
}

#[test]
fn error_pull_exception_does_not_exhaust() {
    run_passed(
        r#"
import universe.iteration as iter
from universe.diagnostic.argument import ArgumentError

let mut calls = 0
let cursor = iter.fromNext<Int>(|| {
  calls = calls + 1
  if calls == 1 { throw ArgumentError("producer failure") }
  Option::Some(8)
})

let mut raised = false
try {
  let _ = cursor.next
} catch error {
  raised = true
}

let passed = raised and cursor.next.unwrap == 8 and calls == 2
"#,
        "exception from pull callback propagates without exhausting cursor",
    );
}

#[test]
fn error_unfold_exception_does_not_replace_stored_state() {
    run_passed(
        r#"
import universe.iteration as iter
from universe.diagnostic.argument import ArgumentError

let mut calls = 0
let cursor = iter.unfold<Int, Int>(5, |state| {
  calls = calls + 1
  if calls == 1 { throw ArgumentError("transition failure") }
  Option::Some((value: state, state: state + 1))
})

let mut raised = false
try {
  let _ = cursor.next
} catch error {
  raised = true
}

let passed = raised and cursor.next.unwrap == 5 and cursor.next.unwrap == 6
"#,
        "exception from unfold transition does not overwrite stored state",
    );
}

#[test]
fn iterable_source_factory_creates_independent_cursors() {
    run_passed(
        r#"
import universe.iteration as iter
from universe.iteration import UnfoldIter

let mut factories = 0
let source = iter.iterable<UnfoldIter<Int, Int>>(|| {
  factories = factories + 1
  iter.unfold<Int, Int>(0, |state| {
    Option::Some((value: state, state: state + 1))
  })
})

let f0 = factories == 0
let left = source.iter
let right = source.iter
let passed = f0 and factories == 2 and left.next.unwrap == 0 and left.next.unwrap == 1 and right.next.unwrap == 0 and factories == 2
"#,
        "iterable factory creates independent cursors per iter read",
    );
}

#[test]
fn iterable_source_iter_on_cursor_shares_progress() {
    run_passed(
        r#"
import universe.iteration as iter

let cursor = iter.once<Int>(42)
let alias = cursor.iter
let passed = alias.next.unwrap == 42 and cursor.next.isNone
"#,
        "cursor.iter returns self and shares traversal progress",
    );
}

#[test]
fn iterable_source_for_consumes_factory_once() {
    run_passed(
        r#"
import universe.iteration as iter
from universe.iteration import UnfoldIter

let mut factories = 0
let source = iter.iterable<UnfoldIter<Option<Int>, Int>>(|| {
  factories = factories + 1
  iter.once<Int>(5)
})

let mut sum = 0
for value in source {
  sum = sum + value
}
let passed = sum == 5 and factories == 1
"#,
        "for loop over IterableSource invokes cursor factory exactly once",
    );
}

#[test]
fn sequential_cursor_observes_live_source_until_end() {
    run_passed(
        r#"
from universe.iteration import Iterate, SequentialSource, SequentialIter
import universe.iteration as iter

class TestSource<T>(_items: List<T>) {
  elementAt(_ index: Int) -> Option<T> {
    if index < 0 or index >= _items.size { return None }
    Option::Some(_items[index])
  }
}

impl<T> SequentialSource for TestSource<T> {
  type Element = T
}

impl<T> Iterate for TestSource<T> {
  type Item = T
  type Cursor = SequentialIter<TestSource<T>>

  iter -> SequentialIter<TestSource<T>> = self.sequentialCursor
}

let items = List<Int>()
items.append(1)
let source = TestSource<Int>(items: items)
let cursor = iter.fromIndex<TestSource<Int>>(source)

let v1 = cursor.next.unwrap == 1
items.append(2)
let v2 = cursor.next.unwrap == 2
let e1 = cursor.next.isNone
items.append(3)
let e2 = cursor.next.isNone
let fresh = source.iter.next.unwrap == 1
let passed = v1 and v2 and e1 and e2 and fresh
"#,
        "SequentialIter observes live growth until first None, then stays exhausted",
    );
}

#[test]
fn sequential_preserves_optional_items() {
    run_passed(
        r#"
from universe.iteration import Iterate, SequentialSource, SequentialIter

class TestSource<T>(_items: List<T>) {
  elementAt(_ index: Int) -> Option<T> {
    if index < 0 or index >= _items.size { return None }
    Option::Some(_items[index])
  }
}

impl<T> SequentialSource for TestSource<T> {
  type Element = T
}

impl<T> Iterate for TestSource<T> {
  type Item = T
  type Cursor = SequentialIter<TestSource<T>>

  iter -> SequentialIter<TestSource<T>> = self.sequentialCursor
}

let items = List<Option<Int>>()
let absent: Option<Int> = None
items.append(absent)
let source = TestSource<Option<Int>>(items: items)
let cursor = source.iter

let step: Option<Option<Int>> = cursor.next
let passed = step.isSome and step.unwrap.isNone and cursor.next.isNone
"#,
        "SequentialIter preserves nested Option::None items",
    );
}

#[test]
fn labeled_adapter_constructors_transform_and_filter() {
    run_passed(
        r#"
from universe.iteration import (
  Iter,
  IndexedCursor,
  MappedIter,
  MapWhileIter,
  FilterIter,
  FilterMapIter,
  FlatMapIter,
  FlattenIter,
  InspectIter,
)

class IntListCursor(let source: List<Int>) is IndexedCursor<List<Int>, Int>(source: source) {
  protected readAt(_ source: List<Int>, _ index: Int) -> Option<Int> {
    if index < 0 or index >= source.size then return None
    Option::Some(source[index])
  }
}

impl Iter for IntListCursor {
  type Item = Int
}

let nums: List<Int> = [1, 2, 3, 4]
let idxCur = IntListCursor(source: nums)
let mapped = MappedIter<IntListCursor, Int>(upstream: idxCur, mapper: |n: Int| { n * 10 })
let filtered = FilterIter(upstream: mapped, predicate: |n: Int| { n >= 20 })
let mut tapped = 0
let inspected = InspectIter(upstream: filtered, callback: |n: Int| { tapped += n })
let firstPipe = inspected.toList

let mapWhile = MapWhileIter(
  upstream: [1, 2, 3, 4].iter,
  mapper: |n: Int| { if n < 3 then Option::Some(n + 100) else None },
).toList

let filterMap = FilterMapIter(
  upstream: [1, 2, 3, 4].iter,
  mapper: |n: Int| { if n % 2 == 0 then Option::Some(n * 2) else None },
).toList

let flatMapped = FlatMapIter(upstream: [1, 2].iter, mapper: |n: Int| { [n, n * 10] }).toList
let flatIter = FlattenIter(upstream: [[7, 8], [9]].iter)
let f0 = flatIter.next.unwrap
let f1 = flatIter.next.unwrap
let f2 = flatIter.next.unwrap
let fDone = flatIter.next.isNone

let okPipe = firstPipe.join(",") == "20,30,40" and tapped == 90
let okTransform = mapWhile.join(",") == "101,102" and filterMap.join(",") == "4,8" and flatMapped.join(",") == "1,10,2,20" and f0 == 7 and f1 == 8 and f2 == 9 and fDone
let passed = okPipe and okTransform
"#,
        "labeled transform/filter/flatten/inspect adapter constructors execute cleanly",
    );
}

#[test]
fn labeled_adapter_constructors_window_and_combine() {
    run_passed(
        r#"
from universe.iteration import (
  ChainIter,
  SkipIter,
  SkipWhileIter,
  TakeIter,
  TakeWhileIter,
  IndexedIter,
  StrictZipIter,
)

let skipped = SkipIter(upstream: [10, 20, 30, 40, 50].iter, count: 1)
let taken = TakeIter(upstream: skipped, count: 2).toList
let chained = ChainIter(first: [1, 2].iter, second: [3].iter).toList
let skipWhile = SkipWhileIter(upstream: [1, 2, 3, 1].iter, predicate: |n: Int| { n < 3 }).toList
let takeWhile = TakeWhileIter(upstream: [1, 2, 3, 1].iter, predicate: |n: Int| { n < 3 }).toList

let idx = IndexedIter(upstream: [10, 20].iter)
let i0 = idx.next.unwrap
let i1 = idx.next.unwrap
let iDone = idx.next.isNone

let zip = StrictZipIter(left: [1, 2].iter, right: [10, 20].iter)
let z0 = zip.next.unwrap
let z1 = zip.next.unwrap
let zDone = zip.next.isNone

let okWindow = taken.join(",") == "20,30" and chained.join(",") == "1,2,3" and skipWhile.join(",") == "3,1" and takeWhile.join(",") == "1,2"
let okPairs = i0 == (0, 10) and i1 == (1, 20) and iDone and z0 == (1, 10) and z1 == (2, 20) and zDone
let passed = okWindow and okPairs
"#,
        "labeled window/combine adapter constructors execute cleanly",
    );
}

#[test]
fn labeled_cursor_and_source_constructors_direct() {
    run_passed(
        r#"
from universe.iteration import (
  PullIter,
  UnfoldIter,
  IndexedSourceIter,
  IterableSource,
)

let mut pulled = false
let pull = PullIter<Int>(produce: || {
  if pulled then return None
  pulled = true
  Option::Some(42)
})
let p0 = pull.next.unwrap
let pDone = pull.next.isNone

let unfold = UnfoldIter<Int, Int>(
  state: 1,
  transition: |s: Int| { if s > 2 then None else Option::Some((value: s, state: s + 1)) },
)
let u0 = unfold.next.unwrap
let u1 = unfold.next.unwrap
let uDone = unfold.next.isNone

let sourceList: List<Int> = [5, 6]
let indexedSrc = IndexedSourceIter<List<Int>, Int>(
  source: sourceList,
  read: |src: List<Int>, i: Int| { if i >= src.size then None else Option::Some(src[i]) },
)
let s0 = indexedSrc.next.unwrap
let s1 = indexedSrc.next.unwrap
let sDone = indexedSrc.next.isNone

let iterableSrc = IterableSource(create: || { [8, 9].iter })
let it = iterableSrc.iter
let f0 = it.next.unwrap
let f1 = it.next.unwrap
let fDone = it.next.isNone

let passed = p0 == 42 and pDone and u0 == 1 and u1 == 2 and uDone and s0 == 5 and s1 == 6 and sDone and f0 == 8 and f1 == 9 and fDone
"#,
        "labeled PullIter/UnfoldIter/IndexedSourceIter/IterableSource direct constructors execute cleanly",
    );
}

#[test]
fn versioned_checked_before_reading_and_not_after_exhaustion() {
    run_passed(
        r#"
from universe.iteration import VersionedIter
from universe.diagnostic.argument import ArgumentError

let source: List<Int> = [10]
let mut version = 0
let mut validations = 0
let cursor = VersionedIter<List<Int>, Int>(
  source: source,
  version: version,
  validate: |_: List<Int>, captured: Int| {
    validations = validations + 1
    if captured != version {
      throw ArgumentError("invalidated traversal")
    }
    ()
  },
  read: |values: List<Int>, index: Int| {
    if index >= values.size then None else Option::Some(values[index])
  },
)

let v0 = validations == 0
let item = cursor.next.unwrap == 10
let e1 = cursor.next.isNone
let v2 = validations == 2
version = 1
let e2 = cursor.next.isNone
let v2After = validations == 2
let passed = v0 and item and e1 and v2 and e2 and v2After
"#,
        "VersionedIter validates before each active read and skips validation after exhaustion",
    );
}

#[test]
fn versioned_active_mismatch_prevents_read() {
    run_passed(
        r#"
from universe.iteration import VersionedIter
from universe.diagnostic.argument import ArgumentError

let source: List<Int> = [10]
let mut version = 0
let mut reads = 0
let cursor = VersionedIter<List<Int>, Int>(
  source: source,
  version: version,
  validate: |_: List<Int>, captured: Int| {
    if captured != version {
      throw ArgumentError("invalidated traversal")
    }
    ()
  },
  read: |values: List<Int>, index: Int| {
    reads = reads + 1
    if index >= values.size then None else Option::Some(values[index])
  },
)

version = 1
let mut raised = false
try {
  let _ = cursor.next
} catch error {
  raised = true
}
let passed = raised and reads == 0
"#,
        "VersionedIter propagates active version mismatch without invoking read",
    );
}
