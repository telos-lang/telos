# Grammar and capability ledger

Status: fifth implementation checkpoint, 2026-11-30. All implementation
statuses are source-level only unless an actual runtime result is recorded.

| Area | Implementation status | Required follow-up |
| --- | --- | --- |
| Source coordinates | Nominal byte/token coordinates, spans | Run UTF-8/CRLF laws, source ownership |
| Physical tokens | Lossless physical tokens and logical-trivia projection; 14 Rust-derived token fixtures | Native comparisons, malformed-token and decoded payload parity |
| Numeric scanning | Basic radix, decimal, suffix, imaginary, leading dot, separators | Exact malformed spans, overflow/float normalization |
| Quoted literals | Raw ranges, scalar character validation, decoded text segments, absolute interpolation spans, nested lexical mode stack, margin/escape handling | Embedded expressions parsed in separate fragment arenas with rebased diagnostics; differential decoded-payload tests and nested multiline margin edge cases remain |
| Expressions | Pratt, postfix, generic applications, labeled calls/products, default markers, collections, trailing closures, membership/cast/type tests, try clauses, control | Reference precedence and relation edge cases, closure lookahead and labeled continuation, explicit typed collection heads; list expansion and map key-expression lanes implemented |
| Callable references | Typed selector slots/gaps and getter/method/setter/subscript/whole-family categories; lexical, bound, associated, hash-qualified syntax | Full receiver lookahead/adjacency, selector validation, latest method-source semantics |
| Types/static terms | Generic applications, named/labeled arguments, pack remainder/expansion, inference holes, record types, qualified projections, lambda, basic existential and exact-case forms | General static arguments/classifiers and exact-case slot edge cases; named/subscript member projections, signed/member-name arguments and literal-headed qualified static constructors implemented |
| Static definitions | Type-form/expression/block carriers with transactional speculative fallback | Elaborate static syntax and complete all classifier forms; test rollback laws |
| Patterns | Tuple/record/list/map entries, labeled slots, punning, variant family/gap, rest, qualified variant and alternatives | Exact per-context lane/rest validation, static map key restrictions, pattern key spans, grouping parity |
| Bindings | let, let mut, const, export wrapper, annotation/initializer | Remaining pattern edge cases; if-let, while-let and let-then implemented |
| Declaration metadata | Attributes, modifier tokens, generic binders, variance/expansion, relation-specific constraints, derivations | Modifier order and duplicate checks implemented; complete declaration-specific legality and classifier grammar |
| Nominal declarations | Dedicated class, trait, protocol, object nodes, supertype/requirements, member arena; ratified primary class header | Protocol tails and optional members implemented; object legality, primary-header construction rules, deriving placement and context-specific validation |
| Implementations | Inherent and conformance heads, trait conjunction, where constraints, members | Distinguish trait property requirements from illegal impl storage, delegation syntax, all associated member forms |
| Behavioral members | Side, method/getter/setter/subscript/initializer, result, parameter/default/rest lanes, attributes, body kind | Baseline lane/rest/duplicate-label validation implemented; bodyless/member context restrictions, setter lookahead parity |
| Data | Ordered header composition, neutral braced components, explicit variant payload kind, case-local and root behavior, visibility token | SignatureCandidate ambiguity (see below), unambiguous sum phase and variant-rest checks implemented; attached GADT behavior, ordered/record body legality and whole-body formation |
| Modules | Module attributes, typed relative paths, whole/selective imports, local exports, reexports, expose | Module dependency metadata, full path/selector legality, export duplicate checks |
| Recovery | EOF sentinel, explicit error nodes, member synchronization, depth limits; cursor/flags/arena/diagnostics checkpoint rollback | Systematic bounded recovery, precise expected-token sets, fuzz/no-stall laws |
| Typed storage | Five nominal ID categories, generic envelope, overloaded accessors, rollback counts, separate interpolation fragment identity | Execute; seal results and enforce arena ID ownership |
| Advanced architecture | Production grammar domains use generic module functions constrained by GrammarContext, a concrete session conformance, and nominal syntax IDs. Five isolated probes remain | Verify trait evidence/recursion, exact-case dispatch, associated outputs, const metadata, Families and GADTs; then migrate deliberately |
| Tests | 102 Testkit cases, including 33 expression and 14 lexical differential cases; bounded corpus runner | Semantic/runtime execution, normalized AST comparison beyond shared expression subset; 361-input deterministic recovery corpus written, not executed |
| Self-hosting | Library package established, not integrated | 259-file reference corpus classified; self-hosted execution blocked; canonical AST comparison and later compiler stages pending |

## Known unresolved data-head distinction

A parenthesized result-only declaration head can resemble a GADT variant or a
bodyless behavioral requirement. A nullary head with a result naming its owning
root can have the same issue. The current parser retains such heads as
\`DataBodyItem::SignatureCandidate\`, with a typed result and explicit payload
kind. Root-name matching observes source spelling only; it is not type resolution.
This is a provisional syntax representation, not a ratified disambiguation
algorithm. The authoritative sum specification requires declaration-head
classification without capitalization, variant lookup or speculative resolution.
Resolve that grammar distinction before claiming complete sum formation, including
GADT result-indexed variants with attached behavior.

No opaque declaration-body success path remains in the AST. Unclassified data
syntax remains a recovery category; it is not equivalent to successful grammar
coverage.

## Ratified vs implemented

The Rust parser may lag the ratified language. The fixture directories keep
reference-compatible examples separate from known deltas: attached sum behavior,
primary class headers and labeled closure parameters. Source syntax checks of
fixture files are evidence about Rust, not execution of the self-hosted parser.

## Modular ownership

The implementation has 11 grammar production modules behind a shared
\`ParserState\` and a 53-route typed \`GrammarContext\` contract. All 13 syntax
implementation modules use an acyclic source dependency graph. The parser
facade assembles the concrete session; grammar helpers do not introduce foreign
inherent implementations or directly access raw fields in another class.

The source-level layout checker validates relative module paths, test
registration, import-graph acyclicity and route correspondence. It does not
verify semantic module visibility, trait evidence, route selection or compiler
support for recursive constrained module functions.

Tests now live directly under \`tests/\`, including its module root.

## Checkpoint 5 additions

Logical newline projection, named/subscript accessor patterns, grouped and indexed reference receivers, single contextual relation chains, range endpoint starts, membership-chain rejection, parallel iteration lanes, explicit bracket heads, ellipsis, value-space type forms, grouped static values and bounded generic argument recursion are implemented at source level. Native tests remain blocked. The Rust expression and lexical oracle generators verify their independent expected side only. Full AST and decoded-payload parity are not established. The static shape audit checks qualified local case existence and explicit lane counts; two angle-ambiguous expressions were declined.
