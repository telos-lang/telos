# Typed-dispatch architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative architecture for Telos NEXT**, established 2026-11-16.

This directory specifies the implementation architecture that must realize the
accepted typed-dispatch semantics. It is intentionally modular. The language
contracts remain owned by `docs/spec/lang/` and portable artifact formats remain
owned by `docs/spec/compiler/`; these architecture pages define how those
authorities compose into one compiler/runtime system.

An architecture rule never silently changes a language rule. If an
architectural requirement appears incompatible with an owning semantic
specification, the conflict must be resolved explicitly in the owning semantic
document before implementation proceeds.

## Scope

The architecture covers the shared implementation substrate for:

- canonical semantic type identity and the subtype/membership relation;
- behavioral surfaces, selectors, route sets and route arms;
- call-site evidence, proven and checked dispatch;
- immutable `DispatchWorld` publication;
- callable capabilities and exact implementation acquisition;
- runtime type reification and reflection projections;
- authority/viewer/provenance separation;
- proxies, interception, transformations and forwarding;
- portable artifact reconstruction;
- caches, representation freedom and cross-layer verification.

The architecture does not prescribe Rust crate names, object-header layouts,
pointer widths, cache table implementations, garbage-collection strategy,
bytecode encodings or JIT strategy except where an accepted semantic or
artifact specification already constrains them.

## Semantic owners

This directory depends on, and does not replace, these accepted owners:

| Domain | Normative owner |
|---|---|
| Dispatch suite and ownership map | `../../lang/dispatch/README.md` |
| Selectors and symbolic rest routes | `../../lang/dispatch/selectors.md` |
| Behavioral surfaces and protocols | `../../lang/dispatch/surfaces.md` |
| Route-set formation and selection | `../../lang/dispatch/route-sets.md` |
| Proven calls and `Message` | `../../lang/dispatch/typed-dispatch.md` |
| Checked erased/Dynamic boundaries | `../../lang/dispatch/checked-boundaries.md` |
| Callable capabilities | `../../lang/dispatch/typed-callables.md` |
| Callable reflection | `../../lang/dispatch/callable-reflection.md` |
| Authority and capability provenance | `../../lang/dispatch/authority.md` |
| Dispatch-world publication | `../../lang/dispatch/worlds.md` |
| Bilateral operator orchestration | `../../lang/dispatch/bilateral-operators.md` |
| Interception, proxies and representation | `../../lang/dispatch/` focused mediation pages |
| Dispatch soundness obligations | `../../lang/dispatch/soundness.md` |
| Runtime type reflection | `../../lang/reflection/runtime-typing.md` |
| Type values and `Dynamic` boundary | `../../lang/typing/type-values.md` |
| Portable `.telosc` artifacts | `../../compiler/telosc.md` |

## Documents

| Document | Architectural ownership |
|---|---|
| [terminology.md](terminology.md) | canonical cross-subsystem vocabulary |
| [invariants.md](invariants.md) | global architecture invariants and dependency direction |
| [semantic-kernel.md](semantic-kernel.md) | semantic identities, canonical type formation and the shared relation kernel |
| [behavior-kernel.md](behavior-kernel.md) | selectors, surfaces, route sets, arm identity and executable route heads |
| [execution.md](execution.md) | send-site IR, proven/checked execution and callable activation |
| [worlds-authority.md](worlds-authority.md) | world capture/publication, proof lifetime and authority provenance |
| [reflection-reification.md](reflection-reification.md) | semantic reification, descriptor projections and low-allocation reflection |
| [generated-behavior.md](generated-behavior.md) | proxy/interception/forwarding architecture and generated type identity |
| [artifacts.md](artifacts.md) | portable semantic reconstruction and world admission |
| [incremental-dependencies.md](incremental-dependencies.md) | typed-route dependency precision, query reuse and edit invalidation |
| [verification.md](verification.md) | required cross-layer differential and certification gates |
| [implementation-map.md](../../../spec/arch/typed-dispatch/implementation-map.md) | non-normative, dated source evidence and remaining certification limits |


## Layering

The required dependency direction is:

```text
source/declaration model
        ↓
semantic identity + canonical type kernel
        ↓
surface / route relation
        ↓
published behavior world
        ↓
execution kernel
        ↓
reflection and capability projections
        ↓
generated mediation
        ↓
portable/runtime adapters
```

Cross-cutting authority, world and artifact validation may constrain lower
layers, but they must not create a second selector, subtype, route-selection or
type-identity implementation.

The canonical semantic kernel is intentionally below both the checker and VM.
The VM is not permitted to approximate checker semantics by inspecting runtime
classes, and the checker is not permitted to model runtime dispatch through a
separate overload relation.

## Architecture rule ownership

`ARCH-*` rule IDs are owned only by this directory. Language-rule IDs such as
`ROUTE-*`, `SURF-*`, `WORLD-*`, `AUTH-*`, `BOUNDARY-*`, `REFL-*` and `SOUND-*`
remain owned by their accepted language documents.

Architecture pages may cite those rules but must not redefine them.

## Change discipline

An architectural change is ratification-significant when it changes any of:

1. which subsystem owns semantic identity;
2. the direction of semantic dependencies;
3. the authoritative relation or dispatch algorithm;
4. world/publication boundaries;
5. authority propagation;
6. portable-versus-process-local identity;
7. whether a checked boundary exists;
8. whether an optimization can affect semantic answers.

Representation-only changes that preserve every `ARCH-*` invariant and the
accepted language contracts do not require a language-spec amendment.
