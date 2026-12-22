---
ticket_code: T0013
---

# opt.runtime.complete-domain-largeint-lanes — Complete-domain Int execution and LargeInt slow lanes

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/vm/runtime_intrinsic.rs::execute_complete_int_lane handles complete-domain execution; modules/semantic_lowering.rs selects CompleteSemanticDomain.

**Remaining** Retain selected Int add/sub/mul and comparison correctness and source-free evidence. Measure immediate and mixed/LargeInt release lanes separately, including overflow and normalization.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P1–P2**  
Depends on: accepted opt.runtime.numeric-int-float-fast-paths immediate Int family; opt.bytecode.bytecode-and-vm-execution executor substrate; opt.artifact.artifact-validation-and-parity artifact coverage model.  
Should begin when profiling shows LargeInt/mixed representation misses materially re-enter generic dispatch.

## 1. Objective

Upgrade canonical Int runtime intrinsics from:

```text
immediate fast lane
-> representation miss
-> generic Telos dispatch
```

to:

```text
immediate fast lane
-> LargeInt/mixed intrinsic semantic slow lane
-> generic fallback only outside the authorized semantic domain
```

The target is:

```rust
RuntimeIntrinsicCoverage::CompleteSemanticDomain
```

for selected canonical Int operations.

This ticket removes redispatch after semantic callable authority is already proven.

---

## 2. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../KERNEL-FACTORIZATION.md](../../plans/optimization/runtime/intrinsics/KERNEL-FACTORIZATION.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)
- [../RISKS.md](../../plans/optimization/runtime/intrinsics/RISKS.md)

---

## 3. Initial operation order

Upgrade in this order:

```text
1. Int comparisons
2. Int equality/hash where scalar kernels already exist
3. Int +
4. Int -
5. Int *
```

Comparisons are first because they can use borrowed operands and return an immediate result without BigInt result allocation.

Arithmetic follows once borrow/normalization APIs are proven.

Do not begin with division/modulo.

---

## 4. Covered runtime representations

For a complete-domain canonical binary Int operation:

```text
ImmediateInt × ImmediateInt
ImmediateInt × LargeInt
LargeInt × ImmediateInt
LargeInt × LargeInt
```

must all remain inside intrinsic execution.

Any additional legal Int representation introduced in the future must either:

- receive a new intrinsic semantic lane; or
- force coverage back to `FastShapeOnly` until supported.

Do not silently claim complete-domain coverage if a representation is missing.

---

## 5. Coverage transition

The semantic registry/operation descriptor must explicitly advertise complete-domain support before lowering emits:

```text
coverage = CompleteSemanticDomain
```

Artifact admission revalidates that support.

Do not infer complete coverage from the presence of several executor branches.

---

## 6. Executor architecture

Do not create one portable site per representation pair.

One admitted operation may materialize to an executor that performs:

```text
raw immediate pair?
    -> i64 fast lane

otherwise:
    -> decode/borrow canonical Int operands
    -> arbitrary-precision semantic lane
```

The representation selector remains internal to the resolved executor.

Generic dispatch is not used merely because an operand is LargeInt.

---

## 7. Immediate lane remains unchanged

The existing immediate path keeps all opt.runtime.numeric-int-float-fast-paths properties:

- compact raw representation guard;
- zero allocation when result fits;
- checked arithmetic;
- i128 overflow promotion;
- direct comparison.

Adding complete-domain support must not slow the overwhelmingly common immediate pair materially.

Keep LargeInt decoding/borrowing cold/out-of-line where practical.

---

## 8. Borrowed LargeInt operand API

Factor a canonical integer operand abstraction that can expose either:

- immediate i64;
- borrowed arbitrary-precision integer.

Conceptually:

```rust
enum BorrowedInt<'a> {
    Small(i64),
    Large(&'a BigInt),
}
```

or a representation better suited to the live numeric implementation.

The key invariant is:

> Existing heap LargeInt operands are not cloned merely to call the kernel.

Do not make the abstraction heap-allocate.

---

## 9. Borrow scope

Any borrowed heap integer reference must end before mutable heap operations that could invalidate borrowing or collector assumptions.

Target structure:

```rust
let numeric_result = {
    let lhs = borrow_int(...)?;
    let rhs = borrow_int(...)?;

    exact_kernel(lhs, rhs, policy)?
};

// all operand heap borrows ended

normalize_and_publish_result(vm, numeric_result)
```

Keep this boundary visible in code review.

---

## 10. Comparison lanes

For:

```text
<
<=
>
>=
compare
```

LargeInt/mixed lanes should:

- borrow operands;
- compare without constructing transformed BigInts;
- return immediate Bool/Ordering;
- allocate zero.

This is the safest first complete-domain forcing family.

---

## 11. Mixed small/large comparison

Avoid converting the i64 operand into an owned BigInt where a direct comparison helper can compare:

```text
BigInt vs i64
i64 vs BigInt
```

If the BigInt library lacks direct borrowed mixed comparison, evaluate whether a stack-local/nonheap temporary numeric representation is cheap enough.

