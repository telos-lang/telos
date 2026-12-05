# RIF-001 — Runtime intrinsic identity, native mapping, and semantic proof

Priority: **P0**  
State: **OPEN**  
Depends on: RTO-001 attribution for final first-operation choice.

## Objective

Create the VM-free vocabulary and semantic proof that authorizes a call/operator site to bypass callable activation.

## Deliverable A — common vocabulary

Create:

```text
telos-common/src/runtime_intrinsic.rs
```

with:

- `RuntimeIntrinsicOperation`;
- `RuntimeIntrinsicFastShape`.

Initially include only operations needed for first numeric and immediate next-wave work.

Do not encode `IntInt` into operation names.

## Deliverable B — native metadata

Modify:

- `telos-native-meta/src/primitive.rs`;
- `telos-native-macros/src/lib.rs`;
- `telos-native-surface-gen/src/main.rs`;
- `telos-native-surface/src/lib.rs`.

Add:

```rust
PrimitiveSurfaceSpec {
    ...
    intrinsic: Option<NativeIntrinsicId>,
    runtime_intrinsic: Option<RuntimeIntrinsicOperation>,
    ...
}
```

Update catalog fingerprint to include `runtime_intrinsic`.

Add runtime mapping validation independent from `validate_intrinsic_expectations`.

## Deliverable C — annotate one native typed arm

After RTO-001 selects the first operation, annotate its exact Number arm(s).

Example if multiplication wins:

```rust
#[telos_native_macros::primitive(
    Number,
    "*(_)",
    arm = "Int",
    ...
    runtime_intrinsic = NumberMul
)]
```

Do not annotate all Number operations in this ticket.

## Deliverable D — semantic registry

Create:

```text
telos-semantic/src/runtime_intrinsic.rs
```

with a canonical registry built from native surface metadata.

Recommended API:

```rust
pub fn binding_for_callable(
    callable: &CallableId,
) -> Option<RuntimeIntrinsicBinding>;
```

Binding contains:

- exact operation;
- exact native PrimitiveKey when native;
- supported fast shapes;
- totality-on-fast-shape if needed.

## Deliverable E — eligibility projection

Consume `BilateralDispatchPlan`.

First-slice positive rule:

```text
one orientation executable
AND OrientationPlan::Admitted
AND CandidateBinding::Exact(callable)
AND EntryEvidence::Proven
AND runtime intrinsic registry has callable
AND supported fast shape can be selected
AND no required runtime boundary/interception
AND no invocation-dependent call environment
AND decline is ProvenNever OR explicit TotalOnFastShape
```

Everything else produces no intrinsic fact.

## Deliverable F — lowering DTO

Add `RuntimeIntrinsicLoweringSpec` and:

```rust
ModuleLoweringSemantics::runtime_intrinsics
```

Projection is keyed by the bilateral source range initially.

## Tests

Positive:

- exact canonical Number arm;
- one orientation refuted;
- immediate-Int fast shape selected.

Negative:

- `CandidateBinding::Virtual`;
- two executable orientations;
- residual orientation;
- runtime entry guard;
- user-defined same selector;
- wrong typed arm;
- checked boundary;
- call environment;
- unregistered native callable.

Metadata tests:

- macro field emitted;
- generator field emitted;
- catalog fingerprint changes when runtime mapping changes;
- existing NativeIntrinsicId behavior unaffected.

## Exit criteria

A compiler-independent test can inspect `ModuleLoweringSemantics.runtime_intrinsics` and see one exact operation proof without any selector inference in `telos-core`.
