# Ecom source-to-runtime execution traces

## Purpose

This document ties the benchmark source to current compiler/runtime mechanisms. It is not a disassembly claim; exact emitted bytecode must be captured by RTO-001.

The point is to tell an implementer where to look when a benchmark counter moves.

## Pricing trace

Representative source:

```telos
export fn priceBatch(_ count: Int) -> Money {
  let policy = DiscountPolicy(1000, Money(0))
  let apply = &policy.apply(_)
  let mut total = Money(0)
  let mut index = 0
  while index < count {
    total = total.plus(apply(Money(1000 + index % 10 * 10)))
    index = index + 1
  }
  total
}
```

### Setup

#### `Money(0)`

Expected execution family:

```text
semantic Data constructor
 -> DataConstructionLoweringSpec
 -> ConstructData / descriptor cache
 -> ProductStorage
 -> DataObject allocation
```

unless LANG005 P2 virtualizes the construction.

Relevant tickets:

- RTO-009/LANG005 P2;
- RTO-011.

#### `DiscountPolicy(...)`

Same Data construction machinery. This object is long-lived for the whole benchmark and is not the primary allocation concern.

#### `&policy.apply(_)`

Current callable-reference lowering should determine whether this becomes a live exact `FamilyObject`.

Important runtime facts:

- `FamilyObject` retains receiver + exact selector/pattern + authority;
- exact Family authority is live, not a frozen Method;
- `BoundMethodObject` is a different frozen capability.

Relevant tickets:

- RTO-005;
- RTO-002 for predecoded exact selector shape.

## Pricing loop

### `index < count`

Relational/operator lowering. Determine whether this uses bilateral machinery or a dedicated comparison path in the current compiler.

Count emitted operator bytecodes before assuming cost.

Relevant ticket: RTO-003 only if this path uses bilateral numeric execution.

### `index % 10 * 10`

Both remainder and multiplication are candidate hot numeric operations.

Current bilateral lowering may emit:

- `BilateralPreferReflected`;
- `TryInvokeExact`;
- candidate arm/disarm;
- ordinary Invoke for environment-bearing selected members.

Relevant ticket: RTO-003.

### `Money(...)`

Likely one Data materialization per iteration unless product virtualization or later call optimization eliminates it.

Relevant:

- LANG005 P2 / RTO-009;
- RTO-011.

### `apply(...)`

This is the strongest RTO-005 discriminator.

If `apply` is a live exact Family, each call should currently enter Function/Family activation and resolve the live target under current world semantics.

Measure:

- exact Family activation count;
- selector decode;
- shape label construction;
- method lookup;
- world capture;
- cache opportunities;
- frame/native activation.

### `DiscountPolicy.apply`

Source:

```telos
apply(_ amount: Money) -> Money {
  if amount.minorUnits < minimum.minorUnits { return amount }
  if basisPoints < 0 or basisPoints > 10000 { return amount }
  Money(amount.minorUnits - (amount.minorUnits * basisPoints) ~/ 10000)
}
```

Hot runtime mechanisms:

- Data component reads for `Money` and `DiscountPolicy`;
- numeric comparison/multiply/subtract/floor-divide;
- Data result construction.

Relevant:

- RTO-006;
- RTO-003;
- RTO-009/RTO-011.

### `total.plus(...)`

Ordinary method call on `Money`.

Potential current path:

```text
Invoke
 -> selector/layout reconstruction
 -> world capture
 -> IC probe
 -> selected Method activation
 -> GetDataComponent x2
 -> numeric add
 -> ConstructData
```

Relevant:

- RTO-002;
- RTO-010;
- RTO-007;
- RTO-006;
- RTO-003;
- RTO-009.

This call is valuable because it combines nearly every major RTO mechanism.

## Fiscal trace

Representative source behavior:

```text
for 10,000 iterations:
  total = total + rate.apply(i, rounding: HalfEven)
```

### `Rate.apply`

Expected runtime categories:

- ordinary method call / IC;
- Rate Data component reads;
- multiple bilateral numeric operations;
- branch/jump bytecodes;
- enum/singleton Rounding match;
- frame activation/return.

Unlike pricing, there should be little repeated positive-arity domain Data allocation.

That makes fiscal the control for:

- RTO-002 call-site cost;
- RTO-003 bilateral arithmetic;
- RTO-006 component cost;
- RTO-007 frame/interpreter cost;
- RTO-008 per-opcode polling.

## Benchmark attribution table

| Source construct | Runtime mechanism | Primary ticket |
|---|---|---|
| ordinary method call | Invoke + IC + selected activation | 002/004/007/010 |
| exact `&obj.sel` call | live Family activation | 005 |
| numeric operator | LANG003 bilateral state machine + Number primitive | 003 |
| Data constructor | descriptor + ProductStorage + allocation | LANG005 P2 / 009 / 011 |
| Data component | GetDataComponent/ProductStorage | 006 |
| loop/jumps | interpreter dispatch | 007/008 |
| GC | Heap + safepoint service | 011/008 |

## Required evidence artifact

RTO-001 should preserve one disassembly per benchmark callable and annotate it with:

- opcode counts;
- which source operation each hot region corresponds to;
- call-site IDs/selectors;
- Data construction/component sites;
- bilateral candidates.

This source→bytecode→counter map is more actionable than a profiler flame graph alone.
