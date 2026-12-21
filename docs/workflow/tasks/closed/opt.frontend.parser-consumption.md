---
ticket_code: T0109
---

# opt.frontend.parser-consumption — Eliminate discarded native parser token clones

Priority: **P2 measure first**  
State: **CLOSED / FOCUSED_TESTED — [rank 8 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-08-opt.frontend.parser-consumption.md); two unrelated parser baseline failures remain recorded there**\
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.frontend.parser-cursor-consume-without-token-clone](opt.frontend.parser-cursor-consume-without-token-clone.md)
- [opt.frontend.tokenization-and-parser-locality](../open/opt.frontend.tokenization-and-parser-locality.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Parser::advance clones token, eat/expect discard it; peek().clone + advance can clone payload twice. Punctuation clones may be cheap, so measure.

## Source anchors

`telos-ast/src/parser.rs::advance/eat/expect`; `lexer.rs last_significant`; `parser checkpoint/restore`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Introduce bump/consume_without_value maintaining prev_end and EOF sentinel, use for discard sites and after owned peek payload extraction. Keep advance returning owned token where necessary, don't move out of rewindable token storage. Audit lexer significant token state separately; do not conflate guest parser with Rust frontend.

## Invariants and acceptance

Parser AST/spans/errors and checkpoint restore parity including EOF, nested generic speculation and recovery; count clone payload bytes and release parser time before/after.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Native cursor migration

Inspect [parser.rs](../../../../telos-ast/src/parser.rs) and actual token payload ownership. Add a private cursor bump that updates prev_end and cursor exactly as advance, including EOF sentinel, without cloning token. Keep owned advance for callers that use token; change eat/expect and discard-only paths individually. When a caller clones peek to extract payload, use bump after extraction rather than another full clone. Do not move tokens out of rewindable storage. Review checkpoints restore both cursor and previous-end, error recovery and trivia handling; separate lexer last-significant-token change into a measured follow-up. Guest Telos parser package is not the native compiler frontend.

Test token stream and AST/span equality, invalid syntax diagnostics, empty/EOF, speculative generic syntax and rollback. Use token-clone count AND heap payload bytes; punctuation clone can be trivial. Measure native parser stage in cold/one-changed-module workloads, not whole build speed inferred from microbench. If no material improvement, keep minimal clean cursor change or defer.
