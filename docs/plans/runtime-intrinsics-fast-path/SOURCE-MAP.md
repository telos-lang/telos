# Source map and implementation ownership

This file maps the runtime-intrinsic architecture to current source files and concrete symbols on `feat/const-data`.

## Shared metadata

### `telos-common`

Add a new VM-free module:

```text
telos-common/src/runtime_intrinsic.rs
```

Owns:

- `RuntimeIntrinsicOperation`;
- `RuntimeIntrinsicFastShape`;
- any small descriptor enums shared by semantic/compiler/runtime layers.

Do not place host function pointers here.

### `telos-native-meta/src/primitive.rs`

Current relevant symbols:

- `NativeIntrinsicId`;
- `PrimitiveKey`;
- `PrimitiveSurfaceSpec`.

Required changes:

- add `runtime_intrinsic: Option<RuntimeIntrinsicOperation>` to `PrimitiveSurfaceSpec`;
- preserve existing `intrinsic: Option<NativeIntrinsicId>`;
- document that the two fields are independent;
- update every manual `PrimitiveSurfaceSpec { ... }` initializer, including current test/support constructors in `telos-core/src/native/verify.rs` and `telos-core/src/native/install.rs`, in addition to macro/generated initializers.

### `telos-native-surface/src/lib.rs`

Current relevant symbols:

- `NativeSurfaceRecord`;
- `NativeSurfaceCatalog`;
- `catalog_fingerprint_for`;
- `validate_intrinsic_expectations`;
- `validate_native_surface_catalog`.

Required changes:

- add `NativeSurfaceRecord::runtime_intrinsic()`;
- include runtime intrinsic mapping in `catalog_fingerprint_for`;
- add `validate_runtime_intrinsic_expectations` or equivalent generated validation;
- verify typed arms by exact `PrimitiveKey`, including `arm`.

### `telos-native-macros/src/lib.rs`

Current primitive macro parses `intrinsic = BoolAnd/BoolOr/BoolNot`.

Required:

- parse independent `runtime_intrinsic = <Operation>`;
- emit the field into generated `PrimitiveSurfaceSpec`;
- reject unknown operation names at macro expansion.

### `telos-native-surface-gen/src/main.rs`

The standalone generator mirrors macro metadata parsing.

Required:

- add the same runtime-intrinsic field;
- keep accepted names in sync with `telos-common::RuntimeIntrinsicOperation`;
- regenerate/check generated native surface.

## Semantic authority

### `telos-semantic/src/bilateral.rs`

Current relevant symbols:

- `CandidateBinding::{Exact, Virtual}`;
- `EntryEvidence`;
- `ResultEvidence`;
- `DeclineEvidence`;
- `OrientationPlan`;
- `BilateralDispatchPlan`.

First implementation consumes these facts; do not change bilateral semantics unless totality-on-fast-shape needs a new explicit proof product.

If needed, add a narrow proof enum rather than weakening `DeclineEvidence`.

### Runtime intrinsic semantic registry

Recommended new module:

```text
telos-semantic/src/runtime_intrinsic.rs
```

Own:

- `RuntimeIntrinsicRegistry`;
- exact CallableId -> operation binding;
- operation/typed-arm/shape validation;
- totality-on-fast-shape metadata if required.

The registry should be built from canonical native-surface metadata.

### Semantic checker/lowering publication

Find the phase that publishes `BilateralDispatchPlan` rows into the semantic snapshot/lowering input.

Add the eligibility projection there, not in `telos-core` AST compilation.

## Core semantic lowering

### `telos-core/src/modules/semantic_lowering.rs`

Current relevant symbol:

```rust
pub struct ModuleLoweringSemantics
```

Current field:

```rust
pub bilateral_plans:
    BTreeMap<SourceRange, Arc<BilateralDispatchPlan>>
```

Add:

```rust
pub runtime_intrinsics:
    BTreeMap<SourceRange, RuntimeIntrinsicLoweringSpec>
```

and define/project `RuntimeIntrinsicLoweringSpec`.

Projection must fail closed: no proof means no row.

## Compiler

### `telos-core/src/compiler/lib/expr.rs`

Current relevant symbols:

- `Compiler::compile_bilateral_binary`;
- `Compiler::emit_bilateral_candidate`.

Exact first insertion point is the single-orientation branch in `compile_bilateral_binary`, after:

```text
GetLocal(receiver_slot)
GetLocal(argument_slot)
```

and before `emit_bilateral_candidate`.

Add helpers:

```text
runtime_intrinsic_for_bilateral
emit_runtime_intrinsic_candidate
```

Do not change the two-candidate path initially.

## In-memory executable

### `telos-core/src/chunk.rs`

Current:

```rust
pub struct ExecutableSemanticPool
```

with associated targets, trait invocations, Data specs, etc.

Add:

```rust
pub runtime_intrinsic_sites:
    Vec<ExecutableRuntimeIntrinsicSite>
```

plus checked add/get helpers.

Do not store the sites in a separate global VM registry.

## Bytecode

### `telos-core/src/bytecode.rs`

Current relevant instructions include:

- `TryInvokeExact`;
- `Same`;
- `InvokeResolvedAssociated`;
- `InvokeTraitSelected`;
- `RuntimeTypeOp`.

Add:

```rust
TryRuntimeIntrinsic {
    site: u16,
    operands: u8,
    miss_offset: i32,
}

RuntimeIntrinsic {
    site: u16,
    operands: u8,
}
```

Append names/indices.

## VM execution

### `telos-core/src/vm/dispatch.rs`

