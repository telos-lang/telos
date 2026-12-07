# Runtime intrinsic data model

Status: **RATIFIED IMPLEMENTATION SPECIFICATION**

This document defines the data structures that carry runtime-intrinsic authority from semantic analysis to lowering, artifact persistence, executable materialization, and VM execution.

The central rule is that each layer owns the minimum information appropriate to that layer. Semantic proof metadata must not leak into the hot runtime structure, and VM-local execution state must never leak into portable artifacts.

---

## 1. Layering

The subsystem has five distinct representations:

```text
semantic registry
    RuntimeIntrinsicBinding

semantic lowering
    RuntimeIntrinsicSiteKey
    RuntimeIntrinsicLoweringSpec

portable artifact
    PortableRuntimeIntrinsicSiteV1

materialized executable proof
    ExecutableRuntimeIntrinsicProof

hot runtime
    ResolvedRuntimeIntrinsic
```

These are deliberately not one shared struct.

The layers have different invariants:

| Layer | Owns | Must not own |
|---|---|---|
| registry | canonical callable → operation mapping | VM state |
| lowering | selected-call proof and representation proof | runtime caches |
| portable | stable semantic proof for admission | process-local pointers/handles |
| executable proof | materialized callable/native/certificate identity | hot-path operand state |
| resolved runtime | executor/input-plan/flags | selector strings and proof diagnostics |

---

## 2. Common operation vocabulary

Owner: conceptually `telos-common/src/runtime_intrinsic.rs`.

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicOperation {
    NumberAdd,
    NumberSub,
    NumberMul,

    NumberLess,
    NumberLessEqual,
    NumberGreater,
    NumberGreaterEqual,
    NumberCompare,
    NumberNegate,

    IntBitAnd,
    IntBitOr,
    IntBitXor,
    IntBitNot,
    IntShiftLeft,
    IntShiftRight,
    IntBitCount,
    IntBitLength,
    IntTrailingZeros,

    FloatAbs,
    FloatIsFinite,
    FloatIsNaN,
    FloatIsInfinite,

    BoolNot,
    CharCodePoint,

    StringByteCount,
    StringRawEquals,
    StringHash,

    ListLength,
    ListRawAt,

    // Append only with:
    // - canonical semantics,
    // - shared kernel,
    // - execution contract,
    // - artifact mapping,
    // - verification.
}
```

Rules:

1. operation identity is semantic, not physical;
2. no selector strings;
3. no `ObjRef`, `ClassId`, world generation, cache entry, source span, or operand location;
4. variants are appended deliberately and mapped explicitly in portable form;
5. every operation has one trusted structural descriptor and one or more trusted execution-lane contracts; behavioral flags are never assumed to be operation-wide when representation lanes differ.

---

## 3. Representation shape

`RuntimeIntrinsicFastShape` describes a physical value lane, not a Telos type.

Initial shape vocabulary should be compact and compositional enough to avoid operation-specific duplication:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicFastShape {
    ImmediateInt,
    ImmediateIntImmediateInt,

    Float,
    FloatFloat,
    FloatImmediateInt,
    ImmediateIntFloat,

    Bool,
    Char,

    StringObject,
    ListObject,
    ListObjectImmediateInt,

    // Add only when a real executor requires the distinction.
}
```

The shape's contract is exact enough for the executor to know which representation guard/extraction is legal.

It must not be used as a substitute for semantic type information.

---

## 4. Representation proof

