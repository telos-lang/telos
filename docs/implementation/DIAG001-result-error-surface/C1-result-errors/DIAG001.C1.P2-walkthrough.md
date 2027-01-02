# DIAG001.C1.P2 execution and verification

[Checkpoint](CHECKPOINT.md) · [Contracts](DIAG001.C1.P2-contracts.md) ·
[Acceptance](../../../workflow/plans/universe/errors/verification.md)

## G1 baseline on 2026-12-30

The checkout at `201284b75064508405a0c8715d63218a615f0d39` included local
edits to Universe collections, compiler lowering, semantic publication, VM
dispatch and the artifact schemas. The [source inventory](../../../workflow/plans/universe/errors/inventory.md)
counts 271 library modules and 32 test modules, including hidden roots.
The previous review counted 241 and 23. The collection additions account
for the new legacy references in the assembled library. The
[migration ledger](../../../workflow/plans/universe/errors/migration.md)
still covers 31 descendants, five data failures (`TypeError`, `Unimplemented`,
`Unsupported`, `MethodAcquisitionError` and `UriSyntaxError`) and 61
`RuntimeError` variants. The prior source snapshot and the assembled
reference package were kept separately in the disposable build directory.

Used `nightly-2026-07-10`, rustc 1.99.0-nightly (af3d95584 2026-07-09),
empty `RUSTFLAGS` and `RUSTC_WRAPPER`, `RUST_MIN_STACK=33554432` and a
temporary `TELOS_UNIVERSE_STATE`. The checked-in image copy failed strict
admission with `was built from different Universe source`. Its source
digest was `ddf6c248cd434b7592dcdee755638f76d5910290ddb717e83864828c57655f3f`.
The binary expected `1169b88b251164ad4060e115cc5233916c624938501d95c42421a17a1a2ed620`.
The tests refreshed a disposable copy, then set
`TELOS_UNIVERSE_ARTIFACT_STRICT=1` for the matching pair.

| Prior file in the disposable directory | SHA-256 |
|---|---|
| baseline-core | `703fe5747a411bf808c24e189b9af7d50975e510e687aa1e55a44ead8a92ab43` |
| baseline.telosc | `5d0250c9704164cb3819485efe7a0a8ced6f947dfc9c7cfa77a1f6b17d255237` |
| prior.telosc (stale shared copy) | `1c7bd6be60f31ad0c0c97a3a30762059b016b2ad1b78c4843e5421237aad071b` |

### Observed behavior

- `cargo test -p telos-core --test core typed_route_miss_raises_catchable_structured_type_error`
  selected one case. It failed before dispatch with
  `<class Receiver> does not understand 'call()'`. Both the receiver and
  the wrong argument lacked initializers. With explicit empty initializers
  the direct test and `typed_route_miss_survives_unrelated_handler_and_cleanup_at_root`
  passed on the prior compiler. The overloads accept A or B. The caught
  data held a UnionType, actual Wrong and TypeCheckSite::Argument with
  selector `f(_)` and zero-based slot 0. The second test crossed one
  unrelated handler and one cleanup. Both returned to the host with
  success. The prior VM also printed `DEBUG_ROUTE_TYPE_ERROR` to host stderr.
- `telos dev run --plain` on [prior-errors.telos](probes/prior-errors.telos)
  with the rebuilt prior pair exited 0 with empty stderr. Output follows
  in execution order. The decoder reported prefix 0 and no error length
  for C3 A9 FF. The strict target is prefix 2 and length 1. Both malformed
  selector operations raised. The Result retained the String, but unwrap
  sent it `raise()`. A genuinely absent selector took the
  MessageNotUnderstood path. The secret sentinel stayed out of the output.

```text
0
true
true
é�
parse raised
formation raised
ordinary
unwrap sent raise to String
absent
<redacted>
```

The [package pair](../../../../telos-core/tests/fixtures/modules/guest_errors)
keeps the legacy adapter in the provider. A source consumer invoked the
unrelated method carrying a local shadow attribute, caught the subclass,
matched the qualified Result case and recovered a structured route miss.
The initial provider build stopped at
`limit exceeded: structural owner identity has an empty path`. A package
entry module legitimately has zero path segments. The shared validator
now permits that root and still checks declaration segments and persistent
project identity. Three tests selected by
`cargo test -p telos-compiler-artifact --lib structural_owner_` passed.

After the repair, both source and a separate source-denied process printed
`42`, `original`, `returned`, `read(_) slot 0`, `cleanup` on successive
lines with empty stderr. The test removed provider source before consumer
compilation and consumer source before loading. It used copied sources.
The guest and child stdout and stderr were checked separately.

### Prior control cases

Run one case per invocation with `TELOS_CORPUS_SINGLE=1` and
`TELOS_CORPUS_CASE` set to the path below. The command was
`cargo test -p telos-core --test language-corpus corpus::run_selected_case -- --exact --nocapture`
or its compiled test executable with the same arguments. Each row selected
one trial. The test runner sent its selection and result to stderr.

| Case under the language corpus | Observation |
|---|---|
| errors/errors_try_first_match_wins.telos | Passed, first matching clause |
| errors/errors_core_errors_declarations_1.telos | Passed, output includes nope and second. Cleanup replaces the first failure |
| errors/contracts_release_stripped.telos | Passed, release contract fixture |
| errors/contracts_unchecked_metadata_stripped.telos | Passed, unchecked metadata fixture |
| printing/custom_debug_and_shadowing.telos | Passed, custom debug dispatch |
| concurrency/concurrency_fiber_try_abort_current.telos | Prior pair blocked after edits by `compiler producer fingerprints changed for /tmp/telos-errors.pxGnFG/baseline.telosc (rebuild required)` |

The prior lib filters `fatal_does_not_run_ensure_cleanup` and
`control_phase_root_tracing_covers_all_variants` passed one test each.

## Focused implementation evidence

Eight VM control tests passed with the filters `vm::control::tests::cleanup_`,
`vm::control::tests::control_phase_root_tracing`, `vm::control::tests::fatal_`
and `vm::control::tests::decline_passes`. They include collection while
a native-wrapped value is pending and capture before cleanup removes
frames. The tests check fatal bypass and private operator decline separately.

Seven core integration tests passed before the native catalog change. The
two typed-route tests and the package pair ran with
`genuine_miss_raises_surface_message_not_understood`,
`miss_suggestions_respect_caller_visibility`,
`raising_does_not_call_an_overridden_message_getter` and
`error_raise_unwinds_through_the_shared_raise_payload`. The native raise
reads stored text only on the old layout. MessageNotUnderstood stores the
original send in its declared slot and limits suggestions to visible members.

## Private G2 work

The first loader check after registration rejected the old catalog with
`native catalog fingerprint mismatch`. The compiler could analyze the new
trait, but alias export rejected the existential type. The decision in the
[checkpoint](CHECKPOINT.md) led to metadata schema 31. Type export records
the stable trait application, requirement identities and type arguments.
Validation checks schema, ownership, ordering and graph topology. Membership
uses the runtime conformance proof and compares fixed associated types.

Two separate image paths expected every native owner to have an allocated
class. Capture originally reported
`native anchor universe:trait:19:diagnostic.protocol/5:Error/instance/7:raise() owner class was not materialized by canonical modules`.
Structural validation then reported
`native anchor row 612 references an absent owner class`.
Capture now enumerates class descriptors for class recipes. The decoder
checks detached method references and their owners. Core admission compares
the catalog, source callable and binding in both directions.

