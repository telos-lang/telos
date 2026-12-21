# 01 — Initial compile-time and runtime typing performance

Status: PLANNED. The immediate goal is **tolerable everyday development and execution**, not competitive throughput. Heavy packages must not collapse under type analysis, metadata installation or generic call preparation. Fix architecture before optimizing small constants.

## Deliverable

A bounded, reusable typing pipeline in which compilation performs available static work; installation resolves stable identities and prepares executable metadata; ordinary execution uses compact type and witness handles; new dynamic operations resolve only relevant structures; metadata has explicit lifetime and budget. The same typing laws apply to source, portable artifacts and runtime.

Primary workload: `packages/telos-parser` (recursive syntax, 102 historical runtime cases, generic arenas and collections). Secondary: `examples/ecom` (dependency graph, type-level computation, data and reflection) and `packages/http` (nominal APIs, Result/Option, routing). Control: `packages/slotmap`, `packages/parse-kernel`. Recount tests at the pinned baseline; preserve assertions and feature coverage.

## Reading order

1. [Current source and evidence](analysis/current-state.md)
2. [Architecture contracts and decisions](architecture.md)
3. [Ordered implementation tasks](TASKS.md)
4. [Verification and initial acceptance](ACCEPTANCE.md)
5. [Reproducible measurement protocol](verification/protocol.md)
6. [Status](STATUS.md) and [evidence](../../../../logs/planning/optimization/program/typing/evidence/README.md)

## Scope boundary

Included: instrumentation; compile-time query reuse, inference, coverage and const evaluation; runtime type world, hierarchy, owner specialization, type/conformance recipes, overlay transactions, type relations/membership; memory ownership; artifact projection and installation sufficient for initial package performance.

Deferred: full monomorphization/JIT, new collector algorithm, comprehensive unboxing, VM opcode tuning, SIMD, broad collection layout redesign, cross-language competitive benchmarks. Investigate later if profiles demand them. Do not block the first usable performance milestone on replacing all stable IDs with slot IDs or eliminating all compiler snapshot dependencies if a safe transitional implementation meets the gates; record remaining migration debt explicitly.

Separate language correctness gaps (structural reflection, Universe dispatch, syntax/defaults) from optimization. No feature suppression or weakening tests to meet latency targets.
