# Telos — serial implementation ledger

**Last updated:** 2026-12-20 (Milestone 1 stabilization complete on `candidate/foundational-consolidation-20261216`; Milestone 2 active)

**Recorded canonical Universe:** `artifacts/universe.telosc` (SHA-256 `6acd18633bd5cb05ecb3d61b8d4590836df02d7797024d9784f6c01f5ffcb696`)

**Active owner:** Branch stabilization & completion (`candidate/foundational-consolidation-20261216`). Milestone 1 gates closed: `packages/telos-semantic` Gate G0 (110/110 single-run pass) + `compiler.missing_sequence_literal_lowering` fix (`4ff360477`, `269fe7cc1`), Stable Tuples G8 closure (`573df4a86`–`e66e8c09f`) + `qualify-source-denied.sh` 11/11 PASS, TelosDoc A1–B2 vertical slice (`99051514a`, `archon --test source_tests` 6/6), V76 observer-off release `archon check` baseline (`17f4b2778`), `telos-modules --test workspace_session` (32/32), `telos-lsp --lib` (82/82), `telos-vscode` E2E (14/14), and `miri test -p telos-ast --lib` (77/77). Note: `cargo clippy --workspace --all-targets -- -D warnings` currently stops on pre-existing `telos-ast/src/ast.rs:28` `large_enum_variant`, and `cargo test --workspace --all-targets` has pre-existing baseline failures in `archon --test vertical` (missing `apps/telos-docs` `node_modules`, `packages/hypothesis` `const data` drift, `MethodDescriptor` vs `DynamicMethod`), `telos-cli --test dev`, and `telos-ast --test integration`. See [promotion-readiness checkpoint](docs/workflow/integration/checkpoints/2026-12-20-promotion-readiness.md) for recorded passing gates and waivers.

This is the root-level entry point for every subsequent implementer. It records
ownership, order, recovery pointers and exit gates, not a replacement for the
normative specifications or detailed qualification records. Update this file at
each coherent stopping boundary and ownership transfer. Historical branch names
inside older plans are not instructions to recreate those branches.

## 1. Repository and ownership contract

| Item | Current disposition |
| --- | --- |
| Active implementation branch | `candidate/foundational-consolidation-20261216` |
| Active worktree | `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate` |
| Main | `main` at `0caa5bfd1`, worktree `/Users/altunhasanli/telos-lang/telos`; do not promote yet |
| Retained reference branch | `feat/const-data` at `d839d843e`, local and remote; no registered worktree |
| Retained local-only reference | `subagent-Incremental---Spec-41-Hostile-Matrix-Implementer-implementer-f7c24dae` at `50f88bba8`; no registered worktree |
| Removed worktrees | Stable Tuples/const-data, pack-authority candidate, interception-isolated, compiler-optimization, detached Kilo clumsy-rice |
| Shared build target | `/Users/altunhasanli/telos-lang/.build/target`; preserve |
| Available disk at checkpoint | ~38 GiB (rounded APFS measurement) |

Only one implementation owner writes production code at a time, in the active
worktree. Subsequent owners inherit the same branch and advance it; do not
recreate retired feature branches or worktrees. Read-only investigation is not
permission for parallel implementation. Check live Git status, current HEAD and
this ledger before starting. Commit and push coherent tranches, including
qualification receipts; never silently overwrite another stream's changes.
Coordinate shared semantic, artifact/schema, native catalog and Universe
authority with the consolidation owner. Do not promote to main or substitute a
stale/pinned artifact to bypass the acceptance gates.

Build with debug profiles, configured Rust flags and sccache. Reuse the shared
target; do not clear Rust flags or make duplicate target trees. The latest
qualification invocations used per-command `CARGO_INCREMENTAL=0` for sccache
compatibility (not a permanent project setting) and strict Universe artifact
selection:

```sh
export CARGO_TARGET_DIR=/Users/altunhasanli/telos-lang/.build/target
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
# Match recorded debug qualification when needed:
CARGO_INCREMENTAL=0 cargo test -p telos-semantic --lib lexical_ -- --test-threads=1
```

## 2. Serial execution order