Add handlers to `run_until_inner`'s instruction match.

Recommended helper module:

```text
telos-core/src/vm/runtime_intrinsic.rs
```

or, if VM module layering makes that awkward:

```text
telos-core/src/primitive/runtime_intrinsic.rs
```

Own:

- fast-shape guard;
- operation dispatch;
- canonical helper invocation;
- no selector/method lookup.

Keep the main dispatch match small.

## Numeric kernels

### `telos-core/src/primitive/number.rs`

Current relevant functions:

- `number_add`;
- `number_sub`;
- `number_mul`;
- `number_div`;
- `number_floor_div`;
- `number_mod`;
- `number_compare`;
- `number_negate`;
- `cooperative_pair`;
- `apply_int_kernel`.

First patch:

- factor one exact immediate-Int helper from the chosen operator;
- call it from both ordinary primitive and runtime intrinsic.

### `telos-core/src/primitive/int.rs`

Second-wave bitwise kernels.

### `telos-core/src/primitive/float.rs`

Second-wave unary/predicate kernels.

### `telos-core/src/primitive/math.rs`

Later exact native module-function intrinsics if profiling justifies them.

## Portable instruction ABI

### `telos-compiler-artifact/src/executable/instruction.rs`

Current max tag: 156.

Add V19 tags 157/158 if still free.

Add:

- `OperandDomainV1::RuntimeIntrinsicSite`;
- manifest rows;
- test variants;
- control-flow expectation for `TryRuntimeIntrinsic`.

## Portable semantic pool

### `telos-compiler-artifact/src/executable/semantic.rs`

Add:

- portable operation tag enum;
- portable fast-shape tag enum;
- portable authority tag enum;
- `PortableRuntimeIntrinsicSiteV1`;
- `PortableSemanticPoolV1.runtime_intrinsics`;
- pre-V33 compatibility struct/conversions.

## Executable schema/compatibility

### `telos-compiler-artifact/src/executable/mod.rs`

At current HEAD:

```text
EXECUTABLE_SCHEMA_V32
PORTABLE_BYTECODE_ABI_V18
```

Add V33/V19 unless concurrently consumed.

### `telos-compiler-artifact/src/executable/image.rs`

Update:

- `PortableSemanticPoolV1::row_count`;
- `requires_executable_schema_v33`;
- codec schema selection;
- limits/accounting.

### `telos-compiler-artifact/src/executable/compatibility.rs`

Add current V33/V19 constructor/path and compatibility admission as required by existing version ladder.

## Artifact capture

### `telos-core/src/artifact/semantic.rs`

This is the semantic-pool capture owner.

Add runtime intrinsic row capture and portable conversions.

The function currently begins with an exhaustive destructuring of `ExecutableSemanticPool` specifically to force every emitter-pool field to receive a portable/runtime-only disposition. Add `runtime_intrinsic_sites` to that destructure and project it explicitly; do not weaken the exhaustiveness with `..`.

Update `empty_pool()`.

### `telos-core/src/artifact/instruction.rs`

Add in-memory <-> portable instruction conversion.

### `telos-core/src/artifact/capture.rs`

Update any `PortableSemanticPoolV1` test/helper literals and native-anchor capture helpers if a direct native-anchor lookup is needed.

## Artifact validation

### `telos-core/src/artifact/validate.rs`

Current stack validator already supports edge-specific `StackTransfer::Conditional`.

Add:

- structural operand domain validation;
- stack transfer for both instructions;
- `TryRuntimeIntrinsic` branch offset handling;
- `validate_runtime_intrinsic_sites`;
- operation/callable/native-anchor consistency;
- hostile mutation tests.

Update all empty semantic-pool literals.

## Artifact materialization

### `telos-core/src/artifact/semantic_materialize.rs`

Add portable site -> executable site relocation.

### `telos-core/src/artifact/materialize.rs`

Usually no site-specific logic should be necessary beyond assigning the materialized `ExecutableSemanticPool`, but inspect any post-materialization instruction/site registration path before concluding.

## Disassembly/observability

### `telos-core/src/disasm.rs`

Print site, operation, shape, operand count and miss offset.

### Opcode/runtime counters

Reuse runtime-opt/RTO-001 feature gating. Avoid unconditional atomics or logging in the hot path.

## Tests to touch

Expected test areas:

- `telos-native-surface` metadata validation;
- `telos-compiler-artifact/tests/executable_image_codec_test.rs`;
- `telos-core/tests/core/language/compiler/lowering.rs` or a focused intrinsic lowering module;
- artifact serialization/source-free tests;
- `telos-core/src/artifact/validate.rs` hostile-artifact unit tests;
- primitive numeric tests;
- Ecom benchmark/counter harness.


## Typed native-arm identity

`ExecutableImageCapture::capture_native_anchors` already builds `native_anchor_by_key: HashMap<PrimitiveKey, NativeAnchorId>` and obtains each descriptor's exact `descriptor.surface.key`.

That key includes:

```text
owner
side
selector
arm
```

For native runtime-intrinsic sites, capture/validation should therefore:

1. retain the exact `PrimitiveKey` selected by the semantic runtime-intrinsic registry;
2. look up the corresponding `NativeAnchorId` in `native_anchor_by_key`;
3. persist that anchor on `PortableRuntimeIntrinsicSiteV1`;
4. during admission, resolve the anchor back to the current runtime/catalog binding and verify the full key, including `arm`, maps to the declared `RuntimeIntrinsicOperation`.

Do not select a typed Number intrinsic by `owner + selector` alone.
