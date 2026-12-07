# Runtime Intrinsics Fast-Path — Certified Wrappers, Option Specialization, and Collection Indexing (RIF-004 / RIF-005 / RIF-006)

Date: 2026-12-07
Status: **STRUCTURAL_VERIFIED** (M6 cross-binary quiescent acceptance remains open)
Tickets: `RIF-004`, `RIF-005`, `RIF-006`, `RIF-008`, `RIF-010`

## Summary of Changes

1. **Certified source-wrapper intrinsics (`RIF-006`)**
   - Added execution-control policy gate (`RuntimeIntrinsicExecutionFlags::CERTIFIED_WRAPPER`, `VM::wrapper_elision_is_legal`) and `wrapper_policy_denials` counter so wrapper frame elision never suppresses active `ExecutionControl`.
   - Added executable schema `V38` (`PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper`, `RuntimeIntrinsicWrapperCertificateId`, `runtime_intrinsic_wrapper_certificates`), `AuthenticatedWrapperAuthority`, and Universe admission validation (17-mutation hostile matrix verified).
   - Wired `Bytes.size` certified wrapper lowering, capture, materialization, and source/source-free execution.

2. **Generic `Option` presence (`RIF-004`) & generic collection `.size` wrappers (`RIF-005`)**
   - Added `ignores_owner_specialization` to `RuntimeIntrinsicExecutionLaneContract`, `specialization_is_irrelevant_to_lane` in `telos-core/src/modules/semantic_lowering.rs`, and `InvokeSpecialized` preservation in `DeferredRuntimeIntrinsicFallbackKind::SelectedCall` (`telos-core/src/compiler/lib/expr.rs`).
   - Extended `runtime_intrinsic_wrapper_target` (`WRAPPER_SEMANTIC_NORMALIZATION_VERSION = 3`) and `normalize_forwarding_body` (`WRAPPER_COMPILER_NORMALIZATION_VERSION = 2`) to `List<T>.size`, `Array<T>.size`, `Vector<T, N>.size`, and `Slice<T>.size` (`Tuple.size` deferred because it resides in `impl<***Es> Tuple<***Es>`).

3. **Read-only collection indexing (`RIF-005`)**
   - Added `RuntimeIntrinsicOperation::{BytesRawAt, ListRawAt, ArrayRawAt, VectorRawAt, SliceRawAt}` and `RuntimeIntrinsicFastShape::{BytesObjectImmediateInt, ListObjectImmediateInt, ArrayObjectImmediateInt, VectorObjectImmediateInt, SliceObjectImmediateInt}` across `telos-common`, `telos-native-surface` (564 catalog records), `telos-compiler-artifact`, and `telos-core`.
   - Extracted `normalize_immediate_element_index` in `telos-core/src/primitive/index.rs` and shared canonical kernels between `primitive/{bytes,list,array,vector,slice}.rs` and `vm/runtime_intrinsic.rs`.

## Verification

- `RUSTFLAGS='' cargo test -p telos-common --lib runtime_intrinsic`: 5 passed
- `RUSTFLAGS='' cargo test -p telos-native-surface --lib`: 5 passed
- `RUSTFLAGS='' cargo test -p telos-compiler-artifact --test executable_image_codec_test`: 53 passed
- `RUSTFLAGS='' cargo test -p telos-core --lib runtime_intrinsic`: 20 passed
- `RUSTFLAGS='' cargo test -p telos-core --lib certified_wrapper_formal_admission_rejects_all_hostile_mutations`: 1 passed
- `RUSTFLAGS='' cargo test -p telos-core --lib canonical_universe_lowers_collection_indexing_intrinsics`: 1 passed
- `RUSTFLAGS='' cargo test -p telos-core --test core --features runtime-counters rif_00`: 6 passed
- `RUSTFLAGS='' cargo test -p telos-core --test core compiler_runtime_intrinsic_m6`: 16 passed
- `./target/release/archon test --toolchain .telos/rif-m6-toolchain --manifest-path benchmarks/vm/rif-layout-control/Archon.toml --lib --offline --filter genericDispatchControlParity`: 1 passed
- `./target/release/archon test --toolchain .telos/rif-m6-toolchain --manifest-path examples/ecom/Archon.toml --lib --offline`: 84 passed
- `RUSTFLAGS='' cargo run --release -p telos-core --example rif_m6_bench` (same-binary, 2 warmups + 9 alternating samples, `ns/iteration`):
  - `immediate(_)`: RIF `767.37 [764.51,781.06]` vs generic `1368.13 [1356.79,1626.72]` (`1.783x`)
  - `mixed(_)`: RIF `2016.94 [1939.62,2052.44]` vs generic `2318.92 [2253.54,2354.42]` (`1.150x`)
  - `generic(_)`: RIF `1306.84 [1289.38,1470.46]` vs generic `1307.27 [1287.07,1327.38]` (`1.000x`)

## Pending Gates

- Formal 4-arm `benchmarks/vm/rif-m6-layout.py` cross-binary acceptance requires a quiescent host (`load1 <= 0.5`) and matching `packages/` source trees across all four arms.
- `RIF-011`, `RIF-012`, `RIF-014` remain gated on `RTO-008`.
- `RIF-016` release-mode guard removal remains gated on a source-free bytecode stack-type CFG verifier.
