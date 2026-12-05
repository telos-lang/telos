# Verification matrix

## 1. Semantic equivalence

Every intrinsic implementation has a generic-path oracle.

Force both paths with the same source operation and compare:

- value/result type;
- exact Int/BigInt value;
- Float bit behavior where specified;
- thrown error category;
- source range;
- Unsupported/private decline behavior;
- checked boundary/interception behavior;
- world/publication behavior;
- source versus artifact-loaded execution.

## 2. First Int lane

For the chosen add/sub/mul operation:

| Case | Expected |
|---|---|
| small positive immediate × immediate | intrinsic hit |
| negative immediate | intrinsic hit |
| zero | intrinsic hit |
| immediate result fits | immediate result |
| immediate overflow | intrinsic hit, result promotes to LargeInt |
| lhs LargeInt | intrinsic miss, generic path |
| rhs LargeInt | intrinsic miss, generic path |
| non-Int/custom numeric | no eligible intrinsic or miss |
| reflected candidate still live | compiler emits no first-slice intrinsic |
| virtual candidate | compiler emits no first-slice intrinsic |

Overflow must not be counted as a miss.

## 3. TryRuntimeIntrinsic stack contract

Direct VM tests:

### Hit

Before:

```text
[..., lhs, rhs]
```

After:

```text
[..., result]
```

### Miss

Before:

```text
[..., lhs, rhs]
```

At branch target:

```text
[..., lhs, rhs]
```

No stack mutation, allocation, error, or side effect is permitted on miss.

## 4. Numeric limits

For overflow promotion:

- enforce `numeric_policy.max_integer_bits`;
- same error category as ordinary primitive;
- same allocation/root behavior.

## 5. Float matrix

When Float lands:

- +0.0;
- -0.0;
- NaN payload behavior where operation preserves it;
- ±Infinity;
- smallest subnormal;
- min/max finite;
- comparison unordered behavior;
- totalCompare separately;
- rounding/conversion limit behavior.

Use bit comparisons where semantic contract requires exact bit preservation.

## 6. Semantic negative tests

Prove no intrinsic lowering for:

- `CandidateBinding::Virtual`;
- `OrientationPlan::Residual`;
- two executable orientations;
- runtime entry guard not discharged;
- checked call boundary;
- invocation-dependent call environment;
- unregistered user method sharing the selector;
- same selector on unrelated type;
- canonical callable with unsupported fast shape.

## 7. Native metadata tests

Test:

- runtime intrinsic field survives macro/generator path;
- catalog accessor returns operation;
- fingerprint changes when mapping changes;
- duplicate/illegal mapping rejected;
- existing `NativeIntrinsicId` tests remain unchanged.

## 8. Bytecode tests

Test:

- index/name table;
- portable round trip;
- opcode manifest count;
- tags 157/158 or final allocated tags;
- control-flow classification;
- operand domains;
- relative branch validation;
- disassembly.

## 9. Artifact hostile tests

Mutate valid artifacts to:

- out-of-range site;
- wrong operation tag;
- wrong fast shape;
- wrong operand count;
- wrong stable callable;
- wrong native anchor;
- wrong typed arm;
- missing native anchor for native site;
- branch into invalid stack shape.

All fail before execution.

## 10. Source-free parity

For every implemented operation family:

```text
source compile
-> inspect intrinsic code/site
-> capture .telosc
-> decode/formally validate
-> materialize without source
-> inspect intrinsic code/site
-> execute
```

Require semantic and structural parity.

## 11. Structural counters

Feature-gated, VM-local counters:

```text
runtime_intrinsic_attempt[operation]
runtime_intrinsic_hit[operation]
runtime_intrinsic_miss_shape[operation]
runtime_intrinsic_miss_authority[operation]
runtime_intrinsic_execute[operation]
```

For first numeric hit:

```text
selector decode            = 0
TryInvokeExact             = 0
MethodObject lookup        = 0
call frame/native activation = 0
numeric kernel execution   = 1
```

## 12. Timing protocol

Never use counter-enabled build timings as performance results.

Use:

- default release build for timing;
- counter-enabled release build for deterministic structural counts;
- same source/artifact/toolchain between runs;
- warmups + repeated samples;
- median and dispersion.

## 13. Benchmarks

Minimum first-slice set:

1. isolated chosen operation loop;
2. Ecom `signedFiscalRoundingBatch`;
3. Ecom pricing benchmarks as regression controls.

Float expansion adds dedicated Float loops before claiming Float wins.

## 14. Acceptance

An operation family is accepted when:

- semantic differentials pass;
- hostile artifact tests pass;
- source-free parity passes;
- structural counters show the intended work disappeared;
- default release timing improves beyond noise, or the shared substrate is required for the next measured family at negligible cost.

Do not accept a fast path solely because its local microbenchmark is faster if whole-program Ecom regresses materially.
