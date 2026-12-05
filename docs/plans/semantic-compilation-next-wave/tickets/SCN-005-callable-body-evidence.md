# SCN-005 — Certify cross-process CallableBody dependencies (ARTF003 S9A)

Priority: **P0 incremental**  
State: **PLANNED / not implemented by this program**  
Dependencies: 002, 003, 004  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SCO-012-cross-process-body-proof-persistence](../../semantic-compilation-optimization/tickets/SCO-012-cross-process-body-proof-persistence.md)
- [OPT-024-package-owned-semantic-incremental-reconstruction](../../optimization/tickets/OPT-024-package-owned-semantic-incremental-reconstruction.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

SessionOnly open-world families cannot be assumed green across process boundaries. Persisting fingerprints without reusable body values alone does not eliminate the body provider when its value is required. Package-owned resumption is already structurally wired; do not rebuild it.

## Source anchors

`telos-semantic/src/incremental/{policy,green}.rs`; `canonical_image.rs`; `db/fingerprint.rs`; `session.rs callable replay/convergence`; `checker dependency recording`; `telos-core/src/modules/package_image.rs`; `ARTF003 S9`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Certify exact dependencies for callable source, definition/signature, owner generic contract, field/lifecycle products, candidate buckets, resolved names, call/conformance/projection/static/module-value reads and authority. Audit all initial/provisional/final body phases and parked convergence reads; keep distinct authority and stable fingerprints, without process-local TypeStore IDs. Extend evidence-only persistence only for certified families and complete reachable edges; preserve strict canonical artifact policy. Missing/unrelocatable values still require a provider; instrument green-with-value vs green-without-value. Test dependency closure under additions/removals and cancellation.

## Invariants and acceptance

Persist evidence deterministically and reject incomplete/malformed edges; cold/warm product and diagnostics parity. A proof-only change with unchanged result stops propagation. Report evidence hit separately from avoided provider; do not claim 90% green provider avoidance until 006 provides required values.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
