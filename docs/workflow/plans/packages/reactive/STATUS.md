# Reactive implementation and verification

The staged package has Telos implementations for M1–M5, including the generic factories. The active library is `FOCUSED_TESTED`. The full public surface remains `BASELINE_BLOCKED`. Its additional modules compile only as far as the current upstream toolchain allows. Activation, full conformance, release and workspace verification remain open. See the [upstream patch plan](upstream/REACTUP.C1.P1.md) and [checkpoint](upstream/CHECKPOINT.md).

This record covers work in [pkg](pkg/README.md) on the consolidation candidate at `201284b75` plus its working tree, updated 2026-12-30. The user chose to keep this change inside the staged package and preserve the blocked contracts. The [specification](spec/README.md) remains the acceptance criterion. The compiler, Universe, other packages and workspace membership were left alone. Promotion to `packages/reactive` is pending.

## What works

| Milestone | Implementation and evidence | Remaining gate |
|---|---|---|
| M1 | The [runtime](pkg/src/graph/runtime.telos) uses generational arenas, an iterative invalidation queue, ordered reads and deduplicated edges. Untracked blocks preserve computed purity. Failed batches and effect waves release their queues. [Scopes](pkg/src/scope/scope.telos) and effects attempt all cleanups in reverse order. The four [generated properties](pkg/tests/src/property_test.telos) passed. | Static mutation through a read constraint still compiles. |
| M2 | [Typed proxies](pkg/src/proxy/README.md) check the target bound, route all five selector kinds, isolate positional and labeled index tuples, batch actions and deliver watcher snapshots. Stacked and nested proxies, stale handles, failed setters and concrete attenuation have VM tests. | The [read-only](pkg/src/proxy/readonly.telos) and [observable](pkg/src/proxy/observable.telos) factories are present. Generic proof, forwarding, exact selector loading, static setter rejection and allocation evidence remain open. |
| M3 | [ComputedResults](pkg/src/transform/results.telos) maps pure sends to disposable `Computed<T>` results. [signalize](pkg/src/transform/signalize.telos) is public and maps every call of a generic protocol to a `ReadOnlySignal<T>`. The tests exercise deferred evaluation, labeled arguments, invalidation, memoization, read-only authority, stacking over a proxy and scope ownership. | [Lifting](pkg/src/transform/pipeline.telos) lowers inputs during evaluation. It needs nonidentity argument maps and `LowerArguments`. |
| M4 | [Nominal classes](pkg/tests/src/attr_test.telos) use `@reactive`, `@computed`, `@action` and `@untracked`, also from a separate consumer project. The [cross-mode diamonds](pkg/tests/src/interop_test.telos) check both arms and include an attributed property. | A subclass and its base cannot both declare `@reactive` properties reliably. Composition with `@clamped` waits for the external demo package. |
| M5 | [Examples](pkg/examples/README.md), [guides](pkg/docs/README.md), the [CLI](pkg/src/bin/README.md) and six [benchmarks](pkg/bench/README.md) are present. | Full measurements, consumer conformance, workspace regression checks and promotion remain open. |

## Decisions at the package boundary

