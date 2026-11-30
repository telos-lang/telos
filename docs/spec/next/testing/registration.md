# Test registration and policy contributions

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

This document builds on the candidate RegistrationDerive attribute protocol.

## 1. Primary registration

The baseline static registration kinds are:

~~~text
@test
@example        // standalone executable example from testkit
@property           // generated property from hypothesis
@bench
~~~

Each publishes one primary registration for a compiler-created canonical
callable target. Registration occurs only after package/target/module membership
and canonical declaration formation are established.

The standalone nullary `testkit.@example` is not Hypothesis
`@example(value)`. The latter is repeatable property-policy metadata attached
to a declaration whose primary registration is `@property`.

**TEST-REGISTRATION-EXISTING-TARGET.** Registration annotates an existing
canonical declaration in an existing target graph. It does not create package,
target, module, or source reachability.

## 2. Applicability

The baseline shapes are:

| Primary registration | Baseline callable shape |
|---|---|
| `@test` | non-generic, nullary, returns `Unit` |
| standalone `@example` | non-generic, nullary, returns `Unit` |
| `@property` | non-generic, at least one generated parameter, returns `Unit` |
| `@bench` | non-generic, nullary; the return value is not part of the benchmark result |

**TEST-TEST-SHAPE.** Primary registrations are statically shape-checked and do
not defer baseline arity/result validation to the runner.

Where attributes are permitted on module functions, ordinary module-level
functions are valid registered declarations when their callable shape satisfies
the registration kind. Tests, examples, properties, and benchmarks are not
required to be artificial class members merely to support discovery.

## 3. Policy contributions

Optional policy attributes publish separate typed records keyed by the same
declaration identity:

~~~text
@test
    -> PrimaryTestRegistration(target)

@tag(#fast)
    -> TestTagContribution(target, #fast)

@timeout(1s)
    -> TestTimeoutContribution(target, 1s)

@isolate(Subprocess)
    -> TestIsolationContribution(target, Subprocess)
~~~

No contribution mutates the callable or primary registration. The catalog
builder validates and folds frozen contributions into one descriptor.

## 4. Orphan contributions and conflicts

A testing policy contribution with no primary test kind is invalid. Exactly one
primary static test kind owns a declaration unless an owning specification
explicitly defines composition.

The current primary kinds are `@test`, standalone `@example`,
`@property`, and `@bench`. A callable cannot carry more than one of these
primary registrations.

Hypothesis `@example(value)`, `@propertyOptions(...)`, and parameter
`@strategy(...)` are policy contributions owned by `@property`; they are
not additional primary registrations.

## 5. Attribute argument syntax

Outer attribute argument syntax follows the attribute specification. Rich
policy values use ordinary nested construction rather than testing-specific
syntax.

## 6. Registration output

Successful registration contributes at least:

~~~text
canonical declaration identity
primary test-kind identity
source identity
policy/tag contributions
owning target/module provenance
private execution-entry association
~~~

Display names are presentation data, not registration keys.

## 7. Atomicity

Testing registration participates in the declaration attribute transaction. If
any primary registration or policy contribution is invalid, no partial test
catalog entry for that declaration is published.

## 8. Diagnostics

Representative diagnostic identities include illegal test target,
primary-registration conflict, orphan policy, duplicate singleton policy, and
registration-key conflict. Concrete diagnostic-code spelling follows the
compiler diagnostic naming convention.

Implementation-specific prototype status belongs in the [historical migration plan](../../../implementation-spec/architecture-history/testing/candidate-spec-migration.md) and
[verification record](../../../implementation-spec/architecture-history/testing/candidate-spec-verification.md), not in this normative document.

## 9. Library authority and import ergonomics

Testing registration keys and policy metadata are library-owned typed
declarations. Semantic recognition must authenticate their canonical owning
project/declaration identity; a user declaration that merely copies a
`registration.TestRegistrationKey`-style path/name is not testing authority.

Both testkit and Hypothesis intentionally expose an `example` spelling with
different roles. Code using both should qualify or alias the owning module,
rather than relying on an ambiguous unqualified import. This is an import/DX
concern, not a reason to merge the two semantic concepts.
