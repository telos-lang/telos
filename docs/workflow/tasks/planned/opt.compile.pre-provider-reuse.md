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

## Detailed implementation contract

### Existing architecture: evidence and values are already separate

[IncrementalRevision::try_mark_green](../../../../../telos-semantic/src/incremental/green.rs#L178-L220) compares input fingerprint and observed dependency products, then returns Green with CachedValueAvailability (digest or EvidenceOnly). The GreenOracle can run dependency providers; therefore a green root does not prove the entire acquisition performed no provider work. A recorded digest is not proof the corresponding value object is present or admissible.

[ImportedQueryProducts](../../../../../telos-semantic/src/artifact/query_product_import.rs#L40-L110) already separates ready typed products from validated dependency-only evidence and requires an empty DB for its publication path; topological/fingerprint checks guard closed dependencies. Do not bypass these restrictions by inserting arbitrary restored products into a live generation. [PackageSemanticSessionSeed](../../../../../telos-core/src/modules/package_image.rs#L82-L105) and capture stats already distinguish resumed world/query data and provider counts. Build on them rather than introducing another compile cache.

### Patch A — acquisition outcome and provider boundary

```text
request stable key and current input
  -> validate previous evidence (recursive observations)
  -> obtain usable typed product if available
  -> validate identity/producer/dependency authority and relocate
  -> publish via owning query engine
  -> otherwise execute authoritative provider
```

Distinguish retained value, admitted/restored value, evidence-only green, missing/corrupt value, invalidated input/dependency, terminal and recompute. The current-input computation must not execute the very provider it is intended to avoid. Dependency validation can legitimately execute a changed dependency; record such work separately. If a dependency recomputes to the same product, early cutoff can retain consumers.

### Patch B — staged product families

| Family | First eligible slice / condition |
|---|---|
| Source/structural shells | SCN-003 stable input summaries; source ownership and syntax authority |
| Headers/signatures | Complete observed declaration, generic and hierarchy dependencies; typed reconstruction |
| Candidate/proof products | SCN-004 complete empty/negative/open-world authority |
| CallableBody | SCN-005 closed observation census and complete checked body payload |
| Lowering-ready products | SCN-026 executable identity/authority and source-free parity |

Do not persist a body that only includes expression types while omitting selected call boundaries, proof/evidence, coercions, static values, flow facts, stable binding/expression IDs, diagnostics or lowering-consumed sidecars. Inventory all consumers before selecting the schema. Local type/row/value/arena IDs must relocate through validated stable identities; no address or local index leakage.

### Patch C — portable value admission

Validate producer/schema compatibility, stable key and input/product fingerprints, content digest, referenced product closure, allocation/recursion budgets and ownership. Preserve existing artifact validation policy and canonical product fingerprint checks. Use existing typed structural reconstruction first; any new compiler-private value format requires explicit version/compatibility design and owning ARTF003 approval. Publication must be atomic with dependencies ready, and source-free paths must not silently read source to fill missing authority. For a corrupt, missing or unsupported cached value, recompute when authoritative input is available or report the appropriate source-free failure.

### Patch D — edit matrix and counters

| Scenario | Required observation |
|---|---|
| Fresh process no-op | Eligible usable prior values served; provider count by family |
| Private body edit | Changed body recomputed; unrelated eligible bodies provider-free |
| Public signature/header edit | Observed dependents invalidated |
| New matching blanket impl | Previous negative proof invalidated |
| Unrelated impl addition | Certified exact bucket dependents stay reusable |
| Dependency implementation-only edit | Reuse only if observed semantic products unchanged; executable refresh correct |
| Deleted module / revert | No stale products or diagnostics |
| Missing/corrupt digest or schema | Fail closed or controlled recompute |
| Source-denied package | No hidden source fallback |

Use PackageIncrementalCaptureStats and existing query metrics to distinguish provider_invocations, provider_wall_time_ns, time_before_reuse_ns, green_without_provider, evidence_only_green, values served and early cutoff. Explain denominators: eligible prior nodes, all prior nodes, actual typed requests, actual providers and per-family exclusions. A restored typed product can be more expensive than its provider; separately measure validation, decoding, relocation and materialization. Admit only profitable families, except required source-free correctness work which is separately justified.

### Completion and ownership

SCN-002/003 may progress without open-world authority; SCN-005/006 may not claim portable body coverage until SCN-004 and all consumed products are certified. Reconcile ARTF003 STATUS and existing query engine contracts. The provisional 90% green/25% provider-time gate is not a substitute for actual usable values served. Record provider-free reuse and semantic/executable parity on a representative fresh-process workload, not just a green-graph unit test.

## Verification and acceptance

- [ ] Use SCN-006's provisional ARTF003 gates: at least 90% representative eligible prior nodes green before provider and warm provider time <=25% of cold, with actual values served and eligibility denominator published; unrelated eligible body providers zero on one-body edit.
- [ ] Fresh process clean/no-op/body edit/signature/guard edit/dependency edit/revert/corrupt/missing/producer change/source-denied cases; canonical diagnostics, semantic and executable parity.
- [ ] Per-family cost model demonstrates validation+decode+relocation+materialization cheaper than recomputation; report rejected/evidence-only and all prior nodes.
- [ ] No duplicate cache format or persistence authority; reconcile canonical ARTF003 STATUS and SCN tickets after evidence.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
