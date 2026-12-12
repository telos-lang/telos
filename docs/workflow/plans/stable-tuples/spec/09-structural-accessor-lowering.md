# Structural Tuple accessor lowering

**Status:** Draft implementation specification  
**Depends on:** `08-structural-accessor-semantic-identity.md`
**Owns:** Structural executable lowering and representation-neutral lane read contract; 30 owns receiving executable validation.

## Purpose

This document defines how a semantically proven Tuple component projection becomes executable code.

The core rule is:

> Once semantic analysis has proved the Tuple component, lowering must not rediscover it through selector dispatch or runtime label search.

The lowering receives a canonical lane-relative Tuple slot and exact result type and selects the cheapest representation-specific read.

## Semantic input

Lowering consumes a structural projection fact containing at least:

```text
receiver/owner Tuple authority
slot = Positional(i) | Labeled(i)
value_type
```

The source access may have been ordinal or labeled, but executable projection consumes only the canonical lane-relative slot.

The semantic layer has already proved guaranteed fixed-coordinate authority under specs 08 and 25; no unresolved symbolic claim is executable unchecked. Source spelling remains diagnostic/source-index metadata rather than executable identity.

## Lowering decision tree

The preferred lowering order is:

```text
structural Tuple projection
    │
    ├── receiver is compiler virtual product
    │      → scalar/local projection
    │      → no Tuple object
    │
    ├── receiver is ephemeral constructor
    │      → construct directly into virtual slots
    │      → load projected slot
    │
    ├── receiver has a fused metadata/reflection projection
    │      → metadata element read
    │      → reify only addressed element
    │
    └── ordinary runtime Tuple value
           → GetTupleSlot { lane, index }
```

The first three cases may eliminate the generic runtime Tuple projection entirely when qualified. The virtual and ephemeral branches consume the complete checked projection classification of 36/38: a scalar read, a nested subshape observation, or a realized child followed by the remaining ordinary checked path. Unsupported optional paths select checked ordinary lowering before commitment; a missing mandatory semantic fact is not fallback authority. Disabled mode gates both plan collection and consumption.

## Canonical bytecode

The final runtime bytecode for a proven ordinary Tuple projection should be a Tuple-specific operation conceptually equivalent to:

```text
GetTupleSlot { lane, index }
```

The exact opcode number and operand width remain subject to executable validation and coordinated version allocation under 30/31. Each semantic lane index is currently naturally represented as `u32`; Stable Tuples must not silently narrow it.

The existing `GetDataProductSlot` lowering stores semantic indexes as `u32` but currently casts them to a `u16` bytecode operand. A Tuple-specific path must either use a sufficiently wide operand or perform an explicit checked bound justified by an artifact/language limit. It must not inherit an unchecked truncating cast.

A statically known Tuple access should not use a generic message `Invoke`.

## Why a Tuple-specific opcode

The current `GetDataProductSlot` path is useful evidence but performs a runtime representation family classification across Pack, Record, and Data.

After semantic unification, a proven Tuple projection already carries stronger authority.

A Tuple-specific operation permits the VM to:

- skip behavioral dispatch;
- skip selector lookup;
- skip product-family discrimination;
- use Tuple representation tags directly;
- select root/slice/metadata-view behavior with a compact internal branch;
- expose precise runtime counters and optimization evidence.

A generic internal product-slot helper may still be shared below the opcode.

## VM kernel

The operation should enter a representation-independent Tuple slot kernel conceptually equivalent to:

```rust
fn read_tuple_slot(
    vm: &mut VM,
    receiver: Value,
    slot: TupleSlotCoordinate,
) -> Result<TupleSlotRead, RuntimeError>
```

where the internal result may distinguish an immediate value from a deferred/reentrant representation read if future metadata or represented storage requires it.

The common root/slice path should remain non-reentrant.

## Unit

A valid `GetTupleSlot` can never successfully address Unit.

A bytecode stream containing `GetTupleSlot` against a statically proven nullary Tuple should be rejected before execution or be unreachable by construction.

The VM should still fail closed if a malformed/forged executable reaches such a state.

## Materialized Tuple root

For a compact root:

```text
Tuple descriptor
+
ProductStorage
```

a `Positional(i)` slot maps directly to positional storage coordinate `i`; a `Labeled(i)` slot computes the concrete root coordinate from the root's actual positional length plus `i`, then loads through the Tuple's canonical product layout.

