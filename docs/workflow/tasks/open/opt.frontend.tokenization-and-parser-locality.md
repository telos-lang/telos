---
ticket_code: T0048
---

# opt.frontend.tokenization-and-parser-locality — Reduce native and guest frontend token allocation and repeated lookahead

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-ast/src/parser.rs::bump and eat advance without cloning; lexer.rs::next still retains significant-token information.

**Remaining** Count remaining lookahead and token/AST scans separately from cursor advancement. Compare parser output and diagnostics on nested ambiguous forms and measure large/small inputs.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P1 | Evidence: remaining token/AST scans and relative compiler cost unmeasured | Dependencies: opt.compile.incremental-query-locality module product locality; opt.data.collections-text-and-iterator-allocation text. Ownership: telos-ast and packages/telos-parser.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

- telos-ast/src/parser.rs::Parser::new (~420) pretokenizes full source into Vec<Lexeme>, including owned Token payloads. advance (~579) clones every consumed token; eat invokes advance and discards result. peek().clone appears at payload parsing sites. Checkpoint restore (~466) can rewind cursor; replacing tokens with moved-out tombstones globally would break speculative parsing. parse_callable_type (~2491) clones atom into parameter although atom's range can be saved first and atom moved. parse() always expands trait derivations after parse.
- lexer.rs (~1556) clones last significant token; inspect whether only token category needed for newline/continuation state. Do not discard payload if lexer uses it.
- telos-modules/src/resolver.rs::load_parsed (~715) calls telos_ast::parse; workspace session has parsed source products. Audit repeated parse/derivation across discovery, interface extraction, semantic and codegen by source digest, not count grep sites as duplicate execution.
- packages/telos-parser/src/token.telos::TokenStore builds parallel List<Bool> logical trivia by iterating full tokens; all tokens retained physically for spans. grammar/expressions.telos::typeArgumentsAhead (~177–245) scans ahead balancing angle/paren/bracket/brace, including shift split and lambda-arrow exception. Repeated lookahead at same cursor or nested ambiguous angle chains can revisit suffixes. Need counters before asserting quadratic corpus behavior. The Rust frontend and guest parser are separate implementations; improvement to one not evidence for the other.

## Solution

Separate token kind/span access from owned literal materialization. Add skip/advance_cursor for punctuation and eat/expect paths that do not need token; preserve previous-end/EOF semantics. Refactor exact unnecessary AST clone (move atom after capture range). For owned lexical payloads use source span/borrowed slice or compact shared/interned payload in internal token representation, decode/allocate only at AST construction; preserve escaped strings, nested interpolation IDs, Unicode and error token spelling. If moving owned token after committed parse, ensure no active checkpoint can revisit it; simplest near-term keep immutable token buffer and avoid cloning on skip. Measure size and allocation before redesigning public Token/AST.

Add parser metrics for lexed bytes/tokens, payload clones, checkpoint restore, tokens revisited, maximum lookahead and AST/derivation allocations. Reuse cached parsed/derived products for exact source digest + parser/derivation producer + relevant options; keep source spans and source identity correct (same text in different modules may need separate provenance). opt.compile.incremental-query-locality owns semantic invalidation.

For guest parser, store immutable token navigation side data computed once (next/previous logical index, optional compact trivia bitset) while preserving exact physical indices. Use current TokenStore contract and existing direct List indexing. Memoize typeArgumentsAhead/other pure recognition result per cursor + mode/context flags + token generation when proven pure; precompute delimiter pairing where grammar permits and handle shift tokens, nested generics, comparisons, lambdas, newlines/trivia. Do not blindly pair angle tokens as delimiters; ambiguity depends on grammar. Bound lookahead/recovery work; cache negative only for exact unchanged token state and mode. Prefer targeted memo/lookahead index rather than full packrat parser with unbounded memory.

## Acceptance

- Native lexer/parser AST and error snapshot parity, span/offset/checkpoint restoration, interpolation IDs, malformed/recovery/fuzz/deep grammar tests. Skip consumes same cursor without cloning payload, exact atom move no extra deep subtree copy. Count parse calls per changed/unchanged module and derivation work.
- Guest parser full 102+ registered cases, compare token/spans/diagnostics/tree for nested angle vs shift/comparison/type lambda, trivia and recovery, source-denied. Measure 1k/10k/100k tokens and adversarial nested lookahead, count actual token visits and allocations, bounded memory.
- Profile compiler frontend and guest execution separately; no claim this dominates semantic analysis until measured. Retain normative grammar; no simplification of syntax just to improve performance.


## 2026-12-03 architecture verification

**Verdict: PARTIALLY CONFIRMED.**

The native parser still pretokenizes the full source and `Parser::advance` clones the current `Token` on every consumption. `eat` calls `advance` and discards the returned token, so punctuation/keyword consumption can clone owned token payload machinery even when the caller needs only cursor movement. Numerous `peek().clone()` payload sites remain. The lexer also retains a cloned `last_significant` token.

These are source-confirmed local copies. The broader claim that parsing/re-derivation repeats across compiler phases still needs execution tracing; resolver `load_parsed` already caches within its resolver context. Likewise, guest `typeArgumentsAhead` performs a forward balanced scan, but quadratic corpus behavior is not established without repeated-call/token-visit counters.

Implement the native no-result cursor advance separately from any token representation redesign. Instrument guest lookahead before memoizing it; grammar-sensitive angle/shift recognition must not be replaced with naive delimiter pairing.

See `../audits/2026-12-03-architecture-verification/compiler-architecture.md`.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.frontend.parser-consumption](../closed/opt.frontend.parser-consumption.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)
