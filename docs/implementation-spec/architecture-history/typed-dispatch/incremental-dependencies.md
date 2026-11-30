# Typed-dispatch incremental dependency architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative architecture requirements for Telos NEXT**; not a
claim of completed implementation or certification. Reconciled 2026-11-30.

This chapter owns the dependency and invalidation boundary for typed dispatch.
[artifacts.md](artifacts.md) owns portable reconstruction, [behavior-kernel.md](behavior-kernel.md)
owns route semantics, [execution.md](execution.md) owns lowering/execution, and
[the artifact specification](../../../spec/compiler/telosc.md) owns wire formats.
The [buildwork architecture packet](../../../work/history/buildwork/arch/typed-dispatch/README.md)
is historical input, not an alternative authority.

## 1. Independent authorities

[Artifact architecture](artifacts.md#16-package-and-linked-generation-authority)
owns package versus linked-generation composition scope. This chapter owns
incremental semantic dependency and reuse requirements, not wire formats.

- **ARCH-INC-SEMANTIC-WORLD.** The portable semantic world is the authority for
  source-free semantic reconstruction. Query-image reuse metadata, lowering
  plans and runtime caches cannot repair missing semantic-world facts by
  reverse engineering executable products.
- **ARCH-INC-IDENTITY-VERSION.** Stable logical identity and semantic version
  are independent. A body revision does not change logical route arm identity
  solely because its implementation changed. A caller-visible contract change
  invalidates dependent proofs even when identity is unchanged. Actual identity
  formation follows the behavioral kernel.
- **ARCH-INC-LAYERED-FINGERPRINTS.** Keep route/domain contracts, implementation
  bodies, proof dependencies and executable plans distinguishable for reuse.
  A planner-only change must not invalidate semantic answers solely because
  the planner version changed. Runtime cache state has no portable authority.

## 2. Dependency precision

- **ARCH-INC-ACTUAL-READS.** A reusable proof or application records the
  semantic inputs actually used, including applicable receiver specialization,
  exact selector, generic constraints, relevant arm contracts, conditional
  contributions and hierarchy/conformance facts. A narrower dependency is
  permitted only when it accounts for all inputs capable of changing the answer.
- **ARCH-INC-NEGATIVE-FACTS.** When absence of an entry or applicable arm is used
  as evidence, record the dependency supporting that absence. An open-world
  negative observation is not a permanent closure certificate. Exact/rest
  precedence and candidate catalog changes must invalidate dependent negatives
  where they can change the answer.
- **ARCH-INC-OPEN-WORLD.** Persisted open-world evidence is reusable only under
  the owning policy's explicit validation of the relevant candidate universe.
  Compact encoding is not proof of structural eligibility.
- **ARCH-INC-QUERY-BOUNDARY.** Introduce independently memoized query families
  for real dependency boundaries, not for every internal route structure.
  Representation/profile support, canonical artifact eligibility and incremental
  evidence reuse must not be inferred from one another.

## 3. Invalidation obligations

| Change | Required semantic/executable consequence |
|---|---|
| Implementation body only, with unchanged semantic contract and evidence | Preserve route identity and unaffected contract proofs; refresh affected executable/static-evaluation products. |
| Parameter domain, generic bound, result, finality or caller-visible effect contract | Revalidate affected route formation, coverage, conformance and application evidence; rebuild dependent executable products as necessary. |
| Add/remove an arm or applicable contribution | Revalidate affected entries and negative facts, including rest-backed lookup and conditional applicability. |
| Hierarchy or conformance change | Revalidate proofs consuming affected relation or candidate-universe facts. |
| Unrelated selector change | Preserve unrelated products where dependencies establish independence; conservative recomputation is safe but not a performance certification. |
| Planner version only | Rebuild affected plans without changing semantic identity or answers. |

An edit described as body-only is not evidence that the effect, termination,
static evaluation or other caller-visible facts are unchanged. Those facts
must be validated independently before reuse.

## 4. Current implementation boundary (non-normative source map)

For the broader source boundary see [implementation-map.md](../../../spec/arch/typed-dispatch/implementation-map.md).
The following additional policy details were inspected at `fdd3ccfce` with
concurrent uncommitted work:

- `telos-semantic/src/db/key.rs` has `CallableDeclarationContract`,
  `EffectiveWitnessRoute` and exact `ModuleBehaviorRoute(ModuleId, Selector)`
  query coordinates. This does not establish full per-route invalidation.
- `telos-semantic/src/canonical_image.rs` owns `canonical_query_persistence`:
  structural eligibility, open-world and unsupported classifications.
- `telos-semantic/src/incremental/policy.rs` separately defines incremental
  `ValueAndEvidence`, `EvidenceOnly` and `SessionOnly`. The old buildwork
  prohibition on this separate policy is obsolete. Parsed modules and source
  attachments have evidence-only exceptions; open-world products otherwise
  remain session-only under the inspected policy.
- `telos-semantic/src/artifact/query_policy.rs` consumes canonical persistence
  policy for artifact planning. Do not introduce another eligibility registry.

Historical schema-version predictions and proposed stable Rust record names
are not carried forward. Consult the current artifact owner and schema code.
The source map is illustrative and must be rechecked when implementation changes.

## 5. Certification

Demonstrate cold/warm and source/source-free agreement, negative-dependency
invalidation after applicable arm or hierarchy additions, body/contract
separation, planner-only invalidation, and rejection or revalidation of stale
open-world evidence. Include exact/rest and conditional routes. A source map
or a successful compile is not evidence that these differential gates pass.