The first consumer with an Error import exposed a parser problem. The
diagnostic was `trait \`Error\` is a capability, not a proper type value`
at the zero-width catch target. The parser had invented a lexical variable
named Error. Catch-all now carries a syntax target with the range of the
catch keyword. The VM uses its canonical root during the transition.
Named handlers retain the written type on their callback parameter.

## Checked openings and implied witnesses

All commands used the private image and state directory from the
[handoff](DIAG001.C1.P2-handoff.md). The shared image kept SHA-256
`1c7bd6be60f31ad0c0c97a3a30762059b016b2ad1b78c4843e5421237aad071b`.

| Symptom | Cause | Owner and change |
|---|---|---|
| `missing type-test lowering specification` for `e is AnyError` | Existential type tests had no runtime plan | Type-test checking and membership |
| `<data MessageError> does not understand 'raise()'` in a `try` body | The tail statement of a closure analyzed the thrown operand without its raise | Closure checking shares one throw analysis with statements |
| `<data MessageError> does not understand 'format(_)'` in `Error.message` | A default body ignored obligations from `where Self \|= Display` | Trait contract lookup falls back to the header witness |
| `conformance constraint for 'Shown' was not satisfied` on an enum case | `Self` was bound to the exact case instead of its enum | Runtime conformance environment |
| `header witness entry planning failed for 'message': SourceProof(Missing)` across packages | A Universe default searched only the Universe snapshot for the provider's conformance | Header planning searches the loaded authorities and requires identical slots |
| `throw Error("…")` rejected in `class Functor<F: Type -> Type>` | A higher-kinded owner had no instance type, which left each unqualified call untyped | `instance_type_of` admits constructor-kinded parameters |

The artifact path of Universe bootstrap hid two semantic errors: the first
row, and an inaccessible private `describe` in `UnwrapError`. Library tests
reported them. Integration tests failed only when the affected code ran.

### Receipts

These passed with `TELOS_UNIVERSE_ARTIFACT_STRICT=1` on the final source.

- 17 core integration tests: the ten focused G2 tests and seven in
  `language::checked_throw`. `guest_errors_survive_provider_source_removal`
  includes Dynamic throws in both packages after provider source removal.
- 33 core library tests: VM control, native trait defaults, runtime
  conformance and hostile checked-pack recipes.
- The corpus case `compile_error_throw_non_error_literal`. Its expectation
  now names the semantic diagnostic.

These passed without strict admission: 61 `language::typed_interception`
tests, the corpus case `concurrency_fiber_try_abort_current`, 120 semantic
tests around higher-kinded types and control regions, two parser handler
tests, `cargo check -p telos-lsp` and the reference checker.

### Failures outside this change

- 18 `typing_integration` tests fail. The same 18 fail with the higher-kinded
  change reversed. Most report `type.existential.escape` or record rows.
  `monad_higher_kinded_runtime_surface_produces_expected_values` now passes
  its throws and stops at `MissingSequenceLiteralLowering`.
- Eight other core tests matched by a broad filter fail on a missing `numbers`
  module, `const data` staging, Tuple construction authority, an attribute
  container section, a `RangeMap` return type, a `Hash` bound and a `RefCell`
  borrow in row inference.
- Four semantic tests fail: `concrete_missing_conformance_is_rejected_at_call_site`,
  `failed_bounded_call_does_not_contaminate_later_analysis`,
  `repeated_associated_projection_in_applied_field_retains_lexical_evidence`
  and `branch_union_validates_common_supertype_without_widening_current_fact`.
  At least two use classes without the constructor that the language now
  requires. `inherited_typed_rest_contribution_preserves_parent_contracts`
  also fails with a return mismatch.

The last two groups have no baseline run, so their origin is unconfirmed.

## Interception of Dynamic results

Verification case 4a passes for the transitional class in
`a_proxy_of_a_transitional_error_mediates_its_raise_once`. Each form uses its
own gate, records one interception and delivers the target. Two more tests in
`language::checked_throw` cover ordinary and stacked `-> Dynamic` methods and
an override that would widen an `Int` surface.

With strict admission, all ten `language::checked_throw` tests, all 61
`language::typed_interception` tests and 73 library tests for interception,
proxies, attributes, route reflection and control passed.

The same run included broader reflection, pack, object-model and existential
filters. There 81 of 253 selected tests failed. All 81 also fail in a control
build with only this change disabled, and the ordinary `-> Dynamic` test fails
there with the original error. The common causes are fixtures that construct
classes without a declared constructor, a private `universe.pack` import and
missing Tuple construction authority. The control still contains the earlier
G2 edits, so it does not clear those.

`execution_existential_runtime` fails in 12 of 13 tests. Fixtures there call
classes that declare no constructor. Until they are updated, the failures give
no evidence for or against the existential metadata work.

## Occurrences and async handoff

The 2027-01-01 debug run used `candidate/foundational-consolidation-20261216`
at `d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765` with the local concurrency,
flow and runtime edits in the checkout. The work applies D7 through
[T0247](../../../workflow/tasks/closed/universe.errors.occurrence.md),
[T0248](../../../workflow/tasks/closed/universe.errors.control.md),
[T0250](../../../workflow/tasks/closed/universe.errors.capture.md) and
[T0251](../../../workflow/tasks/closed/universe.errors.async.md). These
tickets were still open at this stage. The wider
G2–G4 change still requires a coordinated public cutover.

### Failure transport

The previous terminal observer received a value after the fiber's frames
had gone. Await raised that value again, so the caller became the reported
producer. A matching handler also discarded the original transfer.

The VM now captures the producer at the first destructive boundary. Handler
activation, cleanup and fiber failure keep a shared identity. A private
heap carrier lets Universe inspect a failure after the control returns. GC
traces the guest value and displaced failures through all those owners.
Frame records only carry labels and coordinates. Rethrow preserves the
site. Two independent throws of the same value receive different identities.

The bounded displacement chain preserves the winner's earlier history
before appending the saved body. Repeated identities cannot make cycles.
New links share the existing frame arrays. The last visible link reports a
cut when older entries exceed the eight-entry limit.

In Universe the settle-once transition publishes the outcome and optional
occurrence before any callback. The failure bridge retains a structured
payload without manufacturing a class conformance. The typed capture
helper and the erased Function bridge share the same handler path.
An unannotated adapter failed with `type.generic.underconstrained` because
the erased Function call supplies no static result type. The adapter now
states the `Dynamic` result promised by that route. A typed closure passed
directly to `Raised.capture` still supplies its own success type.

### Debug evidence

The run used the pinned `nightly-2026-07-10`, default features, the
`sccache` wrapper and the checkout's `target/`. The CLI built a private
287-module Universe under `target/fibers/inspection/`. The image SHA-256
was `77bfd575a0d70ef2e847a87cfd2c78185d0b503fdf407e3152a329e0af1db902`.
Strict admission selected this file for both the loader and the package
test. The shared image was unchanged.

- The native surface check matched 607 declarations. The 32 selected
  library tests passed, covering VM control transfers, capture limits,
  collection after owner release, fatal bypass and reactor inspection.
- The [fresh-process test](../../../../telos-core/tests/core/modules/concurrency_artifact.rs)
  passed after provider source removal, consumer compilation and removal
  of the remaining package source. An imported job suspended, became
  visible in a wait snapshot and raised after resumption. A forced GC
  separated terminal publication from the caller's observation. The
  original payload and producer identity survived.
- The 25 selected concurrency fixtures passed. Six exercise occurrence
  identity, cleanup, [displacement](../../../../telos-core/tests/fixtures/language/concurrency/occurrence_displacement.telos),
  [two awaiters](../../../../telos-core/tests/fixtures/language/concurrency/occurrence_await.telos),
  forwarding and task ownership. The others cover inspection and existing
  scheduler, callback and cancellation behavior.
