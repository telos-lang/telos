# Runtime conformance — skip type adapters for empty evidence layouts

Date: 2026-12-02
Subplan: [T20.4](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED (focused counter fixture)
Head: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`, dirty worktree.

## Problem and baseline

`resolve_runtime_conformance_environment` constructed a `RuntimeTypes` adapter (forking snapshot type/static-value stores and creating local translation memo state) before resolving exact callable identity and discovering an empty lexical evidence layout. It also cloned the incoming type environment even when no obligations needed solving.

## Change

`typing/relation.rs`: centralize stable callable identity projection as `RuntimeTypes::callable_identity`, using the same stable module/declaration relocation and exact selector/local identity for declaration, variant and conformance owners. The existing adapter calls the shared projection; the narrow monomorphic predicate still excludes synthetic owners.

`typing/runtime_conformance.rs`: validate and borrow the incoming type environment, project callable identity, compute the same canonical evidence layout and check for trait-default receiver evidence before constructing an adapter or overlay transaction. Only empty layout plus absence of trait-default surface returns EMPTY. The constrained path uses the unchanged proof/materialization logic and retains snapshot authority. No new cache, no negative proof memoization, no guard or invalid-ID bypass.

| Structural metric, 100 valid requests | Previous implementation (by code path) | Current measured counter |
|---|---:|---:|
| Runtime type adapters | 100 | 0 |
| Hierarchy builds | 0 | 0 |
| Deep incoming type-environment clones | 100 | 0 |

The prior counts are structural expectations from the unconditional operations, not measured baseline runs. No latency or RSS delta claimed.

## Verification

`RUST_MIN_STACK=33554432 TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-continuation.ZOvp5e/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-continuation.ZOvp5e/universe-state cargo test -p telos-core --features perf-observability --lib typing::registry::tests::register_pool_indexes_declarations_callables_and_fields -- --nocapture`.

[Raw result](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/unconstrained-conformance-adapter.txt): 1/1 passed (3.86 s), build 18.74 s. Existing receiverless/metadata specialization counters still pass. New kernel-VM fixture uses an actual analyzed snapshot and a registered method metadata record; 100 unconstrained resolver requests return EMPTY with zero adapter/hierarchy constructions; invalid environment rejected. Fixture is synthetic executable binding, not a guest workload.

Provenance: [hashes](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/unconstrained-conformance-provenance.sha256).

## Remaining

Canonical layout construction itself still happens per request. Cross-root proof reuse requires an explicit completeness contract: the current solver may return one proven candidate even when other candidates were blocked, so do not publish arbitrary nested success memo entries across roots. Executable witness caching must remain separate from semantic proof reuse and include captured dispatch world and caller/constructor evidence. Full package and memory qualification remain open.

Full generic-conformance matrix revalidation: [raw result](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/conformance-fast-path-suite.txt), 7/12 passed, identical five guest compile failures to the preceding batch, no new failing case. The isolated scratch Universe state was automatically refreshed; shared canonical artifact was not touched.
