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
| [DIAG001.C1.P2](../../../workflow/plans/universe/errors/implementation.md) | [T0239–T0282](../../../workflow/tasks/universe/errors/README.md), guest error migration | Active, G5 complete, G6 next |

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
the `catch name` binder in the scoped `CheckingContext::handler_binders`
and binds it as `Dynamic`. Rethrowing that binder therefore uses the existing
checked runtime opening (`PackExistentialChecked`).

Other unannotated closure binders remain rejected under `TT-S09` in
[type-tests.md](../../../spec/lang/typing/type-tests.md): failed
inference is not turned into `Dynamic`. The three remaining `bytes.telos`
sites now use explicit `|error: AnyError|` annotations, and
`BytesWriter._chunks` was annotated as `List<Bytes>`.

## Occurrence identity across a suspension

D7 now has an implementation in the consolidation candidate under the
existing G2–G4 publication boundary. [T0247](../../../workflow/tasks/closed/universe.errors.occurrence.md) owns the capture and roots,
[T0248](../../../workflow/tasks/closed/universe.errors.control.md) the handler and cleanup transitions, [T0250](../../../workflow/tasks/closed/universe.errors.capture.md) the callable bridge and
[T0251](../../../workflow/tasks/closed/universe.errors.async.md) the handoff. The queue still owns the wider acceptance criteria.
The class prelude and the error protocol remain distinct.

- `RuntimeError::Raise` carries the original guest value and an optional
  shared occurrence. The first destructive boundary snapshots the producer.
  Every fresh raise gets its own identity. Repeated matches and explicit
  rethrow reuse that identity. An observer extends a private trace.
- `OnHandler` owns the captured transfer. `EnsureCleanup` retains a saved
  raise across suspension. If cleanup replaces it, the winning occurrence
  owns the displaced handle. Preserve any earlier history on the winner.
  Keep eight distinct displaced producers, omit self-links and mark a
  truncated tail. This leaves domain cause and compatibility
  fields unchanged. Host exit and fatal VM outcomes bypass these operations.
- A terminal fiber publishes its captured failure before clearing frames.
  A future publishes the outcome and occurrence together before callbacks.
  Explicit rejection has no occurrence. A value-only projection needs no
  handler and never manufactures a raise.
- The current `Raised.error` projection preserves the original value as
  `Any`. A checked `witnessed` projection supplies `Option<AnyError>` for a
  conforming payload. The transitional class alone cannot prove D1.
  `Raised.capture` carries the typed zero-argument result. Both Function
  capture selectors use the selected success argument in the static return
  type and the call specialization. Erasing to Function selects Dynamic.
  Only `attemptRaised` returns the producer occurrence.

