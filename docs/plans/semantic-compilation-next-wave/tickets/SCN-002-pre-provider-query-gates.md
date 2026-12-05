# SCN-002 — Finish ARTF003 S6 pre-provider reuse gates

Priority: **P0 incremental**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001 (instrumentation)  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-005-compiler-incremental-query-locality](../../optimization/tickets/OPT-005-compiler-incremental-query-locality.md)
- [SCO-012-cross-process-body-proof-persistence](../../semantic-compilation-optimization/tickets/SCO-012-cross-process-body-proof-persistence.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Some providers obtain their fingerprint only after forming their semantic result. Existing signature/hierarchy pre-provider gates are progress, but not all declaration/definition work is gated. A reuse counter can hide expensive provider execution.

## Source anchors

`telos-semantic/src/session.rs`; `telos-semantic/src/db/query.rs`; `telos-semantic/src/db/fingerprint.rs`; `telos-semantic/src/incremental/green.rs`; `ARTF003 S6`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Inventory every provider/producer (including pre-query session work), fingerprint direct input before execution, and migrate remaining S6 families in dependency order. For DeclarationShell/CallableDefinition coordinate 003: gate structural work per declaration rather than wrapping an already-computed value. Preserve dependency recorder coverage and distinguish direct inputs from observed product edges. Add pre-provider counter at the actual producer boundary. Do not suppress diagnostics or constructor lifecycle invalidation.

## Invariants and acceptance

Body-only edit: unrelated shell/signature/field/definition providers zero; changed signature/import must invalidate exactly affected producers; cold/warm diagnostics and canonical bytes equal. An unchanged recomputed fingerprint cuts off downstream work. S6/003 may co-develop; no circular dependency.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