- The [CLI traceback test](../../../../telos-cli/tests/dev/traceback.rs)
  passed. The single JSON event names the original throw on line 3 and the
  observer on line 6. The native raise appears once on the producer fiber.
  The observer has its own fiber and no internal rethrow frame appears.

This verifies the occurrence changes in debug mode. The wider G2–G4
migration remains open.

### Follow-up G3/G4 matrix and root-tracing checks

Later on 2027-01-01 against strict private image SHA-256
`64857f51b8366bc59d7a1ee4dff85ccd0cdae9cbb228f43db6ddbc253d5326d6` (debug mode,
`sccache`):

- **T0247**: Extended `control_phase_root_tracing_covers_all_variants` in
  `telos-core/src/vm/control.rs` with live heap handles across `OnBody`,
  `OnMatch`, `OnHandler`, and `EnsureCleanup` (both saved `Transfer::Raise`
  with a displaced occurrence handle and `Transfer::NonLocalReturn`), and
  asserted disabled-capture output (`"traceUnavailable":"trace capture disabled"`
  and `[trace capture disabled]`) in `occurrence_identity_belongs_to_an_unwind_not_a_payload_or_span`.
  All 33 selected `telos-core` lib tests passed.
- **T0248**: Added `telos-core/tests/fixtures/language/errors/occurrence_control_matrix.telos`
  covering ordered `body,A,B,cleanup,` when handler A raises B (no self-catch),
  returning cleanup restoring saved return and saved rethrown occurrence, and
  cleanup raise superseding a saved return. Passed.
- **T0250**: Added `telos-core/tests/fixtures/language/errors/occurrence_capture_contracts.telos`
  covering returned `Error` = `Ok`, returned `Result::Error` = nested `Result`
  (no flattening), `attempt()` leaving no hidden occurrence, `attemptRaised()`
  preserving origin and rethrow identity, erased arity refusal without body
  invocation, and bound-method zero-arg `attemptRaised()`. Passed. Static
  callable-route refinement and `AnyError` migration remain open.
- **T0251**: Added `telos-core/tests/fixtures/language/concurrency/occurrence_async_winners.telos`
  covering late completion after failure, source-wins and timeout-wins timeout
  races (with timer-interest retirement), self-adoption rejection in `then` and
  `recoverWith`, and cancellation of a parked wait under GC. Passed.
- Re-verified `modules_concurrency_artifact::generic_job_resumes_after_source_denied_package_loading`
  and `traceback::awaited_failure_reports_the_producer_and_observer_on_their_own_fibers`
  on `64857f51…`; both passed.

## Coordinated G2–G4 cutover

Work continued at `d4be6cac8` on the dirty consolidation candidate. The
starting strict private image had SHA-256
`64857f51b8366bc59d7a1ee4dff85ccd0cdae9cbb228f43db6ddbc253d5326d6`.
The debug CLI and image were saved as `telos-before` and `before.telosc`
under `target/fibers/inspection/diag-cutover/`. The shared image retained
Git blob `e4a772e3ed2006626f98aaf8b6f05a687e03c455`.

### Control and membership

- The forced-collection VM matrix now runs each private transfer twice.
  A returning cleanup resumes the live nonlocal target with its heap value
  or resumes only the owning bilateral probe. An intervening probe and
  ordinary error handler cannot claim the decline. A raising cleanup wins
  in both cases with no displaced occurrence. Controlled exit, fatal faults
  and ordinary guest raises have separate tests.
- Parser expansion keeps the written target, selector span and one or two
  parameter ranges. The checker resolves class, case and group targets,
  checks callback inputs and joins the protected and handler results.
  Bare catch still gives the first parameter its explicit dynamic boundary.
  A second parameter uses the canonical Raised declaration. A handler after
  the root catch requires an explicitly nested try.
- The closure primitive verifies shape before activation. Search uses the
  existing membership relation and preserves the original transfer across
  misses. The handler gets a view of the same occurrence as Raised.current.
  The guest fixture forces collection in group and exact-case handlers and
  again during cleanup.

### Capture and publication

The original typed refinement passed static checks but failed on extraction.
A cold package and its incremental edit both reached the first unwrap after
both calls returned. The VM reported
`compiler-projected and receiver-derived runtime bindings conflict`.
The method body had instantiated the result with Dynamic even when the
caller had selected Int. The checker now fixes the generic method argument
from the zero-argument route and publishes it through ordinary call
specialization. A declared callable type governs a throwing initializer.
An explicitly erased Function uses the dynamic argument. A caller cannot
supply a different success type. The runtime binding check is unchanged.

The class prelude remains available. Universe error classes used at
heterogeneous boundaries have explicit Display and Error evidence. The
value-only bridge checks Raised.witnessed and rethrows an unwitnessed
occurrence. Fiber.try retains the legacy raw result. Fiber.error checks
the terminal value through the existing existential opening. Future
publication writes the outcome and optional occurrence before callbacks.
Plain rejection has no saved occurrence, even after two observers await it.
The extraction caller that expects the original UErr now uses get().

### Generic argument conversion

The first full run on image
`9e9ef097660999c6cf2f9c658cfb4813cf021323fb2b78f31ac92ce199dbebbe`
passed 21 positive and 13 negative errors cases. Concurrency passed 146 of
147 positives. The suite stopped before the negatives. In
`structured_generator`, sites 20 and 23 observed a failure in place of
Closed after a cleanup yielded. A minimal guest probe exposed the actual
failure, `existential dispatch target is not an existential carrier: Obj`.
The close signal passed through `Some(Error(...))`. The generic application
solved the payload type but did not record its witness conversion. The
same discrepancy occurred with explicit Option, inferred Result and an
ordinary generic function. A prepacked Option payload worked.

`apply_generic_callable_in_context` retains the argument span and formal
for known inputs that may need a conversion. After a solved subtype
constraint it materializes that formal and records the ordinary existential
pack or upcast. The generator comparison and the original test expectations
are unchanged. The same probe now observes `Coroutine closed` followed by
Closed after resumption. No new membership rule or runtime identity was
introduced.

### Debug verification for the cutover

The synchronized debug CLI uses the strict private Universe at
`target/fibers/inspection/universe.telosc` with SHA-256
`361db6da180f69b00ea10831eac7d39337d70c443da1974a1ced7895e9017d31`.
Cargo used the pinned nightly, sccache, two build jobs,
a 64 MiB Rust stack and worktree-local target and build directories.
Both Universe artifact variables pointed at the private image.

- Native surface generation and the final `--root . --check` agree on
  607 primitive declarations. The parser `try_` filter passed 3/3.
- `telos-core --lib` passed 36/36 for `vm::control::tests::`,
  `typing::registry::`, `external_interests_`, `observation_identity_`
  and `test_unified_wait_timer_and_worker_and_poll`.
- `capabilities::existential::` passed 28/28 semantic integration tests.
  The new case requires one pack, one upcast and no extra coercion when
  the actual and formal existential are identical.
- The focused generator and `occurrence_any_error` rerun passed 2/2.
  The latter also extracts the message through nested Option and Result.
- The bound-method package in `diag-cutover/final-parity` printed 46
  for the forced cold build, 48 after incrementally editing the result
  from 23 to 24 and 46 after restoration. The CLI reported Cold(Forced),
  Incremental and Restored. Cold and restored package bytes had SHA-256
  `69bc36a27970fcdbdd896143f911bf2acf20c271ac5a440ac9ea5af61b120569`.
