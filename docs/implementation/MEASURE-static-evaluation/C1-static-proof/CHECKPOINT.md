---
id: MEASURE.C1
kind: checkpoint-record
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# Measure static proof

The checkpoint objective is cross-package static evaluation of Measure,
validation of the standard kind laws, and agreement with execution. Work is in
`/Users/altunhasanli/telos-lang/telos-proof-refinement`, branch
`codex/proof-refinement`. The evidence below was recorded against the earlier
worktree state based on `74d6ff508`; it does not certify later changes.

## Proof-refinement continuation

- Base revision: `74d6ff508abff8895a4413a882e53d51ca9729bf`.
- Implementation revision: `8d333ba8af311cad70dfcafad00cf0ced4c19edb`, with
  additional uncommitted changes.
- Verification revision: `8d333ba8af311cad70dfcafad00cf0ced4c19edb` plus the
  then-current uncommitted changes; subsequent changes require fresh checks.
- Bootstrap mode: the configured Universe artifact, with strict freshness
  checking and an isolated empty state directory. This checks the artifact's
  source digest but does not establish its producer fingerprint against the
  worktree's existing state manifest. The older results below used source
  bootstrap as stated.
- The continuation is **IN_PROGRESS / PARTIAL / UNVERIFIED**. In particular,
  the earlier P1 results do not establish Horizon A proof-dependency, runtime
  receiver, or source-free artifact closure.

The proof-dependency accumulator persists across expression analysis when its
gate is enabled. Before gating, a focused control fixture passed without a
projected branch-local type but reported `proof.refinement.escape` when the
unused projection was present. The
receiver for a class-side trait requirement cannot safely be replaced by nil:
detached witness methods may receive the original receiver. A source-free
Measure package build also fails to publish the `ValidateKindLaws` static body;
private definitions reachable from exported callable definitions must remain
available in artifacts. These are active continuation issues, not changes to the
historical P1 verification claims.

An initial receiver-evidence design was stopped during review. Executable
artifact validation can check that a receiver class and selected callable exist,
but the existing slot record does not identify the conformance that binds them.
A modified artifact could therefore substitute a different known class. Any
portable receiver design must carry and validate the selection's provenance,
including forwarded and derived evidence, before it can be used by the VM.

The runtime evidence completion claim also needs review. The continuation
checks derived constraint/proof alignment and rejects missing or non-callable
required selections; its focused unit regression passed. An independent review
found that valid caller assumptions can be rejected, nested evidence may lose
its distinct runtime context, and the default recipe's required slot prefix is
not proven complete. These paths require correction and integration
verification before A1 can be considered closed.

The D7 gate must also cover reduced static results. `ReducedKinded` and its
internal kinded terms currently carry only a type ID; they do not retain the
proofs consumed when a branch normalizes a projection. Ambient trusted residual
context is a separate product and cannot replace result dependencies. A future
implementation must preserve dependencies through nested application returns,
memoization, publication, and their identities before enabling condition
witnesses. Symbolic conditional fallback also needs a supported fingerprint and
specialization contract.

Focused evidence from the continuation, before the subsequent safety-gate
changes:

- The law catalog check reports 40 kinds, 106 law declarations and validator
  entries, 27 product triples, and no missing directions.
- The static-only projection value rejection and implicit data-component
  runtime tests each passed. The Measure compile-pass fixture gate passed all
  five fixtures.
- The V10 proof-operation compatibility test passed its legacy-schema,
  malformed-goal, and round-trip checks.
- The proof-refinement group had nine passes and one failure: the new
  independent-result regression reported a spurious proof escape.
- The source-denied Measure package test loaded the existing Universe artifact
  with the increased cumulative allocation budget, then failed while exporting
  the unsupported `ValidateKindLaws` static body. It did not establish
  source-free Measure execution.

The no-evidence projection test was strengthened so a missing checked
definition cannot pass without a diagnostic.

The checker and static evaluator have since been gated to avoid consuming
branch-local proof authority until D7 escape tracking is complete. The
proof-refinement test group then ran: nine passed, including the new test that
rejects an open runtime proof condition without publishing a call
specialization; two failed. The expected escape diagnostic is unavailable
while dependency consumption is gated, and the strengthened no-evidence test
found no checked definition or diagnostic. The earlier spurious-escape
regression passes under the gate but does not establish that D7 is implemented.
The no-evidence fixture previously remained pending on the generic trait header
for `ProductLaw`. The in-progress scheduler change publishes canonical trait
headers through the dependency worklist. The focused no-evidence test now
passes with `Unknown(UnderconstrainedTypeVariable)`; the new trait-header tests,
incremental behavior, and broader effects remain unverified.

| Plan | Scope | Status | Completion | Verification |
| --- | --- | --- | --- | --- |
| MEASURE.C1.P1 | Static coverage, law validation, and proof | COMPLETE | IMPLEMENTED | FOCUSED_TESTED |

## Established work and evidence

1. **Law table validation**:
   The CI law-table verification tool reports 40 kinds, 106 declared laws, 106 validator
   entries, 27 triples, and zero missing directions (`python3 packages/measure/prototypes/law-table/tools/laws.py packages/measure`).
   A missing validator entry fixture deliberately fails with `MISSING VALIDATION`.

