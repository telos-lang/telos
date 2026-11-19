# Typed-interception research checkpoint

**Branch:** `next` · **Updated:** 2026-11-19 · **Base revision:** `d7daf6457`

## Done

**Formal (CHECKED_PROOF, runs `../probes/evidence/runs/2026-11-18-p3-ratified/` and `../probes/evidence/runs/2026-11-19-p3-extension-formal/`).** `gate-p3.sh all`: 22/22 libraries compile, 236/236 theorems closed under the global context across 20 audited libraries; base kernel gate 8/8, 217/217. Mutation controls on the calculus and on the four extensions fail as required; an injected axiom fails the audit.

- TI-N1 (order level and operational), TI-N2, TI-N3.
- Mediation calculus aligned with the ratified suite: Site / ExposedArm / Source keys, proven and checked sites, no finality bypass, live re-selecting Proceed. Preservation, progress, strong normalization, termination, arm-contract integrity, proven-site no-rejection, identity transparency (TI-P7), continuation-result leakage.
- Finite instantiation over `FiniteDispatchCore`: TI-P1 construction, TI-P3 re-selection, selection naturality, result-only exposed selection equals the image of source selection, exposed-arm provenance, finite transformation theorem, finite total correctness with every machine premise discharged.
- Composition: TI-P6 stacks, TI-P6T staged transformed stacks, TI-P8 live Proceed over the P1 seed, TI-P9 rest/fixed G, TI-P11 scoped authority.

**Manuscript.** [paper.md](paper.md) rewritten against the ratified design and the checked proofs; Section 9 reports the ratified production re-audit.

## Findings of this revision

1. The paper and the formal model predated the dispatch suite ratified 2026-11-16 (final-route bypass, Rekey-indexed transformer bound, no checked sites, argument maps excluded). All four are corrected.
2. The previous progress theorem rested on `final_direct_progress`, quantified over every contract; in any nontrivial model it forces finality to be empty, so the final branch was vacuous and no bridge discharged it. Removed with the bypass.
3. `one_symbolic_rest_stub_has_selector_independent_identity` proved only `x = x`; replaced.
4. The Python reference model and the trace oracle (now schema 3) implement the ratified semantics; model controls ran in `probes/evidence/runs/2026-11-18-p3-model`.

## Not done

- **Production implementation.** Implementation pass done ([production-correspondence-p3-implementation.md](production-correspondence-p3-implementation.md), run `../probes/evidence/runs/2026-11-19-p3-production-trace/`): site modes, surface-route Site/Arm, live per-send handler resolution, `Invocation.continuation`, continuation tokens, escaped-continuation leases and a schema-3 trace recorder. Oracle PASS for plain, stacked, final-route and (since the C10 re-acquisition, after checked send-site contracts C8 to C10) checked-reject traces. Open, in order: (1) TI-P5C has no checked-accept trace and only one traced checked path; proven sites carry no caller A/R (CALL-NO-ARM-CONFLATION, deferred); (2) a subclass `impl Intercept<S>` is never reached because detached impl methods resolve before the receiver class (TI-P4); (3) ratified transforming path (`Transformation`, `MappedArmOf`, exposed-arm selection) and Rekey removal; two Rekey-era tests still fail to compile; (4) TI-E1; (5) package artifacts cannot carry proxy-creation evidence.
- **Formal extensions.** Generic route families and symbolic transformed surfaces in the finite instantiation (the commutation lemma in `TypedInterceptionGenericFamilies.v` holds only under pointwise premises). `LowerArguments` and the explicit-forward deputy rule are now checked (scoped models).
- **Evaluation.** Interceptor corpus, dispatch-agreement differential, opacity attack suite, allocation and latency protocol (gates G5–G7).
- **Novelty.** Primary-source comparison against Join Point Interfaces and typed operation-algebra transformations (gate G1).

## Paper-side extension implementation pass (2026-11-19)

A non-Rust paper-side pass was authored after the production trace re-audit. It does **not** promote any production claim.

