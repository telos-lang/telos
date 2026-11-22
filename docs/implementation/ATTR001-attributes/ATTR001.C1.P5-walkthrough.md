---
id: ATTR001.C1.P5
kind: walkthrough
status: DONE
completion: COMPLETE
verification: FOCUSED_TESTED
---

# ATTR001.C1.P5 Walkthrough — Physical `StorageRepresentation<T>`, `StorageCell<P>`, Logical Observation & GC

## Summary of Changes
1. **Generic storage ambient scope & physical type projection (INC-03):**
   - `AttributeWitnessAmbientScope` (`Callable` | `Storage`) in `telos-core/src/modules/semantic_lowering.rs` preserves `RuntimeTypeRecipe::Template(_)` physical types for generic classes/data while failing closed for closed storage.
2. **Scoped `StorageCell<P>` & `RepresentationRuntimeRegistry`:**
   - Added `revoked: bool` to `NativeStorageCell` (`telos-core/src/heap/storage_cell.rs`) and enforced revocation in `telos-core/src/vm/storage_cell.rs` and `telos-core/src/vm/mod.rs`.
   - Updated `mint_storage_cell` to accept either a live frame token or the exact pending callback frame `(self.frames.len(), self.next_frame_generation)`, resolved `StorageCell` via `self.attribute_frame_class(UniverseKey::StorageCell)` (instead of `resolve_builtin_class_name`), and updated `declared_field_layout` to resolve `FieldId` owners directly from `typing_registry.declaration_identity` / `module_registry` + `classes` without requiring an ambient `StableIdentityContext`.
   - Added `RuntimeRepresentationId`, `InstalledStorageRepresentation` (with lazy `Option<Value>` descriptor materialization so `data`/`class` declarations can precede `data`/`impl` of their representation attribute in module order), and `RepresentationRuntimeRegistry` in `telos-core/src/vm/attribute.rs`, traced in `telos-core/src/vm/gc.rs`.
3. **Class & Data storage mediation + P-derived layouts + logical observation:**
   - Added `represented_instance_slots` / `represented_static_slots` on `ClassObject` (`telos-core/src/heap/class.rs`) and `represented_slots` on `RuntimeDataDescriptor` (`telos-core/src/data.rs`), with idempotent `install_class_storage_representations` so `FinalizeClass` does not clobber initialized static slots.
   - Added `RepresentationInitTarget` and `ControlPhase::{RepresentationInitialize, RepresentationRead, RepresentationWrite, RepresentedDataBuild}` in `telos-core/src/vm/control.rs` with full GC root tracing and unconditional cell revocation on normal and unwound exits.
   - Wired `Class`/`FinalizeClass`, `GetField`/`GetFieldChecked`/`SetField`, `ConstructData`/`GetDataComponent`/`GetDataProductSlot`, and `D::Data` through `vm/attribute.rs`, `vm/data.rs`, `vm/dispatch.rs`, and `modules/static_constant.rs`.
   - Converted `VM::semantic_same` (`===`) to `VmDriveResult<bool>` and routed `object_hash`, `data_eq`, and `DataObject` `semantic_same` through `drive_read_data_product_slot`.
   - Lifted `AttributeRepresentationLoweringUnimplemented` in `telos-core/src/compiler/lib/class_decl.rs`.
4. **End-to-end verification (`telos-core/tests/core/modules/attribute_representation.rs`):**
   - Verified represented instance, static, and inherited fields; generic `Vault<T>` with `Physical = List<T>` across `vm.force_gc()`; `Data` logical `==`, `!=`, `===`, `object_hash`, pattern matching, physical `ProductSlotRepr::Float64` (unboxed non-ref) vs `ProductSlotRepr::Value` (`List<String>` across forced GC), declaration order independence (`EarlyBox` before `LateCode`), `LoadOnly` rejection in read, and cell revocation after normal exit and `throw` unwind.

## Focused Verification Performed
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_attribute_representation -- --test-threads=1 --nocapture`: 5 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --lib "storage_cell::tests" -- --nocapture`: 3 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --lib "physical_slot_repr_tests" -- --nocapture`: 9 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --lib "attribute_physical_type_tests" -- --nocapture`: 4 passed; 0 failed.