| Order | Owner / workstream | Status | Transfer gate |
| --- | --- | --- | --- |
| A | Foundational consolidation and static proof authority | **COMPLETE** (A-core + A2-08 residual closed) | Fresh canonical Universe, authenticated header transport, recursive antecedent projection, foundational regression and source-denied gates |
| B | Stable Tuples, Pack/Range authority, TelosDoc expectations and G8 | **COMPLETE** | Complete checked semantic/runtime/portable authority, strict corpus, `packages/telos-semantic` compilation, and G8 qualification |
| C | Typed interception and native Aegis | **COMPLETE** | Typed transformation, invocation and continuation authority, native and source-denied parity |
| D | Compiler/runtime optimization and IDE | **COMPLETE** | Current-baseline correctness parity, measured optimization and IDE qualification |
| A-final | Consolidated integrated acceptance | **ACTIVE** | Combined canonical, semantic, runtime, artifact, IDE and performance acceptance; explicit promotion decision |

P1-P3 interception runtime relation optimizations already admitted into the
foundation are not new feature work. P4 belongs to D, after C; do not activate
it while foundational or interception semantics are unsettled.

## 3. A — foundational consolidation (A-core transferred)

### Current boundary

The combined foundation contains the qualified restricted Stable Tuples/Range
and pack authority slices (SV6/TM29/V71/V72, reserved V74 producer profile,
V48 foreign-provider admission), P1-P3 runtime relation optimizations, and
selected static-proof/definitive-negative authority repairs. These are focused
qualifications, not a fresh canonical or complete release qualification.

Recent source commits:

| Commit | Disposition |
| --- | --- |
| `6640e34ca` | Deterministic one-hop header coordinate and proposed witness suffix; direct slots preserved |
| `2262b7317` | Exact header prerequisite proof census and payload authentication |
| `b22089c22` | Source-backed layout qualification |
| `53b3968aa` | Persistent source semantic header proof identity; non-direct consumers fail closed |
| `97d749ed9` | Matched generic-conformance baseline comparison |
| `0aedc0fdc` | Exact header witness materialization; retains concrete source and prerequisite proof |
| `3e117842b` | Reject aggregate union-valued implicit class-side algebraic realization |
| `eaa7b609c` | Latest qualification and integration checkpoint |
| `fe753e858` | Lexical equality before scalar realization; focused 5/5 |
| `0fe9d197f` | Certified leaf exclusion in inherited discovery; focused 14/14 + incremental 3/3 |
| `91a5e8fc1` | Restricted blocked projection fallback replay; unit 2/2, incremental 3/3, strict source-built canonical singleton 1/1 |
| `99618683d` | Structural Tuple Self and owner-gated exact lookup publication; canonical diagnostics clean, focused 31/31, fresh artifact and source-denied SlotMap pass |
| `6e64cbd8b` | Lane-aware static graph traversal, identity and materialization; source-denied matrix 9/11 |
| `a8c25e080` | Hidden module receiver proof and checked Pack installation authority; strict source-denied matrix 10/11 |
| `0fb9bd746` | Atomic semantic header entry suffix plan: exact and coordinate-forwarded witnesses; derived/incremental 64/64, generic evidence unit 30/30 |
| `ba31b11a9` | Shared owner/receiver/domain/method composition; exact conditional callable lookup; generic evidence 31/31, fresh Universe and strict matrix 10/11 |

| `5c3faefd4` | Complete header coordinate census including marker obligations; dispatch activation experiment preserved but withdrawn; fresh canonical production passes |

| `b9d71abce` | Restricted nested header-associated equality refinement; exact authority, explicit-witness source and incremental tests pass; canonical safe candidate rebuilds |

| `7b8b750c1` | Source conformance method constraints normalized through staged associated bindings; canonical safe artifact and strict matrix 10/11 |
| `2efb1b3a5` | Authenticated symbolic header equality, recovered `HeaderAssumed` semantic dispatch, rigid direct-lexical projection fast path; canonical source semantics complete and stop fail-closed at A2 executable entry transport |

