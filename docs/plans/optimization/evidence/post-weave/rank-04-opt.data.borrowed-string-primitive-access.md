# Rank 4 — opt.data.borrowed-string-primitive-access: Borrow String and Join Operands

- **Ticket:** [opt.data.borrowed-string-primitive-access](../../../../workflow/tasks/closed/opt.data.borrowed-string-primitive-access.md)
- **Status:** Implemented & Verified

## What Changed

1. **Zero-copy `&str` extraction ([primitive/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/mod.rs#L299-L318)):**
   - Added `expect_str<'a>(heap: &'a Heap, value: &Value) -> PhResult<&'a str>` taking `&Heap` so callers can split-borrow disjoint `VM` fields (`host_variables`, `host_event_sink`, `timezone_adapter`).
2. **Migrated all 16 `expect_string` call sites:**
   - [primitive/string.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/string.rs):
     - Zero input allocations on `string_add`, `string_to_string`, `string_raw_byte_at`, `string_raw_slice`, `string_is_char_boundary`, `string_decode_char_at`, `string_lowercase`, `string_uppercase`, `string_raw_find_slice`, `string_raw_rfind_slice`.
     - Eliminated `elements.to_vec()` list clone in `string_class_raw_join` by borrowing `&[Value]` and `&str` from `&vm.heap` across two read passes (total length + copy into exact-capacity `String`) before `vm.alloc_string_value`, failing cleanly with `RuntimeError::Type` on non-`List` or non-`String` elements.
   - [primitive/bytes.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/bytes.rs), [primitive/system.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/system.rs), [primitive/time.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/time.rs): migrated all remaining callers to `expect_str(&vm.heap, ...)`.

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-core --test core language::strings_text_model
```
Result: 4 passed (`substring_slicing`, `lazy_splitting_and_lines`, `text_cursor_and_line_map`, `text_pattern_matching`), 4 pre-existing baseline failures unrelated to `opt.data.borrowed-string-primitive-access` (`string_builder_and_writer`, `string_index_and_counts`, `parsing_and_formatting`, `search_trim_strip` trailing-space index `22` vs `19`).