- Added `TypedInterceptionLowerArguments.v`: typed intrinsic pack traversal preserving position, labels, rest topology, assigned lane and source slot typing. Status: **AUTHORED_NOT_RUN / UNCHECKED**.
- Added `TypedInterceptionGenericFamilies.v`: mapped-arm / fixed-ground-instantiation commutation under explicit pointwise FA/FR commutation premises. Status: **AUTHORED_NOT_RUN / UNCHECKED**.
- Added `TypedInterceptionForwardAuthority.v`: explicit-forward confused-deputy boundary separating hidden-target creator authority from authority for an explicit forwarding target. Status: **AUTHORED_NOT_RUN / UNCHECKED**.
- Added `TypedInterceptionEvidenceRoles.v`: regression model separating checked Site, proven Call, ArmOf, Intercepted and mapped provenance roles. Status: **AUTHORED_NOT_RUN / UNCHECKED**.
- Registered the new libraries in `formal/_CoqProject` and `formal/gate-p3.sh`. The P3 Coq gate was deliberately **not run** in this pass.
- Added focused Python model controls for nonidentity FA, mapped-domain collapse, provenance collision and fixed G.
- Added schema-3 oracle controls for nonidentity FA and provenance collision without changing the trace schema.
- Added `interception_ratified_surface_audit.py` and mutation controls TI-M89..TI-M96.
- Validation was intentionally narrow: the newly authored Python files were syntax-compiled locally; the two isolated ratified-surface audit unit tests passed. No whole model suite, Coq gate, Cargo suite or GitHub Actions workflow was run.

The four formal extensions remain open until `gate-p3.sh` and the assumption audit are run successfully in an environment with Coq 8.20.1. Production correspondence remains blocked on the previously recorded Telos implementation gaps.


## Paper-side evidence hardening pass (2026-11-19)

A second non-Rust paper-side pass hardened evidence granularity and static correspondence tooling. It does **not** promote production or proof status.

- Added `interception_artifact_portability_audit.py` and focused unit controls for portable proxy-creation evidence, mapped provenance, handler requirement identity, rest topology, loader reconstruction, and rejection of process-local runtime identities.
- Added `typed-interception-subclaim-ledger.md` and parent-promotion rules for TI-P1, TI-P2, TI-P5C and TI-P8. Representative subset traces can no longer promote conjunctive parent claims.
- Corrected stale shared research documentation that still described P3 in terms of executable `Rekey` and a final-route mediation bypass.
- Added `test_interception_rest_cache_extensions.py`: one symbolic rest stub produces distinct exact selector/cache identities and preserves fixed `G`.
- Added `quick_typed_interception_checks.py`, a deliberately small Python authoring loop covering only the newly added focused model/oracle/audit controls. It does not run Cargo, the full model suite, Coq, benchmarks or CI.
- Added `report_typed_interception_readiness.py`, a static-source-only JSON readiness report over the ratified surface and artifact-portability audits.
- Extended the ratified mutation-control ledger through TI-M97.
- `PROOF-ARCHITECTURE.md` and `formal/README.md` now describe ExposedArm/Source provenance, checked-site boundaries, mediated final routes, and the authored-but-unchecked formal extensions accurately.

No broad suite, P3 Coq gate, Cargo command, benchmark, or GitHub Actions workflow was executed in this pass. The four newly added Coq libraries remain **AUTHORED_NOT_RUN / UNCHECKED** pending the pinned Coq environment.


## Paper-side schema-3 and generated-differential pass (2026-11-19)

A third non-Rust paper-side pass hardened the schema-3 evidence contract and future production expectations. It does **not** promote proof or production status.

- Migrated `typed-interception-manifest-template.json` and `typed-interception-trace-template.json` from schema 2 to schema 3; removed pre-ratification `arm`, `entry_target_arm`, `handler_mode`, `handler_result_bound`, `caller_result_type` and `rekey_arm` fields.
- Replaced the pre-ratification `trace-contract.md` with the current schema-3 Site/ExposedArm/SourceArm contract, checked/proven boundary rules, mediated final-route semantics, transformed provenance requirements and forbidden Rekey/source-preselection events.
- Added `validate_typed_interception_manifest.py` plus focused unit controls so independently authored manifests can be checked before any trace is acquired.
- Added six future production manifests: Site/Arm pack separation, nonidentity-FA transformation, mapped provenance collision, rest exact selectors, checked boundary, and more-specific Proceed reselection.
- Added deterministic transformed-route generators and seed-bounded differential controls covering declaration-order independence, exposed-first selection, retained provenance, fixed `G`, and source-arm Proceed reselection.
- Added canonical template regression guards and a normative paper consistency audit; both are wired into the fast paper-side check and the static readiness report.
- Fixed two escaped-newline authoring defects discovered during this pass in `quick_typed_interception_checks.py` / `report_typed_interception_readiness.py` / mutation-control markdown; the final files no longer contain those artifacts.
- Extended ratified mutation controls through TI-M100.

