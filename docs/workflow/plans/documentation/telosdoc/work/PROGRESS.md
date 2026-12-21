# WIP progress

## Wave A — language model foundations

| Target | WIP artifact | Authoring | Validation |
| --- | --- | --- | --- |
| `packages/universe/src/any.telos` | `wave-a/any.md` | drafted | semantic review done; links/hover pending |
| `packages/universe/src/object.telos` | `wave-a/object-value-data.md` | drafted | BLOCK-A2 on `Object.hash` |
| `packages/universe/src/value.telos` | `wave-a/object-value-data.md` | drafted | semantic review done; links pending |
| `packages/universe/src/data.telos` | `wave-a/object-value-data.md` | drafted | semantic review done; links pending |
| `packages/universe/src/type/type.telos` | `wave-a/type-values.md` | drafted | BLOCK-A1 stale spec inventory; mechanical checks pending |
| `packages/universe/src/type/domain.telos` | `wave-a/kinds.md` | drafted | semantic review done; links pending |
| `packages/universe/src/type/boundary.telos` | `wave-a/dynamic.md` | drafted | semantic review done; links pending |
| `packages/universe/src/class.telos` | `wave-a/class-model.md` | drafted | example check pending |
| `packages/universe/src/metaclass.telos` | `wave-a/class-model.md` | drafted | semantic review done; links pending |
| `packages/universe/src/behavior.telos` | `wave-a/class-model.md` | drafted | BLOCK-A3 on `superclass` type |

## Wave B — everyday semantic contracts

| Target | WIP artifact | Authoring | Validation |
| --- | --- | --- | --- |
| `packages/universe/src/option.telos` | `wave-b/option-result.md` | drafted | BLOCK-B1 hash capability; unwrap review pending |
| `packages/universe/src/result.telos` | `wave-b/option-result.md` | drafted | BLOCK-B1 hash capability; unwrap review pending |
| `packages/universe/src/iteration/iter.telos` | `wave-b/iteration.md` | drafted | sticky exhaustion authority resolved |
| `packages/universe/src/iteration/iterate.telos` | `wave-b/iteration.md` | drafted | freshness model reviewed; links pending |
| `packages/universe/src/traits.telos` | `wave-b/relations.md` | drafted | hash/key semantics reviewed; ordering-law check pending |
| `packages/universe/src/ordering.telos` | `wave-b/relations.md` | drafted | `Unordered` correction staged |
| `packages/universe/src/diagnostic/error.telos` | `wave-b/control-scalars.md` | drafted | current kind/cause/displaced contract resolved |
| `packages/universe/src/unit.telos` | `wave-b/control-scalars.md` | drafted | semantic review done |
| `packages/universe/src/bool.telos` | `wave-b/control-scalars.md` | drafted | BLOCK-B1 hash + confirmed branch signature mismatch |

## Wave C — dispatch, callable capabilities, interception, reflection

| Target | WIP artifact | Authoring | Validation |
| --- | --- | --- | --- |
| `packages/universe/src/selector.telos` | `wave-c/selectors-messages.md` | drafted | BLOCK-C6 pattern API gap |
| `packages/universe/src/message.telos` | `wave-c/selectors-messages.md` | drafted | result/generic construction checks pending |
| `packages/universe/src/callable/function.telos` | `wave-c/callables-methods.md`, `wave-c/families-interception.md` | drafted | erased-call/arity checks pending |
| `packages/universe/src/callable/closure.telos` | `wave-c/callables-methods.md` | drafted | handler semantics check pending |
| `packages/universe/src/callable/method.telos` | `wave-c/callables-methods.md` | drafted | acquisition path checks pending |
| `packages/universe/src/callable/dispatch.telos` | `wave-c/families-interception.md` | drafted | BLOCK-C1/C4/C5 |
| `packages/universe/src/callable/family.telos` | `wave-c/families-interception.md` | drafted | BLOCK-C2 + dynamic member checks |
| `packages/universe/src/callable/unbound_family.telos` | `wave-c/families-interception.md` | drafted | semantic review done; links pending |
| `packages/universe/src/callable/associated_family.telos` | `wave-c/families-interception.md` | drafted | dispatch-side terminology check |
| `packages/universe/src/callable/spec.telos` | `wave-c/families-interception.md` | drafted | dispatch-side terminology check |
| `packages/universe/src/reflect/type_descriptor.telos` | `wave-c/type-reflection.md` | drafted | structural projection now present; C3 resolved |
| `packages/universe/src/type/shape.telos` | `wave-c/type-reflection.md` | drafted | closed-shape precondition check pending |
| `packages/universe/src/type/identity.telos` | `wave-c/type-reflection.md` | drafted | identity sufficiency check pending |

## Wave D — structural products and core collections

