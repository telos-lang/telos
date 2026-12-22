> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 22 · Select method metadata by declaration within each pool

Canonical owner [T0201](../../../../../../tasks/open/opt.runtime.pool-callable-candidate-index.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

Likely large win for executable builds. The cold control bootstrapped three VMs for dependency publication. [04](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) could eliminate that demand. Measure any surviving builds before adopting a permanent index.

Planning only, 2026-12-12. [Debug controls and limits](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md).

## Where the time goes

[Executable installation](../../../../../../../../telos-core/src/artifact/materialize.rs#L301) requests [class binding](../../../../../../../../telos-core/src/modules/materialize.rs#L1472) before initialization finishes. [Bootstrap](../../../../../../../../telos-core/src/artifact/materialize.rs#L132) later runs a [completeness sweep](../../../../../../../../telos-core/src/modules/materialize.rs#L1623). Both enter [bind_declaration_method_semantics](../../../../../../../../telos-core/src/modules/materialize.rs#L1561). Every invocation scans the whole pool, testing two membership lists and the inherent owner before selector work.

| `deeper` per Universe VM | Binds | Pool rows inspected | Rows reaching selector logic |
|---|---:|---:|---:|
| On demand | 685 | 2,022,805 | 4,916 |
| Completeness | 413 | 1,219,589 | 2,422 |
| Total | 1,098 | 1,098 × 2,953 = 3,242,394 | 7,338 |

Across Testkit, Hypothesis and Measure, the timed loops took 485.34 + 248.82, 544.45 + 260.76 and 509.73 + 250.91 ms respectively. The 2,300 ms sum bounds the serial work inside those loops, including successful binding and probe overhead. It excludes 77 additional prefix binds. Over 99.77% of candidate visits fail before selector logic. Elapsed time depends on how much each rejected row costs. The replacement still builds an index and processes every eligible row.

## Exact implementation

1. For the immutable [loaded pool](../../../../../../../../telos-core/src/typing/loader.rs#L14), derive two sparse lists of original ordinals. Index full stable callable identity for explicit membership and full declaration identity for declaration-owned rows. Build once per participating pool, starting with Pool 0. Keep the scan for unindexed and pending bundles. Charge build time and memory even if the pool is used only once.
2. Union the lists for both membership sets and the declaration owner. Sort by original ordinal and remove duplicate ordinals. Equal identities at different ordinals must survive. Reapply the original branch order of instance, class, then inherent side. A row outside the union cannot affect the binder because it currently executes `continue` before interning or mutation.
3. Read current method dictionaries at each bind. Keep rest-selector decoding, route-head exclusion, nominal registration, pool and record IDs, interning and final ordered writes unchanged. Preserve both passes. Initializers can demand metadata early and dictionaries can change. The [registry-wide lookup](../../../../../../../../telos-core/src/typing/registry.rs#L193) overwrites prior entries and cannot represent the ordered rows of a particular pool.

## Differential gate

Run the full scan and candidate path against the same immutable pool and compare ordered eligible ordinals, selected methods and final side tables. Exercise overlapping lists, an inherent member absent from both, alias classes, duplicate records, shadowing across pools, misses, route heads and rest methods. Check first error, symbol order, allocation limits and unchanged heap state on invalid input.

Use the existing [source-denied inherent method](../../../../../../../../telos-core/tests/core/modules/attribute_artifact_equivalence.rs#L492), [override](../../../../../../../../telos-core/tests/core/modules/package_chain.rs#L159) and [rest replacement](../../../../../../../../telos-core/tests/core/modules/universe.rs#L1505) cases. Count pool construction and candidate visits separately. On this fixture expect 7,338 eligible rows per VM in the same sequence, plus a single index pass per participating pool. Require lower total bootstrap and command time after construction, with peak memory recorded. Drop the index if its only material consumer disappears under 04.
