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
