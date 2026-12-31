# Verification, Conformance Matrix, and Benchmark Specification

- **Owns:** Complete invariant traceability (`REACT-I01`–`REACT-I28`), positive runtime conformance suites, `hypothesis` deterministic property-based verification specifications, negative compile-time rejection fixtures, and micro-benchmark methodology (`REACT-I24`).
- **Modules / Paths:** `pkg/tests/src/`, `pkg/tests/negative/`, `pkg/bench/`
- **Related chapters:** [README.md](README.md), [core-types-and-errors.md](core-types-and-errors.md), [graph-and-propagation.md](graph-and-propagation.md), [proxy-interception.md](proxy-interception.md), [transforming-proxies.md](transforming-proxies.md), [attributes.md](attributes.md).
- **Upstream contracts:** `examples/ecom/src/generated_properties.telos`, `examples/ecom/verification/negative/`, `packages/slotmap/tests/src/property-test.telos`.

---

## 1. Normative Invariant Traceability Matrix (`REACT-I01`–`REACT-I28`)

Every normative invariant registered in [spec/README.md](README.md) must have at least one discriminating fixture that fails if the invariant is violated:

| Invariant | Positive Runtime / Property Fixture | Negative Compile-Time Fixture | Milestone |
|---|---|---|---|
| `REACT-I01` | `core_test::phantomDomainIsolation` | `negative/cross_domain_key.telos` | M1 |
| `REACT-I02` | `core_test::readSignalExposesNoWriter` | `negative/write_on_read_signal.telos` | M1 |
| `REACT-I03` | `core_test::epochAdvancesMonotonicallyOnCommittedWrites` | — | M1 |
| `REACT-I04` | `core_test::eqPolicySuppressesEquivalentPropagation` | — | M1 |
| `REACT-I05` | `graph_test::pushPhaseRunsZeroUserClosures` | — | M1 |
| `REACT-I06` | `graph_test::checkNodeEarlyCutoffSkipsRecompute` | — | M1 |
| `REACT-I07` | `graph_test::diamondFlushesSinkEffectExactlyOnce`, `property_test::generatedDiamondSingleFlush` | — | M1 |
| `REACT-I08` | `graph_test::exceptionsUnwindTrackingBatchAndFlushStacks`, `property_test::generatedUnwindIntegrity` | — | M1 |
| `REACT-I09` | `graph_test::directAndIndirectCyclesRaiseCycleDetected` | — | M1 |
| `REACT-I10` | `graph_test::writeInsideComputedRaisesError` | — | M1 |
| `REACT-I11` | `scope_test::scopeDisposalIsIdempotentAndStrictLifo` | — | M1 |
| `REACT-I12` | `scope_test::disposedHandlesFailClosedWithoutAliasing`, `property_test::generatedGenerationalAba` | — | M1 |
| `REACT-I13` | `proxy_test::reactiveProxySatisfiesTargetProof` | `negative/dynamic_proxy_target.telos`, `negative/unmatched_proxy_surface.telos` | M2 |
| `REACT-I14` | `proxy_test::fiveWaySelectorPartitionAndRootLocal` | — | M2 |
| `REACT-I15` | `proxy_test::setterAndMultiIndexSubscriptKeyIsolation` | — | M2 |
| `REACT-I16` | `proxy_test::actionsAutoBatchAndCoalesceWatchers` | — | M2 |
| `REACT-I17` | `proxy_test::untrackedGetterSkipsSignalAllocation`, `bench/proxy_hot_read.telos` | — | M2 / M5 |
| `REACT-I18` | `proxy_test::readonlyViewConfinesDynamicAndFinalSetters` | `negative/readonly_setter_call.telos` | M2 |
| `REACT-I19` | `proxy_test::observableCarrierDischargesTargetProof` | `negative/observable_selector_collision.telos` | M2 |
| `REACT-I20` | `transform_test::signalizedLiftsEveryValidProtocol` | — | M3 |
| `REACT-I21` | `transform_test::reactivePipelineDeferredLowering` | `negative/ambiguous_pipeline_overload.telos` | M3 |
| `REACT-I22` | `attr_test::nominalIdentityAndPerReceiverLayoutIsolation` | `negative/computed_on_mutable_field.telos` | M4 |
| `REACT-I23` | `attr_test::crossModeDiamondExplicitProxyTransformAttr` | — | M4 |
| `REACT-I24` | Full CI execution of `tests/src/**`, `tests/negative/**`, `bench/**` | All `tests/negative/*.telos` | M5 |
| `REACT-I25` | `core_test::separateRuntimesNeverCrossTrack` | — | M1 |
| `REACT-I26` | `graph_test::conditionalBranchDropsUnusedSubscriptions` | — | M1 |
| `REACT-I27` | `graph_test::reentrantEffectLoopRaisesLimitExceeded` | — | M1 |
| `REACT-I28` | `core_test::unconstrainedSignalUsesIdentityPolicy` | — | M1 |

---

## 2. Deterministic `hypothesis` Property-Based Verification (`pkg/tests/src/property_test.telos`)

Mirroring `examples/ecom/src/generated_properties.telos` and `packages/slotmap/tests/src/property-test.telos`, all property suites run under a fixed `TestContext` (`seedRoot: 20261229`) with `Settings.with(maxExamples: 100, maxDiscards: 0, maxShrinkEvaluations: 500, maxAcceptedShrinks: 100)`.

### 2.1 Property 1: Random DAG Incremental-vs-Oracle Equivalence
- **Generator:** Produces a layered DAG of $S \in [2, 8]$ source `Signal<Int>` nodes and $C \in [4, 24]$ derived `Computed<Int>` nodes. Each computed node at layer $L$ combines 1–3 randomly selected nodes from layers $< L$ using either:
  - an arithmetic combinator (`a + b`, `a * 2 - b`),
  - a constant-cutoff projection (`(a + b) % 3`, stressing `REACT-I06`), or
  - a dynamic branch (`if (cond % 2 == 0) then left else right`, stressing `REACT-I26`).
