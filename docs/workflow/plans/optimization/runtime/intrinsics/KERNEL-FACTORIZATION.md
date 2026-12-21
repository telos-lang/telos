# Canonical kernel factorization

Status: **RATIFIED IMPLEMENTATION SPECIFICATION**

Runtime intrinsics bypass dispatch and activation, not semantics. The primitive/native path and the RIF path must converge on one canonical implementation of each operation.

---

## 1. Required layering

The implementation target is:

```text
ordinary primitive/native entry
  -> activation / ABI / cooperative-dispatch checks
  -> canonical semantic kernel
                               ↑
runtime intrinsic executor
  -> representation guard/lane
  -> canonical semantic kernel
```

Prohibited:

```text
primitive implementation A
runtime intrinsic copy B
```

A duplicated algorithm will eventually diverge on overflow, limits, NaN, indexing, errors, or allocation behavior.

---

## 2. Kernel boundary

A canonical kernel begins **after** generic call/dispatch classification that RIF has already proved unnecessary, and **before** semantic behavior that both paths must share.

For immediate Int multiplication, the desired boundary is after:

- selector/method resolution;
- native activation;
- argument ABI;
- cooperative numeric classification when the representation lane is already known;

but before:

- checked arithmetic;
- overflow promotion;
- numeric bit/resource limits;
- result normalization.

---

## 3. Current Number path

The current Number primitives follow a shape equivalent to:

```text
number_add/sub/mul
  -> cooperative_pair(...)
  -> PromotedPair
      Int(a,b)
          -> checked i64 op
          -> BigInt kernel on overflow
      Big(...)
          -> BigInt kernel
      Float(...)
          -> f64 operation
```

RIF must not call the public primitive entry merely to avoid method activation. Doing so would retain cooperative classification and native ABI work already discharged by the intrinsic representation executor.

---

## 4. Immediate Int kernel API

Extract representation-specific helpers close to the canonical Number implementation.

Conceptually:

```rust
pub(crate) fn int_add_i64_kernel(
    vm: &mut VM,
    lhs: i64,
    rhs: i64,
) -> PhResult<Value>;

pub(crate) fn int_sub_i64_kernel(
    vm: &mut VM,
    lhs: i64,
    rhs: i64,
) -> PhResult<Value>;

pub(crate) fn int_mul_i64_kernel(
    vm: &mut VM,
    lhs: i64,
    rhs: i64,
) -> PhResult<Value>;
```

The ordinary `PromotedPair::Int` primitive arm calls the same helper.

The intrinsic executor calls it after raw representation extraction.

---

## 5. Immediate successful path

For a result that fits immediate Int:

```text
i64 op
  -> Value::int(result)
```

Requirements:

- zero Telos heap allocation;
- no BigInt construction;
- no argument container;
- no dynamic type classification;
- same numeric policy as generic primitive.

---

## 6. Overflow promotion

Overflow is a semantic slow path inside the kernel.

Do not convert it into intrinsic miss.

For two immediate i64 operands, use exact wide arithmetic:

```text
add: exact mathematical result fits i65
sub: exact mathematical result fits i65
mul: exact mathematical result fits i128
```

Therefore the optimized overflow helper should use i128 directly where practical:

```rust
fn promote_i128_integer_result(
    vm: &mut VM,
    exact: i128,
) -> PhResult<Value>
```

or an equivalent canonical normalization helper.

The helper must:

1. enforce `numeric_policy.max_integer_bits`;
2. return immediate Int if normalization permits;
3. otherwise allocate exactly the required LargeInt result;
4. preserve canonical runtime error behavior.

---

## 7. Avoid temporary operand BigInts

The old overflow shape:

```text
BigInt::from(lhs)
BigInt::from(rhs)
bigint_kernel(...)
```

creates temporary arbitrary-precision operand values merely to represent two known i64s.

For add/sub/mul overflow, this is unnecessary.

The RIF-era canonical kernel should compute the exact i128 result first and convert only the final result.

This optimization should also benefit ordinary primitive execution because both paths share the helper.

---

## 8. Differential requirement for i128 promotion

The i128 promotion helper is accepted only after differential tests prove parity with the existing canonical BigInt route for:

- i64 min/max;
- near-overflow boundaries;
- all sign combinations;
- multiply extremes;
- configured maximum integer bit limits;
- normalized immediate/heap result choice;
- error categories.

Do not rely on mathematical intuition alone; compare the old and new canonical paths during migration.

---

## 9. Complete-domain integer slow lanes

After the fast-shape forcing slice, canonical Int operations should move toward complete-domain intrinsic coverage.