No Cargo command, full Python model suite, Coq gate, benchmark, or GitHub Actions workflow was run in this pass. The new Python controls are **AUTHORED_NOT_RUN** until the focused quick-check command is executed; the four new Coq extensions remain **AUTHORED_NOT_RUN / UNCHECKED**.


## Paper-side authority and multi-phase preregistration pass (2026-11-19)

A fourth non-Rust paper-side pass extended authority, live-world release semantics, and preregistered production correspondence. It does **not** promote proof or production status.

- Added explicit escaped-`Proceed` release semantics to `interception_live_proceed.py`: release removes exactly the retained synthetic dependency, preserves unrelated live dependencies, permits a previously blocked incompatible publication after release, and prevents the released capability from resuming.
- Added focused release controls to `test_interception_live_proceed.py`, covering Wbad rejection while live, release, post-release publication acceptance, and unrelated-dependency preservation.
- Added `interception_forward_authority.py` and focused controls. `Proceed` may use retained hidden-target authority; explicit `forward(to:)` requires a matching `ExplicitTargetGrant`. Hidden creator authority is never promoted into explicit-forward authority, even when the named target equals the hidden target.
- Strengthened the authored `TypedInterceptionForwardAuthority.v` development to the same origin-sensitive rule and added lemmas for target restriction, explicit origin, and explicit-grant sufficiency. This Coq extension remains **AUTHORED_NOT_RUN / UNCHECKED**.
- Added a deliberate target-only forwarding mutant; the Python control demonstrates the confused-deputy leak that the ratified rule forbids.
- Added schema-1 multi-phase experiment-plan tooling: template, validator, focused tests, and preregistered plans for live Proceed W0/W1/reject/release, live handler override, explicit-forward authority, proxy artifact roundtrip, and structural promised-surface selection.
- Added `typed_interception_future_evidence_audit.py`, which distinguishes missing preregistration from production implementation blockers and is included in the static readiness report.
- Extended the fast paper-only check to cover live Proceed, explicit-forward authority, future experiments, and future-evidence coverage.
- Updated TI-P8e in the conjunctive subclaim ledger to reference the explicit release model and preregistered W0/W1/W2/release experiment.
- Extended the ratified mutation controls through TI-M103.

No Cargo command, full Python model suite, Coq gate, benchmark, or GitHub Actions workflow was run in this pass. New Python controls remain **AUTHORED_NOT_RUN** until the focused quick-check command is actually executed.


## Paper-side mapped-admission and generic-family pass (2026-11-19)

A fifth non-Rust paper-side pass closed several transformed-surface formation and symbolic generic-family evidence gaps. It does **not** promote proof or production status.

- Added `test_interception_mapped_admission_negatives.py`, covering incomplete FA/FR maps, mapped types outside the declared universe, result transformations that break route monotonicity, and guarded routes under nonidentity argument mapping. These complement the existing domain-collapse admission control.
- Added `interception_generic_families.py` and focused controls. A symbolic arm family is grounded from one fixed binder environment `G`; uniform argument/result mapping commutes with grounding by construction. A deliberate mutant discards fixed `G` and re-infers a different environment after mapping.
- Added schema-3 future manifests `generic-transformed-family.json` and `transformed-stack.json`. The first preregisters a single fixed generic instantiation shared by source and exposed arms; the second preregisters the staged stack invariant that the child Site equals the parent SourceArm rather than the parent ExposedArm.
- Expanded the future-evidence coverage audit to require both new manifests.
- Added TI-P2h to the conjunctive subclaim ledger: symbolic generic route families must retain one fixed `G`, mapping/instantiation must commute, and mapped-side re-inference is forbidden.
- Updated `PROOF-ARCHITECTURE.md` to make generic-family coherence a formal transformation obligation rather than an incidental fixture.
- Extended the ratified mutation controls through TI-M109, adding incomplete-map, unknown-type, mapped-monotonicity, guard-transport, generic-reinference and transformed-stack/source-arm mutants.
- Updated the model README to document the post-ratification extension layer.

No Cargo command, full Python model suite, Coq gate, benchmark, or GitHub Actions workflow was run in this pass. New Python controls remain **AUTHORED_NOT_RUN**; `TypedInterceptionGenericFamilies.v` remains **AUTHORED_NOT_RUN / UNCHECKED** until the pinned Coq gate and assumption audit run.