Required:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeRepresentationProof {
    Guarded(RuntimeIntrinsicFastShape),
    Guaranteed {
        shape: RuntimeIntrinsicFastShape,
        basis: RuntimeRepresentationGuaranteeBasis,
    },
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeRepresentationGuaranteeBasis {
    /// Every semantic value admitted by this exact operation/callable domain
    /// has the requested physical representation under the current runtime ABI.
    CanonicalDomain,
}
```

Semantics:

### `Guarded(shape)`

Semantic authority is proven, but runtime values may not have `shape`.

Execution therefore includes the minimal raw representation test.

### `Guaranteed { shape, basis }`

The proof carries a **verifiable guarantee basis**, not only the desired shape.

The first admitted basis is `CanonicalDomain`: the trusted runtime-intrinsic descriptor plus exact callable semantic domain proves that every legal operand value has `shape` under the current runtime representation ABI.

Examples may include exact Float/Bool/Char domains whose runtime representation is unique. Static `Int` cannot use `CanonicalDomain -> ImmediateInt` because LargeInt is also Int.

Release-mode execution performs no eligibility test. A mismatch indicates an internal compiler/artifact invariant failure rather than a normal fallback.

The representation proof and guarantee basis are persisted because changing either changes the runtime control-flow contract.

Range/dataflow/producer-specific guarantees are **not** admitted by the first basis. Adding them requires a new stable evidence/certificate form that formal artifact admission can independently validate.

---

## 5. Authority

Semantic authority is independent from representation.

Initial target:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeIntrinsicAuthoritySpec {
    ExactCallable,
    CertifiedWrapper,
}
```

First implementation emits only `ExactCallable`.

`CertifiedWrapper` is reserved for opt.runtime.source-wrapper-intrinsics once the certificate model is implemented.

Do not include current-world/virtual target authority in the first version. If introduced later, it must be a new explicit variant with a separate materialization/cache contract.

---

## 6. Coverage

The site records whether intrinsic execution covers only the advertised representation lane or the complete semantic domain:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeIntrinsicCoverage {
    FastShapeOnly,
    CompleteSemanticDomain,
}
```

Examples:

```text
NumberAdd + Guarded(ImmediateIntImmediateInt) + FastShapeOnly
    immediate pair -> intrinsic
    LargeInt input -> generic fallback

NumberAdd + Guarded(ImmediateIntImmediateInt) + CompleteSemanticDomain
    immediate pair -> i64 fast lane
    LargeInt input -> intrinsic semantic slow lane
    generic fallback only outside authorized semantic domain
```

Coverage is a semantic/runtime control-flow fact and must be validated.

---

## 7. Lowering-site key

A naked `SourceRange` is not the durable target identity.

Use the existing richer lowering-site identity and add orientation where one source operation can project multiple bilateral candidate edges.

Conceptually:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuntimeIntrinsicSiteKey {
    pub site: LoweringSite,
    pub orientation: Option<BilateralOrientation>,
}
```

The `LoweringSite` component should preserve the existing source identity, range, site kind, and interpolation-site identity.

This allows intrinsic publication for:

- bilateral operators;
- ordinary operators;
- unary calls;
- exact selected normal calls;
- certified wrappers;

without selector-text lookup.

---

## 8. Semantic registry binding

The canonical registry is keyed by exact callable identity.

```rust
pub enum RuntimeIntrinsicDomainRepresentation {
    /// The exact callable's legal semantic domain can use more than one physical
    /// representation, so a fast lane requires a guard or semantic slow lane.
    Variable,

    /// Every legal operand value for this exact callable domain has this shape.
    Canonical(RuntimeIntrinsicFastShape),
}

pub struct RuntimeIntrinsicBinding {
    pub operation: RuntimeIntrinsicOperation,
    pub native_key: Option<PrimitiveKey>,
    pub supported_shapes: &'static [RuntimeIntrinsicFastShape],
    pub domain_representation: RuntimeIntrinsicDomainRepresentation,
}
```

The binding is generated/derived from canonical native surface metadata and later certified wrapper metadata.

Rules:

- no duplicate selector table;
- one callable maps deterministically to one canonical operation binding;
- typed native arms preserve their full `PrimitiveKey`, including arm identity;
- the binding describes legal shapes, not a particular call-site representation proof;
- `domain_representation` is exact-callable metadata used to validate the `CanonicalDomain` guarantee basis;
- canonical Int arithmetic bindings report `Variable`;
- exact Float/Bool/Char-owned callables may report `Canonical(shape)` only when the **complete exact callable domain** has that representation under the runtime ABI;
- a `Number.*(_)` typed Float argument arm does not by itself make the receiver domain Float and therefore does not automatically qualify as `Canonical(FloatFloat)`.

---

## 9. Semantic lowering specification

Target form:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeIntrinsicLoweringSpec {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,

    pub representation: RuntimeRepresentationProof,
    pub authority: RuntimeIntrinsicAuthoritySpec,
    pub coverage: RuntimeIntrinsicCoverage,

    pub native_key: Option<PrimitiveKey>,

    // Present when the selected semantic edge is bilateral.
    pub orientation: Option<BilateralOrientation>,
}
```

The enclosing `ModuleLoweringSemantics` owns:

```rust
pub runtime_intrinsics:
    BTreeMap<RuntimeIntrinsicSiteKey, RuntimeIntrinsicLoweringSpec>,
```

Do not store selector text.

Do not recompute intrinsic eligibility in the compiler.

Do not store fallback bytecode details in semantic lowering; fallback CFG is a compiler concern derived from the site's coverage/proof.

---

## 10. Structural descriptor and execution-lane contract

Do not put allocation/raising/reentrancy/fusion properties on `RuntimeIntrinsicOperation` alone.

One semantic operation can have materially different physical lanes. For example:

```text
NumberMul + ImmediateIntImmediateInt
    may allocate on overflow promotion

NumberMul + FloatFloat
    does not allocate
```

The trusted model therefore has two levels.

### Operation structural descriptor

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeIntrinsicOperationDescriptor {
    pub operands: u8,
    pub result_count: u8,
}
```

This owns representation-independent structural facts used for bytecode stack validation.

### Exact execution-lane contract

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

The trusted lookup is conceptually:

```rust
pub fn execution_lane_contract(
    binding: &RuntimeIntrinsicBinding,
    shape: RuntimeIntrinsicFastShape,
    coverage: RuntimeIntrinsicCoverage,
) -> Option<RuntimeIntrinsicExecutionLaneContract>;
```

The exact implementation may key a generated/static table by operation + shape + coverage, with the exact callable binding restricting legal lanes.

`RuntimeIntrinsicTotality` remains:

```rust
pub enum RuntimeIntrinsicTotality {
    TotalOnFastShape,
    TotalOnSemanticDomain,
    Partial,
}
```

Portable artifacts do **not** persist arbitrary copies of either descriptor or lane flags. Admission/materialization derives them from trusted current metadata.

---

## 11. Executable semantic proof site

The in-memory executable semantic pool retains validated proof information distinct from the hot resolved site.

Conceptually:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableRuntimeIntrinsicProof {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,

    pub representation: RuntimeRepresentationProof,
    pub authority: RuntimeIntrinsicAuthority,
    pub coverage: RuntimeIntrinsicCoverage,

    pub native_key: Option<PrimitiveKey>,
    pub orientation: Option<BilateralOrientation>,

    pub source: RuntimeIntrinsicSourceInfo,
}
```

The existing executable semantic pool gains:

```rust
pub runtime_intrinsic_proofs: Vec<ExecutableRuntimeIntrinsicProof>,
```

Naming may be adapted to existing conventions, but the semantic distinction must remain: this vector is not itself the hot executor table.

Use checked site lookup. Malformed in-memory indices produce an internal/runtime validation error rather than unchecked indexing.

---

## 12. Source/provenance metadata

Source information needed only for diagnostics should be cold.

Conceptually:

```rust
pub struct RuntimeIntrinsicSourceInfo {
    pub range: SourceRange,
    pub site_kind: LoweringSiteKind,
}
```

If the chunk/instruction already carries canonical source span information, avoid redundant storage. The design goal is to prevent source/proof fields from being touched on successful execution.

---

## 13. Portable operation tags

Do not serialize Rust discriminants implicitly.

In `telos-compiler-artifact/src/executable/semantic.rs`, define explicit tagged forms:

```rust
tagged!(PortableRuntimeIntrinsicOperationV1 {
    0 => NumberAdd,
    1 => NumberSub,
    2 => NumberMul,
    3 => NumberLess,
    4 => NumberLessEqual,
    5 => NumberGreater,
    6 => NumberGreaterEqual,
    7 => NumberCompare,
    // append only
});
```

The exact tag assignment is chosen once during implementation and then remains append-only.

The same explicit rule applies to representation shape, proof, authority, and coverage.

---

## 14. Portable representation proof

Use an explicit nested tagged form rather than relying on Rust enum layout:

```rust
pub enum PortableRuntimeRepresentationProofV1 {
    Guarded(PortableRuntimeIntrinsicFastShapeV1),
    Guaranteed {
        shape: PortableRuntimeIntrinsicFastShapeV1,
        basis: PortableRuntimeRepresentationGuaranteeBasisV1,
    },
}

tagged!(PortableRuntimeRepresentationGuaranteeBasisV1 {
    0 => CanonicalDomain,
});
```

The serializer/codec implementation must use stable explicit tags for the outer variant, shape, and guarantee basis.

Admission accepts `CanonicalDomain` only when the trusted current operation/callable descriptor independently proves that basis. A forged artifact cannot turn an Int fast-shape site unconditional merely by changing the proof tag.

---

## 15. Portable authority and coverage

Initial tagged forms:

```rust
tagged!(PortableRuntimeIntrinsicAuthorityV1 {
    0 => ExactCallable,
    1 => CertifiedWrapper,
});

tagged!(PortableRuntimeIntrinsicCoverageV1 {
    0 => FastShapeOnly,
    1 => CompleteSemanticDomain,
});
```

If `CertifiedWrapper` is not accepted by the first schema, reserve it only when the certificate row lands rather than accepting an authority that cannot be validated.

---

## 16. Portable site

Target row:

```rust
record!(PortableRuntimeIntrinsicSiteV1 {
    operation: PortableRuntimeIntrinsicOperationV1,
    callable: StableCallableRef,

    representation: PortableRuntimeRepresentationProofV1,
    authority: PortableRuntimeIntrinsicAuthorityV1,
    coverage: PortableRuntimeIntrinsicCoverageV1,

    orientation: Option<PortableBilateralOrientationV1>,

    native_anchor: Option<NativeAnchorId>,
    wrapper_certificate: Option<RuntimeIntrinsicWrapperCertificateId>,
});
```

First native slice requires:

```text
authority = ExactCallable
native_anchor = Some(...)
wrapper_certificate = None
```

A later certified source wrapper requires:

```text
authority = CertifiedWrapper
native_anchor = optional/delegated as specified by certificate
wrapper_certificate = Some(...)
```

Do not permit ambiguous combinations.

---

## 17. Why both callable and native anchor are required

For a native site:

- `callable` proves exact Telos declaration identity;
- `native_anchor` proves the exact runtime native implementation binding;
- the native anchor carries the exact `PrimitiveKey`, including typed arm;
- global native catalog/ABI fingerprints protect the wider mapping.

Admission must verify that all identities agree.

Selector-level equality is insufficient.

---

## 18. Portable semantic pool

Add:

```rust
runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
```

to the current portable semantic pool version.

Update:

- row-count accounting;
- allocation/limit accounting;
- canonical semantic-pool hashing/fingerprinting where applicable;
- empty-pool helpers;
- schema upgrade/downgrade conversion;
- codec round-trip tests;
- malformed row tests.

Older schema conversion fills this vector with empty.

Downgrade to a schema that cannot represent non-empty intrinsic rows must fail rather than silently discard them.

---

## 19. Runtime executor

Materialization resolves the proof site to a compact executor identity:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeIntrinsicExecutor {
    IntAddI64,
    IntSubI64,
    IntMulI64,

    IntLessI64,
    IntLessEqualI64,
    IntGreaterI64,
    IntGreaterEqualI64,

    FloatAddF64,
    FloatSubF64,
    FloatMulF64,

    FloatLessF64,
    FloatLessEqualF64,
    FloatGreaterF64,
    FloatGreaterEqualF64,

    FloatIsFinite,
    FloatIsNaN,
    FloatIsInfinite,

    BoolNot,
    CharCodePoint,

    StringByteCount,
    StringRawEquals,
    StringHash,

    ListLength,
    ListRawAt,
}
```

Executor variants are internal and may evolve without artifact ABI change as long as the portable semantic mapping remains equivalent.

---

## 20. Runtime input plan

Operand acquisition is separated from operation identity:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeIntrinsicInputPlan {
    Stack,

    UnaryLocal(u16),

    BinaryLocalLocal(u16, u16),
    BinaryLocalConst(u16, u16),
    BinaryConstLocal(u16, u16),
}
```

The baseline materializer uses `Stack`.

Later quickening may replace the plan after proving producer/CFG safety.

This avoids portable bytecode explosion.

---

## 21. Runtime flags

Hot execution may cache compact derived flags:

```rust
bitflags::bitflags! {
    pub struct RuntimeIntrinsicExecutionFlags: u16 {
        const GUARDED            = 1 << 0;
        const COMPLETE_DOMAIN    = 1 << 1;
        const MAY_ALLOCATE       = 1 << 2;
        const MAY_RAISE          = 1 << 3;
        const MAY_DECLINE        = 1 << 4;
        const MAY_REENTER        = 1 << 5;
        const BRANCH_FUSIBLE     = 1 << 6;
        const INPUT_QUICKENABLE  = 1 << 7;
        const MICRO_RUN_ELIGIBLE = 1 << 8;
    }
}
```

Exact encoding is implementation-local.

The important invariant is that these flags are **derived from the trusted exact execution-lane contract + validated site**, never blindly copied from the artifact.

This distinction is required for correctness as well as performance: a nonallocating Float lane must not inherit `may_allocate = true` merely because another lane of the same operation can promote to LargeInt, and an allocating Int lane must never inherit the Float lane's nonallocating flags.

---

## 22. Resolved runtime site

Hot target:

```rust
#[derive(Clone, Copy, Debug)]
pub struct ResolvedRuntimeIntrinsic {
    pub executor: RuntimeIntrinsicExecutor,
    pub input_plan: RuntimeIntrinsicInputPlan,
    pub flags: RuntimeIntrinsicExecutionFlags,
}
```

This structure should remain compact and cache-friendly.

It should not contain:

- `CallableId`;
- `PrimitiveKey`;
- selector strings;
- source strings;
- body digests;
- world-generation state for the first authority class;
- diagnostic text.

Those remain in cold executable proof metadata.

---

## 23. Resolved table ownership

Each executable chunk/prototype that references intrinsic sites needs a stable way to obtain its resolved site.

Two acceptable implementation shapes are:

```text
proof pool index -> parallel resolved-runtime table
```

or:

```text
proof entry owns/points to a separately materialized compact executor slot
```

The normative requirement is:

> successful execution reaches the compact resolved site without reconstructing operation/shape/authority.

Prefer a parallel immutable resolved table if it integrates cleanly with current executable semantic-pool ownership.

---

## 24. Intrinsic execution outcome

The internal executor result must distinguish a normal result, semantic slow-lane transition, and genuine miss without abusing runtime errors.

Conceptually:

```rust
pub enum RuntimeIntrinsicOutcome {
    Hit(Value),
    Miss,
}
```

For complete-domain executors, the executor itself performs its semantic slow lane and returns `Hit` or a real runtime error.

Do not encode overflow, LargeInt promotion, or canonical bounds errors as `Miss`.

`Miss` means the intrinsic cannot legally cover the runtime case and the generic fallback must execute.

---

## 25. Error channel

Kernel errors use the existing semantic/runtime error channel.

The executor must not create a private error taxonomy.

The instruction site/proof metadata attaches the same call-site/source provenance as ordinary execution.

A real canonical error is never converted into fallback.

---

## 26. Wrapper certificate model

opt.runtime.source-wrapper-intrinsics introduces a separate stable certificate row rather than overloading the intrinsic site.

Conceptually:

```rust
pub struct RuntimeIntrinsicWrapperCertificateV1 {
    pub callable: StableCallableRef,
    pub body_digest: StableDigest,
    pub delegated_callable: StableCallableRef,
    pub delegated_operation: PortableRuntimeIntrinsicOperationV1,
    pub semantic_normalization_version: u32,
    pub compiler_normalization_version: u32,
}
```

Admission re-validates the certificate before allowing `CertifiedWrapper` authority.

No AST text matching occurs in the VM.

---

## 27. Native surface metadata

The native surface spec gains:

```rust
pub runtime_intrinsic: Option<RuntimeIntrinsicOperation>,
```

and corresponding generated/runtime accessors.

The native catalog fingerprint stream includes this value.

For typed native methods, each exact `PrimitiveKey` arm that participates is explicitly mapped.

---

## 28. Deduplication

Executable/portable intrinsic sites should be deduplicated only when all semantic proof fields that affect validation/execution are equal.

Do not deduplicate solely by operation.

Two `NumberAdd` sites may differ in:

- callable;
- representation proof;
- authority;
- coverage;
- orientation;
- native anchor;
- source provenance.

Runtime resolved executors may coincidentally be equal even when proof sites are not.

---

## 29. Index width and limits

The first instruction representation may use a `u16` site index if consistent with current semantic-pool conventions.

Admission must reject pools that exceed representable index space before instruction materialization.

Do not truncate indices.

Operand count is derived from the operation structural descriptor and validated against the instruction encoding if the instruction retains an explicit structural `operands: u8` field.

---

## 30. Debug and disassembly projection

Disassembly may join the bytecode's site index with cold proof metadata to render:

```text
TryRuntimeIntrinsic(
  site=3,
  op=NumberMul,
  representation=Guarded(ImmediateIntImmediateInt),
  authority=ExactCallable,
  coverage=FastShapeOnly
)
```

This descriptive lookup is not part of successful runtime execution.

---

## 31. Invariants summary

The implementation must preserve all of the following:

1. exact callable identity is persisted;
2. operation identity is stable and VM-free;
3. representation shape is distinct from semantic type;
4. `Guarded` and `Guaranteed` are explicit, and every `Guaranteed` proof carries an independently admissible guarantee basis;
5. authority and coverage are explicit;
6. portable metadata carries proof, not runtime executor state;
7. runtime flags are derived from trusted descriptors;
8. hot runtime sites contain no selector/proof strings;
9. operation + shape resolves once at materialization;
10. operand location is runtime-local quickening metadata;
11. real semantic errors are not represented as intrinsic misses;
12. overflow promotion is not a miss;
13. LargeInt semantic slow lanes remain under intrinsic authority when coverage is complete;
14. no host pointer, VM handle, or run-history generation is serialized.
