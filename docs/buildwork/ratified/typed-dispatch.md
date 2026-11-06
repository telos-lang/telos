# Typed dispatch

Status: ratified within the future proposal, revised 2026-11-06.
Builds on [surfaces.md](surfaces.md), [selectors.md](selectors.md) and
[reified-types.md](reified-types.md).

Goal: every route is either proven at compile time or checked exactly at the
boundary. No path delivers a value of the wrong type.

## Send kinds

| Kind | Condition | Guarantee | Runtime cost |
|---|---|---|---|
| Proven | static receiver `S`, `S \|= Accepts<Sel, G>` | args and result checked statically | none |
| Unproven | static receiver `S`, selector not in `S::Surface` | compile error, even if dNU is overridden | — |
| Selecting | proven send to a multi-arm set ([route-sets.md](route-sets.md)) | arguments and result proven; arm chosen at runtime | none when directly bound, otherwise one arm selection |
| Dynamic | receiver `Dynamic`, or `Message#sendTo(_:)` | exact entry check and result check | one cached verdict per (receiver `TypeId`, send site) |

Send typing follows the dispatch phases (SURF-TYPING-MATCHES-DISPATCH).

## Override variance

- **DSP-OVERRIDE-VARIANCE.** Applies to a subclass override, and to an `impl`
  member checked against its trait requirement:
  - the selector is identical;
  - parameters are contravariant;
  - results are covariant;
  - a generic override has the same number of type parameters, with equivalent
    bounds (ROUTE-EQUAL-BOUNDS, [surfaces.md](surfaces.md)).

  Anything else is a compile error. Route sets apply this through
  ROUTE-OVERRIDE-SUB ([route-sets.md](route-sets.md)), where a marked `overload`
  arm may narrow a parameter.
- **DSP-MUTABLE-INVARIANT.** A mutable component's type is invariant across
  overrides, because its getter is covariant and its setter contravariant.
- Generic classes compose with declared constructor variance. A type
  parameter at a position its declared variance doesn't permit is rejected.

## The send site

Every send site has an interned constant recording what the caller's compiler
knows: the selector, the route's type arguments `G`, the argument pack type
`A`, and the expected result type `R`.

- All of these are ground (REIFY-FRAME). A generic sender has one constant per
  reified frame instantiation.
- `A` holds static types, in the pack's slot order. A `Dynamic` argument
  contributes `Any`.
- `R` is `Any` when the result is unused, is used as a receiver, or the caller
  is dynamic.
- `G` is empty for monomorphic routes and
  for Dynamic sends, whose type arguments are fixed at entry
  (DSP-DYNAMIC-GENERIC-INFER).
- The constant is a VM detail, not a Telos type. Telos code sees it through
  `Message<A, R>`.

## `Message<A, R>`

A message is indexed by the **caller's** types, not the receiver's surface. A
miss means the receiver has no route for the selector, so only the caller's
types exist to index by.

```telos
/// A send, typed by what the caller knows: A is its argument pack, R the result it
/// expects. Covariant in A and R. The data constructor stays internal.
intrinsic data Message<A: CompletePack<Type>, R> internal(
  selector: Selector,
  /// The route's type arguments. See "The send site".
  typeArguments: PositionalPack<TypeDescriptor>,
  arguments: A,
)

/// The top of the family, for holding any message.
type AnyMessage = Message<Pack<***: Any>, Any>

impl<A: CompletePack<Type>, R> Message<A, R> {
  /// Builds a message from Telos code. See MSG-OF-CHECKED.
  native Self.of(_ selector: Selector, ***arguments: A) -> Result<Message<A, R>, ArgumentError>
  /// The caller's static argument types, read from the reified A. Survives upcasting.
  native argumentTypes -> PositionalPack<TypeDescriptor>
  /// The caller's expected result type, read from the reified R. Survives upcasting.
  native expects -> TypeDescriptor
  /// For Setter and SubscriptSet selectors, the assigned value; otherwise None.
  native assigned -> Option<Any>
  /// Exact checked view of the arguments as pack type `B`, using their reified types.
  /// The error is `TypeError(site: Argument(selector, slot))`.
  native decode<B: CompletePack<Type>>() -> Result<B, TypeError>
  /// Sends this message as a Dynamic send. This is the only erased send entry point.
  /// The result is checked against the reified R (DSP-RESULT-EXPECTS).
  native sendTo(_ receiver: Any) -> R
}
```

