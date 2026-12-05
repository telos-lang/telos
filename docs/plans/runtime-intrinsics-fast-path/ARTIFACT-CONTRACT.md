# Portable artifact contract

## 1. Current compatibility baseline

At plan refresh HEAD `594637681fde50419da46848b87d3ffde8cc2a02`:

```text
latest executable schema      = V32
latest portable bytecode ABI  = V18
highest portable opcode tag   = 156
```

At implementation time, recheck these values. If unchanged, this feature uses:

```text
EXECUTABLE_SCHEMA_V33
PORTABLE_BYTECODE_ABI_V19
opcode tags 157 and 158
```

If concurrent work consumes any number, append the next free number. Never renumber historical tags.

## 2. Schema changes

Add:

```rust
pub const EXECUTABLE_SCHEMA_V33: u32 = 33;
pub const PORTABLE_BYTECODE_ABI_V19: u32 = 19;
```

Schema V33 adds runtime-intrinsic semantic-pool rows. ABI V19 adds `TryRuntimeIntrinsic` and `RuntimeIntrinsic`.

## 3. Portable semantic row

In `telos-compiler-artifact/src/executable/semantic.rs`:

```rust
record!(PortableRuntimeIntrinsicSiteV1 {
    operation: PortableRuntimeIntrinsicOperationV1,
    callable: StableCallableRef,
    fast_shape: PortableRuntimeIntrinsicFastShapeV1,
    authority: PortableRuntimeIntrinsicAuthorityV1,
    native_anchor: Option<NativeAnchorId>,
});
```

Add:

```rust
runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
```

to `PortableSemanticPoolV1`.

## 4. Backward compatibility row

Follow the existing schema-evolution pattern.

Add a pre-V33 form containing every V32 field except `runtime_intrinsics`:

```text
PortableSemanticPoolPreRuntimeIntrinsicsV1
```

Conversion to current fills:

```text
runtime_intrinsics = Vec::new()
```

Conversion from current to pre-V33 rejects non-empty runtime intrinsic rows with a clear schema requirement error.

Do not silently drop rows when writing an older schema.

## 5. Row accounting

Update every semantic-pool row counter/limit path to include `runtime_intrinsics.len()`.

Known places include:

- `PortableSemanticPoolV1::row_count`;
- executable image allocation/limit checks;
- serialization tests that total semantic rows;
- empty-pool test builders.

## 6. Portable instruction manifest

In `telos-compiler-artifact/src/executable/instruction.rs` append:

```text
157 TryRuntimeIntrinsic
158 RuntimeIntrinsic
```

Add `OperandDomainV1::RuntimeIntrinsicSite`.

The domain is a semantic-pool index and receives the same relocation/validation treatment as other semantic-pool references.

## 7. Capture

Primary owner:

```text
telos-core/src/artifact/semantic.rs
```

Capture every `ExecutableRuntimeIntrinsicSite` into a portable row.

For native sites:

- convert `CallableId` to `StableCallableRef`;
- find/capture the exact native anchor matching `PrimitiveKey`;
- write its `NativeAnchorId`;
- convert operation/shape/authority via explicit portable mappings.

Also update any `empty_pool()`/test builders in:

- `telos-core/src/artifact/semantic.rs`;
- `telos-core/src/artifact/capture.rs`;
- `telos-core/src/artifact/validate.rs`;
- `telos-compiler-artifact/tests/executable_image_codec_test.rs`.

## 8. Instruction capture conversion

In `telos-core/src/artifact/instruction.rs` add both directions:

```text
Bytecode::TryRuntimeIntrinsic <-> PortableInstructionV1::TryRuntimeIntrinsic
Bytecode::RuntimeIntrinsic    <-> PortableInstructionV1::RuntimeIntrinsic
```

No VM-local resolved authority is serialized.

## 9. Admission validation

In `telos-core/src/artifact/validate.rs`, add a dedicated validator:

```text
validate_runtime_intrinsic_sites(...)
```

It must prove:

1. site index is in the prototype's semantic pool;
2. instruction operand count equals descriptor expectation;
3. operation + fast-shape combination is legal;
4. stable callable exists in the formal semantic image;
5. authority category is legal for that callable;
6. native L1 site carries a valid native anchor;
7. anchor key maps to the same canonical operation in the current native surface catalog;
8. validation resolves the exact native `PrimitiveKey` represented by the anchor, including its typed `arm`; selector-level matching is insufficient;
9. callable/anchor owner, side, selector and typed arm agree;
10. malformed/forged site fails before execution.

Structural decoding alone is insufficient.

## 10. Stack validation

`TryRuntimeIntrinsic` uses edge-specific stack transfer:

```text
miss/taken:       pop 0,        push 0
hit/fallthrough:  pop operands, push 1
```

`RuntimeIntrinsic`:

```text
pop operands, push 1
```

## 11. Materialization

Primary owner:

```text
telos-core/src/artifact/semantic_materialize.rs
```

Materialize each portable site into `ExecutableRuntimeIntrinsicSite`.

Resolve stable callable identity through existing stable-identity helpers.

For first `ExactCallable` authority, no world cache is required.

For later current-world authorities, initialize cache empty; never deserialize a generation or ObjRef.

## 12. Native ABI compatibility

Add `runtime_intrinsic` to the native surface catalog fingerprint.

That fingerprint contributes to native executable compatibility, so stale artifacts compiled against different intrinsic mappings fail compatibility rather than executing a mismatched kernel.

## 13. Schema/ABI feature detection

Add:

```text
ExecutableImageV1::requires_executable_schema_v33()
```

true when any semantic pool has runtime intrinsic rows or any prototype contains either new opcode.

Ensure encoder selects V33/V19 for such images.

## 14. Source-free acceptance

An intrinsic optimization is incomplete until:

```text
source compile -> capture -> encode -> source unavailable -> decode
-> formal admission -> materialize -> same intrinsic execution
```

passes with identical result/errors and equivalent disassembly/site metadata.
