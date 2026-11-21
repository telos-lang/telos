# Test registration and policy contributions

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

This document builds on the candidate RegistrationDerive attribute protocol.

## 1. Primary registration

The ordinary @test marker is nullary. Its semantic effect is to publish one
primary test registration for a compiler-created canonical callable target.

Registration occurs only after package/target/module membership and canonical
declaration formation are established.

**TEST-REGISTRATION-EXISTING-TARGET.** Registration annotates an existing
canonical declaration in an existing target graph. It does not create package,
target, module, or source reachability.

## 2. Applicability

Baseline @test accepts a nullary callable returning Unit. A specialized
test-kind attribute may admit another callable shape.

**TEST-TEST-SHAPE.** Ordinary @test is statically shape-checked and does not
defer arity/result validation to the runner.

Where attributes are permitted on module functions, ordinary module-level
functions are valid test declarations when their callable shape satisfies the
test kind. Tests are not required to be artificial class members merely to
support discovery.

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

Representative primary kinds include @test, @property, and future library-owned
kinds.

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

Implementation-specific prototype status belongs in migration.md and
verification.md, not in this normative document.
