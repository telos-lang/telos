# `proto`: prototype-based inheritance

Status: ratified within the future proposal on 2026-11-05. Proposed target
package: `packages/proto`. Builds on
[../ratified/surfaces.md](../ratified/surfaces.md),
[../ratified/typed-dispatch.md](../ratified/typed-dispatch.md),
[../ratified/typed-interception.md](../ratified/typed-interception.md),
[runtime typing reflection](../../../../spec/lang/reflection/runtime-typing.md)
and [closure-labels.md](../../../../spec/lang/callables/closure-labels.md). Nothing here
has been compiled, and the
soundness argument below is a sketch, not a proof.

Prototypes with live object delegation, in two layers:

1. **`Proto<P, Q, U>`** is an immutable description of shape and behavior.
2. **`Live<P, Q>`** is the management handle of a live object.

The governing rule: **a mutation may fail, but a proven send cannot.** Every
mutation is checked before it commits, so sends need no checks.

## Layer 1: `Proto`

A `Proto` tracks three rows:

- **`P`:** what the object provides.
- **`Q`:** what its bodies need from `self`.
- **`U`:** what its bodies need from the parent (`Resend`).

```telos
/// Immutable. Invariant in P (variance could hide a final entry). Contravariant in Q and U.
data Proto<P, Q, U> internal(/* entries */)
  where P |= Protocol, Q |= Protocol, U |= Protocol

impl Proto {
  native Self.empty -> Proto<protocol {}, protocol {}, protocol {}>
}

impl<P, Q, U> Proto<P, Q, U> where P |= Protocol, Q |= Protocol, U |= Protocol {
  /// Read-only slot.
  slot<Sel: Selector, V>(_ name: Sel, _ initial: V)
    -> Proto<Merge<P, Entry<Sel, () -> V>>, Q, U>
  /// Writable slot. A write through a descendant creates that descendant's own copy.
  mutable<Sel: Selector, V>(_ name: Sel, _ initial: V)
    -> Proto<Merge<P, Merge<Entry<Sel, () -> V>, Entry<SetterOf<Sel>, (V) -> Unit>>>, Q, U>
  /// Writable slot. A write through a descendant changes the declaring object.
  shared<Sel: Selector, V>(_ name: Sel, _ initial: V)
    -> Proto<Merge<P, Merge<Entry<Sel, () -> V>, Entry<SetterOf<Sel>, (V) -> Unit>>>, Q, U>
  /// The body's first parameter is self; its type becomes a requirement.
  method<Sel: Selector, S, ***A, R>(_ name: Sel, _ body: (S, ***A) -> R)
    -> Proto<Merge<P, Entry<Sel, (***A) -> R>>, Merge<Q, S>, U>

  replaceSlot<Sel: Selector, V>(_ name: Sel, _ initial: V)
    -> Proto<Override<P, Entry<Sel, () -> V>>, Q, U>
  replaceMethod<Sel: Selector, S, ***A, R>(_ name: Sel, _ body: (S, ***A) -> R)
    -> Proto<Override<P, Entry<Sel, (***A) -> R>>, Merge<Q, S>, U>
  /// As replaceMethod, and the body may call the parent's implementations.
  overriding<Sel: Selector, S, V, ***A, R>(_ name: Sel, _ body: (S, Resend<V>, ***A) -> R)
    -> Proto<Override<P, Entry<Sel, (***A) -> R>>, Merge<Q, S>, Merge<U, V>>

  /// Mixes in a dispatchable trait's provided members. Its surface joins Q.
  with<Tr>() -> Proto<Merge<P, Tr::Provided>, Merge<Q, Tr::Surface>, U>
  /// Static composition, with the parent captured by value. self is preserved.
  extend<P2, Q2, U2>(_ parent: Proto<P2, Q2, U2>)
    -> Proto<Override<P2, P>, Merge<Q, Q2>, U2>
    where P2 <: U
  /// Sends D's routable entries to the slot's current value, with self = that value.
  forwarding<Sel: Selector, D>(to slot: Sel)
    -> Proto<Merge<P, Routed<D>>, Merge<Q, Entry<Sel, () -> D>>, U>

  /// A new object with no parent. Purely compile-time checked.
  build() -> P where P <: Q, protocol {} <: U
}
```

