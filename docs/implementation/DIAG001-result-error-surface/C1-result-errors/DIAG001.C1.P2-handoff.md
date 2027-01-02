# DIAG001.C1.P2 handoff

Start with the [acceptance review](#acceptance-review) for current status.
Use the [checkpoint](CHECKPOINT.md), [decision map](DIAG001.C1.P2-contracts.md)
and [receipts](DIAG001.C1.P2-walkthrough.md). The [queue](../../../workflow/tasks/universe/errors/README.md)
retains the dependencies and release criteria.

The previous compiler, Universe snapshot and image are local temporary
files under `/tmp/telos-errors.pxGnFG`. Pair `baseline-core` with
`baseline.telosc` and its original sources, or rebuild the prior revision
with the recorded local inputs. Restoring the shared stale image alone
cannot restore that pair. Keep the current user artifact and state intact.
Use a separate path for both `TELOS_UNIVERSE_ARTIFACT` and
`TELOS_TEST_FULL_TELOSC_PATH`, plus a disposable `TELOS_UNIVERSE_STATE`.
After the rebuild set `TELOS_UNIVERSE_ARTIFACT_STRICT=1` for admission tests.

G2–G4 share a public cutover. Keep the current class prelude while testing
the explicit protocol import. The registry must resolve a trait declaration
independently of any class named Error. The user approved native defaults,
portable existential metadata and checked runtime openings. The G9 release owner decides when to
retire the adapter after auditing consumers and invalidating stale pairs.
Reference package checks alone cannot authorize that decision.

T0241 bootstrap criteria (cold vs strict image identity parity, user shadow
rejection, corrupt/stale class-key rejection before callable publication,
mismatched image strict failure without guest Error allocation, and
`Result::Error` surviving an `Error` trait import) are implemented and
verified against a private strict Universe image. The proxy trial passes for
the transitional class. Repeat it for the trait's own `raise() -> Never`
once a surface can expose that route.

## Keeping the producer identity

The earlier run continued with [D7 at the checkpoint](CHECKPOINT.md#occurrence-identity-across-a-suspension).
Keep the private image and strict admission procedure. The current run used
`target/fibers/inspection/universe.telosc` and its sibling `state/`. Rebuild
with the matching debug CLI after edits to the runtime or Universe.

Use `VM::capture_guest_raise` before destructive unwind. A saved control
owns the occurrence while a handler or cleanup runs. An opaque heap view
traces the producer value and displaced handle. Do not look up a raise by
payload. The same object can participate in several unrelated transfers.

A forwarding helper uses `Future.reject(cause, captured)` or the single
publish transition. An explicit rejection uses `settleError`. Only an
observer that actually awaits a captured failure adds an await boundary.
A successful return of an error value stays successful.

## Coordinated G2–G4 cutover

The debug pair is `target/debug/telos` and
`target/fibers/inspection/universe.telosc`. Keep both artifact variables
pointing at that image, with strict admission and sibling `state/`.
Use the pinned nightly, sccache, two build jobs and serial debug Cargo
commands. Keep both Cargo directories at this checkout’s `target/`.
The original private pair is under `target/fibers/inspection/diag-cutover/`
as `telos-before` and `before.telosc`. Never replace the shared artifact.

Preserve the fixed method argument from `synthesize_capture` through
`apply_generic_callable`. Merely changing the static return type leaves
the VM with an incompatible result at unwrap. The imported bound method
in `telos-core/tests/fixtures/modules/guest_errors` exercises both selectors. Only
the erased route uses Dynamic. Keep `get()` for callers propagating the
original witnessed value.

An unwitnessed legacy payload remains observable via Raised.error. It
cannot be promoted to AnyError by catching it. The value capture path
rethrows it and Fiber.error rejects an unwitnessed terminal payload at
the checked opening. Fiber.try retains its raw legacy value. Keep the
class prelude until G9.

Keep the post-solve argument coercion in `checker/call.rs`. Without it,
the close signal inside `Some(Error(...))` reaches Execution.suspend
without a carrier. The replacement failure can look like an identity
mismatch after cleanup yields. The discriminators are `structured_generator`,
`occurrence_any_error` and `generic_arguments_pack_and_upcast_at_the_solved_formal`.

### Earlier cutover verification

Strict private Universe SHA-256
`361db6da180f69b00ea10831eac7d39337d70c443da1974a1ced7895e9017d31` on the debug pair.
Native surface check passed for 607 declarations. The parser passed 3/3,
semantic existential checks 28/28 and selected core library tests 36/36.
Errors passed 21/21 positive and 13/13 negative cases. Concurrency passed
147/147 positive and 19/19 negative cases. Both source-denied tests passed
(2/2), as did the CLI traceback check (1/1 with `CARGO_INCREMENTAL=0`).

The [walkthrough](DIAG001.C1.P2-walkthrough.md#debug-verification-for-the-cutover)
identifies the final logs. Keep these four items at `IMPLEMENTED` and
`FOCUSED_TESTED` when continuing P2. Review remaining ticket dependencies
before promotion. Preserve the existing G9 boundary and shared image.
No release certification, commit or push was performed.

## Acceptance review

Continue on `candidate/foundational-consolidation-20261216` at
`d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765` with working changes.
The [checkpoint](CHECKPOINT.md#g5-recipe-admission) and
[verification table](DIAG001.C1.P2-walkthrough.md#final-coordinated-verification)
supersede earlier takeover guidance. The G2–G4 tickets are closed.
P2 remains active. G5 closed [T0253](../../../workflow/tasks/closed/universe.errors.recipes.md),
[T0254](../../../workflow/tasks/closed/universe.errors.generation.md) and
[T0255](../../../workflow/tasks/closed/universe.errors.recipe-artifacts.md).
The [G5 results](DIAG001.C1.P2-walkthrough.md#g5-closure) supersede the earlier image for reuse.
Do not retire the class prelude or Fiber.try before G9.

G2–G4 debug CLI and strict private Universe at
`ca89470cbf9b2630e1321418715477a7c4bf67c424d3daf98bb6d0a61c22fcd7`.
The 50 library tests and 33 core integration tests passed. The focused
proxy and source-denied package selection passed 2/2, with the legacy
proxy also in the 33. The errors corpus passed 23 positive and 16
negative cases. Concurrency passed 147 positive and 19 negative cases.
Both CLI traceback tests and the provider visibility test passed with
`CARGO_INCREMENTAL=0`.

Use `target/debug/telos` with `target/fibers/inspection/universe.telosc`.
Check the source digest against the live checkout before reuse. Rebuild
both together after runtime or Universe changes. Keep the modified shared
artifact and unrelated staged work intact.

* A generic call transports a deferred coordinate and opens only the
  actual receiver. No successful Result needs a failure object.
* The selected final capability goes through the ordinary interceptor.
  Preserve ordinary inherited routes, exact initiating sites and the
  absence of proxy-wide Error conformance.
* Keep exact handler membership and the source viewer together.
  Validate imported proofs against the authenticated prefix. The local
  snapshot owns the checked expression. The implementation uses
  executable schema 52 and the existing bytecode ABI 23.
* Use checked helper identities for extraction presentation. Preserve the
  occurrence's immutable producer and the observation budget.
* The [exploratory header controls](DIAG001.C1.P2-walkthrough.md#discriminating-checks)
  identify a separate limitation of general implied-bound forwarding.
  Do not infer a new public Display view from the extraction change.

### G5 handoff to G6

The current private pair uses `target/debug/telos` and
`target/fibers/inspection/universe.telosc` with SHA-256
`c5c86f401dd389282078db97b8f4b527b12adfba9287bd3c0b3ee30ab8d02343`. Keep
`target/fibers/inspection/state` paired with the compiler even when the
image bytes are unchanged. The shared Universe is outside this work.
Logs and the two minimal wrapper controls (`manual.telos` and
`generic.telos`) are in `target/fibers/inspection/diag-g5`.

* The [approved dispatch amendment](DIAG001.C1.P2-walkthrough.md#t0254-dispatch-incident)
  applies to all checked implementations. Preserve implementation premises,
  each default's own header and recursive relocation of packed selections.
* Use `public_error_description` for anonymous documentation and
  `host_error_description` for authorized literals and Int fields. An
  unavailable host message needs a safe identity fallback. Never invoke
  a guest formatter from a host sink.
* [T0256](../../../workflow/tasks/universe/errors/universe.errors.reports.md)
  now has both prerequisites. Begin with handwritten errors and cover lazy
  context, typed search and the two-occurrence round trip. Keep payload,
  cause, occurrence and presentation frames separate. Use handwritten
  `mapErr` until G8.
