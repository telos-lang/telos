# Writing Universe tests

These are proposed files for the first implementation. They use the
[registration API](../../../../../packages/universe/src/testing/registration.telos),
[assertion selectors](../../../../../packages/universe/src/testing/assertions.telos)
and [existing package property syntax](../../../../../packages/nanoid/tests/src/property_test.telos).
The snippets have not been compiled in this planning pass.

## Choose the form by the evidence

| Question | Form |
|---|---|
| Does an operation return the right value and leave the right state? | `@test` with a named behavior and canonical assertions |
| Does a law hold for many generated inputs? | `@property` with bounded strategies, explicit edges and replay |
| How should a caller use this API? | A standalone `@example` with a visible result and an assertion |
| How expensive is a reproducible operation? | A separately selected `@bench` with its timed work stated |
| What type, static value or runtime observation belongs to this expression? | Attached TelosDoc on a selected case |
| Must a program fail to parse, check, compile or run, or emit an exact stream? | An isolated `@!test`, explicit phase and TelosDoc |
| Is a private slot traced during collection? | A host regression with forced GC |

Use `@!suite` at the top of a callable module, before imports. Give a
stable descriptive name to suites that will be selected by name. Use
`@!suite` without arguments for the module-based name. A directory target
can contain several such modules. A fixture count refers to runnable
registrations, regardless of the number of assertions inside them.

## First five forms for Option

Add `expose .option` in `tests/testing/.telos`. In `option/.telos` import
`.combinators_test`, `.examples_test`, `.laws_test` and `.bench_test` as
each lands. The independent modules below stay outside that import graph.

### A short-circuit regression

In `option/combinators-test.telos`, count observable calls even when the
fallback value by itself would appear correct.

```telos
@!suite("option.combinators")

from universe.testing import test, tag
from universe.testing.assertions import expectEqual(_, _)

@test
@tag(#option)
fn mappingNoneSkipsTheCallback() -> Unit {
  let mut calls = 0
  let result = Option<Int>::None.map |value| {
    calls += 1
    value + 1
  }
  expectEqual(result.unwrapOr(-1), -1)
  expectEqual(calls, 0)
}
```

This new test isolates `map`. The
[existing driver](../../../../../telos-core/tests/fixtures/language/option/combinators/option_chain_none_short_circuits.telos)
also checks `flatMap` and `filter` and observes the rendered values. Preserve
that whole chain in the paired TelosDoc migration.

### A usage example

In `option/examples-test.telos`, demonstrate the result a user should see.
A documentation fence alone does not register an executable example.

```telos
@!suite("option.examples")

from universe.testing import example
from universe.testing.assertions import expectEqual(_, _)

@example
fn supplyingADefault() -> Unit {
  let quantity: Option<Int> = None
  expectEqual(quantity.unwrapOr(1), 1)
  expectEqual(Some(3).unwrapOr(1), 3)
}
```

### A property with fixed edges

Add the following development edge to `packages/universe/Archon.toml`
only after proving the one-image overlay. Use the same dependency as
[the nanoid package](../../../../../packages/nanoid/Archon.toml). Inspect the
workspace lock change. Do not add a dependency to the shipping library.

```toml
[dev-dependencies]
hypothesis = { path = "../hypothesis" }
```

In `option/laws-test.telos`, import `example` from Hypothesis. Each
`@example(value)` feeds this property and contributes zero additional
standalone examples. Separate the modules to avoid importing both
declarations under the same name.

```telos
@!suite("option.laws")

from universe.testing.assertions import expect(_), expectEqual(_, _)
from hypothesis import example, property, propertyOptions, propertySettings(maxExamples: _), strategy
from hypothesis.strategies import IntStrategy

@property
@propertyOptions(propertySettings(maxExamples: 32))
@example(-1)
@example(0)
@example(64)
fn identityMapPreservesSome(
  @strategy(IntStrategy(min: -64, max: 64, shrinkTowards: 0)) value: Int,
) -> Unit {
  let mapped = Some(value).map |x| { x }
  expect(mapped.isSome)
  expectEqual(mapped.unwrap, value)
}
```

Use a small deterministic budget in the ordinary lane and larger histories
in scheduled runs. Rebuild the object under test and the reference model
per draw. Include empty, singleton and representation boundaries directly.
Generate valid inputs by construction where possible. Exhausted assumptions
are a health failure. Keep the seed, stable ID, minimized input, counters
and replay token on failure. Turn a discovered bug into a small fixed case
while retaining the general law.

### A measurement

In `option/bench-test.telos` the operation includes construction, mapping
and extraction. The fixed loop bounds keep the workload comparable.
Validate the expected sum of 2,080 once in a separate correctness test.

```telos
@!suite("option.bench")

from universe.testing import bench

@bench
fn mapAndExtract64() -> Int {
  let mut i = 0
  let mut sum = 0
  while i < 64 {
    sum += Some(i).map |x| { x + 1 }.unwrapOr(0)
    i += 1
  }
  sum
}
```

