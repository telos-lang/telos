# Performance attribution

Status: source attribution established for opt.runtime.typing-authority through opt.runtime.type-relations-and-membership; release ranking remains open.

## Current evidence

### Correctness

Historical current-HEAD evidence in `t10.2-qualified-inherited-reflection.txt` recorded a source-denied inherited generic reflection failure while reifying `Any.doesNotUnderstand(_)`. Concurrent dirty-tree work subsequently introduced `ArtifactReceiverAuthority`, which routes nominal receiver hierarchy and owner snapshots across the installed artifact prefix.

A fresh rerun with the module-qualified filter executed the intended fixture and passed 1/1. The first fresh command used `--exact` with an incomplete name and selected zero tests; it is explicitly excluded as evidence. The passing debug fixture took 119.43 seconds, which is correctness qualification only and must not be used as a performance baseline.

The nominal cross-package reproducer is therefore superseded. Broader authority work remains source-confirmed because associated projection and ground conformance consumers still select the newest semantic snapshot directly, while the new nominal authority explicitly does not yet compose all trait proof authority.

### Source-confirmed work

| Path | Counter/instrumentation already present | Verified structural work |
|---|---|---|
| `build_hierarchy` | `RuntimeHierarchyBuilds` | Scans every pool and declaration. |
| RuntimeTypes construction | `RuntimeTypeAdapterConstructions` | General no-snapshot adapters preintern all parameters. |
| Binding recipes | request/hit/miss/instantiation counters | Template recipes instantiate on each call; closed recipes have a cache. |
| Callable specialization | request/hit/miss counters | Cache exists; generic/inherited miss still depends on semantic authority/hierarchy. |
| Overlay commit | `RuntimeOverlayTypeNodesCommitted` | Counts committed nodes, not retained bytes. |
| Type environment interning | request/created counters | Distinguishes canonical reuse from novel retained environments. |

## What is not measured yet

No release-mode data in this batch establishes:

- fraction of real calls using Template recipes;
- fraction of calls requiring constrained conformance materialization;
- wall-clock share of hierarchy construction;
- memory growth slope of type/conformance/existential arenas;
- effect of unrelated installed declarations on fixed relation operations;
- RSS reduction from payload sharing;
- package-level speedup attributable to runtime typing changes.

Debug qualification timings in historical logs are useful for reproducing blockers, not for ranking optimizations.

## Next discriminating measurements

1. **World-size independence:** execute the same warmed subtype and type-form operation with 100, 1,000 and 10,000 unrelated declarations. Record hierarchy builds, adapter constructions, parameter translations and relation-pair count.
2. **Template call reuse:** repeat one complete caller-relative template call 100 times under a fixed parent and authority. Record recipe instantiations, environment entries and overlay commits.
3. **Constrained call reuse:** repeat one exact trait-constrained call with fixed caller/constructor evidence and dispatch capture. Record proof invocations, slot-node materializations and environment entries.
4. **Novel metadata growth:** run ten batches of distinct valid runtime type/evidence products and record retained entries/bytes separately from guest heap.
5. **Cross-package reflection:** retain the failing source-denied fixture as the correctness gate; performance counters are meaningful only after it reaches the intended execution and assertions.

Do not attach speedup targets until these measurements establish a baseline and dominant component.


## VM dispatch and control source attribution

The second verification batch established additional source-confirmed work without assigning wall-clock magnitude.

| Path | Current repeated work | Measurement needed |
|---|---|---|
| Typed route selection | Per-call arm/slot/diagnostic validation plus temporary vectors and sorts | Route-plan validation count, slots sorted, diagnostic rows scanned, allocations per warm call |
| Allocation-limited execution | Full live-object byte refresh every 256 charged steps | Scan count and objects visited as unrelated live heap grows |
| Reactor ingress | Safepoint entry each opcode; channel probe even with no active source; zero-timeout OS poll when active | try_recv count, OS poll count, throughput and p50/p95/p99 completion latency |
| GC accounting | Object-count trigger; mutation-stale byte gauge; post-sweep full estimate pass | Gauge error versus reference recompute, byte/object pressure, collection scan cost |

A pure controlled loop with fixed guest behavior and 100, 1,000 and 10,000 unrelated live objects is the smallest discriminator for opt.runtime.interpreter-safepoints-and-execution-control. A typed route fixture with fixed actual values and 1, 8, 32 and 128 arms isolates opt.runtime.dispatch-route-and-family-execution without conflating semantic relation work. opt.heap.guest-allocation-and-collection needs both many-small-object and few-large-mutable-object workloads.


## Additional source-confirmed work

| Ticket | Confirmed work | What remains unmeasured |
|---|---|---|
| opt.artifact.installation-and-runtime-projection | Full dispatch class map cloned on each recapture | Recapture frequency, copied entries, actual snapshot backing retained solely for runtime |
| opt.data.collections-text-and-iterator-allocation | String extraction clones UTF-8 buffers; concatenation clones both operands; rawJoin copies its whole input list | Bytes copied in parser/Ecom workloads; iterator product escape rate |
| opt.frontend.tokenization-and-parser-locality | Native token consumption clones tokens even for discard-only `eat` | Payload bytes, repeated parse frequency, guest lookahead revisit count |
| opt.bytecode.lowering-and-executable-footprint | Two cache cells stored per opcode; lexical local resolution reverse-scans locals | Executable bytes saved by sparse/compact layout, typical local counts/probes |
| opt.runtime.numeric-native-boundaries-and-value-operations | Heap large integers cloned at native extraction boundaries | Limb-copy bytes and fraction of numeric time; whether immediate lanes dominate |

These items are suitable for structural counters before wall-clock micro-optimization. None should be promoted over correctness or opt.semantic.constructor-position-uniqueness solely because a source copy exists.


## Fresh correctness qualification during this audit

These are debug correctness runs, not performance baselines:

| Fixture | Result | Interpretation |
|---|---|---|
| inherited generic reflection, source-denied | PASS 1/1 | Historical nominal receiver authority failure is superseded. |
| specialized value-indexed static getter, source-denied | PASS 1/1 | Latest focused getter correction reaches intended runtime result. |
| open proof resolver, source-denied provider | FAIL 0/1 | `Product<Int, String>` static application raises during consumer compilation. |
| portable static definition descriptor values | FAIL 0/1 | `Generic` lacks the expected canonical Value node. |

The first inherited-reflection command used `--exact` with an incomplete module-qualified name and selected zero tests; it is excluded from evidence. Full Ecom was not rerun after the getter correction. None of these debug durations is used to rank optimization work.
