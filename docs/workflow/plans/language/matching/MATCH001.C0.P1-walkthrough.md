# MATCH001.C0.P1 Walkthrough — Selector Algebra & Root Table

- **Crate:** `telos-common` (`telos-common/src/selector.rs`)
- **Completed:**
  - Added `SelectorBasePattern { Named, Subscript, Any }` and `SelectorKindPattern::Any`; switched `SelectorPattern.base` to `SelectorBasePattern`.
  - Added `everything()`, `wildcard_named()`, `as_exact_selector()`, `is_subset_of()`, `universal_kind_mask()`, `covers_all_selectors()`, and `witness_for_kind_bit()`.
  - Fixed `intersection()`, `try_decode_pattern()` (retired `#name=...`), `SelectorDomain::intersects`, `is_exact_selector_syntax`, and `rebase_selector_pattern`.
  - Moved `RESERVED_ROOT_SELECTOR_ENCODINGS` and `is_reserved_any_root_selector` into `telos-common`.
- **Verification:** `cargo test -p telos-common` passed (exit 0).