**Current A boundary (2026-12-18):** A1 is complete. `Folds.foldMap` now consumes the exact declaration-owned equality between two symbolic associated projections without rewriting either projection or publishing `EmbedReal`. Operational proof states remain explicit; conflicting header endpoints are ambiguous. The recovered `HeaderAssumed` semantic path is active. A fresh canonical Universe run completes source semantic analysis and then fails only in lowering at `universe:collection.bag` with `header witness dispatch requires executable entry transport`. `IterSupport.group` also no longer exhausts the 10,000-step query budget: direct rigid lexical associated projections stop before global candidate discovery and the group body was observed around 5.1k steps versus the recovered >10k failure. Focused A1 tests pass; generic associated constraints are 24/25 with the inherited equality-orientation assertion only. Algebraic realization is 11/14, and a pristine HEAD archive reproduces the same three unrelated `cos`/`sin` import diagnostics. Receipt: `qualification/foundational-20261216/symbolic-header-equality-20261218/`.

**Next implementation is A2 executable header witness transport.** Connect `plan_header_witness_entry` to actual call environments; preserve the direct evidence prefix, append authenticated header coordinates as a suffix, materialize exact entries from completed proof authority, forward only the exact caller coordinate/slot, and lower `HeaderAssumed` against that authenticated suffix. Do not reinterpret a header coordinate as an ordinary direct slot and do not weaken the current fail-closed artifact/runtime consumers.

Historical source constraint correction: MutSet.collect's item constraint is now
normalized from I::Item == <MutSet<T> as Collect>::Item to I::Item == T.
Experimental activation advances past that body; next observed blocker is
Folds.foldMap (functional.folds), global EmbedReal demand on <I as Iterate>::Item
when passing the nested cursor item to the callback. Generalize exact header
equality authority for two symbolic associated projections without bypassing
guarded candidate discovery, forging witnesses, or suppressing global roots
indiscriminately. Recovery-v2 patch remains applicable, activation withdrawn.
Safe source regression 1/1; derived/incremental 65/65; associated suite 23/24
(same orientation assertion); new fresh canonical 210-module artifact,
strict matrix 10/11 at 7b8b750c1. Receipts foundation-source-constraint-* and
source-denied-7b8b750c1/.

Latest header-associated result correction: restricted checker refinement
reduces nested Iter item through the declared Iterate item equality to a
rigid caller parameter. No witness authority created. Experimental activation
now proves Option<T> in Bag.from, but the next canonical blocker is the
MutSet<T> Collect conformance body (collection.mutable_set, ImplLocalId(5),
collect(_), class side): global T |= EmbedReal query blocked. Investigate
contextual realization demand and proof-root publication before activation.
Recovery v2 patch supersedes the earlier activation patch; both remain
retained, neither applied. Safe candidate canonical CLI artifact passes
210/210, exact units 3/3, direct witness 1/1, cross-module edit 1/1.
Associated constraints filter 22/23; orientation assertion unmatched,
not changed. Strict matrix at that tranche was last measured at ba31b11a9 (10/11).

Latest header coordinate census: 31/31 evidence units, source-backed exact
materialization/entry 1/1, fresh 210-module CLI Universe passes, same artifact
SHA-256 as ba31b11a9. Experimental HeaderAssumed dispatch passed focused
controls but blocked canonical semantic analysis. Trace selects Iter.next in
Bag.from; precise downstream blockage not yet established. Activation reverted
from production; recovery patch and receipts foundation-header-dispatch-* and
foundation-header-coordinate-census-*. Resume with nested associated-result
specialization and matched source/portable/executable qualification. Do not
apply patch wholesale or activate header suffix without authenticated entry.
Last strict matrix is 10/11 at ba31b11a9, not rerun on 5c3faefd4.

Latest callable composition qualification: 31/31 generic evidence unit;
fresh capture/validation/source-denied SlotMap 1/1 (62.41s); CLI cold external
Universe state and artifact produced successfully (210 modules). Strict matrix
10/11 on ba31b11a9, 48.93s; Invocation retains prior arity errors. The
source-backed inherent-impl suite is 19/23 including mixed owner/method witness.
Four failures (two parser, one fail-closed assertion, one constructor subtype
activation) are not matched-baseline classified; do not assume inherited.
Initial strict core attempts were blocked by stale default state generation
or an inapplicable source-denial flag; final run uses the matching CLI state.
See foundation-callable-layout-* and source-denied-ba31b11a9/. No schema or
header executable activation.

