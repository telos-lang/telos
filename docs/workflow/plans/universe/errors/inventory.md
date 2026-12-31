# Source inventory

This is a review queue for the [migration map](migration.md), captured from the [working tree](current-state.md). The G1 scan at `201284b75` with the working changes on 2026-12-30 covered 271 Telos source files in `packages/universe/src`, including hidden module files, and 32 under its tests. Following class parents from `Error` found **31 descendants**. A separate declaration review found five existing data errors.

## Reading the counts

Counts are lexical occurrences. A dot means zero. The scan skips full-line `//` comments. Strings, inline comments, declarations and method names can match. A row with no count still mentions an error identity. Treat these as review leads and re-resolve all edits by semantic identity. A count of zero does not prove an API is unused.

| Column | Search expression | Interpretation |
|---|---|---|
| Throw | `\bthrow\b` | Throw keyword |
| Raise | `\.raise\(\)` | Direct raise call |
| Bare | `(?<![\w:])Error\(` | Unqualified Error call shape, including case declarations and patterns |
| Broad | `\bResult<[^\n]*?, Error>` | Single-line Result carrying the bare class name, including nested annotations |
| Case | `\bResult::Error\b` | Qualified failure variant, which stays valid |
| Control | `\b(?:try\s*\{\|catch\s+\w+\|on\s+\w+\s+\w+\s*\{\|ensure\s*\{)\|\.(?:on\|ensure\|attempt)\(` | Handler, cleanup or attempt shapes, including unrelated selectors |

## Universe source

