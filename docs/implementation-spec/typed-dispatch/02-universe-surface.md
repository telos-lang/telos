# Universe dispatch surface

Target declarations for `packages/universe/src`. Declarations are transcribed
from the owning semantic documents; when this page and an owner differ, the
owner wins. Doc comments are omitted here but are mandatory in source.

General requirements:

- **IMPL-TD-U-NO-DYNAMIC-CORE.** No signature in `any.telos`, `message.telos`,
  `proxy.telos` or `callable/*.telos` mentions `Dynamic`. Erased entry points
  take `Any` (or `Message<...>`) and return a checked `R`.
  *Owners:* SUITE-BOUNDARIES-CLOSED, checked-boundaries.md.
  *Done when:* `rg -n 'Dynamic' packages/universe/src/{any,message,proxy}.telos packages/universe/src/callable` returns only doc text.
- **IMPL-TD-U-NO-PLACEHOLDER-BODY.** No mediation constructor is implemented by
  a source body that returns its input (`{ target }`, `{ value }`). Every
  mediation constructor is `native` and reaches generated-type synthesis.
  *Owners:* capabilities.md, transformers.md, ARCH-GEN-ADMIT-BEFORE-CONSTRUCT.
  *Done when:* G-U1 and G-U2 tests (06, M3/M5) pass.

## `any.telos`: the reserved root set

Exactly these routed entries, no others (ROOT-RESERVED-SET):

```telos
primitive class Any {
  final primitive class -> Behavior                         // sealed
  native toString -> String
  const native ==(_ other: Any) -> Bool
  const native !=(_ other: Any) -> Bool
  native matches(_ other: Any) -> Bool
  final primitive send<C>(
    _ selector: C::Sel,
    with arguments: C::Arguments,
  ) -> C::Result
    where C |= Call<Self>                                  // sealed
  native doesNotUnderstand<
    TSel <: Selector,
    A <: Pack<***: Any>,
    R,
  >(_ message: Message<TSel, A, R>) -> R
  final primitive methodFor(_ selector: Selector)
    -> Option<MethodDescriptor>                            // sealed

  // compiler-owned, no surface entry
  final const intrinsic is<B>(_ target: TestOf<B>) -> Bool
  final const intrinsic ===(_ other: Any) -> Bool
}
```

- **IMPL-TD-U-ROOT-REMOVE.** Delete `understands(_)`, `respondsTo(_)`, untyped
  `send(_, ***args)` and `send(message:)` from `Any`; delete `Object#name`;
  move `hash` to the hashing capability (`Hashable` or the owning trait) and
  remove it from `Object`. Every Universe and test caller is migrated:
  `x.respondsTo(#s)` / `x.understands(#s)` become `x understands s` (static
  refinement) or `x.class.surface.resolves(#s)` (observation);
  `x.send(#s, a)` becomes typed `x.send(#s, with: (a))` or
  `Message(for:with:)` + `message.send(to: x)` at a checked boundary.
  *Owners:* ROOT-RESERVED-SET, SURF-UNDERSTANDS-INTRINSIC, surfaces.md.
  *Done when:* `rg -n 'respondsTo|\.understands\(|send\(message:' packages tests` is empty outside migration notes.
- **IMPL-TD-U-ROOT-SEALED.** `class`, `send(_, with)` and `methodFor(_)` are
  `final` and additionally recognized by selector identity as sealed
  (see IMPL-TD-SEM-ROOT-VALIDATE). `final` alone is not the sealing mechanism.

## `message.telos`

```telos
intrinsic data Message<
  +TSel <: Selector,
  +A <: Pack<***: Any>,
  +R,
> internal(
  selector: TSel,
  typeArguments: PositionalPack<TypeDescriptor>,
  arguments: A,
)

type AnyMessage = Message<Selector, Pack<***: Any>, Any>

// construction is checked: arity, labels, rest shape and slot membership
Message(for selector: TSel, with arguments: A)
  -> Result<Message<TSel, A, R>, ArgumentError>

impl Message {
  native argumentTypes -> PositionalPack<TypeDescriptor>
  native expects -> TypeDescriptor
  native assigned -> Option<Any>
  native decode<B: Pack<***: Any>>() -> Result<B, ArgumentError>
  native send(to receiver: Any) -> R
}
```

- **IMPL-TD-U-MESSAGE-G.** Add `typeArguments`; every VM site that builds a
  `Message` (dNU, `Invocation.message`, `Transformation.message`, checked
  sends) fills it from the fixed `G` of the send. `decode` error type is
  `ArgumentError` (current source says `TypeError`).
  *Owners:* SUITE-G-PRESERVED, typed-dispatch.md Message rules.

## `callable/dispatch.telos`: evidence and mediation traits

