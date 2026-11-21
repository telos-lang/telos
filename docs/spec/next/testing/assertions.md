# Assertions and structured failure identity

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Baseline API

The common assertion surface includes:

~~~telos
expect(condition)
expectEqual(actual, expected)
fail(message)
~~~

These are ordinary library APIs. The compiler may recognize their canonical
declaration identities to attach source/evaluation metadata.

## 2. Canonical-identity recognition

Compiler assistance is based on the resolved assertion declaration, not source
spelling. A user method named expect is ordinary user code.

## 3. Single evaluation

For an eligible comparison:

~~~telos
expect(decoded == original)
~~~

the compiler may lower conceptually to:

~~~text
evaluate decoded once
evaluate original once
capture assertion SourceIdentity
invoke testkit comparison helper
~~~

**TEST-ASSERT-SINGLE-EVAL.** Rich assertion lowering cannot duplicate user
expression evaluation or reorder observable effects relative to the original
expression semantics.

## 4. Failure origin

Failure attribution names the exact executing instance, not only the logical
test, because one TestId may be repeated in one run.

Conceptually:

~~~telos
data FailureOrigin {
  Assertion(_ instance: TestInstanceIdentity, _ assertion: SourceIdentity),
  Raised(_ instance: TestInstanceIdentity, _ errorType: TypeDescriptor, _ site: Option<SourceIdentity>),
  TimedOut(_ instance: TestInstanceIdentity, _ phase: TestPhase),
  Crashed(_ instance: TestInstanceIdentity, _ kind: CrashKind),
  Explicit(_ instance: TestInstanceIdentity, _ key: Symbol),
}
~~~

TestInstanceIdentity contains the stable TestId. The exact raised-error site may
be absent if the runtime cannot provide a stable source site.

## 5. Structured assertion failure

Conceptually:

~~~telos
data AssertionFailure(
  origin: FailureOrigin,
  relation: AssertionRelation,
  actual: TestValue,
  expected: TestValue,
  message: Option<String>,
)
~~~

TestValue denotes a safe structured/renderable testing representation, not a
requirement that arbitrary runtime values become universally serializable.

## 6. Diff rendering

The common renderer may provide structured differences for numbers/scalars,
strings, bytes, lists, records/products, maps/sets, nominal data, and source
text.

Custom renderers are presentation capabilities and do not alter assertion
truth.

## 7. Property-testing consequence

Hypothesis may use exact assertion SourceIdentity together with the stable
logical TestId in its same-failure relation. This prevents a shrink from being
accepted merely because a different assertion now fails.