Previous header entry qualification: final derived/incremental 64/64 (102.90s),
generic evidence unit 30/30, corrected focused 1/1. The initial mixed fixture
assumed textual constraint order; corrected test compares canonical coordinates
without production change. Receipts foundation-header-entry-*. No executable
consumer or wire version added in that tranche; its strict source-denied matrix
was not rerun (subsequently qualified at ba31b11a9).

Historical materializer evidence: materializer check passed, focused witness 1/1, derived
conformance 47/47, algebraic candidate 1/1 and incremental algebraic 4/4 (53
test executions including one repeated test). Previous publication tranche:
lexical 7/7, derived 46/46, lowering 1/1, generic conformance 22/25. The latter
three failures reproduce on the preceding matched semantic baseline:
`callable_pack_value_classifier_retains_lane_domains`,
`trait_pack_value_classifier_headers_and_symbolic_bounds` (unresolved
annotations), and `conditional_selected_call_capability_publishes_impl_binding_and_proof`
(missing receiver-owner binding in callable capture).

**Canonical compiler program:** restored. fe753e858 resolved the unnecessary
EmbedReal demand in Either.merge. 0fe9d197f moved the previous step cap from
IterSupport.collect to IterSupport.group; metering attributed the latter to
fourteen completed repetitions of the same blocked projection proof (9391
steps total). 91a5e8fc1 admits restricted checker-local replay of completed
context-independent blocked parameter goals, preserving cancellation, depth,
step charges and consulted discovery/surface/plan reads. Final qualification
2/2 unit, 3/3 incremental, canonical singleton 1/1 (23.05s), default budget.
See foundation-group-cost.* and foundation-projection-memo-* receipts.

**Fresh full artifact production/admission:** passed at 20a1aeb93. Forced
cold 210-module build and independent source-denied SlotMap VM execution
passed using explicit external artifact f08ab342d210dc968fc4a2053477c9de4af2f7cec4fb8785d8e46949ba637079.
Source-denied matrix 7/11, unchanged artifact hash. Two shared labeled static
Tuple census failures, V47 checked Pack receiver/provider mismatch, Invocation
generic application arity mismatch. Independent canonical source diagnostic
gate failed at that baseline: RangeMap underconstrained (1), Complex inference conflict (3).
On 99618683d the canonical source diagnostic gate is clean (1/1, 19.68s);
Tuple projection 9/9, G4 17/17, publication 5/5. Fresh full capture/validation/load
and independent source-denied SlotMap passed (1/1, 68.39s). External artifact:
`.build/qualification/foundation-tuple-owner/universe.telosc`, SHA-256
`40403cf8ac61678842128de5fbeb61f2ce5e27ca4946071b6118bc197e75f4cc`.
The historical eleven-witness matrix was not rerun at that intermediate revision.
At 6e64cbd8b, fresh artifact production/admission/SlotMap again passes (70.11s),
canonical diagnostics 1/1 (20.46s), semantic structural tests 5/5 and two new
core tests pass strictly with the explicit artifact. Full strict matrix 9/11,
unchanged before/after digest; both labeled static failures resolved.
Current artifact: `.build/qualification/foundation-labeled-static/universe.telosc`
(same SHA-256 as above). Receipts: `source-denied-6e64cbd8b/` and
`foundation-labeled-*`. V47 and Invocation remained at the same failure signatures at that revision.
At a8c25e080, the direct hidden module receiver read is authenticated by
frame dataflow and independent callable installation. Final checked Pack
unit suite 7/7; V47 and V48 source-free controls pass; full strict matrix
10/11 (51.59s), all ten Stable Tuple/Range witnesses passing. Invocation
retains the generic application error. Receipts: source-denied-a8c25e080/
and foundation-v47-flow-*. Fresh artifact produced on the initial correction
(same digest), final matrix uses the tightened validator and explicit artifact.
Independent legacy Pack/Tuple membership test fails (5/6 broader core filter);
its premise conflicts with V69 finish_pack -> finish_tuple, not repaired here.
Active attribute descriptor and surface-value labeled Tuple wire profiles remain
unadmitted; passive composite fixture passes via existing semantic graph. No new schema.
See qualification/foundational-20261216/fresh-artifact-20a1aeb93/.
Header-implied executable transport, inherited semantic regressions and full
acceptance remain outstanding. The nested untracked spec target was moved
without deletion to the external qualification directory; checkout clean.

