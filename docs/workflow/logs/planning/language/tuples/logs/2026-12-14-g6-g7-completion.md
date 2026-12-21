# Stable Tuples — G6 and G7 Implementation and Verification Log

- **Date:** 2026-12-14
- **Branch:** `feat/const-data`
- **Status:** `G6` + `G7` `IMPLEMENTED` / `FOCUSED_TESTED`

## Summary of Changes

### G6 — Semantic Cutover & Public `Pack` Reflection Retirement
- **Complete `Tuple` descriptor topology (`G6-S1`, Spec 21):**
  - Added `TupleElementDescriptor`, `TupleTailDescriptor`, and `TupleShapeDescriptor` and retired `PackElementDescriptor`, `PackTailDescriptor`, `PackShapeDescriptor`, and `TypeDescriptor.Pack` in [type_descriptor.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/reflect/type_descriptor.telos) and [reflect/.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/reflect/.telos).
  - Unified `descriptor_plan.rs`, `descriptor_materialize.rs`, `descriptor_project.rs`, `environment.rs` (`runtime_rest_capture_shape`), and `route_reflection.rs` around `DescriptorPlan::Tuple` / `RuntimePlan::Tuple` / `TupleShapePlan`.
- **Static `Tuple` backing & evaluation (`G6-S2`, Specs 19–20):**
  - Added `StaticTupleBackingId` / `StaticTupleBacking` and O(1) `intern_tuple_slice` in [store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs) and wired static tuple indexing/slicing in `telos-semantic/src/static_eval/machine.rs`.
- **Runtime rest capture & Universe migration (`G6-S3`–`G6-S4`):**
  - Migrated `derive_body_type` (`signature.rs`), `capture_*rest_pack*` (`dispatch.rs`), `Message`, `Selector`, `attribute`, `interception`, `ReflectionCache`, `Any::send`, `DynamicMethod::invoke`, and `packages/universe` consumers to `Tuple` / `Unit` (`ProductSeqView`).
  - Rebuilt `artifacts/universe.telosc` cleanly.

### G7 — Physical Carriers, Lazy Metadata Sequences, Intrinsics & Virtual Rest
- **`TupleSliceObject` & `BorrowedTupleView` (`G7-S1`, impl-spec 06):**
  - Added `TupleSliceObject` (`Object::TupleSlice`) in [tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/tuple.rs), keeping `TupleObject` compact.
  - Added `finish_tuple_slice` (`product/mod.rs`), O(1) `tuple_subscript_range` (`primitive/tuple.rs`), root-relative `TupleView` (`product/view.rs`), GC root tracing (`trace.rs`), exactness/equality parity (`exactness.rs`), and lazy runtime type reconstruction (`reify.rs`).
- **Lazy `MetadataTupleObject`, runtime intrinsics & virtual rest (`G7-S2`, impl-spec 06/07, Spec 42):**
  - Added `MetadataTupleObject` (`Object::MetadataTuple`) + `MetadataSequencePlans` (`descriptor_materialize.rs`) with eager plan reifiability validation, O(1) `.size`/`.positionalSize`/slice, 1-element materialization on `.at(_)`, and zero-reification `reconstruct_tuple_runtime_type`.
  - Added `TuplePositionalSize`, `TupleLabeledSize`, `TupleLabelAt` (`TupleValueImmediateInt`) to `telos-common`, `telos-compiler-artifact`, `telos-native-surface`, `telos-core/src/vm/runtime_intrinsic.rs`, and `primitive/tuple.rs`.
  - Added `try_elide_virtual_rest_count` in `vm/dispatch.rs` / `vm/send.rs` (`VM::virtual_rest_elisions` counter) for zero-allocation rest-window `.size`/`.positionalSize`/`.labeledSize` calls.

## Focused Verification
- `RUSTFLAGS='' cargo test -p telos-compiler-artifact`: passed (all 208 tests across unit + 7 integration suites).
- `RUSTFLAGS='' cargo test -p telos-common runtime_intrinsic`: passed (5/5).
- `RUSTFLAGS='' cargo test -p telos-core --lib typing::descriptor`: passed (36/36, including `every_reifiable_metadata_type_round_trips` and `closed_and_open_pack_descriptors_canonicalize_to_tuple_descriptors`).
- `RUSTFLAGS='' cargo test -p telos-core --lib primitive::tuple::tests`: passed (4/4, including `stable_tuple_g7_tuple_slice_root_view_gc_exactness_and_parity`).
- `RUSTFLAGS='' cargo test -p telos-core --lib vm::runtime_intrinsic`: passed.
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic tuple_slice`: passed (4/4, including `stable_tuple_g6_static_tuple_slicing_and_indexing`).
- `TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-core --test core stable_tuple_g6`: passed (`stable_tuple_g6_rest_capture_materializes_tuple_and_unit`).
- `TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-core --test core stable_tuple_g7`: passed (`stable_tuple_g7_tuple_fusion_lazy_metadata_and_virtual_rest_counters`, asserting `metadata_element_reifications == 0` for `descriptorCount`, `== 1` for `descriptorLast`, and `virtual_rest_elisions >= 1` for `RestConsumer.count`).
- `git diff --check`: clean.
