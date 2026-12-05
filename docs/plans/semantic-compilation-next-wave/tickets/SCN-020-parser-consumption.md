# SCN-020 — Eliminate discarded native parser token clones

Priority: **P2 measure first**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-026-parser-cursor-consume-without-token-clone](../../optimization/tickets/OPT-026-parser-cursor-consume-without-token-clone.md)
- [OPT-015-frontend-tokenization-and-parser-locality](../../optimization/tickets/OPT-015-frontend-tokenization-and-parser-locality.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Parser::advance clones token, eat/expect discard it; peek().clone + advance can clone payload twice. Punctuation clones may be cheap, so measure.

## Source anchors

`telos-ast/src/parser.rs::advance/eat/expect`; `lexer.rs last_significant`; `parser checkpoint/restore`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Introduce bump/consume_without_value maintaining prev_end and EOF sentinel, use for discard sites and after owned peek payload extraction. Keep advance returning owned token where necessary, don't move out of rewindable token storage. Audit lexer significant token state separately; do not conflate guest parser with Rust frontend.

## Invariants and acceptance

Parser AST/spans/errors and checkpoint restore parity including EOF, nested generic speculation and recovery; count clone payload bytes and release parser time before/after.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