- **Workload:** Applies a generated sequence of 20 single writes and `batch` transactions.
- **Assertion:** After every step, every `Computed.get()` equals a pure, non-incremental reference oracle evaluated directly from the current source signal values.

### 2.2 Property 2: Multi-Layer Diamond Single-Flush Guarantee (`REACT-I07`)
- **Generator:** Builds a $k$-layer diamond lattice ($k \in [1, 12]$) feeding one sink `Effect` that increments `flushCount` and records whether `left.get() - right.get()` matches the exact mathematical invariant.
- **Assertion:** Every outermost `batch` increments `flushCount` by at most `1` (or `0` when early cutoff holds), and the sink `Effect` never observes an inconsistent pair `(left, right)`.

### 2.3 Property 3: Generational ABA Immunity (`REACT-I12`)
- **Generator:** Generates interleaved operations (`CreateSignal`, `CreateComputed`, `Dispose(handle)`, `Read(handle)`, `Write(handle, v)`), deliberately retaining disposed handles across subsequent allocations that reuse the same `SlotMap` index.
- **Assertion:** Reading or writing any retained pre-disposal handle always raises `ReactiveError::DisposedNode` and never mutates or reads a newly allocated node.

### 2.4 Property 4: Exception Unwind Integrity (`REACT-I08`)
- **Generator:** Injects deterministic throws inside `Computed` evaluators, `Effect` callbacks, and `batch` bodies at arbitrary nesting depths.
- **Assertion:** After catching each thrown exception, `runtime.isTracking == false`, `runtime.batchDepth == 0`, `runtime.isFlushing == false`, and a subsequent healthy write propagates accurately to all non-throwing observers.

---

## 3. Negative Compile-Time Verification Suite (`pkg/tests/negative/`)

Mirroring `examples/ecom/verification/negative/`, each fixture must fail typechecking with the expected static error class (never compiling or deferring to a runtime cast):

| Fixture | Minimal Trigger | Expected Static Rejection |
|---|---|---|
| `cross_domain_key.telos` | `fn takesComputed(_ id: ComputedId)` called with `signal.id` | Type mismatch: `SlotKey<SignalTag>` vs. `SlotKey<ComputedTag>` (`REACT-I01`) |
| `write_on_read_signal.telos` | `let ro: ReadSignal<Int> = sig.asReadOnly; ro.set(1)` | Missing selector `#set(_)` on `ReadSignal<Int>` (`REACT-I02`) |
| `dynamic_proxy_target.telos` | `let d: Dynamic = Cart(); reactive<CartSurface, Dynamic>(of: d)` | `PROXY-TARGET-NOT-DYNAMIC` (`REACT-I13`) |
| `unmatched_proxy_surface.telos` | `reactive<CartSurface, Account>(of: acct)` | Subtype failure `Account </: CartSurface` (`PROXY-TARGET-PROOF`, `REACT-I13`) |
| `readonly_setter_call.telos` | `let ro = readonlyView<CartSurface>(cart); ro.items = 5` | Missing selector `#items=(_)` on closed `ReadOnlySurface<CartSurface>` (`REACT-I18`) |
| `observable_selector_collision.telos` | `observable<DocWithVersion, Doc>(of: doc)` where `Doc` declares `version -> String` | `S::Merge<ObservableSurface>` incompatible shared selector `#version` (`REACT-I19`) |
| `ambiguous_pipeline_overload.telos` | `liftPipeline<AmbiguousFormatter, Impl>(of: impl)` | `XFORM-ADMITTED` / `ROUTE-APPLIED-MEET` failure at `ReadSignal<Never>` (`REACT-I21`) |
| `computed_on_mutable_field.telos` | `@computed mut _x: Int = 0` | ATTR001 target mismatch: `GetterTarget` required (`REACT-I22`) |

---

## 4. Micro-Benchmark Suite Specification (`pkg/bench/`)

All benchmarks run via `pkg/src/bin/main.telos` with a fixed warmup phase (10 iterations) followed by 50 measured iterations, reporting median latency (µs), throughput (ops/sec), and assertion checks that correctness invariants held during measurement:

| Benchmark File | Topology / Workload | Correctness Assertion | Performance Goal |
|---|---|---|---|
| `diamond_1000.telos` | 1,000-layer diamond chain, 1 source write | Sink `Effect` executes exactly `1` time per write | Linear $O(N)$ push + pull (no exponential blowup) |
| `wide_fanout.telos` | 1 source → 10,000 `Computed` → 1 sink `Effect` | Sink sum matches exact oracle | Linear $O(N)$ push + pull |
| `early_cutoff.telos` | 500-deep chain; layer 1 computes `x % 2` (constant output) | Layers 2..500 execute `0` times on same-parity writes | $O(1)$ recomputation cost regardless of depth |
| `proxy_hot_read.telos` | 100,000 untracked & tracked getter reads through `Proxy<S>` | Return values match raw target | Untracked reads incur zero signal-map allocations (`REACT-I17`) |
| `attr_vs_proxy.telos` | Side-by-side `@reactive` nominal class vs. `Proxy<S>` vs. explicit `Signal<T>` | Identical reactive outputs across all three modes | Quantifies mediation overhead baseline for optimization tracking |
| `subscript_map.telos` | 5,000-key subscripted container, mutating 1 key with 1,000 key-specific effects | Exactly `1` effect runs per single-key write | $O(1)$ per-key invalidation (`REACT-I15`) |
