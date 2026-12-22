---
ticket_code: T0003
---

# opt.runtime.numeric-int-float-fast-paths — Numeric Int/Float intrinsic kernels and rollout

Priority: **P0**  
State: **OPEN**
Relationship: generalized implementation of runtime-opt opt.runtime.numeric-operator-specialization.  
Depends on: opt.proof.runtime-intrinsic-identity-and-proof, opt.bytecode.bytecode-and-vm-execution.  
Source-level forcing integration depends on: opt.artifact.artifact-validation-and-parity and opt.bytecode.scratch-free-hot-lowering.  
Generic predicate/unary expansion depends on: opt.call.selected-call-intrinsic-lowering.  
Complete-domain LargeInt expansion is split to: opt.runtime.complete-domain-largeint-lanes.

Current immediate-Int implementation evidence: [rank 18](../../logs/planning/optimization/program/evidence/post-weave/rank-18-opt.runtime.numeric-operator-specialization.md) and [rank 19](../../logs/planning/optimization/program/evidence/post-weave/rank-19-RIF-phaseG-ProductStorage.md).

## 1. Objective

Implement and validate the canonical numeric kernels and resolved executors that make scalar Number operations cheap once semantic authority is already proven.

The rollout is no longer open-ended. The decided sequence is:

```text
A. NumberMul forcing slice
B. Int + / - / *
C. Int < / <= / > / >= / compare
D. Float + / - / * and comparisons
E. Float predicates
F. mixed immediate Int/Float only if measured
G. richer division/modulo/pow only after explicit canonical kernel work
```

This ticket owns numeric kernels and executor registration. Scratch-free compiler CFG is opt.bytecode.scratch-free-hot-lowering. Generic selected-call publication is opt.call.selected-call-intrinsic-lowering.

---

## 2. Normative references

- [../KERNEL-FACTORIZATION.md](../../plans/optimization/runtime/intrinsics/KERNEL-FACTORIZATION.md)
- [../INTRINSIC-CATALOG.md](../../plans/optimization/runtime/intrinsics/INTRINSIC-CATALOG.md)
- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)

---

# Phase A — forcing `NumberMul`

## 3. Semantic/representation contract

Forcing site:

```text
operation:      NumberMul
semantic domain: Int × Int
representation: Guarded(ImmediateIntImmediateInt)
coverage:       FastShapeOnly
authority:      ExactCallable
```

LargeInt input is a representation miss in the forcing slice.

Overflow of two immediate operands is not a miss.

---

## 4. Canonical multiplication helper

Factor the immediate Int multiplication kernel from the current Number primitive.

Target API:

```rust
pub(crate) fn int_mul_i64_kernel(
    vm: &mut VM,
    lhs: i64,
    rhs: i64,
) -> PhResult<Value>;
```

Ordinary `number_mul`'s immediate-Int arm and RIF's `IntMulI64` executor must call the same helper.

Do not call the full `number_mul(vm, receiver, args)` native entry from RIF.

---

## 5. i128 overflow promotion

Replace the immediate-overflow route that constructs arbitrary-precision representations for both i64 operands with exact wide arithmetic.

For multiplication:

```text
i64 × i64 -> exact i128
```

Then:

1. enforce Telos integer bit/resource policy;
2. normalize exact result;
3. return immediate Int if representable;
4. otherwise allocate only the final LargeInt result.

No temporary LargeInt/BigInt heap operands from the two immediate values.

If the internal BigInt library requires an owned BigInt for final normalization, construct it from the exact i128 result once.

---

## 6. Forcing differential tests

Compare old canonical multiplication semantics with the factored helper for:

- `i64::MIN`;
- `i64::MAX`;
- -1, 0, 1;
- near-overflow values;
- all sign combinations;
- `MIN * -1`;
- `MAX * MAX`;
- configured integer-bit limits.

Require exact same result/error category.

---

