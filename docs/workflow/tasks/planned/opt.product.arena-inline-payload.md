---
ticket_code: T0146
---

# opt.product.arena-inline-payload — Inline small Data/Record payload structs in Object arena slots

State: **PLANNED / NOT AUTHORIZED**  
Rank: **4 of 26**  
Priority: **P0–P1**  
Estimated effort: **S–M**  
Expected benefit: **High residual materialization win / low implementation risk if size invariant holds**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Remove one host heap allocation and one pointer indirection from every residual materialized Data/Record value **without increasing the physical size of every heap arena slot**.

## Verified current representation

Current heap variants are structurally asymmetric:

```rust
Tuple(TupleObject),
Record(Box<RecordObject>),
Data(Box<DataObject>),
```

while all three payload structs are fundamentally:

```text
u32-like runtime descriptor id
ProductStorage
```

`TupleObject` is already inline in `Object`.

The repository separately enforces:

```rust
const _: () = assert!(std::mem::size_of::<Object>() <= 48);
```

The first task is therefore a measured layout proof, not an assumption about Rust enum layout.

## Proposed change

Attempt:

```rust
Record(RecordObject),
Data(DataObject),
```

while preserving:

```text
size_of::<Object>() == 48
```

as a hard invariant.

If either variant widens `Object`, do not land the inline representation for that variant.

## Why this matters

For a small materialized Data value whose `ProductStorage` already uses `ProductWords::Inline`, the current host allocation shape is approximately:

```text
SlotMap Object
  -> Box<DataObject>
       -> inline ProductStorage words
```

Target:

```text
SlotMap Object
  contains DataObject
  contains inline ProductStorage words
```

This does not reduce guest-object count, but removes:

- one Rust allocator operation;
- one pointer load;
- one independently allocated payload;
- associated allocator metadata/locality loss.

Compiler virtualization remains the primary optimization; this ticket makes unavoidable materialization cheaper.

## Scope

Initial scope:

- `Object::Data`;
- `Object::Record`.

Use `Object::Tuple` as the established inline control.

Do not automatically unbox `AdtCaseObject`, `PackObject`, or other larger payloads. Measure each independently in a later ticket if profiling justifies it.

## Required source audit

Update all exhaustive object matches and allocation/access paths, including:

- heap allocation helpers;
- mutable/immutable accessors;
- tracing;
- estimated heap bytes;
- equality/hash/render/reflection;
- runtime Data construction;
- Record construction;
- tests pattern-matching on boxed payloads.

No semantic representation may observe whether the host payload was boxed.

## Measurement contract

Record before/after:

```text
size_of::<Object>()
size_of::<TupleObject>()
size_of::<RecordObject>()
size_of::<DataObject>()
size_of::<ProductStorage>()
```

Under allocation profiling/counters, distinguish:

```text
guest Object insertion
DataObject host Box allocation
RecordObject host Box allocation
ProductWords heap allocation
```

## Acceptance

Mandatory:

- `size_of::<Object>() == 48`;
- Data/Record behavior, exact typing, GC, equality/hash/`===`, reflection and rendering remain unchanged;
- residual Data/Record materialization performs zero payload-Box allocations for converted variants;
- forced-GC coverage remains clean;
- source-free artifacts require no representation-schema change.

Performance evidence should include a Data-heavy Ecom run, but the structural allocation removal is independently valuable if the arena-size invariant remains unchanged.

## Stop condition

If inlining either payload expands `Object` above 48 bytes, reject that conversion. Do not trade one per-object Box for larger slots across the entire heap without a separate whole-heap memory/performance study.

## Relationship to later work

- `opt.product.small-word-arena-storage` explores a stronger specialized representation for larger small products.
- `opt.data.compact-immutable-values` is a distinct immediate-Value representation.
- `opt.data.materialization-attribution` determines how much residual materialization remains after compiler elimination.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/heap/object.rs::Object has inline Tuple and boxed Record/Data. Its compile-time size bound is at most 48 bytes. heap/mod.rs::alloc_data and alloc_record construct the boxes.

The planned conversion must preserve the whole-arena bound. Measure actual layout and allocation removal independently for each variant; no conversion has been established. No tests or builds were run for this review.
