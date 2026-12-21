# Refutable for lanes — implementation requirements

Status: user-approved target for staged semantic source. Production compiler implementation pending. Baseline feat/const-data commit 19f7784b3f650fe7267669bc68e5aebf779dbc4f.

## Contract

```text
for-lane := ["let"] pattern ["at" identifier] "in" iterable-expression
for-statement := "for" for-lane ("," for-lane)* loop-body
```

Each lane's modifier is independent. Ordinary patterns require matching; mismatch raises as before. Refutable patterns skip a complete lockstep row on mismatch. Evaluate iterable sources and obtain cursors once, in source order. Each iteration advances every lane exactly once, validates strict zip exhaustion, then matches patterns. A mismatch of a required lane remains an error, even if another refutable lane fails (proposal decision: do not let filtering suppress a required assertion). The matcher is pure with respect to user-visible binding publication; staging is committed only after every pattern succeeds. Ordinals count source rows, including skipped rows, not accepted rows. A refutable failure is neither exhaustion nor break; do not execute body or publish partial bindings. Body continue and break retain existing meanings. Preserve fresh captures for successful iterations. Empty, all nonmatching and mixed inputs all terminate normally after cursor exhaustion. Explicit return behavior, errors in cursor.next, and strict zip length mismatch are unchanged.

## Exact implementation sites

| Layer | Work |
|---|---|
| telos-ast/src/ast.rs | Add lane-local match mode to ForLane; default ordinary lane for compatibility, preserve source span. Update all constructors, visitors, AST export/serialization and parser model consumers. |
| telos-ast/src/parser.rs::parse_for | Consume optional Token::Let immediately before each lane pattern. Keep in mandatory; no equals spelling. Add parser tests for qualified, bare, nested and parallel patterns, at ordinals, malformed syntax. |
| telos-semantic/src/checker/statement.rs | Resolve patterns as today against canonical element types. Add skip backedge from pre-body flow (no committed pattern bindings, no effects of body), including exact static iteration treatment. Preserve impossible-pattern policy unless separately revised; refutable pattern is not a proof of totality. Carry mode into PatternSiteResolution/ForLane semantic product as needed. |
| telos-core/src/compiler/lib/loops.rs::compile_for | A refutable single-name lane must use the generalized path or equivalent proven fast path. Generalized path emits mode-specific failure branches. Do not use a shared required-failure trap for all lanes. |
| telos-core/src/compiler/lib/loops.rs::compile_canonical_for_lanes | Stage per-lane outcomes; check required failures even when a refutable lane fails, then branch to skip or commit. Skip releases staged scratch/value roots safely, advances ordinal exactly once, jumps to next cursor pull; do not close nonexistent visible captures or execute body-scope cleanup for a body never entered. Preserve strict zip before pattern matching. |
| telos-core/src/compiler/lib/patterns.rs | Reuse executable pattern matching, IsVariant, GetVariantPayload and staged bindings. No new VM opcodes expected. |
| Static evaluation / lowering bridge | Audit every ForStatement / ForLane consumer, static evaluator, artifact schema and tooling (LSP, parser package, formatter) for explicit mode propagation. Static loop behavior must agree or emit a specific unsupported diagnostic; never silently execute unconditional semantics. |

Source evidence: parse_for currently calls parse_pattern directly; the runtime checker at statement.rs:485–543 publishes PatternSiteKind::ForLane; loops.rs:279–305 collects failure jumps and calls emit_pattern_mismatch_raise. Existing required-lane regression canonical_single_lane_preserves_pattern_and_ordinal_bindings and strict-zip tests in telos-core/tests/core/language/iteration.rs remain mandatory. Earlier LANG003 specification deliberately used required-match for unconditional for, so add explicit new mode rather than globally changing the mismatch branch.

## Qualification matrix

- [Some(10), None, Some(20)] yields 10,20; with at yields 0,2.
- No matches; empty source; nested tuple/variant; qualified and contextual variants; wildcard/name mode.
- Outer iterator Some(None) is a skipped item, outer None is exhaustion.
- Multiple lanes advance exactly once on skipped row; unequal lengths raise even after skips; required mismatch cannot be masked by refutable mismatch.
- Successful and skipped rows with continue, break, return, nested loops, captures, generator suspension and thrown cursor errors.
- Scratch lifetimes and GC roots after failed nested patterns and partially staged lanes; no stale values or upvalues.
- Flow: assignment only in matched body cannot become definitely assigned after a skipped row; fixed-point joins include skip edges.
- Static finite exact iteration, artifact lowering, parser package and LSP coverage.
- Existing unconditional variant mismatch must still raise. Run parser, semantic and runtime tests with pinned compatible Universe.

The staged semantic tests exercise mixed Analysis products and ordinal preservation. This file records the required production implementation; no production edits are authorized by this scoped migration.
