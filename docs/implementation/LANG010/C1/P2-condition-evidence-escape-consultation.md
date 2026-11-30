---
id: PROOF-REFINEMENT-MEASURE.P2-CONSULTATION-2026-11-05
kind: consultation-packet
status: OPEN
branch: codex/proof-refinement-measure-integration
revision: a33690a1c
---

# P2 condition-evidence escape consultation

## Progress snapshot

| Plan | Status | What is established | What still prevents acceptance |
|---|---|---|---|
| LANG010.C1.P1 | BLOCKED / PARTIAL / BASELINE_BLOCKED | Primary `call(...)` migration and the bounded tuple source repair are implemented. The latest strict G1 census dropped from six errors to four. | Three `Iterable` conformance conflicts and one incomplete `TypeTest` conformance remain outside the user-approved P1 scope. Artifact currentness is deferred. |
| PROOF-REFINEMENT-MEASURE.P2 | BLOCKED / PARTIAL / BASELINE_BLOCKED | Open static-application identity, specialization, proof-context retention, focused dependency checks, canonical authority checks, and type-graph export/import have focused evidence. | The required source-denied provider acceptance test fails before provider construction because `LineMap.init`'s local `sub` lacks a canonical formal attachment. The user ruled that prerequisite outside P2. |

The latest pushed revision is `a33690a1c`; the requested branch matches its upstream. `main` remains at `1dc555426e29032c3785d7a853afd7e8478975c4`. The Universe artifact hash remains `0b5600383dba69963f2756d2387d23e196657b33fe658cb6b6699ecfcc34150c`.

The shared worktree also contains separate Buildwork edits: `docs/work/history/buildwork/ratified/proto.md` is deleted and `docs/work/history/buildwork/proto/` is untracked. They are not part of P2 and remain untouched.

Only P1 and P2 plan files are present in `docs/implementation/LANG010/C1/`; this packet does not claim P3–P5 are implemented.

## 1. Identity

- Program: LANG010 / proof-refinement Measure integration
- Checkpoint: `LANG010.C1`
- Plans: `LANG010.C1.P1`, `PROOF-REFINEMENT-MEASURE.P2`
- Task/gate: P2.T4–T9, especially P2.T5 result publication, P2.T8 canonical program fidelity, and P2.T9 source-denied provider acceptance
- Repository/worktree: `/Users/altunhasanli/.codex/worktrees/proof-refinement-measure/telos`
- Branch: `codex/proof-refinement-measure-integration`
- Current revision: `a33690a1c` (`test(semantic): round-trip open static type applications`)
- Upstream divergence: `0 0`

## 2. Escalation trigger

The P2 plan requires a semantic decision about whether proof-dependent results may escape a checked branch. Its two permitted outcomes have different semantic behavior. The current implementation sets `CONDITION_EVIDENCE_ESCAPE_CHECKED` to `true`, while the full source-denied artifact test that would verify proof-dependency preservation cannot reach provider construction because of the separate `LineMap.init` publication failure.

This reaches the consultation triggers for an unresolved cross-layer semantic contract and for deciding whether a stated soundness invariant is proven. The implementation will not change the flag or weaken the P2 exit gate before that decision.

## 3. Required invariant

From P2 §7 and the branch's established design:

- A condition witness may refine computation inside the branch where the proposition is checked.
- A result that depends on that witness must retain the exact proof dependency in residual, application, memo, and query identities where later specialization can reuse the result.
- Specialization must substitute and validate the trusted context; a conflicting binding must not reuse a proof-dependent result.
- A branch-local witness must not become unconditional global conformance evidence.
- Checked-source and canonical evaluation must agree, and artifact publication/import must preserve the authority needed for source-free specialization.

P2 does not own the independent body-local source-attachment defect or relational comparison execution. The user has ruled both out of P2 scope.

## 4. Expected architecture

The checker publishes the proof predicate and canonical checked application. The evaluator records consumed branch evidence in `StaticTrustedBranchContext`. When that evidence refines an associated projection, the used proof goal is carried into trusted application/residual context and the relevant identities. Specialization substitutes and validates that context before reuse. Artifact export/import must preserve the checked predicate and canonical static program so a source-free consumer can perform the same specialization.

The full required end-to-end proof is P2.T9, `open_proof_resolver_specializes_from_source_denied_provider_artifact`: build a provider, inspect the proof predicate, remove provider source, specialize from the imported artifact, remove consumer source, then load and execute the source-free package chain.

## 5. Observed behavior