The [direct adapter](../../../../../telos-core/src/modules/package_executable.rs)
warms up before timing repeated complete invocations. For instance methods
this includes receiver construction. Keep setup inside the measured scope
explicit, avoid clocks and printing in the body, and report elapsed time
and measured iterations separately from compile time. A pass requires a
measurement for a successful selected entry. A single sample supplies no
performance threshold.

### An independent module and an attached observation

Use `option/observations/combinators/option_combinators_cases.telos` for the
whole original driver. This excerpt illustrates two attached observations.

```telos
@!test
@!phase.run
@!group("option.combinators")

/// @expect 12
/// @expect.type Int
Some(5).map |v| { v + 1 }.flatMap |v| { Some(v * 2) }.filter |v| { v > 10 }.unwrapOr(-1)
```

Keep the first complete migration byte-for-byte where feasible. For the
later callable observation gate, use this separate runner fixture. It
checks a static fact, a runtime value and an ordinary assertion in one
invocation.

```telos
@!suite("observations.selected")

from universe.testing import test
from universe.testing.assertions import expectEqual(_, _)

@test
fn observeSkippedCallback() -> Unit {
  let mut calls = 0
  let result = Option<Int>::None.map |value| {
    calls += 1
    value + 1
  }
  /// @expect.type Int
  /// @expect 0
  calls
  expectEqual(result.unwrapOr(-1), -1)
}
```

Select just that case. Change the type, put the observed expression in an
untaken branch, then use a loop that mismatches on its second execution.
Each variant must fail independently. A deselected sibling must contribute
no required site. Keep this selection regression with the runner. Retain
one permanent owner for the library behavior after parity.

[This existing rejection](../../../../../telos-core/tests/fixtures/language/option/negative/absence_none_no_constructor.telos)
belongs in `option/observations/negative/absence_none_no_constructor.telos`.
Preserve its exact message as well as the code.

```telos
@!test
@!phase.check
@!group("option.negative")
//! @expect.diagnostic(phase: semantic, message: "no associated member matching call shape `None()` on `Option`") "associated.call.shape_missing"

None()
```

A runtime negative uses `@!phase.run` and a module-level error directive.
For example, preserve [the Bytes fill failure](../../../../../telos-core/tests/fixtures/language/bytes/negative/fill_non_octet.telos)
with its requested type and message. For caught errors, assert the returned
error's identity, fields and post-failure state with `expectRaises` and
ordinary assertions. A returned error value is distinct from a thrown one.

## Replacing Check

Convert each call by meaning. Import the precise function selectors used
in the file. Keep the original diagnostic intent even when renaming a case.

| Existing assertion | Preferred replacement |
|---|---|
| `Check.require(predicate, label)` | `expect(predicate, message: label)` with `expect(_, message)` |
| Direct equality of public values | `expectEqual(actual, expected, message: label)` with `expectEqual(_, _, message)` |
| Distinct operands | `expectNotEqual(actual, other)` |
| Deliberate substring check | `expectContains(text, needle, message: label)` |
| Failed operation should raise | `let error = expectRaises(body, message: label)`, then check the error and state |
| Impossible match arm used to fail the test | `fail(label)`, preserving the control-flow and result type of that arm |
| Deliberately throwing callback, guest input, fake method or protocol violation | Preserve the original operation and assert the resulting classification |

* Preserve operand order, once-only evaluation and short-circuiting. Capture
  a cursor pull, dequeue or state mutation in a local before making several
  assertions. A compound expression that protects `unwrap` needs a guard.
  Do not convert identity (`===`), IEEE special cases, exact strings,
  protocol order or effect counts to a weaker equality.
* Preserve `SourceIdentity` in site-sensitive cases. The current overload
  without `site` supplies a sentinel. Explicitly test actual, expected,
  relation, message, origin and rendering. Do not claim automatic site
  capture. The current `fail` returns `Unit`. Restructure a branch requiring
  another type. Never insert a dummy successful value.
* Ordinary tests register directly. Use an inner `Suite` and `Harness` only
  to inspect that framework's own behavior. Keep the two skipped sample
  methods available for explicit reflective execution. Keep intentional
  raises separate from test failures. No replacement boolean helper,
  custom runner, giant `passed` flag, or blanket exception handler.
* Avoid a circular self-test. Observe the result of an intentionally wrong
  inner `expectEqual` through `TestOutcome::Failed` and `FailureDetail::Assertion`.
  Check fields with a different primitive. In addition, have an independent
  host regression inspect the outcome and event of an actually failing
  registered callable. A deliberately broken `expect(false)` must turn that
  regression red even if the assertion library reports success. Keep this
  negative control out of the passing package inventory.
* Apply `@tag`, `@timeout`, `@isolate` and `@skip` to registered callables
  only where they express real policy. Use `TestContext.current` for host
  identity and seeds. Give each skip a reason and an owner. Never hide
  baseline regressions behind skips. Test support for module-level variants
  independently before relying on them.