### Next actions, in dependency order

1. Labeled static-value witnesses and V47 local receiver identity are now
   qualified; V48 preserved. The strict matrix is 10/11. Track Invocation
   arity for the appropriate serial owner. Do not add an attribute wire schema
   merely to qualify the passive fixture. Never use pinned fallback.
2. Semantic suffix planning now available via `plan_header_witness_entry`.
   Shared `try_for_callable_parts` now preserves compiler owner/receiver/
   impl-domain/method order. Complete signature-discovery and binder-level
   parity (covering impls, constructor factory/variant recovery; no name-only
   authority), and compare the four inherent-impl failures against the prior
   source baseline. Connect the plan to actual checked dispatch and generic
   call products, lowering, compiler, runtime and independent portable
   admission. Preserve the direct prefix and marker sources with zero direct
   slots. Never borrow an arbitrary parent requirement or erase the ordinal
   into ordinary Forwarded.
3. Complete derived/forwarded/default and recursion/ambiguity handling as
   required by canonical callers. Independently validate proof identity,
   relocated coordinates, selected requirement and call-frame census before
   activating the suffix. Add positive and negative executable controls.
4. Resolve the inherited Pack classifier and callable capture regressions;
   continue exact-only projection, definitive-negative discovery, proof memo,
   attribute import coverage and stable fingerprint issues where still open.
   Reconcile qualified archived foundational hunks selectively.
5. Rebuild and validate a fresh canonical Universe; qualify source-denied
   packages and integrated regression gates before transferring to B. The
   current strict script enumerates eleven witnesses; they have not passed
   on this candidate. Do not allocate conflicting schema versions or replace
   the canonical artifact until its producer and admission are qualified.

**Read first:** [latest full consolidation checkpoint](docs/workflow/integration/checkpoints/2026-12-17-full-consolidation.md),
[foundational technical checkpoint](docs/workflow/integration/checkpoints/2026-12-16-foundational-consolidation.md),
[integration index](docs/workflow/integration/README.md),
[qualification directory](docs/workflow/integration/qualification/foundational-20261216/),
[latest canonical failure](docs/workflow/integration/qualification/foundational-20261216/foundation-union-embedding-canonical.log),
[localization probe](docs/workflow/integration/qualification/foundational-20261216/header-materialization-canonical-localization.patch),
[EmbedReal probe](docs/workflow/integration/qualification/foundational-20261216/header-materialization-embed-localization.patch),
[strict source-denied runner](docs/workflow/integration/qualification/foundational-20261216/qualify-source-denied.sh).

**Code entry points:** [generic evidence](telos-semantic/src/generic_evidence.rs),
[checker context](telos-semantic/src/checker/context.rs),
[generic calls](telos-semantic/src/checker/call.rs),
[trait dispatch](telos-semantic/src/trait_dispatch.rs),
[semantic lowering](telos-core/src/modules/semantic_lowering.rs),
[call-entry compiler](telos-core/src/modules/compile.rs),
[runtime conformance](telos-core/src/typing/runtime_conformance.rs),
[algebraic realization](telos-semantic/src/checker/algebraic_realization.rs),
[canonical Universe](telos-core/src/modules/canonical_universe.rs).

## 4. B — Stable Tuples, Range, Pack and G8 (active)

