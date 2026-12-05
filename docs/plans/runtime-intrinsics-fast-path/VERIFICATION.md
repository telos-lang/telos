# Verification and acceptance

## 1. Correctness is differential

Every runtime intrinsic must be tested against its generic semantic path.

For each operation compare:

- result bits/value semantics;
- thrown error category;
- source span;
- overflow/promotion;
- NaN/signed-zero behavior where applicable;
- world/publication behavior;
- checked boundary/interception behavior if applicable;
- source execution versus artifact-loaded execution.

## 2. Numeric matrix

### Int

Include:

- zero;
- positive/negative;
- min/max immediate;
- immediate overflow to LargeInt;
- LargeInt operand if the intrinsic claims to support it;
- configured integer bit/resource limit;
- divide/rem edge cases when added.

### Float

Include:

- +0.0 and -0.0;
- NaN;
- ±infinity;
- normal/subnormal;
- extrema;
- comparison versus totalCompare distinctions;
- conversion failure for exact-int operations;
- FMA semantics if added.

### Mixed Number

Include all supported Int/Float orientations and verify the same result type/promotion rules as ordinary Number dispatch.

## 3. Guard invalidation

For guarded sites:

1. execute and establish a fast hit;
2. perform every legal publication/redefinition operation relevant to the authority;
3. execute again;
4. prove the guard misses and generic semantics observe the new world.

Do not accept a target cache that freezes a live method accidentally.

## 4. Structural counters

At minimum:

```text
runtime_intrinsic_guard_hit
runtime_intrinsic_guard_miss
runtime_intrinsic_execute[operation]
runtime_intrinsic_generic_fallback[operation]
```

For the specialized operator:

```text
selector decode             -> 0 on hit
exact method probe          -> 0 on hit
method/native activation    -> 0 on hit
bilateral preference ops    -> 0 on single-candidate hit
canonical kernel execution  -> unchanged semantic count
```

## 5. Disassembly gates

Tests must assert the intended bytecode shape.

Positive test:

```text
GuardRuntimeIntrinsic(...)
RuntimeIntrinsicBinary(...)
```

Negative tests must prove generic bytecode remains for:

- two-candidate bilateral sites;
- user-defined numeric types;
- reflected preference;
- unresolved generic/conformance environment;
- interceptable/checked cases not authorized by the intrinsic proof.

## 6. Artifact parity

Compile source, serialize artifact, remove source, materialize and run.

Require:

- same intrinsic operation;
- same guard authority;
- same fallback;
- same result/errors;
- malformed intrinsic identity rejected before execution.

## 7. Timing protocol

Use default release builds for timing and counter-enabled release builds only for structural counts.

Run:

1. operation-only microbenchmark;
2. fiscal Ecom;
3. pricing Ecom as regression control;
4. Float microbenchmarks before claiming Float wins;
5. collection/string microbenchmarks only when those intrinsic families land.

Report median/dispersion, not a single run.

## 8. Acceptance threshold

Keep an intrinsic family only when:

- semantic differential tests pass;
- source-free parity passes;
- structural evidence proves the intended dispatch/activation work disappeared;
- release timing improves outside normal noise, or the substrate is demonstrably shared by multiple subsequent fast paths at negligible steady-state cost.

Do not retain an operation-specific fast path merely because it is architecturally interesting.
