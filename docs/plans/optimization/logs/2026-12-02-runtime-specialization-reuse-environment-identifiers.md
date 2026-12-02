# Runtime specialization — reuse interned environment identifiers

Date: 2026-12-02
Subplan: [OPT-T20](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED (registry and control-flow evidence; end-to-end counter qualification pending)

## Problem

Concurrent stabilization introduced a bounded specialization cache, but successful lookups still occurred after cloning callable metadata and parameter records. The cache stored a full environment payload and a hit cloned and re-interned that payload.

## Implemented change

`telos-core/src/typing/registry.rs` stores RuntimeTypeEnvironmentId in each specialization-cache entry. `runtime_conformance.rs::specialize_callable_ref_environment` now checks the cache before reading/cloning callable records, and returns the existing environment ID, obtaining the immutable environment from the owning registry. It does not invoke environment interning on a hit. Existing result payload is still cloned for API consumers; eliminating that clone is a separate task. Existing 4096-entry cache limit and pool/nominal/module invalidation are preserved.

## Evidence

[Source/build provenance](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/provenance.txt). Instrumented debug test build, `cargo test -p telos-core --lib --features perf-observability 'typing::'`, then exact registry unit test from compiled executable. [Registry output](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/opt-registry-test.log): one passed, exit 0. The regression checks direct ID reuse, binding-mode separation and module registration invalidation. Code control flow establishes the avoided calls on a cache hit.

| Work on successful specialization lookup | Before | After |
|---|---|---|
| Callable record clone | 1 | 0 |
| Callable generic signature parameter clone | 0 or 1 | 0 |
| Environment intern request | 1 | 0 |
| Cached full environment payload | 1 | 0 |

Structural counts are derived from the before/after code path, not an instrumented workload trace. No matched timing/RSS claim. Cache keys still allocate nonempty generic argument arrays; full authority and captured-world regression matrix, eviction workloads and hit-rate measurements remain open. No claim that all call-entry paths reuse specialization.

## Counter-based follow-up (same day)

[Instrumented regression](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/opt-counter-regression.log), exit 0; [source and binary hashes](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/counter-provenance.txt).

The kernel-VM fixture registers a synthetic callable with one generic parameter, binds an explicit type argument and invokes the real specialization entry 101 times. It asserts the same nonempty environment ID and binding for every successful request.

| Counter | Observed |
|---|---:|
| Requests | 101 |
| Hits | 100 |
| Misses | 1 |
| Environment intern requests | 1 |
| Environment entries created | 1 |
| Adapter constructions | 0 |
| Hierarchy builds | 0 |

This establishes measured structural reuse for this receiverless callable fixture. It does not prove the cold owner/hierarchy path, trait preparation or all dynamic dispatch lanes. No elapsed-time speedup is claimed.