Target inputs:

```text
ImmediateInt × ImmediateInt
ImmediateInt × LargeInt
LargeInt × ImmediateInt
LargeInt × LargeInt
```

The immediate lane remains optimized.

LargeInt/mixed lanes enter canonical arbitrary-precision helpers directly, not generic Telos dispatch.

---

## 10. Borrow LargeInt operands

When an input is already a heap LargeInt, avoid cloning it merely to enter the arithmetic/comparison kernel.

Target shape:

```rust
let result = {
    let lhs = borrow_integer_operand(...);
    let rhs = borrow_integer_operand(...);

    bigint_kernel(lhs, rhs, limit)?
};

// borrows end before mutable heap access
normalize_bigint_result(vm, result)
```

Borrow scopes must end before any heap insertion/mutation that conflicts with Rust borrowing or GC movement rules.

The exact helper API may use references, owned result values, or operation-specific closures, but operand cloning is not the default.

---

## 11. LargeInt comparisons and hashes

Comparisons should be especially allocation-free.

A LargeInt comparison should:

- borrow operands;
- compare magnitudes/signs;
- return immediate Bool/Ordering representation;
- allocate no BigInt result.

Hashing similarly should not create a transformed arbitrary-precision value if the canonical hash can consume the borrowed integer directly.

---

## 12. Float arithmetic kernels

Float is immediate binary64.

Canonical helpers may be extremely small:

```rust
#[inline]
pub(crate) fn float_add_kernel(lhs: f64, rhs: f64) -> Value {
    Value::float(lhs + rhs)
}
```

Equivalent helpers for subtract/multiply/comparison/predicates should exist where they centralize semantics.

Requirements:

- preserve IEEE/Telos NaN behavior;
- preserve signed-zero behavior;
- preserve infinity/subnormal behavior;
- zero heap allocation;
- no native activation/context.

Do not add abstraction layers that make the helper more expensive than the machine operation.

---

## 13. Comparison kernels

Comparisons are high-priority kernels.

Immediate Int:

```text
i64 signed compare
  -> immediate Bool
```

Float:

```text
f64 comparison under Telos comparison semantics
  -> immediate Bool
```

Comparison helpers must distinguish ordinary predicates from total ordering where Telos semantics differ, especially around NaN.

Do not reuse one comparison primitive for semantically different ordering laws merely because both use machine compares internally.

---

## 14. Predicate/branch kernel form

Branch fusion may call a Boolean predicate kernel in a form that returns host bool rather than constructing a Telos Bool first.

Conceptually:

```rust
pub(crate) fn int_less_i64(lhs: i64, rhs: i64) -> bool;
```

The normal intrinsic wrapper can convert:

```rust
Value::bool(int_less_i64(lhs, rhs))
```

while fused control flow consumes the host bool directly.

This is legitimate because both use the same canonical predicate kernel.

---

## 15. Bool and Char immediate kernels

Immediate operations should be pure host-value helpers where possible.

Examples:

```text
Bool.not
Char.codePoint
Char predicates
```

Requirements:

- raw representation extraction occurs in executor;
- kernel operates on host bool/char/u32 form;
- result construction is immediate;
- zero allocation.

---

## 16. String read-only kernels

High-value String candidates include:

- byte count;
- raw equality;
- hash;
- raw byte/index read where API semantics permit.

Factor helpers at the storage level, not through public Telos wrapper calls.

Examples:

```rust
fn string_byte_count(storage: &str) -> usize;
fn string_raw_equal(a: &str, b: &str) -> bool;
fn string_hash_value(storage: &str, ...) -> i64;
```

The exact storage type follows current runtime representation.

The primitive and RIF paths share these helpers.

---

## 17. String allocating kernels

Operations such as:

- concatenation;
- slicing that produces a new String;
- case conversion;

may still allocate.

RIF must bypass activation overhead but preserve:

- exact content semantics;
- allocation/resource limits;
- object identity;
- error behavior;
- GC rooting.

Do not claim zero allocation for operations whose semantic result is a new object.

---

## 18. Collection length kernels

Length/size operations are ideal read-only intrinsics.

Canonical helper target:

```text
representation validation/extraction
  -> backing storage len
  -> immediate Int result
```

For List/Array/Vector/Slice/Tuple/Bytes, factor the smallest storage helper shared by primitive and RIF paths.

No wrapper call or iterator construction is permitted.

---

## 19. Indexed read kernels

Indexed read kernels must share:

- index normalization;
- negative-index policy;
- bounds semantics;
- storage access;
- Option/error result behavior.

