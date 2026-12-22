---
ticket_code: T0149
---

# opt.product.small-word-arena-storage — Keep small multiword materialized products inside the existing Object slot

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/product/storage.rs::ProductStorage::new inlines at most two words; heap/object.rs asserts Object size <= 48.

**Remaining** Measure Object and candidate carrier sizes plus real word-length distribution. Reject any arm that widens the arena slot; verify GC, equality and source-free parity.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **16 of 26**  
Priority: **P1–P2**  
Estimated effort: **M–L**  
Expected benefit: **High residual allocation/locality win if layout fits**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Explore a specialized materialized product representation that stores a small fixed number of physical words directly inside the existing 48-byte heap `Object` arena slot, avoiding both the product-payload Box and `ProductWords::Heap` allocation where possible.

This is a representation experiment with a hard size gate.

## Motivation

After `opt.product.arena-inline-payload`, small Data/Record payload structs may live directly in the arena, but generic `ProductStorage` still switches to:

```rust
ProductWords::Heap(Box<[u64]>)
```

above two physical words.

Current ordinary `Int` fields use `ProductSlotRepr::Value`, so a two-Int product can occupy four words even when every value is semantically small.

A specialized object-level small-word arm may avoid that secondary allocation without requiring numeric range proof.

## Hypothesis

A compact object payload conceptually containing:

```text
descriptor id
layout/representation id
up to N raw words
```

may fit within the existing `Object` slot for an N larger than the generic two-word ProductStorage inline capacity.

Do not assume N=4. Measure actual Rust layout.

## Hard invariant

```text
size_of::<Object>() == 48
```

must remain true.

If a candidate arm widens the arena slot, reject it unless a separate whole-heap study proves the global memory/cache tradeoff beneficial. This ticket does not authorize widening.

## Design direction

Prefer a distinct small physical carrier over globally expanding `ProductWords::Inline` if expanding the latter enlarges `TupleObject` or other common variants.

Possible conceptual representations:

```text
DataSmall / DataLarge
RecordSmall / RecordLarge
TupleSmall / TupleLarge
```

or a shared internal product carrier tagged with semantic category.

The exact enum shape is implementation-dependent; semantic Data/Tuple/Record categories must remain observable exactly as today.

## Layout metadata

The small arm must retain enough authority for:

- exact semantic descriptor/type recovery;
- logical component mapping;
- precise GC offsets for embedded Value words;
- represented-storage projection;
- equality/hash/`===`;
- reflection/rendering/pattern matching.

Do not remove layout metadata merely to squeeze an extra payload word unless the replacement lookup is cheaper and proven correct.

## GC

A small inline product containing universal `Value` slots can contain ObjRefs.

The tracer must use the product layout's precise GC offsets over the embedded word region. Scalar-only words must never be interpreted as roots.

Forced-GC tests with mixed scalar/reference components are mandatory.

## Construction selection

Canonical materialization chooses:

```text
word_len <= small-arm capacity
    -> small arena representation

otherwise
    -> generic ProductStorage heap fallback
```

where represented-storage and exact-type requirements permit the small arm.

This selection is physical only and must not change semantic value identity.

## Interaction with proven native slots

`opt.data.proven-native-slot-layout` can reduce physical word count and therefore increase small-arm coverage.

However, this ticket must remain useful without that proof. A four-word canonical product may qualify even when its two `Int` components remain universal Values.

## Measurement

Before implementation, capture:

```text
size_of::<Object>()
size_of::<ProductStorage>()
size_of::<DataObject>()
size_of::<RecordObject>()
candidate small-arm size for N=2,3,4,...
distribution of materialized product word lengths
ProductWords::Heap allocations by word length
```

Choose the maximum capacity justified by both arena fit and real workload distribution.

## Acceptance

- `Object` remains 48 bytes;
- eligible small materialized products perform zero `ProductWords::Heap` allocations;
- if combined with arena-inline payload, eligible Data/Record perform no secondary host allocation at all;
- exact typing, value semantics, represented storage, GC and source-free artifacts remain correct;
- workload evidence shows meaningful coverage of residual materialized products.

## Stop conditions

Stop if:

- no useful capacity above two words fits the 48-byte arena;
- residual >2-word product materialization is negligible after rank-13 re-profile;
- added object-dispatch complexity outweighs allocation savings;
- precise GC/layout access becomes materially slower on the dominant path.

## Non-goals

- changing universal `Value` width;
- global NaN boxing;
- widening the heap arena slot;
- replacing typed collection layout;
- changing product semantics.

## Finish gate

Close only when a measured small-word capacity fits the existing arena, removes a meaningful secondary allocation class, and passes representation/GC parity.
