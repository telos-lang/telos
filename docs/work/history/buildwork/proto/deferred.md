# Deferred features

Status: proposed 2026-11-05. Each entry names what's excluded from v1, what it would
cost, and what should bring it back.

## In-place growth (`define`)

`proto.md` ratified this feature. The owner dropped it from v1 on 2026-11-05.

```telos
shapeLive.define(Proto.of<protocol { kind -> String }>().lets({ #kind: || "shape" }))
if big is protocol { kind -> String } { big.kind }  // true after define
```

**Why deferred.** Static types never see growth without an `is` test or a newer handle,
so its benefit is largely in reflection and REPL use. Its costs:

| Cost | Detail |
|---|---|
| Fallible mutation | `ShapeConflict` returns: an addition can collide with a hidden entry on a descendant, or add a requirement a descendant lacks. |
| Handle types go stale | `define` returns a wider handle, older aliases are lower bounds, and `object()` can raise. |
| Descendant walks | Weak child links, and mutation linear in descendants. |
| Actual-row checks | Static rows no longer equal actual ones, so PROTO-ACTUAL-ROWS returns. |
| Unstable `is` | A failing test can later pass. |
| Class moves | Exception clauses in REIFY-CLASS-CHANGE and REFL-NO-SUPERCLASS-SET return. |

**What the design keeps open.**

- PROTO-OPEN-TYPE means no program can depend on a closed proto type.
- `redefine`, `clearOwn` and `setParent` don't change shape, so their infallibility
  depends on what growth brings. They would need these changes:
  - `setParent` would need a `ShapeConflict` check, because a hidden entry on the new
    parent can collide.
  - `redefine` would stay infallible when the fragment needs only `S`.
- The `Live` API is unaffected by a kernel swap.

**If growth re-enters,** these change:

| File | Change |
|---|---|
| [live-handle.md](live-handle.md) | Add `define`. Restore `ShapeConflict`, actual-row checks and a raising `object()`. Add a state concept for concrete objects. |
| [object-semantics.md](object-semantics.md) | Lookup sees added entries. |
| [authority-and-reflection.md](authority-and-reflection.md) | Weaken PROTO-IS-STABLE to "a passing test stays passing". |
| [kernel.md](kernel.md) | Replace stubs with the class chain below, since stub classes are fixed per surface. |
| [soundness.md](soundness.md) | Restore the PROTO-CLOSED and PROTO-MONOTONE argument. |
| [ratified-impact.md](ratified-impact.md) | Drop the `reflection.md`, `reified-types.md` and `families.md` proto amendments. |

**Re-entry condition.** A concrete use that can't be met by `spawn`, a pre-declared
protocol, or `redefine`.

**Unexplored alternative.** A tooling-only `define` under debug authority, as with
`class=` today, might serve REPL use while keeping normal code's guarantees. It hasn't
been specified or checked.

## Synthesized class chain

`proto.md`'s runtime: each object's class is synthesized and keyed by structure, with
the parent's class as superclass.

- **Gains:** real inline caches through delegation, and possibly direct field slots.
- **Costs:** a native class synthesis primitive, class moves, one class per parent
  rather than per surface, and class churn on first writes when own shape is part of
  the key (up to 2^n classes for n `vars` per parent).
- **Re-entry:** M10 benchmarks show stubs are unacceptable, or growth is accepted.
  Slots should stay outside the class key either way, as PROTO-WRITE-NO-SHAPE requires.

## `forwarding`

```telos
.forwarding<Renderer>(to: #delegate)
```

Sends each routable entry of `D` to the slot's current value, with `self` being that
value. Requires `Routed<D>` and a row map producing entries.

- **v1 alternative:** write the bodies by hand.
- **Re-entry:** enough hand-written forwarding appears to justify the operator.

## `with<Tr>`

Mixing in a dispatchable trait's provided members.

**Open problem.** Provided bodies can pass `self` to generics needing `T |= Tr`. A proto
object would need a real conformance witness, and surfaces don't carry conformance
(PROT-NOT-CONFORMANCE). So a statically typed `P` can't be used as `any Tr`, which limits
the feature even if bodies run. Needs a rule for what `x is Tr` means on a proto object,
and how coherence applies.

- **v1 alternative:** adapters ([authority-and-reflection.md](authority-and-reflection.md)).
- **Re-entry:** a decision on conformance for proto objects.

## Generic and rest routes

Closures cannot implement generic or labeled/complete-rest route declarations ([closure-labels.md](../../../../spec/lang/callables/closure-labels.md)), so `Bodies` omits them.
PROTO-S-PROVIDABLE then rejects such an `S`.

- **Re-entry:** generic closures or trait-sourced bodies (probe `11`), and probe `07`.

## Non-public entries

PROTO-PUBLIC. Surfaces are viewer-relative (SURF-ACCESS-RELATIVE), so private entries
need rules for stub caching per viewer and for what a body in another module sees.

- **Re-entry:** probe `12`.

## Self-returning methods

`withRadius(_) -> Self` and binary methods need recursive protocol types in `<:`. Of
all restrictions here, this probably hurts prototype-style code most: fluent APIs and
copy-with methods can't name their own type.

- **Partial v1 alternative:** return a fixed named protocol, when the descendant's
  narrower type doesn't matter. Whether a named protocol can mention itself wasn't
  established here.
- **Re-entry:** a decision on equirecursive subtyping and on hash-consing cyclic
  descriptors.

## Multiple parents

Needs conflict rules, a disambiguated `next`, and a linearization. Single parent plus
`extend` covers most cases.

- **Re-entry:** a use that `extend` and reparenting can't express.

## Parent access beyond `next`

A body calling a different parent selector:

```telos
.overrides({ #describe(): |me, next, up| … up.area … })
```

`up` would be a typed view of the parent, with `me` preserved. It needs stubs per
requirement row and an explicit requirement row, since `U` would no longer follow from
keys alone.

- **Re-entry:** repeated need in real code.

## Bottom-up authoring

The `proto.md` per-entry builder, for ad hoc objects with no declared protocol:

```telos
Proto.empty.method(#area, |me: protocol { radius -> Float }| …)
```

Depends on `***A` binders (`CS-06`) and accumulating `Q` through `Merge`.

- **v1 alternative:** anonymous `Proto.of<protocol { … }>()`.
- **Re-entry:** REPL experience shows the protocol step is too heavy. It can arrive as
  library sugar over the same `Proto`.

## Telos-level dispatch

Moving `Node#dispatch` out of native code needs a typed record lookup by call key, a
negative row fact for `Override` lookups, and pack application
([kernel.md](kernel.md), "Why dispatch is native").

- **Re-entry:** those language features exist for other reasons.