Authoring can't fail at runtime. A `Proto` is a safe value to share: it grants no
authority over any object.

- **PROTO-ROUTE-SHAPE.** A selector's kind and slots must match its route. A
  mismatch is a compile error.
- **PROTO-FINAL-KEPT.** A `replace*`, `overriding` or `extend` that would replace a
  final entry is a compile error. On `Live`, the runtime check against actual rows
  also enforces this.
- **PROTO-MERGE-REQS.** Requirements combine with `Merge`, so two bodies needing
  different routes for one selector are a compile error. A route meet may come later
  without breaking anything.

```telos
let shape = Proto.empty
  .method(#describe(), |me: protocol { area -> Float }| { "area \(me.area)" })

shape.build()                         // compile error: P lacks `area -> Float`

let circle = shape
  .mutable(#radius, 1.0)
  .method(#area, |me: protocol { radius -> Float }| { 3.14159 * me.radius * me.radius })

let unit = circle.build()
let bad = circle.replaceSlot(#radius, "wide").build()   // compile error: `area` needs a Float

let renderer = Proto.empty
  .method(#render(_, debug), |me: protocol {}, doc: Document, debug flag: Bool| { … })
```

## Layer 2: `Live`

Self's mirror split, applied to authority:

- **The object** is plain and typed by its surface. Holding it lets you use it.
- **The handle** is `Live<P, Q>`. Holding it lets you change the object.

```telos
native class Live<P, Q> where P |= Protocol, Q |= Protocol {
  /// A new parentless object. It may have unmet requirements, like a Self traits object.
  native Self.of(_ proto: Proto<P, Q, protocol {}>) -> Live<P, Q>

  /// A new object delegating to this live object.
  native spawn<P2, Q2, U2>(_ own: Proto<P2, Q2, U2>)
    -> Live<Override<P, P2>, Merge<Q, Q2>>
    where P <: U2
  /// A new object with the same parent and copies of the own slot values.
  native clone() -> Live<P, Q>

  /// Adds entries in place as one atomic change.
  native define<P2, Q2, U2>(_ fragment: Proto<P2, Q2, U2>) -> Live<Merge<P, P2>, Merge<Q, Q2>>
  /// Replaces entries in place. Each new route must be a subtype of the actual one.
  native redefine<P2, Q2, U2>(_ fragment: Proto<P2, Q2, U2>)
    -> Live<Override<P, P2>, Merge<Q, Q2>>
  /// Drops an own entry, if its route equals the inherited one.
  native clearOwn<Sel: Selector>(_ name: Sel) -> Live<P, Q>
  native setParent<P2, Q2>(_ parent: Live<P2, Q2>) -> Live<P, Q>

  /// The object itself, at its surface type. It makes the object concrete.
  native object() -> P where P <: Q

  native surface -> SurfaceDescriptor
  native ownEntries -> SurfaceDescriptor
  native parentSurface -> Option<SurfaceDescriptor>
}

/// Calls the parent's implementations, keeping self. V is what the body needs.
native primitive class Resend<V> where V |= Protocol {
  native send<C>(_ selector: C::Sel, ***arguments: ***C::Arguments) -> C::Result
    where C |= Call<V>
}
```

