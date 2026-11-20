# Test registration and policy contributions

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

This document builds on the candidate `RegistrationDerive` attribute protocol.

## 1. Primary `@test` registration

The registration marker is nullary:

```telos
data test()
impl Attribute for test {}
```

Conceptually:

```telos
impl<R>
  RegistrationDerive<NullaryMethodTarget<R, Unit>>
  for test
{
  register(
    _ target: NullaryMethodTarget<R, Unit>,
    _ context: RegistrationContext<NullaryMethodTarget<R, Unit>>,
  ) -> RegistrationPlan<NullaryMethodTarget<R, Unit>> {
    context.publish(
      TestRegistrationKey(target),
      target,
      metadata: UnitTestRegistration(),
    )
    context.finish
  }
}
```

The key/metadata constructors above are testing-owned conceptual APIs. The
important invariant is that `target` is a compiler-created canonical target.

## 2. Applicability

Baseline `@test` accepts a nullary callable returning `Unit`.

```telos
@test
needsInput(_ value: Int) -> Unit { ... }
```

is rejected during declaration elaboration.

A specialized test-kind attribute may admit another callable shape.

**TEST-TEST-SHAPE.** Ordinary `@test` is statically shape-checked and does not
defer arity/result validation to the runner.

*T1 prototype status:* enforced by `telos-semantic` for the testkit `@test`
marker, at class-member attribute sites only (see `migration.md` §3). The
runtime `TestDescriptor.rejection` check remains as a defensive backstop.

## 3. Policy contribution registration

Optional testing policy attributes publish separate typed records keyed by the
same declaration identity.

Conceptually:

```text
@test
    -> PrimaryTestRegistration(target)

@tag(#fast)
    -> TestTagContribution(target, #fast)

@timeout(1s)
    -> TestTimeoutContribution(target, 1s)

@isolate(Subprocess)
    -> TestIsolationContribution(target, Subprocess)
```

No contribution mutates the method or the primary registration.

The compiler/testing catalog builder validates and folds these frozen records
into one `TestDescriptor`.

## 4. Orphan contributions

A testing policy contribution attached to a declaration with no primary test
kind is invalid:

```telos
@timeout(Duration.seconds(1))
ordinaryMethod() -> Unit { ... }
```

This catches configuration that would otherwise look meaningful but never be
consumed.

## 5. Primary registration conflicts

Exactly one primary static test kind owns a declaration.

Examples of primary kinds:

```text
@test
@property
@snapshotTest   // future/library-owned
```

A declaration carrying two incompatible primary kinds is rejected.

## 6. Attribute argument syntax

Current outer attribute arguments remain positional:

```telos
@timeout(Duration.seconds(1))
@tag(#fast)
```

Rich policy values use nested ordinary construction:

```telos
@isolate(isolationOptions(policy: IsolationPolicy.Subprocess, preserveWorkspace: false))
```

The labels belong to `isolationOptions(...)`.

## 7. Atomicity

Testing registration participates in the attribute declaration transaction.

If any test registration or policy contribution is invalid, no partial catalog
entry for that declaration is published.

## 8. Diagnostics

Representative diagnostic identities:

```text
testing.illegal-test-target
testing.primary-registration-conflict
testing.orphan-policy
testing.duplicate-timeout
testing.duplicate-isolation
testing.duplicate-skip
testing.registration-key-conflict
```

*T1 prototype:* implemented as `testing.illegal_test_target` and
`testing.registration_key_conflict` (underscores, matching existing
`attr.*` codes); the spelling is unreconciled with the hyphenated names above.
