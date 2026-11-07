# Typed dispatch

Status: ratified within the future proposal, revised 2026-11-07.
Builds on [surfaces.md](surfaces.md), [selectors.md](selectors.md) and
[reified-types.md](reified-types.md).

Goal: every route is either proven at compile time or checked exactly at the
boundary. No path delivers a value of the wrong type.

An ordinary or other live send captures one latest published `DispatchWorld` at
its boundary. All behavior-sensitive steps use that world; a nested send is a
new operation ([WORLD-ONE-SEND](route-sets.md#dispatch-worlds)).

- **DSP-WORLD.** Lookup, conditional applicability, generic inference, route
  selection, access/finality checks and every behavior-dependent cache for one
  send use that same captured world.

## Send kinds

| Kind | Condition | Guarantee | Runtime cost |
|---|---|---|---|
| Proven | static receiver `S`, `S \|= Accepts<Sel, G>` | args and result checked statically | none |
| Unproven | static receiver `S`, selector not in `S::Surface` | compile error, even if dNU is overridden | — |
| Selecting | proven send to a multi-arm set ([route-sets.md](route-sets.md)) | arguments and result proven; arm chosen at runtime | none when directly bound, otherwise one arm selection |
| Dynamic | receiver `Dynamic`, or `Message#sendTo(_)` | exact entry check and result check | world-guarded entry cache plus argument-type decision/verdict cache when G or arm choice depends on arguments |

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
knows: the exact selector, caller argument pack type `A`, expected result
type `R`, and any route type arguments `G` already fixed by static typing.
A compatible rest declaration may handle that selector after exact lookup
misses, but the send-site selector itself is never rewritten.

- All statically recorded type information is ground (REIFY-FRAME). A generic
  sender has one constant per reified frame instantiation.
- `A` holds caller-static types in pack slot order. A `Dynamic` argument
  contributes `Any`.
- `R` is `Any` when the result is unused, used only as a Dynamic receiver,
  or otherwise unconstrained by a typed caller.
- A statically typed generic send records its fixed `G`. A monomorphic send
  records the empty pack.
- A Dynamic send site does **not** invent a static `G`. If runtime lookup finds
  a generic entry, the operation fixes one `G` under
  DSP-DYNAMIC-GENERIC-INFER before arm selection. That operation-local `G`
  becomes observable only if a later capability/message is materialized after
  successful entry resolution (MSG-G-STATE).
- The constant is a VM detail, not a Telos type. Telos code observes the
  caller contract through `Message<A, R>`.

## `Message<A, R>`

A message is indexed by the **caller's** types, not the receiver's surface. A
miss means the receiver has no route for the selector, so only the caller's
types exist to index by.

```telos
/// A send, typed by what the caller knows: A is its argument pack, R the result it
/// expects. Covariant in A and R. The data constructor stays internal.
intrinsic data Message<A: CompletePack<Type>, R> internal(
  selector: Selector,
  /// Route type arguments already fixed for this represented operation.
  /// Empty means "none fixed"; a future send may infer G if the destination entry is generic.
  typeArguments: PositionalPack<TypeDescriptor>,
  arguments: A,
)

/// The top of the family, for holding any message.
type AnyMessage = Message<Pack<***: Any>, Any>

impl<A: CompletePack<Type>, R> Message<A, R> {
  /// Builds a message from Telos code. See MSG-OF-CHECKED.
  native Self.of(_ selector: Selector, ***arguments: A) -> Result<Message<A, R>, ArgumentError>
  /// Caller-static argument types in value/slot order, read from reified A.
  /// Labels are not duplicated here: they remain in selector.slots.
  native argumentTypes -> PositionalPack<TypeDescriptor>
  /// The caller's expected result type, read from the reified R. Survives upcasting.
  native expects -> TypeDescriptor
  /// For Setter and SubscriptSet selectors, the assigned value; otherwise None.
  native assigned -> Option<Any>
  /// Exact checked view of the arguments as pack type `B`, using their reified types.
  /// The error is `TypeError(site: Argument(selector, slot))`.
  native decode<B: CompletePack<Type>>() -> Result<B, TypeError>
  /// Sends this message through the Dynamic boundary.
  /// A carried nonempty typeArguments pack is fixed G; otherwise a generic
  /// destination infers G with DSP-DYNAMIC-GENERIC-INFER.
  /// The result is checked against reified R (DSP-RESULT-EXPECTS).
  native sendTo(_ receiver: Any) -> R
}
```

- **MSG-SELECTOR-EXACT.** `Message.selector` is always the exact operation
  sent by the caller. Rest resolution changes only which declaration handles
  it; messages never carry `*`, `**` or `***` as selector slots.
- **MSG-CALLER-TYPED.** Every message built by the VM has the `A` and `R` of
  its initiating caller site. Upcasting to `AnyMessage` loses only static
  information because the instance retains its exact reified indices
  (REIFY-CONSTRUCTION).
- **MSG-ARGUMENT-TYPE-VECTOR.** `argumentTypes` is an ordered vector of the
  component types of `A`, not a second encoding of call shape. Positional/
  labeled identity comes from `selector.slots`; setter/subscript assigned
  value position follows MSG-ASSIGNED-IN-PACK. The reified `A` remains the
  authority for `decode<B>()`.
- **MSG-G-STATE.** `typeArguments` means “`G` already fixed for the represented
  operation,” not “`G` known statically at the original source site.”
  - statically typed generic send or successful intercepted generic send:
    carried fixed `G`;
  - monomorphic operation: empty;
  - terminal Dynamic selector miss: empty, because no effective entry existed
    from which to infer route generics;
  - `Message.of`: empty by construction.
  Runtime arm selection may narrow `Arm`, but never rewrites an already fixed
  `G`.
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
impl Any {
  /// Typed reflective send, typed exactly as the static send of `C::Sel`.
  /// The call key `C` is inferred from the selector and the arguments, as for a direct call.
  perform<C>(_ selector: C::Sel, ***arguments: C::Arguments) -> C::Result
    where C |= Call<Self>
}
```

`perform` has only this typed form. A second `perform(_ message: Message)` would
shadow it: `x.perform(#area)` forms the selector `perform(_)`, and exact-first
lookup would select the `Message` entry. Erased sends use `Message#sendTo(_)`.

## dNU

```telos
impl Any {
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
    match message.selector.baseName {
      Some(name) => match value.field(name) {
        Some(child) => child.decode<R>().get()
        None => super.doesNotUnderstand(message)
      }
      None => super.doesNotUnderstand(message)
    }
  }
}

let config: Dynamic = ConfigNode(document)
let port: Int = config.server.port     // `.server` has R = Any; `.port` has R = Int
```

## Boundary checks

These are always on: they are part of the semantics, not a debug aid.

- **DSP-DYNAMIC-GENERIC-INFER.** A Dynamic generic send infers one `G` for
  the effective route set, after conditional filtering and before arm selection.
  The shared kernel uses the captured world and exact runtime argument types:
  1. Structurally match each surviving arm's uninstantiated parameter templates
     against the arguments. Collect exact observations for each parameter only
     through matching outer constructors: `List<T>` against `List<Int>` observes
     `T = Int`; `Set<T>` against `List<Int>` observes nothing. Bare `T` observes
     the whole argument type. Apply the same rule recursively to supported slot
     shapes, including labels and rest packs.
  2. Aggregate observations across the set. One unique observed type becomes the
     argument; no observation or conflicting observations use the parameter's
     bound. A dispatchable trait bound `T |= Tr` falls back to `any Tr`
     (GEN-INFER-ANY). Never synthesize a union.
  3. Validate the uniform bounds. Failure is an entry failure; do not try another
     `G`. Substitute the same `G` into every surviving arm, then use ordinary
     least-arm selection. No admitting arm is a route `TypeError`; no effective
     selector after conditional filtering is a terminal miss.

  **DYN-G-SET-LEVEL**, **DYN-G-BEFORE-SELECT**, **DYN-G-ORDER-INDEPENDENT**,
  **DYN-G-OBSERVE**, **DYN-G-AGGREGATE**, **DYN-G-ONE-SUBSTITUTION** and
  **DYN-G-NO-BACKTRACK** name these requirements. Source and canonical traversal
  order cannot change the result. Cache verdicts only under WORLD-CACHE with the
  exact receiver, argument types and any relevant send-site context.

  For example, across a hypothetical well-formed set, `List<T>` against `List<Int>` observes `Int`, while an incompatible `Set<T>` template contributes no observation. If distinct surviving observations for `T` are `Int` and `String`, use the bound once; do not try either observation as a fallback. A filtered-out conditional arm contributes nothing.
- **DSP-DYNAMIC-INFER-SHARED / DYN-G-SHARED-KERNEL.** Dynamic sends,
  `MethodTable.resolveDynamic`, Dynamic family activation, proxy generic
  stubs and reflective queries use the same inference kernel whenever no `G`
  is already fixed. `Message#sendTo` also uses it when
  `message.typeArguments` is empty; a nonempty carried `G` instead takes
  fixed-G resolution and is never silently re-inferred. Reflection does not
  reproduce either algorithm independently.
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
- For a Dynamic send, the world-guarded inline-cache entry keyed on (receiver `TypeId`,
  send site) stores a route-set head/effective entry. A selected arm is cached
  only when the key or a secondary guard includes the runtime argument-type
  information needed to distinguish arms. One permitted arrangement is a
  receiver cache followed by an argument-`TypeId` decision cache; cache
  representation is not semantic behavior.
  - `proven`, when the site's argument types are subtypes of the substituted
    parameter types and the route's result is a subtype of `R`;
  - otherwise, the inferred `G` and the slots that still need a check.
- Subtype/membership queries may use REIFY-RELATION-CACHE. The shared cache is
  bounded and evictable; a hot hit should allocate nothing, but retention is
  not semantic behavior.
- A `Message` is allocated only when one is needed, as on a miss or through
  `Invocation.message`. Its `A/R` come from the caller contract; its
  `typeArguments` follow MSG-G-STATE and may therefore come from the
  operation's runtime-fixed `G`, not only from the static send-site constant.

## Invariants

| ID | Statement |
|---|---|
| DSP-WORLD | one live send uses one captured DispatchWorld for every behavior-sensitive phase |
| DSP-CACHE-ENTRY | receiver/site caches may retain effective entry/head, not argument-dependent arm verdict alone |
| DSP-CACHE-ARG-TYPES | selected-arm verdicts include/guard on runtime argument type identities |
| DSP-CACHE-G | cached Dynamic generic inference includes the argument identities/observations determining G |
| DSP-CACHE-WORLD | behavior-dependent dispatch caches are world-owned, keyed or guarded |
| DSP-OVERRIDE-VARIANCE | overrides and impl members: parameters contravariant, results covariant, generic arity and bounds equal; route sets through ROUTE-OVERRIDE-SUB |
| DSP-MUTABLE-INVARIANT | mutable component types are invariant across overrides |
| DSP-NEVER-CLASS-SIDE | a class-side send on a `Never`-reified parameter raises `TypeError`; the one exception to proven sends not failing |
| DSP-UNPROVEN-REJECTED | a static send of a selector not in `S::Surface` is a compile error, regardless of dNU |
| MSG-CALLER-TYPED | VM-built messages carry their initiating caller site's A and R; upcasting loses only static information |
| MSG-ARGUMENT-TYPE-VECTOR | argumentTypes is the component-type vector; selector slots preserve labels and A remains decode authority |
| MSG-G-STATE | Message.typeArguments carries already-fixed G; empty means no G is fixed for a future generic send |
| MSG-ASSIGNED-IN-PACK | a setter's value is in `arguments`; `assigned` is a derived view |
| MSG-OF-CHECKED | `Message.of` is the only construction path outside the VM, and it checks the shape against the selector |
| DSP-DYNAMIC-GENERIC-INFER | Dynamic sends fix `G` by exact matching, otherwise by bounds; no synthesized unions |
| DSP-DYNAMIC-INFER-SHARED | every Dynamic/reflective path with no fixed G uses one generic inference service; carried fixed G is preserved |
| DSP-DYNAMIC-ENTRY-CHECKED | Dynamic sends check arguments exactly against substituted parameter types |
| DSP-ROUTE-MISS-TYPEERROR | a route-set arm miss uses ROUTE-DIAG-* and lowers to `TypeError`, not dNU |
| DSP-RESULT-EXPECTS | dynamic-to-typed results are checked exactly against the caller's `R` |
| DNU-RESULT-TYPED | a dNU override's result type is `R`, checked at compile time; native overrides are checked by the VM |
| DNU-GENERIC-FORM | every dNU override is generic in `A` and `R` |
| DNU-LINT | dNU overrides outside `Dynamic`-interop modules are linted |