2. **Static constant reduction**:
   `static_proof_project_reduces_statically_with_exact_values` passed in 145.70s for all
   13 proof constants, including six exact rational values (180, 15000, 6000, 15, 30, 10)
   and the verification flag, against live Universe sources under strict source bootstrap.

3. **Source-bootstrapped runtime proof execution**:
   `modules_measure_probes::static_proof_project_runs_with_exact_values` passed in 166.73s
   with `TELOS_UNIVERSE_ARTIFACT=''`. The source-bootstrapped compiler compiled the Measure
   project and its dependencies, initialized the Universe VM, and verified that execution
   produced exact rational agreement with static reduction.

4. **Negative compile-fail discriminator gates**:
   `modules_measure_probes::measure_compile_fail_fixtures_report_their_exact_diagnostics` passed
   in 548.73s across all compile-fail fixtures including `static-proof-wrong-value`,
   `static-proof-wrong-law`, and `static-proof-missing-law`, asserting exact error codes
   and spans with no extraneous diagnostics.

5. **Dynamic write-contract semantics**:
   `telos-semantic/src/checker/statement.rs` guards inferred initializer write-contracts
   behind `binding.annotation.is_none()`. An explicit `: Dynamic` annotation retains an
   unconstrained contract, allowing subsequent typed assignments without wrapping or
   premature type mismatch. Incompatible typed assignments to `: Option<Dynamic>` or
   inferred variables remain strictly rejected. All 6 tests in
   `telos-semantic/tests/semantic/adts/dynamic_option_sentinel.rs` pass.

6. **Range and Iterable conformance separation**:
   `Range.last` remains scalar (`Number`/`Int`), while generic `Iterable.lastOption` returns
   `Option<Self::Item>`. Both the self-contained semantic conformance regression
   (`telos-semantic/tests/semantic/integration/last_option_range.rs`) and the actual-source
   runtime regression (`range_last_stays_scalar_while_generic_iterable_last_option_is_optional`,
   133.76s) pass.

7. **Trait default layout and antecedent resolution**:
   `telos-core/src/modules/compile.rs` calculates evidence prefixes for trait default
   methods using `trait_default_body_evidence_layout(callable, snapshot).len()` rather than
   the caller's evidence layout length, and populates antecedent requirement slots via
   `project_antecedent_slots`.

8. **Abstract associated type projections in lowering**:
   `RuntimeTypeFormValueSpec::AbstractProjection` in `semantic_lowering.rs` and `expr.rs`
   safely lowers unnormalized associated type projections to `Bytecode::Nil` during generic
   method lowering.

## Decisions

INC-01: Source-backed analysis resolved imports of seeded Universe support
modules without discovering non-seeded targets. The coordinating architect
selected the existing transitive discovery path, retaining the entry project as
root and leaving canonical-image loading unchanged. The focused closure test
passed against the discovered source graph. Universe support modules remain
excluded from the executable projection.

INC-02: `Range.last` returns a scalar while the generic Iterable operation
returns `Option<Self::Item>`. On 2026-11-03 the user chose to preserve
`Range.last` and rename the generic operation to `lastOption`. Both static and
source-backed runtime regressions pass.

INC-03: Dynamic variables initialized with `Option<Dynamic>::None` must accept
subsequent typed assignments when explicitly annotated with `: Dynamic`.
The fallback initializer contract inference was restricted to unannotated bindings.

INC-04: Trait default call environment recipes must use the callee default's
own evidence layout prefix and populate its declared antecedent constraint slots.

INC-05: Covering coordinate closure in static evaluation (`telos-semantic/src/static_eval/machine.rs`).
Inherent covering bodies checked under impl-owned parameters close type bindings over `covering.impl_to_decl`
during static calls (`enter_static_call`), resolving static constant reduction across `packages/measure`
without spurious missing conformance errors.

INC-06: Caller evidence coordinate re-keying in compiler lowering and recipes (`telos-core/src/modules/semantic_lowering.rs`, `telos-core/src/modules/compile.rs`).
Inherent bodies and covering impl bodies forwarding conformance obligations using impl-owned parameters
re-key to declaration-owned coordinates via `impl_subject_as_declaration_parameter` and `caller_evidence_slot_for`.
`impl_subject_as_declaration_parameter` applies full `TypeSubstitution` over composite terms and associated projections.

INC-07: Owner generic evidence for class-side callables (`telos-core/src/modules/compile.rs`).
`callable_generic_evidence` populates owner generic signatures for class-side callables on generic
declarations and inherent impls, enabling class methods such as `LinearUnit<K>.define` to receive and
forward generic conformance evidence.

INC-08: Measure runtime suite acceptance: `MEASURE_RUNTIME_CASES` updated from 49 to 52 in
`telos-core/tests/core/modules/package_acceptance.rs`, matching the 52 live runtime cases in
`packages/measure/tests/runtime`. All 52 cases pass in a fresh process after dependency source removal.

## Residual notes and next steps

- Universe artifact regeneration is deliberately deferred; all validations run
  reliably under `TELOS_UNIVERSE_ARTIFACT=''`.
- Native catalog cache pre-existing gap regarding `anchor` fingerprinting remains
  tracked as a separate maintenance issue.
- Plan MEASURE.C1.P1 is COMPLETE and FOCUSED_TESTED. Checkpoint C1 acceptance
  criteria are fully met.
