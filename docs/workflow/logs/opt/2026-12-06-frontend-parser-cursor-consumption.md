# Native parser — consume discarded tokens without cloning

Date: 2026-12-06  
Subplan/task: [opt.frontend.parser-cursor-consume-without-token-clone](../../tasks/closed/opt.frontend.parser-cursor-consume-without-token-clone.md), [opt.frontend.parser-consumption](../../tasks/closed/opt.frontend.parser-consumption.md)  
Status: STRUCTURAL_VERIFIED  
Source: `feat/const-data` at `7c441349ce9c4c81d30d71b4e1709cce09626744` plus uncommitted worktree changes; detailed rank evidence is [rank 8](../evidence/post-weave/rank-08-opt.frontend.parser-consumption.md).

## Problem and baseline

The parser cloned the current token at discard-only cursor advances. The rank record reports 254 such `.advance()` call sites, plus token clones in identifier and integer-radix parsing.

## Implemented change

Added a cursor-only `bump()` that preserves the existing EOF saturation and span update, migrated discard sites, and changed identifier/radix parsing to inspect tokens by reference. Callers that need an owned token keep `advance()`.

## Verification

Command: `RUSTFLAGS='' cargo test -p telos-ast`  
Recorded result: 75/75 unit tests passed and 441/443 integration tests passed. The two failures recorded as pre-existing are `parser::data_tuple_shape_accepts_a_defaulted_value_property_body` and `parser::record_row_type_tail_requires_explicit_double_asterisk`. No parser throughput measurement is claimed.

| Metric (unit) | Before | After | Delta | Evidence |
|---|---:|---:|---:|---|
| Discard-only `.advance()` sites | 254 | 0 | -254 | rank 8 source summary |
| Release parser throughput | N/A | N/A | N/A | no matched parser benchmark recorded |

## Remaining risks and follow-up

The two integration failures remain documented as unrelated baseline failures. Broader frontend scanning and AST locality remain open under opt.frontend.tokenization-and-parser-locality.
