# Typed test doubles

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Foundation

Testing uses the accepted typed interception ontology:

~~~text
Intercept<S>
Invocation<S, Site, Arm>
Proxy<S, T, I>
~~~

No test-only string selector dispatch system is introduced.

## 2. Library utilities

A testing package may provide Spy<S>, Trace<S>, Stub<S>, Fault<S>, Delay<S>,
Counting<S>, Guard<S>, and Replay<S> abstractions.

## 3. Spy

A generic spy records only metadata/value views legitimately exposed by the
typed Invocation API and then proceeds or returns a type-correct replacement.

Recorded calls should be scoped to the owning test object/TestContext rather
than stored in process-global mutable registries.

**TEST-DOUBLE-INSTANCE-SCOPED.** Ordinary call-trace state used for assertions
must remain attributable to one test instance under parallel execution unless
the user explicitly shares the double.

## 4. Typed stubbing

A replacement implementation returns Arm::Result.

It cannot return Dynamic/Any and defer result mismatch to the caller unless the
selected arm itself has such a result type.

## 5. Nominal boundary

A proxy inhabits its promised structural surface S.

It does not become the nominal class of T, nor inherit unrelated nominal
conformances from T.

When a tested API requires a specific nominal type, use a real instance, a
legal fake implementation, or an explicit adapter.

## 6. Call verification

Verification APIs should prefer typed route/selector evidence where available.

String-only assertions such as "was method save called?" are inferior because
they lose overload, label, generic, and selected-arm identity.

## 7. Cleanup and restoration

A library utility that temporarily installs or swaps testing behavior must
register restoration with the owning TestContext/fixture scope when the
underlying language mechanism supports such mutation.

Restoration follows the cleanup rules in
[fixtures-and-context.md](fixtures-and-context.md); a failed assertion must not
silently leak test-double state into later tests.

## 8. Property-generated behavior

Hypothesis may generate typed interceptor policies and shrink them, enabling
generated transient failures, delays, typed error results, call guards, and
interaction traces without weakening call contracts.
