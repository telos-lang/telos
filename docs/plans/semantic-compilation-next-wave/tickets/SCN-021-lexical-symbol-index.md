# SCN-021 — Index active lexical locals and upvalue descriptors

Priority: **P2 measure first**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-028-lexical-scope-symbol-index](../../optimization/tickets/OPT-028-lexical-scope-symbol-index.md)
- [OPT-018-bytecode-lowering-and-executable-footprint](../../optimization/tickets/OPT-018-bytecode-lowering-and-executable-footprint.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

resolve_local_in reversely scans active locals; resolve_upvalue_in recursively walks frames; resolve_captured_mutable repeats lookup. Large locals × references can scale poorly.

## Source anchors

`telos-core/src/compiler/lib/scope.rs::resolve_local_in/resolve_upvalue_in/resolve_captured_mutable/add_upvalue`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Add symbol->active slot stack per function, update at declaration/scope exit and any rollback paths; preserve visibility, shadowing, initialization and capture flags. Consider small-scope linear fast path if measured. Deduplicate upvalue descriptors by (index,is_local) only if measured, preserve insertion order and emitted slots. Avoid semantic name re-resolution in backend if checked binding identity can be consumed directly.

## Invariants and acceptance

Nested shadowing, mutable capture, recursion, close-upvalue scope exit, early exits; identical bytecode and diagnostics, large synthetic local counts examine fewer slots; measure small-function regression.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