| File | Throw | Raise | Bare | Broad | Case | Control |
|---|---:|---:|---:|---:|---:|---:|
| [.telos](../../../../../packages/universe/src/.telos) | · | · | · | · | · | · |
| [attribute.telos](../../../../../packages/universe/src/attribute.telos) | 11 | · | 11 | · | · | · |
| [behavior.telos](../../../../../packages/universe/src/behavior.telos) | · | · | · | · | · | · |
| [bool.telos](../../../../../packages/universe/src/bool.telos) | · | · | · | · | 1 | · |
| [callable/function.telos](../../../../../packages/universe/src/callable/function.telos) | · | · | · | 3 | · | 1 |
| [collection/algorithms/ordering_core.telos](../../../../../packages/universe/src/collection/algorithms/ordering_core.telos) | 3 | · | 3 | · | · | · |
| [collection/algorithms/reorder.telos](../../../../../packages/universe/src/collection/algorithms/reorder.telos) | 1 | · | · | · | · | · |
| [collection/array.telos](../../../../../packages/universe/src/collection/array.telos) | 3 | 1 | · | · | · | · |
| [collection/binary_heap.telos](../../../../../packages/universe/src/collection/binary_heap.telos) | 1 | · | 1 | · | · | · |
| [collection/bitset.telos](../../../../../packages/universe/src/collection/bitset.telos) | 1 | · | · | · | · | · |
| [collection/btree_map.telos](../../../../../packages/universe/src/collection/btree_map.telos) | 24 | · | 22 | · | · | · |
| [collection/btree_order.telos](../../../../../packages/universe/src/collection/btree_order.telos) | 1 | · | 1 | · | · | · |
| [collection/buffer.telos](../../../../../packages/universe/src/collection/buffer.telos) | · | 1 | 1 | 1 | 1 | · |
| [collection/bytes.telos](../../../../../packages/universe/src/collection/bytes.telos) | 46 | 1 | · | 7 | · | 12 |
| [collection/deque.telos](../../../../../packages/universe/src/collection/deque.telos) | 3 | · | 1 | · | · | · |
| [collection/disjoint_set.telos](../../../../../packages/universe/src/collection/disjoint_set.telos) | 1 | · | 1 | · | · | 4 |
| [collection/heap_core.telos](../../../../../packages/universe/src/collection/heap_core.telos) | 2 | · | 2 | · | · | 8 |
| [collection/indexed_dict.telos](../../../../../packages/universe/src/collection/indexed_dict.telos) | · | 2 | · | 4 | 6 | · |
| [collection/interval.telos](../../../../../packages/universe/src/collection/interval.telos) | · | 1 | · | · | · | · |
| [collection/list.telos](../../../../../packages/universe/src/collection/list.telos) | 3 | 2 | · | 9 | 7 | · |
| [collection/map.telos](../../../../../packages/universe/src/collection/map.telos) | 1 | · | · | · | · | · |
| [collection/multi_map.telos](../../../../../packages/universe/src/collection/multi_map.telos) | 2 | · | 2 | · | · | 6 |
| [collection/mutable_map.telos](../../../../../packages/universe/src/collection/mutable_map.telos) | 1 | · | · | · | · | · |
| [collection/ordered_interval_algebra.telos](../../../../../packages/universe/src/collection/ordered_interval_algebra.telos) | 1 | · | · | · | · | · |
| [collection/ordered_set.telos](../../../../../packages/universe/src/collection/ordered_set.telos) | · | 1 | · | 4 | 8 | · |
| [collection/persistent_vector.telos](../../../../../packages/universe/src/collection/persistent_vector.telos) | 26 | · | 23 | · | · | · |
| [collection/priority_queue.telos](../../../../../packages/universe/src/collection/priority_queue.telos) | 1 | · | 1 | · | · | · |
| [collection/range.telos](../../../../../packages/universe/src/collection/range.telos) | 9 | · | 5 | · | 2 | · |
| [collection/range_map.telos](../../../../../packages/universe/src/collection/range_map.telos) | · | 8 | · | · | · | · |
| [collection/ring_buffer.telos](../../../../../packages/universe/src/collection/ring_buffer.telos) | 6 | · | 6 | 5 | 5 | · |
| [collection/slice.telos](../../../../../packages/universe/src/collection/slice.telos) | · | 1 | · | · | · | · |
| [collection/stack.telos](../../../../../packages/universe/src/collection/stack.telos) | 1 | · | 1 | · | · | · |
| [collection/string_prefix_map.telos](../../../../../packages/universe/src/collection/string_prefix_map.telos) | 1 | · | · | · | · | · |
| [collection/vector.telos](../../../../../packages/universe/src/collection/vector.telos) | 1 | 1 | · | · | · | · |
| [concurrency/backoff.telos](../../../../../packages/universe/src/concurrency/backoff.telos) | 4 | · | · | · | · | · |
| [concurrency/completion_source.telos](../../../../../packages/universe/src/concurrency/completion_source.telos) | · | · | · | 2 | 1 | · |
| [concurrency/fiber.telos](../../../../../packages/universe/src/concurrency/fiber.telos) | · | · | · | · | · | · |
| [concurrency/future.telos](../../../../../packages/universe/src/concurrency/future.telos) | 3 | 4 | 4 | 14 | 9 | 2 |
| [crypto/sha1.telos](../../../../../packages/universe/src/crypto/sha1.telos) | 1 | · | · | · | · | · |
| [diagnostic/.telos](../../../../../packages/universe/src/diagnostic/.telos) | · | · | · | · | · | · |
| [diagnostic/argument.telos](../../../../../packages/universe/src/diagnostic/argument.telos) | · | · | · | · | · | · |
| [diagnostic/contracts.telos](../../../../../packages/universe/src/diagnostic/contracts.telos) | · | · | · | · | · | · |
| [diagnostic/error.telos](../../../../../packages/universe/src/diagnostic/error.telos) | · | · | · | · | · | · |
| [diagnostic/iteration.telos](../../../../../packages/universe/src/diagnostic/iteration.telos) | · | · | · | · | · | · |
| [diagnostic/method_acquisition_error.telos](../../../../../packages/universe/src/diagnostic/method_acquisition_error.telos) | · | · | · | · | · | · |
| [diagnostic/tracer.telos](../../../../../packages/universe/src/diagnostic/tracer.telos) | · | · | · | · | · | · |
| [diagnostic/type_error.telos](../../../../../packages/universe/src/diagnostic/type_error.telos) | · | · | · | · | · | · |
| [diagnostic/unimplemented.telos](../../../../../packages/universe/src/diagnostic/unimplemented.telos) | · | · | · | · | · | · |
| [feature/unsupported.telos](../../../../../packages/universe/src/feature/unsupported.telos) | · | · | · | · | · | · |
| [float.telos](../../../../../packages/universe/src/float.telos) | · | · | · | · | 1 | · |
| [functional/folds.telos](../../../../../packages/universe/src/functional/folds.telos) | · | · | · | · | 1 | · |
| [functional/reader_result.telos](../../../../../packages/universe/src/functional/reader_result.telos) | · | · | · | · | 2 | · |
| [functional/state.telos](../../../../../packages/universe/src/functional/state.telos) | · | · | · | · | 2 | · |
| [functional/state_result.telos](../../../../../packages/universe/src/functional/state_result.telos) | · | · | · | · | 3 | · |
| [functional/validation.telos](../../../../../packages/universe/src/functional/validation.telos) | · | · | · | · | 2 | · |
| [int.telos](../../../../../packages/universe/src/int.telos) | · | · | · | · | 1 | · |
| [iteration/adapters/batches.telos](../../../../../packages/universe/src/iteration/adapters/batches.telos) | 2 | · | · | · | · | · |
| [iteration/adapters/skip.telos](../../../../../packages/universe/src/iteration/adapters/skip.telos) | 1 | · | · | · | · | · |
| [iteration/adapters/take.telos](../../../../../packages/universe/src/iteration/adapters/take.telos) | 1 | · | · | · | · | · |
| [iteration/adapters/zip.telos](../../../../../packages/universe/src/iteration/adapters/zip.telos) | 1 | · | · | · | · | · |
| [iteration/iterate.telos](../../../../../packages/universe/src/iteration/iterate.telos) | 1 | · | · | · | 1 | · |
| [math/.telos](../../../../../packages/universe/src/math/.telos) | · | · | · | · | · | · |
| [math/errors.telos](../../../../../packages/universe/src/math/errors.telos) | · | · | · | · | · | · |
| [math/integer.telos](../../../../../packages/universe/src/math/integer.telos) | · | 5 | · | · | · | · |
| [math/reduction.telos](../../../../../packages/universe/src/math/reduction.telos) | · | 6 | · | · | · | · |
| [message.telos](../../../../../packages/universe/src/message.telos) | · | · | · | · | 1 | · |
| [numeric/complex.telos](../../../../../packages/universe/src/numeric/complex.telos) | · | 1 | · | · | · | · |
| [numeric/rational.telos](../../../../../packages/universe/src/numeric/rational.telos) | · | 2 | · | · | · | · |
| [option.telos](../../../../../packages/universe/src/option.telos) | · | 1 | · | · | 4 | · |
| [random/.telos](../../../../../packages/universe/src/random/.telos) | · | · | · | · | · | · |
| [random/bernoulli.telos](../../../../../packages/universe/src/random/bernoulli.telos) | · | 1 | · | · | · | · |
| [random/generator.telos](../../../../../packages/universe/src/random/generator.telos) | · | 3 | · | · | · | · |
| [random/secure.telos](../../../../../packages/universe/src/random/secure.telos) | · | 2 | · | · | · | · |
| [random/uniform_int.telos](../../../../../packages/universe/src/random/uniform_int.telos) | · | 1 | · | · | · | · |
| [random/xoshiro256pp.telos](../../../../../packages/universe/src/random/xoshiro256pp.telos) | · | 1 | · | · | · | · |
| [reflect/.telos](../../../../../packages/universe/src/reflect/.telos) | · | · | · | · | · | · |
| [reflect/uri.telos](../../../../../packages/universe/src/reflect/uri.telos) | · | · | · | · | · | · |
| [result.telos](../../../../../packages/universe/src/result.telos) | · | 4 | 3 | · | 35 | · |
| [selector.telos](../../../../../packages/universe/src/selector.telos) | · | · | · | · | · | · |
| [string.telos](../../../../../packages/universe/src/string.telos) | 16 | · | · | · | 1 | · |
| [string_index.telos](../../../../../packages/universe/src/string_index.telos) | 6 | · | · | · | · | · |
| [testing/.telos](../../../../../packages/universe/src/testing/.telos) | · | · | · | · | · | · |
| [testing/assertion.telos](../../../../../packages/universe/src/testing/assertion.telos) | · | · | · | · | · | · |
| [testing/assertions.telos](../../../../../packages/universe/src/testing/assertions.telos) | 8 | · | · | · | · | 2 |
| [testing/context.telos](../../../../../packages/universe/src/testing/context.telos) | 2 | · | 2 | · | · | · |
| [testing/event-stream.telos](../../../../../packages/universe/src/testing/event-stream.telos) | 13 | · | 13 | · | · | · |
| [testing/event.telos](../../../../../packages/universe/src/testing/event.telos) | 2 | · | 2 | · | · | · |
| [testing/harness.telos](../../../../../packages/universe/src/testing/harness.telos) | 2 | · | 2 | · | · | 2 |
| [testing/outcome.telos](../../../../../packages/universe/src/testing/outcome.telos) | 2 | · | 2 | · | · | · |
| [testing/registration.telos](../../../../../packages/universe/src/testing/registration.telos) | 4 | · | 2 | · | 3 | · |
| [testing/suite.telos](../../../../../packages/universe/src/testing/suite.telos) | 1 | · | 1 | · | · | · |
| [text/.telos](../../../../../packages/universe/src/text/.telos) | · | · | · | · | · | · |
| [text/errors.telos](../../../../../packages/universe/src/text/errors.telos) | · | · | · | · | · | · |
| [text/format.telos](../../../../../packages/universe/src/text/format.telos) | · | · | · | · | 1 | · |
| [text/rope.telos](../../../../../packages/universe/src/text/rope.telos) | 14 | · | 10 | · | · | · |
| [text/substring.telos](../../../../../packages/universe/src/text/substring.telos) | 13 | · | · | · | · | · |
| [time/calendar/date.telos](../../../../../packages/universe/src/time/calendar/date.telos) | · | 7 | · | · | · | · |
| [time/calendar/datetime.telos](../../../../../packages/universe/src/time/calendar/datetime.telos) | · | 3 | · | · | · | · |
| [time/calendar/month.telos](../../../../../packages/universe/src/time/calendar/month.telos) | · | 6 | · | · | · | · |
| [time/calendar/partial.telos](../../../../../packages/universe/src/time/calendar/partial.telos) | · | 1 | · | · | · | · |
| [time/calendar/period.telos](../../../../../packages/universe/src/time/calendar/period.telos) | · | 4 | · | · | · | · |
| [time/calendar/time.telos](../../../../../packages/universe/src/time/calendar/time.telos) | · | 10 | · | · | · | · |
| [time/calendar/weekday.telos](../../../../../packages/universe/src/time/calendar/weekday.telos) | · | 1 | · | · | · | · |
| [time/clock.telos](../../../../../packages/universe/src/time/clock.telos) | · | 1 | · | · | · | · |
| [time/duration.telos](../../../../../packages/universe/src/time/duration.telos) | · | 3 | · | · | · | · |
| [time/offset.telos](../../../../../packages/universe/src/time/offset.telos) | · | 7 | · | · | · | · |
| [time/testing.telos](../../../../../packages/universe/src/time/testing.telos) | · | 1 | · | · | · | · |
| [traits.telos](../../../../../packages/universe/src/traits.telos) | 1 | · | 1 | · | · | · |
| [tuple.telos](../../../../../packages/universe/src/tuple.telos) | 2 | · | · | · | · | · |
| **109 files** | 250 | 94 | 123 | 49 | 98 | 37 |

