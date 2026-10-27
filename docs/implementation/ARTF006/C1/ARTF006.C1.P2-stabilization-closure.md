---
id: ARTF006.C1.P2
category: ARTF
program: ARTF006
checkpoint: ARTF006.C1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
depends_on:
  - ARTF006.C1.P1
follows: ARTF006.C1.P1
supersedes: null
---

# ARTF006.C1.P2 — Runtime, Allocation, and Presentation Stabilization

## 0. Executor contract

Implement the architect-approved stabilization decisions and the user-directed
follow-up diagnoses in focused slices. Preserve the unrelated dirty files and
the established semantic, identity, allocation, and incremental invariants.
Record only completed evidence. Keep ARTF006.C1 as the shared lifecycle record.

## 1. Goal

Close the runtime generic-type, exact allocation-accounting, and warm/cold
PRESENTATION failures at their owning compiler/runtime boundaries.

## 2. Checkpoint acceptance objective

This is corrective stabilization within ARTF006.C1, not a new checkpoint. It
advances the existing deterministic compiler-presentation and real-Universe
acceptance objective. The three incidents remain independently owned and must
not be collapsed into one workaround.

## 3. Repository grounding

```text
repository: /Users/altunhasanli/dev/phalcom/phalcom
branch: main
revision at plan start: 2f3b608864324742c69b32852dfef65e726e896e
predecessor: ARTF006.C1.P1
```

Implementation and Cargo verification use `/tmp/phalcom-stabilization-check`,
a disposable checkout at the same revision containing only this plan's source
changes. The primary checkout contains user-owned parser/typing-example edits;
do not overwrite or stage those files.

Re-read named live paths before editing. Adapt mechanical drift locally. Treat
architecture, ownership, identity, or observable-contract changes as an
escalation condition.

## 4. Required reads before implementation

- Repository `AGENTS.md` and this plan.
- `docs/implementation/ARTF006/C1/CHECKPOINT.md`.
- P1 walkthrough and handoff.
- `docs/workflow/implementation-record-lifecycle-convention.md`.
- Architect ruling supplied on 27 October 2026 and the user's two follow-up
  decisions: diagnose artifact type environments; use borrowed scoped owners.
- Relevant test READMEs and the exact source/test paths in each task.

## 5. Normative and architectural authority

- The accepted generic-evidence projection and specialized-call identity guard
  remain authoritative; compiler lowering forwards only caller-owned evidence.
- `RuntimeTypeEnvironment` uses exact stable parameter identity. Missing
  bindings retain the intentional `Dynamic` erasure fallback; no name-based
  rescue or fabricated binding is permitted.
- Independently observed allocator requests must equal the production ledger;
  N-1 budgets must fail closed.
- `.telosc` cold and warm builds of the same source tree must produce identical
  bytes. Do not weaken parity or broaden incremental invalidation.
- `PresentationSectionV1` remains compiler-owned semantic projection. One
  normalized constraint order feeds rendered and structured signatures.
- Preserve source binder spelling per use without making alpha-equivalent
  semantic types use different canonical IDs.
- Preserve enum variant source order: enum variant sequence preserves declared
  source AST sequence across cold and warm presentation and metadata projections.
  Do not sort by names or stable IDs.

## 6. Takeover state

| Concept | Current owner | Inherited invariant |
|---|---|---|
| Detached callable executable identity | `CallableId` and `detached_method_objects` | Source and artifact methods use canonical callable identity. |
| Detached callable runtime metadata | VM binder and `RuntimeTypingRegistry::lookup_callable_metadata` | Exact callable identity and selector are validated; conflicting method-object bindings fail closed. |
| Runtime generic type environment | `phalcom-core/src/typing/environment.rs` | Exact `StableTypeParameterRef` lookup; absent bindings erase to Dynamic. |
| Semantic proof projection | semantic evidence + `semantic_lowering.rs` | Caller-slot forwarding accepts only caller-assumed prerequisite proofs. |
| Native external module world | `phalcom-modules/src/compiler_artifact.rs` | Borrowed V4/V5 views feed one charged native materializer and preserve prefix authority. |
| Scoped artifact identity owner | `phalcom-semantic/src/artifact/identity.rs` and importer callers | Borrowed scoped owner avoids cloning the owner catalog during import. |
| Presentation constraints | `phalcom-semantic/src/api_surface.rs` | Stable structural keys, not arena TypeId order, define portable ordering. |
| Per-use type-lambda spelling | `api_surface.rs` / `signature_presenter.rs` | Alias binder names come from the owning alias at projection time. |