```telos
intrinsic trait Behavioral { type Surface |= Protocol; type Associated |= Protocol }
intrinsic trait Protocol { /* intrinsic operators, surfaces.md */ }
intrinsic trait CallShape { type Arguments: CompletePack<Type>; type Result }
intrinsic type OneEntry<Sel: Selector, F>: Protocol

intrinsic trait Responds<Sel: Selector> { type Route }
intrinsic trait Understands<Sel: Selector> { type Route }
intrinsic trait UnderstandsPattern<P: SelectorPattern> { type Surface |= Protocol }
intrinsic trait Accepts<Sel: Selector, G: PositionalPack<Type>> { type Route |= CallShape }
intrinsic trait Applies<Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>> {
  type Route |= CallShape
}

intrinsic trait CallSite<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Arguments: CompletePack<Type>
  type Result
}
intrinsic type CallKey<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
intrinsic trait Call<S> |= CallSite<S> {}
intrinsic trait ArmOf<S> |= CallSite<S> {}
intrinsic trait Intercepted<S> |= ArmOf<S> {}
intrinsic trait MappedArmOf<S, FA: Type -> Type, FR: Type -> Type>
  |= ArmOf<TransformedSurface<S, FA, FR>>
{
  type Source |= ArmOf<S>
}

type TransformedSurface<S, FA: Type -> Type, FR: Type -> Type> =
  S::MapArguments<FA>::MapResults<FR>
intrinsic type MapPack<P: CompletePack<Type>, F: Type -> Type>: CompletePack<Type>
type Same<T> = T
```

`Invocation`, `Proceed`, `Intercept`, `Transformation`, `LowerArguments` and
`TransformSend` are declared exactly as in `lang/dispatch/interception.md` and
`lang/dispatch/transformers.md`. Points that differ from current source:

- `Invocation` bounds are `Site |= CallSite<S>`, `Arm |= Intercepted<S>`.
- `Invocation.selector` is `const selector -> Selector { Site::Sel }` and
  `typeArguments` is `const ... { reifyTypes(Site::Generics) }`; neither reads
  `message`.
- `Invocation.message -> Message<Site::Sel, Site::Arguments, Site::Result>`.
- Add `continuation -> Proceed<S, Arm>` and
  `forward(to target: S, with arguments: Arm::Arguments) -> Arm::Result`.
- `Proceed<S, Arm> is Function where Arm |= ArmOf<S>` with
  `call(with arguments: Arm::Arguments) -> Arm::Result`.
- `TransformSend<S, FA, FR>` replaces `TransformSend<S, T>`; its handler returns
  `ExposedArm::Result`.

- **IMPL-TD-U-REKEY-DELETE.** Delete `Rekey<C, T>` and every use.
  *Owners:* withdrawn `Rekey`, `ROUTE-REKEY`, `SURF-MAP-REKEY`.

## `proxy.telos`

```telos
native class Proxy {
  native Self<S, T, I>(of target: T, via interceptor: I) -> S
    where S |= Protocol, T <: S, I |= Intercept<S>

  native Self.transforming<S, T, FA: Type -> Type, FR: Type -> Type, X>(
    of target: T,
    via transformer: X,
  ) -> TransformedSurface<S, FA, FR>
    where S |= Protocol, T <: S, X |= TransformSend<S, FA, FR>
}

native class Capability {
  native Self.attenuate<S, T>(_ value: T) -> S::Closed
    where S |= Protocol, T <: S
}
```

- **IMPL-TD-U-PROXY-NATIVE.** Delete `Proxy.rawSynthesize`; the constructors are
  native and the VM entry receives the checker-fixed `S` (and `FA`, `FR`,
  handler requirement) as reified call evidence, not as runtime inspection of
  the target's class. Note `transforming` labels its target `of:` (current
  source uses `target:`).

## `callable/*.telos`, `behavior.telos`, `reflect/*`

- **IMPL-TD-U-CALLABLES.** Declare the callable classes exactly as in
  `lang/dispatch/typed-callables.md` (`Method<H,Sel,F>`, `BoundMethod`,
  `Family<+P>`, `UnboundFamily<-S,+P>`, `DynamicFamily`,
  `MethodFamily<-S,+P>`, `BoundMethodFamily<+P>`, `DynamicMethod`,
  `FamilySpec`, `AnyMethodFamily`) and the reflection data exactly as in
  `lang/dispatch/callable-reflection.md` (`MethodDescriptor`, `MethodTable`,
  `MethodSelectionDescriptor`, `MethodResolution`, `Behavior` with `methods`,
  `effectiveMethods`, `surface`, `>>`, `acquire`). The `Behavior` declaration
  owner is `callable-reflection.md`.
- **IMPL-TD-U-SURFACE-DESCRIPTOR.** `SurfaceDescriptor`, `SurfaceEntry` and
  `RestSurfaceEntry` follow `surfaces.md`, including `resolves(_)` and
  `matches(_)` — these are the runtime replacements for `respondsTo`.