- **MSG-CALLER-TYPED.** Every message built by the VM has the `A` and `R` of
  its send site. Upcasting to `AnyMessage` loses only static information,
  because the instance keeps its reified type arguments (REIFY-CONSTRUCTION).
- **MSG-ASSIGNED-IN-PACK.** A setter's value is the final positional entry of
  `arguments`, as in `CallShape`. The selector still keeps it out of the slots
  (SEL-SETTER-VALUE-EXTERNAL). `assigned` is a derived view.
- **MSG-OF-CHECKED.** `Message.of` is the only way to build a message outside
  the VM.
  - It fails with `ArgumentError` when the arguments' shape doesn't match the
    selector's slots.
  - `R` comes from the expected type at the call, and is `Any` if nothing
    constrains it.
  - `typeArguments` is empty.

`AnyMessage` relies on pack subtyping (PACK-SUB in [surfaces.md](surfaces.md)).

## `perform`

```telos
impl Object {
  /// Typed reflective send, typed exactly as the static send of `C::Sel`.
  /// The call key `C` is inferred from the selector and the arguments, as for a direct call.
  perform<C>(_ selector: C::Sel, ***arguments: C::Arguments) -> C::Result
    where C |= Call<Self>
}
```

`perform` has only this typed form. A second `perform(_ message: Message)` would
shadow it: `x.perform(#area)` forms the selector `perform(_)`, and exact-first
lookup would select the `Message` entry. Erased sends use `Message#sendTo(_:)`.

## dNU

```telos
impl Object {
  /// Default: raise MessageNotUnderstood(receiver: self, sent: message).
  native doesNotUnderstand<A: CompletePack<Type>, R>(_ message: Message<A, R>) -> R
}
```

- dNU runs only on a terminal miss (`DSP-DNU-ONLY-ON-MISS`). Overrides add
  nothing to `Surface`.
- **DNU-RESULT-TYPED.** An override must return `R`. Since `R` is abstract in
  the body, it can only get one through:
  - a reified test (`x is R`);
  - a checked decode into `R`;
  - `sendTo`, or a super call;
  - raising, since `Never <: R`.

  Returning an unchecked value is a compile error. Native overrides, which the
  checker can't see into, are still checked by the VM (DSP-RESULT-EXPECTS).
- **DNU-GENERIC-FORM.** Every override uses this generic form, as
  DSP-OVERRIDE-VARIANCE requires. The native `Tuple` and `Module` overrides
  migrate to it.
- An override can't know its argument types statically, since they are the
  caller's. It reads arguments through `message.decode<B>()`. Pattern sugar for
  `decode` is deferred.
- **DNU-LINT.** Overriding `doesNotUnderstand` in a module without `Dynamic`
  interop triggers a lint that points to `forward`, `Proxy.of` or
  `Interceptor`. dNU overrides remain legal, for `Dynamic` interop and module
  hooks.

```telos
class ConfigNode {
  private let value: Json

  doesNotUnderstand<A: CompletePack<Type>, R>(_ message: Message<A, R>) -> R {
    match value.field(message.selector.name) {
      Some(child) => child.decode<R>().get()
      None => super.doesNotUnderstand(message)
    }
  }
}

let config: Dynamic = ConfigNode(document)
let port: Int = config.server.port     // `.server` has R = Any; `.port` has R = Int
```

## Boundary checks

These are always on: they are part of the semantics, not a debug aid.

- **DSP-DYNAMIC-GENERIC-INFER.** A Dynamic send to a generic route fixes `G`
  by exact first-order matching of the declared parameter types against the
  arguments' reified types:
  - a type parameter matched at exactly one type takes that type
    (`List<T>` against `List<Int>` gives `T = Int`);
  - a type parameter that is unmatched, or matched at two different types,
    takes its bound, and a bound `T |= Tr` with a dispatchable `Tr` means `any Tr`
    (GEN-INFER-ANY, [core-traits.md](core-traits.md));
  - unions are never synthesized.

  The result is deterministic and cacheable per (receiver `TypeId`, argument
  `TypeId`s). The usual entry and result checks then run against the
  substituted types.
