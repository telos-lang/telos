# Impact on ratified specifications

Status: proposed 2026-11-05. No ratified file has been changed. This lists what would
change on acceptance.

## Proposed amendments on adoption

| File | Rule or section | Change |
|---|---|---|
| [surfaces.md](../ratified/surfaces.md) | L0 `Kind` | Add `SelectorRecord` (SREC-KIND). |
| [surfaces.md](../ratified/surfaces.md) | `Protocol` trait | Add `Add`, `Refine`, `PickKeys`, `PickSlots`, `Bodies`, `Overrides`, `Inits`, `VarInits`. Add `FitsIn`. |
| [surfaces.md](../ratified/surfaces.md) | Alias library | Add `Add`, `Refine`. |
| [surfaces.md](../ratified/surfaces.md) | SURF-DERIVED-ONLY | Add `FitsIn`, `SelectorRecordRow`. |
| [typed-interception.md](../ratified/typed-interception.md) | Proxies | Add `Receiver<P>` and `Proxy.implementing`. |
| [typed-interception.md](../ratified/typed-interception.md) | REFL-NO-UNWRAP | Extend to handlers of target-less stubs. |
| [reflection.md](../../../../spec/lang/reflection/runtime-typing.md) | Rows and surfaces | Add selector record descriptors. |
| [reflection.md](../../../../spec/lang/reflection/runtime-typing.md) | REFL-NO-SUPERCLASS-SET | Remove the `Live#setParent` sentence. |
| [reified-types.md](../../../../spec/lang/reflection/runtime-typing.md) | Descriptors | Add `TypeDescriptor::SelectorRecord`. |
| [reified-types.md](../../../../spec/lang/reflection/runtime-typing.md) | REIFY-CLASS-CHANGE | Remove the proto sentences. No proto object changes reified type. |
| [families.md](../ratified/families.md) | "What is static" | Replace "change only monotonically" with "have a fixed surface". |
| [families.md](../ratified/families.md) | FAM-TYPED-NO-MISS | Replace the monotone reason for proto objects with PROTO-SURFACE-FIXED. |

New general language rule, whichever spec should own it:

- SREC-BOUND-EXPECTED, likely in the inference specification.

Unaffected as far as read: [selectors.md](../ratified/selectors.md),
[typed-dispatch.md](../ratified/typed-dispatch.md),
[methods.md](../ratified/methods.md),
[final-members.md](../../../../spec/lang/objects/final-members.md) and
[closure-labels.md](../../../../spec/lang/callables/closure-labels.md).

These amendments follow the owner's decision to drop growth from v1
([deferred.md](deferred.md)).

**Links.** The ratified specs link to `proto.md` through `../proto/proto.md`.
References within `proto/` use sibling paths because the proposal sources live
in that directory.

## `proto.md` rules

| `proto.md` rule | Fate here |
|---|---|
| PROTO-ROUTE-SHAPE | Holds by construction: routes come from `S`, and SREC-CLOSED rejects other keys. Rule removed. |
| PROTO-FINAL-KEPT | ROW-REFINE rule 1 and PROTO-S-PROVIDABLE. No final entries exist in v1 rows. |
| PROTO-MERGE-REQS | Removed. One `S` per fragment, so nothing to merge. |
| PROTO-CLOSED | Replaced by static `P <: S`, F2 and F3 in [soundness.md](soundness.md). |
| PROTO-MONOTONE | Replaced by the stronger PROTO-SURFACE-FIXED. |
| PROTO-ATOMIC | Kept, narrowed to thunks and cycle check, with no descendant checks. |
| PROTO-ACTUAL-ROWS | Replaced by PROTO-LIVE-INVARIANT and PROTO-PROTO-INVARIANT: static rows are actual. |
| PROTO-NO-CYCLE | Kept. |
| PROTO-OPEN-TYPE | Kept, as forward compatibility. |
| PROTO-HANDLE-SEPARATE | Kept, now resting on REFL-NO-UNWRAP. |
| PROTO-NO-ASCEND | Kept. |
| PROTO-WRITE-LOCAL | Kept. |
| PROTO-CLASS-CHAIN | Removed, moved to [deferred.md](deferred.md). |
| PROTO-SHARED-CLASS | Replaced: stub classes are per surface. |
| PROTO-OBJECT-ENDPOINT | Kept. |

## `proto.md` API

| `proto.md` | Here |
|---|---|
| `Proto<P, Q, U>` | `Proto<S, P, U>`, where `S` plays the role of `Q` |
| `Proto.empty` | `Proto.of<S>()` |
| `slot`, `mutable`, `shared` | `lets`, `vars`, `shared`, taking thunks in records |
| `method` | `methods` |
| `replaceSlot`, `replaceMethod` | Own entries at `spawn`, or `redefine`, checked by `Refine` |
| `overriding` | `overrides`, with `next` |
| `Resend<V>` | `next` |
| `with<Tr>` | Deferred |
| `extend` | `extend` |
| `forwarding` | Deferred. Write the body by hand. |
| `build` | `build` |
| `Live<P, Q>` | `Live<S, P, PP>`, written in Telos |
| `Live.of`, `spawn`, `clone`, `object` | Same names. `spawn()` added. |
| `define` | Deferred |
| `redefine` | Same name. Returns `Unit`, and keys must already exist. |
| `clearOwn` | Same name. Checked statically. |
| `setParent` | Same name. Checked statically, apart from cycles. |
| `surface`, `ownEntries`, `parentSurface` | Same |
| `ShapeConflict` | `ParentCycle` only |

## `proto.md` restrictions

| Restriction | Status |
|---|---|
| One parent, plus trait mixins | One parent. Mixins deferred. |
| No rest-capable entries | Same |
| Public entries only | Same |
| Generic routes only from traits | No generic routes in v1 |
| No self-returning methods | Same |