## 7. Architecture

### Runtime

Keep the common exact metadata binder shared by source compilation and artifact
materialization. Diagnose the remaining artifact-only `Complex<Dynamic>` by
tracing the artifact executable's type roots, stable owner references,
conformance bindings, and caller type environment. Repair the earliest wrong
artifact/type-environment association. Runtime fallback behavior, proof
formation, and specialized-call identity validation are fixed.

### Allocation

Use borrowed V4/V5 module-world readers and borrowed scoped artifact owners.
Charge actual native/import allocations at their owners. Continue from the
first divergent allocation stage; keep exact equality and N-1 rejection.
Fingerprint scratch allocation must be eliminated or charged precisely at its
owning boundary, without a reconciliation constant or tolerance.

### Presentation

Use one stable semantic constraint sequence for rendered and structured
presentation. Keep alpha-equivalent type-lambda identity canonical while
selecting source binder names from the declaration/use provenance. Preserve
enum variant source order across cold and warm builds, with the needed
source provenance represented at the compiler-owned boundary.

## 8. Ownership boundaries

### Owns

- Runtime callable metadata registration and artifact executable type-root /
  environment association for the generic realization regression.
- Borrowed module-world loading, borrowed scoped identity owners, and exact
  allocation-ledger closure for the focused full-Universe loader.
- Stable presentation constraint order, per-use binder display names, and
  deterministic enum member ordering across cold/warm projections.
- Focused regressions and lifecycle records for the above.

### Does not own

- Generic semantic proof formation or caller-assumption projection.
- Specialized-call identity validation, runtime erasure policy, or GC policy.
- Allocation tolerances, post-hoc reconciliation, or altered N-1 semantics.
- Blanket semantic invalidation, fingerprint inflation, schema-version changes,
  or UI-side semantic reconstruction.
- Unrelated baseline failures (selector, CLI diagnostic, random-generator
  typing) unless they become necessary to a named acceptance gate.

## 9. Global invariants

- **INV-01 — Exact runtime identity:** selected callable, attached metadata
  `StableCallableRef`, and specialized-call recipe identity agree exactly.
- **INV-02 — Exact generic ownership:** type parameter substitution uses stable
  owner and ordinal identity; no display-name fallback.
- **INV-03 — Proof ownership:** only caller-owned assumed evidence is forwarded
  through caller runtime slots.
- **INV-04 — Allocation equality:** independent allocator requests equal the
  production ledger at each measured stage and overall; N-1 still rejects.
- **INV-05 — Borrowed adaptation:** validated V4/V5 worlds are read through
  borrowed views without a deep-cloned compatibility DTO.
- **INV-06 — Presentation determinism:** equivalent semantic constraints and
  the same source tree yield identical rendered/structured PRESENTATION data
  and whole-artifact bytes across cold and warm builds.
- **INV-07 — Source spelling is per use:** alpha-equivalent type lambdas retain
  canonical semantic identity while each source declaration displays its own
  binder names.
- **INV-08 — Incremental locality:** only products affected by exact dependency
  edges are recomputed; no blanket invalidation is introduced.

## 10. Non-goals

- Do not patch `Complex<T>` or `Bytes.size` source declarations as a symptom fix.
- Do not turn missing metadata into selector-only dispatch.
- Do not relax exact equality or guess allocation charges from observed totals.
- Do not sort constraints or variants by display strings.
- Do not let source provenance alter semantic type identity.
- Do not update expected artifact bytes before cold/cold determinism is known.

## 11. Expected impact map

### Expected source areas

- `phalcom-core/src/{artifact/materialize.rs,compiler/lib/impl_decl.rs,modules/compile.rs,typing/environment.rs,vm/dispatch.rs}` — exact runtime registration and artifact type environments.
- `phalcom-modules/src/compiler_artifact.rs` — borrowed module-world materialization.
- `phalcom-semantic/src/artifact/{identity.rs,import.rs,mod.rs,query.rs}` — borrowed scoped owner and import allocations.
- `phalcom-semantic/src/{conformance_identity.rs,api_surface.rs,api_surface/signature_presenter.rs}` — fingerprint scratch accounting and deterministic presentation.
- Focused core, allocation, and semantic tests named by the checkpoint/handoff.