- The full `corpus::errors` run passed 21/21 positive and 13/13 negative
  fixtures in 278.22 s. Both capture selectors, exact handlers,
  first-match order, all exits, invalid targets, a trailing clause after
  root catch and known arity refusal passed.
- The full `corpus::concurrency` run passed 147/147 positive and 19/19
  negative fixtures in 1022.07 s. The two focused cases are included in
  these totals. The suspended cleanup entered once across both yields
  with forced collection. All eight occurrence fixtures passed.
- The `core` integration target passed 2/2 in 29.89 s.
  `modules_concurrency_artifact::generic_job_resumes_after_source_denied_package_loading`
  and `modules_package_acceptance::guest_errors_survive_provider_source_removal`
  each check fresh execution with `TELOS_DENY_SOURCE_BOOTSTRAP=1`. The
  latter also exercises both capture selectors on an imported bound
  method and checks the second binder after collection.
- With `CARGO_INCREMENTAL=0`, `telos-cli --test dev` passed 1/1 in 10.04 s
  for `traceback::awaited_failure_reports_the_producer_and_observer_on_their_own_fibers`.

The final logs are in `target/fibers/inspection/diag-cutover/` under
`final-{semantic,lib,generator,errors,concurrency,source,cli,parity}.log`.
`packbuild.log` contains the image hash and isolation probes. The
`accepted-*` logs belong to the earlier run that found the generator
failure. Tests ran serially through Cargo. The four items are
`IMPLEMENTED` and `FOCUSED_TESTED`. No plan amendment or architectural
consultation was required. No release or workspace gate was run.

## Acceptance review

At `d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765` on
`candidate/foundational-consolidation-20261216`, the starting checkout
had 211 status entries, including two staged deletions. The debug run used
`rustc 1.99.0-nightly (af3d95584 2026-07-09)`, sccache, two build jobs
and serial Cargo commands. Both Cargo directories point at this checkout's
`target/`. The previous private pair is preserved in
`target/fibers/inspection/diag-obligations/{telos-before,before.telosc}`.
The logs named below are relative to that directory. The pre-existing
shared artifact retains Git blob `e4a772e3ed2006626f98aaf8b6f05a687e03c455`.

### Handler dependency and syntax

The original strict pair passed the corrupt class-key test, then failed
12 of 20 focused checks (`g2-baseline.log`). A callable containing
`try { () } on MessageError e { () }` alone produced
`semantic update blocked: SuppressedDependency`. Replacing the clause
with a catch-all removed the block. The trait-only name resolver requested
a TraitHeader for an ordinary nominal type. The body query could never
observe that product. Handler shorthand now uses the tracked type lookup,
then inspects the kind before contextual formation of a group existential.
There is no query-driver fallback.

The first attempted rerun rejected the out-of-date producer fingerprint
and was stopped. After rebuilding, all 20 original checks passed. Of three
new checks, declaration diagnostics passed. Two fixture assumptions needed
separate investigation (`g2-paired.log`).

* Removing a witness rejects the throw. The independent unresolved send
  can still compile in Telos. The regression compares cold and edited
  diagnostics, verifies that a send without evidence has no registered
  invocation, and requires both selections on restoration. The final
  version checks loss of handler admission on the same edit. The handler
  observes the exact conformance query without inserting an executable
  conversion at a type expression. It keeps the legacy class route and
  uses the existing testability checks for groups and exact cases.
* Calling `failure.format(text)` directly on `failure: AnyError` reached
  `existential dispatch target is not an existential carrier: Obj` in
  the source consumer. The Error declaration has a Self obligation on
  Display. Its own interface does not inherit that selector. The test
  compares independent Display and Error witnesses of the identical
  receiver. It does not certify behavior of the unresolved direct send.
  No VM fallback or new witness authority was added.

The parser recognizes a continued clause across newlines without
consuming a following ordinary call. It retains the cleanup token and
rejects another clause after cleanup at that clause. The parser cases
assert generic and selector spans, handler parameters, every synthetic
wrapper and the outer tail. The lexical Error test also exercises an
unrelated local group followed by a catch-all.

### Conformance, control and discarded values

The declaration test checks four bad impl sites and two unproved packs.
The plugin package exports a class that inherits its getters, a generic
product with no equality or Debug requirement, a grouping trait and a
generic packer. The consumer checks presentation, identity and group
dispatch through collection. The provider's old class declares both
conformances. A source inventory following direct and indirect inheritance
in `packages/universe/src` found the transitional root and 30 descendants.
All 31 declare Display and ErrorProtocol explicitly.

The direct native-decline fixture retains the reified union, nominal
`Wrong`, selector `f(_)` and slot zero. The package trial uses
`read(_)` at slot zero. The same root-caught TypeError passes through
throw and final-slot send at distinct written offsets with distinct
occurrences and the original payload. The mixed client also rejects a
second settlement, observes a plain rejection and awaits it. The child
runs after both source trees have been removed.

`result.discarded` uses the canonical nominal origin, including exact
cases and aliases. It only adds advice. Non-tail statements and discarded
cleanup results keep their source ranges. The test covers matching,
storage, passing, forwarding, intentional discard, generic and Dynamic
values, nested closures and a same-named local class. The lightweight
semantic session returned `Unknown(DynamicMessageSend)` for the capture
bridge. The strict-image test checks the inner `job.attempt().unwrap`
range with the complete Function surface. A runtime trial verifies that
returning a close failure restores a pending raise, explicitly calling
`get()` displaces it, and both implicit and explicit discard still let
a raised failure escape.

### Review receipts

The review used `target/debug/telos` with
`target/fibers/inspection/universe.telosc` and sibling `state/`. A fresh
build rebuilt 287 modules and reused zero. SHA-256 is
`c27dddb99b6ae9c8986d4c89554e60be33fa7196eb82574a329f33a142510475`.
The semantic dependency refinement reproduced that digest on another
fresh build. Neither native declarations nor the class prelude changed.

| Log | Selector or check | Outcome |
|---|---|---|
| `pair-final.log` | `telos-ast --lib try_handler_` | 5 passed |
| `result-final.log` | `telos-semantic --test semantic integration::result_callbacks::` | 4 passed |
| `focused-second.log` | Witness edits, source removal, shadowing, discarded cleanup and nested capture | 5 passed before adding the handler edit and async client |
| `current-lib.log` | Control, typing registry, reactor interests, observation identity, unified wait and stale class-key rejection | 37 passed |
| `current-g2.log` | Both typed misses, typed throw, lexical shadowing, two discard tests, extended witness edit and source removal | 8 passed |
| `current-extra.log` | Additional conformance, conditional get, legacy and native transfer checks | 6 passed. The first cold package trial failed in the decoder. |
| `current-errors.log` | First errors run after extending extraction | 21 passed, 1 failed. The positive failure prevented the negative group from running. |
| `producer-probe.log` | Witnessed subclass mediation and temporary inspection of the cold and strict method tables | Proxy and strict passed. Cold failed at the same native return boundary. |
| `result-pair.log` | Debug build and fresh private Universe after native construction and Debug lookup changes | 287 rebuilt, 0 reused, same digest |
| `extraction-check.log` | `errors/extraction_and_propagation.telos` | 1 passed, including compact and expanded Debug |
| `mixed-check.log` | `guest_errors_mixed_client_on_cold_universe` and `guest_errors_survive_provider_source_removal` | 2 passed with identical output |

### Cold producer and extraction

The strict package trial alone missed a loss of type information. Running
the same project with the canonical source image and `VM::new_from_source`
failed at the first invalid UTF-8 sequence. The first diagnostic was

