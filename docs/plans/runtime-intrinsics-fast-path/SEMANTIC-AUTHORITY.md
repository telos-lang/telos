# Semantic authority and eligibility

## 1. Ownership

Intrinsic eligibility is checker/semantic-lowering authority. The compiler consumes a published fact; the VM only executes it.

The compiler/VM must never infer eligibility from:

- selector spelling;
- owner name text;
- a Value tag alone;
- native function pointer identity;
- previous successful execution;
- inline-cache contents;
- nominal type guesses.

## 2. Bilateral first-slice rule

The first numeric slice consumes the existing `BilateralDispatchPlan` for the operator source range.

Require one executable orientation only:

```text
(direct executable, reflected refuted)
or
(direct refuted, reflected executable)
```

Then require that executable orientation to be:

```rust
OrientationPlan::Admitted {
    binding: CandidateBinding::Exact(callable),
    entry: EntryEvidence::Proven,
    ...
}
```

The first implementation must reject `CandidateBinding::Virtual` and `OrientationPlan::Residual`.

## 3. Result and decline requirements

Prefer:

```text
ResultEvidence::StaticallyProven(...)
DeclineEvidence::ProvenNever
```

for the first implementation.

If the canonical native primitive is conservatively marked `MayDecline` even though the runtime-intrinsic fast shape is a total subset, do not simply ignore the decline evidence.

Instead add an explicit registry property:

```rust
RuntimeIntrinsicTotality::TotalOnFastShape
```

and prove:

```text
exact callable
+ exact operation mapping
+ exact fast shape
=> the canonical implementation cannot NativeDecline on that shape
```

Only then may the fast kernel skip the ordinary private-decline path on a hit.

## 4. Semantic domain versus fast shape

The semantic plan says what Telos values are legal. The fast shape says which physical lane this optimization handles.

Example:

```text
semantic:
    left_type  = Int
    right_type = Int

fast:
    ImmediateIntImmediateInt
```

This is intentionally narrower.

A LargeInt is a legal Int but does not satisfy the first fast shape, so `TryRuntimeIntrinsic` misses without changing the stack.

## 5. Exact callable mapping

The exact `CallableId` from `CandidateBinding::Exact` must resolve through `RuntimeIntrinsicRegistry`.

Example:

```text
CallableId(Number::*(_), typed arm Int)
    -> RuntimeIntrinsicOperation::NumberMul
```

The semantic registry must originate from canonical native metadata or a certified wrapper product. No compiler-side selector table.

## 6. Boundary requirement

Inspect the corresponding bilateral boundary:

```text
BilateralDispatchPlan.direct_boundary
BilateralDispatchPlan.reflected_boundary
```

The first implementation may intrinsic-lower only if bypassing callable activation does not skip a required checked boundary.

Recommended initial policy:

- `None` or proven/no-runtime-check boundary: eligible;
- runtime-checked boundary: ineligible;
- intercepted call: ineligible;
- caller access obligations not already discharged: ineligible.

Do not move checked-boundary logic into the numeric kernel to make a site qualify.

## 7. Call environment requirement

Before emitting a runtime intrinsic, check that the same site does not require an invocation-dependent `RuntimeCallEnvironmentRecipe`.

First implementation policy:

```text
no call environment => eligible
call environment present => generic path
```

A later phase may allow closed/reusable environments only if the kernel actually consumes the same evidence.

## 8. Native operation metadata

Add a separate runtime-intrinsic property to native metadata. The exact typed native arm is important.

For Number multiplication:

```rust
#[primitive(
    Number,
    "*(_)",
    arm = "Int",
    ...,
    runtime_intrinsic = NumberMul
)]
```

and separately for the Float arm.

The operation ID is the same; the typed arm identity and executable fast shape determine legal lanes.

## 9. Semantic registry validation

At canonical Universe validation/build time, reject a runtime-intrinsic mapping when:

- the operation is unknown;
- callable arity/kind is incompatible;
- the primitive typed arm is not one allowed by the operation;
- the declared result/effect contract conflicts with the operation descriptor;
- the same `PrimitiveKey` maps to two operations.

This should be analogous to existing native intrinsic expectation validation, but separate.

## 10. Static evaluation interaction

If the static evaluator computes the whole expression, no runtime intrinsic lowering fact is necessary for that expression's executable code.

Do not use runtime intrinsic machinery as a replacement for constant evaluation.

## 11. Source-wrapper authority

Later wrapper certification must be checker/compiler-owned.

A certificate needs:

- exact CallableId;
- exact canonical body/semantic fingerprint;
- exact underlying runtime operation;
- proof of no extra observable effects/control flow;
- proof that generic/conformance environment behavior is preserved.

A body edit invalidates the certificate.

## 12. Artifact admission

Portable intrinsic authority is revalidated against:

- stable callable identity;
- portable operation/shape legality;
- native anchor for native L1 sites;
- native executable ABI digest;
- formal semantic snapshot where required.

A portable row is never trusted merely because it decoded structurally.
