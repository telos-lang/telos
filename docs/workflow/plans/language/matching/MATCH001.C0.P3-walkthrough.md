# MATCH001.C0.P3 Walkthrough — Diagnostics, Compile Bridge & `SelectorPattern` Fix

- **Crates:** `telos-semantic`, `telos-lsp`, `telos-core`, `telos-compiler-artifact`, `telos-modules`
- **Completed:**
  - Cut over diagnostic codes in `telos-semantic/src/diagnostic.rs` to the 30-code spec set (retaining legacy `from_stable_code` aliases) and downgraded all 9 `DiagnosticCode::MatchUnreachableArm` emit sites from `error_in` to `warning_in`.
  - Wired `error.code()` in `telos-lsp/src/diagnostics.rs`.
  - Fixed `TryGetTupleLabel` in `vm/dispatch.rs` and updated `RuntimeSelectorPattern` / `SelectorPattern#base` for `Any`.
  - Bridged all exhaustive `Expr`, `Pattern`, `SelectorBasePattern`, and `Tuple` matches across `telos-semantic`, `telos-lsp`, and `telos-core` (workspace check green).
  - Fixed `register_data_from_spec` in `telos-core/src/vm/data.rs` to reuse primordial `selector_pattern_class` so `SelectorPattern.call(_)` and `SelectorPattern.from(_)` stay attached.
  - Migrated `symbol_selector.rs` retired `Selector(#...)` calls to `Selector.parse(...)`.
- **Verification:**
  - `cargo check --workspace --all-targets`: exit 0 (0 errors).
  - `cargo test -p telos-core --lib native::install`: 3 passed, 0 failed.
  - `cargo test -p telos-core --test core symbol_selector`: 7 passed, 0 failed.