If the layout supports compact scalar slot representations, the existing product-layout machinery remains reusable.

## Tuple slice/view

A slice/view translates the view-relative lane coordinate through its positional or labeled backing range to the immutable root coordinate.

The translation is O(1).

It must not copy the slice or materialize a new root merely to read one slot.

## Metadata-backed Tuple

A metadata-backed Tuple maps the lane-relative slot to its source metadata element.

It may reify the requested language value lazily.

The full metadata Tuple is not materialized as a dense root solely because one component is projected.

Reflection-specific fusion may bypass `GetTupleSlot` entirely when the compiler can see the metadata source directly.

## Scalar-replaced Tuple

The existing virtual-product optimizer should treat the semantic lane-relative slot as the path root for scalar projection.

For:

```telos
let t = (a, b, c)
use(t.1)
```

a fully optimized body may contain only the scalar computation/storage for the constructor components plus a local load corresponding to `b`.

There is no requirement to emit `GetTupleSlot` when the product is virtual.

## Nested projections

For:

```telos
value.outer.inner
```

where both steps are proven structural projections, the product optimizer may flatten the path and project the nested scalar slot directly.

Otherwise the compiler may emit sequential exact structural reads.

No intermediate ordinary getter dispatch is introduced.

## Labels do not reach runtime lowering

For a proved named access:

```telos
t.other
```

semantic analysis has already translated `other` to a fixed `Labeled(i)` slot.

The ordinary runtime projection bytecode does not need the label Symbol.

This is important: label lookup is a compile-time operation for fixed Tuple labels.

## Bounds checks

A semantically proved structural projection does not need a user-visible runtime bounds check.

The executable validator and VM may retain defensive checks against malformed artifacts or internal bugs, but valid compiled code has already proved the lane and lane-relative index.

## Type checks

The result does not require a dynamic type assertion merely because the source used structural access.

The semantic `value_type` is established from the Tuple type.

Runtime represented-slot machinery may enforce its own physical representation contracts, but that is separate from a source-level `Dynamic` cast.

## Interaction with behavioral getters

Structural projection lowering consumes a finalized structural resolution, not an independent precedence decision. Behavioral-first resolution is owned by the checker.

If semantic analysis published a structural projection, the compiler must not later replace it with a resolved getter invocation or DNU path.

## Specialized explicit lookup lowering

Consume the checked canonical callable and lookup facts from `25-tuple-lookup-and-slice-shape-calculus.md`. Fixed-slot reads may share structural kernels without changing callable semantic identity; guaranteed variable-coordinate access may omit user-visible bounds failure paths; conditional access must retain checks. On a statically impossible safe access, evaluate the receiver and key as required and construct the specialized None; an accepted generic raising access specialized later to impossible preserves its runtime raise. Preserve receiver/key evaluation, Option wrapping, raising semantics, and physical representation checks. Semantic payload precision does not alone authorize an unboxed physical load.

## Existing implementation migration

The current path:

```text
AssociatedResolutionKind::DataExpansionField
    ↓
AssociatedLoweringSpec::GetDataProductSlot
    ↓
Bytecode::GetDataProductSlot
```

is a useful transitional implementation.

Stable Tuples should:

1. generalize semantic projection identity;
2. teach the transitional path to project Tuple if needed;
3. introduce the final Tuple-specific lowering/bytecode path;
4. remove Pack handling from the old generic product-slot path when Pack runtime identity disappears.

## Artifact validation

Executable validation must ensure that a Tuple-slot projection is authorized by the semantic executable metadata for the site.

Portable artifacts must not be able to forge an arbitrary slot read against an unrelated receiver shape.

The validator should reject:

- slot overflow;
- a projection site with no Tuple authority;
- a lane coordinate inconsistent with the proven fixed Tuple component;
- incompatible result-shape metadata where encoded.

## Observability

Runtime counters should distinguish exact Tuple slot projection from generic invocation.

This allows performance qualification to verify that hot Tuple access is using the structural path.

## Required verification

For closed Tuple source such as:

```telos
let t = ("a", "b", other: "c")
System.consume(t.0)
System.consume(t.other)
```

the compiled access sites must contain no ordinary getter `Invoke`, no DNU construction, and no runtime label search.

Optimizer tests should additionally prove that a nonescaping Tuple can eliminate even the Tuple-slot opcode.
