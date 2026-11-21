# ATTR001.C1.P4.2 — Handoff

Start from the registration catalog commit on `feat-attributes`. The
[checkpoint](CHECKPOINT.md) records Slice 3 ownership and later approvals.

The catalog reader is `VM::attribute_registrations` in
`telos-core/src/modules/initialize.rs`. It reads the existing module-owned,
GC-traced storage after publication. The Telos projection lives in
`telos-core/src/primitive/module.rs`. P7 must persist the module registration
recipes, then run them through the same publication path. Keep exact
`AttributeApplicationId` and `CallableId` in the runtime records.

Re-run `cargo test -p telos-core --test core attribute_registration_catalog_only_exposes_successfully_initialized_modules`
after changing publication or target metadata. For guest queries, pass the
module namespace to a function with a `Module`-typed parameter so the checker
uses runtime module reflection.