```text
checked return boundary for `rawUtf8` expecting `Result<String, Utf8Error>` requires unavailable runtime membership evidence
```

The native method had a declared result. Its value had a case behavior
class distinct from the Result root, with no sum specialization. A
nominal factory's class equality check could not recover that application.
`primitive/error.rs` now roots the payload across acquisition and grounds
the active method's own result template. The producer checks the canonical
sum owner and the selected argument's membership before constructing the
case with the existing specialization registry. This covers the decoder
and both selector producers on both outcomes. No caller expectation,
member spelling or new type authority supplies the application. The VM
membership and return checks are unchanged.

The first extraction test also caught an explicit Debug implementation
being skipped. The note, cause and payload matched, but structural Debug
showed the fixture's private marker. `vm/console_intrinsic.rs` now resolves
a case's Debug witness against its semantic owner. A case class alone
cannot select a conditional, applied, incomplete or exact-case plan. The
test retains the payload, compares both note forms and requires the
opaque token. The CLI reproducer changed from the structural case with
the marker in `extraction-probe.log` to `UnwrapError(payload: <opaque>)`
in `extraction-frozen-check.log`. This evidence covers the wrapper's own
Debug output. General nested reporting and redaction remain G6 work.

`Result<Int, String>.get()` selects no conditional or trait call. The
ordinary gradual send can compile, then fails by message lookup. The
regression checks both selection and execution. Mapping, matching and
unwrapping the returned string remain available. The capture, throw and
extraction sites are separate operations.

### Implementation incident — packed extraction

1. **Identity.** DIAG001.C1.P2, T4/G4, T0249. Telos
   `.worktrees/consolidation-candidate` on
   `candidate/foundational-consolidation-20261216`. Starting and current
   revision `d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765` with local changes.
