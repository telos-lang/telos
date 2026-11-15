# Typed invocation and interception

Status: ratified within the future proposal, revised 2026-11-07. Builds on
[surfaces.md](surfaces.md) (including its call keys),
[typed-dispatch.md](typed-dispatch.md) and
[reified-types.md](reified-types.md).

Interception is fully typed, generic routes included. No interception path
builds an untyped `Message` or passes through dNU (INT-NO-ERASURE). There is
no interception syntax: interceptors are ordinary traits, and proxies are
ordinary classes.


## `Invocation` and `Proceed`

An intercepted call preserves two typed facts. `Site` is the initiating
caller's call key; `Arm` is the exact route arm selected by the proxy stub.
They share the selector and generic instantiation, but their argument packs may
differ because caller types do not become more precise merely because runtime
selection did. Their selector is always the caller's exact selector. If the
selected implementation came from a rest declaration, that fact belongs to
method/declaration metadata and never replaces `Site::Sel` or `Arm::Sel`.

```telos
/// VM-constructed typed interception capability.
/// Site is the initiating caller key; Arm is the exact selected route arm.
primitive class Invocation<S, Site, Arm> is Object
  where Site |= Call<S>, Arm |= Call<S>
{
  /// Checked view of the already-evaluated arguments at the selected arm's pack.
  native arguments -> Arm::Arguments

  const selector -> Selector { Site::Sel }
  const typeArguments -> PositionalPack<TypeDescriptor> { … }

  native proceed() -> Arm::Result
  native proceed(with arguments: Arm::Arguments) -> Arm::Result

  /// Performs the ordinary target send directly. This does not semantically
  /// invoke the target's public `perform` member.
  native forward(to target: S) -> Arm::Result

  /// Caller-site message. Runtime arm narrowing never rewrites its A or R.
  native message -> Message<Site::Arguments, Site::Result>
}

/// Delivers the selected arm to the wrapped target. Captures are opaque.
primitive class Proceed<S, Arm> is Function where Arm |= Call<S> {
  native callWith(_ arguments: Arm::Arguments) -> Arm::Result
}
```

- **INT-SELECTOR-EXACT.** `Site::Sel`, `Arm::Sel` and
  `Invocation.selector` always denote the concrete exact call selector.
  Rest-backed resolution changes the selected declaration, never the call key.
- **INT-SITE-ARM.** `Invocation<S, Site, Arm>` is VM-constructible only when
  `Site |= Call<S>`, `Arm |= Call<S>`, `Site::Sel == Arm::Sel`,
  `Site::Generics == Arm::Generics`, `Arm` is the declared arm actually
  selected for the evaluated arguments, and `Arm::Result <: Site::Result`.
  This is compiler/runtime construction evidence, not a user-extensible trait.
- **INT-INVOCATION-OPAQUE.** `Invocation` is an identity-bearing capability
  object. Target, interceptor, selected-route metadata and continuation captures
  are runtime-private state; only its declared typed accessors are reflectable.
- **INT-INVOCATION-INTERNAL-CONSTRUCTION.** User source cannot construct an
  `Invocation` or choose its `Site` or `Arm` indices.
- **INT-INVOCATION-NO-UNWRAP.** Reflection never exposes the continuation's
  captures, target or interceptor.
- **INT-MESSAGE-CALLER.** `Invocation.message` is indexed by the initiating
  caller's static argument and result types. Selecting a narrower runtime arm
  does not change `argumentTypes` or `expects` (MSG-CALLER-TYPED).
  Its `typeArguments` are the already-fixed `Site::Generics`
  (MSG-G-STATE), including a `G` inferred at a Dynamic/proxy boundary before
  interception.
- `selector` and `typeArguments` are derived from the keys, never stored as
  independently mutable state.
- `Invocation` is invariant in `S`, `Site` and `Arm`.
- `Proceed` may be called zero or more times and may escape. Each call starts
  an ordinary target send and captures the world current at that call
  (WORLD-PROCEED-LIVE). `forward(to)` does the same.
- **INT-REIFIED.** Inside a handler, `S`, `Site` and `Arm` are ground at
  runtime (REIFY-FRAME), so their type descriptors are total.


## Interceptors and transformers

```telos
trait InterceptSend<S> {
  interceptSend<Site, Arm>(around invocation: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= Call<S>, Arm |= Intercepted<S>
}

trait TransformSend<S, T> {
  transformSend<Site, Arm>(around invocation: Invocation<S, Site, Arm>)
    -> Rekey<Arm, T>::Result
    where Site |= Call<S>, Arm |= Intercepted<S>, Rekey<Arm, T> |= Call<T>
}
```

