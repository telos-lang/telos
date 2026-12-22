---
ticket_code: T0001
---

# opt.proof.runtime-intrinsic-identity-and-proof — Runtime intrinsic identity, native mapping, and semantic proof

Priority: **P0**  
State: **CLOSED / VERIFIED**  
Depends on: implementation-time baseline audit; opt.runtime.ecom-attribution attribution informs measurement but no longer decides the forcing operation.  
Blocks: opt.bytecode.bytecode-and-vm-execution, opt.runtime.numeric-int-float-fast-paths, opt.artifact.artifact-validation-and-parity, opt.bytecode.scratch-free-hot-lowering, opt.call.selected-call-intrinsic-lowering.

## 1. Objective

Establish the complete VM-independent identity and semantic authority chain that permits an exact Telos call edge to bypass callable activation.

This ticket owns **proof publication only**. It does not add intrinsic bytecodes or execute kernels.

The forcing operation is ratified as:

```text
RuntimeIntrinsicOperation::NumberMul
semantic domain: Int × Int
first representation lane: Guarded(ImmediateIntImmediateInt)
first coverage: FastShapeOnly
authority: ExactCallable
```

opt.runtime.ecom-attribution remains useful for performance attribution, but the implementation no longer waits on it to choose between add/sub/mul.

---

## 2. Normative references

This ticket must conform to:

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../SEMANTIC-AUTHORITY.md](../../plans/optimization/runtime/intrinsics/SEMANTIC-AUTHORITY.md)
- [../DECISIONS.md](../../plans/optimization/runtime/intrinsics/DECISIONS.md)
- [../INTRINSIC-CATALOG.md](../../plans/optimization/runtime/intrinsics/INTRINSIC-CATALOG.md)

If an older comment or plan fragment conflicts with those documents, those documents win.

---

## 3. Deliverable A — common operation vocabulary

Create the common runtime-intrinsic module, conceptually:

```text
telos-common/src/runtime_intrinsic.rs
```

Add only the operations/shapes needed by the forcing and immediate next-wave work.

Required first set:

```rust
pub enum RuntimeIntrinsicOperation {
    NumberMul,

    // Add in the same vocabulary when subsequent tickets land:
    NumberAdd,
    NumberSub,
    NumberLess,
    NumberLessEqual,
    NumberGreater,
    NumberGreaterEqual,
    NumberCompare,
}
```

Required representation vocabulary includes at least:

```rust
pub enum RuntimeIntrinsicFastShape {
    ImmediateInt,
    ImmediateIntImmediateInt,
    Float,
    FloatFloat,
}

pub enum RuntimeRepresentationProof {
    Guarded(RuntimeIntrinsicFastShape),
    Guaranteed {
        shape: RuntimeIntrinsicFastShape,
        basis: RuntimeRepresentationGuaranteeBasis,
    },
}

pub enum RuntimeRepresentationGuaranteeBasis {
    CanonicalDomain,
}

pub enum RuntimeIntrinsicCoverage {
    FastShapeOnly,
    CompleteSemanticDomain,
}
```

Exact enum placement may follow crate ownership conventions, but the common layer must remain independent of VM heap objects, `ObjRef`, world generations, and runtime cache state.

### Acceptance

- no selector strings in `RuntimeIntrinsicOperation`;
- no operation variants named `NumberMulIntInt`, etc.;
- representation proof is explicit from the first landing;
- `RuntimeIntrinsicCoverage` is explicit from the first landing.

---

## 4. Deliverable B — structural descriptor and exact execution-lane contracts

Do not make allocation/raising/reentrancy/fusion properties operation-wide.

Introduce:

```rust
pub struct RuntimeIntrinsicOperationDescriptor {
    pub operands: u8,
    pub result_count: u8,
}

pub struct RuntimeIntrinsicExecutionLaneContract {
    pub totality: RuntimeIntrinsicTotality,

    pub may_allocate: bool,
    pub may_raise: bool,
    pub may_decline: bool,

    pub requires_call_environment: bool,
    pub requires_caller_authority: bool,
    pub requires_native_context: bool,

    pub may_reenter: bool,

    pub supports_branch_fusion: bool,
    pub supports_input_quickening: bool,
    pub supports_micro_run: bool,
}
```

The operation descriptor owns representation-independent stack structure.

A trusted lane lookup resolves behavioral properties from:

```text
exact RuntimeIntrinsicBinding
+ RuntimeIntrinsicFastShape
+ RuntimeIntrinsicCoverage
```

