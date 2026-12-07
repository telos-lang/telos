# opt.compile.pre-provider-reuse — Serve admitted semantic values before executing providers

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **8 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **XL**  
Expected benefit: **Very high for independent-process edits; not a cold speed claim**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001; SCN-002–006 in canonical order; opt.semantic.candidate-index authority before open-world reuse.

## Existing ownership

- [SCN-002-pre-provider-query-gates](../../open/semantic-compilation-next-wave/SCN-002-pre-provider-query-gates.md)
- [SCN-003-source-syntax-summaries](../../open/semantic-compilation-next-wave/SCN-003-source-syntax-summaries.md)
- [SCN-004-open-world-candidate-buckets](../../open/semantic-compilation-next-wave/SCN-004-open-world-candidate-buckets.md)
- [SCN-005-callable-body-evidence](../../open/semantic-compilation-next-wave/SCN-005-callable-body-evidence.md)
- [SCN-006-body-value-reuse](../../open/semantic-compilation-next-wave/SCN-006-body-value-reuse.md)
- [SCN-026-executable-cache-decision](../../open/semantic-compilation-next-wave/SCN-026-executable-cache-decision.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Persistence policy distinguishes ValueAndEvidence, EvidenceOnly and SessionOnly; open-world products remain conservative. A green evidence graph node is not necessarily a usable checked value. Existing package resumption and lowering are not evidence of provider-free callable reuse.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/incremental/policy.rs`](../../../../../telos-semantic/src/incremental/policy.rs)
- [`telos-semantic/src/incremental/green.rs`](../../../../../telos-semantic/src/incremental/green.rs)
- [`telos-semantic/src/db/query.rs`](../../../../../telos-semantic/src/db/query.rs)
- [`telos-semantic/src/session.rs`](../../../../../telos-semantic/src/session.rs)
- [`telos-core/src/modules/package_image.rs`](../../../../../telos-core/src/modules/package_image.rs)
- [`telos-core/src/toolchain/execute.rs`](../../../../../telos-core/src/toolchain/execute.rs)

## Required target

Complete existing ARTF003 S6–S9/S12 work: independently validate authority and acquire a typed, usable value before provider entry. Cache only product families with net benefit and complete identity relocation.

## Implementation sequence

1. Instrument actual provider entries, evidence-only green, served values, revalidated hits and early cutoff separately; measure validation/decode/relocation/materialization versus provider cost. Reuse SCN-001 counters, not a new recorder.
2. Finish S6 pre-provider gates using existing query engine. A typed acquisition result distinguishes retained/admitted/restored value, evidence-only, recompute and terminal. Never treat a digest as a typed result.
3. Finish S7 structural declaration/source summaries using existing image/remapping infrastructure. Start with cheap structural products and measure cost; no speculative new whole-body format.
4. Complete S8 candidate authority and S9A CallableBody dependency certification before enabling S9B reusable values. Inventory stable declaration/callable/type/value/evidence/row/pack/local binding/expression identities, source attachments, checked side tables, diagnostics and resource/producer compatibility.
5. Admit immutable values with validation and bounded decoding/relocation; reject malformed or incomplete data and recompute. If compiler-private persistence is necessary, version and content-address it independently from normative executable semantics; never elevate advisory evidence to canonical authority.
6. Support dependency implementation-only edit reuse only under precise observed products and current executable dependency authority. Coordinate SCN-026 lowering reuse and maintain atomic publication and source-free behavior.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No treating evidence-only as saved work, no persistence of uncertified open-world bodies, no weakening artifact admission or source-free parity.

## Verification and acceptance

- [ ] Use SCN-006's provisional ARTF003 gates: at least 90% representative eligible prior nodes green before provider and warm provider time <=25% of cold, with actual values served and eligibility denominator published; unrelated eligible body providers zero on one-body edit.
- [ ] Fresh process clean/no-op/body edit/signature/guard edit/dependency edit/revert/corrupt/missing/producer change/source-denied cases; canonical diagnostics, semantic and executable parity.
- [ ] Per-family cost model demonstrates validation+decode+relocation+materialization cheaper than recomputation; report rejected/evidence-only and all prior nodes.
- [ ] No duplicate cache format or persistence authority; reconcile canonical ARTF003 STATUS and SCN tickets after evidence.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
