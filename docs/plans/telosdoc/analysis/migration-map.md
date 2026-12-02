# Production migration map

This map is the execution boundary for the first comprehensive Universe Telosdoc pass. It names the production files, the declarations whose comments should be replaced or expanded, and the plan-local draft that owns the intended content.

## Wave A — language model

| Production file | Declarations | Planned source | Required action |
| --- | --- | --- | --- |
| `packages/universe/src/any.telos` | `Any`, `class`, `is`, `===` | `source/foundations/value-model.md` | Replace implementation/spec-oriented root comments with the canonical root-class/top-type documentation. |
| `packages/universe/src/type/type.telos` | `TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `TestOf`, `Narrow`, `Meta`, `Never`, key type-form members | `source/foundations/type-system.md` | Remove duplicate `intrinsic type Any`; migrate all remaining type-form docs. |
| `packages/universe/src/type/domain.telos` | `Kind`, `Parameter`, `BinderMode`, `BoundType` | `source/foundations/type-system.md` | Expand category docs; keep binder detail local. |
| `packages/universe/src/type/boundary.telos` | `Dynamic` | `source/foundations/type-system.md` | Explain gradual-boundary role and contrast with `Any`/`Type`. |
| `packages/universe/src/object.telos` | `Object` | `source/foundations/value-model.md` | Replace allocation-centric summary with semantic-identity model. |
| `packages/universe/src/value.telos` | `Value` | `source/foundations/value-model.md` | Replace invariant-code/representation framing with value semantics. |
| `packages/universe/src/data.telos` | `Data`, `SumData` | `source/foundations/value-model.md` | Add declared-state/product-vs-class guidance. |
| `packages/universe/src/class.telos` | `Class` | `source/foundations/class-model.md` | Explain first-class class object and relation to `Meta`/`Metaclass`. |
| `packages/universe/src/metaclass.telos` | `Metaclass` | `source/foundations/class-model.md` | Define metaclass category before class-side inheritance. |
| `packages/universe/src/behavior.telos` | `Behavior`, `hasInstance`, core reflection members | `source/foundations/class-model.md` | Clarify class-ancestry reflection vs semantic membership. |

### `Any` removal mechanics

The current source audit found no explicit `from universe.type.type import Any` or equivalent imports. The production change is therefore expected to be narrow:

1. remove the duplicate `intrinsic type Any` declaration from `packages/universe/src/type/type.telos`;
2. remove `Any` from that module's export list;
3. keep the canonical root `primitive abstract base class Any` in `packages/universe/src/any.telos` as the sole declaration and Telosdoc owner;
4. regenerate/check any Universe/native-surface artifacts whose exported type inventory changes;
5. reconcile stale specification/reference prose that still lists `intrinsic type Any`, especially `docs/spec/lang/typing/type-values.md` and migration/status/reference inventories, against the accepted class-tower model.

The migration must not introduce an alias or second documentation entry merely to preserve the obsolete duplicate surface.

## Wave B — everyday semantic contracts

| Production file | Declarations | Planned source | Required action |
| --- | --- | --- | --- |
| `packages/universe/src/option.telos` | `Option`, high-value combinators/extraction | `source/core/option-result.md` | Tighten top-level selection guidance; remove repetitive member boilerplate opportunistically. |
| `packages/universe/src/result.telos` | `Result`, high-value combinators/extraction | `source/core/option-result.md` | Explain recoverable failure and `Option` contrast. |
| `packages/universe/src/iteration/iter.telos` | `Iter`, `next`, lazy adapters | `source/core/iteration.md` | Add consumption, laziness, finite/unbounded, sticky exhaustion. |
| `packages/universe/src/iteration/iterate.telos` | `Iterate`, `iter`, traversal consumers | `source/core/iteration.md` | Explicitly avoid a blanket freshness/repeatability guarantee. |
| `packages/universe/src/traits.telos` | `Eq`, `Hash`, `KeyEq`, `PartialOrd`, `Ord` | `source/core/relations.md` | Document laws and three distinct equality/key relations. |
| `packages/universe/src/ordering.telos` | `Ordering` | `source/core/foundational-control.md` | Make `Unordered` central to partial-order semantics. |
| `packages/universe/src/diagnostic/error.telos` | `Error` | `source/core/foundational-control.md` | Explain raised error control flow vs `Result`. |
| `packages/universe/src/unit.telos` | `Unit` | `source/core/foundational-control.md` | Concise one-value/empty-tuple semantics. |
| `packages/universe/src/bool.telos` | `Bool`, `True`, `False` | `source/core/foundational-control.md` | Explain closed two-value sum; omit VM immediacy. |

## Wave C — dispatch and reflection

| Production file | Declarations | Planned source | Required action |
| --- | --- | --- | --- |
| `packages/universe/src/selector.telos` | `Selector`, `SelectorPattern` | `source/dispatch/callables-dispatch.md` | Teach exact selector vs pattern and normal use cases. |
| `packages/universe/src/message.telos` | `Message`, `AnyMessage`, decode/send | `source/dispatch/callables-dispatch.md` | Replace call-site/compiler jargon with caller-visible typed invocation model. |
| `packages/universe/src/callable/function.telos` | `Function`, `Proceed` | `source/dispatch/callables-dispatch.md` | Establish callable root and live continuation semantics. |
| `packages/universe/src/callable/closure.telos` | `Closure` | `source/dispatch/callables-dispatch.md` | Explain lexical capture and callable role. |
| `packages/universe/src/callable/method.telos` | `Method`, `BoundMethod` | `source/dispatch/callables-dispatch.md` | Distinguish concrete reflected method from live family. |
| `packages/universe/src/callable/dispatch.telos` | `Protocol`, `Invocation`; advanced evidence traits selectively | `source/dispatch/callables-dispatch.md` | Give public concepts first; retain formal detail only where advanced generic users need it. |
| `packages/universe/src/callable/family.telos` | `Family` | `source/dispatch/callables-dispatch.md` | Explain live receiver-bound selector capability; remove VM/authentication exposition from entry point. |
| `packages/universe/src/callable/unbound_family.telos` | `UnboundFamily` | `source/dispatch/callables-dispatch.md` | Explain capability selected before receiver. |
| `packages/universe/src/callable/associated_family.telos` | `AssociatedFamily` | `source/dispatch/callables-dispatch.md` | Explain associated surface without instance receiver. |
| `packages/universe/src/reflect/type_descriptor.telos` | `TypeDescriptor`, key reflection members | `source/reflection/type-reflection.md` | Clarify descriptor vs type value vs runtime class. |
| `packages/universe/src/type/shape.telos` | `TypeShape`, callable shape cases | `source/reflection/type-reflection.md` | Explain one-level public structural view. |
| `packages/universe/src/type/identity.telos` | `DeclarationRef` | `source/reflection/type-reflection.md` | Explain canonical nominal declaration identity. |

## Wave D — structural products and collections

| Production file | Declarations | Planned source | Required action |
| --- | --- | --- | --- |
| `packages/universe/src/tuple.telos` | `Tuple`, type-pack projections | `source/structural/products.md` | Add shape-is-type mental model and tuple/record choice. |
| `packages/universe/src/record.telos` | `Record`, `RecordFields` | `source/structural/products.md` | Explain key-addressed structural shape and nominal-data contrast. |
| `packages/universe/src/pack.telos` | `Pack`, homogeneous pack aliases/views | `source/structural/products.md` | Explain argument-pack purpose vs general tuple/sequence. |
| `packages/universe/src/collection/list.telos` | `List` | `source/collections/core-collections.md` | Make mutability, growth, identity, complexity, index behavior explicit. |
| `packages/universe/src/collection/array.telos` | `Array` | `source/collections/core-collections.md` | Explain fixed runtime length and mutable elements. |
| `packages/universe/src/collection/vector.telos` | `Vector` | `source/collections/core-collections.md` | Explain static dimension and value semantics. |
| `packages/universe/src/collection/buffer.telos` | `Buffer` | `source/collections/core-collections.md` | Explain bounded construction and live iterator semantics. |
| `packages/universe/src/collection/map.telos` | `Map` | `source/collections/core-collections.md` | Replace implementation-invariant-heavy module docs with persistent/key-equivalence contract. |
| `packages/universe/src/collection/mutable_map.telos` | `MutMap` | `source/collections/core-collections.md` | Explain in-place peer, encounter order, fail-fast iteration, `freeze`. |
| `packages/universe/src/collection/set.telos` | `Set` | `source/collections/core-collections.md` | Explain persistent membership, representative retention, order-independent equality/hash. |
| `packages/universe/src/collection/mutable_set.telos` | `MutSet` | `source/collections/core-collections.md` | Explain mutable peer, representative behavior, fail-fast iteration. |

## Wave E — concurrency

| Production file | Declarations | Planned source | Required action |
| --- | --- | --- | --- |
| `packages/universe/src/concurrency/future.telos` | `Future`, `await`, `async`, `map`, `then`, `timeout` | `source/concurrency/futures-fibers.md` | Explain settle-once state, composition, fulfillment/rejection, and await behavior. |
| `packages/universe/src/concurrency/completion_source.telos` | `CompletionSource` | `source/concurrency/futures-fibers.md` | Establish producer/consumer ownership split. |
| `packages/universe/src/concurrency/fiber.telos` | `Fiber` | `source/concurrency/futures-fibers.md` | Position as lower-level cooperative primitive; remove misleading “system interface” text. |
| `packages/universe/src/concurrency/subscription.telos` | `FutureSubscription` | `source/concurrency/futures-fibers.md` | Explain detach semantics without registration internals. |

## Deferred second wave

The following areas are important but are deliberately outside this first migration boundary because they depend on the vocabulary above or are more domain-specific:

- detailed reflection descriptors beyond type reflection;
- declaration/package/module/project metadata;
- attributes and metadata application APIs;
- numeric hierarchy and advanced algebraic protocols;
- text/string indexing and Unicode-specific APIs;
- range/interval/slice policy;
- specialized persistent collections and collection algorithms;
- filesystem/network/process/resource abstractions;
- functional-programming package abstractions;
- detailed proxy/interception transformation APIs beyond the core invocation model.

These should receive the same Telosdoc standard later, but their absence does not leave a foundational hole in the initial developer mental model.

## Migration discipline

Each production wave should:

1. apply the parent type/trait comments first;
2. update only high-value members whose existing docs are inaccurate, implementation-facing, or behaviorally incomplete;
3. preserve unrelated implementation work in the active worktree;
4. validate Telosdoc parsing and declaration references;
5. run checked examples;
6. inspect rendered output for hover/readability regressions;
7. remove obsolete implementation comments from public `///`/`//!` blocks rather than merely adding new prose above them.

Module `//!` comments should be revised in the same wave when they currently leak representation or internal invariants. Internal `//` comments may retain implementation rationale.