Portable artifacts must never be able to supply or override these flags.

This distinction is required even for the first catalog. For `NumberMul`:

```text
ImmediateIntImmediateInt + FastShapeOnly
    may allocate on overflow promotion

FloatFloat
    nonallocating
```

For the forcing immediate Int lane, the exact lane contract must reflect:

- total on the admitted fast shape except real runtime errors such as numeric resource limits;
- may allocate on overflow promotion;
- may raise;
- no native context requirement;
- no invocation-dependent call environment;
- non-reentrant kernel;
- not micro-run eligible under the initial nonallocating micro-run policy.

---

## 5. Deliverable C — native metadata

Modify the canonical native metadata pipeline.

Expected owners include:

```text
telos-native-meta/src/primitive.rs
telos-native-macros/src/lib.rs
telos-native-surface-gen/src/main.rs
telos-native-surface/src/lib.rs
```

Add a separate field:

```rust
PrimitiveSurfaceSpec {
    ...
    intrinsic: Option<NativeIntrinsicId>,
    runtime_intrinsic: Option<RuntimeIntrinsicOperation>,
    ...
}
```

Add corresponding generated surface accessors.

Do **not** overload `NativeIntrinsicId`.

---

## 6. Deliverable D — native catalog fingerprint

Include `runtime_intrinsic` in the deterministic native-surface catalog fingerprint.

Changing:

```text
PrimitiveKey -> runtime intrinsic mapping
```

must change compatibility identity even if selector/signature remain the same.

Add a focused fingerprint test proving this.

---

## 7. Deliverable E — annotate exact Number multiplication arm

Annotate the exact canonical typed native arm for the forcing slice.

Conceptually:

```rust
#[primitive(
    Number,
    "*(_)",
    arm = "Int",
    ...,
    runtime_intrinsic = NumberMul
)]
```

Use the actual live primitive macro syntax.

The mapping is attached to the exact `PrimitiveKey`, including typed arm.

Do not annotate a selector-level wildcard.

Do not expand the entire Number catalog in this ticket.

---

## 8. Deliverable F — canonical semantic registry

Create a semantic-owned runtime-intrinsic registry, conceptually:

```text
telos-semantic/src/runtime_intrinsic.rs
```

The registry is keyed by exact callable identity:

```rust
pub fn binding_for_callable(
    callable: &CallableId,
) -> Option<&RuntimeIntrinsicBinding>;
```

A binding carries at least:

```rust
pub struct RuntimeIntrinsicBinding {
    pub operation: RuntimeIntrinsicOperation,
    pub native_key: Option<PrimitiveKey>,
    pub supported_shapes: &'static [RuntimeIntrinsicFastShape],
    pub domain_representation: RuntimeIntrinsicDomainRepresentation,
}
```

The registry is derived from canonical native surface metadata.

`domain_representation` is exact-callable metadata:

```rust
pub enum RuntimeIntrinsicDomainRepresentation {
    Variable,
    Canonical(RuntimeIntrinsicFastShape),
}
```

For the forcing Int multiplication binding it is `Variable`, because semantic Int includes both immediate Int and LargeInt.

Do not mark the `Number.*(_)` Float typed arm canonical merely because its **parameter arm** is Float. The callable owner remains `Number`; unless the complete exact callable domain guarantees both receiver/argument carrier shapes, its `domain_representation` remains `Variable`.

This field later lets opt.proof.guaranteed-representation-proofs/admission prove `CanonicalDomain` guarantees without a second operation/domain table.

No second handwritten selector table in `telos-core`.

---

## 9. Deliverable G — canonical registry validation

At native/Universe validation time, reject:

- unknown operation;
- duplicate conflicting mapping for one exact `PrimitiveKey`;
- callable arity incompatible with operation descriptor;
- callable side/kind incompatible with descriptor;
- typed arm not accepted by operation descriptor;
- result/effect contract incompatible with descriptor;
- `domain_representation = Canonical(shape)` inconsistent with the **entire exact callable semantic domain** / runtime representation ABI;
- an operation/shape/coverage lane has no trusted execution-lane contract;
- lane contract structural assumptions disagree with the operation descriptor;
- missing canonical kernel registration where required;
- supported shape list inconsistent with operation.

This validation must be independent from existing `NativeIntrinsicId` expectation validation.

---

## 10. Deliverable H — rich lowering-site identity