## Executed standalone Python extension-model pass (2026-11-19)

The paper-side extension work now has an actually executed bounded Python model run, not merely authored controls.

- Added `interception_lower_arguments.py` plus focused tests for complete typed pack traversal. The model preserves slot order, labels, positional/labeled/complete rest lanes, the assigned setter-RHS lane, and source slot typing. It deliberately does **not** require user `lower<T>(FA<T>) -> T` to be a value-level inverse.
- Added `interception_evidence_roles.py` plus focused tests separating proven Site, checked Site, declared Arm, selected/intercepted Arm, mapped declared provenance and mapped selected provenance. A deliberate collapsed-evidence mutant is rejected by the role-coherence predicate.
- Added `interception_artifact_recipe.py` plus focused round-trip controls for portable proxy semantic recipes: promised surface, semantic target type, handler requirement identity, FA/FR maps, mapped provenance, symbolic-rest/exact-selector/fixed-G topology. Process-local overlay/object/world/frame/continuation identities are rejected.
- Updated the fast paper-only check to include LowerArguments, evidence-role and artifact-recipe suites.
- Extended ratified mutation controls through TI-M111 and linked the checked Python kills for TI-M93, TI-M95, TI-M108, TI-M102, TI-M110 and TI-M111.
- Recorded the run under `probes/evidence/runs/2026-11-19-p3-extension-model/`.

### Actual Python execution

The sandbox could not clone GitHub because direct DNS resolution of `github.com` was unavailable. To avoid pretending the tests ran, the ten standalone source/test files were reconstructed from the GitHub connector's exact `next` contents. For every file the local Git blob SHA-1 was recomputed and matched against the GitHub blob SHA before execution.

Authoritative combined run source revision:

```text
5a92a86a00a9b817183185adb49b934b604568df
```

Environment:

```text
Python 3.13.5
stdlib unittest
sequential
```

Observed result:

```text
.....................................
----------------------------------------------------------------------
Ran 37 tests in 0.053s

OK

failures=0
errors=0
skipped=0
```

This promotes only those five standalone Python model families to **CHECKED_MODEL**. It does not promote dispatch-dependent controls that were not executed in this sandbox, the authored Coq extension files, artifact portability in the production compiler/loader, or any production compiler/VM claim.

No Cargo command, full repository Python suite, Coq gate, benchmark, or GitHub Actions workflow was executed in this pass.


## Conjunctive production-promotion audit pass (2026-11-19)

A further paper-side evidence pass made parent-claim promotion machine-checkable and corrected one over-promoted ledger row.

- Added canonical `probes/evidence/typed-interception-subclaim-status.json` for conjunctive production parents TI-P1, TI-P2, TI-P5C and TI-P8.
- Added `validate_typed_interception_subclaims.py`; parent `CHECKED_IMPLEMENTATION` now requires every required child to be `CHECKED_IMPLEMENTATION` **and** to satisfy the full parent scope. FAILED parents must retain at least one FAILED child.
- Added cross-ledger validation against `claim-ledger.md`, preventing the public/index row from advertising a stronger production state than the canonical child ledger.
- Corrected the cross-paper TI-P1 row from `production CHECKED_IMPLEMENTATION` to **`production INCONCLUSIVE`**. The narrower checked subset remains documented, but TI-P1a, TI-P1c and structural TI-P1d still prevent parent promotion.
- Marked `typed-interception-subclaim-ledger.md` as the human-readable projection of the canonical JSON.
- Added the claim-promotion audit to `report_typed_interception_readiness.py` and the focused quick-check driver.
- Updated `EVIDENCE-CONTRACT.md` so TI-P2's conjunctive parent definition includes fixed-`G` symbolic generic-family coherence/no mapped-side reinference.
- Extended mutation controls through TI-M114 for representative-subset promotion, narrower-scope promotion and cross-ledger divergence.
- Recorded the run at `probes/evidence/runs/2026-11-19-p3-subclaim-promotion/`.

Actual isolated Python execution matched the exact GitHub blobs for the validator, canonical status JSON and audit wrapper. Results:

```text
TI-P1   INCONCLUSIVE   3/6 children promotable
TI-P2   BLOCKED        0/8 children promotable
TI-P5C  FAILED         1/5 children promotable
TI-P8   INCONCLUSIVE   2/5 children promotable

all 4 cross-ledger parent states aligned
4 deliberate promotion mutants rejected
PASS
```