- **INT-PARAMETRIC.** Genericity over `Arm` prevents an unchecked value from
  being fabricated as `Arm::Result`. A handler may obtain such a value from
  `proceed` or `forward(to)`, from selector/argument refinement, or from
  any ordinary checked construction, decode or reified type test that proves
  the value has `Arm::Result`. The invariant is type safety, not an exhaustive
  list of source expressions.
- **INT-TRANSFORM-KEYS.** For a `Transformer<S, T>`, `T` has exactly the
  selectors of `S`, with the same generic arity and one corresponding arm per
  source arm (ROUTE-TRANSFORM-KEYS). `Rekey<Arm, T>` is arm-specific; it
  never replaces caller `Site`.
  - Only potentially interceptable routes may differ. Surface-final and sacred
    entries remain unchanged. A hidden target-final entry also requires
    identical mapping, checked at construction and preserved across publication
    (FIN-TRANSFORM-PRESERVES).
  - A mapped entry must remain well-formed (ROUTE-MAP).
- `Intercept<S>` is the special case where the exposed surface remains `S`.
- With `T = MapResults<S, F>`, SURF-MAP-REKEY reduces the selected transformed
  result to `F<Arm::Result>`:

  ```telos
  type Attempted<T> = Result<T, AnyError>
  
  data Catching()
  impl<S> TransformSend<S, MapResults<S, Attempted>> for Catching {
    transformSend<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Attempted<Arm::Result>
      where Site |= Call<S>, Arm |= Intercepted<S>
    {
      || { inv.proceed() }.attempt()
    }
  }
  ```

```telos
data Timing()

impl<S> Intercept<S> for Timing {
  intercept<Site, Arm>(around invocation: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= Call<S>, Arm |= Intercepted<S>
  {
    let start = Clock.monotonic.now
    let result = inv.proceed()
    System.print("\(inv.selector) took \(Clock.monotonic.now - start)")
    result
  }
}

data RedactDebug()

impl Intercept<Renderer> for RedactDebug {
  intercept<Site, Arm>(around invocation: Invocation<Renderer, Site, Arm>) -> Arm::Result
    where Site |= Call<Renderer>, Arm |= Intercepted<Renderer>
  {
    match Arm::Sel {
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
  native Self<T, I>(for target: T, via interceptor: I) -> T::Surface
    where I |= Intercept<T::Surface>

  native Self.transforming<T, U, X>(_ target: T, via transformer: X) -> U
    where U |= Protocol, X |= Transform<T::Surface, U>
}
```


- **INT-STUB-PER-ROUTE.** Proxy synthesis preserves both parts of a surface:
  one ordinary stub serves each routable exact entry (including its whole
  route set), and one rest-capable stub serves each routable symbolic rest
  clause. A rest stub preserves the incoming exact selector, resolves its
  declaration shape, performs ordinary generic/least-arm selection, and
  constructs exact `Site`/`Arm` keys; the handler never receives a
  `sum(*)`-style pseudo-selector. The proxy must not expand one rest
  declaration into infinitely many exact methods.
  The generated type cache includes requested surface, viewing authority,
  exact/rest stub shape, synthesis mode and every world-sensitive structural
  input. Target allocation identity is not part of that key. Generic stubs use
  the shared Dynamic-G kernel when the initiating send did not already fix
  `G`. `respondsTo` observes exact stubs only; `understands`, typed method
  acquisition and ordinary dispatch also observe rest stubs. Inline caches
  key by the incoming exact selector.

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
  /// Closed-surface proxy: only P's non-universal entries receive stubs.
  native Self.attenuate<P, T>(_ value: T) -> P::Surface::Closed where T::Surface <: P::Surface
}
```

- Static views such as `Readonly<Account>` are for API hygiene. `attenuate`
  is for authority.
- Universal `Any` operations remain operations on the proxy value itself
  (PROT-ANY-BASE); they do not restore omitted authority. Typed
  `perform<C>` is well-formed only for a call key in the attenuated surface,
  while an erased `Message#sendTo` for an omitted selector reaches the
  proxy's terminal miss.
- Authority holds even under total reflection, because of REFL-NO-UNWRAP.

## Runtime representation and allocation

`Invocation` and `Proceed` have logical Object semantics, but their physical
representation need not allocate on every intercepted send.