## 7. Forcing executor tests

`IntMulI64`:

- immediate pair -> hit;
- result fits -> zero Telos heap allocation;
- overflow -> hit + promotion;
- LargeInt input -> representation miss under FastShapeOnly;
- Some(Int) -> miss;
- existential carrier -> baseline miss;
- numeric policy failure -> error, not fallback.

---

# Phase B — immediate Int arithmetic family

## 8. Add/sub kernel extraction

Add:

```rust
int_add_i64_kernel(...)
int_sub_i64_kernel(...)
```

using the same canonical pattern.

Exact wide results:

```text
i64 + i64 -> fits i128
i64 - i64 -> fits i128
```

Share final i128 normalization/promotion helper with multiplication.

---

## 9. Executor set

Append:

```text
IntAddI64
IntSubI64
IntMulI64
```

All three:

- guarded raw immediate pair;
- zero allocation when result remains immediate;
- overflow remains intrinsic;
- same canonical errors as ordinary Number primitive.

---

## 10. Guard code-generation requirement

The immediate-pair guard should compile to a compact metadata test with one common miss branch where practical.

Verify release assembly/IR.

Do not merely assume two `as_int()` calls optimize optimally.

If necessary, add a focused raw-pair helper in `Value` representation code with a narrow visibility boundary.

Do not expose unsafe representation details broadly.

---

# Phase C — Int comparison predicates

## 11. Operations

Add:

```text
NumberLess
NumberLessEqual
NumberGreater
NumberGreaterEqual
NumberCompare
```

Primary representation:

```text
ImmediateIntImmediateInt
```

Predicates return immediate Bool.

`NumberCompare` returns canonical Ordering representation according to existing Telos semantics.

---

## 12. Comparison kernels

Prefer tiny canonical host-value helpers:

```rust
fn int_less_i64(lhs: i64, rhs: i64) -> bool;
fn int_less_equal_i64(lhs: i64, rhs: i64) -> bool;
...
```

Normal RIF execution wraps host bool as Telos Bool.

opt.bytecode.predicate-branch-fusion may later consume the host bool directly for branch fusion.

---

## 13. Comparison acceptance

Successful immediate predicate:

```text
heap allocation = 0
overflow path   = 0
method dispatch = 0
native activation = 0
```

For `NumberCompare`, retain any result validation required by canonical semantics until the trusted descriptor proves it redundant.

---

# Phase D — Float arithmetic and comparisons

## 14. Float representation

Float is immediate binary64.

Add executors:

```text
FloatAddF64
FloatSubF64
FloatMulF64
FloatLessF64
FloatLessEqualF64
FloatGreaterF64
FloatGreaterEqualF64
```

For baseline sites, validate the raw Float tag through `Guarded(FloatFloat)`.

Baseline Number-owned Float arithmetic remains guarded.

The current `Number.*(_)` typed Float arm constrains the argument but is still owned by `Number`; that exact callable domain is not automatically canonical `FloatFloat`. opt.proof.guaranteed-representation-proofs may emit a guaranteed binary Float lane only if a future exact callable/domain proof independently establishes both operand representations.

The first expected `CanonicalDomain` Float sites are Float-owned unary predicates such as `Float::isFinite`, not Number arithmetic.

For any genuinely guaranteed site admitted by opt.proof.guaranteed-representation-proofs, perform no release-mode representation eligibility check.

---

## 15. Float canonical helpers

Keep helpers minimal.

Examples:

```rust
fn float_add(lhs: f64, rhs: f64) -> Value;
fn float_less(lhs: f64, rhs: f64) -> bool;
```

Preserve exact Telos behavior for:

- NaN;
- ±Infinity;
- +0.0/-0.0;
- subnormals;
- finite extrema.

Ordinary predicates and total-order operations must remain distinct if their NaN laws differ.

---

# Phase E — Float predicates

## 16. Operations

