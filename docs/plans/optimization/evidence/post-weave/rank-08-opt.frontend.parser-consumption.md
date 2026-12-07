# Rank 8 — opt.frontend.parser-consumption / opt.frontend.parser-cursor-consume-without-token-clone: Eliminate Discarded Parser Token Clones

- **Tickets:** [opt.frontend.parser-consumption](../../../../workflow/tasks/closed/opt.frontend.parser-consumption.md), [opt.frontend.parser-cursor-consume-without-token-clone](../../../../workflow/tasks/closed/opt.frontend.parser-cursor-consume-without-token-clone.md)
- **Status:** Implemented & Verified

## What Changed

- [telos-ast/src/parser.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-ast/src/parser.rs#L577-L615):
  - Added `#[inline] fn bump(&mut self)` updating `self.prev_end` and `self.pos` with identical `Token::Eof` saturation.
  - Migrated `eat`, `expect`, `eat_less`, `eat_greater`, `skip_newlines`, `eat_contextual_word`, and all **254** discard `.advance()` call sites to `bump()`.
  - Updated `expect_identifier` and `Token::Int` radix parsing in `parse_member_argument` to match `self.peek()` by reference instead of cloning the full `Token` enum and `digits: String`.

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-ast
```
Result: **75/75** unit tests passed; **441/443** integration tests passed (2 pre-existing baseline failures: `parser::data_tuple_shape_accepts_a_defaulted_value_property_body` and `parser::record_row_type_tail_requires_explicit_double_asterisk`).