Do not use a naked `SourceRange` as the final runtime-intrinsic key.

Introduce:

```rust
pub struct RuntimeIntrinsicSiteKey {
    pub site: LoweringSite,
    pub orientation: Option<BilateralOrientation>,
}
```

Reuse the existing `LoweringSite` source/range/kind/interpolation identity.

The key must support later publication for:

- bilateral operators;
- ordinary operators;
- unary selected calls;
- normal exact selected calls;
- certified wrappers.

---

## 11. Deliverable I — lowering DTO

Add:

```rust
pub struct RuntimeIntrinsicLoweringSpec {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,

    pub representation: RuntimeRepresentationProof,
    pub authority: RuntimeIntrinsicAuthoritySpec,
    pub coverage: RuntimeIntrinsicCoverage,

    pub native_key: Option<PrimitiveKey>,
    pub orientation: Option<BilateralOrientation>,
}
```

and:

```rust
ModuleLoweringSemantics {
    ...
    runtime_intrinsics:
        BTreeMap<RuntimeIntrinsicSiteKey, RuntimeIntrinsicLoweringSpec>,
}
```

The compiler later consumes this fact verbatim.

---

## 12. Deliverable J — first bilateral eligibility projection

Consume the existing `BilateralDispatchPlan`.

The first positive rule is:

```text
exactly one orientation executable
AND OrientationPlan::Admitted
AND CandidateBinding::Exact(callable)
AND EntryEvidence::Proven
AND canonical runtime-intrinsic registry has callable
AND ImmediateIntImmediateInt is a supported lane
AND no checked/intercepted activation boundary
AND no caller-authority obligation left for activation
AND no invocation-dependent call environment
AND decline is ProvenNever
    OR trusted operation descriptor is TotalOnFastShape
```

Then publish:

```text
operation      = NumberMul
representation = Guarded(ImmediateIntImmediateInt)
authority      = ExactCallable
coverage       = FastShapeOnly
orientation    = selected direct/reflected orientation
```

Everything else publishes no runtime-intrinsic fact.

---

## 13. Explicit exclusions

This ticket must not authorize:

- `CandidateBinding::Virtual`;
- `OrientationPlan::Residual`;
- arbitrary two-live-orientation sites;
- checked/intercepted calls;
- invocation-dependent call environments;
- wrappers without certificates;
- current-world caches;
- existential unboxing;
- mutation kernels;
- selector-based recognition.

---

## 14. Tests — positive

Add focused semantic tests proving:

1. exact canonical `Number.*` Int arm maps to `NumberMul`;
2. one bilateral orientation is refuted;
3. entry evidence is proven;
4. published representation is `Guarded(ImmediateIntImmediateInt)`;
5. coverage is `FastShapeOnly`;
6. exact `PrimitiveKey` is preserved;
7. orientation is preserved in the site key/spec.

---

## 15. Tests — negative

Prove no intrinsic row for:

- virtual binding;
- residual orientation;
- both orientations executable;
- runtime entry guard;
- checked boundary;
- intercepted boundary;
- call environment recipe;
- caller authority required at activation;
- user-defined same selector;
- unrelated nominal type with same selector;
- wrong typed arm;
- unregistered native callable;
- unsupported representation shape;
- existential-only carrier proof.

---

## 16. Metadata tests

Test:

- macro parses `runtime_intrinsic`;
- generator emits it;
- canonical surface accessor returns it;
- catalog fingerprint changes when it changes;
- existing `NativeIntrinsicId` behavior is unchanged;
- duplicate conflicting mapping fails validation.

---

## 17. Structural non-goals

opt.proof.runtime-intrinsic-identity-and-proof does not:

- add `TryRuntimeIntrinsic`;
- add `RuntimeIntrinsic`;
- modify `compile_bilateral_binary`;
- factor Number kernels;
- change executable schema;
- change portable bytecode ABI;
- add VM counters.

Those are later tickets.

---

## 18. Exit criteria

opt.proof.runtime-intrinsic-identity-and-proof is complete when a compiler-independent semantic test can inspect:

```text
ModuleLoweringSemantics.runtime_intrinsics
```

and observe a fully typed, exact-callable `NumberMul` proof containing:

```text
operation
exact callable
exact native typed arm
Guarded(ImmediateIntImmediateInt)
ExactCallable authority
FastShapeOnly coverage
exact bilateral orientation
```

with zero selector inference in compiler/VM code.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
