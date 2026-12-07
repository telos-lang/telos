# Runtime strings — borrow primitive operands

Date: 2026-12-06  
Subplan/task: [opt.data.borrowed-string-primitive-access](../../tasks/closed/opt.data.borrowed-string-primitive-access.md)  
Status: STRUCTURAL_VERIFIED  
Source: `feat/const-data` at `7c441349ce9c4c81d30d71b4e1709cce09626744` plus uncommitted worktree changes; detailed rank evidence is [rank 4](../evidence/post-weave/rank-04-opt.data.borrowed-string-primitive-access.md).

## Problem and baseline

Read-only string primitives owned cloned input strings, and `rawJoin` copied the list before processing it. The rank record identifies 16 former `expect_string` call sites and the list copy. No separate release timing or input-byte counter was captured.

## Implemented change

Added borrowed `expect_str(&Heap, &Value) -> &str` access and migrated the read-only string, bytes, system, and time primitives. `rawJoin` now reads a borrowed list slice and borrowed strings, allocates one result buffer, then creates the guest string. The implementation preserves guest allocation after input reads.

## Verification

Command: `RUSTFLAGS='' cargo test -p telos-core --test core language::strings_text_model`  
Recorded result: 4 passed; 4 unrelated baseline failures are listed in rank 4 (`string_builder_and_writer`, `string_index_and_counts`, `parsing_and_formatting`, and `search_trim_strip`). This is structural evidence, not a throughput claim.

| Metric (unit) | Before | After | Delta | Evidence |
|---|---:|---:|---:|---|
| Owned read-only operand copies | present at 16 migrated call sites | borrowed inputs | removed at migrated sites | rank 4 source summary |
| `rawJoin` list clones | one `.to_vec()` | zero | -1 per call | rank 4 source summary |
| Release throughput | N/A | N/A | N/A | no matched string benchmark recorded |

## Remaining risks and follow-up

The four package baseline failures remain unrelated as classified in the rank evidence. No release timing or allocation-byte result is claimed. Broader collection and iterator costs remain under opt.data.collections-text-and-iterator-allocation.
