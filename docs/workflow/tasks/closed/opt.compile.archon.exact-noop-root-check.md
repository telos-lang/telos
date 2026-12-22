---
ticket_code: T0157
legacy_id: ACQ-002
---

# opt.compile.archon.exact-noop-root-check — Exact no-op root check via validated semantic freshness

State: **CLOSED — Phase A complete; Phase B no-go**

Status: **PHASE A IMPLEMENTED — MEASURED_VERIFIED; PHASE B DEFERRED** (see [opt log](../../logs/opt/2026-12-07-archon-check-exact-noop-freshness.md))

Priority: **P0**

Coordinate this qualification with `opt.compile.package-build-scheduling-and-incrementality`, `opt.compile.freshness-order-and-projection`, or `opt.artifact.authenticated-admission-reuse`.

Analysis: [../../plans/optimization/compiler/archon/analysis/exact-noop-root-check-authority.md](../../plans/optimization/compiler/archon/analysis/exact-noop-root-check-authority.md)

## Objective

Avoid root semantic capture for `BuildAction::Check` when current semantic inputs are provably identical to a previously successful, independently validated package compilation.

The fast path must preserve Telos's existing rule that disposable manifests and unsigned serialized receipts are not authority.

## Phase A — required

Reuse a prior validated package artifact to authorize exact no-op check success.

### Freshness authority

Require exact/conservative equality for:

- package name, namespace and version;
- selected target and realized source entry;
- normalized package graph/configuration identity;
- source module set and content fingerprints;
- exact Universe authority;
- exact dependency artifact identities plus interface digests;
- frontend producer fingerprint;
- semantic producer fingerprint;
- shared producer fingerprint.

Lowering/container producer mismatches must not intrinsically invalidate semantic freshness, although the candidate artifact still has to admit under the current reader and validation policy.

The initial implementation may conservatively reuse the existing full-build exact key if factoring semantic producer scope would materially enlarge the patch, but the intended contract is semantic freshness, not executable/container freshness.

### Trust boundary

A freshness hit requires:

1. candidate state selected by compatible profile/configuration;
2. source/module/dependency authority comparison;
3. content-addressed prior object read and digest verification;
4. independent package admission against the exact current Universe and dependency artifacts;
5. current validation limits/policy;
6. canonical testing-framework issuer rules where applicable;
7. a process-local typed validation/freshness result.

A generation manifest alone cannot return Fresh.

### Control flow

```text
CheckOnly
  -> authenticate/build dependency closure
  -> validated semantic freshness probe
       -> Fresh: return success; no root semantic capture
       -> Miss: execute normal root check
            -> ACQ-001: use check-minimal products; no portable incremental graph or other discarded compiler-image projections
            -> ACQ-003: avoid wholesale module-value body reanalysis
```

### Product compatibility

The check freshness validator should accept either:

- a valid full executable package artifact; or
- a valid compiler-only package artifact,

because executable capability is not required to prove semantic check success.

## Phase B — conditional

Enable fresh-process **check -> check** no-op reuse after a successful check-only invocation.

Current checks publish no trusted root state, so Phase B cannot be implemented as a plain “green receipt” manifest.

An unsigned/digest-only serialized success record is explicitly forbidden.

The preferred candidate is a separately namespaced compiler-only semantic cache artifact admitted through the existing package artifact validator. However the current compiler-only writer invokes `ProgramCompiler::project_analyzed_for_package_image` to generate metadata, so publication may include avoidable lowering/projection cost.

Before Phase B implementation:

- measure compiler-only cache publication cost;
- determine whether metadata/projection can be produced without irrelevant lowering;
- define a state namespace that cannot replace the current full-build generation;
- specify cache capability and validation policy;
- specify hostile/tampered cache tests.

If these gates are not satisfied, defer Phase B rather than weaken cache trust.

## Required factoring

Do not duplicate exact-fresh classification inside Archon.

Factor a reusable semantic freshness probe/oracle from the existing incremental coordinator. It should own:

- source scan/module fingerprint comparison;
- semantic producer compatibility classification;
- configuration/dependency comparison;
- prior object lookup;
- validator callback / typed receipt handoff.

The artifact builder should continue using the same underlying classification logic for full build freshness.

## Existing source basis

- `telos-core/src/incremental/engine.rs::build_inner` already computes exact source/module/producer/dependency freshness and validates cached objects before `Disposition::Unchanged`.
- `telos-core/src/toolchain/execute.rs::build_package_artifact_incremental` constructs package/configuration/Universe/dependency authority and returns a typed validated prior.
- `archon/src/build.rs::package_state_dir` provides the package-local durable state location.
- root `BuildAction::Check` currently bypasses this machinery and invokes `check_package` directly.
- `check_package` currently publishes no root state.

## Correctness matrix

Phase A must cover:

- prior valid build + exact source -> check fast hit;
- source body edit -> miss and real semantic check;
- signature edit -> miss;
- import/module-set change -> miss;
- conformance change -> miss;
- dependency artifact change -> miss;
- Universe change -> miss;
- target/entry/configuration change -> miss;
- frontend/semantic/shared producer change -> miss;
- lowering-only producer change -> semantic hit when candidate still admits;
- container-only producer change -> semantic hit when candidate still admits;
- missing/corrupt prior object -> miss/fail-closed normal check, never false success;
- forged/stale manifest -> no false success;
- changed validation limits/policy -> re-admit under current policy;
- canonical testing-framework source authority remains preserved;
- failed source edit does not overwrite prior valid state; edit -> revert can hit the retained valid generation where current-state selection permits.

## Structural performance assertions

On a Phase A exact hit:

```text
package.capture.total count = 0
semantic.update.total count = 0
package.incremental_graph count = 0
incremental_graph.canonicalization count = 0
```

The path may still perform source fingerprint scanning, dependency freshness/authentication and prior artifact admission.

## Performance qualification

Use debug builds for correctness first.

After Phase A passes:

1. build the preserved release target once;
2. create an `ecom` state with a valid matching root artifact;
3. measure exact-hit `archon check`;
4. separately measure a no-prior-root-artifact warm check;
5. report root capture count, validation/admission cost, source scan cost, toolchain load and command wall.

Do not compare Phase A exact-hit numbers against ordinary warm checks without recording the prerequisite root artifact state.

## Interaction with ACQ-001

ACQ-001 and ACQ-002 are independent layers:

- ACQ-002 removes the entire root capture on a proven exact hit.
- ACQ-001 removes discarded compiler-image products whenever a real check must execute, including the portable incremental graph as the largest measured component.
- ACQ-003 removes regressed wholesale module-value body reanalysis inside the remaining semantic validation path.

All three layers should remain independently measurable and enabled.

## Non-goals

- trusting an unsigned durable check receipt;
- weakening artifact admission;
- narrowing dependency authority to interface digest alone;
- changed-source semantic reuse;
- persistent query-value reuse;
- optimizing module-body semantics;
- altering executable artifact publication.

## Exit criteria

Phase A is complete when:

1. root check consults the common validated freshness oracle;
2. a matching prior validated package artifact authorizes success without root semantic capture;
3. every authority mismatch/failure falls back safely to a real check;
4. artifact/build freshness logic and check freshness share one classification substrate rather than diverging;
5. structural perf reports show zero root capture/semantic/graph spans on an exact hit;
6. matched release evidence records the actual gain.

Phase B is a separate completion gate and may remain deferred with an explicit no-go decision.

## 2026-12-08 controlled Ecom state matrix

Preserved release, detailed single observations: C2 3.764 s; W0 check after check 3.786 s (one capture, 362 callable body recomputations, no root current generation); W1 build 11.812 s then check 2.704 s (zero capture/semantic/graph); E1 edited body 3.756 s then restored 2.959 s (miss then hit); H1 corrupted object 3.884 s then restored 2.722 s (miss then hit). All commands passed. See ../../plans/optimization/compiler/archon/analysis/ecom-check-critical-path.md and ../../logs/planning/optimization/compiler/archon/evidence/ecom-state-matrix-20261208-021434/. Phase A behavior reconfirmed; Phase B remains open and gated on compiler-only publication/admission cost and complete authority. Do not publish a success-only cache or substitute full build for check.

## Live source reconciliation — 2026-12-21

Lifecycle **CLOSED** for the Phase A scope. The live `IncrementalBuilder::probe_semantic_freshness` shares the semantic-prior classifier, and `check_package_with_state` independently admits the prior artifact before accepting a hit. All three Archon check entry points use it. The live `semantic_freshness_probe_respects_producer_families_and_admission` test covers producer families, source edits/reversion, dependency mismatch, admission rejection and corrupt objects. The recorded Phase A release and state-matrix evidence above remains scoped to its original revision. This review inspected source and existing evidence without running tests.

**Phase B no-go.** Check-only invocations do not publish trusted root state. Compiler-only projection cost and independent cache authority have not met the stated gates. Keep check-to-check as a real semantic check until a separately namespaced, independently admitted semantic artifact has measured publication cost, a defined capability policy, and hostile-cache and changed-authority coverage.

Source anchors: `archon/src`; `docs/workflow/plans/optimization/compiler/archon/analysis/exact-noop-root-check-authority.md`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Related planning proposal

[01-retain-exact-check-generations.md](../../plans/optimization/compiler/incremental/01-retain-exact-check-generations.md) is the supporting planning record. [Current scope and acceptance](../planned/opt.compile.retained-check-worker.md) belong to T0238.


## Residual scope

- Proposal 01 follow-up and qualification are owned by [T0238](../planned/opt.compile.retained-check-worker.md). The closed scope above remains unchanged.
