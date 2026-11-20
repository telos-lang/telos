# Typed test doubles

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Foundation

Testing uses the accepted typed interception ontology:

```text
Intercept<S>
Invocation<S, Site, Arm>
Proxy<S, T, I>
```

No test-only string selector dispatch system is introduced.

## 2. Library utilities

A testing package may provide abstractions such as:

```text
Spy<S>
Trace<S>
Stub<S>
Fault<S>
Delay<S>
Counting<S>
Guard<S>
Replay<S>
```

## 3. Spy

Conceptually:

```telos
class Spy<S> {
  mut _calls: List<CallRecord>
}

impl<S> Intercept<S> for Spy<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    self.record(
      selector: invocation.selector,
      typeArguments: invocation.typeArguments,
    )
    invocation.proceed()
  }
}
```

A generic spy records only metadata/value views legitimately exposed by the
invocation API.

## 4. Typed stubbing

A replacement implementation returns `Arm::Result`.

It cannot return `Dynamic`/`Any` and defer result mismatch to the caller unless
the selected arm itself has such a result type.

## 5. Nominal boundary

A proxy inhabits its promised structural surface `S`.

It does not become the nominal class of `T`, nor inherit unrelated nominal
conformances from `T`.

When a tested API requires a specific nominal type, use a real instance, a
legal fake implementation, or an explicit adapter.

## 6. Call verification

Verification APIs should prefer typed route/selector evidence where available.

String-based assertions such as:

```text
"was method 'save' called?"
```

are inferior to selector/route-aware APIs because they lose overload, label,
generic, and arm identity.

## 7. Property-generated behavior

Hypothesis may generate typed interceptor policies and shrink them, enabling
generated transient failures, delays, typed error results, call guards, and
interaction traces without weakening call contracts.