The hard requirement is no Telos heap allocation merely to compare.

---

## 12. Arithmetic result model

For add/sub/mul, the arbitrary-precision lane may produce an owned BigInt result.

Normalize through one canonical helper:

```text
BigInt result
-> enforce numeric policy
-> if fits immediate i64, return Value::int
-> else allocate/store LargeInt result
```

Do not preserve a heap LargeInt result if canonical Telos normalization would collapse it back to immediate.

---

## 13. Mixed arithmetic

For:

```text
Immediate × Large
Large × Immediate
```

avoid allocating a heap BigInt for the immediate operand when the arbitrary-precision library can operate with primitive integers directly.

If library API forces temporary owned BigInt construction, keep it as host memory only where possible and measure the cost.

The primary prohibited behavior is unnecessary Telos heap allocation and generic dispatch.

---

## 14. Integer resource limits

Complete-domain kernels must enforce the same:

```text
numeric_policy.max_integer_bits
```

and any other current resource controls as ordinary primitives.

Comparison/hash operations that do not grow the integer should not spuriously apply growth-only errors.

Arithmetic must fail with the same error family/payload as the generic path.

---

## 15. GC/rooting

During arbitrary-precision operations:

- original `Value` operands remain rooted on VM stack or equivalent GC-visible storage;
- borrowed heap storage is not invalidated by GC;
- result allocation occurs only after borrow scope ends;
- result is published before the next observing safepoint.

Stress with forced GC/allocation pressure.

---

## 16. Error semantics

A LargeInt semantic-lane error is a real intrinsic error, not generic fallback.

Examples:

- numeric bit limit;
- allocation/resource failure.

Generic fallback is reserved for a runtime case outside the operation's admitted semantic domain, which should be impossible for a well-typed complete-domain exact Int site unless a new carrier/representation appears.

---

## 17. Miss semantics under complete coverage

For a correctly admitted `CompleteSemanticDomain` exact Int site:

```text
Immediate Int -> hit
LargeInt      -> semantic slow-lane hit
```

A normal `intrinsic_representation_miss` counter should approach zero for legal Int values.

If an existential carrier is still unsupported, either:

- semantic lowering must not claim complete-domain coverage through that carrier; or
- a centrally specified existential unwrapping lane must land first.

Do not hide that gap.

---

## 18. Artifact admission

The portable site persists:

```text
coverage = CompleteSemanticDomain
```

Admission verifies the current runtime descriptor for the operation supports all known legal Int representations covered by the site.

A stale runtime that no longer supports complete coverage rejects the artifact rather than silently interpreting it as fast-shape-only.

---

## 19. Counters

Add/use:

```text
intrinsic_fast_hits
intrinsic_slow_lane_hits
intrinsic_generic_fallbacks
intrinsic_allocations
```

Split slow-lane hits by representation pair in diagnostic builds if useful:

```text
small_large
large_small
large_large
```

Do not make the hot counter taxonomy itself expensive.

---

## 20. Verification — comparisons

For each relation:

- small/small;
- small/large;
- large/small;
- large/large;
- equal mathematical values across representation boundary if canonical normalization can create such fixtures;
- huge positive/negative;
- zero;
- min/max immediate boundaries.

Require:

```text
generic fallback = 0
allocation       = 0
```

for covered comparison cases.

---

## 21. Verification — arithmetic

For add/sub/mul:

- mixed representations;
- result normalizes to immediate;
- result remains LargeInt;
- result crosses configured bit limit;
- positive/negative extremes;
- zero/one identities.

Compare canonical primitive path exactly.

---

## 22. Clone/allocation verification

Where practical, instrument:

- BigInt clone count;
- Telos LargeInt allocation count;
- result normalization count.

Acceptance target:

- no operand Telos heap allocation;
- no LargeInt operand clone solely for dispatch convenience;
- exactly semantic result allocation when needed.

---

## 23. Performance gate

Benchmark two distributions:

### Mostly immediate

Ensure adding complete-domain branches does not materially regress the hot small-Int path.

### LargeInt-heavy/mixed

Require substantial reduction in:

- method dispatch;
- native activation;
- generic fallback;
- wall time where dispatch was material.

Do not accept a design that speeds rare LargeInt cases by slowing common immediate arithmetic significantly.

---

## 24. Non-goals

opt.runtime.complete-domain-largeint-lanes does not:

- add Rational/Decimal/etc. numeric domains;
- convert arbitrary Number operations to complete coverage automatically;
- implement division/modulo;
- add existential unwrapping without a central contract;
- add speculative type caches;
- alter numeric semantics.

---

## 25. Exit criteria

opt.runtime.complete-domain-largeint-lanes is complete for an Int operation when all legal admitted small/large representation combinations execute inside intrinsic authority, LargeInt operands are borrowed rather than redispatched/cloned for convenience, comparisons allocate zero, arithmetic preserves canonical normalization/resource limits, and the common immediate lane does not materially regress.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
