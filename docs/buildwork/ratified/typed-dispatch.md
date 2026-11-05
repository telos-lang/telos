# Typed dispatch

Status: ratified 2026-11-04. Builds on [surfaces.md](surfaces.md),
[selectors.md](selectors.md) and [reified-types.md](reified-types.md).

Goal: every route is either proven at compile time or checked exactly at the
boundary. No path delivers a value of the wrong type.

## Send kinds

| Kind | Condition | Guarantee | Runtime cost |
|---|---|---|---|
| Proven | static receiver `S`, `S \|= Accepts<Sel, G>` | args and result checked statically | none |
| Unproven | static receiver `S`, selector not in `S::Surface` | compile error, even if dNU is overridden | — |
| Dynamic | receiver `Dynamic`, or `Message#sendTo(_:)` | exact entry check and result check | one cached verdict per (receiver `TypeId`, call site) |

Send typing follows the dispatch phases (SURF-TYPING-MATCHES-DISPATCH).

## Override variance

- **DSP-OVERRIDE-VARIANCE.** Applies to a subclass override, and to an `impl`
  member checked against its trait requirement:
  - the selector is identical;
  - parameters are contravariant;
  - results are covariant;
  - a generic override has the same number of type parameters, with bounds
    contravariant.

  Anything else is a compile error.
- **DSP-MUTABLE-INVARIANT.** A mutable component's type is invariant across
  overrides, because its getter is covariant and its setter contravariant.
- Generic classes compose with declared constructor variance. A type
  parameter at a position its declared variance doesn't permit is rejected.

## The sender's view: `SendSignature`

```telos
/// Static shape of a send as the sender's compiler saw it.
/// Interned per call site (or per reified frame instantiation, for generic
/// senders); materialized only when a `Message` is built, as on a miss.
intrinsic data SendSignature internal(
  selector: Selector,
  /// Type arguments of a generic route, explicit or inferred. Empty for monomorphic routes,
  /// and for Dynamic sends, whose route type arguments are inferred at entry.
  typeArguments: PositionalPack<TypeDescriptor>,
  /// Static argument types in slot order: positional, then labeled.
  arguments: PositionalPack<TypeDescriptor>,
  /// Static type of the assigned value, for Setter and SubscriptSet.
  assigned: Option<TypeDescriptor>,
  /// What the caller expects back. `Top` when the result is unused or the caller is dynamic.
  expects: TypeDescriptor,
)
```

- Every descriptor in a `SendSignature` is ground (REIFY-FRAME).
- `SendSignature` is the caller's view of a send. `CallableSignature` is the
  callee's declared shape.

## `Message`

```telos
/// Erased record of a send that keeps the sender's types (MSG-SIGNATURE-RETAINED).
intrinsic data Message internal(
  signature: SendSignature,
  arguments: Pack<***: Any>,
  assigned: Option<Any>,
)

impl Message {
  /// Builds an erased send from Telos code. See MSG-OF-CHECKED.
  native Self.of(_ selector: Selector, ***arguments: Pack<***: Any>) -> Result<Message, ArgumentError>
  selector -> Selector { signature.selector }
  /// Exact checked view of the arguments as pack type `A`, using the arguments' reified types.
  /// The error is `TypeError(site: Argument(selector, slot))`.
  native decode<A: CompletePack<Type>>() -> Result<A, TypeError>
  /// Erased send: a Dynamic send. This is the only erased send entry point.
  native sendTo(_ receiver: Any) -> Any
}
```

- **MSG-OF-CHECKED.** `Message.of` is the only way to build a `Message` outside
  the VM; the data constructor stays `internal`.
  - It fails with `ArgumentError` when the arguments' shape doesn't match the
    selector's slots.
  - For Setter and SubscriptSet selectors, the final argument becomes
    `assigned` (SEL-SETTER-VALUE-EXTERNAL).
  - Its `SendSignature` uses the arguments' reified types and an empty
    `typeArguments`, and `expects` is `Top`.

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
  native doesNotUnderstand(_ message: Message) -> Any
}
```

- dNU runs only on a terminal miss (`DSP-DNU-ONLY-ON-MISS`). Overrides add
  nothing to `Surface`.
- **DNU-RESULT-CHECKED.** The VM checks a dNU override's return value against
  `message.signature.expects`. A failure raises
  `TypeError(site: Result(selector))`.
- An override reads its arguments only through `message.decode<A>()`.
  Pattern sugar for `decode` is deferred.
- **DNU-LINT.** Overriding `doesNotUnderstand` in a module without `Dynamic`
  interop triggers a lint that points to `forward`, `Proxy.of` or
  `Interceptor`. dNU overrides remain legal, for `Dynamic` interop and module
  hooks.

## Boundary checks

These are always on: they are part of the semantics, not a debug aid.

- **DSP-DYNAMIC-GENERIC-INFER.** A Dynamic send to a generic route fixes `G`
  by exact first-order matching of the declared parameter types against the
  arguments' reified types:
  - a type parameter matched at exactly one type takes that type
    (`List<T>` against `List<Int>` gives `T = Int`);
  - a type parameter that is unmatched, or matched at two different types,
    takes its bound;
  - unions are never synthesized.

  The result is deterministic and cacheable per (receiver `TypeId`, argument
  `TypeId`s). The usual entry and result checks then run against the
  substituted types.
- **DSP-DYNAMIC-ENTRY-CHECKED.** A Dynamic send checks each argument and any
  assigned value against the declared parameter types, after substituting the
  receiver's reified type arguments and the route's `G` (REIFY-ENTRY-SUBST).
  The test is exact (REIFY-TYPETEST).
- **DSP-RESULT-EXPECTS.** A result crossing from a dynamic route into typed
  code is checked exactly against `SendSignature.expects`. A failure raises
  `TypeError(site: Result(…))`. This covers dNU overrides and
  `Message#sendTo`.

Because of VALUE-TYPE-STABLE, these checks are complete. Values need no
checking wrappers and no deferred re-checks.

## Cost model

- A proven send performs no runtime checks.
- For a Dynamic send, the inline-cache entry keyed on (receiver `TypeId`,
  call site) stores a verdict:
  - `proven`, when the signature's argument types are subtypes of the
    substituted parameter types and the route's result is a subtype of
    `expects`;
  - otherwise, the inferred `G` and the slots that still need a check.
- Subtype results are memoized per `TypeId` pair. A cache hit allocates
  nothing.

## Invariants

| ID | Statement |
|---|---|
| DSP-OVERRIDE-VARIANCE | overrides and impl members: parameters contravariant, results covariant, generic arity equal |
| DSP-MUTABLE-INVARIANT | mutable component types are invariant across overrides |
| DSP-UNPROVEN-REJECTED | a static send of a selector not in `S::Surface` is a compile error, regardless of dNU |
| MSG-SIGNATURE-RETAINED | every `Message` carries the sender's ground `SendSignature` |
| MSG-OF-CHECKED | `Message.of` is the only construction path outside the VM, and it checks the shape against the selector |
| DSP-DYNAMIC-GENERIC-INFER | Dynamic sends fix `G` by exact matching, otherwise by bounds; no synthesized unions |
| DNU-LINT | dNU overrides outside `Dynamic`-interop modules are linted |
| DSP-DYNAMIC-ENTRY-CHECKED | Dynamic sends check arguments exactly against substituted parameter types |
| DSP-RESULT-EXPECTS | dynamic-to-typed results are checked exactly against `expects` |
| DNU-RESULT-CHECKED | a dNU override's result is checked against `expects` |