The current code declares `CONDITION_EVIDENCE_ESCAPE_CHECKED: bool = true` in `telos-semantic/src/static_eval/machine.rs`. `normalize_condition_type` uses branch condition proofs during projection normalization, records used proof goals in `inherited_trusted_branch_context`, and leaves the context evaluator-local while the canonical program retains the checked predicate.

Focused semantic and codec tests cover context substitution/conflict handling, distinct memo/residual identities, non-escape at joins, independent later results, source/canonical proof-branch parity, and canonical-program round-trip of a `Conforms` predicate. The new type-graph round-trip test covers canonical and scoped `StaticApplication` export/import in a generic type-lambda signature.

The source-denied test has not reached provider build. Its recorded failure is:

```text
callable: universe:text.line_map::LineMap.init
binding: BindingId(1), name `sub`, range 1405..1408, origin BodyLocal
failure: callable source binding lacks its canonical formal attachment
```

The run stopped before provider artifact construction, source deletion, consumer specialization, or source-free execution. No artifact was changed.

## 6. Minimal reproduction

P2 exit command:

```sh
RUSTFLAGS='' cargo test -p telos-core --test core \
  open_proof_resolver_specializes_from_source_denied_provider_artifact \
  -j 2 -- --test-threads=1 --nocapture
```

Recorded result: one test selected; it failed during canonical Universe image publication at the missing formal attachment for `LineMap.init`'s body-local `sub`. The result does not establish a defect in proof-context serialization because the provider artifact was never built.

Expected result after the separate publication prerequisite is resolved: the provider artifact retains the canonical proof predicate; consumer specialization returns `Bool`; source-free loading and execution produce `true` after both provider and consumer source are removed.

## 7. Relevant code path

```text
checked condition / proof scope
  -> StaticEvaluator::normalize_condition_type
  -> used proof goals
  -> StaticTrustedBranchContext
  -> application/residual/memo/query identity
  -> specialization substitutes and validates trusted context
  -> canonical static-program export/import
  -> source-denied consumer specialization (not reached by P2.T9)
```

Primary files:

- `telos-semantic/src/static_eval/machine.rs`
- `telos-semantic/src/static_eval/application.rs`
- `telos-semantic/src/static_eval/specialize.rs`
- `telos-semantic/src/artifact/operational.rs`
- `telos-semantic/src/artifact/static_program_import.rs`
- `telos-core/tests/core/modules/static_callable_artifact.rs`

## 8. Scoped implementation diff

The branch already contains the P1 constructor migration, tuple source repair, P2 proof-context propagation and dependency work, and the P2 checked-operation authority correction. The latest P2-focused change adds `open_static_application_survives_export_and_import_in_generic_signature` in `telos-semantic/src/artifact/type_import.rs`; it verifies type-graph export/import of canonical and scoped static applications, stable definition identity, argument order, Type result kind, and binder positions.

The P2 authority correction requires ready checked expressions and exact checked static-operation authority for arithmetic. `NumberAdd` is the only arithmetic intrinsic currently authorized. The 27-row `i < j` dynamic boundary is rejected; relational execution and parity remain separate P0 work by user decision.

No P2 source-binding repair, Universe artifact refresh, or constructor change is in this diff. Current unrelated Buildwork edits are not included.

## 9. Evidence

Recorded focused P2 evidence:

- Open-application substitution and canonical/scoped artifact-import tests: 2/2.
- Trusted-condition memo, substitution/conflict, and residual-identity tests: 3/3.
- `static_type_application`: 5/5; closed missing-law regression: 1/1.
- Eight proof-refinement/projection regressions and imported-constant invalidation: all passed individually.
- Nested static-definition invalidation matches cold diagnostics.
- Checked/canonical resolver parity passes for a proven associated-type result and closed missing-law `StaticRaise`.
- Residual fingerprinting distinguishes trusted proof contexts.
- Canonical-program artifact round-trip preserves the `Conforms` predicate, stable owner, result kind, and relocated type IDs.
- `open_static_application_survives_export_and_import_in_generic_signature` passed 1/1 on the current branch:

  ```sh
  RUSTFLAGS='' cargo test -p telos-semantic --lib \
    open_static_application_survives_export_and_import_in_generic_signature \
    -j 2 -- --test-threads=1 --nocapture
  ```

