# Baseline and architectural findings

Observed checkout on 2026-12-02: `feat/const-data`, HEAD `d7cde8d1c`, 468 dirty entries at initial inspection. This number is not a stable identifier. Concurrent changes are active.

## Current source inspection (newer than previous report)

| Finding | Source | Meaning / next proof |
|---|---|---|
| Registry now exposes parameter records/order, static domain and declaration/parameter type-node indexes | `telos-core/src/typing/registry.rs`, `relation.rs::new_with_recipes_and_snapshot_mode` | Avoid recreating already implemented registry indexes. Check ownership, registration order, duplicate identity and invalidation. |
| Specialization uses `RuntimeTypes::from_snapshot_for_specialization`; selected owner parameters intern lazily | `runtime_conformance.rs::specialize_callable_ref_environment`, `relation.rs` | Candidate reduction of parameter scans. General adapters still pre-intern all parameters when snapshot absent. Validate variance, inherited owner, exact case and metadata-only behavior. |
| Snapshot-backed specialization uses `snapshot.hierarchy`, metadata-only fallback still calls `build_hierarchy` | `runtime_conformance.rs` | Candidate removal of repeated hierarchy scans. Verify selected snapshot actually covers callable/receiver dependency authority; do not assume latest pool is complete. |
| Specialization still clones full runtime overlay (other clones also present) | `runtime_conformance.rs` | Replace with transaction/delta; count bytes and rollback cases. |
| Adapter still owns type/value stores and scratch translation tables | `relation.rs::RuntimeTypes` | Persistent stores share prefixes; do not characterize all clones as deep. Measure actual allocation and repeated import work. |
| Environments interned after construction; bindings hold stable parameter IDs | `environment.rs`, `vm/dispatch.rs` | Interning is not a specialization cache. Cache before expensive materialization; compact slots later. |
| Overlay and environment registries append nodes; interner keys duplicate payload ownership | `overlay.rs`, `environment.rs` | Audit lifetime and retention; no measured leak claim. |
| Metadata pool can retain full `SemanticSnapshot` | `typing/loader.rs`, `telos-semantic/src/snapshot.rs` | Separate executable authority from source/editor/analysis state; measure sharing and live bytes. |
| Existing captured dispatch-world generation and inline caches | `vm/dispatch_world.rs`, `vm/dispatch.rs` | Reuse; distinguish typing, conformance and dispatch authority; avoid stale/cross-world entries. |
| General relation paths, membership and reflection still use adapters | `typing/relation.rs`, `membership.rs`, `descriptor_materialize.rs`, `primitive/route_reflection.rs` | Inventory all call sites, prioritize hot paths; preserve common semantic kernel. |
| Compiler already has persistent stores, query DB, frozen prefixes and perf instrumentation | `telos-semantic/src/db/`, `session.rs`, `types/store.rs`, `static_eval/machine.rs`, `telos-observability/` | Improve current machinery, no competing compiler DB. |

The first three changes above are present in current source but were not freshly executed in this planning batch. Treat them as candidate improvements; do not duplicate or claim verified speedups.

## Historical evidence to reproduce

See [stabilization implementation](../../../../../logs/planning/language/typing/journal/2026-12-02-stabilization-implementation.md) and [three-package continuation](../../../../../logs/planning/language/typing/journal/2026-12-02-three-package-migration.md). Historical scratch pointer: `/tmp/telos-stabilization-current`; currently contains prior isolated toolchain path. Scratch paths are ephemeral, not reproducible evidence by themselves.

- Parser earlier sampled `specialize_callable_ref_environment → RuntimeTypes::from_snapshot → new_with_recipes_and_snapshot → intern_parameter`. Samples include `parser-sample8.txt`, `parser-runtime-sample.txt`, and newer concurrent `parser-lazy2-sample.txt`, `parser-optimized-sample.txt` (latter two not interpreted here). Debug-build profile is diagnostic evidence, not representative throughput.
- `wide_enum_match_and_artifact_roots_do_not_exhaust_or_collide` passed for 128 variants; earlier 10,000-step failures removed by targeted constructor decomposition and finite-enum residual. Retain regression and measure work versus variant/arm count; root-key collision was correctness, not a throughput claim.
- Parser independent consumer `PARSER_PROBE_PASS`, exit 0, verified precedence/typed AST. Full 102 registered cases not certified; prior superseded run stopped after >11 min. Do not extrapolate to current source or release mode.
- HTTP historical Testkit result 3 passed, 3 failed with `Split(_, _)` dispatch. Ecom historical linking failure for `StructuralObservation` (specified in reflection docs); no guest pass. Refresh current correctness blockers before qualification.
- SlotMap source-denied acceptance and parse-kernel 11 tests historically passed. Preserve those controls.
- RSS, live allocation, metadata retention, release time and scaling curves: unmeasured here.

## Cost model

Let W be installed metadata, C call count, S distinct specializations, K size of relevant specialization. Eliminate repeated O(C × W) preparation; aim for O(W + S × f(K) + C) under fixed authority and reusable specialization. This model is a hypothesis for selected costs, not a bound on all programs. Novel structural/trait proofs can remain expensive but must be local, bounded and accountable.

Compiler similarly must scale with relevant source, query dependencies and proof structure, not entire-world replay for unrelated changes. Measure actual work, not just elapsed time.
