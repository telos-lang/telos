# Typed invocation and interception

Status: ratified within the future proposal, revised 2026-11-06. Builds on
[surfaces.md](surfaces.md) (including its call keys),
[typed-dispatch.md](typed-dispatch.md) and
[reified-types.md](reified-types.md).

Interception is fully typed, generic routes included. No interception path
builds an untyped `Message` or passes through dNU (INT-NO-ERASURE). There is
no interception syntax: interceptors are ordinary traits, and proxies are
ordinary classes.

## `Invocation` and `Proceed`

An invocation is indexed by its surface `S` and its call key `C`. The key
carries the selector, the type arguments, and the route's argument and result
types.

```telos
/// Typed invocation of route `C` against surface `S`. VM-constructed only.
/// Not structural (it holds a callable).
data Invocation<S, C> internal(
  arguments: C::Arguments,
  continuation: Proceed<S, C>,
) where C |= Call<S>

/// Delivers route `C` to the wrapped target. Its captures are not reflectable (REFL-NO-UNWRAP).
native primitive class Proceed<S, C> is Function where C |= Call<S> {
  native callWith(_ arguments: C::Arguments) -> C::Result
}

impl<S, C> Invocation<S, C> where C |= Call<S> {
  const selector -> Selector { C::Sel }
  const typeArguments -> PositionalPack<TypeDescriptor> { … }   // reflect of C::Generics
  proceed() -> C::Result { continuation.callWith(arguments) }
  proceed(with arguments: C::Arguments) -> C::Result { continuation.callWith(arguments) }
  forward(to target: S) -> C::Result { target.perform<C>(C::Sel, ***arguments) }
  /// This invocation as a message, with its types intact (INT-MESSAGE-TYPED).
  message -> Message<C::Arguments, C::Result> { … }
}
```

- `selector` and `typeArguments` are derived from `C`, never stored.
- `Invocation` is invariant in `S` and `C`.
- `Proceed` may be called zero or more times and may escape. Each call is a
  proven send to the target, capturing the world current when called
  (WORLD-PROCEED-LIVE). `forward(to:)` also starts a live send.
- **INT-REIFIED.** Inside a handler, `S` and `C` are ground at runtime
  (REIFY-FRAME), so `TypeDescriptor.reflect<S>()` and similar calls are total.

## Interceptors and transformers

```telos
/// Wraps every routable entry of S without changing its route.
trait Interceptor<S> {
  around<C>(_ invocation: Invocation<S, C>) -> C::Result where C |= Intercepted<S>
}

/// Wraps every routable entry of S, re-typing it to the same route in T.
trait Transformer<S, T> {
  around<C>(_ invocation: Invocation<S, C>) -> Rekey<C, T>::Result
    where C |= Intercepted<S>, Rekey<C, T> |= Call<T>
}
```

- **INT-PARAMETRIC.** `around` is generic over `C`, so by parametricity a
  handler can produce its result only through:
  - `proceed`;
  - `forward(to:)`;
  - a `match C::Sel` arm whose equation has refined `C::Result`
    (CALL-MATCH-REFINES).
- **INT-TRANSFORM-KEYS.** For a `Transformer<S, T>`, `T` has exactly the
  selectors of `S`, with the same generic arity, and one corresponding arm per `S` arm
  (ROUTE-TRANSFORM-KEYS). A mapped entry must stay well-formed (ROUTE-MAP).
  - Only the routes of potentially `Intercepted` entries may differ. Surface-final and sacred entries remain unchanged. A hidden target-final entry also requires identical mapping, checked at construction and preserved across publication (FIN-TRANSFORM-PRESERVES).
  - An example is `Async<S> = MapResults<S, Task>` (SURF-MAP-SKIPS).
  - `Proxy.transforming` checks this, which discharges
    `Rekey<C, T> |= Call<T>` for every stub.
- `Interceptor<S>` is the special case where `T` is `S`.
- With `T = MapResults<S, F>`, SURF-MAP-REKEY lets the result be written
  directly as `F<C::Result>`:

  ```telos
  type Attempted<T> = Result<T, AnyError>

  data Catching()
  impl<S> Transformer<S, MapResults<S, Attempted>> for Catching {
    around<C>(_ inv: Invocation<S, C>) -> Attempted<C::Result> where C |= Intercepted<S> {
      { inv.proceed() }.attempt()
    }
  }
  ```

```telos
data Timing()
impl<S> Interceptor<S> for Timing {
  around<C>(_ inv: Invocation<S, C>) -> C::Result where C |= Intercepted<S> {
    let start = Clock.monotonic.now
    let result = inv.proceed()
    System.print("\(inv.selector) took \(Clock.monotonic.now - start)")
    result
  }
}

data RedactDebug()
impl Interceptor<Renderer> for RedactDebug {
  around<C>(_ inv: Invocation<Renderer, C>) -> C::Result where C |= Intercepted<Renderer> {
    match C::Sel {
      #render(_, debug) => inv.proceed(with: (inv.arguments.0, debug: false))
      _ => inv.proceed()
    }
  }
}
```

## Proxies

A proxy retains its creation-time exposed stub shape. Its target sends use
the world current at invocation, without expanding that shape
(WORLD-PROXY-SHAPE). World-dependent proxy caches obey WORLD-CACHE.

```telos
native class Proxy {
  native Self.of<T, I>(_ target: T, via interceptor: I) -> T::Surface
    where I |= Interceptor<T::Surface>

  native Self.transforming<T, U, X>(_ target: T, via transformer: X) -> U
    where U |= Protocol, X |= Transformer<T::Surface, U>
}
```