At `368d0875d` the strict source-denied runner passed all ten Tuple and
Range witnesses using the A4 Universe. Invocation failed on two explicit
generic argument counts before execution. The [A6 incident](docs/workflow/plans/language/tuples/qualification/2026-12-19-b-entry/incident.md)
records the original conflict. The user authorized the Stable Tuples
cutover on this candidate on 2026-12-19, including migration of Pack tests
to Tuple while preserving lane and proof assertions. This decision leaves
language-wide ratification to spec 43. At `1925c2e7a` the corrected Family activation and Tuple classifiers
passed focused tests. The fresh matrix repeated 10/11. The same four
inherent impl failures appeared before and after the changes (21/25).
The [branch decisions](STABLE_TUPLES_DECISIONS.md) authorize B entry,
assign recursive A2-08 to A-residual before C and retain its fail-closed
guard. Reopen the dependency if a B witness requires it.

Former branches: `feat/stable-tuples-closure`,
`feat/stable-tuples-pack-authority-candidate`. Former `const-data` and
`pack-authority-candidate` worktrees removed. The older `feat/const-data`
branch is retained by request but is not the latest recovery snapshot or the
next implementation checkout.

G1-G7 historical milestones exist; full current G1-G7 and G8 acceptance is
open. Integrated restricted V74/V48 producer/provider authority, Range
kernel/static values and metered lane projections have focused passes. The A6 source-denied run passed all ten Tuple and Range witnesses. Historical archived corpus reached
58/62 in one continuation; that is NOT current consolidated qualification.

Resume by reviewing the archived delta inventory and latest qualification
receipts, then integrate still-missing coherent slices: explicit static generic
calls; static Option reduction and aggregate union lookup with complete native
result admission; dependent runtime keys and Element normalization; associated
domains and erased readers; variadic/rest inference and mixed lanes; exact
producer/local-binding/caller-frame/provider provenance; TelosDoc structural
expectations and corpus runner; representation, fusion and GC safety. Requalify
source-denied execution, hostile admission and the entire corpus in both
optimization modes. Complete G8 (schema/release/CI/performance gates) under the
master plan, not just the remaining example fixtures.

**Current plans and status:**
[Stable Tuples index](docs/workflow/plans/language/tuples/README.md),
[implementation status](docs/workflow/plans/language/tuples/implementation/README.md),
[implementation logs](docs/workflow/logs/planning/language/tuples/logs/README.md),
[G6/G7 record](docs/workflow/logs/planning/language/tuples/logs/2026-12-14-g6-g7-completion.md),
[master plan](docs/workflow/plans/language/tuples/impl-plan/stable_tuples_master_implementation_plan.md),
[semantic/API/Pack qualification](docs/workflow/plans/language/tuples/impl-plan/stable_tuples_semantic_api_pack_qualification_plan.md),
[runtime and fusion plan](docs/workflow/plans/language/tuples/impl-plan/stable_tuples_physical_runtime_fusion_optimizer_plan.md),
[soundness and memory retirement](docs/workflow/plans/language/tuples/impl-plan/stable_tuples_codebase_soundness_memory_retirement_plan.md),
[integration/performance/schema/release plan](docs/workflow/plans/language/tuples/impl-plan/stable_tuples_integration_perf_schema_release_plan.md),
[expectations/G8 spec](docs/workflow/plans/language/tuples/impl-spec/08-expectations-migration-and-qualification.md),
[TelosDoc expectations](docs/workflow/plans/tooling/expectations/README.md).

**Archived continuation receipts** (read by ref; not all exist in the current
tree): use `archive/consolidation-20261217-const-data` and paths below
`docs/workflow/plans/language/tuples/qualification/`:

- [caller-frame/provider](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-const-data/docs/workflow/plans/stable-tuples/qualification/continuation-2026-12-15-caller-frame-provider/README.md)
- [explicit static generic calls](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-const-data/docs/workflow/plans/stable-tuples/qualification/continuation-2026-12-15-explicit-static-generic-calls/README.md)
- [static Option and union lookups](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-const-data/docs/workflow/plans/stable-tuples/qualification/continuation-2026-12-15-static-option-unions/README.md)
- [static lanes and binding ownership](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-const-data/docs/workflow/plans/stable-tuples/qualification/continuation-2026-12-15-static-lanes/README.md)
- [associated domains/rest](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-const-data/docs/workflow/plans/stable-tuples/qualification/continuation-2026-12-15-associated-domains-rest/README.md)
- [rest expansion/runtime keys](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-const-data/docs/workflow/plans/stable-tuples/qualification/continuation-2026-12-15-rest-expansion-runtime-key/README.md)

