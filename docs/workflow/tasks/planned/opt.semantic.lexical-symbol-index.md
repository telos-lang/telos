---
ticket_code: T0110
---

# opt.semantic.lexical-symbol-index — Index active lexical locals and upvalue descriptors

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/compiler/lib/scope.rs::resolve_local_in reverse-scans active locals; resolve_upvalue_in and resolve_captured_mutable repeat searches.

**Remaining** Measure active slots and reference depth first. If indexing is justified, maintain symbol-to-slot stacks on declaration and scope exit and compare shadowing, captures and emitted bytecode.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P2 measure first**  
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.bytecode.lowering-and-executable-footprint](../open/opt.bytecode.lowering-and-executable-footprint.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

resolve_local_in reversely scans active locals; resolve_upvalue_in recursively walks frames; resolve_captured_mutable repeats lookup. Large locals × references can scale poorly.

## Source anchors

`telos-core/src/compiler/lib/scope.rs::resolve_local_in/resolve_upvalue_in/resolve_captured_mutable/add_upvalue`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Add symbol->active slot stack per function, update at declaration/scope exit and any rollback paths; preserve visibility, shadowing, initialization and capture flags. Consider small-scope linear fast path if measured. Deduplicate upvalue descriptors by (index,is_local) only if measured, preserve insertion order and emitted slots. Avoid semantic name re-resolution in backend if checked binding identity can be consumed directly.

## Invariants and acceptance

Nested shadowing, mutable capture, recursion, close-upvalue scope exit, early exits; identical bytecode and diagnostics, large synthetic local counts examine fewer slots; measure small-function regression.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Index maintenance contract

[scope.rs](../../../../telos-core/src/compiler/lib/scope.rs) uses reverse local scan and recursive capture lookup. First collect all local lifecycle mutation sites: declare, mark initialized, scope end/pop, function frame creation/teardown, speculative rollback if any, synthetic locals and capture marking. Maintain per-frame symbol → stack of active slot indices in exactly declaration order; resolution of shadowing local that is uninitialized must preserve existing error/visibility behavior rather than skip to outer binding. Update index atomically with local storage. Remove empty stack. If name lookup already carries a checked binding identity, prefer using it where the backend can prove correspondence rather than recomputing semantic resolution.

Preserve emitted local/upvalue indexes, capture-by-reference/mutability behavior and close instructions. Upvalue descriptor dedup (is_local,index) is separate conditional optimization; preserve first occurrence order. Start with hybrid small-frame linear path if profiling shows map allocation hurts common case; threshold based on measured local/reference distribution. Tests: same symbol nested shadow, initializer before declaration visibility, synthetic locals, recursive nested closures, mutable captures, scope exit/early return and identical bytecode. Inspect slots examined and allocated bytes at N=8,32,128,512 with varied lookup depth.