- Focused operation-authority tests pass: nested-iteration authority 2/2, NumberAdd lowering 1/1, unary rejection 1/1, checked static-body evaluation 1/1, and resolver parity 1/1.
- The source-denied P2 exit test failed before provider construction for the missing `LineMap.init` attachment above.
- Latest strict P1 G1 selected one test and failed with four `impl.conformance.incomplete` diagnostics: `Iterable` for `IndexedDict` (`6524..6896`), `Map` (`5214..5721`), and `StringByteSequence` (`28432..28784`), plus `TypeTest` in `typing.types` (`801..839`).
- Universe artifact currentness was not run. The committed artifact remains untouched.
- No workspace-wide suite was run.

## 10. Implementer's causal hypothesis

At the semantic level, proof-dependent projection results appear scoped correctly: used goals enter trusted context, context affects identity, and specialization validates substitutions. The missing source-denied run leaves the final artifact boundary unproven. The current `true` flag therefore has broader support than the plan's complete Outcome A evidence currently demonstrates.

This is a confidence boundary, not evidence that the present semantic implementation is unsound. P2.T9's early failure is caused by source-binding publication before the provider artifact exists.

## 11. Alternative hypotheses

1. **Semantic proof is sufficient for the flag; T9 is a separate acceptance blocker.** The canonical program retains the predicate, codec tests preserve relevant authority, and focused tests establish identity and substitution. Under this view, `CONDITION_EVIDENCE_ESCAPE_CHECKED` may remain `true` while P2 remains incomplete at T9.
2. **The plan's Outcome A is conjunctive.** Because source-denied artifact specialization is one of the required conditions, the flag cannot be considered proven until T9 passes. Under this view, P2 must follow Outcome B or add a narrower fail-closed boundary pending T9.
3. **The flag name does not directly represent the whole escape guarantee.** Its actual effect may only permit in-branch projection normalization, while residual publication remains guarded by the trusted context. If so, the flag and plan wording need a more precise semantic mapping before deciding whether to disable it.

## 12. Attempts already made

- Added trusted proof context to static application/residual/memo identity and specialization state. Focused tests cover proof substitution, conflict invalidation, and identity distinction.
- Added tests for branch escape rejection, independent-result non-contamination, open runtime proof behavior, and source/canonical resolver parity.
- Added a canonical-program artifact test preserving a `Conforms` predicate and a type-graph export/import test preserving `StaticApplication` identity and arguments.
- The required source-denied test was attempted once. It stopped before provider construction at the separate missing source attachment. It has not been retried because that prerequisite has not changed.
- No attempt has been made to toggle the escape flag: that would change proof-refinement semantics and requires the requested architectural decision.

## 13. Why local authority is insufficient

The remaining decision determines whether a proof-dependent type result may escape an evaluator branch and be reused after generic specialization. The source/canonical/artifact boundary is part of the invariant, but the user has explicitly kept the source-binding repair outside P2. A local workaround that skips canonical Universe publication or reconstructs missing formal attachment would cross the accepted ownership boundary and would not prove the production source-denied path.

## 14. Decision requested

Does the existing semantic and codec evidence justify keeping `CONDITION_EVIDENCE_ESCAPE_CHECKED` enabled while P2.T9 remains blocked before provider build, or must P2 take Outcome B until source-denied specialization passes? If Outcome B is required, specify the narrowest safe boundary: branch-local proof use may remain available, but what exact result publication or reuse must fail closed pending T9?

## Remaining work

1. Resolve the condition-evidence escape decision above and record it in `CHECKPOINT.md` before changing the flag or result-publication behavior.
2. Keep the `LineMap.init` source-binding attachment repair outside P2. Once that separate prerequisite changes, rerun P2.T9 once; it must reach provider export, source deletion, consumer specialization, source-free loading, and execution.
3. Keep P1 strict. Its latest G1 census has four out-of-scope errors; do not run artifact currentness while G1 is nonzero. Any scope expansion requires the user's existing consultation decisions to be revisited explicitly.
4. Keep relational static-loop execution and source/canonical parity in separate P0 work. Do not restore syntax-authorized comparison lowering.
5. Locate or receive P3–P5 plans before treating those portions of the overall goal as executable work; no such plan documents are currently in this C1 directory.

## Settled scope decisions

- Keep the `LineMap.init` source-binding publication defect outside P2.
- Keep relational comparison execution and source/canonical parity outside P2 as P0 work.
- Preserve the current trait specification for incompatible inherent selector conflicts; do not implement explicit-witness precedence under the current spec.
- Keep P1 bounded: collection/API redesign, runtime `Testable<B>` checking, and general `CompleteTypePack` constructor inference remain excluded.
- Do not refresh `artifacts/universe.telosc` or merge into `main`.
