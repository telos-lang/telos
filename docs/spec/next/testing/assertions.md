# Assertions and structured failure identity

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Baseline API

The common assertion surface includes:

```telos
expect(condition)
expectEqual(actual, expected)
fail(message)
```

These are ordinary library APIs. The compiler may recognize their canonical
declaration identities to attach source/evaluation metadata.

## 2. Canonical-identity recognition

Compiler assistance is based on the resolved assertion declaration, not the
source spelling `expect`.

A user method named `expect` is ordinary user code.

## 3. Single evaluation

For an eligible comparison:

```telos
expect(decoded == original)
```

the compiler may lower conceptually to:

```text
evaluate decoded once
evaluate original once
capture assertion SourceIdentity
invoke testkit comparison helper
```

**TEST-ASSERT-SINGLE-EVAL.** Rich assertion lowering cannot duplicate user
expression evaluation or reorder observable effects relative to the original
expression semantics.

## 4. Failure origin

The common failure identity includes:

```telos
data FailureOrigin {
  Assertion(_ test: TestId, _ assertion: SourceIdentity),
  Raised(_ test: TestId, _ errorType: TypeDescriptor, _ site: Option<SourceIdentity>),
  TimedOut(_ test: TestId, _ phase: TestPhase),
  Crashed(_ test: TestId, _ kind: CrashKind),
  Explicit(_ test: TestId, _ key: Symbol),
}
```

The exact raised-error site may be absent if the runtime cannot provide a
stable source site.

## 5. Structured assertion failure

Conceptually:

```telos
data AssertionFailure(
  origin: FailureOrigin,
  relation: AssertionRelation,
  actual: TestValue,
  expected: TestValue,
  message: Option<String>,
)
```

`TestValue` denotes a safe structured/renderable testing representation, not a
requirement that arbitrary runtime values become universally serializable.

## 6. Diff rendering

The common renderer may provide structured differences for:

```text
numbers/scalars
strings
bytes
lists
records/products
maps/sets
nominal data
source text
```

Custom renderers are presentation capabilities and do not alter assertion
truth.

## 7. Property-testing consequence

Hypothesis may use exact assertion `SourceIdentity` in its same-failure
relation. This prevents a shrink from being accepted merely because a different
assertion now fails.