```telos
let shapeLive = Live.of(shape)                      // unmet need: no object() yet
let circleLive = shapeLive.spawn(
  Proto.empty
    .mutable(#radius, 1.0)
    .method(#area, |me: protocol { radius -> Float }| { 3.14159 * me.radius * me.radius })
)

let unit = circleLive.object()
let copy = circleLive.clone().object()              // Self-style instance
let big = circleLive.spawn(Proto.empty).object()    // JavaScript-style instance

big.radius                                          // 1.0: read through the parent
unit.radius = 2.0
big.radius                                          // 2.0: live
big.radius = 5.0                                    // big's own copy; unit stays 2.0
big.describe()                                      // shape's body with self = big

shapeLive.define(Proto.empty.method(#kind, |me: protocol {}| { "shape" }))
if big is protocol { kind -> String } { big.kind }  // now true

shapeLive.define(Proto.empty.method(#corners, |me: protocol { sides -> Int }| { … }))
// raises ShapeConflict: concrete descendants have no `sides`. Nothing changes.

let loud = circleLive.spawn(
  Proto.empty.overriding(#describe(), |me: protocol {}, up: Resend<protocol { describe() -> String }>| {
    up.send(#describe()) + "!"
  })
)
```

**State pattern by reparenting.** `self` is preserved, and the check confirms that
the new parent keeps the surface:

```telos
connectionLive.setParent(openState)
```

### Semantics

| Feature | Behavior |
|---|---|
| Lookup | own entries, then the parent chain, by ordinary dispatch |
| `self` in an inherited body | the receiver (late-bound) |
| `slot` | read through the chain; no setter |
| `mutable` | read through the chain until written; a write creates an own copy |
| `shared` | one location on the declaring object; a write through any descendant changes it |
| `Resend#send` | starts at the parent of the object holding the running body, keeping `self` (as `super` does) |
| `clone` | same parent; own slots copied shallowly; children aren't copied |
| Removal | none in general. `clearOwn` needs equal routes. A raising body hides an entry soundly. |

### Invariants on live objects

An object becomes **concrete** at its first `object()` or `build()`, and stays so.
Other objects may have unmet requirements. They can be spawned from but not used.

- **PROTO-CLOSED.** A concrete object's actual surface always satisfies its actual
  requirements, and its parent's surface satisfies its `U`.
- **PROTO-MONOTONE.** Every mutation leaves an object's surface a subtype of the old
  one. It may add entries or narrow routes, and never removes them. Existing
  references stay valid, and an `is` test that passed stays true.
- **PROTO-ATOMIC.** A mutation checks the object and all concrete descendants first.
  On failure it raises `ShapeConflict` and changes nothing.
- **PROTO-ACTUAL-ROWS.** Checks read actual rows, never static types. Hiding `x: Int`
  by upcasting and then adding `x: String` is therefore rejected.
- **PROTO-NO-CYCLE.** `setParent` rejects a parent whose chain contains the object.
- **PROTO-OPEN-TYPE.** A proto object's surface and reified row always have an open
  tail, so `x is Closed<…>` is always false. A closed type would break PROTO-MONOTONE.

Static types are lower bounds. Growth becomes visible through `is` or a newer handle.

`object()` can raise `ShapeConflict` when an alias of the handle has already added an
unmet requirement. The static check can't see this, so PROTO-CLOSED is checked here too.

```telos
data ShapeConflict {
  MissingRequirement(selector: Selector, required: CallableSignature)
  RouteNotSubtype(selector: Selector, actual: CallableSignature, proposed: CallableSignature)
  FinalEntry(selector: Selector)
  ParentMissing(selector: Selector, required: CallableSignature)
  ParentCycle
  ShadowDiffers(selector: Selector)
}
impl Error for ShapeConflict { message -> String { … } }
```

### Authority

- **PROTO-HANDLE-SEPARATE.** No path, reflective or otherwise, leads from an object
  to its handle. A client given an object can't mutate or reparent it.
- **PROTO-NO-ASCEND.** A handle gives no access to its parent's handle.
  `parentSurface` is descriptive only.
- **PROTO-WRITE-LOCAL.** A `mutable` write never changes an ancestor. Only a slot
  declared `shared` can, and that is visible at the declaration.
- `Capability.attenuate` and `Proxy.of` apply to proto objects as to any object.

## Runtime model

Delegation is ordinary class inheritance over synthesized classes. There is no new
dispatch path (P1), and dNU is never involved.