See the [occurrence walkthrough](DIAG001.C1.P2-walkthrough.md#occurrences-and-async-handoff)
for evidence and the [handoff](DIAG001.C1.P2-handoff.md#keeping-the-producer-identity)
for continuing the program.

## Evidence and next action

G1 has a [baseline ledger](DIAG001.C1.P2-walkthrough.md) and a
[rollback handoff](DIAG001.C1.P2-handoff.md). The prior concurrency
control passed after the private rebuild. Native trait dispatch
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

Keep the shared image (`artifacts/universe.telosc`, Git blob
`e4a772e3ed2006626f98aaf8b6f05a687e03c455`) and state directory intact.
G7 remains partial. See [G5 recipe admission](#g5-recipe-admission)
for current verification and the next ticket.

## Coordinated G2–G4 cutover

At `d4be6cac8` plus local work, the parser retains clause targets and both
binder ranges. The checker and VM use the type-test evidence and membership
relation for applied, exact-case and group targets. The callback receives
the saved occurrence after unwind to the callback floor. A miss preserves
the transfer. A normal cleanup restores the pending transfer including
the exact probe or live nonlocal target. A raising cleanup displaces only
a guest raise.

Heterogeneous failures now use AnyError through Function, Future,
CompletionSource, Fiber, channel observations, execution, jobs, tasks,
scopes, supervision, cancellation, generators and computations. Checked
openings preserve the payload. Plain rejection has no saved occurrence.
Generic arguments publish witness conversions at the original argument
range after solving the call, including the generator close signal inside
Option. The transitional class prelude and Fiber.try remain until G9.

The four requested items are `IMPLEMENTED` and `FOCUSED_TESTED`. P2
remains active. Ticket lifecycle and the other G2–G4 obligations stay
with the program queue. The G9 retirement and release gates are separate.

Strict private Universe SHA-256
`361db6da180f69b00ea10831eac7d39337d70c443da1974a1ced7895e9017d31` on the debug pair.
Native surface check passed for 607 declarations. The parser passed 3/3,
semantic existential checks 28/28 and selected core library tests 36/36.
Errors passed 21/21 positive and 13/13 negative cases. Concurrency passed
147/147 positive and 19/19 negative cases. Both source-denied tests passed
(2/2), as did the CLI traceback check (1/1 with `CARGO_INCREMENTAL=0`).

See the [cutover verification](DIAG001.C1.P2-walkthrough.md#debug-verification-for-the-cutover)
for selectors, cold and incremental output, and the generator correction.
Continue with the outstanding P2 tickets in the [queue](../../../workflow/tasks/universe/errors/README.md).

## Acceptance review

For the G2–G4 verification, see the
[coordinated result](#coordinated-result). The earlier review below
records the pre-amendment failures and their decisions.

DIAG001.C1.P2 remains active, `PARTIAL` and `FOCUSED_TESTED`. The
[queue](../../../workflow/tasks/universe/errors/README.md) and
[review receipts](DIAG001.C1.P2-walkthrough.md#acceptance-review) supersede
the original ticket counts and next actions. The review closed T0241,
T0242, T0245, T0247, T0248, T0250 and T0251 on their local criteria.
That review left 30 planned, 5 open and 9 closed. The
[continuation](#approved-continuation) resolved those five tickets.
That review kept the gate private. Keep the legacy class prelude and
`Fiber.try` through the G9 retirement decision.

* Handler admission observes the resolved nominal and concrete Error
  conformance. Removing a witness invalidates both the typed handler and
  the throw. Trait groups keep the existing runtime membership contract.
* `result.discarded` is advisory. Discarding a returned failure in cleanup
  preserves the pending transfer. Explicit propagation can supersede it.
* Native Result producers use the active callee's published result and
  validate the selected payload before constructing a specialized case.
  The mixed cold and strict clients agree, including after removal of both
  source trees. The wrapper's Debug implementation hides the payload.

### Decisions at the earlier review

| Ticket | Remaining evidence or decision |
|---|---|
| [T0243](../../../workflow/tasks/closed/universe.errors.raise-checking.md), [T0244](../../../workflow/tasks/closed/universe.errors.raise-execution.md) | Demonstrate the mediated final Never route and compare the decoded operation and flow facts across the package boundary. The witnessed class proxy still exposes the transitional Dynamic method. Its surface confers no nominal evidence. |
| [T0246](../../../workflow/tasks/closed/universe.errors.handler-proof.md) | Compare the retained membership proof, case identity, source ranges and binders after import and a case visibility edit. The same-base and group runtime tests do not establish portable proof parity. |
| [T0249](../../../workflow/tasks/closed/universe.errors.extraction.md) | Approved to resume [packed get](DIAG001.C1.P2-walkthrough.md#implementation-incident--packed-extraction) and [caller attribution](DIAG001.C1.P2-walkthrough.md#implementation-incident--extraction-caret). The approved T4 amendment below governs both changes. |
| [T0252](../../../workflow/tasks/closed/universe.errors.discard.md) | Discard diagnostics and the mixed client passed. Include `attempt().get()` in cold and strict acceptance after T0249. The independent successes of capture and extraction do not establish this composition. |

### Earlier private debug verification

At `d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765` with the reviewed local changes,
the strict private Universe SHA-256 is
`c27dddb99b6ae9c8986d4c89554e60be33fa7196eb82574a329f33a142510475`.
The coordinated selection passed 37/37 core library tests, 30/30 core
integration tests including both source-denied clients, 23/23 positive
and 15/15 negative errors cases, and 147/147 positive and 19/19 negative
concurrency cases. Awaited producer/observer traceback passed 1/1 with
`CARGO_INCREMENTAL=0`. Two final checks of semantic facts passed 2/2, including a stronger
assertion on a previously selected test. The CLI export-edit test passed
1/1. The additional T0249 extraction caret test failed on its first sample.
The packed extraction probe also failed. The coordinated gate
remains private. See the [review evidence](DIAG001.C1.P2-walkthrough.md#review-gates).

### Approved T0249 decisions

The user approved both incident decisions on 2027-01-01. The
[T4 amendment](../../../workflow/plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries)
allows generic conditional calls to use the existing packed witness and
method entry to retain checked extraction identity and caller coordinates.
The focused tests covered packed failure, success without a failure
carrier, ordinary nonconforming results and same-spelled user methods.
The witness authority, catch set and producer identity are unchanged.

### Approved T0243 and T0244 decision

The existing surface model correctly withheld target conformance. It
also dropped the final method, so a proxy of MessageError rejected
`throw` and missed the selector on a normal send. The user approved
retaining checked route evidence on the exposed capability on 2027-01-01.
The [T2 amendment](../../../workflow/plans/universe/errors/implementation.md#t2-prove-one-structured-error-from-source-to-runtime)
requires interception for both spellings and preserves the prohibition
on proxy-wide Error conformance. A selector alone remains insufficient.

## Approved continuation

[DIAG001.C1.P2](../../../workflow/plans/universe/errors/implementation.md)
remains active. [T0243](../../../workflow/tasks/closed/universe.errors.raise-checking.md)
and [T0244](../../../workflow/tasks/closed/universe.errors.raise-execution.md)
closed on the checked route, direct and intercepted TypeError, transformed
negative and fresh source-denied parity. The [walkthrough](DIAG001.C1.P2-walkthrough.md#approved-continuation)
records both amendments and their discriminating checks.

* Use the receiver's retained view and the semantic requirement slot for
  generic packed evidence. The selected implementation owns its header
  bindings even when the payload is an exact case.
* Preserve membership classification and viewer on the checked handler
  target. Direct and sugar calls use this one product.
* A forwarding proxy uses an ordinary stub for its checked final route
  and grants no nominal conformance. The initiating symbolic site applies
  only when that terminal target raises.
* The package owns expression and lexical identity. Its authenticated
  dependency prefix supplies imported traits and conformances. Executable
  schema 52, ABI 23, rejects loss of the checked route, a changed packed
  slot or an older schema label. The intact client passed after deleting
  the copied sources of both provider and consumer.
* Canonical extraction helper identity and caller range are retained
  at method entry. Presentation can point to the caller without rewriting
  the producer or widening the trace budget.

### Coordinated result

The five remaining tickets T0243, T0244, T0246, T0249 and T0252 are
closed. All fourteen tickets through G4 have local acceptance evidence.
At cutover the queue had 30 planned, 0 open and 14 closed. G2–G4 is `IMPLEMENTED` and
`FOCUSED_TESTED`. DIAG001.C1.P2 as a whole remains `PARTIAL` and
`FOCUSED_TESTED`. Keep the transitional Error prelude and Fiber.try until G9.

Debug CLI and strict private Universe at
`ca89470cbf9b2630e1321418715477a7c4bf67c424d3daf98bb6d0a61c22fcd7`.
The 50 library tests and 33 core integration tests passed. The focused
proxy and source-denied package selection passed 2/2, with the legacy
proxy also in the 33. The errors corpus passed 23 positive and 16
negative cases. Concurrency passed 147 positive and 19 negative cases.
Both CLI traceback tests and the provider visibility test passed with
`CARGO_INCREMENTAL=0`.
See the [final verification table](DIAG001.C1.P2-walkthrough.md#final-coordinated-verification).

## G5 recipe admission

G5 is `IMPLEMENTED` and `FOCUSED_TESTED`. [The queue](../../../workflow/tasks/universe/errors/README.md)
has 27 planned, 0 open and 17 closed. [T0253](../../../workflow/tasks/closed/universe.errors.recipes.md),
[T0254](../../../workflow/tasks/closed/universe.errors.generation.md) and
[T0255](../../../workflow/tasks/closed/universe.errors.recipe-artifacts.md) are closed.

Canonically resolved diagnostic attributes defer template binding
until layout is known. The binder preserves the constructor identity,
exact case and component coordinates, typed formatter and reference spans.
Only ordinary checked implementations can publish Display and Error.
Conversion consent alone confers no conversion witness.

The user approved the [T0254 dispatch amendment](DIAG001.C1.P2-walkthrough.md#t0254-dispatch-incident)
on 2027-01-01. Direct, generic and erased sends separate the selected
implementation's type bindings and premises from a trait default's own
checked header layout. Preserve the complete conditional proof, including
its runtime type roots. The module installer relocates selected methods
and nested sibling bindings to the consuming metadata pool.

ATTRIBUTES schema 3 transports checked recipes. The consumer compiled
without provider source and a fresh child reproduced all 14 output lines
without either source tree. All four damaged packages failed admission.
The [G5 results](DIAG001.C1.P2-walkthrough.md#g5-closure) include the
unrelated constructor fixture failure. P2 remains `PARTIAL` and
`FOCUSED_TESTED`. [T0256](../../../workflow/tasks/universe/errors/universe.errors.reports.md)
can begin G6 with handwritten errors. Preserve the G8 and G9 boundaries.