- [Proxy specification §6](spec/proxy-interception.md) defines shallow composition. A returned child keeps its identity. A separate reactive child can be stored explicitly. The tests distinguish writes through the proxy from changes made through a raw alias.
- The interceptor checks write permission before calling the target and publishes only after a successful setter. Key identity uses a normalized selector and the index tuple with the assigned value removed. No string rendering of index values is needed. Integer, string and symbol indices contribute to the hash. Other index types can collide and require key comparison.
- [Watcher delivery](pkg/src/proxy/watchers.telos) uses `state.observation.Subscription` tokens issued by `Emitter.subscribe`. The runtime selects active callbacks once per proxy wave. Using `Emitter.emit` directly in a separate probe failed with `expected (), got None as the result of ensure(_)` in the state dispatch path. Inactive entries are pruned on a later registration, write or disposal.
- The interceptor keeps `Invocation` on the calling stack and skips member-key construction for untracked reads. Universe's [Invocation.selector](../../../../../packages/universe/src/callable/dispatch.telos) reads `self.message.selector`. No heap allocation measurement establishes REACT-I17. The member count checks establish only that unused keys allocate no member signals.
- `@reactive` replaces a property's physical storage through Universe's `StorageRepresentation<T>`. The [specification](spec/attributes.md#31-reactive-mutable-property-transform) instead transforms `target.getter` and `target.setter`, which `MutablePropertyTarget` does not provide. Observable behavior differs for direct stores. A store through the backing field, such as `_units = 2` inside the class, also counts as a write. This includes a constructor that reassigns a property with a default, so a computed value cannot construct such an object. A second, empty hook on `MutablePropertyTarget` keeps the specified rejection of immutable properties. It also rejects private fields.
- `Signalized<S>` maps results to the `ReadOnlySignal` class. The [specification](spec/transforming-proxies.md#1-type-level-surface-transformations) names the `ReadSignal` trait, which cannot fill a value slot today. The class implements that trait and has neither `set` nor `dispose`. `Computed` gained `asReadOnly` for this. The two trait-based spellings remain separate upstream probes.
- `ComputedResults` and `SignalizingTransformer` capture the typed transformation and arguments. Their deferred closures call `t.proceed(with: args)`. A direct `t.continuation.call(with: args)` probe failed the `ArmOf` constraint. `ComputedResults` exposes disposal. A signalized result is released by its scope.
- Source and computed constructors use `of` for `Eq` values and `byIdentity` for unconstrained values. The signal's `asReadOnly` wrapper only implements read operations. Runtime failures use subclasses of `ReactiveError`.

## Invariant coverage

The [normative matrix](spec/verification-and-conformance.md) gives the intended oracles. The following groups map those requirements to the current tests.

| REACT identifiers | Evidence and limitations |
|---|---|
| I01–I04, I25, I28 | [Core](pkg/tests/src/core_test.telos), key-domain rejection and the two signal read fixtures. I02 lacks static rejection. |
| I05–I10, I26, I27 | [Graph](pkg/tests/src/graph_test.telos) and [properties](pkg/tests/src/property_test.telos) cover push, ordered pull, pruning, purity, cycles, batching and exceptions. |
| I11–I12 | [Scope](pkg/tests/src/scope_test.telos), retained stale handles across slot reuse and cancellation during cleanup. |
| I13–I16 | [Proxy tests](pkg/tests/src/proxy_test.telos) and two target-proof rejections. Tests exercise single, multiple and mixed positional/labeled indices. For a setter, the assigned value follows the positional indices and precedes the labels. The key retains the labels and drops only that value. |
| I17–I19 | Untracked member counts and concrete capability confinement have runtime evidence. Heap behavior, generic confinement and the merged surface remain open. |
| I20–I21 | [Transformation tests](pkg/tests/src/transform_test.telos) and the external `signalize_test` cover I20 with the class-based result map. I21 remains blocked. |
| I22–I23 | [Attributes](pkg/tests/src/attr_test.telos) and [interoperation](pkg/tests/src/interop_test.telos) cover all four attributes and every public mode. Attributed properties on two levels of a hierarchy and clamping remain blocked. |
| I24 | The deterministic properties passed. The full conformance and measurement gate remains open. |

## Compiler and consumer gates

[verify_contracts.py](pkg/tests/verify_contracts.py) and its [provider selector](pkg/tests/surfaces.py) exercised 36 unique cases on 2026-12-30, in three groups with isolated provider copies. Seven met their expectations. The remaining 29 include clients blocked while their provider compiles. They do not represent 29 independent causes. These cases are separate from the VM catalog. For each fixture see the [exact command, first failure and owner](upstream/REACTUP.C1.P1.md#reproducer-ledger).

| Group | Observation |
|---|---|
| Passing cases | `attr_test` and `signalize_test` compile and run as external consumers. `cross_domain_key` produced `type.call.argument_mismatch`, `computed_on_mutable_field` and `reactive_on_immutable_property` produced `attribute.illegal-target`, and both invalid proxy targets produced `type.generic.constraint_unsatisfied`. |
| Read capabilities | `write_on_read_signal` and `readonly_setter_call` checked successfully despite forbidden mutations. The generic read-only factories run into missing selector patterns, row subtraction and `type.proxy.attenuation_surface_not_ground`. The VM separately confines concrete capabilities. |
| Observable surface | The merge alias is exported. Parsing `forward S to _target` fails before collision checking. Exact control patterns independently fail materialization on loading `#version`. |
| Mapped calls | The package no longer depends on an existential type map. `any ReadSignal<T>` in a type alias still loses the scoped `T`, and the [bare trait spelling](pkg/tests/contracts/transformed_surfaces.telos) remains an unresolved language question. An escaped continuation loses the `ArmOf` proof. Nonidentity argument maps are rejected and Universe lacks `LowerArguments` and `lowered(using:)`. |
| Annotated views | A call whose expected type is a transformed surface compiles, then raises `UndefinedVariable` for its own callee. The [fixture](pkg/tests/contracts/transformed_context_test.telos) has a passing inferred control and needs no reactive import. The package binds each view before returning it. |
| Inherited storage | With represented fields in both a class and its subclass, inherited writes skip the representation in a varying subset of runs. The [fixture](pkg/tests/contracts/inherited_storage_test.telos) needs no reactive import. `telos-core/src/artifact/materialize.rs` documents an ancestor-first pass over `artifact_preallocated_classes`, but that field is a `HashMap`. A subclass installed first copies no parent entries and is then skipped. This cause comes from reading the source and has not been tested with a fix. |
| Attribute hooks | A setter projection from `MutablePropertyTarget` still attempts a Dynamic send during static evaluation. `@reactive` no longer needs it. The external attributes demo fails on field target and generic argument kinds. |
| Independent runtime cases | The checker gives `while` the type Unit. The loop emits `Nil`, and trailing `ensure` restores the resulting `None` at a Unit boundary in state dispatch. Trait-only hashing fails. Captured loop bindings and an inherent tuple match fail executable validation. |
| Combined consumer | [all_modes_test](pkg/tests/contracts/all_modes_test.telos) brings the observable, read-only, signalizing, lifting and attributed property paths together. The provider stops at the forwarding declaration. |

The normal public module roots omit the upstream-dependent factories so importing the working portions stays possible. Tests inject the exact exposure and export declarations into temporary copies. No implementation bodies are replaced. [T19](upstream/REACTUP.C1.P1.md#t19--activate-and-certify-the-ordinary-consumer-surface) requires the ordinary exports after all provider and consumer gates pass.

## Verification and handoff

Use the [package setup](pkg/README.md) and [verification commands](pkg/tests/README.md). The debug Archon binary and this checkout's `artifacts/universe.telosc` ran the actual Archon test target. No alternate Universe artifact was necessary.

- `archon check --locked --offline` reported zero errors. The `invariants` target passed **63 of 63** with zero failures or skips. It ran as eight filtered groups with `--seed 20261229 --timeout 0 --locked --offline`, so no single unfiltered run was recorded. This includes 12 proxy, 9 attribute, 7 transformation and 2 cross-mode tests. The attribute group passed three times in a row. The generated tests used seed root 20261229, 100 examples per property and zero discarded examples. The DAG oracle checked every derived value after each of 20 write steps per graph.
- All seven [examples](pkg/examples/README.md) ran again, including the original 16-check driver. The checkout example printed `[1500, 4250]` cents. All six smoke workloads passed, including the comparison of signal, proxy and attributed property.
- The earlier [full measurements](pkg/bench/README.md) used ten warmups and fifty measured samples on the debug VM. The 5,000-key map reran one of 1,000 observers per write, with median 167,755 µs. Same-parity writes skipped the 499 downstream evaluators in the 500-node chain, with median 5,474,015 µs. These timings describe this checkout under concurrent load. They do not establish asymptotic performance.
- The full [mode comparison](pkg/bench/attr_vs_proxy.telos) completed. Median time per write with one observer was 43,785 µs for a signal, 163,440 µs for a proxy and 35,014 µs for an attributed property. The debug VM ran beside other jobs, so treat the order of magnitude as the only result.
- The full `diamond_1000`, `wide_fanout` and `proxy_hot_read` runs were stopped at a 180-second limit per workload (exit 143). Their small smoke assertions passed. No full-size latency or throughput result is available for those three.
- The [selector-deletion check](pkg/tests/verify_rebuild.py) passed initial, warm and cold builds. It verifies successful exits. It does not inspect internal query products.

The user limited this change to the reactive directory. Follow [G1](upstream/REACTUP.C1.P1.md#g1--baseline-and-authority) before modifying upstream owners. Keep the full provider, negative consumers, heap counters, source-denied execution, timings and workspace promotion as distinct gates.