## Universe tests

| File | Throw | Raise | Bare | Broad | Case | Control |
|---|---:|---:|---:|---:|---:|---:|
| [testing/assertions/extended-assertions-test.telos](../../../../../packages/universe/tests/testing/assertions/extended-assertions-test.telos) | 1 | · | 1 | · | · | · |
| [testing/assertions/user-assertions-test.telos](../../../../../packages/universe/tests/testing/assertions/user-assertions-test.telos) | 13 | · | 13 | · | · | · |
| [testing/collections/adapters-test.telos](../../../../../packages/universe/tests/testing/collections/adapters-test.telos) | 3 | · | 2 | · | · | 12 |
| [testing/collections/algorithms-test.telos](../../../../../packages/universe/tests/testing/collections/algorithms-test.telos) | · | · | · | · | · | 2 |
| [testing/collections/endpoints-test.telos](../../../../../packages/universe/tests/testing/collections/endpoints-test.telos) | · | · | · | · | · | 6 |
| [testing/collections/keyed-test.telos](../../../../../packages/universe/tests/testing/collections/keyed-test.telos) | 2 | · | 2 | · | · | 14 |
| [testing/collections/ordered-test.telos](../../../../../packages/universe/tests/testing/collections/ordered-test.telos) | 2 | · | 2 | · | · | 6 |
| [testing/collections/packed-test.telos](../../../../../packages/universe/tests/testing/collections/packed-test.telos) | · | · | · | · | · | 4 |
| [testing/collections/rope-test.telos](../../../../../packages/universe/tests/testing/collections/rope-test.telos) | · | · | · | · | · | 2 |
| [testing/context/explicit-context-test.telos](../../../../../packages/universe/tests/testing/context/explicit-context-test.telos) | · | · | · | · | · | 2 |
| [testing/events/event-lifecycle-test.telos](../../../../../packages/universe/tests/testing/events/event-lifecycle-test.telos) | · | · | · | · | · | 2 |
| [testing/events/event-wire-test.telos](../../../../../packages/universe/tests/testing/events/event-wire-test.telos) | 2 | · | 2 | · | · | · |
| [testing/harness/filter-selection-test.telos](../../../../../packages/universe/tests/testing/harness/filter-selection-test.telos) | 2 | · | 2 | · | · | · |
| [testing/harness/harness-compat-test.telos](../../../../../packages/universe/tests/testing/harness/harness-compat-test.telos) | · | · | · | · | · | · |
| [testing/harness/structured-before-render-test.telos](../../../../../packages/universe/tests/testing/harness/structured-before-render-test.telos) | 2 | · | 1 | · | · | · |
| [testing/origin/raised-equality-test.telos](../../../../../packages/universe/tests/testing/origin/raised-equality-test.telos) | · | · | · | · | · | · |
| [testing/registration/class-discovery-test.telos](../../../../../packages/universe/tests/testing/registration/class-discovery-test.telos) | 4 | · | 4 | · | · | · |
| [testing/support/check.telos](../../../../../packages/universe/tests/testing/support/check.telos) | 1 | · | 1 | · | · | · |
| **18 files** | 32 | 0 | 30 | 0 | 0 | 50 |

