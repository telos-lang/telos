# Canonical kernel factorization

## 1. Goal

The runtime intrinsic must execute the same arithmetic/storage semantics as the ordinary canonical primitive without paying method/native activation overhead.

Do not copy algorithms into `vm/dispatch.rs`.

## 2. Current Number structure

`telos-core/src/primitive/number.rs` currently performs:

```text
number_add
  -> cooperative_pair(...)
  -> match PromotedPair
     -> checked immediate arithmetic
     -> BigInt helper on overflow
     -> Float arithmetic

number_sub
number_mul
...
```

The first intrinsic needs a narrower immediate-Int lane while preserving the exact overflow path.

## 3. Recommended helper extraction

For first Int add/sub/mul candidates, factor helpers close to the primitive:

```rust
pub(crate) fn exact_int_add_i64(
    vm: &mut VM,
    left: i64,
    right: i64,
) -> PhResult<Value>;

pub(crate) fn exact_int_sub_i64(...);
pub(crate) fn exact_int_mul_i64(...);
```

Implementation pattern:

```rust
if let Some(result) = left.checked_mul(right) {
    Ok(Value::int(result))
} else {
    apply_int_kernel(
        &BigInt::from(left),
        &BigInt::from(right),
        telos_type_meta::int_kernel::multiply,
        vm,
    )
}
```

Then change `number_mul`'s `PromotedPair::Int` arm to call the helper.

The intrinsic handler calls the same helper after the representation guard extracts two i64 values.

## 4. Why not call number_mul directly

Calling:

```rust
number_mul(vm, &lhs, &[rhs])
```

would already skip method activation, but it still repeats:

- cooperative numeric classification/promotion;
- argument slice/ABI shape;
- NativeDecline path intended for generic cooperative dispatch.

The fast representation guard has already established the immediate lane, so the helper should start after those generic checks.

## 5. LargeInt inputs

First implementation:

```text
lhs LargeInt or rhs LargeInt
  -> TryRuntimeIntrinsic miss
  -> ordinary Number primitive
```

Do not add a BigInt fast input lane until profiling shows it matters.

Overflow **result** from two immediate operands remains inside the intrinsic helper and may allocate LargeInt.

## 6. Float arithmetic helpers

For Float/Float arithmetic, factor tiny helpers only when doing so improves semantic centralization.

Examples:

```rust
pub(crate) fn exact_float_add(left: f64, right: f64) -> Value {
    Value::float(left + right)
}
```

For trivial predicates such as `isFinite`, directly calling a tiny shared helper is preferable to duplicating the predicate expression in multiple modules.

The helper must preserve NaN/sign-zero behavior exactly.

## 7. Division/remainder

Do not start with floor division or remainder.

They already contain richer laws:

- exact integer division;
- rational conversion for mixed Float;
- divide-by-zero/non-finite handling;
- numeric bit limits;
- sign rules;
- signed-zero behavior.

Only add them after extracting a clearly reusable kernel boundary with comprehensive differential tests.

## 8. Int bit operations

`telos-core/src/primitive/int.rs` operations are good second-wave candidates.

Use the same principle:

```text
representation guard
  -> exact helper
ordinary primitive
  -> same exact helper
```

LargeInt behavior stays generic until a measured fast lane is designed.

## 9. Float predicates and conversion

`telos-core/src/primitive/float.rs` includes:

- `float_is_nan`;
- `float_is_finite`;
- `float_is_infinite`;
- `float_is_integer`;
- rounding/conversion operations.

Predicates are low-risk early unary intrinsics. Rounding/conversion operations interact with numeric policy and BigInt normalization and should remain later.

## 10. Structural kernels

For String/collection operations, factor at the representation helper level, not by invoking public Telos wrappers.

Examples:

```text
List rawLength -> list storage length helper
String rawByteCount -> string byte storage length helper
Tuple rawAt -> tuple storage indexed read helper
```

Mutation helpers must retain GC barriers, rooting and accounting.

## 11. Error source range

Kernel helpers should return semantic errors without hard-coding a source range. The VM instruction site remains responsible for attaching/reporting the current intrinsic instruction span consistently with ordinary primitive execution.
