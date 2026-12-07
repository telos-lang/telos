---
ticket_code: T0095
---

# opt.semantic.body-value-reuse — Enable measured body value reuse and package resumption locality (S9B/S12)

Priority: **P0 incremental; gated**  
State: **OPEN — measured body-value reuse acceptance remains outstanding**\
Dependencies: 005  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.cross-process-body-proof-persistence](opt.semantic.cross-process-body-proof-persistence.md)
- [opt.semantic.incremental-lowering-query-graph](../closed/opt.semantic.incremental-lowering-query-graph.md)
- [opt.semantic.package-owned-incremental-reconstruction](../closed/opt.semantic.package-owned-incremental-reconstruction.md)

[Program](../../../plans/semantic-compilation-next-wave/README.md) · [Verification](../../../plans/semantic-compilation-next-wave/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Evidence graphs are advisory and a green body with no value is not a usable checked analysis. Existing resumed package paths require matching exact dependencies; implementation-only dependency changes can still force cold fallback.

## Source anchors

`telos-core/src/modules/{package_image,package_executable,compile,semantic_lowering}.rs`; `telos-semantic/src/session.rs`; `incremental/green.rs`; `canonical_image.rs`; `telos-core/src/toolchain/execute.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Measure reconstruction/relocation/decode versus provider cost. Reuse admitted body values where already available under exact certified authority; otherwise design compiler-private versioned value store with stable IDs, complete relocation for type/value/evidence/local IDs and source attachments, validation budgets, content-addressing and fallback. Never import unchecked cache rows as canonical authority; protect artifact byte parity and producer invalidation. Enable only certified body families behind parity gates. Separately investigate dependency implementation-only changes: exact executable authority still must change even if interface fingerprint stable; reuse semantic products only if precise observed proof inputs match. Preserve module lowering locality and record actual rebuilt modules.

## Invariants and acceptance

Independent new process one-body edit: unrelated providers zero for eligible bodies, at least 90% representative prior nodes green without provider and warm semantic provider time <=25% of cold as provisional ARTF003 gates, with actual values available. Edit/revert, dependency body/signature, source-denied, missing/corrupt cache and producer change yield clean parity.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../../plans/semantic-compilation-next-wave/STATUS.md). Do not mark measured closure without matched release evidence.

## Value acquisition and compatibility pipeline

Separate two decisions: (A) a product fingerprint is current; (B) the required value can be read under current identity authority. Implement a typed acquisition result such as Served / EvidenceOnly / Rejected, not an untyped digest success. First inventory the canonical prior image's available checked rows and runtime module shards, their existing remapping and producer compatibility. S12 recommends measuring small structural values (shell/signature/field/definition) first; do not jump directly to a new CallableBody wire format. Include per-family decode, relocation, validation, memory and provider timing; cache only when net cost beneficial.

For each value map declaration/callable/module identity, TypeId/row/pack/evidence/static IDs, local binding/expression IDs, source ranges and referenced checked side tables. Build a complete per-family relocation inventory and validate cross-references before installation; do not independently restore half of a callable analysis. Remap diagnostics and source attachments or recheck where relocation unsupported. Keep arena/world authority distinct from package interface digest; do not reuse a value merely because type IDs numerically match. Prefer immutable admitted image shards where available. For a new private cache format use versioned typed sections, bounded decoding, digest and producer checks, missing/corrupt fallback; no unchecked user-controlled proof values.

Dependency change: current execute.rs compares old/new dependency triples only after attempting load. opt.compile.freshness-order-and-projection should reject known unusable prior early; opt.semantic.body-value-reuse may subsequently authorize interface-equivalent semantic reuse only after proving exact observed products and relocating against the new admitted closure. Always rebuild affected executable dependency authority and publication headers. Do not assume interface equality authenticates all private static, reflection or capability dependencies.

Acceptance denominator: distinct eligible prior queries present in current workload, with eligibility exclusions listed before testing; report all prior nodes too to prevent cherry-picking. Evidence-only green and actual value served separately; gate opt.compile.final-qualification against canonical S9 targets. If value persistence is not profitable or sound, record blocked S9 performance gate rather than declaring success.