- **DSP-DYNAMIC-INFER-SHARED.** This generic-inference operation is shared by
  Dynamic sends, `MethodTable.resolveDynamic`, and reflective queries that
  report which Dynamic route would run. Reflection does not reproduce the
  algorithm independently.
- **DSP-DYNAMIC-ENTRY-CHECKED.** A Dynamic send checks each argument and any
  assigned value against the declared parameter types, after substituting the
  receiver's reified type arguments and the route's `G` (REIFY-ENTRY-SUBST).
  The test is exact (REIFY-TYPETEST). Protocol-typed parameters are tested with the route's
  declaring module as viewer (VIEW-SITES, ROUTE-VIEWER).
- **DSP-ROUTE-MISS-TYPEERROR.** If the selector entry exists but no arm admits
  a Dynamic call, the route-set diagnostic frontier produces `TypeError` using
  ROUTE-DIAG-*. This is not dNU; dNU handles an absent selector entry.
- **DSP-RESULT-EXPECTS.** A result crossing from a dynamic route into typed
  code is checked exactly against the caller's `R`. A failure raises
  `TypeError(site: Result(…))`. This covers `Message#sendTo`,
  `DynamicMethod#invoke` and native dNU overrides. Protocol-typed results are tested with the
  sending module as viewer.

Because of VALUE-TYPE-STABLE, these checks are complete. Values need no
checking wrappers and no deferred re-checks.

## Cost model

- A proven send performs no runtime checks. One exception: DSP-NEVER-CLASS-SIDE.
- **DSP-NEVER-CLASS-SIDE.** A class-side send whose receiver is a type parameter reified as
  `Never` raises `TypeError`, since there is no class value to receive it (COND-NEVER-CLASS,
  [route-sets.md](route-sets.md)). It is the only way a proven send fails.
- For a Dynamic send, the inline-cache entry keyed on (receiver `TypeId`,
  send site) stores a route-set head/effective entry. A selected arm is cached
  only when the key or a secondary guard includes the runtime argument-type
  information needed to distinguish arms. One permitted arrangement is a
  receiver cache followed by an argument-`TypeId` decision cache; cache
  representation is not semantic behavior.
  - `proven`, when the site's argument types are subtypes of the substituted
    parameter types and the route's result is a subtype of `R`;
  - otherwise, the inferred `G` and the slots that still need a check.
- Subtype results are memoized per `TypeId` pair. A cache hit allocates
  nothing.
- A `Message` is allocated only when one is needed, as on a miss. Its type
  arguments come from the send-site constant.

## Invariants

| ID | Statement |
|---|---|
| DSP-OVERRIDE-VARIANCE | overrides and impl members: parameters contravariant, results covariant, generic arity and bounds equal; route sets through ROUTE-OVERRIDE-SUB |
| DSP-MUTABLE-INVARIANT | mutable component types are invariant across overrides |
| DSP-NEVER-CLASS-SIDE | a class-side send on a `Never`-reified parameter raises `TypeError`; the one exception to proven sends not failing |
| DSP-UNPROVEN-REJECTED | a static send of a selector not in `S::Surface` is a compile error, regardless of dNU |
| MSG-CALLER-TYPED | VM-built messages carry their send site's `A` and `R`; upcasting loses only static information |
| MSG-ASSIGNED-IN-PACK | a setter's value is in `arguments`; `assigned` is a derived view |
| MSG-OF-CHECKED | `Message.of` is the only construction path outside the VM, and it checks the shape against the selector |
| DSP-DYNAMIC-GENERIC-INFER | Dynamic sends fix `G` by exact matching, otherwise by bounds; no synthesized unions |
| DSP-DYNAMIC-INFER-SHARED | Dynamic sends and reflective resolution use the same generic inference service |
| DSP-DYNAMIC-ENTRY-CHECKED | Dynamic sends check arguments exactly against substituted parameter types |
| DSP-ROUTE-MISS-TYPEERROR | a route-set arm miss uses ROUTE-DIAG-* and lowers to `TypeError`, not dNU |
| DSP-RESULT-EXPECTS | dynamic-to-typed results are checked exactly against the caller's `R` |
| DNU-RESULT-TYPED | a dNU override's result type is `R`, checked at compile time; native overrides are checked by the VM |
| DNU-GENERIC-FORM | every dNU override is generic in `A` and `R` |
| DNU-LINT | dNU overrides outside `Dynamic`-interop modules are linted |
