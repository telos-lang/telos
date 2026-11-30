# `proto` package specification

Status: proposed 2026-11-05. Target package: `packages/proto`. Nothing here has been
compiled, and the soundness argument is a sketch, not a proof.

On acceptance this set supersedes [proto.md](proto.md). Until then `proto.md` remains
the ratified text. [ratified-impact.md](ratified-impact.md) maps every `proto.md` rule
to its fate here.

## Goal

Prototype objects with live delegation, written in Telos and fully typed. An object
delegates to a parent object, `self` stays late-bound, and behavior can change while
the program runs.

**The governing rule:** a proven send cannot fail, and the only shape-related
operation that can fail is reparenting into a cycle.

## Example

```telos
protocol Shape {
  area -> Float
  describe() -> String
}

protocol Circle {
  radius -> Float
  radius=(_ value: Float) -> Unit
  area -> Float
  describe() -> String
}

let shapeLive = Live.of(
  Proto.of<Shape>()
    .methods({ #describe(): |me| "area \(me.area)" })
)                                       // abstract: `area` is unmet, so no object()

let circleLive = shapeLive.spawn(
  Proto.of<Circle>()
    .vars({ #radius: || 1.0 })
    .methods({ #area: |me| 3.14159 * me.radius * me.radius })
)

let unit = circleLive.object()
let big = circleLive.spawn().object()

unit.radius = 2.0
big.radius                              // 2.0: read through the parent
big.radius = 5.0                        // big's own copy; unit stays 2.0

let loud = circleLive.spawn(
  Proto.of<Circle>()
    .overrides({ #describe(): |me, next| next() + "!" })
).object()
```

## Design decisions

| Decision | Choice | Alternatives rejected or deferred |
|---|---|---|
| Authoring | Selector-keyed records, checked against a declared protocol `S` | Per-entry builder needs variadic binders. Generator closures allocate per receiver. Tagged fields need a row fold. |
| Liveness | Each object's surface is fixed. Bodies, slots and parents can change. | Monotone growth (`define`) is deferred: [deferred.md](deferred.md). |
| Runtime | Target-less stubs, with `Proto` and `Live` written in Telos over a small native kernel | Native synthesized class chains are deferred with growth. dNU lookup is rejected. |
| Parent calls | The overridden implementation arrives as a plain callable, `next` | `Resend<V>` and `BoundMethod` |

**Liveness is an owner decision (2026-11-05).** In-place growth, which `proto.md`
ratified, is dropped from v1. [deferred.md](deferred.md) records its re-entry condition
and what it would change.

## Files

Read in this order.

| File | Contents |
|---|---|
| [package-layout.md](package-layout.md) | Modules, exports, dependencies, build milestones |
| [language-additions.md](language-additions.md) | Selector records, row operators, expected-type rule |
| [authoring.md](authoring.md) | `Proto<S, P, U>`: sections, composition, `build` |
| [live-handle.md](live-handle.md) | `Live<S, P, PP>`: creation, mutation, failure model |
| [object-semantics.md](object-semantics.md) | Entries, slots, lookup, `next`, `clone`, reparenting |
| [authority-and-reflection.md](authority-and-reflection.md) | Who can do what, and what reflection sees |
| [kernel.md](kernel.md) | Native trust boundary, stubs, cost model |
| [soundness.md](soundness.md) | Argument, attack cases, full invariant registry |
| [verification.md](verification.md) | Probes that must pass first, conformance suite, benchmarks |
| [ratified-impact.md](ratified-impact.md) | Amendments to ratified specs, `proto.md` rule mapping |
| [deferred.md](deferred.md) | Growth and other excluded features, with re-entry conditions |

## Rule prefixes

| Prefix | Scope |
|---|---|
| `SREC-` | selector-keyed records |
| `ROW-` | surface row operators added for this package |
| `PROTO-` | package semantics |
| `KRN-` | native kernel obligations |

## Sources

Builds on [surfaces.md](../ratified/surfaces.md),
[selectors.md](../ratified/selectors.md),
[typed-dispatch.md](../ratified/typed-dispatch.md),
[typed-interception.md](../ratified/typed-interception.md),
[reified-types.md](../../../../spec/lang/reflection/runtime-typing.md),
[reflection.md](../../../../spec/lang/reflection/runtime-typing.md),
[families.md](../ratified/families.md),
[methods.md](../ratified/methods.md),
[final-members.md](../../../../spec/lang/objects/final-members.md) and
[closure-labels.md](../../../../spec/lang/callables/closure-labels.md).

Not read while writing this set: probes `05`, `07`, `11`, `12` and `CS-06`, the record
specification (`FieldKey`, record literal grammar), and the rest of `docs/specs`.
[verification.md](verification.md) lists what depends on them.