## Downstream compatibility sample

These are separate migration clients. They are outside the Universe type count. The following source files contain a declaration matching `class Name is …Error` or `class Name is AssertionRaised`. Resolve each parent in its owning package before editing. Intermediate package-specific bases can introduce additional descendants.

| File | Candidate class declarations |
|---|---|
| [http/src/model/method.telos](../../../../../packages/http/src/model/method.telos) | `MethodSyntaxError` |
| [http/src/model/target.telos](../../../../../packages/http/src/model/target.telos) | `TargetSyntaxError` |
| [http/src/model/version.telos](../../../../../packages/http/src/model/version.telos) | `VersionSyntaxError` |
| [http/src/routing/error.telos](../../../../../packages/http/src/routing/error.telos) | `RouteConflictError`, `RouteNameConflictError`, `RouteGenerationError` |
| [http/src/routing/pattern.telos](../../../../../packages/http/src/routing/pattern.telos) | `RoutePatternError` |
| [http/src/url/percent.telos](../../../../../packages/http/src/url/percent.telos) | `UrlDecodeError` |
| [hypothesis/src/core/assume.telos](../../../../../packages/hypothesis/src/core/assume.telos) | `Discard` |
| [measure/src/errors.telos](../../../../../packages/measure/src/errors.telos) | `MeasureError`, `DimensionMismatchError`, `InvalidSemanticLawError`, `UnitDefinitionError` |
| [nanoid/src/errors.telos](../../../../../packages/nanoid/src/errors.telos) | `InvalidAlphabetError`, `InvalidIdLengthError` |
| [numerics/src/errors.telos](../../../../../packages/numerics/src/errors.telos) | `UndefinedStatisticError` |
| [numerics/src/probability/probability-helpers.telos](../../../../../packages/numerics/src/probability/probability-helpers.telos) | `UndefinedNormalizationError` |
| [numerics/src/statistics/descriptive.telos](../../../../../packages/numerics/src/statistics/descriptive.telos) | `EmptyInputError` |
| [snowflake/src/errors.telos](../../../../../packages/snowflake/src/errors.telos) | `SnowflakeGenerationError` |
| [state/src/errors.telos](../../../../../packages/state/src/errors.telos) | `BorrowError`, `BorrowMutError`, `ReleasedBorrowError`, `LazyInitializationCycleError`, `UninitializedAccessError`, `LateInitializationError`, `ReentrancyError`, `RecursionError`, `ComputationCycleError`, `InactiveTransactionError` |
| [telogue/src/errors.telos](../../../../../packages/telogue/src/errors.telos) | `LogicError`, `LogicInstantiationError`, `LogicTypeError`, `LogicDomainError`, `LogicArithmeticError`, `LogicResourceError` |
| [telos-typing/src/typing/errors.telos](../../../../../packages/telos-typing/src/typing/errors.telos) | `TypeError`, `TypeDeclarationError`, `TypeApplicationError`, `TypeArgumentCountError`, `TypeBoundError`, `TypeConstraintError`, `TypeParameterOwnerError`, `TypeEnvironmentConflictError`, `ReservedTypeSelectorError`, `UnspecializedTypeError` |
| [uuid/src/errors.telos](../../../../../packages/uuid/src/errors.telos) | `UUIDGenerationError` |
| [weave/src/errors.telos](../../../../../packages/weave/src/errors.telos) | `WeaveError`, `ContractViolation`, `CircuitOpenError`, `RateLimitedError`, `QuotaExceededError`, `DownstreamFailureError`, `RetryExhaustedError`, `RevokedError`, `StubMissError`, `NoHandlerError`, `AmbiguousDispatchError`, `ReplayMismatchError` |
| [weave/src/fixtures/domain.telos](../../../../../packages/weave/src/fixtures/domain.telos) | `InsufficientFunds` |
| [weave-composable-api/src/errors.telos](../../../../../packages/weave-composable-api/src/errors.telos) | `WeaveError`, `ContractViolation`, `CircuitOpenError`, `RateLimitedError`, `QuotaExceededError`, `DownstreamFailureError`, `RetryExhaustedError`, `RevokedError`, `StubMissError`, `NoHandlerError`, `AmbiguousDispatchError`, `ReplayMismatchError`, `HandlerContractError`, `DuplicateHandlerError`, `StubContractError`, `UnexpectedCallError`, `RouteContractError` |
| [weave-composable-api/tests/support/fixtures.telos](../../../../../packages/weave-composable-api/tests/support/fixtures.telos) | `InsufficientFunds` |

