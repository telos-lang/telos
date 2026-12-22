---
ticket_code: T0134
---

# opt.compile.lazy-semantic-import — Materialize admitted dependency semantic products on demand

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **10 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **L–XL**  
Expected benefit: **High potential on dependency-heavy cold starts; cost unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/optimization/semantic/execution/README.md)<br>
Dependencies / activation: opt.compile.qualification-baseline; coordinate opt.artifact.authenticated-admission-reuse/016 admission/backing and opt.compile.pre-provider-query-gates–006 value acquisition; verify artifact format first.

## Existing ownership

- [opt.artifact.authenticated-admission-reuse](../closed/opt.artifact.authenticated-admission-reuse.md)
- [opt.artifact.shared-dependency-artifact-bytes](../closed/opt.artifact.shared-dependency-artifact-bytes.md)
- [opt.compile.remaining-hotspots-and-deferrals](../open/opt.compile.remaining-hotspots-and-deferrals.md)
- [opt.semantic.body-value-reuse](../open/opt.semantic.body-value-reuse.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Shared backing and admission improvements are reported landed. Whether unreferenced products are eagerly decoded or reconstructed at material cost requires an explicit source/phase census; this is a measure-first candidate, not a confirmed current eager-decode defect.

Source anchors (verify at implementation HEAD):

- [`telos-core/src/modules/package_image.rs`](../../../../telos-core/src/modules/package_image.rs)
- [`telos-core/src/modules/package_executable.rs`](../../../../telos-core/src/modules/package_executable.rs)
- [`telos-semantic/src/canonical_image.rs`](../../../../telos-semantic/src/canonical_image.rs)
- [`telos-semantic/src/artifact`](../../../../telos-semantic/src/artifact)
- [`telos-compiler-artifact/src/semantic`](../../../../telos-compiler-artifact/src/semantic)
- [`telos-core/src/toolchain/execute.rs`](../../../../telos-core/src/toolchain/execute.rs)

## Required target

Separate required artifact authentication/admission and compatibility checks from optional semantic materialization. Serve indexed, validated products on demand where admission and cross-reference invariants allow; reuse immutable backing.

## Implementation sequence

1. Trace dependency loading from bytes/header admission through decode, validation, relocation, type/store import and consumer demands; distinguish trust-required work from materialization. Count total/referenced products, bytes read/decoded/copied, CPU, peak RSS and first-use latency.
2. Determine existing index/section capabilities, stable IDs and cross-reference validation requirements; reuse current authenticated backing and artifact reader. Gate format work on demonstrated net cost; avoid changing portable schema without explicit version and migration decision.
3. Prototype lazy materialization of one certified structural family using bounded indexed reads, shared immutable backing and per-artifact identity/producer/schema authority. Preserve complete mandatory admission validation, including malformed unreferenced content if format requires it; no unchecked proof values.
4. Resolve dependencies transitively with cycle/recursion/resource bounds; use single acquisition per product and cache under exact admitted closure. Distinguish source-free consumers and avoid hidden fallback source reads.
5. Expand only after per-family parity and release benefit. Keep executable/runtime admission separate from semantic on-demand reads; coordinate pre-provider acquisition and opt.artifact.executable-cache-decision rather than new loader authority.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No weaker artifact trust model, no arbitrary skipping of required validation, no assumption that every import currently decodes all declarations.

## Detailed implementation contract

### Establish whether materialization is the bottleneck

This is deliberately a measure-first ticket. PackageCompilerImage already carries shared Arc-backed modules, linked program, snapshot, canonical query image, dependency fingerprints and external authority ([package_image.rs](../../../../telos-core/src/modules/package_image.rs#L27-L59)). opt.artifact.authenticated-admission-reuse/016 landed authenticated admission reuse and shared dependency artifact bytes. Neither fact proves that a particular unreferenced semantic family is eagerly reconstructed in current builds, nor that laziness would beat admission overhead.

Trace the current loaded package/Universe path before designing any format. The existing artifact import modules separate callable, conformance, witness, projection, type and query products; reuse their owning validation and relocation behavior.

### Patch A — stage-by-stage loader census

| Stage | Required attribution |
|---|---|
| Read/map backing | Bytes read/mapped, shared backing reuse |
| Authenticate/admit | Header/schema/digest/closure checks, mandatory full validation |
| Decode | Sections and records decoded, allocations and bytes |
| Relocate | Stable-to-local identities, type/row/value references |
| Materialize | Canonical semantic tables and query products created |
| Demand | Actual products referenced by checking and lowering |
| Runtime/executable | Independent required executable admission work |

Measure phase wall/CPU and RSS; distinguish bytes mapped from bytes touched and actual decoded objects. Compare dependency-heavy clean checks, no-op process builds and source-free execution. If required admission dominates, lazy materialization may not improve wall time even when it lowers allocations; retain a measured deferral.

### Patch B — choose a certifiable family

Start with an immutable structural semantic family whose stable identity and dependencies can be located in an already authenticated artifact. Do not assume the current schema has suitable section offsets/indexes; inspect reader and manifest contracts. If new indexed sections are required, document schema/producer compatibility, versioning and invalidation before implementing. Do not add a second package loader.

```rust
struct AdmittedSemanticBacking {
    identity: ArtifactIdentity,
    producer: ProducerIdentity,
    bytes: SharedAuthenticatedBytes,
    // Validated existing or explicitly versioned index.
}
enum ProductSlot<T> {
    Unmaterialized(ValidatedLocation),
    Materializing,
    Ready(T),
    Rejected(AdmissionFailure),
}
```

Conceptual state only: reuse existing import/cache types. A validated location is not itself a validated semantic value; the transition to Ready runs all required record, relocation and dependency checks. Prevent duplicate work with existing acquisition synchronization or a single-flight mechanism if actual concurrency requires it. A recursion cycle is handled by the owning semantic product contract, not by returning a partial object.

### Patch C — mandatory validation and negative authority

Authentication and mandatory structural/cross-reference validation must remain complete even when a value is unreferenced. Separate required scanning from optional allocation/reconstruction, and explicitly state what is validated at admission versus at materialization under the existing format rules. Do not postpone malformed unreferenced content rejection if admission currently requires it. Candidate indexes must expose complete relevant contributions and empty/fallback buckets; demand cannot mean overlooking an unmaterialized matching impl.

Keep admitted immutable backing alive for all outstanding product references. Stable identity relocation and type store overlay ownership must preserve shared canonical IDs. Materialization must obey caller allocation/recursion/step limits; cancellation does not publish a Ready slot. Handle stale/missing dependencies, invalid index offsets, overlapping/duplicate records and cross-reference anomalies through existing artifact errors. No hidden source reads in source-denied operation.

### Patch D — qualification and adoption

| Fixture | Required observation |
|---|---|
| Dependency with many unused exports | Optional materialization follows referenced subset |
| Repeated demand for same product | Reuse admitted typed value without repeated decode |
| Referenced transitive products | All dependencies available, no partial publication |
| Malformed unreferenced record | Same mandatory admission disposition |
| Corrupt index or stable-ID reference | Fail closed; no unsafe partial import |
| Matching impl in unused declaration set | Complete candidate discovery and negative authority |
| Source-free dependency | Identical output without source fallback |
| First-use latency | No unacceptable deferred latency or repeated IO |

Hold referenced subset fixed, increase unreferenced exports geometrically, and report mandatory admission separately from optional materialization, peak/retained RSS and time-to-first-use. Compare full cold compile and repeated requests; measure the index and lazy slot overhead. Expand family by family only where net benefit is demonstrated. If the existing architecture already materializes on demand, or the mandatory validation floor eliminates benefit, close the investigation as deferred-with-evidence without unnecessary format changes.

## Verification and acceptance

- [ ] Fixed referenced product subset with increasing unreferenced exports: report mandatory admission separately from optional materialization; certified optional decode/materialization scales with demand.
- [ ] Malformed section/index/cross-reference, stale producer, missing dependency, resource exhaustion, cancellation and source-denied compilation fail or recover exactly as required; full validation never skipped.
- [ ] Cold eager/lazy parity for types, declarations, conformance/negative candidate discovery, diagnostics and executable output; first-use latency and peak/retained RSS reported.
- [ ] If profile shows mandatory admission dominates or existing reader already achieves locality, defer with evidence rather than add format complexity.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/optimization/semantic/execution/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/modules/package_executable.rs::CheckClosure::admit and resume already validate and resume package state. This does not establish demand-driven semantic materialization.

Profile loader stages before choosing a bounded product family. Preserve mandatory validation and negative authority on demand. No tests or builds were run for this review.