### Expected tests

- Artifact-backed and source-built generic contextual realization.
- Exact metadata registration and failure cases.
- Full-Universe allocation equality and N-1 rejection.
- Stable constraint projection and per-use binder spelling.
- Quick S4 warm/cold whole-artifact parity, after its presentation section is
  independently equal.

### Expected documentation/state

- Update `CHECKPOINT.md` at meaningful gates.
- This plan's walkthrough and handoff.

## 12. Implementer decision authority

### FIXED

- Exact canonical callable and type-parameter identity.
- Borrowed V4/V5/scoped-owner architecture.
- Exact allocation equality and N-1 behavior.
- Stable structural presentation ordering shared by rendered and structured
  output.
- Per-use source binder spelling.
- No weakening of semantic proof projection or runtime validation.

### MECHANICALLY FLEXIBLE

- Private helper names, borrowed-view representation, fallible allocation
  plumbing, and local test fixture arrangement.
- Equivalent ways to carry source provenance, provided it stays compiler-owned
  and does not enter canonical semantic identity.

### VERIFY-FIRST

| Assumption | Where | If false |
|---|---|---|
| Fresh Universe artifact reproduces the artifact-only type mismatch | Focused artifact-backed test with explicit fresh artifact path | Diagnose producer versus stale artifact before changing owners. |
| The first remaining allocation delta is in portable fingerprint scratch | First divergent ledger row after borrowed scopes | Fix only the actual first owner; reassess plan boundary if architectural. |
| Variant source order is the intended stable PRESENTATION contract | Ratified user decision: preserve source order | Maintain durable source-order sequence; do not sort by names or session-local IDs. |
| Source provenance can be projected per use without changing canonical type identity | Alias/lambda/enum projection paths | Stop if an ownership or identity redesign is required. |

## 13. Tasks and gates

### T1 — Close artifact runtime type-environment diagnosis

1. Build a fresh canonical Universe artifact in the isolated checkout.
2. Run the exact artifact-backed realization test against it.
3. If it still yields Dynamic, capture the executable type root's stable
   module/owner/ordinal at compilation, materialization, and invocation.
4. Repair the earliest inconsistent association. Keep the exact missing-binding
   fallback and specialized-call guard unchanged.
5. Prove both artifact-backed and source-built Int/Float results.

**G1:** The test reports exact `Complex<Int>` and `Complex<Float>` in both
install paths, with exact callable metadata validation intact.

### T2 — Close exact allocation accounting

1. Confirm the borrowed V4/V5 loaders and borrowed scoped-owner changes are in
   the measured test checkout.
2. Run the focused allocation test and retain the first nonzero stage/subrow.
3. Repair scratch/materialization allocation at its actual owner using
   allocation-aware data structures or exact precharges before allocation.
4. Re-run the same focused test through whole-loader and N-1 gates.

**G2:** Every stage and total closes exactly; N-1 rejects without exceeding
budget. No tolerance or guessed charge is added.

### T3 — Close deterministic presentation projection

1. Keep stable structural constraint ordering shared by rendered and
   structured output.
2. Preserve each type alias's source binder names per use while maintaining
   canonical alpha-equivalent type identity.
3. Apply the ratified enum ordering decision (preserve source order) with
   explicit source sequence carried through artifact export/import into the
   presentation boundary.
4. Add a narrow regression for the different interning orders, alias binder
   spelling, and the Universe enum example.
5. Run quick S4 warm/cold parity and compare whole-artifact bytes.

**G3:** Cold A, cold B, and warm projection have byte-identical PRESENTATION
and whole artifacts without added invalidation.

## 14. Verification budget

Run gates serially in BUILD/STABILIZE order. Prefer the exact reproducer and
single focused tests. Do not run the ignored full edit matrix, workspace tests,
or workspace Clippy unless a focused gate requires them or the user requests
certification. Record interrupted or incomplete commands as such.

## 15. Completion contract

Complete P2 only after G1–G3 pass and the checkpoint, walkthrough, and handoff
are updated. Otherwise report `IN_PROGRESS` / `PARTIAL` / the strongest honest
verification value, with exact residual blockers and the next discriminator.