2. **Escalation trigger.** A generic conformance and executable evidence
   decision crosses layers. The [trait rule](../../../spec/lang/objects/traits.md#existential-trait-types)
   states that `any Tr` conforms to its own trait.
3. **Required invariant.** A packed failure from `attempt()` must propagate
   the identical payload through `get()` as a new occurrence. A plain
   String failure and a Raised value must remain ineligible.
4. **Expected architecture.** Select the constrained member through the
   existing conformance proof and invoke the payload's retained witness.
   The success path must work without inspecting any failure payload.
5. **Observed behavior.** The attempt succeeds as a capture. The next
   send fails before reaching the typed handler.
6. **Minimal reproduction.** Run
   `target/debug/telos dev run docs/implementation/DIAG001-result-error-surface/C1-result-errors/probes/attempt-get.telos`
   with the private pair and environment above. Expect `true`. The CLI
   exited 70 with `× <case> does not understand 'get()'` at line 6.
7. **Relevant code path.** `result.telos` requires `E |= Error`.
   `checker/context.rs::resolve_assumed_trait_target` recognizes a direct
   existential receiver. Conditional applicability and
   `generic_evidence.rs::prove_conformance_with_context` must justify
   the generic use. The assumed branch of
   `typing/runtime_conformance.rs::build_slot_node` requires direct
   authority and an active caller or constructor slot.
8. **Scoped diff.** Added the [reproducer](probes/attempt-get.telos).
   No change to generic proof, the callable contract or slot transport.
9. **Evidence.** `opened.log` records the send and exact source range.
   Concrete `Result<Int, MessageError>` propagates in the mixed client.
   The String negative control proves the absence of an eligible route.
   A temporary lowering inspection (`open-lowering.log`) used the same
   session and site. It found one conditional invocation on
   `attempt.get()` for MessageError and zero for AnyError.
10. **Causal hypothesis.** A receiver's existential dispatch selection does
    not itself supply a generic witness for an enclosing applied type.
11. **Alternatives.** The lowering comparison rules out loss of a selected
    invocation in the VM as the first cause. An unconditional method
    with a Dynamic check violates D3.
12. **Attempts.** No serious generic correction. A disposable Slot example
    confirmed that adding a second same-selector member with an equality
    constraint conflicts with the generic member (`impl.member.conflict`,
    `eqprobe.log`). The [impl rules](../../../spec/lang/objects/impl.md#overlap-and-coherence)
    preclude competing definitions. No workaround was applied.
13. **Authority limit.** Choosing how to eliminate an existential inside a
    generic method changes the semantic and runtime evidence contract.
    No fabricated conformance, new selector privilege or payload scan is
    permitted.
14. **Decision requested.** Confirm the generic evidence representation
    for an existential satisfying its own bound, including how a generic
    requirement should dispatch on the packed receiver and how to handle
    `Ok` without a carrier. Record the decision and any plan amendment
    before resuming this slice.

### Implementation incident — extraction caret

1. **Identity.** DIAG001.C1.P2, T4/G4, T0249. Same Telos checkout,
   branch and revision as the packed extraction incident.
2. **Escalation trigger.** The original symptom survived one serious
   corrective attempt. The location slice is stopped for consultation.
3. **Required invariant.** Keep the producer and occurrence intact. Use
   the user's checked extraction range for the primary label only. A
   same-named method receives no privilege.
4. **Expected architecture.** Select using exact helper identity and a
   retained caller range. Fall back to the true origin when unavailable.
   See the [reporting decision](../../../workflow/plans/universe/errors/reporting.md).
5. **Observed behavior.** The frame list shows `outcome.unwrap` on line
   2, then `in unwrap`. The snippet still starts at
   `╭─[universe:result.telos:1:1]` and shows an empty line.
6. **Minimal reproduction.** Run the
   `traceback::extraction_caret_uses_the_checked_helper_caller_and_preserves_the_producer`
   dev test in telos-cli with incremental compilation disabled. The first
   sample creates a String failure and calls `outcome.unwrap`.
7. **Relevant code path.** `vm/api.rs::capture_guest_raise` captures the
   frame suffix and immutable origin. `diagnostics/traceback.rs` chooses
   the human caret. The producer/observer JSON test still passes.
8. **Scoped diff.** `RaiseSite` can hold an optional symbolic caller
   frame. `extraction_caller` checks the executing closure, owning module,
   stable callable and retained range. The renderer requires available
   source coordinates. No payload or witness is added to this label.
9. **Evidence.** `call-before.log` and `gates-cli.log` show the same
   misplaced caret. `meta.log` confirms the ordinary sum members and
   detached conditional get are bound to Result and Option declarations.
   The second fresh build in `site-pair.log` rebuilt 287 modules and
   reused zero with the same private digest.
10. **Causal hypothesis.** Recovering the exact selected identity from
    a closure during unwind may be insufficient for the executed method.
    The method-table observation alone does not prove activation identity.
11. **Alternatives.** A missing or empty captured range or unresolved
    caller source could also select the fallback. Distinguish these before
    any further correction.
12. **Attempt.** The optional caller label was expected to move the
    snippet while retaining the helper frame. The first assertion on the
    snippet failed. Option, concrete get and same-spelled user samples
    were not reached by this run.
13. **Authority limit.** The debugging budget forbids another attempt
    on this symptom without consultation. Carrying more provenance at
    entry also touches the VM call-frame contract.
14. **Decision requested.** May method entry retain the validated
    extraction identity and caller range for diagnostic use? Keep the
    existing frame limit, GC discipline and original producer in either
    design. Record guidance before resuming.

### Review gates

The final coordinated run used the same SHA-256
`c27dddb99b6ae9c8986d4c89554e60be33fa7196eb82574a329f33a142510475`
from `site-pair.log`. It preserved the prelude, the existing native
signatures and strict private admission. The previous native surface
check covered 607 declarations. No catalog change required regeneration.

| Log | Tests and observations | Result |
|---|---|---|
| `gates-lib.log` | Control, typing registry, external interests, weak observation identity, unified wait and stale class key | 37/37 |
| `gates-core.log` | Checked throw, both typed misses, conformance controls, witness edits, discarded inside capture, missing String get, legacy raise, cold and source-denied packages | 30/30 |
| `gates-core.log` | Source-denied generic job and guest errors, included above | 2/2 |
| `gates-errors.log` | Full `corpus::errors`, including same-base misses, extraction, capture, cleanup, typed handlers and rejection fixtures | 23/23 positive, 15/15 negative |
| `gates-concurrency.log` | Full `corpus::concurrency`, including eight occurrence drivers | 147/147 positive, 19/19 negative |
| `gates-cli.log` | CLI dev traceback with `CARGO_INCREMENTAL=0` | Awaited producer/observer 1/1, additional extraction location 0/1 |
| `facts-checked.log` | Strengthened throw/send exit assertion and a new binder and return-join test | 2/2 |
| `gates-export.log` | `exact_error_handlers_agree_across_a_provider_export_edit`, including fresh-process execution without sources | 1/1 |

The project fixture checks both normal-return lists are empty for the
selected send and throw. The handler analysis compares four inferred
normal return types with the Int input. An exact ErrResult payload keeps
its labelled selector and the occurrence parameters have the canonical
Raised declaration. The initial inline harness rejected an import with
`ReplImportRequiresProjectContext`. The project fixture supplies the real
import context. This rechecks one existing test, so these counts must not
be summed as distinct cases.

The same-base test constructs a labelled Miss, packs it, misses the
positional selector and checks both callback arguments on the labelled
selector. `case-exports.log` shows the two-module local and imported
handlers both producing 1, export withdrawal being rejected before
publication, restoration producing 1 and 1, and byte parity with a
forced cold image. The separate `@private` edit failed with
`name.unresolved` and `associated.member.inaccessible` before testing
a handler (`case-visibility-selected.log`). Construction visibility is
distinct from name visibility. Keep T0246 open for independent proof
and import evidence.

The result is `PARTIAL` and `FOCUSED_TESTED`. Seven tickets moved to
closed. T0243, T0244, T0246, T0249 and T0252 remain open. Capture and
concrete extraction passed as separate operations. T0252 requires the
composed D3 check as well. No release verification, staging, commit or
push was performed. Both incidents are pending guidance. No amendment
has been made to the plan.

## Approved continuation

The user approved the two T0249 incident decisions and the separate T2
amendment for a checked route on an exposed capability. The original
incidents above describe the inputs to this work.

### Packed generic evidence and extraction sites

For the exact existential and its own trait, semantic conformance planning
can now supply a packed requirement. A generic environment transports its
checked view and slot until the receiver is available. The VM opens that
receiver with the same dispatcher as a direct existential send. A
forwarded recipe owns no payload, fabricated method or global
registration. The one-hop Self prerequisite uses the checked header
layout after the direct slots of the retained view. For example, Error's
Display requirement stays private to that view. It does not become a new
exposed trait. The generic PluginReport provider also needs the implementation
parameter bindings of that prerequisite. The existing metadata exporter
supplies those bindings.

The original [attempt probe](probes/attempt-get.telos) printed `true`
with exit 0. A second, unrelated trait passed with different witnesses
on two receivers through the same generic helper. The negative controls
retained ordinary missing-message behavior for String and Raised.

Method entry keeps the checked declaration and caller range for canonical
Result and Option helpers. Captured failures retain a symbolic caller
within the existing frame budget. The live uncaught path uses the same
selection rule even before a traceback exists. Producer frames and
occurrence identity remain intact. The original root probe exited 70,
retained the unwrap and native frames and marked the caller's
`outcome.unwrap` at line 2, column 1.

### Handler and visibility evidence

The membership classifier previously validated a handler target and
discarded the result. It now records the existing runtime test on the
checked type-form expression, after checking conformance. An exact case
keeps its own selector even when the enclosing sum supplies the witness.
The direct and sugar binder and recovery test passed. A two-parameter
Failure with only one type argument produced both
`type-test.invalid-target-kind` and
`type.annotation.unsaturated_constructor` before the protected print.
The fully applied control entered the body.

Visibility is tested by withdrawing the export of the enclosing sum.
The client that names the case must fail to link. A second client can
still call the provider's local handler with the owner hidden. Restoration
must agree with a fresh compilation. The rejected `@private` experiment
above does not establish private case-name semantics. The existing
variant flag controls construction.

### Exposed route decision

Before amendment, an inferred proxy of MessageError missed `raise()`
and rejected `throw`. An explicit structural promise of the spelling
alone failed target coverage. The transitional Error class proxy exercised
a Dynamic route and could not certify the final trait default. Borrowing
the target's witness would bypass interception and contradict
PROXY-NOT-TARGET-NOMINAL. The approved T2 decision keeps the checked
final route with the exposed capability. A transformed surface returning
`Pair<Never>` retained that normal result and rejected `throw` in the
focused checker test. Alias renaming, removing the generic Error bound
and restoring it agreed with cold analysis.

### Executable compatibility

Executable schema 52 carries the packed requirement tag and the final
proxy route. Existing proxy delivery tags retain their earlier bytes.
The bytecode ABI remains 23. Admission compares the retained requirement
and slot with the checked view and the proxy route with the checked
creating call. No change to the native declarations is required.

### Discriminating checks

* The initial mediated send and throw each printed `true` and `1`.
  Comparing both in one client showed that both origins named
  `inv.proceed()` at offset 895. The final route now retains a symbolic
  record of the initiating operation. Only a raise escaping that selected
  target uses the record. The two origins then matched the written send
  and throw at offsets 1129 and 1181. The counter reached one and two.
  The Dynamic rejection left it at two.
* A block containing a bottom intrinsic can be created with an empty
  top-level stack. The mixed client exposed an out-of-bounds read at
  closure creation. The VM now uses its existing
  `intrinsic_member_context` for this path too. The fixture retained
  its unreachable assertions. The cold client passed.
* A visibility control keeps Failure private and exports separate exact
  aliases for `Miss(_)` and `Miss(named: _)`. Packing the labelled case
  directly produced `packed header witness: SourceMismatch`. Passing the
  sum to an otherwise identical function succeeded. Semantic conformance
  resolution selects the sum's implementation for a case. Projection now
  builds the header from that proof's exact target while retaining the
  original case identity. With direct construction restored, the local
  and imported handlers both returned 1. Withdrawing only PublicMiss
  produced `module.link.failed` on its import. The provider still matched
  locally and OtherMiss missed, selecting the fallback.
* In package validation, local expression and lexical ownership come
  from the current generation. Imported conformance and trait surface
  authority come from the authenticated prefix ending at that generation.
  A package alone lacked the imported final method. Rechecking the
  route and nested packed slots against the same prefix avoids admitting
  either later dependents or host source as proof.
* A separate exploratory control forwarded a generic E bounded by Error
  to a function requiring Display. Both concrete and packed callers
  reached the same static diagnostic about no transported runtime slot
  for the assumption. A direct format send on E also missed for both.
  These controls do not authorize an inherited Display selector or an
  additional public existential view. They are outside the two approved
  generic extraction cases.

### Legacy route regression and final pair

The first integration selection passed 32/33. The sole failure was
`a_proxy_of_a_transitional_error_mediates_its_raise_once`, with
`duplicate final route on the proxy surface`. Refused already inherited
the old class member and also implemented the new trait. The checked
creator now consults ordinary nominal dispatch before selecting a detached
default. The existing class route retains its declared result. Later
gates were held until the corrected CLI and private image were rebuilt.

The discriminating selection passed 2/2 on the corrected pair. It ran the
original legacy proxy and `guest_errors_survive_provider_source_removal`.
The latter exercised the same TypeError from the read(_) miss through
both mediated forms and a rejected Dynamic throw. Admission rejected the
altered packed slot, erased final route and downgraded schema for their
individual reasons. The intact package ran in the source-denied child.
Decoded operation and handler facts matched the source observations.
The producer and consumer copies were both absent in that process.

The retained implementation uses debug mode, sccache and the private
image at `target/fibers/inspection/universe.telosc`. Concurrent edits
to concurrency documentation changed the source digest during earlier
builds. Strict admission detected the mismatch. The final pair used a
verbatim copy of the live source at
`target/fibers/inspection/diag-approved/route-src`. The final image SHA-256
is `ca89470cbf9b2630e1321418715477a7c4bf67c424d3daf98bb6d0a61c22fcd7`.

### Final coordinated verification

The coordinated G2–G4 scope is `IMPLEMENTED` and `FOCUSED_TESTED`
on candidate `d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765` plus working
changes. P2 remains active. The private build used the pinned nightly
and serial Cargo commands with sccache. No native declarations changed.

Debug CLI and strict private Universe at
`ca89470cbf9b2630e1321418715477a7c4bf67c424d3daf98bb6d0a61c22fcd7`.
The 50 library tests and 33 core integration tests passed. The focused
proxy and source-denied package selection passed 2/2, with the legacy
proxy also in the 33. The errors corpus passed 23 positive and 16
negative cases. Concurrency passed 147 positive and 19 negative cases.
Both CLI traceback tests and the provider visibility test passed with
`CARGO_INCREMENTAL=0`.

The logs below are local to `target/fibers/inspection/diag-approved/`.
The two Rust selections overlap on one legacy proxy test. The corpus
counts are fixture counts within two Rust harness tests.

| Receipt | Selection and result |
|---|---|
| `final-pair.log` | Forced cold private build, packed probe true and exit 0, uncaught caller caret exit 70 |
| `final-mediation.log` | Both payload identities, offsets 1129 and 1181, one interception each, no proxy membership |
| `final-case-proof.log` | Direct exact constructor with a hidden sum and two exported case aliases, local and imported match |
| `gates-denied.log` | 2/2, inherited class proxy and guest errors after provider and consumer source removal |
| `gates-lib.log` | 50/50, control, registry, conformance environments, external interests, weak observation identity, unified wait and corrupt registration |
| `gates-core.log` | 33/33, checked throws, typed misses, semantic operations, invalidation, independent packed receivers, discard, cold client and source-denied generic job |
| `gates-trace.log` | 2/2, extraction sites including an unrelated same-name method, awaited producer and observer |
| `gates-export.log` | 1/1, owner withdrawal, two independent exact aliases, labelled withdrawal, sibling miss, restoration and fresh parity |
| `gates-errors.log` | 23/23 positive and 16/16 negative, including partial specialization, capture, typed handlers, control, ensure and first match |
| `gates-concurrency.log` | 147/147 positive and 19/19 negative, including occurrence_async_winners |
| `inventory.log` | 31/31 transitional classes have explicit Display and Error, including the root |
| `live-final.log` | Strict packed probe with the source override unset, true and exit 0. Live Universe and build copy agreed byte for byte. The shared artifact retained blob `e4a772e3ed2006626f98aaf8b6f05a687e03c455` |

The earlier failed serial driver was stopped after its first integration
selection. These are the completed corrected runs. No workspace or
release certification was performed.

## G5 error recipes

The 2027-01-01 continuation started at
`d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765` with local changes from the
coordinated cutover. All commands used the pinned debug toolchain, serial
Cargo with sccache and the candidate-local target. The shared Universe
artifact was excluded. No G8 conversion or postfix propagation is enabled.

### T0253

The draft attribute declaration now lives in the production diagnostic
package. Both parser paths retain the written argument-list span. Only the
resolved attribute enters the deferred route. The label, constructor and
exact case checks precede publication. Source layout supplies product
component IDs and exact variant field IDs. Interpolation uses the parser's
synthetic getter and addition markers. An authored addition, invocation
or path cannot become a template. The existing formatter checker checks
generated bodies and authored spans receive its diagnostics.

* `cargo test -p telos-ast --test integration attribute_syntax::` passed 47/47.
* `cargo test -p telos-semantic --test semantic capabilities::error_recipes:: -- --nocapture --test-threads=1`
  passed 2/2. The first run exposed a diagnostic covering the colon after
  an unknown or repeated label. Restricting the range to the authored name
  resolved that assertion. The expanded selection covers spreads, invalid
  causes, static codes, a local ordinary attribute, aliased imports,
  overloaded cases, field navigation and absence of partial witnesses.
* Strict CLI probes printed `got 0x0000002a`, `Some(E_BAD)` and
  `Some(use 42)`. A second client reached the same hexadecimal description
  through the forwarded error and the immediate cause. Its HTTP wrapper
  with no underlying value returned `None`.

### T0254 conditional header diagnosis

Both a handwritten and a generated generic wrapper reached method entry
with a fully applied receiver. The original failure was
`` method activation: no loaded module proves the header obligations of `message` ``.
The loaded defining snapshot reported `IncompletePrerequisiteCensus`.
The exact-only materializer discarded a conditional proof's premises by
taking its inner head. It now declines derived evidence so entry planning
retains the entire proof through the existing evidenced route. The exact
prerequisite validation and the packed receiver contract remain unchanged.

The semantic `header_witness` selection passed 3/3. With a rebuilt
compiler and private Universe, the original method entry failure disappeared
for both the handwritten and generated wrappers. This check only establishes
admission to the method. It does not establish correct dispatch.

### T0254 dispatch incident

`telos-core/tests/fixtures/modules/error_recipe_examples/conditional.telos`
binds `Spanned<T,E>` where T implements Display and E implements Error.
The required output is three copies of `at 7` followed by `bad byte 0x2a`.
On the generated example direct and generic calls printed empty lines. The
erased message was correct, then the immediate cause failed with

```text
dynamic send: conformance constraint for `Error` was not satisfied (Blocked(UnknownType(InferenceBlocked)))
```

A handwritten control using `Wrapped<String,MessageError>` reproduced
the generic and erased failure without recipe generation. The test was
split to let the remaining scenarios run independently while preserving
all four assertions on the conditional wrapper.

In `project_existential_evidence_for_subject` checked header prerequisites
use the checked conformance projection, but selected methods on the exact
branch are emitted as plain selections. A conditional implementation of
`cause` needs its own substitutions and premises at entry. Separately,
`materialize_trait_environment_with_ground_bindings_against_in_world`
overlays implementation antecedent slots on the default entry layout.
The hypothesis is that Display of the type parameter can occupy the
position reserved for Display of Self. The discriminating checks are the
direct, generic and erased messages and typed immediate cause on both
implementations. The T0249 packed receiver amendment alone does not settle
this additional cross-layer question. The user approved separate checked environments for implementations
and trait defaults across all three paths on 2027-01-01.

The separate `conditional_manual.telos` control has no diagnostic
attribute import. This smaller module uses an Int offset and MessageError
without the binary sum. Its strict CLI run stopped in lowering, status 65.

```text
Compile error: io error: lowering projection error in synthetic#1:<root>: generic evidence layout error: conformance proof type Int has no runtime metadata root
```

`conformance_type_bindings` needs the parameter bindings of the checked
prerequisite. `collect_checked_existential_roots` includes the checked
target but excludes ordinary packs. Check root collection for the same
proof when addressing the conditional dispatch incident. Keep both
controls. Do not supply an unrelated Int field to make the metadata
appear.

### T0255 portable recipes

ATTRIBUTES schema 3 carries recipes. Empty tables retain the existing
schema choice. The decoder checks segment limits and the semantic
importer resolves declaration and conformance identities, case and field
coordinates, shapes, selectors and ranges before publication. Public
descriptions expose anonymous placeholders. Host descriptions allow
literal and public Int segments with supported formatting. An unavailable
message requires a public identity fallback. Host sink integration belongs
to G6. Neither view grants access to guest methods or source excerpts.

The first exploratory core filter was interrupted after it selected an
existing trait module under the wrong name and failed strict freshness.
The corrected registration selects the actual recipe tests. The initial
incremental test passed, including help output, witness fingerprint and
warm/cold diagnostic parity. The first package harness used the partial
source analyzer and could not resolve `print`. The test now follows the
G4 strict `ProgramCompiler::compile_entry_selection` path.

The next strict run matched the source output. The provider rejected an
out-of-range component, duplicate case, Display head substituted for
Error, and excess segment count. With provider source removed the client
compiled, and after both source trees were deleted the child produced
the same bytes. Its subsequent public lookup returned no case. The
importer initializes empty module query products. The public view now
derives export eligibility from the validated module world at import
and from the linked interface in source analysis. No portable recipe
can assert its own public visibility.

The expanded edit test passed. It checks documentation and executable
help together, compares the witness fingerprint, rejects changed field,
cause, hole, import and missing attribute against cold analysis, and
restores the original after each edit. The semantic selection passed 2/2
including public, private and unsupported-scalar projections. The schema
envelope test initially used 3 as its unsupported version. Its negative
control now uses the first version beyond schema 3.

### Conditional implementation and default environments

The first strict pair after the amendment produced the three expected
`at 7` lines in both wrapper programs. The handwritten product control
completed. With an exact sum case, `cause` entered its method and reported
`` method activation: header witness entry planning failed for `cause`: UnresolvedSource ``.
Crossing the two inner errors reproduced this distinction in both
directions. The handwritten wrapper failed with the exact case and the
generated wrapper completed with MessageError.

The selected implementation needs its own header suffix beyond its direct
bounds. The semantic planner supplies the prerequisite on the enclosing sum.
The payload and implementation argument retain the exact case. The first
attempt to also store open forwarded header coordinates in nested recipes
was rejected when building the private Universe.

```text
semantic pool 479 forwarded conformance slot row 0 is inconsistent with P7 authority: slot 3 is outside the proven caller conformance environment
```

The executable verifier authenticates caller header coordinates against
a consuming top-level call. A nested recipe has direct caller authority
only. It keeps the direct forwarded binding and uses checked method entry
for the corresponding open header. Closed prerequisites carry the
selected proof in the implementation's own suffix. The verifier and its
caller bounds are unchanged.

### Focused G5 verification

The paired debug CLI built all 288 private Universe modules with strict
loading and image SHA-256
`99fb02d0cfe6d6bb95e074c651ba62f1ba77d93ba1fa769bd1cdced194d94521`.
Both standalone wrapper controls printed three copies of `at 7` and
`bad byte 0x2a` and exited 0. The five-domain client uses normal
`:?` interpolation for explicit Debug. Its earlier draft attempted
the unavailable `toDebug` getter. The exact output now includes the
redaction token and excludes the sentinel.

The focused semantic selection passed 5/5, including selected
implementation callables and defaults, hole references, rejection
without publication, visibility and the header witness controls. The
attribute section codec and nested caller bounds passed 1/1 each.
The combined core selection passed 7/9. The four recipe language tests,
existing Self header, independent packed receivers and G4 source-denied
guest-error client passed. Two results need separate treatment.

* The unrelated generic Scalable test failed at `Caller()` before
  dispatch. Both body-only classes also lack explicit constructors at
  the starting revision. The [class rule](../../../spec/lang/objects/classes.md#no-implicit-default-constructor)
  rules out an implicit constructor. A temporary client changing only
  the two primary headers and printing the result returned `12`.
  The existing test is unchanged and still fails.
* Extending the package test to an imported conditional wrapper produced
  all three correct messages in the fresh child. The new `packed.cause`
  check then encountered a runtime binding conflict. The source run and
  provider corruption checks had succeeded before this failure.

### Source-denied conditional cause

A concurrent change to Universe `concurrency/fiber.telos` invalidated the
earlier source digest during the investigation. The strict refusal preceded
the test. Rebuilding the private pair picked up the live sources. The
shared artifact remained untouched.

The child reached `Spanned.cause` and attempted to read `self.inner`.
Exported template, host scalar and private visibility checks succeeded.
The recorded receiver held Int and WireError. The projected packed method
interpreted consumer-local nodes 22 and 8 in metadata pool 0 instead of
pool 2, yielding MutablePropertyTarget and a DeclarationInvocation parameter.
The binding conflict was a correct rejection. The existing module installer
relocated ordinary call environments and checked existential targets but
did not traverse selected methods in ordinary existential packs.

The same recursive conformance-slot remapper now visits each populated
view, including nested sibling bindings and union alternatives, before
capture. Stable IDs, runtime type equivalence, caller checks and binding
merge policy are unchanged. The temporary instrumentation was removed.

### G5 closure

The final forced cold debug build rebuilt 288 modules with the pinned
nightly and sccache. The private Universe SHA-256 was
`c5c86f401dd389282078db97b8f4b527b12adfba9287bd3c0b3ee30ab8d02343`.
The G5 run used `target/fibers/inspection/diag-g5` for the following logs.

| Log | Selected checks | Result |
|---|---|---|
| `syntax.log` | Attribute syntax, delimiters and structure | 47/47 |
| `sem-final.log` | Two recipe tests and three header proof controls | 5/5 |
| `codec-2.log` | Attribute envelope and deterministic round trip | 1/1 |
| `forward-guard.log` | Nested caller authority | 1/1 |
| `package-pair.log` | Private build and metadata pool relocation for packed methods and nested siblings | 1/1 |
| `package-final.log` | Fresh-process package execution without sources and four negative imports | 1/1 |
| `g5-gates.log` | Four recipe language tests, Self header, independent packed receivers and G4 guest-error package without sources | 7/7 |
| `legacy-attributes.log` | Schema 1 wire layout, schema 2 open tuple admission and nested surface compatibility | 3/3 |

The source client and the fresh child agreed on all 14 output lines.
The child checked the public case and code, anonymous documentation
placeholders, host Int coordinates and absence of a public local recipe.
The conditional case retained its immediate WireError through erased
`cause`. Damaging the component, case, witness or segment count blocked
provider loading before consumer construction.

The separate Scalable failure in `focused-final.log` is classified D.
The test calls body-only classes without declared constructors and fails
before the relevant trait call. The constructor control in `scalable.log`
is diagnostic evidence only. The fixture remains unchanged.

G5 is `IMPLEMENTED` and `FOCUSED_TESTED`. T0253, T0254 and T0255 are
closed. The queue check found 44 distinct ticket codes, 17 closed and
27 planned, with no unresolved file links. P2 remains `PARTIAL` and
`FOCUSED_TESTED`. No workspace or release certification was run.
The [G6 handoff](DIAG001.C1.P2-handoff.md#g5-handoff-to-g6) starts at T0256.
