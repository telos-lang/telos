# RIF-003 — Numeric Int/Float fast paths

Priority: **P0**  
State: **OPEN**  
Relationship: this is the generalized architecture behind runtime-opt RTO-003.

## Phase A — one Int operation

Use RTO-001 evidence to choose one of `+`, `*`, `~/`, `%`.

Eligibility:

- one executable bilateral orientation;
- exact canonical callable;
- exact Int operand shape;
- cheap target/world guard;
- reusable canonical kernel.

Emit:

```text
GuardRuntimeIntrinsic
RuntimeIntrinsicBinary Numeric<Op>IntInt
<existing bilateral fallback>
```

Overflow is handled by the same exact Int/BigInt kernel and is not itself deoptimization.

## Phase B — Float/Float

Recommended first Float operations:

1. add/multiply;
2. compare;
3. unary predicates (`isFinite`, `isNaN`, etc.);
4. abs/negate.

Preserve IEEE semantics exactly.

## Phase C — mixed Number

Add:

```text
IntFloat
FloatInt
```

shapes only after the exact Number typed-arm/callable identity is proven by semantic lowering.

## Phase D — broader numeric kernels

Bit operations, shifts, floor-div/rem, pow, Float rounding/FMA.

Prioritize cheap kernels where dispatch overhead is a large fraction of total cost.

## Files

- `packages/universe/src/number.telos`;
- `packages/universe/src/int.telos`;
- `packages/universe/src/float.telos`;
- `telos-core/src/primitive/number.rs`;
- `telos-core/src/primitive/int.rs`;
- `telos-core/src/primitive/float.rs`;
- `telos-core/src/compiler/lib/expr.rs`;
- semantic bilateral plan projection.

## Required differentials

- custom numeric type;
- reflected operator;
- Unsupported decline;
- publication/redefinition;
- Int overflow;
- Float NaN/signed zero/infinity;
- artifact-loaded execution.
