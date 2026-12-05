# RTO-006 — Specialize proven component and field access

Priority: **P1**  
State: **OPEN**  
Depends on: RTO-001 for ranking; coordinate representation work in RTO-009.

## Problem

Both Ecom benchmarks repeatedly read small immutable fields/components:

- `Money.minorUnits`;
- `DiscountPolicy.basisPoints` and `minimum`;
- `Rate.numerator` / `denominator`;
- data/enum payloads and static `Rounding` cases.

If a compiler-proven component read still performs generic object-category checks, registry lookup, getter dispatch or representation discovery, the cost is multiplied across every arithmetic operation.

The runtime already has `GetField` and specialized data/ADT machinery. This ticket determines which reads can become a direct descriptor/slot operation.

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

## Target executable metadata

For a proven storage component, lowering should be able to carry:

```text
representation descriptor / storage kind
slot or component index
expected behavior/descriptor guard
source component identity for diagnostics/reflection
```

Potential bytecode forms include a compact direct component opcode or extending existing `GetField` metadata. Prefer minimal opcode growth and reuse existing representation descriptors.

## Fast path

```text
value
 -> cheap representation/descriptor guard
 -> direct slot/payload load
 -> push Value
```

No selector decode, method lookup or registry search when descriptor identity is already known.

If the guard fails because an operation is executed against a foreign/incompatible representation, preserve the current representation error rather than reading arbitrary storage.

## Interaction with RTO-009

RTO-009 may make eligible immutable data non-heap-backed. Component access must therefore be representation-polymorphic at the descriptor level:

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
