---
id: ATTR001.C1.P3
kind: handoff
next_plan: ATTR001.C1.P5
---

# ATTR001.C1.P3 Handoff -> ATTR001.C1.P5

## Established Baseline & Invariants
- `ATTR001.C1.P0` and `ATTR001.C1.P3` are `DONE` (`FOCUSED_TESTED`).
- `artifacts/universe.telosc` builds and reloads cleanly with `MethodBodyV1::InheritedAlias` under `EXECUTABLE_SCHEMA_V14` / `PORTABLE_BYTECODE_ABI_V7`.
- `PrivilegedProtocol::PHASE_ORDER` lives canonically in `telos-semantic/src/attribute_staging.rs`.
- Inherited alias flattening in `telos-core/src/vm/attribute.rs` and `dispatch.rs` rejects cycles cleanly.
- Pre-existing Class D failures (`BuildFrozenArray` manifest count 143 vs 142 in `telos-compiler-artifact`; `complete_rest_forward_preserves_original_and_accepts_changed_shape` `original * 100` in `attribute_forwarding.rs`) are unrelated to P3 and must remain untouched until separately scheduled.

## Next Action (`ATTR001.C1.P5`)
1. Run P5 pre-G0 baseline (`represented_generic_physical_type_template_root_survives_projection`, `storage_cell::tests`, `physical_slot_repr_tests`).
2. Resolve INC-03 (generic `Physical = List<T>` parameter identity projection).
3. Implement `RepresentationRuntimeRegistry`, `ClassLayout` slot->representation tables, P5 `ControlPhase`s and `StorageCell` revocation, class field & `DataObject` gateways, logical equality/hashing/pattern/reflection isolation, and forced-GC verification.
4. Lift `AttributeRepresentationLoweringUnimplemented` only at P5 G6 after `CV-01..CV-28` pass.