A class named `TypeError` in [telos-typing](../../../../../packages/telos-typing/src/typing/errors.telos) requires explicit binding review. Keep its local meaning or rename it with a source migration. Never bind it to the built-in solely by text. Also review [language corpus fixtures](../../../../../telos-core/tests/fixtures/language/errors/) that define local error classes.

## Refresh before cutover

1. Walk regular `*.telos` files including files named `.telos`. Skip directories named `.git`, `.archon`, `.telos`, `build`, `target` or `node_modules`. Include a row for the control pattern above or the following search.

```text
\b\w*Error\b|\bthrow\b|\.raise\(\)|\bAssertionRaised\b|\bUnimplemented\b|\bUnsupported\b|\bCannotYieldAcrossNativeFrame\b|\bMessageNotUnderstood\b
```

2. Follow `class Child is Parent` to a fixed point starting with the root. Check declarations, aliases, names without an Error suffix, all Result and Future signatures, and qualified imports against semantic identities. Include newly added public classes and legacy adapter descendants.
3. Inspect the native producers in the [VM disposition table](migration.md#vm-disposition). Reconcile every native key, registry, bootstrap lookup and artifact consumer against the actual runtime type. A source grep cannot see a VM allocation.
4. For each consumer record the old selector, replacement, tests, version and remaining compatibility route. Reconcile package sources, tests, examples, compiler-embedded snippets and editor fixtures. Review source-only and artifact-only loads separately. Retire this baseline only after recording the final semantic census.
