---
ticket_code: T0104
---

# opt.artifact.authenticated-admission-reuse — Reuse admission across exact trust boundaries

Priority: **P0 no-op; authority gated**  
State: **CLOSED / FOCUSED_TESTED — [rank 6 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-06-opt.artifact.authenticated-admission-reuse.md)**\
Dependencies: 014  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md)
- [opt.artifact.borrowed-artifact-admission-receipt](opt.artifact.borrowed-artifact-admission-receipt.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Borrowed loader avoids target decode duplication, but execute.rs validator and compile closure can re-admit prior; incremental package builder re-admits dependency prefix. Durable state is not intrinsically trusted: a manifest or digest-bound unsigned receipt alone cannot authorize executable admission.

## Source anchors

`telos-core/src/modules/package_executable.rs::admit_package_set_with_target/load_package_telosc_from_bytes/build_incremental_package_telosc_from_resolved_graph`; `toolchain/execute.rs`; `incremental/engine.rs`; `artifact admission/ValidationLimits`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

First thread a process-local non-forgeable typed receipt/admitted prefix owning exact immutable bytes/validated products through the engine, loader and compiler; key by object/header digests, complete ordered authority set, Universe, schema/producer, capability and validation limits/policy. Only skip duplicate work for the same trusted in-memory object; preserve source-only framework issuer authority. For cross-process no-op consider authenticated durable receipts ONLY if an explicit threat model and trusted issuer/storage/authentication mechanism is accepted; untrusted cache bytes, matching digests and self-asserted receipts are insufficient. If no trusted provenance exists, retain full admission on cold process boundary; optimize decode/prefix locality instead. Separate no-op reporting from installation/execution authorization. No bypass of malicious artifact checks or allocation limits.

## Invariants and acceptance

Same exact receipt reused once; modified bytes/deps/Universe/schema/limits, forged manifest or receipt, source-denied framework, malformed artifact all rejected or fully admitted. Process restart with no trusted receipt falls back. Report actual phase improvement, not assumed zero decode.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## API and trust-boundary integration

At [execute.rs](../../../../telos-core/src/toolchain/execute.rs) the validator returns Result<(), String> after full load, then compile closure loads prior again. At [engine.rs](../../../../telos-core/src/incremental/engine.rs) `build_with_validated_incremental_compiler` accepts FnOnce validator and passes PriorBuild with bytes only. Proposed generic typed variant: validation returns an owned/borrowed admitted product tied to immutable backing and policy; compiler receives optional prior carrying that product. No-op simply uses the checked receipt and bytes to report/repair. Retain compatibility wrapper for validation returning unit; do not introduce Any/downcast or a global cache. An alternative is a closure-local single-use receipt keyed to exact bytes; avoid unsafe lifetimes or hidden global mutation.

In [package_executable.rs](../../../../telos-core/src/modules/package_executable.rs), audit admit_package_set_with_target and LoadedPackageArtifact ownership. Reuse already validated prefix only when exact ordered dependency set, Universe and policy/limits match; preserve target-specific checks. Record separately header parse, byte integrity/hash, section decode, semantic authority composition, executable structural/CFG/case admission and capability check. A receipt must not silently bypass per-operation accounting limits, e.g. stricter validation or remaining allocation allowance.

Canonical testing framework issuance is source-only: existing execute.rs checks universe.testing_framework_authority.contains before accepting a cache hit. No receipt may mint that capability from asserted source digest. Preserve compiler issuer and exact digest. Reassembled/new outputs are new bytes requiring their own validation unless the existing authority contract explicitly certifies a transformation.

Durable receipts are a separate conditional research gate, not required for closure of safe in-process duplication removal. Threat model must specify writable state, attacker, trusted issuer, key custody/revocation, policy/version binding, TOCTOU and immutable bytes verification. If not ratified, no persistent skip. Tests include cross-Universe receipt, reordered deps, changed resource limits, forged receipt, same header different payload, source-only framework, malformed prototype/CFG and process restart. Report no-op cross-process separately from warm changed-source duplicate admission improvements.
