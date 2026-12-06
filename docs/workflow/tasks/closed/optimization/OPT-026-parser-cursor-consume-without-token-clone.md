# OPT-026: Consume discarded parser tokens without cloning

Priority: P2 | State: CLOSED / STRUCTURAL_VERIFIED — [achieved log](../../../../plans/optimization/logs/2026-12-06-frontend-parser-cursor-consumption.md), [rank 8 evidence](../../../../plans/optimization/evidence/post-weave/rank-08-SCN-020.md); two unrelated parser baseline failures are documented there | Parent: [OPT-015](../../open/optimization/OPT-015-frontend-tokenization-and-parser-locality.md)

Dependencies: OPT-010 for clone attribution; profile before implementation.

## Problem and source evidence

Parser consumers clone the current token even when they only need to move the cursor.

`telos-ast/src/parser.rs`: `Parser::advance` clones; `eat` calls it and discards the result.

This ticket isolates a finding from the parent's PARTIALLY CONFIRMED audit verdict. See the [live-tree verification matrix](../../../../plans/optimization/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Add a cursor-only consume operation for discard sites and retain owned `advance` where callers need the token. Centralize cursor/span advancement so both operations follow the same rules.

## Invariants

Preserve EOF, source spans, error recovery, checkpoint/restore and lookahead behavior.

## Acceptance criteria

Compare ASTs and diagnostics on valid and malformed input, exercise nested checkpoints and EOF, and count payload clones on identifier/string-heavy input.

## Non-goals

No token representation, lexer, grammar or guest parser redesign.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../../../plans/semantic-compilation-next-wave/README.md) owns the concrete residual execution slices: [SCN-020](../semantic-compilation-next-wave/SCN-020-parser-consumption.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