This is evidence-bookkeeping validation only. It does not promote any compiler/runtime child, change the checked Coq status, or substitute for production correspondence.


## Live-handler, structural-surface, and experiment-result pass (2026-11-19)

This continuation added and executed two standalone semantic controls for production-facing gaps, then hardened how the corresponding future production experiments must be recorded.

### Checked standalone models

Added:

- `model/interception_live_handler.py` and `test_interception_live_handler.py`;
- `model/interception_structural_surface.py` and `test_interception_structural_surface.py`.

The live-handler model retains semantic handler requirement identity rather than a creation-time body. Each invocation resolves the requirement in the current handler world. Negative controls distinguish frozen-body retention and selector-text lookup.

The structural-surface model makes initial interception selection depend only on structural promised surface `S`. A hidden target may contain a more-specific extra arm, but that arm cannot become the initial intercepted Arm. A later `Proceed` is separate and may select the hidden specialization only when it refines the retained source Arm.

Exact GitHub blobs were reconstructed and Git-blob SHA verified before execution. The first execution harness attempt failed before test import and is not evidence. The clean rerun produced:

```text
Ran 12 tests in 0.010s

OK
```

Run record: `probes/evidence/runs/2026-11-19-p3-live-handler-structural-model/`.

Status effect:

- structural TI-P1d gains **CHECKED_MODEL** adversarial evidence, but production remains nominal-`S` only and therefore parent TI-P1 remains **INCONCLUSIVE**;
- TI-P4 gains **CHECKED_MODEL** live requirement-resolution evidence, but production remains **BLOCKED** because the subclass override is still not observed and the transforming path is not ratified.

### Multi-phase acquired-result contract

Added:

- `evidence/typed-interception-experiment-result-template.json`;
- `evidence/validate_typed_interception_experiment_result.py`;
- `evidence/test_validate_typed_interception_experiment_result.py`.

The result record is separate from both preregistration and the generic run record. It binds the exact plan and run record by SHA-256, requires exact step/observation coverage, and prevents a `PASS` when required observations are missing, forbidden observations occur, or evidence references are absent.

The exact validator/test/dependency blobs and the live-handler plan were verified before execution. A first reconstruction attempt stopped on a blob mismatch and is not evidence. The exact-source rerun produced:

```text
Ran 11 tests in 0.011s

OK
```

Run record: `probes/evidence/runs/2026-11-19-p3-experiment-result-validator/`.

Mutation controls now extend through TI-M123, covering frozen handler bodies, selector-text delivery authority, hidden-target initial selection, incomplete/forbidden experiment observations, plan/run-record drift, zero-test promotion and evidence-free `PASS` adjudication.

No Cargo, Coq gate, benchmark, full Python suite, or GitHub Actions workflow was run.


## Extension gate and TI-P5C reconciliation (2026-11-19)

- Ran `gate-p3.sh all` on the committed tree. It failed at `TypedInterceptionGenericFamilies.v:71`, and `TypedInterceptionForwardAuthority.v:130` also failed. Both were tactic-script defects (`simpl` not unfolding the arm definitions; `simpl` reducing `Nat.eqb` before the rewrite). The statements are unchanged.
- After the two fixes and the `map_length` to `length_map` rename: core 14/14 and 192/192, ext 22/22 and 44/44, all 22/22 and 236/236, base 8/8 and 217/217. Mutation controls M-FA1 (target-only forward), M-GF1 (dropped FR commutation), M-LA1 (label erasure) and M-AX (injected axiom) are all rejected. Run: `../probes/evidence/runs/2026-11-19-p3-extension-formal/`. The four extension libraries are **CHECKED_PROOF** (scoped; see the run README).
- TI-P5C was reconciled with the C10 trace re-acquisition (`../probes/evidence/runs/2026-11-19-p3-production-trace/`, commit `2a9bf91ea`). TI-P5C-a, -b and -d are CHECKED_IMPLEMENTATION for the Dynamic-receiver `checked-reject` fixture; -c is INCONCLUSIVE (no checked-accept trace). Parent TI-P5C moves from FAILED to **INCONCLUSIVE** in the canonical JSON, the subclaim ledger and the claim ledger. `validate_typed_interception_subclaims.py` passes with every parent aligned.
- A full status report is in [status-report-2026-11-19.md](status-report-2026-11-19.md).
