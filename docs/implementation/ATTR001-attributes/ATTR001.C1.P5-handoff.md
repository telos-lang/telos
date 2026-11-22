---
id: ATTR001.C1.P5
kind: handoff
next_plan: ATTR001.C1.P7
---

# ATTR001.C1.P5 Handoff -> ATTR001.C1.P7

## Established Baseline & Invariants
- `ATTR001.C1.P5` is `DONE` / `COMPLETE` (`FOCUSED_TESTED`).
- `AttributeRepresentationLoweringSpec` (`telos-core/src/modules/semantic_lowering.rs`) is the canonical compiler-to-VM pending representation recipe, supporting both `FieldId` and `DataComponentId` and generic `RuntimeTypeRecipe::Template(_)` specializations.
- `RepresentationRuntimeRegistry` (`telos-core/src/vm/attribute.rs`) materializes representation descriptors lazily on first execution (`resolve_representation_execution`) and roots them in `vm/gc.rs`.
- `ClassObject` (`represented_instance_slots` / `represented_static_slots`) and `RuntimeDataDescriptor` (`represented_slots`) carry `Option<RuntimeRepresentationId>` per slot so unrepresented fields/components stay on the zero-overhead fast path.
- `StorageCell<P>` capabilities are scoped to the live or pending callback frame token, enforce `CellAccess::LoadOnly` vs `LoadStore` and exact `P`, and are unconditionally revoked on normal exit and unwind (`control.rs`, `vm/storage_cell.rs`).
- `DataObject` equality (`data_eq`), identity (`semantic_same` / `===`), hashing (`object_hash`), and component reads observe logical `T` via `drive_read_data_product_slot`, while `ProductLayout` stores physical `P` (`Float64`/`Bool`/`Symbol` scalars unboxed; `Int`/`List<T>`/`ObjRef` traced as `Value`).

## Bridge Required in `ATTR001.C1.P7`
- Ensure `telos-core/src/artifact/materialize.rs` invokes `install_class_storage_representations` / `install_data_storage_representations` (from restored `ModuleLoweringSemantics.attribute_representations` and `ExecutableImageV1`) so artifact-loaded modules install P5 representations identically to source compilation.
- Persist pending `AttributeRepresentationLoweringSpec` recipes (never `RuntimeRepresentationId` or `StorageCell`) in `SectionKind::Attributes` (`TAG_ATTRIBUTES = 9`).
