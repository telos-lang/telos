# Authority and reflection

Status: proposed 2026-11-05.

## Authority

| Holding | Allows | Doesn't allow |
|---|---|---|
| a `Proto` | creating new objects from it | anything on existing objects |
| an object | sending its surface | changing it, reaching its handle or parent |
| a `Live` | changing that object, spawning children | reaching its parent's handle |

- **PROTO-HANDLE-SEPARATE.** No path, reflective or otherwise, leads from an object to
  its handle. A proto object uses the same opaque generated-capability discipline as the
  proxy model, so ordinary reflection cannot unwrap handler/node state. The node holds no
  reference to the handle.
- **PROTO-NO-ASCEND.** A handle gives no access to its parent's handle. `parentSurface`
  is descriptive only.
- **PROTO-PROTO-NO-AUTHORITY.** A `Proto` holds sections, and no reference to any object
  it created. Bodies still have whatever authority their closures captured, which is
  visible at the definition (PROTO-CAPTURE-VISIBLE).
- **PROTO-BODY-AUTHORITY.** A body runs with the authority of the module that wrote it,
  as closures do. It receives `me` at type `S`, never a handle, unless its author
  captured one explicitly.
- **PROTO-PUBLIC.** All proto entries are public in v1 (PROTO-S-PROVIDABLE). So a proto
  object's surface doesn't depend on the viewing module.

## Interaction with interception

`Capability.attenuate` and `Proxy` apply to proto objects as to any object under the authoritative rules in `docs/spec/lang/dispatch/typed-interception.md`.

```telos
let readOnly = Capability.attenuate<protocol { radius -> Float }>(unit)
let timed = Proxy<protocol { radius -> Float }>(of: unit, via: Timing())
```

- A stacked proxy's target is the inner capability object, and each generated proxy's stubs are chosen from its explicit promised surface `S`.
- `final` has no interception-bypass semantics. If a proto/proxy surface exposes a non-reserved final route, that route is mediated normally; omission from an attenuated surface remains confinement by missing stub.
- Handing out a proxy doesn't hand out mutation authority, since that requires `Live`.
- A running body's `me` is the proto object, not an outer proxy. Self-sends from a body
  bypass a proxy wrapped around that object from outside, as with any proxied object.

## `object` declarations

An `object` declaration is a closed, statically compiled singleton with a
non-inheritable attached class (TDR-0104).

- **PROTO-OBJECT-ENDPOINT.** An `object` can't be a delegation parent, since its bodies
  would run with `self` being a second inhabitant of a singleton type. `spawn` exists
  only on `Live`, so the types enforce this. An `object` can be a slot's value, and a
  body can forward to it by hand.

## Reflection

| Query on proto object `x` | Answer |
|---|---|
| `TypeDescriptor.of(x)` | `Surface(…)` with `P`'s entries and an open tail |
| `x is protocol { … }` | `P <:` that protocol. The answer never changes. |
| `x is Closed<…>` | always false |
| `x.respondsTo(sel)` | whether `sel` is in `P` |
| `x.class` | the stub class for `P`, shared by all objects with that surface |
| `x.class.methods` | stubs, each `ImplementationKind::ProxyStub` |
| `x.class.superclass` | what any proxy's is. No proto parent appears. |

- **PROTO-OPEN-TYPE.** A proto object's reified row always has an open tail. No v1
  operation would invalidate a closed row. It stays open so that later growth doesn't
  break a promised exact type. [deferred.md](deferred.md) relies on this.
- **PROTO-IS-STABLE.** In v1, a type test on a proto object gives the same answer for
  its whole lifetime (PROTO-SURFACE-FIXED). Only a passing test staying true is a
  forward promise (PROTO-V1-NOT-PROMISED).
- **PROTO-NO-CHAIN-LEAK.** No query on an object reveals that it has a parent, which
  parent, or whether an entry is own or inherited. Only the handle can say.
- **PROTO-NO-CLASS-MOVE.** A proto object's class never changes. The proto clauses in
  REIFY-CLASS-CHANGE and REFL-NO-SUPERCLASS-SET therefore aren't needed
  ([ratified-impact.md](ratified-impact.md)).

## Handle queries

| Query | Answer |
|---|---|
| `live.surface` | the object's surface `P` |
| `live.ownEntries` | entries implemented on this object. Each `origin` is `None`. |
| `live.parentSurface` | the actual current parent's surface, or `None` |

`parentSurface` reports the actual parent, which may be narrower than `PP`. It's a
descriptor, not a capability.

## Families and methods

- **Virtual families** work unchanged. `&x.render(_)` activates by sending to `x`
  (FAM-VIRTUAL), and FAM-TYPED-NO-MISS holds because surfaces are fixed.
- **Static forms** don't apply. The typed result of `Behavior#>>` and
  `Meta<C>#method(_)` need a static class, and proto objects have none. `x.class >> pattern`
  still runs the runtime route and gives an inspectable `AnyMethodFamily`.
- **Reflective exact families.** `x.class.boundMethodFamily<P>(…)` captures a stub.
  FAM-SNAPSHOT-FROZEN then freezes only the stub, not the proto chain behind it. So a
  frozen family doesn't freeze delegation, just as with any proxy. Base-call decorators
  over proto objects use `overrides`.

## Conversions into typed generics

Surfaces don't carry trait conformance (PROT-NOT-CONFORMANCE). A proto object can't be
passed where `T |= Tr` is required. The v1 route is an adapter:

```telos
class ShapeDisplay {
  private let shape: Shape
  forward Shape to shape
}
impl Display for ShapeDisplay { … }
```

[deferred.md](deferred.md) covers `with<Tr>`.


## Dispatch authority note

This proposal does not own generic proxy, finality, Family, Method or Message
semantics. Those are imported from:

- `docs/spec/lang/dispatch/typed-interception.md`;
- `docs/spec/lang/dispatch/typed-callables.md`;
- `docs/spec/lang/objects/final-members.md`.

Any older proto wording that implies target-final bypass, target-derived proxy
shape, `Rekey`, or untyped handler delivery is superseded by those
authoritative specifications.
