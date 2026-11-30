# Typed dispatch architecture

**Authority update (2026-11-30):** Historical design input, not a current architecture owner. Consult [canonical architecture](../../../../../spec/arch/typed-dispatch/README.md). Source maps and plans in this packet are historical snapshots, not current certification. Unadopted amendments remain proposals.

This folder contains the typed-dispatch target architecture and a source map for the current `next` implementation.

The architecture documents define the intended semantic and runtime contracts. The [current implementation map](current-implementation-map.md) records where related behavior lives today, which existing authorities can be extended, and which target products do not yet exist in production code. A source reference in that map is not evidence that the target behavior is implemented.

## Documents

| Document | Scope |
|---|---|
| [Typed Dispatch Model](typed-dispatch-model.md) | Entry, source-callable, route-domain, and arm identity; source recognition; declared route sets; semantic and executable ownership. |
| [Route Composition and Application](route-composition-and-application.md) | Inheritance and contribution composition, coherence, generic instantiation, coverage, and checked call application. |
| [Typed Dispatch Artifacts and Incrementality](typed-dispatch-artifacts-and-incrementality.md) | Portable identities, semantic-world records, query dependencies, source-free reconstruction, and invalidation. |
| [Typed Dispatch Lowering and Planning](typed-dispatch-lowering-and-planning.md) | Projection of checked applications into executable plans and bytecode. |
| [Dispatch Worlds and Typed-Dispatch Runtime](dispatch-worlds-and-runtime.md) | Immutable live behavior worlds, runtime entry lookup, route execution, caches, publication, GC, and reflection. |
| [Current implementation map](current-implementation-map.md) | Exact source owners and findings for the existing implementation. |

## Reading order

Read the model first, then composition and application. Read artifacts and incrementality alongside that semantic path; lowering and planning follow it into executable code, and the runtime document covers live publication and execution.

The implementation map is a companion to all five specifications. It is descriptive and non-normative: when source and architecture differ, the specifications state the target contract and the map identifies the current gap.