| Target | WIP artifact | Authoring | Validation |
| --- | --- | --- | --- |
| `packages/universe/src/tuple.telos` | `wave-d/structural-products.md` | drafted | projection/hash checks pending |
| `packages/universe/src/record.telos` | `wave-d/structural-products.md` | drafted | canonical logical/presentation split verified |
| `packages/universe/src/pack.telos` | `wave-d/structural-products.md` | drafted | lane-view/hash checks pending |
| `packages/universe/src/collection/list.telos` | `wave-d/sequences.md` | drafted | BLOCK-D2 iterator mutation contract |
| `packages/universe/src/collection/array.telos` | `wave-d/sequences.md` | drafted | iterator/fixed-length wording checks pending |
| `packages/universe/src/collection/vector.telos` | `wave-d/sequences.md` | drafted | hash evidence check pending |
| `packages/universe/src/collection/buffer.telos` | `wave-d/sequences.md` | drafted | bounds/live-iterator checks pending |
| `packages/universe/src/collection/map.telos` | `wave-d/keyed-collections.md` | drafted | conditional Hash evidence check pending |
| `packages/universe/src/collection/mutable_map.telos` | `wave-d/keyed-collections.md` | drafted | fail-fast/error-link checks pending |
| `packages/universe/src/collection/set.telos` | `wave-d/keyed-collections.md` | drafted | Hash evidence check pending |
| `packages/universe/src/collection/mutable_set.telos` | `wave-d/keyed-collections.md` | drafted | fail-fast/error-link checks pending |

## Wave E — concurrency

| Target | WIP artifact | Authoring | Validation |
| --- | --- | --- | --- |
| `packages/universe/src/concurrency/future.telos` | `wave-e/futures-fibers.md` | drafted | BLOCK-E1 + aggregate/timeout checks |
| `packages/universe/src/concurrency/completion_source.telos` | `wave-e/futures-fibers.md` | drafted | producer-ownership review pending |
| `packages/universe/src/concurrency/subscription.telos` | `wave-e/futures-fibers.md` | drafted | BLOCK-E2 public low-level surface |
| `packages/universe/src/concurrency/fiber.telos` | `wave-e/futures-fibers.md` | drafted | cooperative/try semantics resolved; invalid-resume detail optional |

## Active blockers

### Wave A

- **BLOCK-A1:** stale duplicate-`Any` specification inventory.
- **BLOCK-A2:** `Object.hash` versus capability-gated `Hash`.
- **BLOCK-A3:** `Behavior.superclass -> Option<Class>` versus parallel metaclass inheritance.

### Wave B

- **BLOCK-B1:** inherent `hash` members versus actual `Hash` evidence/conformance.
- **BLOCK-B3:** Bool branch runtime semantics are resolved, but current `Dynamic` source signatures/comments are too broad for the callable/Option contract.

### Wave C

- **BLOCK-C1:** compiler-derived/sealed dispatch traits temporarily use ordinary `trait` source spelling.
- **BLOCK-C2:** confirmed source/runtime mismatch: `Family.selector`/`pattern` should be optional or otherwise encode exact-vs-pattern alternatives.
- **BLOCK-C4:** `Invocation.message` source erases `Site::Sel` to `Selector` versus the authoritative spec.
- **BLOCK-C5:** `MappedArmOf.Source` source bound (`Intercepted<S>`) appears stronger than declared-arm provenance in the spec.
- **BLOCK-C6:** selector-pattern canonical spec API is richer than current Universe source.

### Wave D

- **BLOCK-D2:** List iterator mutation semantics are live in current implementation but are not yet ratified as public contract.

### Wave E

- **BLOCK-E1:** `Future` exposes public settlement methods despite `CompletionSource` being the intended producer-side handle.
- **BLOCK-E2:** `FutureSubscription` exposes public construction and delivery operations that appear runtime/internal.

## Current invariants

- One public `Any`: root `primitive abstract base class Any`; duplicate `intrinsic type Any` is removed in the eventual production migration.
- `AnyForm` is more specific than `Any`, not disjoint from it.
- `Meta<C>` is not `Metaclass`.
- `Behavior.hasInstance` is class-ancestry reflection; `is` is semantic type membership.
- `Dynamic` is a gradual boundary, not a proper type value.
- `Iterate` does not itself guarantee a fresh/repeatable traversal.
- Public `==`, exact sameness `===`, and canonical key equivalence are distinct relations.
- Selector identity excludes parameter/result types and route implementation identity.
- `Method` is frozen exact implementation capability; `Family` is live virtual operation capability.
- `CallSite` may be checked or proven; only `Call` asserts static proof.
- `TypeDescriptor`, `TypeShape`, `Type`/`TypeForm`, and `value.class` are distinct observations.
- `Tuple` and `Pack` are ordered products; `Record` has unordered key-based semantic identity.
- `Map`/`Set` are persistent `Value` collections; `MutMap`/`MutSet` are mutable identity-bearing `Object` peers.
- Encounter order is a traversal/rendering guarantee and is distinct from extensional Map/Set equality.
- `Future` is settle-once; `Fiber` is the lower-level cooperative execution primitive.
- Public comments explain observable semantics and developer choices, not compiler/runtime implementation machinery.

## Validation still required

1. Telosdoc link/reference resolution.
2. Checked source examples.
3. Rendered API/hover inspection.
4. Resolution of active semantic blockers where production contracts are affected.
5. Final source-signature comparison immediately before migration.

See `reviews/wave-a.md` through `reviews/wave-e.md` for detailed review notes.