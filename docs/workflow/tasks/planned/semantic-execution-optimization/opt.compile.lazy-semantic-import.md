# opt.compile.lazy-semantic-import — Materialize admitted dependency semantic products on demand

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **10 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **L–XL**  
Expected benefit: **High potential on dependency-heavy cold starts; cost unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001; coordinate SCN-015/016 admission/backing and SCN-002–006 value acquisition; verify artifact format first.

## Existing ownership

- [SCN-015-authenticated-admission-reuse](../../closed/semantic-compilation-next-wave/SCN-015-authenticated-admission-reuse.md)
- [SCN-016-shared-dependency-artifact-bytes](../../closed/semantic-compilation-next-wave/SCN-016-shared-dependency-artifact-bytes.md)
- [SCN-022-remaining-hotspots-and-deferrals](../../open/semantic-compilation-next-wave/SCN-022-remaining-hotspots-and-deferrals.md)
- [SCN-006-body-value-reuse](../../open/semantic-compilation-next-wave/SCN-006-body-value-reuse.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Shared backing and admission improvements are reported landed. Whether unreferenced products are eagerly decoded or reconstructed at material cost requires an explicit source/phase census; this is a measure-first candidate, not a confirmed current eager-decode defect.

Source anchors (verify at implementation HEAD):

- [`telos-core/src/modules/package_image.rs`](../../../../../telos-core/src/modules/package_image.rs)
- [`telos-core/src/modules/package_executable.rs`](../../../../../telos-core/src/modules/package_executable.rs)
- [`telos-semantic/src/canonical_image.rs`](../../../../../telos-semantic/src/canonical_image.rs)
- [`telos-semantic/src/artifact`](../../../../../telos-semantic/src/artifact)
- [`telos-compiler-artifact/src/semantic`](../../../../../telos-compiler-artifact/src/semantic)
- [`telos-core/src/toolchain/execute.rs`](../../../../../telos-core/src/toolchain/execute.rs)

## Required target

Separate required artifact authentication/admission and compatibility checks from optional semantic materialization. Serve indexed, validated products on demand where admission and cross-reference invariants allow; reuse immutable backing.

## Implementation sequence

1. Trace dependency loading from bytes/header admission through decode, validation, relocation, type/store import and consumer demands; distinguish trust-required work from materialization. Count total/referenced products, bytes read/decoded/copied, CPU, peak RSS and first-use latency.
2. Determine existing index/section capabilities, stable IDs and cross-reference validation requirements; reuse current authenticated backing and artifact reader. Gate format work on demonstrated net cost; avoid changing portable schema without explicit version and migration decision.
3. Prototype lazy materialization of one certified structural family using bounded indexed reads, shared immutable backing and per-artifact identity/producer/schema authority. Preserve complete mandatory admission validation, including malformed unreferenced content if format requires it; no unchecked proof values.
4. Resolve dependencies transitively with cycle/recursion/resource bounds; use single acquisition per product and cache under exact admitted closure. Distinguish source-free consumers and avoid hidden fallback source reads.
5. Expand only after per-family parity and release benefit. Keep executable/runtime admission separate from semantic on-demand reads; coordinate pre-provider acquisition and SCN-026 rather than new loader authority.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No weaker artifact trust model, no arbitrary skipping of required validation, no assumption that every import currently decodes all declarations.

## Verification and acceptance

- [ ] Fixed referenced product subset with increasing unreferenced exports: report mandatory admission separately from optional materialization; certified optional decode/materialization scales with demand.
- [ ] Malformed section/index/cross-reference, stale producer, missing dependency, resource exhaustion, cancellation and source-denied compilation fail or recover exactly as required; full validation never skipped.
- [ ] Cold eager/lazy parity for types, declarations, conformance/negative candidate discovery, diagnostics and executable output; first-use latency and peak/retained RSS reported.
- [ ] If profile shows mandatory admission dominates or existing reader already achieves locality, defer with evidence rather than add format complexity.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
