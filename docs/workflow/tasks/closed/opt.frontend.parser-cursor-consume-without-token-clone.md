---
ticket_code: T0059
---

# opt.frontend.parser-cursor-consume-without-token-clone — Consume discarded parser tokens without cloning

Priority: P2 | State: CLOSED / STRUCTURAL_VERIFIED — [achieved log](../../logs/opt/2026-12-06-frontend-parser-cursor-consumption.md), [rank 8 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-08-opt.frontend.parser-consumption.md); two unrelated parser baseline failures are documented there | Parent: [opt.frontend.tokenization-and-parser-locality](../open/opt.frontend.tokenization-and-parser-locality.md)

Dependencies: opt.runtime.observability-and-performance-qualification for clone attribution; profile before implementation.

## Problem and source evidence

Parser consumers clone the current token even when they only need to move the cursor.

`telos-ast/src/parser.rs`: `Parser::advance` clones; `eat` calls it and discards the result.

This ticket isolates a finding from the parent's PARTIALLY CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Add a cursor-only consume operation for discard sites and retain owned `advance` where callers need the token. Centralize cursor/span advancement so both operations follow the same rules.

## Invariants

Preserve EOF, source spans, error recovery, checkpoint/restore and lookahead behavior.

## Acceptance criteria

Compare ASTs and diagnostics on valid and malformed input, exercise nested checkpoints and EOF, and count payload clones on identifier/string-heavy input.

## Non-goals

No token representation, lexer, grammar or guest parser redesign.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.frontend.parser-consumption](opt.frontend.parser-consumption.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