- **PROTO-CLASS-CHAIN.** Each object's class is synthesized, keyed by
  (parent object, own shape, body code). Its superclass is the parent's class. Late-bound
  `self`, inline caches and `Resend` reuse normal dispatch and `super`.
- **PROTO-SHARED-CLASS.** Objects with the same key share a class, like Self's maps.
  Capturing closures store their captures per object, so class count is bounded by
  structure and not by closure values.
- **Mutation** moves objects to new classes, walks descendants through weak child
  links, and invalidates affected caches.
- **Cost.** A send costs what any send costs, though many shapes at one site make it
  megamorphic. A mutation is linear in descendants. Neither is measured.

## `object` declarations

An `object` declaration is a closed, statically compiled singleton with a
non-inheritable attached class (TDR-0104).

- **PROTO-OBJECT-ENDPOINT.** An `object` can't be a delegation parent, since its
  bodies would run with `self` = a second inhabitant of a singleton type. `spawn`
  exists only on `Live`, so the types enforce this. An `object` can fill any slot its
  surface satisfies, and can be a forwarding target.

## Restrictions in this version

- One parent, plus trait mixins. Multiple parents need conflict rules, disambiguated
  `Resend`, and synthesized stubs beyond the class chain.
- No rest-capable entries, pending probe `07`.
- Public entries only, pending probe `12`.
- Generic routes come only from traits, using the kernel bound rule (probe `11`).
- No self-returning methods, since they need recursive types in `<:`.
- `with<Tr>` takes dispatchable traits only.

## Soundness sketch

1. Each body type-checks against its own `S`, and `Q` includes every `S`.
2. `build()` and `object()` require `P <: Q`, and `Resend` needs are met by `P <: U`
   at `spawn`.
3. PROTO-CLOSED holds at all times for concrete objects, because PROTO-ATOMIC
   re-establishes it before any mutation commits.
4. So every self-send in a running body has a route, and every `Resend` has a target.
5. PROTO-MONOTONE keeps each existing reference's type a supertype of the actual
   surface, so a proven send through it finds a route that is a subtype.

Failures therefore happen at mutation points, never at sends.

## Language additions required

| Addition | Purpose |
|---|---|
| Closure labels ([closure-labels.md](../../../../spec/lang/callables/closure-labels.md)) | labeled routes as closures |
| `Entry<Sel, R>` | one-entry row with a computed key |
| `SetterOf<Sel>` | type-level selector function, possibly a `const` |
| `Tr::Provided` | the provided part of a trait's surface |
| `Routed<D>` | known entries of `D::Surface` that are neither final nor sacred |
| Typed class synthesis primitive | synthesized classes, with bodies checked against routes through their reified types |
| `(***A) -> R` and `***A` binders | spelling unconfirmed (probe CS-06) |
| SURF-SUB-MONOTONE | proposed in probe `05`; required here |

## Invariants

| ID | Statement |
|---|---|
| PROTO-ROUTE-SHAPE | a selector's kind and slots must match its route |
| PROTO-FINAL-KEPT | final entries can't be replaced, statically or at runtime |
| PROTO-MERGE-REQS | requirements combine with `Merge` |
| PROTO-CLOSED | concrete objects always satisfy their actual requirements |
| PROTO-MONOTONE | mutations leave a surface a subtype of the old one |
| PROTO-ATOMIC | mutations check first, and change nothing on failure |
| PROTO-ACTUAL-ROWS | mutation checks read actual rows |
| PROTO-NO-CYCLE | parent chains have no cycles |
| PROTO-OPEN-TYPE | proto surfaces and reified rows are always open |
| PROTO-HANDLE-SEPARATE | no path leads from an object to its handle |
| PROTO-NO-ASCEND | a handle gives no access to its parent's handle |
| PROTO-WRITE-LOCAL | only a `shared` slot lets a write reach an ancestor |
| PROTO-CLASS-CHAIN | delegation is class inheritance over synthesized classes |
| PROTO-SHARED-CLASS | classes are keyed by structure, not closure values |
| PROTO-OBJECT-ENDPOINT | an `object` declaration can't be a delegation parent |
