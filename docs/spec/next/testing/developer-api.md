# Common testing developer API

Status: **candidate developer-facing specification for Telos NEXT**, revised 2026-11-20.

This document defines the intended ergonomic source surface. Exact module
qualification may change when the API is staged into `testkit`, but the
semantics below are normative for the proposal.

## 1. Minimal ordinary test

```telos
@test
emptyListHasZeroSize() -> Unit {
  expect(List<Int>().size == 0)
}
```

The common case requires no explicit suite, runner, registration call, or
reflection scan.

## 2. Common policy attributes

The preferred source surface separates **test identity** from optional policy:

```telos
@test
@tag(#fast)
@tag(#storage)
@timeout(Duration.seconds(1))
createsUser() -> Unit {
  ...
}
```

Representative common attributes are:

```text
@test
@tag(Symbol)
@timeout(Duration)
@isolate(IsolationPolicy)
@skip(String)
```

`@test` publishes the primary test registration. Policy attributes publish
typed policy-contribution records for the same canonical declaration.

This design allows bare `@test` to remain ergonomic without requiring optional
or default constructor arguments in the registration marker.

## 3. Policy aggregation rules

For one registered test:

- `@tag` is repeatable; tags are deduplicated by value while preserving
  canonical source order for presentation;
- `@timeout` is singleton; more than one is a compile-time catalog error;
- `@isolate` is singleton;
- `@skip` is singleton;
- policy attributes without any owning test-kind registration are an error;
- two primary test-kind registrations, such as `@test` and `@property`, are
  mutually exclusive unless a future owning specification explicitly composes
  them.

## 4. Programmatic suites

The current explicit style remains supported during migration:

```telos
let suite = Suite("users")

suite.case("creates user", || {
  ...
})

let harness = Harness()
harness.register(suite)
harness.run
```

Static `@test` is the preferred form where pre-run discovery matters.

## 5. Assertions

Baseline assertion APIs:

```telos
expect(condition)
expectEqual(actual, expected)
fail(message)
```

The canonical `expect`/`expectEqual` identities may receive compiler-assisted
source capture. A user-defined method with the same spelling does not receive
testing intrinsics merely by name.

## 6. Runtime context

Tests that need runtime facilities may receive them through library APIs backed
by `TestContext`, for example:

```text
temporary directory
deadline/cancellation observation
attachment/output sink
deterministic test-run seed root
resource cleanup registration
```

The source API should prefer scoped helpers over exposing a mutable global
"current test" object.

## 7. Archon workflows

Target user workflows:

```sh
archon test
archon test parser
archon test --filter parser
archon test --tag fast
archon test --kind property
archon test --failed
archon test --replay <token>
```

The existing positional/`--filter` spelling remains compatible while the
selection engine moves before execution.