## 5. C — typed interception and native Aegis (queued)

Former branch/worktree: `feat/interception-isolated` / `interception-isolated`.
P1-P3 runtime relation optimizations are reconciled; comparative Telos,
Java and Python applications, formal source and historical evidence are
preserved (research recovery commit `612319071`). Historical native dispatch,
continuation and fixed mapping witnesses are not qualification of the
consolidation driver/artifact pair. General native typed argument lowering,
nominal/generic surface transformations and nested mediation remain open.

Resume the full-closure plan with a fresh canonical baseline. Recover and
review the archived typed LowerArguments/Transformation native changes,
including generated catalog and anchor ownership. Preserve exact caller Site,
selected Arm, ExposedArm/Source correlation and Proceed boundary. Complete
nonidentity argument and result transformation, generic/structural/nominal
mapping, nested mediation, continuation and GC/rooting, and portable package
admission. Re-run native Aegis against the comparative workloads and execute
source-denied cases with current driver/artifact identities. Do not count
research-only historical PASS markers as current production qualification.

**Plans/status:** [research index](research/paper/typed-interception/README.md),
[full closure plan](research/paper/typed-interception/work/typed-interception-full-closure-implementation-plan.md),
[consolidated research boundary](research/paper/typed-interception/resources/CONSOLIDATION.md),
[native Aegis](research/paper/typed-interception/resources/telos/aegis/README.md),
[typed lowering status](research/paper/typed-interception/resources/telos/aegis/evidence/typed-lowering/README.md),
[argument mapping](research/paper/typed-interception/resources/telos/aegis/evidence/argument-map/README.md),
[native reconciled receipts](research/paper/typed-interception/resources/evaluation/evidence/native-reconciled/README.md),
[Java Aegis](research/paper/typed-interception/resources/java/aegis/README.md),
[Python Aegis](research/paper/typed-interception/resources/python/aegis/README.md).

Archived production delta: `archive/consolidation-20261217-interception-isolated`;
inspect the source changes in `packages/universe/src/callable/dispatch.telos`,
`telos-core/src/vm/argument_lowering.rs` (archive path), native metadata and
compiler/runtime consumers. Reconcile, never blindly restore the old tree.

## 6. D — compiler/runtime optimization and IDE (queued)

Former branch/worktree: `perf/compiler-optimization` /
`compiler-optimization`. Original commits `db20a0a21` and `074db0100`
already have reconciled counterparts `d24ef887b` and `76e213ba3` on the
candidate ancestry; do not reapply them wholesale. IDE plan recovery
`f30c94a90`; fresh import-resolution reuse 5/5, workspace session 32/32,
core test-target/Archon/LSP debug check passed. No fresh consolidated
benchmark-win or full IDE runtime claim. P1-P3 are present; P4 generic
conformance environment materialization is deferred to this stream.

Establish a fresh matched baseline after B and C. Audit optimization tickets
01-28 and IDE receipts for already integrated, partially integrated and
remaining work. Prioritize measured hotspots, including P4, incremental
semantic reuse, dependency/package checking, allocation/dispatch overhead and
IDE hint publication. Preserve diagnostics, observable semantic identities,
artifact parity and dependency invalidation. Qualify debug pilots with
configured flags and shared cache; do not infer release wins from debug
measurements. Run full IDE/LSP/VS Code verification and performance acceptance
according to the plans and user-authorized build profiles.

**Plans/status:** [compiler optimization tickets](docs/workflow/plans/optimization/compiler/incremental/),
[evidence and latency budgets](docs/workflow/plans/optimization/compiler/incremental/evidence-and-latency-budgets.md),
[IDE next plan](docs/workflow/plans/optimization/ide/inference/README.md),
[IDE verification](docs/workflow/plans/optimization/ide/inference/verification.md),
[VS Code latency](docs/workflow/plans/optimization/ide/inference/vscode-latency.md).

