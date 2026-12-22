---
ticket_code: T0231
---

# lang.pattern-matching-closure — Complete pattern matching across semantic and executable paths

State: **OPEN**

## Scope and evidence

Type-test and nominal product pattern paths exist in parsing, semantic analysis and lowering. The recorded checkpoint plan still requires a complete parity audit.

## Remaining work

- Reconcile C1–C3 with current syntax and the ratified Sequence, Record and Map contracts. Track only remaining domain and rest-pattern differences.
- Complete C4–C5 artifact, incremental, tooling and performance gates with exact pattern identity and failure behavior.

## Planning and implementation records

- [Plan workspace](../../plans/language/matching/README.md)
- [Recorded status](../../plans/language/matching/STATUS.md)
- [Local work sequence](../../plans/language/matching/checkpoints/README.md)

## Source and program anchors

- [telos-ast/src/parser.rs](../../../../telos-ast/src/parser.rs)
- [telos-semantic/src/match_semantics.rs](../../../../telos-semantic/src/match_semantics.rs)
- [telos-core/src/compiler/lib/patterns.rs](../../../../telos-core/src/compiler/lib/patterns.rs)

The linked records retain their original verification scope. This registration did not run builds or tests. Local checkpoint IDs continue to identify steps within the plan.
