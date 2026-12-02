# Runtime dispatch — reuse closed call-entry recipes

Date: 2026-12-02
Subplan/task: [OPT-T20.3](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED for the focused closed-recipe fixture
Source: `feat/const-data`, HEAD `d7cde8d1c`, dirty checkout; [source, binary and Universe fingerprints](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/provenance.txt).

## Problem and baseline

`VM::materialize_type_bindings_against` cloned the parent, instantiated every recipe, sorted the result and called the environment interner for every call. A closed recipe is returned unchanged by the existing erased instantiator, so this work repeated even when only the parent changed. The previous counts below follow from that code path; no matched baseline timing was captured.

## Implemented change

The environment arena caches successful nonempty, entirely closed binding lists by their exact ordered contents. Entries contain environment IDs owned by that arena; replacing the arena also replaces the cache. The cache holds at most 4096 entries and admits at most 64 bindings per entry, clearing on capacity exhaustion. Registry pool, nominal and module publications advance an authority epoch; a changed epoch prevents reuse. The first subsequent insertion discards old entries. Cache eviction does not reclaim interned environments.

The lookup precedes recipe evaluation. On a miss the immutable parent is borrowed rather than cloned. Parent existence is still checked. Empty bindings return the empty environment, not the parent or its `Self`. Template recipes remain uncached because erased instantiation can return unresolved projections or erase missing parameters without signalling incompleteness. The cache is specific to the ordinary erased call-entry path; it is not shared with ground or symbolic instantiation.

## Verification

The [focused regression](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/focused.log) passed: one test, debug build with `perf-observability`. It calls the real VM entry 101 times, alternating parent authority after the first call, and asserts exact bindings, no inherited `Self`, parent validation, different `Self` results for uncached templates, repeated failure, module invalidation, eviction and arena replacement.

After replacing the parent clone with a borrow and integrating the semantic changes, the [same focused regression](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/call-entry-final.log) passed again; its source and binary hashes are appended to the provenance record. The clone elimination follows from the code path and has not been timed separately.

| Work for 101 calls of one closed single-binding recipe | Before, from code | After, asserted counters |
|---|---:|---:|
| Recipe instantiations | 101 | 1 |
| Environment intern requests | 101 | 1 |
| Cache hits | 0 | 100 |
| New environment entries | Not measured | 1 |

The first [broader typing run](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/typing.log) had 72 passes and 12 failures, each caused by strict rejection of stale isolated Universe state. After building a fresh isolated Universe and state, the [instrumented typing matrix](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/typing-fresh.log) passed 84/84. The artifact hash matched before and after. This run used the compiler snapshot built before later semantic edits; it is not a verification of those later edits. No timing, RSS, source-denied, package or release claim is made.

## Remaining risks and follow-up

Caller-relative and nested templates, associated projections, witness preparation, additional invalidation cases, real workloads, source-denied execution and metadata lifetime remain unqualified. The cache bounds entry count and binding count, not the byte size of stable identities or the environment arena. Revalidate against the final compiler source after later semantic changes.
