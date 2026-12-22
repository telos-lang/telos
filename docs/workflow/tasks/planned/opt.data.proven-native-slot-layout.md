---
ticket_code: T0148
---

# opt.data.proven-native-slot-layout — Use proof-authorized native product slots without narrowing Telos semantics

State: **PLANNED**
Rank: **15 of 26**  
Priority: **P1–P2**  
Estimated effort: **L**  
Expected benefit: **High residual memory/allocation/locality win**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Allow materialized transparent products to use narrower physical component lanes such as `ProductSlotRepr::Int64` **only when authoritative optimization facts prove the value remains compatible with that physical representation**.

This ticket consumes proof; it does not infer machine representation from semantic type names.

## Verified current state

Product layouts already support:

```text
Int64
Float64
Bool
Symbol
Value
```

Current semantic lowering selects:

```text
Float  -> Float64
Bool   -> Bool
Symbol -> Symbol
Int    -> Value
```

for ordinary Data layout projection.

That `Int -> Value` fallback is correct because Telos `Int` includes values outside immediate/machine-width representation.

Consequently, absent explicit storage representation:

```text
Money(Int)      -> one Value component -> two words
Rate(Int, Int)  -> two Value components -> four words
```

and the latter exceeds the current two-word inline `ProductStorage` buffer.

## Required dependency

`opt.proof.numeric-range` must expose a physical compatibility fact that is stronger than semantic `Int`.

Conceptual facts:

```rust
enum IntegerPhysicalFact {
    Unknown,
    ImmediateCompatible,
    FitsI64,
    Exact(i64),
    Range { min: BigIntBound, max: BigIntBound },
}
```

The exact shape may differ, but the rule is fixed:

> semantic `Int` alone never authorizes `ProductSlotRepr::Int64`.

## Representation plurality

A site-local or flow-local range proof cannot mutate the one canonical semantic identity of a Data specialization.

If two values of the same exact Data type may have different physical representations, preserve a strict distinction:

```text
semantic Data descriptor identity
        !=
physical representation/layout identity
```

The runtime must be able to recover the same exact type/class/value semantics from every approved physical representation.

Design a descriptor-owned or VM-local representation variant table rather than cloning semantic type identity.

Conceptually:

```rust
struct ProductPhysicalPlan {
    semantic_descriptor: RuntimeDataDescriptorId,
    layout: ProductLayoutId,
    guard: PhysicalEligibility,
}
```

The implementation need not use this exact structure.

## Candidate authorization

An `Int64` slot is legal only when the entire lifetime of that materialized storage is covered by proof.

Examples:

- exact constant known to fit;
- range-proven arithmetic result;
- specialized exact call result with preserved proof;
- explicitly represented physical storage whose canonical contract already establishes the lane.

Decline when:

- proof is absent;
- a control-flow join widens to unknown;
- value can promote to LargeInt before storage;
- a dynamic/opaque source supplies the component;
- represented-storage semantics require a different physical type.

## Construction and fallback

Preferred execution:

```text
proof says FitsI64
    -> write Int64 word

proof unavailable / widened
    -> canonical Value slot
```

If the chosen representation requires a runtime guard, its failure must fall back without changing evaluation/failure semantics. Avoid guard-heavy physical variants unless profiling justifies them.

## Projection

Loading an `Int64` physical slot must produce the canonical logical Telos `Int` value when a universal `Value` is required.

Within a proven scalarized region, a later optimization may consume the native lane directly; this ticket does not require typed VM locals.

## Expected concrete win

For a proven `Rate(Int, Int)`:

```text
canonical universal layout:
    Value + Value = 4 words
    -> ProductWords::Heap

proven native layout:
    Int64 + Int64 = 2 words
    -> ProductWords::Inline
```

So one proof can reduce payload width and eliminate the ProductWords heap allocation.

## GC

Native scalar slots contribute no GC edge.

The physical layout's precise GC offsets must remain authoritative. Mixed layouts containing `Value` leaves must trace exactly those leaves and no scalar-only lanes.

## Artifact boundary

Portable artifacts should carry stable proof/recipe authority where already supported, not VM-local `ProductLayoutId` identities.

A loaded VM may prepare/intern an eligible physical layout from stable facts.

Do not serialize process-local representation IDs merely to avoid rebuilding a layout.

## Telemetry

Report:

```text
native_slot.candidates
native_slot.authorized.Int64
native_slot.rejected.<reason>
native_slot.words_before
native_slot.words_after
native_slot.product_heap_buffer_avoided
native_slot.runtime_guard_hit/miss
```

## Acceptance

Required:

- LargeInt and overflow semantics remain exact;
- semantic `Int` alone never selects `Int64`;
- same semantic Data type may safely use canonical or specialized physical representation without observable identity difference;
- equality/hash/`===`/reflection/patterns agree across representations;
- precise GC maps are correct;
- a two-Int product can demonstrate four-word -> two-word storage where proof exists;
- source-free artifact execution preserves proof/fallback behavior.

## Relationship to other tickets

- `opt.proof.numeric-range` produces the authority.
- `opt.product.small-word-arena-storage` can benefit even when proof is unavailable.
- `opt.data.compact-immutable-values` is a separate immediate one-field residual representation.
- `opt.runtime.typed-scalar-locals` may later keep these physical values untagged in frames as well as in materialized storage.

## Finish gate

Close only when proof-authorized native lanes are representation-independent, source-free safe, and show a measured or structurally decisive reduction in residual product storage/allocation.

## Live source reconciliation — 2026-12-21

Lifecycle **PLANNED**. Physical storage supports narrow lanes, while ordinary Int projection remains Value. Proof-authorized Int64 layout selection is a separate proposed optimization; preserve LargeInt semantics and GC masks.

Source anchors: `telos-core/src/modules/semantic_lowering.rs::project_slot_repr_type`; `telos-core/src/product/storage.rs::ProductStorage`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.
