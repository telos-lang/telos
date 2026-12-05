# Runtime intrinsic fast-path architecture

## 1. Architectural invariant

A runtime intrinsic is an **execution projection of semantics already proved elsewhere**.

```text
checker/semantic registry
  -> exact canonical callable and operator facts
  -> ModuleLoweringSemantics.runtime_intrinsics[site]
  -> compiler executable site
  -> artifact-preserved executable site
  -> VM representation/authority guard
  -> canonical kernel
```

The VM never discovers that an operation is intrinsic by examining a selector.

## 2. Identity layers

Keep these identities separate:

| Identity | Meaning | Example |
|---|---|---|
| callable identity | exact Telos declaration selected | canonical Number `*(_)` typed arm |
| operation identity | semantic kernel family | `NumberMul` |
| semantic domain | language-level operand domain | `Int × Int` |
| fast representation shape | representation lane optimized | immediate Int × immediate Int |
| authority | why bypassing callable activation is legal | exact closed/final callable |
| runtime cache state | disposable resolved generation/target data | later current-world cache |

A `RuntimeIntrinsicOperation` must not encode a VM object, class ID, world generation, or run-history state.

## 3. Shared operation vocabulary

Place the stable, VM-free operation vocabulary in `telos-common`, not `telos-core`.

Recommended module:

```text
telos-common/src/runtime_intrinsic.rs
```

Conceptually:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicOperation {
    NumberAdd,
    NumberSub,
    NumberMul,
    NumberDiv,
    NumberFloorDiv,
    NumberMod,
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
    // expand only with implemented kernels
}
```

Do not expose this as Telos source syntax. It is implementation metadata.

## 4. Native mapping

Extend `PrimitiveSurfaceSpec` with a separate field:

```rust
pub runtime_intrinsic: Option<RuntimeIntrinsicOperation>,
```

and add the corresponding `NativeSurfaceRecord::runtime_intrinsic()` accessor.

The Rust primitive declaration uses:

```rust
runtime_intrinsic = NumberMul
```

separately from the existing:

```rust
intrinsic = BoolNot
```

The two metadata channels have different meanings and lifecycles.

For typed Number routes, annotate each exact `PrimitiveKey` arm that participates. The operation remains `NumberMul`; the executable site's fast shape distinguishes Int/Int from Float/Int, etc.

## 5. Native catalog compatibility

`telos-native-surface::catalog_fingerprint_for` currently fingerprints `surface.intrinsic`. Add `surface.runtime_intrinsic` to the same deterministic stream.

This is required so an executable compiled against one operation mapping cannot load against a runtime whose native intrinsic mapping changed while the selector/signature remained identical.

The existing native executable ABI digest then becomes an additional compatibility defense.

## 6. Semantic registry

Add a semantic registry keyed by exact callable identity, not selector:

```rust
RuntimeIntrinsicRegistry
    CallableId -> RuntimeIntrinsicBinding
```

A binding contains at least:

```rust
pub struct RuntimeIntrinsicBinding {
    pub operation: RuntimeIntrinsicOperation,
    pub native_key: Option<PrimitiveKey>,
    pub supported_fast_shapes: &'static [RuntimeIntrinsicFastShape],
}
```

The registry is built from canonical native-surface records and later from explicit certified source-wrapper products.

Do not build a second hand-written selector table in `telos-core`.

## 7. Lowering proof

Add to `ModuleLoweringSemantics`:

```rust
pub runtime_intrinsics:
    BTreeMap<SourceRange, RuntimeIntrinsicLoweringSpec>,
```

First-slice conceptual structure:

```rust
pub struct RuntimeIntrinsicLoweringSpec {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,
    pub orientation: Option<BilateralOrientation>,
    pub semantic_domain: RuntimeIntrinsicSemanticDomain,
    pub fast_shape: RuntimeIntrinsicFastShape,
    pub authority: RuntimeIntrinsicAuthoritySpec,
    pub fallback: RuntimeIntrinsicFallbackSpec,
}
```

Use a richer lowering-site key later if source ranges cease to be unique enough. The first bilateral integration can reuse the existing exact `range` key because `bilateral_plans` is already keyed that way.

## 8. First authority class

The first implementation should authorize only:

```text
CandidateBinding::Exact(callable)
```

from `BilateralDispatchPlan`.

That semantic variant already means the declaration is exact because the receiver is closed or the member is final and no override can intervene.

This avoids prematurely implementing current-world target caches.

Additional first-slice requirements:

- exactly one orientation executable;
- entry evidence is `Proven`;
- no checked/intercepted boundary the intrinsic would bypass;
- no invocation-dependent call environment;
- operation registry matches the exact callable;
- fast shape is a supported subset of the semantic domain.

If decline evidence remains `MayDecline`, either keep the site generic or separately prove that the registered kernel is total on the fast shape. Do not silently treat `MayDecline` as `ProvenNever`.

## 9. Representation guarding

Static semantic type and representation are different.

For first Int arithmetic:

```text
semantic domain  = Int × Int
fast shape       = ImmediateInt × ImmediateInt
miss             = either operand is LargeInt / not immediate Int
```

For Float:

```text
semantic domain  = Float × Float
fast shape       = Float × Float
```

because current Float values are immediate binary64.

Later representation work such as CompactData or alternate numeric layouts must either satisfy the same fast-shape predicate or miss safely.

## 10. Executable site

Add to `ExecutableSemanticPool`:

```rust
pub runtime_intrinsic_sites: Vec<ExecutableRuntimeIntrinsicSite>,
```

with:

```rust
pub struct ExecutableRuntimeIntrinsicSite {
    pub operation: RuntimeIntrinsicOperation,
    pub callable: CallableId,
    pub fast_shape: RuntimeIntrinsicFastShape,
    pub authority: RuntimeIntrinsicAuthority,
    pub native_key: Option<PrimitiveKey>,
    pub cache: Cell<Option<RuntimeIntrinsicResolvedAuthority>>,
}
```

For first-slice `ExactCallable`, `cache` can remain absent/unused. If no mutable state is needed, do not add a Cell until a later authority class requires it.

## 11. Activation boundary

The three execution tiers remain distinct:

```text
ordinary Invoke
  -> selector/hierarchy resolution
  -> callable activation
  -> kernel

RTO-004 selected invoke
  -> selected target
  -> callable activation
  -> kernel

RIF runtime intrinsic
  -> representation/authority guard
  -> kernel
```

Use RTO-004 when activation carries required semantics. Use RIF only when semantic proof says activation can be bypassed.

## 12. Fallback

Fallback is existing semantics, not a new resolver.

For the initial bilateral insertion:

```text
TryRuntimeIntrinsic miss
   -> existing emit_bilateral_candidate(...)
   -> existing TryInvokeExact / evidence-bearing Invoke
   -> existing unsupported/fallback handling
```

No resolver logic is duplicated inside the intrinsic handler.

## 13. Future current-world authority

Only after exact-callable intrinsics are proven useful, add a guarded authority class such as:

```text
CurrentWorldSelectedCallable
```

with disposable VM-local cache:

```text
selected method identity
world generation
optional receiver behavior key
```

On generation mismatch, `TryRuntimeIntrinsic` misses to the ordinary path. It does not refresh by doing a hierarchy lookup inside the fast opcode.

## 14. Source-wrapper intrinsics

A source wrapper such as `List.size -> rawLength` may later map to the same runtime intrinsic operation, but only through a checker/compiler certificate bound to exact CallableId and body/semantic fingerprint.

AST text matching in `telos-core` is prohibited.