- **INT-ARGUMENT-VIEW.** A proxy stub may expose already-evaluated arguments
  through an allocation-free view of the active call window.
- **INT-MESSAGE-LAZY.** `Invocation.message` materializes a `Message` only
  when evaluated.
- **INT-NONESCAPE-VIRTUAL.** Proven-nonescaping invocation capabilities may
  remain virtual/frame-local.
- **INT-ESCAPE-PROMOTE.** Escape or observable identity promotes required state
  to GC-traced storage; no dead stack pointer/index survives.
- **INT-PROCEED-REPEATABLE.** Representation choices never make `Proceed`
  one-shot.
- **INT-TARGET-RESELECTS.** Each `proceed` or `forward` performs an ordinary
  target send; target dispatch may select a more-specific arm and
  ROUTE-MONOTONE keeps `Arm::Result` sound.
- **INT-GC-REENTRY-ROOT.** Runtime-native capability state is temporarily rooted
  across guest re-entry until reachable from ordinary GC roots.

- **INT-KEY-RUNTIME.** At capture the VM builds `Site` and `Arm` as ground
  runtime call keys (a runtime-only typing overlay node, never portable).
  `Site` carries the caller's complete pack and result from the caller
  `Message<A, R>`; `Arm` carries the selected arm's instantiated lanes and
  declared result and also satisfies `Intercepted<S>`. Both share `S`, the
  exact selector and the `G` fixed before arm selection. `around` runs under
  `G = <Site, Arm>` (preceded by `S` when the published binder carries it),
  so `Arm::Result` reduces through the key and `C |= Call<S>` is decided from
  the key alone. Construction selects the arm itself; callers never supply
  arm contracts.
- **INT-KEY-SEL-VALUE.** `P::Sel` for a type parameter with `P |= Call<S>` is
  an executable value: the checker records a call-key selector resolution, and
  the compiler emits `LoadCallKeySelector`, which reads the selector from the
  key bound to `P` and fails closed on any other binding. The instruction
  belongs to executable schema 6 / portable bytecode ABI 5.

A no-op nonescaping interceptor may therefore execute with zero heap
allocations for Pack, Message, Invocation and Proceed. Observable `===`
identity forces materialization.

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
| INT-NO-ERASURE | interception never builds an untyped Message and never uses dNU |
| INT-SITE-ARM | every invocation preserves caller Site and exact selected Arm with one selector/G and Arm::Result <: Site::Result |
| INT-PARAMETRIC | generic Arm typing prevents unchecked fabrication of Arm::Result |
| INT-REIFIED | S, Site and Arm are ground and reflectable inside handlers |
| INT-MESSAGE-TYPED | Invocation.message retains caller Site argument/result types |
| INT-MESSAGE-CALLER | selected-arm narrowing never rewrites Message argumentTypes or expects |
| INT-TRANSFORM-KEYS | transformers map selected Arm through Rekey without replacing Site |
| INT-STUB-PER-ROUTE | proxies have one typed stub per routable entry and preserve Site plus Arm |
| INT-RESULT-IS-SURFACE | proxy constructors return a surface type, never nominal target type |
| INT-INVOCATION-OPAQUE | Invocation is an identity-bearing VM capability object |
| INT-INVOCATION-INTERNAL-CONSTRUCTION | user code cannot forge Invocation state |
| INT-INVOCATION-NO-UNWRAP | reflection cannot expose invocation/continuation captures |
| INT-ARGUMENT-VIEW | selected arguments need not materialize a Pack |
| INT-MESSAGE-LAZY | Message allocation occurs only if Invocation.message is evaluated |
| INT-NONESCAPE-VIRTUAL | nonescaping invocation capabilities may be virtualized |
| INT-ESCAPE-PROMOTE | escaping or identity-observed capabilities promote to traced storage |
| INT-PROCEED-REPEATABLE | Proceed remains zero-or-more-call |
| INT-TARGET-RESELECTS | proceed/forward are ordinary live target sends |
| INT-GC-REENTRY-ROOT | runtime-native capability state is rooted across guest re-entry |
| INT-KEY-RUNTIME | Site and Arm are VM-built ground call keys sharing S, selector and fixed G |
| INT-KEY-SEL-VALUE | `P::Sel` on a call-key parameter reads the bound key's exact selector |
| REFL-NO-UNWRAP | no reflective path reaches proxy target/interceptor/continuation captures |
| FIN-NOT-INTERCEPTED | target-effective final members bypass handlers |
| PROXY-AUTHORITY | stubs carry creator authority and creating module is viewer |
