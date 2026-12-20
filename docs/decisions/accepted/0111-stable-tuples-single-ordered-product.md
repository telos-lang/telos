# TDR-0111 — Stable Tuples: Single Ordered Product Model

- Ratified: 2026-12-14
- Status: Accepted
- Amends: [TDR-0081](./0081-tuple-and-record-are-transparent-structural-value-products.md), [TDR-0084](./0084-canonical-type-level-terms-and-inference-lifetimes.md), [TDR-0085](./0085-parameterized-type-members-and-symbolic-projections.md), [TDR-0087](./0087-structural-map-is-shape-preserving.md) (revoking §10 unconditional open/union `Map`/`At` law), [TDR-0088](./0088-native-type-operations-use-closed-compiler-normalization.md), [TDR-0090](./0090-structural-static-evaluation-packs-products-sums-and-binding-semantics.md), [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md), [TDR-0101](./0101-classifiers-are-proper-types.md), [TDR-0109](./0109-callable-reflection-preserves-declaration-shape.md)
- Preserves: [TDR-0048](./0048-performance-strategy-measure-first-tiered-optimization.md), [TDR-0049](./0049-index-operator-as-real-selector.md), [TDR-0075](./0075-range-slicing-floor-amendment.md)
- Related: [Product specifications](../../spec/lang/product/README.md), [Callable arguments](../../spec/lang/callables/arguments.md), [Structural reflection](../../spec/lang/reflection/structural.md)

## Context

Telos previously exposed two overlapping ordered structural product types: `Tuple` (positional-only or constrained) and proper `Pack` (`Pack<...>`, `Pack()` != `Unit`). Maintaining two ordered product representations created duplicate type-checking rules, duplicate static/runtime storage (`Object::Pack`, `ValueTag::EmptyPack`, `UniverseKey::Pack`), and inconsistent indexing, slicing, and rest-capture laws across callables and expressions.

## Decision

1. **`Tuple` is the single public ordered product type; proper `Pack` is retired.**
   - `Unit` (`()`) is `Tuple<>` (the empty `Tuple`). Proper `Pack` (`Pack<...>`, `Pack()`, `ValueTag::EmptyPack`, `Object::Pack`, `TypeData::Pack`, `UniverseKey::Pack`) is removed from the language, Universe, semantic store, and `.telosc` wire format (`ArtifactError::RetiredPackIdentity`).
   - Private kinded variadic parameter lanes (`PositionalPack`, `LabeledPack`, `CompletePack`) remain internal type-level binder representations and are not exposed as a distinct public runtime product.
2. **Two independent lanes with preserved total-order visibility.**
   - A `Tuple` carries a positional lane and a labeled lane (`Symbol` keys only), preserving both positional order and labeled order.
   - Structural dot projections (`t.0`, `t.name`) require a unique fixed coordinate; actual bare behavioral getters (`first`, `last`, `size`, etc.) take precedence on collisions, while `t[#label]` accesses shadowed labels directly.
3. **Key authority and slicing (`TDR-0087` §10 revoked).**
   - Total-order `Int` indexing (`t[i]`), `Symbol` indexing (`t[s]`), and `Range` slicing (`t[r]`) require static proof of guaranteed presence (or `Option<T>` via `.at(...)` / `.get(...)`). Unconditional open/union `Map`/`At` fallback is revoked.
   - `Tuple` slicing produces canonical `Tuple` views and static `Tuple` values (`exact((10, 20, 30)[1..3]) <: exact((20, 30))`).
4. **Rest capture and call forwarding.**
   - `*rest`, `**kw`, and `***all` bind directly to `Tuple` values (`(*: T)`, `(**: T)`, `(***: T)`), with compiler rest-window elision (`ActiveRestWindow`) preserving identical observable semantics.
5. **Wire format and reflection.**
   - `TypeMeta` v28, `StaticValueGraph` v5, `SemanticWorld` v69, `ExecutableImage` v45, and `PortableBytecode` ABI v21 enforce `Tuple`-only ordered products and reject retired `Pack` identities with transactional `AllocationBudget` preservation.
   - `TypeDescriptor` and `TupleShapeDescriptor` reflect canonical `Tuple` shapes, positional/labeled lanes, and remainders.

## Consequences

- `Tuple` is the sole ordered product across syntax, static evaluation, bytecode, heap, and reflection.
- `Object` shrinks to 40 bytes and `StaticValueId` to 4 bytes with lazy Mersenne61 hashing and bit-31 `StaticTupleId` tagging.
- Legacy `Pack` references in normative language specifications and `validate_registry.py` are updated to `Tuple` and `Unit`.
