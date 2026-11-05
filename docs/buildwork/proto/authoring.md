# Authoring: `Proto`

Status: proposed 2026-11-05. Module: `proto`.

A `Proto` is an immutable description of behavior and slots. It grants no authority
over any object.

## The three rows

- **`S`:** the declared self type. Every body in this `Proto` receives `me: S`.
- **`P`:** the entries this `Proto` provides.
- **`U`:** the entries its overrides need from the parent.

A section's keys choose entries from `S`, and each route comes from `S`. Authors state
a route once, in the protocol.

```telos
/// Immutable. Invariant in all parameters (PROTO-PROTO-INVARIANT).
data Proto<S, P, U> internal(/* sections */)
  where S |= Protocol, P |= Protocol, U |= Protocol
```

## Construction

```telos
impl Proto {
  /// An empty fragment. S must satisfy PROTO-S-PROVIDABLE.
  Self.of<S>() -> Proto<S, protocol {}, protocol {}> where S |= Protocol
}

impl<S, P, U> Proto<S, P, U> where S |= Protocol, P |= Protocol, U |= Protocol {
  /// Read-only slots. Each initializer runs once per object declaring the slot.
  lets<B>(_ inits: B)
    -> Proto<S, Add<P, S::Surface::PickKeys<B>>, U>
    where B <: S::Surface::Inits::AllOptional

  /// Writable slots. A write through a descendant creates that descendant's own copy.
  vars<B>(_ inits: B)
    -> Proto<S, Add<P, S::Surface::PickSlots<B>>, U>
    where B <: S::Surface::VarInits::AllOptional

  /// Writable slots. A write through a descendant changes the declaring object.
  shared<B>(_ inits: B)
    -> Proto<S, Add<P, S::Surface::PickSlots<B>>, U>
    where B <: S::Surface::VarInits::AllOptional

  /// Bodies. Each receives self first.
  methods<B>(_ bodies: B)
    -> Proto<S, Add<P, S::Surface::PickKeys<B>>, U>
    where B <: S::Surface::Bodies<S>::AllOptional

  /// Bodies that receive self, then the implementation they override.
  overrides<B>(_ bodies: B)
    -> Proto<S, Add<P, S::Surface::PickKeys<B>>, Add<U, S::Surface::PickKeys<B>>>
    where B <: S::Surface::Overrides<S>::AllOptional

  /// Static composition. This fragment wins, and the parent's fragment is copied by value.
  extend<S2, P2, U2>(_ parent: Proto<S2, P2, U2>)
    -> Proto<S, Refine<P2, P>, U2>
    where S <: S2, P2 <: U

  /// A new parentless object with no handle.
  build() -> P where P <: S, protocol {} <: U
}
```

`AllOptional` on a selector record type follows the surface operator of that name.

## Rules

- **PROTO-S-PROVIDABLE.** `Proto.of<S>` is a compile error unless every entry of `S`
  is required, monomorphic, not rest-capable, not final, not sacred and public, and
  `S` isn't exact. An exact `S` could never be satisfied, because `P` is open. Other
  excluded entries could never be implemented by a v1 body, so failing here beats
  failing at `object()`.
- **PROTO-PROTO-INVARIANT.** `Proto` is invariant in `S`, `P` and `U`. `Live` relies on
  static row checks, and an upcast fragment could hide a key or a requirement from
  them.
- **PROTO-KEY-ONCE.** A key may appear once across all sections of one `Proto`. A
  second appearance is a compile error (ROW-ADD). A `vars` or `shared` key also claims
  its setter.
- **PROTO-SLOT-INVARIANT.** A `vars` or `shared` key must have a setter in `S` at the
  getter's exact type. `VarInits` enforces this by omitting other getters.
- **PROTO-THUNK-INIT.** Slot initializers are thunks, so separately created objects
  never alias one initial value. A thunk has no access to `me`.
- **PROTO-AUTHORING-TOTAL.** A proven authoring call can't fail at runtime. Authoring
  runs no thunks and no bodies.
- **PROTO-CAPTURE-VISIBLE.** Closure bodies share their captured variables across all
  objects using that `Proto`. This is ordinary closure behavior, and it's visible at
  the definition. A thunk that returns a captured object also shares that object.
- **PROTO-SHADOW-LINT.** A `methods` key that shadows a parent method at `spawn`
  triggers a lint recommending `overrides`. A slot shadowing another slot doesn't,
  since changing a default is routine.

## Examples

```telos
protocol Printer {
  render(_ doc: Document, debug: Bool) -> Image
}

let printer = Proto.of<Printer>()
  .methods({ #render(_, debug): |me, doc, debug flag| { … } })
  .build()
```

Fields accept any callable of the right type, not only closures:

```telos
let circleBase = Proto.of<Circle>()
  .methods({ #area: &Geometry#areaOfCircle })   // FAM-UNBOUND-AS-FUNCTION
```

Anonymous protocols cover small fragments:

```telos
let tagged = Proto.of<protocol { kind -> String }>()
  .lets({ #kind: || "shape" })
```

Static composition:

```telos
let base = Proto.of<Shape>().methods({ #describe(): |me| "area \(me.area)" })

let circle = Proto.of<Circle>()
  .vars({ #radius: || 1.0 })
  .methods({ #area: |me| 3.14159 * me.radius * me.radius })
  .overrides({ #describe(): |me, next| "circle: " + next() })
  .extend(base)

let unit = circle.build()
```

## Compile errors

| Code | Error |
|---|---|
| `Proto.of<Renderer::Surface>()` where a route is generic | PROTO-S-PROVIDABLE |
| `.methods({ #aera: … })` | key not in `S` (SREC-CLOSED) |
| `.methods({ #area: … }).lets({ #area: … })` | PROTO-KEY-ONCE |
| `.vars({ #kind: … })` where `S` has no setter for `kind` | PROTO-SLOT-INVARIANT |
| `Proto.of<Shape>().methods({ … }).build()` with `area` unmet | `P <: S` fails |
| `build()` after `overrides` with no `extend` | `protocol {} <: U` fails |
| `child.extend(parent)` where `parent` lacks an overridden key | `P2 <: U` fails |
| `child.extend(parent)` narrowing one half of a slot pair | ROW-REFINE rule 3 |

## `extend`

- **PROTO-EXTEND-LAYERS.** For a key in both fragments, the child's entry sits above
  the parent's. If the child's entry is an override, its `next` reaches the parent's
  entry. A shadowed method is otherwise unreachable.
- **PROTO-EXTEND-SLOT-KEPT.** A parent slot's initializer runs if either its getter or
  its setter survives composition. So a computed getter over a `vars` key still has
  storage for its setter.
- `self` is preserved: `S <: S2`, so a parent body's `me: S2` accepts the final object.
