# Dynamic attributes and typed runtime behavior

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: pre-publication binding of runtime declaration mediation to
existing nominal declarations while preserving accepted typed dispatch.

## 1. Meaning of dynamic

A dynamic attribute installs behavior **before publication** whose body executes
dynamically at runtime.

```text
declaration formation:
  @retry(every: 13s, maximum: 5)
    → resolve retry value
    → validate declaration target
    → bind declaration interceptor
    → freeze publication

runtime:
  call through some legal surface S
    → route selection
    → declaration interceptor
    → zero-or-more accepted proceed calls
    → runtime state/service decisions
```

Dynamic does not mean late attachment.

## 2. Why declaration interception is not `Intercept<S>`

Accepted proxy interception is indexed by one explicit promised surface S:

```telos
trait Intercept<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

That is correct for a proxy because the proxy creator chooses one promised
surface.

A method declaration has no single caller surface. The same nominal method may
be reached through its class surface, a structural protocol view, a narrower
capability, or another compatible certified view.

Freezing one installation-time S would either:

- miss calls through another valid surface; or
- require rewriting caller evidence into an unrelated surface, violating the
  accepted interception model.

Declaration attributes therefore use a surface-polymorphic handler:

```telos
trait DeclarationIntercept<R> {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

R is the nominal host whose declaration owns the attribute. S is supplied for
each runtime call.

**ATTR-DYNAMIC-SURFACE-POLYMORPHIC.** Declaration mediation is polymorphic over
the runtime caller surface and never rewrites one caller surface into a frozen
installation surface.

## 3. Reuse of accepted Invocation

`DeclarationInvocation` is an opaque host-proof wrapper:

```telos
native primitive class DeclarationInvocation<R, S, Site, Arm> is Object
  where Site |= CallSite<S>,
        Arm |= Intercepted<S>
{
  native underlying -> Invocation<S, Site, Arm>

  native layoutGet<T>(_ slot: DynamicLayoutSlot<R, T>) -> T

  native layoutSet<T>(
    _ slot: DynamicLayoutSlot<R, T>,
    _ value: T,
  ) -> Unit

  native layoutGetOrInit<T>(
    _ slot: DynamicLayoutSlot<R, T>,
    _ initializer: () -> T,
  ) -> T
}
```

`underlying` is the accepted typed Invocation and therefore retains:

- the caller Site;
- actual selected Arm;
- exact selector/fixed route generics;
- Arm-typed arguments;
- repeatable live proceed;
- explicit forwarding rules;
- opaque target/continuation authority.

The wrapper adds only proof that this mediation event belongs to an attribute
installed on nominal host R plus access to slots owned by that application.

There is no second route kernel and no untyped Message delivery path.

## 4. Installation protocol

For a general method declaration:

```telos
trait DynamicBehavior<R, Target> {
  bind(
    _ target: Target,
    _ context: DynamicContext<R, Target>,
  ) -> Unit
}
```

An attribute can implement:

```telos
impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for timed
{
  ...
}
```

The target retains nominal declaration identity plus the declared argument Pack
and result. It is not a runtime `ArmOf<S>`.

The compiler invokes `bind` before publication. The mediation effects recorded
in the scoped declaration transaction are validated and frozen before publication.

## 5. Exact declaration binding

A member attribute binds to exactly the declaration target on which it is
written.

```telos
class formatter {
  @timed
  format(_ value: Int) -> String { ... }

  format(_ value: Float) -> String { ... }
}
```

The attribute on the `Int` declaration does not apply to the `Float`
declaration merely because both share a selector.

For multi-arm entries, each source declaration retains its own target identity.
A future explicit whole-route-set target would require a separately specified
target category.

## 6. Class-wide mediation

A class-level dynamic attribute implements:

```telos
trait DynamicClassBehavior<R> {
  bindClass(
    _ target: ClassTarget<R>,
    _ context: DynamicClassContext<R>,
  ) -> Unit
}
```

Example:

```telos
@logged
class service {
  find(_ id: Id) -> Item { ... }
  save(_ item: Item) -> Unit { ... }
}
```

`interceptAll` ranges only over the effective interceptable declarations in
that class's publication closure. It does not subscribe to hypothetical
post-publication members.

## 7. Receiver-local state without receiver disclosure

Stateful mediation obtains an opaque handle during binding:

```telos
let slot = context.layout<BreakerState>(#state)
context.intercept(
  breakerIntercept<R>(
    self.failures,
    self.resetAfter,
    slot,
  )
)
```

At runtime:

```telos
let state = invocation.layoutGetOrInit(
  self.slot,
  || { BreakerState(self.failures, self.resetAfter) },
)
```

Only the runtime-created `DeclarationInvocation<R,S,Site,Arm>` can resolve
that slot against the current hidden receiver. The receiver itself is never
returned to the dynamic interceptor.

This avoids both:

- ambient "current receiver" state, which is reentrancy-sensitive; and
- exposing proxy/dispatch target identity, which would violate accepted
  Invocation opacity.

## 8. Runtime dynamism that remains legal

An installed declaration interceptor may:

- retry after runtime failures;
- inspect clocks/timeouts;
- consult feature flags or services;
- maintain lock/breaker/reactive/cache state;
- start/commit/rollback transactions;
- emit metrics/logging/tracing;
- enforce authorization;
- choose among statically compatible strategies;
- call `proceed` zero, one, or many times.

Those decisions affect runtime behavior, not structural declaration shape.

## 9. Target-specific argument rewriting belongs elsewhere

A `DeclarationIntercept<R>` implementation is deliberately generic over
runtime S/Site/Arm. Cross-cutting policies such as logging, retry, timing,
transactions, synchronization, authorization and reactive effect tracking fit
that model.

A behavior that must statically know the declaration's exact argument Pack in
order to rewrite values should use `ImplementationDerive`, where the target
is `CallableTarget<R,A,Out>` and the implementation transform directly
receives A/Out.

This keeps runtime mediation surface-polymorphic rather than smuggling
installation-time declaration types into arbitrary caller surfaces.

## 10. Runtime errors and result contract

Current Telos does not encode a typed `raises E` clause in a callable
signature.

A declaration interceptor must nevertheless preserve successful result typing:
its method returns `Arm::Result`.

Runtime errors follow ordinary Telos error semantics. An interceptor may catch,
retry, transform, or raise errors exactly as ordinary Telos code may.

Libraries requiring statically explicit failure types should declare
`Result<T,E>`.

This proposal does not fabricate an effect system.

## 11. Proceed multiplicity

Accepted Invocation already permits repeatable proceed.

| Attribute | Typical proceed count |
|---|---:|
| `@logged` | one |
| `@timed` | one |
| `@retry(every: 13s, maximum: 5)` | one or more |
| feature gate | zero or one |
| memoization | zero or one |
| circuit breaker | zero or one |

The type system protects argument/result contracts. Library specifications may
add stronger multiplicity/idempotency laws.

## 12. Forbidden late mutation

No API here supports:

```telos
service.addAttribute(retry(3))
service.removeAttribute(#retry)
service.defineMethod(...)
```

Third-party runtime wrapping of an already-published object remains a
Proxy/capability operation.

## 13. Final and intrinsic operations

This proposal follows accepted dispatch semantics: `final` limits replacement
but is not itself a mediation bypass.

Compiler-owned operations with no interceptable arm, or whose semantic owner
forbids mediation, cannot be dynamic-attribute targets.

## 14. Representation and performance

Undecorated sends need no attribute-specific untyped Message or heap allocation.

For decorated sends an implementation may:

- virtualize nonescaping `DeclarationInvocation` and underlying Invocation;
- keep argument Packs as call-frame views;
- compile declaration-slot access to a known host-layout projection;
- canonicalize stateless attribute values;
- use one frozen mediation descriptor per target/class.

No late-installation epoch is required because topology freezes before
publication.

## 15. Dynamic invariants

| ID | Rule |
|---|---|
| ATTR-DYNAMIC-PREBIND | runtime behavior is bound before publication |
| ATTR-DYNAMIC-DECL-TARGET | installation references an existing nominal declaration target |
| ATTR-DYNAMIC-SURFACE-POLYMORPHIC | runtime handler receives the actual caller surface S |
| ATTR-DYNAMIC-INVOCATION-REUSE | declaration mediation retains accepted Invocation Site/Arm/proceed semantics |
| ATTR-DYNAMIC-NO-SURFACE | binding never widens or rewrites structural surfaces |
| ATTR-DYNAMIC-NO-ERASURE | ordinary typed calls are not erased for mediation |
| ATTR-DYNAMIC-RESULT | handler returns selected `Arm::Result` |
| ATTR-DYNAMIC-RECEIVER-OPAQUE | hidden receiver authority is not exposed |
| ATTR-DYNAMIC-OWN-STATE | receiver-local state access requires runtime host proof and an application-owned slot |
| ATTR-DYNAMIC-NO-LATE-MUTATION | published declarations cannot be re-decorated |