**Historical evidence (archive refs):**
[optimization receipt index](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-compiler-receipts/docs/workflow/logs/opt/README.md),
[debug qualification](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-compiler-receipts/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/qualification/README.md),
[IDE continuation](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-compiler-receipts/docs/workflow/logs/opt/results/ide-inference-next-release-2026-12-14/README.md),
[IDE continuation audit](https://github.com/telos-lang/telos/blob/archive/consolidation-20261217-compiler-receipts/docs/workflow/logs/opt/results/ide-inference-next-release-2026-12-14/continuation-audit.md).
The original optimization source archive is
`archive/consolidation-20261217-compiler-optimization`.

## 7. Recovery references and how to inspect them

All six primary archive tags below were published to origin. They are
immutable recovery inputs, NOT implementation branches or merge targets.

| Recovery tag | Commit | Purpose |
| --- | --- | --- |
| `archive/consolidation-20261217-const-data` | `9b1d1851f` | Full observed Stable Tuples source snapshot |
| `archive/consolidation-20261217-const-data-index` | `4c3f9928f` | Original staged state |
| `archive/consolidation-20261217-pack-authority` | `4e3318fca` | Pack authority candidate |
| `archive/consolidation-20261217-interception-isolated` | `0a75a182d` | Interception source and research snapshot |
| `archive/consolidation-20261217-compiler-optimization` | `9cb540c9c` | Compiler optimization source/history |
| `archive/consolidation-20261217-compiler-receipts` | `fa1fb6982` | Additional historical evidence |

Six `archive/retired/*` Boundary A tags are also retained. See the
[retirement inventory](docs/workflow/integration/qualification/foundational-20261216/retired-worktree-inventory.json)
for path-level parent/archive/candidate blob identities. A differing blob
does not establish that behavior is missing. Compare relevant hunks and
dependencies, preserving current proof and schema authority.

```sh
git tag -l 'archive/consolidation-20261217*' 'archive/retired/*'
git show archive/consolidation-20261217-const-data:docs/workflow/plans/language/tuples/qualification/continuation-2026-12-15-caller-frame-provider/README.md
git diff HEAD archive/consolidation-20261217-interception-isolated -- packages/universe/src/callable/dispatch.telos
```

Supplemental ignored evidence is stored locally under
`/Users/altunhasanli/telos-lang/.archives/consolidation-20261217/`
(`const-data-ignored-evidence.tar.gz`,
`interception-isolated-ignored-evidence.tar.gz` and companion manifests).
These supplements are not remote-backed. Generated caches were intentionally
not preserved in full. The retired const-data directory may contain residual
IDE settings; it is not a worktree and its target directory is absent.

## 8. Handoff protocol and final integration

At each transfer, the outgoing owner updates this root file (active owner,
checkpoint SHA, status and next actions), writes a detailed checkpoint under
[docs/workflow/integration/checkpoints/](docs/workflow/integration/checkpoints/),
adds reproducible receipts under
[docs/workflow/integration/qualification/](docs/workflow/integration/qualification/),
and commits/pushes. Record passing, failing, blocked and unexecuted gates
separately, exact producer/artifact identity where relevant, and archive hunks
still unadmitted. Verify clean worktree and matching remote HEAD. The incoming
owner must read these records and the applicable plan before changing code.

A-final requalifies all streams together on the current source and freshly
built Universe, checks artifact compatibility, source-denied execution,
semantic/core/IDE regressions and measured performance. Main promotion is a
separate explicit decision, never an automatic consequence of a focused pass.

**Current stopping boundary: Milestone 1 stabilization in progress at `23c48eff8` (`IMPLEMENTED` + `FOCUSED_TESTED`, not yet `RELEASE_COMPLETE`). V76 `artifacts/universe.telosc` (`7aa447a7...`) is committed; next gates are CI verification, Stable Tuples G8/Spec 43/P01–P13, `packages/telos-semantic` G0, TelosDoc A1–B2, V76 perf baseline, and IDE publication.**
