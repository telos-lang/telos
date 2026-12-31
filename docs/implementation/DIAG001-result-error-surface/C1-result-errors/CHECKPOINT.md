---
id: DIAG001.C1
program: DIAG001
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# Guest error handling and Result

[DIAG001 result program](../PROGRAM.md) owns guest failures. The separate
[rich diagnostics record](../../DIAG001/C1-rich-diagnostics/CHECKPOINT.md)
owns compiler diagnostic delivery. Its completed P1 retains that identity.
The [original result proposal](P1-result-error-surface.md) predates the
live Closure controls and Result sum. It remains historical.

| Plan | Scope | State |
|---|---|---|
| [DIAG001.C1.P2](../../../workflow/plans/universe/errors/implementation.md) | [T0239–T0282](../../../workflow/tasks/universe/errors/README.md), guest error migration | Active, private until G2–G4 agree |

Work began at `201284b75064508405a0c8715d63218a615f0d39` on
`candidate/foundational-consolidation-20261216` with local changes in
Universe, semantic analysis, control, lowering, artifacts and tests.
The [decision register](../../../workflow/plans/universe/errors/decisions.md#ratification-register)
fixes D1–D11 as of 2026-12-30 UTC+04. See the
[contract map](DIAG001.C1.P2-contracts.md) for publication boundaries.

## Native trait defaults

The user approved extending the native catalog and portable anchors for
trait defaults on 2026-12-30. A native class method requires a class holder.
A native module function requires a module behavior. Neither identity can
represent a method selected by a trait witness. Use the canonical Universe
trait declaration and exact instance selector for both source and image.
The default has no class holder. The transitional class cannot supply the
trait's evidence. Keep the new declaration in `diagnostic.protocol` until
the coordinated prelude change.

## Existential metadata

The first cold build of the alias failed with
`metadata export error: non-exportable internal form: TypeId(4401)`.
The semantic world already encodes existential types. Runtime type
metadata lacked a corresponding node, and export must keep every owned
alias. The user approved preserving the trait application and fixed
associated bindings in portable metadata on 2026-12-30. Schema 31 appends
the node. A type describes the requirement. Only an actual witness can
authorize a call.

## Checked runtime opening

The user approved extending the checked runtime packing recipe on
2026-12-30. A `Dynamic` operand of `throw` has no static witness. The
checker records a checked opening at the operand range and types the
operand as `any Error` for that send only. Lowering emits
`PackExistentialChecked`, opcode 185, in executable schema 51 with ABI 23.
Semantic world schema 80 carries the opening. Each recipe names its trait
explicitly. A union pack with no alternatives remains invalid.

At runtime the instruction keeps an existing carrier that has the required
view. Otherwise it proves the receiver against the loaded conformance
authorities and builds the witness of every view. A receiver without a
conformance raises `TypeError` with `TypeCheckSite::Boundary` before any
guest code runs. Instances of the transitional class still raise through
their primitive. An undecidable receiver is an internal error.

`value is any Tr` uses the same proof when the trait is unapplied and
dispatchable. Every narrowed read records its own checked opening. See
[type tests](../../../spec/lang/typing/type-tests.md).

## Mediated receivers

A surface promises selectors and carries no conformance, as
PROT-NOT-CONFORMANCE and PROXY-NOT-TARGET-NOMINAL require. The checker
previously resolved a send on `T::Surface` through `T`'s trait witness.
The VM then ran that witness on the proxy and skipped its interceptor.
Such a send no longer selects the witness, a surface cannot be packed as
`any Tr`, and a generated proxy fails a runtime conformance check.

A proxy of a transitional error exposes `raise() -> Dynamic`. Sending
`raise()` and throwing the proxy each cross its interceptor once and
transfer the target. A surface without `raise()` cannot be thrown. A
`Dynamic` throw of any proxy fails at the boundary, because the proxy has
no Error conformance of its own.

Interception previously rejected each arm declared `-> Dynamic`, since its
metadata has no type form. Such an arm now has the result bound `Any`,
which call sites without a projected result already used. An unknown or
unavailable result still fails closed. A target arm that returns `Dynamic`
cannot serve a surface that promises a narrower result. Reflection still
refuses to present `Dynamic` as a type.

## Catch-all binders

The Universe diagnostic gate (`reject_semantic_errors`) exposed 9 hidden
semantic errors in the candidate's Universe source, all with
`throw requires the final Error.raise() witness`. Six came from
`catch e { throw e }` or its closure twin in `bytes.telos`, where the
`catch name` binder had no type evidence.

Because the value arrives through `Closure.on`'s `Dynamic` handler and
[end-to-end.md](../../../workflow/plans/universe/errors/end-to-end.md)
allows `throw error` from a catch-all, `synthesize_method_call` records
the `catch name` binder in `CheckingContext::catch_all_binders` and binds
it as `Dynamic`. Rethrowing that binder therefore uses the existing
checked runtime opening (`PackExistentialChecked`).

Other unannotated closure binders remain rejected under `TT-S09` in
[type-tests.md](../../../spec/lang/typing/type-tests.md): failed
inference is not turned into `Dynamic`. The three remaining `bytes.telos`
sites received explicit `|error: Error|` annotations, and
`BytesWriter._chunks` was annotated as `List<Bytes>`.

## Evidence and next action

G1 has a [baseline ledger](DIAG001.C1.P2-walkthrough.md) and a
[rollback handoff](DIAG001.C1.P2-handoff.md). The prior concurrency
control passed after the private rebuild. G2 is active. Native trait dispatch
and checked openings pass through the package pair after source removal and
against a private strict Universe. The Universe build gate rejects
error-severity semantic diagnostics (cold or incremental), and
`universe_edits::semantic_errors_fail_the_build_but_warnings_do_not` passes
(including retaining the last good artifact on rejection).

All 18/18 `corpus::iteration` fixtures pass against a strict private
Universe image: `plan_header_witness_entry_with_source_evidence_and_self`
now falls back to the evidenced lane on `UnsupportedPrerequisiteEvidence`
so conditional/derived header prerequisites such as
`SequentialIter<S>: Iter where S |= SequentialSource` materialize without
weakening `materialize_exact_header_witness` or cycle/census validation.

T0241 bootstrap invariants and tests are complete and verified under strict
admission:
- `VM::verify_canonical_error_surface` runs on both cold source bootstrap and
  strict artifact bootstrap without allocating any guest `Error`, checking
  canonical `Error` trait identity (distinct from the transitional `Error`
  class and never nominally bound), canonical `AnyError` existential alias
  metadata, detached native `Error#raise()` provenance, and `Result::Ok` /
  `Result::Error` / `Err` variant identities.
- `Universe::verify_invariants` enforces transitional `Error` and abstract
  `Result` separation at the native tier (`VM::new_native()`).
- Unit and integration tests verify corrupt/stale class-key rejection before
  callable publication (`corrupt_or_stale_class_key_registration_fails_before_callable_publication`),
  cold vs strict image identity parity, rejection of user-declared `Error`
  and `AnyError` shadows, `Result::Error` surviving an `Error` trait import,
  strict rejection of a deliberately mismatched image, and the full-Universe
  smoke fixture `errors/errors_bootstrap_trait_and_result_smoke.telos`.

Keep the shared image (`artifacts/universe.telosc`, SHA-256 `1c7bd6be…`)
and state directory intact. G3, G4 and G7 are partial. G5, G6, G8 and G9
have not started.
