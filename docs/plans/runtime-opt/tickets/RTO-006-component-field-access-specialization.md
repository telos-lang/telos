# RTO-006 — Optimize existing direct Data/component projection

Priority: **P1**  
State: **OPEN**  
Depends on: RTO-001 for ranking; coordinate representation work in RTO-009.

## Problem

Both Ecom benchmarks repeatedly read small immutable fields/components:

- `Money.minorUnits`;
- `DiscountPolicy.basisPoints` and `minimum`;
- `Rate.numerator` / `denominator`;
- data/enum payloads and static `Rounding` cases.

The runtime already has dedicated Data bytecodes and direct `ProductStorage` projection. The remaining question is how much descriptor/layout/component mapping and duplicate classification is still paid per read, and how often LANG005 P2 can avoid a materialized product entirely.

Ordinary user getters remain method dispatch; this ticket is primarily about the existing Data/product execution path.

## Distinguish semantic access categories

Before implementation, classify:

1. ordinary class instance stored field;
2. `data` component projection;
3. ADT case payload;
4. singleton/zero-payload data/enum;
5. hidden/internal layout slot;
6. user-defined getter method;
7. structural/protocol projection;
8. foreign/transplanted method field access with representation guard.

Only categories whose semantics are storage projection may bypass method dispatch.

## Existing executable substrate

Current bytecodes already include:

- `GetDataComponent`;
- `GetDataProductSlot`;
- `ConstructData`;
- `LoadDataSingleton`.

Do not add another direct component opcode merely to restate these semantics.

The useful additional executable metadata, if measurement justifies it, is a **prepared component accessor** that can cache/reconstruct:

```text
semantic DataComponentId
expected exact descriptor / descriptor cache
physical product slot
represented-slot information
layout facts needed for load
```

Portable artifacts carry stable semantic identity; VM-local descriptor IDs remain materialized/cache state.

## Fast path

Materialized exact Data:

```text
Value
 -> classify Data once
 -> descriptor guard/cache
 -> prepared product slot
 -> represented Rep.read OR ProductStorage load
 -> push Value
```

Virtualized LANG005 product:

```text
component identity
 -> scalar local/frame slot
```

There is already no selector/method lookup for ordinary `GetDataComponent`; success is reducing descriptor/layout/mapping work or eliminating materialization.

If the guard fails because an operation is executed against a foreign/incompatible representation, preserve the current representation error rather than reading arbitrary storage.

## Interaction with RTO-009

LANG005 P2 may keep eligible products virtual, and only residual RTO-009 work may introduce another materialized representation. Component access must therefore remain representation-independent at the descriptor/product-plan level:

```text
Money descriptor
  heap representation -> slot load
  compact representation -> payload extract
```

Do not hard-code `Money` or assume every data value is an `Object::Data`.

## Reflection

Reflection must still report the semantic component and nominal data type independently of storage. Direct access metadata should retain stable semantic component identity where existing reflection/debugger APIs need it.

## Compiler/lowering map

Audit:

- field/component expression lowering in `telos-core/src/compiler/lib/`;
- data/ADT construction lowering specs in `chunk.rs`;
- storage representation registry;
- `Bytecode::GetField` and `SetField` handlers;
- data/ADT registry component lookup;
- semantic selected component targets.

RTO-004's selected trait component target may be able to reuse the same direct projection primitive.

## Correctness tests

- normal class field;
- immutable data component;
- ADT variant payload;
- singleton data/enum;
- generic data component;
- structural requirement selecting a data component;
- hidden slot;
- incompatible foreign layout;
- user getter with same apparent name must still dispatch;
- reflection before/after optimization;
- GC with referenced payload;
- source-denied loaded artifact.

## Structural counters

RTO-001/RTO-006 should distinguish:

- direct slot/payload load;
- data registry lookup;
- method getter dispatch;
- representation guard failure.

Success means repeated proven component reads stop touching generic lookup paths.

## Performance gates

- field/data microbench;
- `signedFiscalRoundingBatch` for Rate fields;
- pricing for Money/Policy fields;
- generic/structural cases for regression.

Do not retain a new opcode if direct projection is rare and code-footprint cost outweighs dispatch savings.


## Source-level categories should map to different executable operations

A major implementation risk is treating all dotted reads as "field access."

The compiler should distinguish the semantic target before lowering:

```text
stored class field
data component
ADT payload
user getter
trait requirement selected to data component
dynamic structural/member send
```

Only storage projections are candidates for direct component access.

A user getter can have arbitrary behavior and remains a method call even if its name matches a stored component.

## Leverage existing executable trait selection

`ExecutableTraitSelectionTarget` already has:

```rust
DataComponent(DataComponentId)
```

This means the runtime already represents a semantic decision that a requirement is fulfilled by a data component rather than a callable.

RTO-006 should make that target execute through the same prepared component descriptor used by direct source component reads.

Do not synthesize a closure/method wrapper solely to reuse call machinery if a direct projection is semantically correct.

## Descriptor cache model

`ExecutableSemanticPool` already stores:

- `data_constructions`;
- `data_construction_caches: Cell<Option<RuntimeDataDescriptorId>>`.

A similar install/lazy-cache pattern may work for component descriptors:

```rust
struct ExecutableDataComponent {
    declaration/component identity,
    descriptor slot,
    expected representation/layout,
}
```

At runtime, cache the resolved `RuntimeDataDescriptorId` or direct component layout index.

The cache must be invalidated/rebuilt according to data descriptor lifetime, not ordinary method-world publication unless those are coupled.

## Representation guard

For heap data, the fast path may be:

```text
Value -> data object -> descriptor id == expected -> fields[index]
```

For future compact data:

```text
Value -> compact-data tag/descriptor -> inline payload extract
```

The executable component target should not care which physical path is used beyond a descriptor/representation dispatch.

## Construction/access symmetry

Data construction and component access should share one representation descriptor.

A descriptor should answer:

- how to construct;
- how many components;
- component physical order;
- whether payload contains GC references;
- behavior/nominal identity;
- compact vs heap representation.

This is the foundation for RTO-009. Avoid adding a component-only shortcut that later conflicts with compact construction.

## Hot Ecom access inventory

RTO-001/RTO-006 should count component IDs or at least categories for:

- `Money.minorUnits`;
- `DiscountPolicy.basisPoints`;
- `DiscountPolicy.minimum`;
- `Rate.numerator`;
- `Rate.denominator`.

If these dominate, prioritize direct descriptor caching.

## Generic data caution

For generic data, a component's *physical slot* can remain fixed while its runtime type evidence varies.

Direct storage access is still possible, but checked/reflective operations may need environment/evidence.

Do not make direct slot access contingent on erasing generic semantics; separate physical projection from type interpretation.

## Error equivalence

The current runtime may produce specific internal/user-visible errors for:

- wrong representation;
- stale descriptor;
- invalid foreign receiver;
- malformed artifact component index.

The specialized path must preserve classification. A bounds panic is never an acceptable replacement for a validated runtime error.

## Suggested stages

### A. Data component descriptor

Resolve a source-proven component to descriptor + index, but still use heap representation.

### B. Trait-selected DataComponent

Route `ExecutableTraitSelectionTarget::DataComponent` through A.

### C. Component bytecode/site specialization

Remove generic registry lookup on repeated access.

### D. Compact representation integration

RTO-009 teaches the descriptor how to extract an inline payload.

## Evidence

Report:

- component reads/application;
- descriptor/registry lookups before/after;
- method sends avoided for trait-selected components;
- heap accesses before/after;
- code/artifact size change;
- pricing/fiscal runtime change.
