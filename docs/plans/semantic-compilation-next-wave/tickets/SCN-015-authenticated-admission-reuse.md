# SCN-015 — Reuse admission across exact trust boundaries

Priority: **P0 no-op; authority gated**  
State: **PLANNED / not implemented by this program**  
Dependencies: 014  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-017-artifact-io-and-validation-reuse](../../optimization/tickets/OPT-017-artifact-io-and-validation-reuse.md)
- [OPT-031-borrowed-artifact-admission-receipt](../../optimization/tickets/OPT-031-borrowed-artifact-admission-receipt.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Borrowed loader avoids target decode duplication, but execute.rs validator and compile closure can re-admit prior; incremental package builder re-admits dependency prefix. Durable state is not intrinsically trusted: a manifest or digest-bound unsigned receipt alone cannot authorize executable admission.

## Source anchors

`telos-core/src/modules/package_executable.rs::admit_package_set_with_target/load_package_telosc_from_bytes/build_incremental_package_telosc_from_resolved_graph`; `toolchain/execute.rs`; `incremental/engine.rs`; `artifact admission/ValidationLimits`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

First thread a process-local non-forgeable typed receipt/admitted prefix owning exact immutable bytes/validated products through the engine, loader and compiler; key by object/header digests, complete ordered authority set, Universe, schema/producer, capability and validation limits/policy. Only skip duplicate work for the same trusted in-memory object; preserve source-only framework issuer authority. For cross-process no-op consider authenticated durable receipts ONLY if an explicit threat model and trusted issuer/storage/authentication mechanism is accepted; untrusted cache bytes, matching digests and self-asserted receipts are insufficient. If no trusted provenance exists, retain full admission on cold process boundary; optimize decode/prefix locality instead. Separate no-op reporting from installation/execution authorization. No bypass of malicious artifact checks or allocation limits.

## Invariants and acceptance

Same exact receipt reused once; modified bytes/deps/Universe/schema/limits, forged manifest or receipt, source-denied framework, malformed artifact all rejected or fully admitted. Process restart with no trusted receipt falls back. Report actual phase improvement, not assumed zero decode.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