- **INT-STUB-PER-ROUTE.** One stub serves each entry, including a whole route set,
  and it keys by the selected arm (ROUTE-STUB-ENTRY, [route-sets.md](route-sets.md)).
  A proxy is a synthesized, non-inheritable class with
  one real method per routable entry of `T::Surface`. `T` is ground at
  runtime. The generated type is cached by the requested surface, viewing authority, stub shape and synthesis mode, plus any world-sensitive structural inputs. Target allocation identity is not part of the key.
  - A monomorphic one-arm stub uses the fixed key `CallKey<S, sel, (), A>`.
  - A generic stub forms `CallKey<S, sel, G, A>` from the send's type arguments
    (from the send site, or by DSP-DYNAMIC-GENERIC-INFER).
  - `respondsTo`, `methodFor` and inline caches all see the stubs.
- **INT-RESULT-IS-SURFACE.** The result type is `T::Surface` (or `U`), never
  the nominal `T`. A proxy is not an instance of `T`'s class and conforms to
  none of `T`'s nominal traits solely because the target has them; it satisfies the promised protocol surface.
- **PROXY-EXACT-GENERATED / REFL-NO-UNWRAP.** `TypeDescriptor.of(proxy)` is the exact generated proxy type, not its static surface. Reflection exposes its opaque generated identity and safe stub surface, never target, interceptor or continuation captures. A miss reports the proxy as receiver.
- **FIN-NOT-INTERCEPTED / FIN-HANDLER-POTENTIAL.** Each stub checks exact target effective finality in the target-send world. A final entry bypasses the handler; a nonfinal entry may reach it. `Intercepted<S>` describes possible handler calls, not a delivery guarantee. A protocol view cannot erase finality.
- **FIN-TRANSFORM-PRESERVES.** Construction of a transforming proxy rejects any exact target-final entry whose mapped route is not semantically identical. World publication preserves this requirement for existing proxies or fails closed. Finality decisions and invocation of the resolved target entry use the same world.
- **Sacred selectors.** Identity selectors are never stubbed or intercepted.
- **`is` and `===`.** These have no surface entry (FIN-INTRINSIC-ABSENT), so no stub exists.
  They test the proxy itself: `p === p` holds, and `p is T` reaches nothing in the target.
- **Misses.** An unknown selector reaches the proxy's ordinary dNU and raises
  `MessageNotUnderstood`.
- **Stacking.** `Proxy.of(Proxy.of(x, via: a), via: b)` runs `b`, then `a`,
  then `x`.
- **PROXY-AUTHORITY.** A proxy's stubs carry the authority of the module that created it, as
  families do (FAM-AUTHORITY-CAPTURED). The compiler passes the call site's module to
  `Proxy.of` and `Proxy.transforming` as the viewer (VIEW-SITES). Cached privileged reflection
  is not permission, and attenuation follows the shared rules in
  [reflection-authority.md](reflection-authority.md). Delegation diagnostics follow
  FAM-ESCAPE-LINT.

## Enforcement: capabilities

```telos
native class Capability {
  /// Exact-surface proxy: only P's entries are routable. Anything else, including
  /// `perform`, reaches the proxy's ordinary dNU and raises.
  native Self.attenuate<P, T>(_ value: T) -> P::Surface::Exact where T::Surface <: P::Surface
}
```

- Static views such as `Readonly<Account>` are for API hygiene. `attenuate`
  is for authority.
- Authority holds even under total reflection, because of REFL-NO-UNWRAP.

## Compile-time delegation: `forward`

```telos
class LoggingRenderer {
  private let target: Renderer
  forward Renderer to target
}
```

1. **Target.** In `forward T to m`, `m` is a field or getter of type `U` with
   `U::Surface <: T::Surface`.
2. **Stubs.** For each routable, required entry of `T::Surface` that is
   accessible and that the class doesn't declare itself, the compiler emits a
   real method whose body is the proven send `m.sel(***arguments)`. A generic
   route gets a generic stub.
3. **Optional entries** are forwarded only if `U` has them required.
4. **Conflicts.** Two `forward` clauses that provide the same selector are an
   error unless the class declares that selector itself.
5. **Sacred selectors** are never stubbed.
6. **Surface.** The class's surface is its declared members plus the
   forwarded ones.
7. **Patterns** combine: `forward Pick<Renderer, #render...> to target`.

## Invariants

| ID | Statement |
|---|---|
| INT-NO-ERASURE | interception never builds an untyped `Message` and never uses dNU |
| INT-PARAMETRIC | `around` is generic over `C`; its result comes only from `proceed`, `forward(to:)` or a refined match arm |
| INT-REIFIED | `S` and `C` are ground and reflectable inside handlers |
| INT-MESSAGE-TYPED | `Invocation.message` is a `Message<C::Arguments, C::Result>` |
| INT-TRANSFORM-KEYS | a transformer preserves selectors and generic arity; only `Intercepted` routes may change |
| INT-STUB-PER-ROUTE | proxies are synthesized classes with one typed stub per routable entry |
| INT-RESULT-IS-SURFACE | `Proxy.of` and `Proxy.transforming` return a surface type, never the nominal target type |
| REFL-NO-UNWRAP | no reflective path from a proxy to its target, interceptor or continuation captures |
| FIN-NOT-INTERCEPTED | final members bypass interceptors and transformers |
| PROXY-AUTHORITY | stubs carry their creator's authority, and the creating module is the viewer |
