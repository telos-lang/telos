# Runtime intrinsic data model

## 1. Layering

The feature needs three representations, each with a different owner:

```text
semantic lowering
    RuntimeIntrinsicLoweringSpec

in-memory executable
    ExecutableRuntimeIntrinsicSite

portable artifact
    PortableRuntimeIntrinsicSiteV1
```

Do not use one VM-heavy struct across all three layers.

## 2. Common operation enum

Owner: `telos-common/src/runtime_intrinsic.rs`.

```rust
pub enum RuntimeIntrinsicOperation {
    NumberAdd,
    NumberSub,
    NumberMul,
    NumberDiv,
    NumberFloorDiv,
    NumberMod,
    NumberCompare,
    NumberNegate,
    // ...
}
```

Rules:

- append operations deliberately;
- no runtime handles;
- no selector strings;
- no representation shape baked into the operation name;
- document exact canonical semantics for every variant.

## 3. Fast shape

Recommended initial model:

```rust
pub enum RuntimeIntrinsicFastShape {
    ImmediateInt,
    ImmediateIntImmediateInt,
    Float,
    FloatFloat,
    FloatImmediateInt,
    ImmediateIntFloat,
}
```

Expand when real kernels need more lanes.

The shape is an executable guard contract. It is not a Telos type.

## 4. Authority

Semantic form:

```rust
pub enum RuntimeIntrinsicAuthoritySpec {
    ExactCallable,
    // later:
    CurrentWorldSelected,
    TraitSelected,
    AssociatedSelected,
    CertifiedWrapper,
}
```

First implementation emits only `ExactCallable`.

Portable and executable forms mirror the category but never carry a world generation.

## 5. Lowering spec

Recommended first form in `telos-core/src/modules/semantic_lowering.rs` or a semantic-owned DTO imported there:

```rust
pub struct RuntimeIntrinsicLoweringSpec {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,
    pub fast_shape: RuntimeIntrinsicFastShape,
    pub authority: RuntimeIntrinsicAuthoritySpec,
    pub orientation: Option<BilateralOrientation>,
}
```

Do not store selector text; the selected callable and existing bilateral plan already own that fact.

Do not store `SourceRange` inside the value if the enclosing map key already supplies it.

## 6. Executable site

In `telos-core/src/chunk.rs`:

```rust
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ExecutableRuntimeIntrinsicSite {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,
    pub fast_shape: RuntimeIntrinsicFastShape,
    pub authority: RuntimeIntrinsicAuthority,
    pub native_key: Option<PrimitiveKey>,
}
```

Add:

```rust
pub runtime_intrinsic_sites: Vec<ExecutableRuntimeIntrinsicSite>,
```

to `ExecutableSemanticPool`.

Add methods:

```rust
pub fn add_runtime_intrinsic_site(
    &mut self,
    site: ExecutableRuntimeIntrinsicSite,
    span: SourceRange,
) -> Result<u16, CompilerError>;

pub fn runtime_intrinsic_site(
    &self,
    index: u16,
) -> Option<&ExecutableRuntimeIntrinsicSite>;
```

Use checked lookup in VM execution; malformed in-memory/site indices return an internal error rather than indexing blindly.

## 7. Portable operation and shape

Do not serialize Rust enum discriminants implicitly.

In `telos-compiler-artifact/src/executable/semantic.rs`, add explicit tagged V1 forms:

```rust
tagged!(PortableRuntimeIntrinsicOperationV1 {
    0 => NumberAdd,
    1 => NumberSub,
    2 => NumberMul,
    // ...
});

tagged!(PortableRuntimeIntrinsicFastShapeV1 {
    0 => ImmediateInt,
    1 => ImmediateIntImmediateInt,
    2 => Float,
    3 => FloatFloat,
    4 => FloatImmediateInt,
    5 => ImmediateIntFloat,
});

tagged!(PortableRuntimeIntrinsicAuthorityV1 {
    0 => ExactCallable,
});
```

Future authority variants append tags; do not reinterpret tag 0.

## 8. Portable site

```rust
record!(PortableRuntimeIntrinsicSiteV1 {
    operation: PortableRuntimeIntrinsicOperationV1,
    callable: StableCallableRef,
    fast_shape: PortableRuntimeIntrinsicFastShapeV1,
    authority: PortableRuntimeIntrinsicAuthorityV1,
    native_anchor: Option<NativeAnchorId>,
});
```

Why carry both `callable` and `native_anchor` for native L1 sites:

- `callable` proves semantic declaration identity;
- `native_anchor` proves the exact runtime native implementation binding;
- native capture already indexes anchors by the full `PrimitiveKey`, including its typed `arm`;
- therefore validation must use the anchor's exact `PrimitiveKey` arm and must not reconstruct a typed native row from selector/callable text alone;
- the executable native ABI digest protects the native catalog globally.

For a later certified source wrapper, `native_anchor` is `None` and the portable wrapper certificate/fingerprint must provide equivalent authority.

## 9. Semantic pool field

Add to `PortableSemanticPoolV1`:

```rust
runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
```

and include the vector in:

- row-count/limit accounting;
- canonicalization/fingerprinting if semantic-pool ordering participates;
- empty-pool helpers in tests;
- pre-V33 compatibility conversion.

## 10. Bytecode operand

Both new opcodes reference the semantic-pool site by `u16`.

Do not embed `RuntimeIntrinsicOperation` separately in the instruction. The site is the single source of truth and avoids an operation/site mismatch.

The instruction also carries `operands: u8` solely so structural stack validation can determine edge effects without trusting semantic materialization. Admission must verify it equals the descriptor's expected operand count.
