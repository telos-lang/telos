# RIF-003 — Numeric Int/Float runtime intrinsics

Priority: **P0**  
State: **OPEN**  
Relationship: generalized implementation of runtime-opt RTO-003.  
Depends on: RTO-001, RIF-001, RIF-002; RIF-008 before source-free completion.

## Phase A — first Int operator

Choose by RTO-001.

Preferred candidates if frequencies are close:

```text
NumberMul
NumberAdd
NumberSub
```

before floor-div/mod because their semantic kernels are simpler.

### Fast domain

```text
semantic domain: Int × Int
fast shape: ImmediateInt × ImmediateInt
```

LargeInt input misses.

### Kernel

Extract one helper from `number.rs`.

Example:

```text
exact_int_mul_i64(vm, left, right)
```

The ordinary `number_mul` PromotedPair::Int arm calls the same helper.

Overflow calls the existing BigInt kernel and remains a fast-path hit.

### Compiler CFG

Modify only the single-orientation branch of `compile_bilateral_binary`.

```text
GetLocal receiver
GetLocal argument
TryRuntimeIntrinsic -> miss generic
Jump success
generic:
  current emit_bilateral_candidate
...
```

Do not alter the two-candidate path.

## Phase B — Float × Float

Add `FloatFloat` fast shape.

Start with the same measured arithmetic operation plus one additional high-frequency operation if justified.

No representation miss is expected for a value already proven Float, but use `TryRuntimeIntrinsic` until the compiler has a representation proof strong enough to use unconditional `RuntimeIntrinsic`.

## Phase C — unary Float predicates

Once ordinary exact-call lowering can publish intrinsic facts, add cheap operations such as:

- isFinite;
- isNaN;
- isInfinite;
- abs.

These are likely excellent relative wins because their kernels are tiny.

## Phase D — mixed Number

Add:

```text
ImmediateIntFloat
FloatImmediateInt
```

first.

LargeInt mixed inputs remain generic.

Do not silently convert arbitrary BigInt to f64 outside the canonical Number semantics.

## Phase E — comparison

Add NumberCompare only after result/reflected semantics are explicitly handled.

Initially retain `ValidateOrdering` if in doubt.

## Phase F — floor-div/mod/pow

Only after canonical helper extraction covers all error, finite, sign, rational and numeric-limit semantics.

## Required tests

Int:

- min/max immediate;
- overflow;
- LargeInt miss;
- numeric limit.

Float:

- ±0;
- NaN;
- infinities;
- subnormal;
- finite extrema.

Semantic:

- custom numeric;
- reflected override;
- virtual candidate;
- private decline;
- checked boundary;
- source-free artifact.

## Performance gates

Report:

- bytecodes/operator;
- intrinsic hit rate;
- generic fallback rate;
- TryInvokeExact reduction;
- activation reduction;
- microbenchmark timing;
- Ecom fiscal timing;
- Ecom pricing regression.

## Exit criteria

Do not expand beyond Phase A unless structural evidence shows the intended lookup/activation work is actually gone.
