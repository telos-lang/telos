---
ticket_code: T0249
status: closed
priority: P0
work_unit: T4
gate: G4
decisions: [D1, D2, D3, D7]
depends_on: [T0248]
---

# Separate propagation through get from wrong-case extraction

Closed · P0 · [T4](../../plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries) · [G4](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D3, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Execute handlers and cleanup](universe.errors.control.md).

## Scope

Keep Result unconstrained while making it possible to choose whether a failed extraction asserts an invariant or propagates the domain failure.

## Implementation

1. Introduce `get()` only with Error evidence, including opened existentials. Migrate intentional propagation sites such as range assignment and generator shuffle before changing `unwrap`.
2. Implement EmptyOption, ErrResult and OkResult with the original payload and optional note. Expose a cause only for a qualifying failure. Preserve the user's extraction call site through the checked helper identity.
3. Keep `unwrap` and `unwrapErr` getters, lazy `okOrElse` and the existing combinator, transpose and validation contracts. Check the old unqualified alias and the qualified Error variant separately.

## Acceptance criteria

- [x] `Result<Int, String>` still maps, matches and returns its original failure. `get()` is unavailable there. Wrong-case extraction yields the correct UnwrapError case without requiring Debug.
- [x] A witnessed failure through `get()` preserves its domain type. `expect` keeps its note and payload. No payload secret appears in the default summary or Debug.
- [x] Success and absence exercise the correct callbacks exactly once or zero times. A user-defined method with the same spelling gets no extraction-site privilege.

## Verification

Register `extractionAndPropagationAreDifferentOperations` and negative member-resolution fixtures. Compare all wrong-case payloads through a typed catch and a packed value. Check documented propagating callers and a successful path with counters.

## References

- Telos source · [`result.telos`](../../plans/universe/errors/source/universe/src/result.telos) · [`option.telos`](../../plans/universe/errors/source/universe/src/option.telos) · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`collection/list.telos`](../../plans/universe/errors/source/universe/src/collection/list.telos) · [`random/generator.telos`](../../plans/universe/errors/source/universe/src/random/generator.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`extractionAndPropagationAreDifferentOperations`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L59)
- Rust reference · [`flow.rs · Proof`](../../plans/universe/errors/source/rust/src/flow.rs#L7) · [`control.rs · primary_location`](../../plans/universe/errors/source/rust/src/control.rs#L96) · [`runtime.rs · misses_preserve_identity_and_only_an_outer_handler_sees_the_new_raise`](../../plans/universe/errors/source/rust/tests/runtime.rs#L72)
- Integration points · [`packages/universe/src/result.telos`](../../../../packages/universe/src/result.telos) · [`packages/universe/src/option.telos`](../../../../packages/universe/src/option.telos) · [`packages/universe/src/collection/list.telos`](../../../../packages/universe/src/collection/list.telos) · [`packages/universe/src/random/generator.telos`](../../../../packages/universe/src/random/generator.telos) · [`telos-core/src/primitive/option.rs`](../../../../telos-core/src/primitive/option.rs) · [`telos-semantic/src/checker/expression.rs`](../../../../telos-semantic/src/checker/expression.rs)
- Design and evidence · [result and option](../../plans/universe/errors/handling.md#result-and-option) · [a deliberate bridge in each direction](../../plans/universe/errors/handling.md#a-deliberate-bridge-in-each-direction)

## Acceptance review

The cold and strict clients and a source-denied child exercise both
a successful Result<Int, AnyError> with no failure and repeated propagation
of the same PluginFailure across collection. Each propagation creates a
fresh occurrence. The original attempt probe preserves MessageError
identity. A second trait exercises two independent packed witnesses.
Neither String nor Raised acquires the conditional member.

The extraction driver checks notes, identity, cause, zero or one
fallback invocation and compact and expanded Debug. Both wrong Result
cases retain the private marker for matching and omit it from public
summaries. The CLI covers canonical Result and Option callers and an
ordinary same-named method. Producer frames remain in the traceback.

See the [implementation and focused verification](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#approved-continuation).
