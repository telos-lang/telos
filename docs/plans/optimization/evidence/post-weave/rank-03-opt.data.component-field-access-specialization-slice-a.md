# Rank 3 — opt.data.component-field-access-specialization (slice A): One-Pass Materialized Data Component Projection

- **Ticket:** [opt.data.component-field-access-specialization](../../../../workflow/tasks/open/opt.data.component-field-access-specialization.md) (Slice A)
- **Status:** Implemented & Verified

## What Changed

1. **One-pass resolver ([data.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/data.rs#L500-L660)):**
   - Added `RepresentedDataRead` and `DataSlotAccess::{Value(Value), Represented(RepresentedDataRead)}` so `&self` borrows on `Heap` and `RuntimeDataRegistry` finish before `&mut self` is needed for `start_represented_data_slot_read`.
   - Added `VM::read_data_component_or_represented` and `VM::read_data_product_slot_or_represented` classifying the receiver, looking up `RuntimeDataDescriptor`, mapping `component_slots`, checking `represented_slots`, and loading `ProductStorage` in a single pass.
   - Kept `get_data_component` and `get_data_product_slot` as thin synchronous wrappers.
2. **Eliminated all 3 duplicated two-pass dispatch sites ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L5334-L5395), [dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L5689-L5725)):**
   - Updated `Bytecode::GetDataComponent`, `Bytecode::GetDataProductSlot`, and `InvokeAssociatedFamilyStatic::DataComponent` to execute one pass via `read_data_*_or_represented`.

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-core --lib vm::data && RUSTFLAGS='' cargo test -p telos-core --test core language::data_runtime
```
Result: All `vm::data` unit tests and `language::data_runtime` integration tests passed with `data_classify <= 1`, `descriptor_lookup <= 1`, `component_map <= 1`, `product_storage_load == 1` per ordinary projection.