After opt.call.selected-call-intrinsic-lowering provides ordinary selected-call lowering, add:

```text
FloatIsFinite
FloatIsNaN
FloatIsInfinite
FloatAbs
```

These are unary, immediate, zero-allocation kernels.

They should be among the cheapest RIF operations.

---

# Phase F — mixed immediate Int/Float

## 17. Scope

Only after measurement supports it, add:

```text
ImmediateIntFloat
FloatImmediateInt
```

for operations whose canonical Number coercion semantics are exact and already factored.

Do not:

- convert arbitrary LargeInt to f64 ad hoc;
- bypass canonical precision/range rules;
- introduce mixed lanes merely for catalog completeness.

LargeInt mixed handling belongs to opt.runtime.complete-domain-largeint-lanes if complete-domain coverage is justified.

---

# Phase G — richer numeric operations

## 18. Deferred operations

Do not add in the first numeric campaign:

```text
NumberDiv
NumberFloorDiv
NumberMod
NumberPower
```

until canonical helpers explicitly centralize:

- zero/division errors;
- sign laws;
- rational/mixed Float behavior;
- non-finite behavior;
- integer bit limits;
- signed-zero semantics where applicable.

These are not “just more executor variants.”

---

## 19. Structural counters

For every numeric operation, record in structural builds:

```text
attempts
fast hits
representation misses
semantic slow-lane hits
generic fallbacks
overflow promotions
intrinsic allocations
```

For the forcing slice also compare:

- `TryInvokeExact`;
- native activations;
- method lookup;
- scratch operations after opt.bytecode.scratch-free-hot-lowering.

---

## 20. Timing protocol

Use counter-free release builds.

Minimum benchmark set:

1. isolated `NumberMul` loop;
2. mixed immediate arithmetic loop;
3. comparison loop;
4. Ecom fiscal workload;
5. Ecom pricing regression controls;
6. LargeInt miss-heavy workload;
7. Float loop when Float lands.

Use warmups, repeated samples, median and dispersion.

Control interpreter-layout effects when adding the two new VM arms.

---

## 21. Phase gates

### Phase A gate

Do not expand beyond `NumberMul` until:

- semantic differential passes;
- source-free artifact path passes via opt.artifact.artifact-validation-and-parity;
- scratch-free compiler path passes via opt.bytecode.scratch-free-hot-lowering;
- structural counters prove dispatch/activation/scratch removal;
- release timing shows no material whole-program regression.

### Phase B/C gate

Add arithmetic/comparisons only after the forcing substrate is stable.

### Float gate

Float expansion requires the same source-free and structural criteria, plus the Float edge-case matrix.

---

## 22. Non-goals

opt.runtime.numeric-int-float-fast-paths does not own:

- runtime-intrinsic authority publication;
- bytecode schema/admission;
- deferred cold fallback infrastructure;
- generic selected-call lowering;
- predicate/branch fusion;
- producer quickening;
- complete-domain LargeInt lanes;
- mutation;
- wrapper certification.

---

## 23. Exit criteria

opt.runtime.numeric-int-float-fast-paths is complete when:

1. the forcing `NumberMul` path is accepted end-to-end;
2. immediate Int add/sub/mul use shared canonical kernels;
3. immediate Int comparisons are intrinsic-capable;
4. Float arithmetic/comparison/predicate kernels are available through the same executor substrate;
5. all zero-allocation lanes are verified;
6. overflow promotion allocates only the semantic result;
7. no numeric operation duplicates canonical semantics in VM dispatch code.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Int and Float kernel lanes and source-free tests are recorded above. M6 performance qualification remains open; preserve complete-domain fallback and overflow promotion semantics.

Source anchors: `telos-core/src/vm/runtime_intrinsic.rs::int_mul_fast_hit_executes_without_allocation_and_matches_exact_product, int_mul_overflow_promotes_directly_without_fallback_and_enforces_bit_limit`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