Do not duplicate index arithmetic in each intrinsic executor.

For Option-producing reads, return existing `Value` with `Some` metadata or immediate `None` according to current representation.

No heap Option allocation is allowed.

---

## 20. Option wrapping

Telos `Some` is encoded in `Value` metadata.

Therefore a canonical helper may conceptually return:

```rust
value.wrap_some()
```

without allocating.

RIF must use the same helper/representation as ordinary primitives.

Nested Some-depth limits/errors must remain identical.

---

## 21. Tuple/data projection

Projection intrinsics should use exact canonical storage accessors.

If virtualization has already eliminated the aggregate, scalar replacement wins and the kernel is not called.

If the object exists, RIF reads the same field/component storage as the ordinary canonical operation.

No public reflection path should be invoked for a proven structural projection.

---

## 22. Mutation is deferred

Do not factor mutation kernels for RIF until the runtime has explicit contracts for:

- heap live-byte accounting on mutation;
- GC/write barrier behavior;
- rooting during growth/reallocation;
- resource accounting;
- aliasing;
- iterator invalidation/versioning if applicable.

A direct `Vec::push`-style shortcut is not an acceptable first-wave intrinsic merely because it is easy to write.

---

## 23. Kernel error provenance

Canonical kernels return semantic/runtime errors without hard-coding call-site source ranges.

The instruction/activation wrapper attaches the current call/operator provenance.

This allows the same kernel to serve:

- ordinary primitive activation;
- runtime intrinsic execution;
- tests;
- later fused execution plans.

Do not bake synthetic helper locations into kernel errors.

---

## 24. Allocation/rooting contract

A kernel that may allocate receives operands in a GC-safe state.

For baseline RIF, operands remain on the VM stack while the kernel executes.

Before any allocation:

- all object operands are rooted/reachable;
- borrowed heap references obey collector rules;
- no raw pointer survives a moving/invalidating operation if the collector can move storage.

After result creation:

- publish the result to a GC-visible location before the next observing safepoint;
- only then discard operand roots when legal.

---

## 25. Reentrancy contract

Operations that may re-enter Telos execution are not eligible for aggressive quickening/micro-runs unless explicitly marked and handled.

The canonical execution descriptor records `may_reenter`.

Simple scalar arithmetic/comparison/read-only storage kernels should be non-reentrant.

Do not hide a callback/send inside a supposedly trivial intrinsic helper.

---

## 26. Native context contract

If a primitive's semantics depend on `NativeMethodContext`, caller authority, or activation depth, it is not directly RIF-eligible unless the canonical kernel has been explicitly separated from those dependencies.

Kernel factorization must expose whether context is semantic or merely ABI scaffolding.

The execution contract records the answer.

---

## 27. Kernel placement

Prefer helpers near the canonical representation/primitive owner:

```text
primitive/number.rs or numeric kernel module
primitive/string.rs / string storage helper
primitive/list.rs / collection storage helper
value/option.rs for Some metadata
```

Do not collect unrelated semantics into `vm/dispatch.rs`.

The VM executor should be a thin representation-extraction and kernel-routing layer.

---

## 28. Inlining policy

Tiny pure kernels may be `#[inline]` where measured/helpful.

Cold promotion/error/storage-complexity paths should remain out of the interpreter hot loop.

Avoid indiscriminate `#[inline(always)]` on large helpers: Telos has demonstrated interpreter code-layout sensitivity.

Assembly and benchmark evidence decide final annotations.

---

## 29. Kernel test strategy

Every factored kernel receives direct tests independent of bytecode.

For each operation:

1. test canonical mathematical/storage behavior;
2. test edge/error cases;
3. compare ordinary primitive entry with direct kernel;
4. compare RIF executor with ordinary primitive;
5. verify allocation expectations;
6. verify result representation.

The primitive-path comparison prevents the refactor itself from changing ordinary semantics before RIF is enabled.

---

## 30. First kernel implementation order

1. Int add/sub/mul immediate kernels;
2. i128 overflow normalization;
3. Int comparison predicates;
4. Float add/sub/mul;
5. Float predicates/comparisons;
6. Bool/Char immediate helpers;
7. collection/String length;
8. indexed read + Option wrapping;
9. String raw equality/hash;
10. LargeInt complete-domain lanes;
11. iterator/hash witness kernels;
12. mutation only after accounting contracts.

---

## 31. Governing kernel rule

> Strip away dispatch and ABI scaffolding, but centralize every semantic rule below that boundary so the ordinary and intrinsic paths cannot disagree.
