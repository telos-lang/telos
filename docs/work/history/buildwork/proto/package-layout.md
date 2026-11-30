# Package layout

Status: proposed 2026-11-05. Manifest and module syntax follow the existing packages,
which weren't checked while writing this. Module names are the design. File spelling
may change.

## Modules

```text
packages/proto/src/
  proto.telos      public   Proto<S, P, U>
  live.telos       public   Live<S, P, PP>, ParentCycle
  assemble.telos   internal turns a Proto into installed entries, runs initializers
  guard.telos      internal reified re-checks of static preconditions
  handler.telos    internal ObjectHandler<P>, the stub's Receiver
  kernel.telos     internal native declarations: Node, Slot, InstalledEntry
```

| Module | Responsibility | Native code |
|---|---|---|
| `proto` | Section methods, `extend`, `build`. Holds sections as selector records. | none |
| `live` | Handle operations and the failure model | none |
| `assemble` | Layers sections into `InstalledEntry` values, runs thunks before any commit | none |
| `guard` | PROTO-REIFIED-GUARD, using `TypeDescriptor` and `<:` | none |
| `handler` | Implements `Receiver<P>` by calling `Node#dispatch` | none |
| `kernel` | Object graph, dispatch, locations ([kernel.md](kernel.md)) | all of it |

Everything above `kernel` is ordinary Telos.

## Exports

The package exports exactly `Proto`, `Live` and `ParentCycle`.

- **PROTO-EXPORTS.** Nothing from `assemble`, `guard`, `handler` or `kernel` is
  exported. A `Node` is unreachable outside the package.

## Dependencies

```text
live ──> proto ──> assemble ──> kernel
  │        │
  │        └─────> guard
  ├──────> guard
  ├──────> assemble
  └──────> handler ──> kernel
```

External dependencies:

| Dependency | Provided by | State |
|---|---|---|
| Selector records, row operators, expected-type rule | [language-additions.md](language-additions.md) | new |
| `Proxy.implementing`, `Receiver<P>` | [kernel.md](kernel.md), extending `typed-interception.md` | new |
| Protocols, `Merge`-style rows, `Call`, `Intercepted` | `surfaces.md` | ratified |
| `TypeDescriptor`, `SurfaceDescriptor`, `<:` | `reified-types.md`, `reflection.md` | ratified |
| Closure labels | [closure-labels.md](../../../../spec/lang/callables/closure-labels.md) | authoritative |

Implementation state of the ratified items wasn't checked. Treat each as a dependency
to confirm at M0.

## Milestones

Each milestone ends with the conformance cases named for it in
[verification.md](verification.md).

| # | Milestone | Done when |
|---|---|---|
| M0 | Probes | Every probe in [verification.md](verification.md) has a verdict. A failure reopens the affected design. |
| M1 | Selector records | Literals, types, subtyping and descriptors work without any `proto` code. |
| M2 | Row operators | `Add`, `Refine`, `PickKeys`, `PickSlots`, `FitsIn` and the row maps reduce and report errors. |
| M3 | Target-less stubs | `Proxy.implementing` works with a hand-written handler. |
| M4 | Kernel | `Node` dispatches methods and reads and writes slots, tested from an internal harness. |
| M5 | `Proto` and `build` | Parentless objects run, with every compile-error case rejected. |
| M6 | `Live` creation | `Live.of`, `spawn`, `object`, `clone` and delegation work. |
| M7 | `overrides` and `next` | Layering, `extend` and fresh `next` work. |
| M8 | Mutation | `redefine`, `clearOwn` and `setParent` work, including `ParentCycle`. |
| M9 | Authority and reflection | Every rule in [authority-and-reflection.md](authority-and-reflection.md) has a test. |
| M10 | Measurement | Benchmarks recorded, and the owner decides whether the runtime stays. |
