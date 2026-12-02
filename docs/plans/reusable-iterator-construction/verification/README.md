# Verification

| ID | Requirement |
|---|---|
| V01 | Exact Item/Cursor, generic consumers, Vector<T,N>, labeled entries |
| V02 | Nested Option: Some(None), Some(Some(x)), outer None through all constructors, artifacts |
| V03 | Lazy construction, exact producer calls, take(0) untouched |
| V04 | Sticky None even if callback could produce again; no post-end invocation |
| V05 | State transition commit, finite linked source, Fibonacci, exception before commit |
| V06 | Producer/read/step/factory errors propagate; no fabricated end or rollback promise |
| V07 | cursor.iter identity, factory invoked once per read, fresh independent vs shared state |
| V08 | Empty/single/many, holes end, negative capability access, index advance/overflow |
| V09 | List/Buffer growth/shrink/replace per contract, no resurrection |
| V10 | Fail-fast before first read, next, boundary before None, after exhaustion, noninvalidating mutation |
| V11 | Infinite repeat/generate/unfold bounded by take and invocation counts |
| V12 | map/filter/filterMap/flatMap/flatten/chain/skip/take/indexed/strict zip, fold/collect/for |
| V13 | Negative generic bound, transition mismatch, callable arity/labels/result |
| V14 | Existing Iter blanket, explicit source evidence, overlap rejection, refined unique evidence if ratified |
| V15 | Captured receiver/state, typed Family/Method/call object, live replacement and access |
| V16 | Nominal cursor imports, exact associated types, reflection/artifact/incremental replay |
| V17 | Existing range positive/negative diagnostics, Map/Set order, Bag multiplicity |
| V18 | Universe generation/check/bootstrap, clean artifact consumption |

Use actual fixture harness under telos-core/tests/fixtures/language/iterator/
and iteration/collections. Preserve existing expected outputs and negative
diagnostics. Add semantic unit tests when compiler fixes are necessary.
Verify for evaluates iter once and static structural traversal unchanged.

Integration: examples/ecom, packages/http, packages/telos-parser (if present),
collection/functional clients; typed lazy token/line production, state machine,
entry products, custom source. Baseline unrelated package blockers, reduce,
file tasks rather than hide with refactors.

## Performance

Same hardware/profile/Universe artifact/dispatch config. Warmup, repeat, median
and spread, allocations/element, GC, throughput, peak state, dispatch counts.
Compare dedicated/native, capability, indexed callback and unfold on small/large
scans, empty/one, construction, first item, optional access, mutable/fail-fast,
Map/Set, projection and chains. Reuse COLL007 P17/P18 and iteration specialization
probes, docs/perf. No asymptotic regression or new whole-source materialization.
Investigate reproducible >5% hot-path loss or new per-item allocations (proposed
trigger, not ratified SLA); retain specialized path if unexplained.

Discover actual Cargo/harness commands and current collection scripts. Candidate
gates cargo test -p telos-semantic, cargo test -p telos-core --test core,
parser if syntax changes; run actual native-surface check if affected and
Universe compile/bootstrap. Record exact command/output, no assumed pass.

## Shared base and module API gates

- Abstract instantiation rejected; exact super initializer required; inherited
  fields initialized once; final next/pull cannot be overridden; protected hooks
  inaccessible externally; concrete overrides preserve visibility.
- Explicit leaf Iter witness resolves inherited next with correct Item; generic
  base evidence inheritance is separately probed; projected superclass exact
  type and const arguments survive artifacts.
- StatefulCursor transition commits before yield; callback errors and inner
  None do not terminate. Custom closure-free Fibonacci subclass.
- Module alias and selector imports agree; both fromIndex selectors exported
  across barrels, no leakage into root prelude, generic result inference and
  module behavior reflection agree.
- Default sequentialCursor fresh per read; no automatic Iterate until ratified.
- Compare old dedicated path against one/two inherited hook sends, measure
  allocation, field layout, specialization and dispatch invalidation.
