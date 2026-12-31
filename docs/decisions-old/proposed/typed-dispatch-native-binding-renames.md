# TDR — Amend the native floor for typed dispatch: renamed, added and removed bindings

- Proposed: 2026-11-16
- Status: Proposed
- Amends: [TDR-0017](../accepted/0017-freeze-vm-blessed-primitive-floor.md)
- Related: [TDR-0092](../accepted/0092-ordered-mutable-hash-collection-native-floor.md), [TDR-0093](../accepted/0093-persistent-hash-collection-native-floor.md), [`typed-dispatch.md`](../../spec/lang/dispatch/typed-dispatch.md)
- Implementation record: [`typed-dispatch-handoff.md`](../../work/history/buildwork/typed-dispatch-handoff.md)

This record is the floor amendment for the typed-dispatch migration. It admits
only the binding changes listed below. Each rename keeps the existing native
behavior under the selector that the Universe source now declares.

## Context

TDR-0017 freezes the VM native primitive floor: every native binding is
admitted by name. The typed-dispatch work makes sends and messages typed
(`Message<TSel, A, R>`, `Any#send(message:)`). It also replaces the legacy
selectors `perform`, `callWith`, `sendTo`, `try(_)` and `of` with the
labeled forms used across the Universe. Mutable collections stop shadowing the
`Iterate` conversions `toMap` and `toSet`.

The native surface census is unchanged at **490** declarations
(`telos-native-surface/src/generated.rs`). The changes below balance out: one
binding is added, one is removed, and one is replaced.

## Decision

### 1. Renamed bindings (behavior unchanged)

| Owner | Side | Old selector | New selector |
|---|---|---|---|
| `Any` | Instance | `perform(_,***)` | `send(_,***)` |
| `Fiber` | Instance | `call(_)` | `call(with)` |
| `Fiber` | Instance | `try(_)` | `try(with)` |
| `Function` | Instance | `callWith(_)` | `call(with)` |
| `Proceed` | Instance | `callWith(_)` | `call(with)` |
| `Message` | Instance | `sendTo(_)` | `send(to)` |
| `TypeDescriptor` | Class | `of(_)` | `call(of)` |
| `MutMap` | Instance | `toMap` | `freeze` |
| `MutSet` | Instance | `toSet` | `freeze` |

`MutMap#freeze` and `MutSet#freeze` return the persistent `Map`/`Set` without
re-running key callbacks. The `Iterate` defaults `toMap` and `toSet` are now
typed source methods (`where Self::Item |= Hash`) built on `freeze`.

### 2. Added bindings

| Owner | Side | Selector | Responsibility |
|---|---|---|---|
| `Any` | Instance | `send(message)` | `message.send(to: self)`, including the DSP-RESULT-EXPECTS check |
| `Message` | Class, internal | `rawShapeAgrees(_,_)` | MSG-OF-CHECKED shape test: one positional per positional slot, plus a setter's assigned value, and exactly the selector's labels |

### 3. Removed bindings

| Owner | Side | Selector | Reason |
|---|---|---|---|
| `Behavior` | Instance | `superclass=(_)` | The source no longer declares it, so the class tower stays fixed. |
| `Message` | Class | `call(for,with)` | Replaced by the source constructor `Self(for:with:)`. |

The source constructor checks the shape through `rawShapeAgrees`. It then
builds the message with the internal data constructor, so the exact runtime
`Message<TSel, A, R>` comes from the caller's generic environment. A native
class-side call can't do this, because it receives only the bare
`Message.class` receiver.

### 4. Result checking

`Message#send(to)` and `Any#send(message)` check the send result against the
message's reified `R` (DSP-RESULT-EXPECTS). A result that is not a member
raises `TypeError(site: Result(selector))`. An unparameterized message
expects `Any`.

## Consequences

- Fixtures and packages that still use `perform`, `callWith`, `sendTo`,
  `try(_)` or `Message.of` must migrate. Core and semantic fixtures are
  migrated. `packages/weave` and the archived `hypothesis` package are not.
- `typed-dispatch.md` still names `Message.of` and `sendTo` in MSG-OF-CHECKED,
  DNU-RESULT-TYPED and DSP-RESULT-EXPECTS. The spec text should follow these
  names when this record is ratified.
- `Universe::install_primitives`, the dead legacy install path that still
  registered the old selectors, is deleted.
