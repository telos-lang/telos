# Telos Pattern Matching — Language Semantics & Specification Plan

- **Status:** Audited specification planning blueprint (pre-ratification; not an implementation plan)
- **Authority alignment:** Audited against live `docs/spec/` (Telos NEXT), `docs/workflow/plans/language/matching/`, `telos-ast/src/parser.rs`, `telos-ast/src/ast.rs`, `telos-common/src/selector.rs`, and `telos-semantic/src/match_semantics.rs`
- **Scope:** Complete surface syntax, formal operational and static semantics, type/proof refinement, coverage/exhaustiveness algebra, selector routing for call interception, compiler-owned `matches` / `not matches` predicates, pattern-site contracts, diagnostic catalog, and specification amendment map.

---

## 1. Executive Summary & Settled Design Decisions

This specification completes Telos pattern matching as one unified, compiler-owned semantic capability across `match`, `if let`, `while let`, `for`, `let`/`const` declarations, and the binding-free `matches` / `not matches` binary predicate expressions.

> **Core rule:** Pattern matching consumes canonical Telos semantic identities (`VariantId`, `DataComponentId`, `VariantFieldId`, canonical `TypeId`, `Selector` / `SelectorPattern`, `FieldKey`, and compiler-owned scalar identity). It never dispatches through user-overridable `==`, `is`, `matches`, constructors, or getters.

### Ratified Design Choices

| # | Axis | Settled Rule |
|---|---|---|
| 1 | **Literals & Ranges** | Discrete exact literals (`Bool`, `Char`, exact unbounded `Int` incl. negative, non-interpolated `String`, `Symbol`, `Unit`, exact `Selector`) plus discrete `Int` and `Char` range patterns (`a..b`, `a..=b`, `..b`, `..=b`, `a..`). `Float` literals and `Float` ranges are excluded (use guards). No `Int`/`Float` cross-coercion. |
| 2 | **Nominal & Anonymous Products** | Proper `Pack` is retired (`TDR-0111`). Rest-free patterns are **closed/exact by default** across `Tuple`, `Record`, and nominal `data` products (relative to the viewer's projection surface). `...` discards unmatched visible entries on all three. `**rest` captures remaining keys on anonymous `Record`; `*pos`, `**lab`, `***all` capture remaining lanes on anonymous `Tuple`. |
| 3 | **Type-Test Patterns** | General positive postfix `pattern is T` plus prefix shorthand `is T` (desugars to `_ is T`). Shares the one certified membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`) for static proper `T` and runtime binding/path `t: TestOf<B>`. No `is not` in pattern position; no unparenthesized chaining `P is T is U`. |
| 4 | **`|` Precedence with `is`** | Top-level `|` in pattern position is always OR-pattern. `is` takes a non-union type form (`PatternTypeTarget`), so `is Int | is String` and `n is Int | Ok(n)` parse directly as OR-patterns; union targets parenthesize as `n is (Int | String)` and union callable returns as `f is (Int) -> (Int | String)`. |
| 5 | **OR Patterns** | Allowed at top level and nested in any refutable site (and in `let` when proven total). All syntactic alternatives must declare identical binding-name sets; differing binding types join via Telos semantic union (`T1 | T2`); branch proofs (GADT/exact-case/selector equalities) intersect across reachable alternatives. |
| 6 | **Match Guards** | Arm-level `pattern if condition => body` (`Bool` condition, truthiness banned). T1077 sound baseline exhaustiveness: statically proven `true` guards consume `space(P)`, statically proven `false` guards warn unreachable, runtime-dependent guards consume **no** residual space. Compiler-trusted predicates in `condition` (`is`, `matches`, `understands`, `TDR-0106` proof predicates) refine the arm body. |
| 7 | **Selector & SelectorPattern Matching** | Exact selector literals (`#name`, `#name=(_)`, `#render(_, debug)`, `#[_]`, `#[_]=(_)`, `#+(_)`, `#-`), named/subscript selector patterns (`#render(...)`, `#render(_, ...)`, `#render...`, `#name=`, `#[...]=`), and wildcard-base patterns (`#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_(_, ...)`, `#_...`, `#...`). Refines `Site::Sel` (exact equality or `S::Pick<P>` subset) and proves closed-surface exhaustiveness over `CallSite<S>` extension entries (excluding reserved `Any` base per `ROOT-PROXY-LOCAL`). |
| 8 | **`matches` / `not matches`** | Compiler-owned, non-chaining comparison-tier binary expressions (`x matches P`, `x not matches P`), outside the routed `Any` surface alongside `is`, `===`, and `understands`. Retires legacy chainable `RelationOp::Matches` operator-send while leaving ordinary `.matches(...)` method calls untouched. Strictly binding-free and guard-free; induces positive/negative flow refinement in `if`/`and`/`or`. |
| 9 | **Collections & Pattern Sites** | Sequence `[head, *tail]` / `[head, ...]` recognizes canonical `List`, `Array`, and `Vector` (never duck-typed), with `*tail` preserving the matched sequence owner family. `Map` patterns match `Map {}` as empty map (`size == 0`), `Map { ... }` as any map, and non-empty `Map {k: p, ...}` as required-key subset. `for P in xs` retains raise-on-mismatch; typed `let P = e` requires proven irrefutability. |

---

## 2. Unified Surface Syntax (Normative Grammar)

### 2.1 `match` Expression

```ebnf
MatchExpr       ::= "match" ScrutineeExpr "{" Newline* MatchArm* "}"
MatchArm        ::= Pattern MatchGuard? "=>" Newline* MatchArmBody (Newline | ";")*
MatchGuard      ::= "if" Expr
MatchArmBody    ::= LexicalBlock
                  | ThrowStmt
                  | ReturnStmt
                  | Expr
```

- `MatchGuard` is strictly arm-level. `P1 | P2 if cond => body` attaches `if cond` to the entire OR-pattern `(P1 | P2)`.
- `if` is a reserved keyword and cannot begin a pattern continuation, making `Pattern MatchGuard? "=>"` LL(1) unambiguous.
- `ScrutineeExpr` is parsed with trailing closures / bare braced record construction disabled (matching live `parse_expr_without_trailing_closures`), so `{` unambiguously opens the `match` arm list.

### 2.2 `matches` and `not matches` Expressions

```ebnf
MatchTestExpr   ::= ComparisonExpr "matches" Pattern
                  | ComparisonExpr "not" "matches" Pattern
```

- **Precedence:** Comparison/equality tier (same tier as `is`, `is not`, `in`, `not in`, `understands`), tighter than `and` / `or`, looser than arithmetic/postfix/call expressions.
- **Non-chaining:** `a matches P matches Q`, `a matches P is Bool`, `a < b matches P`, and `a matches P == true` are syntax errors (`matches.chained`); parenthesize as `(a matches P) == true`.
- **Negation spelling:** `x not matches P` mirrors `x not in xs`. `x matches not P` is rejected (`matches.negation-order`) with a hint to write `x not matches P` or `not (x matches P)`.
- **RHS parsing:** Parses under the full `Pattern` grammar (including top-level `|`, discrete ranges, `is T`, selectors, products, etc.) and terminates naturally before `and`, `or`, `then`, `else`, `)`, `]`, `}`, `,`, or statement end.
- **Control-header braced-block rule:** Inside a brace-delimited control header where trailing `{` opens the control body (`if ... {`, `while ... {`, `match ... {`, when `then` is absent), a `{` immediately following a `Path` or `Path<Args>` does **not** attach as a nominal braced product or `Map` pattern — mirroring Telos's existing `trailing_closures_enabled == false` rule for `RecordConstruction` expressions:
  - `if opt matches None { ... }` and `while state matches Idle { ... }` parse unambiguously (`{` opens the control body).
  - `if rec matches { a: 3, b: _ } { ... }` and `if rec matches {} { ... }` parse unambiguously (bare `{` starts the pattern atom itself; the second `{` opens the control body).
  - Named braced patterns in a brace-delimited control header must either be parenthesized (`if x matches (Account { id: 1, ... }) { ... }`, `if x matches (Map { #a: 1 }) { ... }`, `if x matches (State {}) { ... }`) or use `then` (`if x matches Account { id: 1, ... } then handle()`).
  - Outside brace-delimited control headers (`let ok = x matches Account { id: 1, ... }`, `match x { Account { id: 1, ... } => ... }`, function arguments, etc.), no parentheses are needed.
- **Ordinary method calls unaffected:** `obj.matches(arg)` remains ordinary method dispatch (`Selector::method("matches", [Positional])`).

### 2.3 Recursive `Pattern` Grammar

```ebnf
Pattern         ::= OrPattern

OrPattern       ::= TypeTestPattern ( "|" Newline* TypeTestPattern )*

TypeTestPattern ::= "is" PatternTypeTarget
                  | PatternAtom ( "is" PatternTypeTarget )?

(* Non-union proper type form, OR runtime binding/path of static type TestOf<B>.
   Inside delimiters `(...)`, `<...>`, `{...}`, full TypeForm (including `|`) is allowed. *)
PatternTypeTarget
                ::= CallableTypeNoUnion
CallableTypeNoUnion
                ::= PostfixType ( "->" Newline* CallableTypeNoUnion )?
                  | "(" CallableParamList? ")" "->" Newline* CallableTypeNoUnion

PatternAtom     ::= "_"                                   (* Wildcard *)
                  | RangeOrScalarPattern                  (* Discrete literals & Int/Char ranges *)
                  | SelectorOrSymbolPattern               (* #sym, #sel(...), #_=(_), #... *)
                  | ParenOrTuplePattern                   (* (), (P), (P,), two-lane Tuple *)
                  | RecordPattern                         (* {}, {a, b: P, [k]: P, ... / **rest} *)
                  | SequencePattern                       (* [], [a, b, *rest], [a, ...] *)
                  | MapPattern                            (* Map {}, Map {...}, Map {k: P} *)
                  | NamedOrVariantOrProductPattern        (* x, Ok(x), M.T<A>(x), Point {x, ...}, Case* *)

(* ---- Literals & Discrete Ranges ---- *)

RangeOrScalarPattern
                ::= BoolLiteral                           (* true | false *)
                  | PlainStringLiteral                    (* non-interpolated string only *)
                  | CharRangeOrLiteral
                  | IntRangeOrLiteral
                  | ".."  RangeUpperBound                 (* ..10, ..'z' *)
                  | "..=" RangeUpperBound                 (* ..=10, ..='z' *)

IntLiteralPat   ::= "-"? IntToken                         (* exact arbitrary-precision Int; no space after `-` required, no `--` *)
CharRangeOrLiteral
                ::= CharToken ( (".." | "..=") CharToken | ".." )?
IntRangeOrLiteral
                ::= IntLiteralPat ( (".." | "..=") IntLiteralPat | ".." )?
RangeUpperBound ::= CharToken | IntLiteralPat

(* ---- Symbols, Selectors & Selector Patterns (no whitespace after `#`) ---- *)

SelectorOrSymbolPattern
                ::= "#" ExactSelectorBody                 (* #name, #name=(_), #f(_, a), #[_], #[_]=(_), #+(_), #- *)
                  | "#" SelectorPatternBody               (* #f(...), #f(_, ..., a), #f..., #name=, #[...], #[...]=(_), #[...]= *)
                  | "#" WildcardBaseSelectorPattern       (* #_, #_=(_), #_=, #_(), #_(_), #_(...), #_(_, ...), #_..., #... *)

WildcardBaseSelectorPattern
                ::= "..."                                 (* #...             : any selector (named or subscript) *)
                  | "_" "..."                             (* #_...            : any named selector *)
                  | "_" "=" "(" "_" ")"                   (* #_=(_)           : any named setter *)
                  | "_" "="                               (* #_=              : any named getter or setter *)
                  | "_" "(" SelectorPatSlots? ")"         (* #_(), #_(_), #_(...), #_(_, ..., a) : any named method *)
                  | "_"                                   (* #_               : any named getter *)

SelectorPatSlots
                ::= SelectorSlotItem ( "," SelectorSlotItem )* ","?
SelectorSlotItem
                ::= "_" | Ident (":" "_")? | "..."        (* at most one `...`; positional `_` precedes labels *)

(* ---- Anonymous Tuples & Grouping (Strict Two-Lane Ordering) ---- *)

ParenOrTuplePattern
                ::= "(" ")"                               (* Unit / Tuple<> *)
                  | "(" Pattern ")"                       (* Grouping — NOT a 1-tuple *)
                  | "(" "..." ","? ")"                    (* Open any-tuple: matches any Tuple *)
                  | "(" "***" Pattern ","? ")"            (* Capture entire Tuple *)
                  | "(" TupleLaneBody ")"

TupleLaneBody   ::= PositionalEntry ","                                          (* 1-positional tuple: (a,) *)
                  | PositionalEntry "," PositionalLaneRest ( "," LabeledLane )? ","?
                  | PositionalEntry "," LabeledLane ","?
                  | "*" Pattern ( "," LabeledLane )? ","?
                  | "..." "," LabeledLane ","?                                   (* positional discard before labels *)
                  | LabeledLane ","?
                  | FixedPositionalPrefix "," "***" Pattern ","?
                  | FixedPositionalPrefix "," FixedLabeledPrefix "," "***" Pattern ","?
                  | FixedLabeledPrefix "," "***" Pattern ","?

PositionalLaneRest
                ::= PositionalEntry ( "," PositionalEntry )* ( "," PositionalRest )?
                  | PositionalRest
PositionalEntry ::= Pattern                               (* not LabeledEntry and not TupleRest *)
PositionalRest  ::= "*" Pattern | "..."

LabeledLane     ::= LabeledEntry ( "," LabeledEntry )* ( "," LabeledRest )?
                  | LabeledRest
LabeledEntry    ::= "_" ":" Ident                         (* Restricted pun: equivalent to `Ident: Ident` *)
                  | StaticTupleLabel ":" Pattern          (* label: P, #label: P, #"quoted": P *)
LabeledRest     ::= "**" Pattern | "..."

FixedPositionalPrefix
                ::= PositionalEntry ( "," PositionalEntry )*
FixedLabeledPrefix
                ::= LabeledEntry ( "," LabeledEntry )*

(* ---- Anonymous Records (Unordered, Closed by Default) ---- *)

RecordPattern   ::= "{" "}"                               (* Exact empty Record<> *)
                  | "{" RecordRest ","? "}"               (* `{...}` or `{**rest}` *)
                  | "{" RecordEntry ( "," RecordEntry )* ( "," RecordRest )? ","? "}"

RecordEntry     ::= RecordKey ":" Pattern
                  | Ident                                 (* Shorthand for `Ident: Ident` — always binds! *)
RecordRest      ::= "..."                                 (* Discard unmatched fields *)
                  | "**" Pattern                          (* Capture remaining fields as Record *)
RecordKey       ::= Ident | "#" Ident | "#" QuotedSym | QuotedSym | "[" ConstFieldKeyExpr "]"

(* ---- Recognized Sequences & Maps ---- *)

SequencePattern ::= "[" "]"
                  | "[" SeqRest ","? "]"                  (* `[...]` or `[*rest]` *)
                  | "[" Pattern ( "," Pattern )* ( "," SeqRest )? ","? "]"
SeqRest         ::= "*" Pattern | "..."

MapPattern      ::= "Map" "{" "}"                         (* Empty Map (size == 0) *)
                  | "Map" "{" "..." ","? "}"              (* Any Map *)
                  | "Map" "{" MapPatEntry ( "," MapPatEntry )* ( "," "..." )? ","? "}"
MapPatEntry     ::= MapStaticKey ":" Pattern
MapStaticKey    ::= "#" Ident | "#" QuotedSym | QuotedSym | PlainStringLiteral | IntLiteralPat | BoolLiteral

(* ---- Nominal Products & Sum Variants ---- *)

NamedOrVariantOrProductPattern
                ::= Path TypeArgs? "(" NominalOrVariantArgs? ")"
                  | Path TypeArgs? "{" NominalRecordBody? "}"   (* disabled at brace-delimited control header; see §2.2 *)
                  | Path TypeArgs? "::" Ident VariantSuffix?    (* e.g. Option<Int>::Some(x), Case* *)
                  | Ident "*"                                   (* Contextual whole variant family: Case* *)
                  | Ident                                       (* Contextual nullary variant OR binding; see §2.4 *)

VariantSuffix   ::= "*"
                  | "(" NominalOrVariantArgs? ")"

NominalOrVariantArgs
                ::= NominalOrVariantArg ( "," NominalOrVariantArg )* ","?
NominalOrVariantArg
                ::= "..."                                       (* nominal product lane discard OR single variant selector gap *)
                  | LabeledEntry
                  | Pattern

NominalRecordBody
                ::= "..." ","?
                  | NominalRecordEntry ( "," NominalRecordEntry )* ( "," "..." )? ","?
NominalRecordEntry
                ::= RecordKey ":" Pattern                       (* Static FieldKey only; visible projected components *)
                  | Ident                                       (* Shorthand `Ident: Ident` — always binds! *)
```

### 2.4 Grammar Disambiguation & Resolution Rules (Normative)

1. **`|` precedence with `is`:** `OrPattern` sits strictly above `TypeTestPattern`. `PatternTypeTarget` parses a non-union type (`CallableTypeNoUnion`), never consuming a bare top-level `|`. This retires the incomplete `pipe_starts_type_pattern_alternative` lookahead heuristic in `telos-ast`:
  - `is Int | is String`, `n is Int | Ok(n)`, `f is (Int) -> Int | g is (String) -> String`, and `x matches is Int | Some(_)` all parse cleanly as OR-patterns.
  - Union targets inside `is` parenthesize: `n is (Int | String)` and `f is (Int) -> (Int | String)`. Inside `<...>` and `{...}`, `|` remains union type (`xs is List<Int | String>`).
  - Writing `n is Int | String` or `is Int | String` triggers diagnostic `pattern.type-union-parens` suggesting `is (Int | String)` vs `is Int | is String`.
2. **No unparenthesized chained `is`:** `P is T is U` is a syntax error (`pattern.chained-type-test`). Because Telos has no surface `&` type-intersection operator (`TypeAnnotationExpr`), testing two proper types simultaneously uses either explicit grouping `(P is T) is U` (outer `is U` runs first, then inner `P is T`, refining to semantic intersection `Subject & U & T`) or a guard (`x is T if x is U`).
3. **No `is not` in patterns:** `is not T` and `P is not T` are syntax errors (`pattern.negated-type-test`). Use arm ordering, `P if x is not T => ...`, or `x is not T`.
4. **Grouping vs 1-tuple:** `()` is `Unit` (`Tuple<>`). `(P)` is always grouping (never a 1-tuple), enabling `(P1 | P2) is T` and `(P is T) is U`. `(P,)` is a 1-positional tuple; `(label: P)` is a 1-labeled tuple; `(...)` is the open any-tuple pattern.
5. **`..` (range) vs `...` (structural discard rest):** Distinct lexer tokens (`Token::DotDot` / `Token::DotDotEqual` vs `Token::DotDotDot`):
  - `[0..]` is a 1-element sequence whose single element matches `Int` range `0..`.
  - `[0, ...]` is a sequence of length `>= 1` starting with `0` and discarding trailing elements.
  - `[...]` matches any recognized sequence of length `>= 0`.
6. **No interpolated strings in patterns:** `"hello \(name)"` in pattern position is a syntax error (`pattern.interpolated-string`).
7. **Deterministic bare-identifier resolution (NO outer-variable equality):** A bare identifier `ident` (without `()`, `{}`, `::`, `*`) resolves in one fixed order:
  1. If the established scrutinee space determines a unique contextual nullary variant named `ident` → `Variant` singleton pattern.
  2. If multiple contextual nullary variants named `ident` apply ambiguously → compile error `pattern.ambiguous-variant` (require `Owner::Variant`).
  3. Otherwise:
    - In binding-allowed sites (`match`, `if let`, `while let`, `for`, `let`/`const`): introduces a fresh variable binding `Binding(ident)`.
    - In binding-free sites (`matches`, `not matches`): compile error `matches.binding-not-allowed` (suggest `_` or `Owner::Variant`).
  - Patterns **never** compare against outer runtime locals or `const` bindings by bare name. To compare against an existing variable or constant, use a guard (`x if x == limit`).
  - Record shorthand `{ name }` and Tuple pun `(_: name)` **always** introduce a variable binding `name` (never contextual nullary variants) and are therefore always rejected in `matches` / `not matches`.
8. **Product vs Variant classification:** Bare `Name(...)` and `Name { ... }` are parsed neutrally and classified by canonical declaration resolution into nominal `Product` vs `Variant` (never capitalization heuristics; ambiguous targets are compile errors).
9. **`#...`, `#name=`, `#[...]=`, and operator selectors:**
  - Binary operator selectors include their positional slot: `#+(_)`, `#==(_)`, `#!=(_)`, `#<=>(_)` (`SelectorKind::Method` with 1 positional slot). Unary operator selectors without arguments (`#-`, `#~`) denote `SelectorKind::Getter`.
  - `#...` is the universal selector pattern (`SelectorPattern.everything`), superseding `parse_standalone_symbol_punctuation`'s bare `#...` handling; a literal symbol whose text is `"..."` uses quoted symbol syntax `#"..."`.
  - `#name=` (`NamedAccessors`) and `#[...]=` (`AnySubscript`) are accepted uniformly in `#`-prefixed selector literals and patterns (aligning `parse_selector_spec_body` with `selectors.md` and retiring `#name=...`).

---

## 3. Core Operational & Semantic Foundation

### 3.1 Evaluation & Staging Contract

Every pattern site executes one shared conceptual judgment:

```text
attempt(P, v, σ) -> Match(stagedBindings, σ') | NoMatch(σ') | Abrupt(abrupt, σ')
```

1. **Single scrutinee evaluation (`I2`):** `match e { ... }`, `if let P = e`, `while let P = e`, and `e matches P` evaluate `e` **exactly once** to a snapshotted value `v` before testing any pattern.
2. **Top-to-bottom, left-to-right ordering (`I3`):**
  - `match` attempts arms `1..n` in source order; the first arm whose pattern matches and whose guard (if present) evaluates to `true` wins.
  - `P1 | P2` attempts `P1`, then `P2` only if `P1` fails.
  - Within products, tuples, records, sequences, and maps, sub-patterns test in source order.
  - For `P is T`, membership in `T` is tested **before** attempting `P`.
3. **Transactional binding staging (`I4`):** Bindings write to arm-local staging slots and commit only after the entire pattern succeeds and any arm guard returns `true`. Failure at any nested depth or a `false` guard rolls back all staged bindings for that attempt.
4. **Exactness without user dispatch (`I10`, `I17`):** Structural, literal, range, type-test, and selector patterns never invoke user-overridable `==`, `<`, `is`, `matches`, constructors, or getters.
5. **Result type joining & `Never`:**
  - Only reachable arms (`Useful` and guard not `ProvenFalse`) participate in `match` result type joining.
  - An arm body of type `Never` (e.g., `return` or `throw`) acts as the join identity (`T | Never == T`).
  - An empty `match` over a scrutinee of static type `Never` (`match absurd {}`) is exhaustive and has type `Never`.
6. **Static/runtime parity (`I12`):** Static evaluation (`type`, `const`, `const fn`) and runtime execution consume the same resolved `PatternResolution` and must agree on match/no-match, selected arm, bindings, and refinements.

### 3.2 Complete 18-Axis Semantic Profile

| Axis | Normative Rule |
|---|---|
| **Syntax** | §2 unified EBNF across `match`, `if let`, `while let`, `for`, `let`/`const`, `matches`, `not matches`. |
| **Values** | Produces winning `match` arm value, `Bool` for `matches`/`not matches`, or site result. Captured `*rest`/`**rest`/`***rest` materialize fresh immutable `Tuple`, `Record`, or recognized sequence values (elidable when discarded). |
| **Identity** | Canonical `VariantId`, `DataComponentId`, `VariantFieldId`, `DeclarationId`, `TypeId`, `FieldKey`, `Selector`, `SelectorPattern`, and `BindingId`. Never source spelling or physical offsets. |
| **Evaluation** | Scrutinee evaluated once. Runtime `TestOf<B>` bindings in `is t` and guard expressions evaluate left-to-right only when reached and at most once per arm attempt. |
| **Binding** | Linear per alternative (`pattern.duplicate-binding` on duplicates). Shadowing creates a fresh `BindingId`. Pattern bindings are immutable inside guards; committed bindings obey site mutability rules. `matches`/`not matches` forbid bindings. |
| **Store** | Pure structural reads during pattern execution; mutations occur only via explicit effects in a reached guard expression. |
| **Dispatch** | Zero selector dispatch during pattern matching. Guard expressions and arm bodies use ordinary dispatch. |
| **Access** | Viewer-scoped projection authority for nominal products and variant payloads (`DATA-DECOMP-PROJECTED`). Slot-only components are never destructurable; diagnostics/witnesses never leak hidden shape (`DATA-DIAG-NO-LEAK`). |
| **Control** | Abrupt control (`throw`, `return`, `break`, `continue`, fiber abort) in scrutinee, guard, or arm body propagates immediately under ordinary unwind/`ensure` semantics without trying subsequent arms. |
| **Effects** | Pure patterns have no observable effects. Side effects in a guard of a non-selected arm (whose structural pattern matched and whose guard returned `false`) ARE observable and preserved in source arm order. |
| **Modules** | Nominal products, variants, types, and selector contracts preserve module-qualified canonical IDs across `.telosc` artifacts and source-denied imports (`I15`). Visibility checks respect module/package authority. |
| **Fibers** | Pure patterns contain no yield points. Guards and arm bodies follow ordinary cooperative fiber rules; if a guard yields and resumes, snapshotted scrutinee `v` remains valid and refinements on mutable outer locals are invalidated. |
| **Reflection** | Pattern space and runtime reflection share `type.reflection-pattern` (`T1050–T1078`). Reflection cannot bypass slot-only restrictions or alter selector/variant identity. |
| **Typing** | Scrutinee must have completed static typing (or authorized `Dynamic`). Each pattern checks against residual space `R_i`; arm bodies check under refined bindings and common branch proofs. |
| **Analysis** | Three-state coverage (`Proven` / `Missing(witnesses)` / `Blocked(reason)`), usefulness (`Useful` / `Redundant` / `Impossible`), and sound flow refinement across `match`, `if let`, `while let`, `matches`, and `not matches`. |
| **Proving** | Branch proofs (GADT equalities, `Site::Sel` equalities, `TDR-0106` guard proofs) are region-scoped and cannot escape their branch (`proof.refinement.escape`). `Blocked` never converts to `false` or `Exhaustive`. |
| **Lowering** | Consumes certified `MatchLoweringSpec` / `PatternSiteLoweringSpec` / `MatchTestLoweringSpec`. Optimizations (decision DAGs, jump tables, rest-window elision, virtual matching) must preserve exact order, effects, and staging. |
| **Tests** | Discriminating conformance fixtures (§8) covering positive, negative, blocked, artifact-roundtrip, and static/runtime parity. |

---

## 4. Feature-by-Feature Semantics & Full Examples

### 4.1 Literals and Discrete Ranges

#### Supported Domains & Canonical Identity

| Literal / Range | Semantic Type Space | Runtime / Static Identity & Normalization Rule |
|---|---|---|
| `true`, `false` | `exact(true)`, `exact(false)` | Canonical `Bool` singleton (`Bool == exact(true) \| exact(false)`). |
| `'a'`, `'\n'`, `'\u{1F642}'` | `exact('a')` | Unicode scalar identity (`U+0000..=U+D7FF`, `U+E000..=U+10FFFF`). |
| `0`, `42`, `-7`, `0xFF`, `1_000` | `exact(n)` | Exact unbounded mathematical `Int` identity (`-0`, `0`, `0x0`, `0_0` normalize to `exact(0)`; representation-independent across small/big `Int`; NEVER matches `Float` `42.0`). |
| `"hello"` | `exact("hello")` | Exact UTF-8 scalar sequence identity (`"a"` and `"\u{61}"` normalize to `exact("a")`; interpolated strings forbidden). |
| `#ok`, `#"a-b"` | `exact(#ok)` | Canonical interned `Symbol` identity (when scrutinee domain is `Symbol`; see §4.6 for `Selector` disambiguation). |
| `()` | `Unit == exact(())` | Unique nullary `Tuple<>` singleton. |
| `a..b`, `a..=b`, `..b`, `..=b`, `a..` | Discrete interval over `Int` or `Char` | Compiler-owned mathematical order on arbitrary-precision `Int` or Unicode scalar order on `Char`. |

#### Range Pattern Well-Formedness & Coverage Rules

1. **Domain uniformity:** Both endpoints of a bounded range must belong to the same discrete domain (`Int` or `Char`). Mixing `'a'..10` is `pattern.range-domain-mismatch`.
2. **Non-empty check:**
  - `a..b` requires `a < b` (else error `pattern.empty-range`).
  - `a..=b` requires `a <= b` (if `a > b`, error `pattern.empty-range`; if `a == b`, warning `pattern.singleton-range`, space is `exact(a)`).
3. **`Char` surrogate-gap exclusion:** `Char` ranges operate over the valid Unicode scalar domain `[U+0000..=U+D7FF] ∪ [U+E000..=U+10FFFF]`. Surrogates are never inhabitants, so `'\u{D7FF}'..='\u{E000}'` contains exactly two scalars (`U+D7FF`, `U+E000`), and `'\u{0}'..='\u{10FFFF}'` exhausts `Char`.
4. **Unbounded endpoints:**
  - `..b` = `(-∞, b)` on `Int`, or `[U+0000, b)` on `Char` (`..'\u{0}'` is `pattern.empty-range`).
  - `..=b` = `(-∞, b]` on `Int`, or `[U+0000, b]` on `Char`.
  - `a..` = `[a, +∞)` on `Int`, or `[a, U+10FFFF]` on `Char`.
  - Bare `..` is not a pattern (use `_`).
5. **Arbitrary-precision bounds:** Coverage interval arithmetic for `Int` uses exact arbitrary-precision integer bounds (`BigInt`), never fixed-width machine integers (`i64`).
6. **No `Float` patterns:** `3.14`, `-0.0`, `0.0..1.0` are compile errors (`pattern.float-literal-unsupported`); use guards (`x if x == 3.14` or `x if x.isNaN`).
7. **No numeric cross-coercion:** On `n: Number`, `0 => ...` matches only `Int` `0` (`exact(0) <: Int <: Number`), never `Float` `0.0`, consistent with `42 === 42.0 == false` (`values.md`).

#### Examples — Literals & Discrete Ranges

```telos
// Exhaustive Int partitioning via discrete ranges (no wildcard needed)
classifyInt(_ n: Int) -> String {
  match n {
    ..0      => "negative"
    0        => "zero"
    1..=9    => "single digit"
    10..100  => "two digits"
    100..    => "large"
  }
}

// Exhaustive Char classification with OR + discrete ranges
classifyAscii(_ ch: Char) -> Symbol {
  match ch {
    '0'..='9'                 => #digit
    'a'..='z' | 'A'..='Z'     => #letter
    ' ' | '\t' | '\n' | '\r'  => #whitespace
    '\u{0}'..='\u{10FFFF}'    => #other
  }
}

// Exact String / Symbol / Bool / Int range matching
httpDisposition(_ status: Int, _ method: String, _ retryable: Bool) -> Symbol {
  match (status, method, retryable) {
    (200..300, _, _)                    => #success
    (404, "GET" | "HEAD", _)            => #notFound
    (500..600, "GET" | "PUT", true)     => #retry
    (500..600, _, false)                => #failFast
    _                                   => #error
  }
}
```

---

### 4.2 Nominal Products, Sum Variants, Anonymous Products (`Tuple` & `Record`), and Nested Matching

Proper `Pack` is retired (`TDR-0111`). Telos has four structural product/sum families, all arbitrarily nestable with every other pattern form.

#### A. Anonymous Ordered Product — `Tuple`

Mirrors `docs/spec/lang/typing/tuple-and-record-typing.md` and `TDR-0111` (two independent ordered lanes: positional lane + ordered `Symbol`-labeled lane):

- **Closed by default:**
  - `()` matches `Unit` (`Tuple<>`).
  - `(a,)` matches exactly 1 positional, 0 labeled entries.
  - `(a, b)` matches exactly 2 positional, 0 labeled entries.
  - `(a, name: n)` matches exactly 1 positional and 1 labeled entry `name` (labeled entries never advance the positional index).
  - `(_: name)` is the restricted pun for `name: name` (always introduces binding `name`).
- **Ordered labeled lane (contrast with `Record`!):** Tuple labeled coordinates are **order-sensitive** (`TDR-0111`, `tuple-and-record-typing.md` §10.1): `(a: x, b: y)` matches `(a: 1, b: 2)` and does **not** match `(b: 2, a: 1)`. Labeled remainder `**labRest` / `...` matches trailing labeled entries after the fixed labeled prefix in order.
- **Discard remainder (`...`):**
  - `(a, b, ...)` opens the positional lane only (`>= 2` positional, `0` labeled).
  - `(name: n, ...)` opens the labeled lane only (`0` positional, labeled prefix `[#name]`).
  - `(a, ..., name: n, ...)` opens both lanes independently.
  - `(...)` matches any `Tuple` (equivalent to `(***_)`).
- **Capture remainders (`*`, `**`, `***`) & static remainder types:**
  - `(first, *posRest)`: on `(Int, String, Bool)`, binds `posRest : (String, Bool)`; on `(Int, *: Number)`, binds `posRest : (*: Number)`.
  - `(id: i, **labRest)`: on `(id: Int, name: String)`, binds `labRest : (name: String)`; on `(id: Int, **: String)`, binds `labRest : (**: String)`.
  - `(first, id: i, ***allRest)`: captures remaining positional AND remaining labeled entries into one `Tuple`; cannot coexist with separate `*`, `**`, or lane-local `...`.
  - Remainder sub-patterns are recursive `Tuple` patterns (e.g., `(head, *(second, third))` is valid; `(head, *[a, b])` is a type error because Tuple rest is a `Tuple`, not a `List`).
- **Well-formedness:** Positional entries precede labeled entries; at most one `*` (end of positional lane); at most one `**` (end of labeled lane); at most one `***` (exclusive with `*`/`**`); unique labels (`pattern.duplicate-key`).

#### B. Anonymous Unordered Product — `Record`

Mirrors `docs/spec/lang/typing/type/type.record-row.md` (`FieldKey = Symbol | String | Int | Bool`, unordered, closed by default, required vs optional fields):

- **Unordered key identity:** `{ a: x, b: y }` and `{ b: y, a: x }` match identical `Record` values (`T0703`).
- **Key syntax:** Bare `name`, `#name`, `#"quoted"` denote `Symbol` keys; non-symbol or computed `FieldKey`s use bracketed static keys `{ ["content-type"]: ct, [0]: first, [true]: flag }` (`parse_record_key_syntax`). Duplicate keys are errors (`pattern.duplicate-key`).
- **Closed by default:**
  - `{}` matches the exact empty `Record<>`.
  - `{ a, b: p }` matches a `Record` whose key set is **exactly** `{#a, #b}` (rejects surplus keys).
- **Open discard (`...`) and capture (`**rest`):**
  - `{ a, b: p, ... }` matches any `Record` containing `#a` and `#b`, discarding all other keys.
  - `{ a, b: p, **rest }` matches any `Record` containing `#a` and `#b`, binding `rest` to a `Record` of all remaining keys:
    - On closed `{ a: Int, b: String, c?: Bool }`: `rest : { c?: Bool }` (preserves optionality!).
    - On open `{ a: Int, b: String, **: String }`: `rest : { **: String }`.
    - On open `{ a: Int, b: String, ... }`: `rest : { ... }`.
    - On captured row tail `{ a: Int, b: String, **R }`: `rest : R` (preserves captured tail correlation per `T0714`!).
  - `{...}` matches any `Record` (`{ ... }`).
  - `...` and `**rest` are mutually exclusive and must appear last.
- **Exact optional-field partitioning & bounded coverage:**
  - Given `user: { id: Int, email?: String }`, `{ id }` matches only when `email` is absent, and `{ id, email }` matches only when `email` is present (`email: String`). Together they exhaust the type without a wildcard.
  - On open `{ id: Int, email?: String, ... }`: `{ id }` matches only exact 1-key `{ id: _ }` (absent `email`, empty tail); `{ id, ... }` matches regardless of `email` presence or tail and exhausts the type.
  - **Bounded splitting rule:** Coverage only branches on optional keys actually referenced by at least one pattern in the match matrix; untouched optional keys stay abstracted as one untouched-optional-row component (constrained to `Absent` only by closed rest-free patterns), preventing $2^N$ blowup on wide optional records.

#### C. Nominal Products (`data` Ordered & Unordered)

Per `docs/spec/lang/product/decomposition-and-reflection.md`:

- **Contextual & qualified forms:**
  - Ordered: `(x, y)` (when subject type establishes nominal ordered product), `Point(x, y)`, `Point(x, ...)`, `Pair<Int>(a, b)`, `State()` (all-hidden ordered product).
  - Unordered: `{ id, name }` (contextual), `Account { id, name }`, `Account { id, ... }`, `Box<String> { value }`, `Secret {}` (all-hidden unordered product).
- **Viewer projection authority (`DATA-DECOMP-PROJECTED`):**
  - Only components in the viewer's projection surface are matchable; slot-only components (`_passwordHash`) are never destructurable.
  - Rest-free patterns are exact over the **viewer's visible surface**, never revealing hidden count, names, or positions.
  - `...` discards unmatched **visible** components only.
  - Binding rest (`*rest`, `**rest`, `***rest`) is **forbidden** on nominal products (`pattern.nominal-binding-rest`), because nominal products are neither anonymous `Tuple`s nor `Record`s and rest capture must never smuggle hidden state.
- **Applied generic targets:** `Pair<Int>(a, b)` tests nominal ownership and generic specialization through the certified membership kernel (failing closed if specialization evidence is erased and cannot be decided statically).

#### D. Closed Sums (`data` Variants)

Per `docs/spec/lang/product/sums-and-variants.md` and `docs/spec/lang/objects/enums.md`:

- **Exact & contextual variants:** `Result::Ok(v)`, `Ok(v)`, `Option::None`, `None`, `Event::Created(id, source: s)`.
- **Variant family & selector-gap patterns:** `Case*` (whole variant family), `Case(first, ..., label: last)` (selector-gap family over declared variants of that family).
- **Projected candidate sets (`SUM-PATTERN-PROJECTED-CANDIDATES`):** A constructor-shaped pattern matches every reachable, viewer-admitted exact variant of the family whose visible projected shape matches; retains distinct canonical `VariantId`s; joins compatible bindings and intersects proofs.
- **Root structural requirements:** A sum root is not a product (`SUM-PRODUCT-DISJOINT`); matching sum values uses variant patterns (or `is` / nested patterns), never root-level product patterns.
- **GADT refinement:** Single-candidate exact variant patterns introduce case-local generic substitutions and GADT result equalities into `BranchProofEnvironment`; GADT-impossible cases are excluded from exhaustiveness obligations.

#### E. Deep Recursive Nesting

Every sub-pattern position inside nominal products, variant payloads, tuples, records, sequences, maps, type-test patterns (`P is T`), and OR-patterns admits any recursive `Pattern`. Failure at any depth rolls back all staged bindings for the enclosing attempt (`I4`).

#### Examples — Products, Sums & Deep Nesting

```telos
data Point(_ x: Int, _ y: Int)
data Account {
  id: Int
  name: String
  _passwordHash: String   // slot-only: invisible to patterns
}

data Expr<T> {
  LitInt(_ value: Int) -> Expr<Int>
  LitBool(_ value: Bool) -> Expr<Bool>
  Pair(_ first: Expr<Int>, _ second: Expr<Int>) -> Expr<(Int, Int)>
}

// Nominal products, anonymous Tuple (ordered lanes), anonymous Record (unordered + optional split)
describeShape(_ item: Point | Account | (Int, label: String) | { id: Int, tag?: String }) -> String {
  match item {
    Point(0, 0)                         => "origin"
    Point(x, ...)                       => "point at x=\(x)"
    Account { id: 1..=100, name }       => "early account \(name)"   // _passwordHash hidden; rest-free exact
    Account { id, ... }                 => "account #\(id)"
    (n, label: "primary")               => "primary \(n)"
    (_, label: l)                       => "labeled \(l)"
    { id, tag }                         => "tagged \(id): \(tag)"    // tag present
    { id }                              => "untagged \(id)"          // tag absent — exhaustive!
  }
}

// Tuple lane remainder capture + Record remainder capture
processPacket(
  _ pkt: (Int, Int, *: Int, host: String, **: String),
  _ meta: { version: Int, **: String },
) -> String {
  match (pkt, meta) {
    ((0, _, *_, host: "localhost", ...), { version: 1 | 2, **extra }) =>
      "local v1/v2 with \(extra)"
    ((code, len, *payload, host: h, **headers), { version: v, ... }) =>
      "\(h) code=\(code) len=\(len) extraPos=\(payload) extraLab=\(headers) v=\(v)"
  }
}

// GADT nested matching (LitBool & Pair are impossible for Expr<Int> and omitted from exhaustiveness)
evalInt(_ expr: Expr<Int>) -> Int {
  match expr {
    Expr::LitInt(0) => 0
    Expr::LitInt(n) => n
  }
}
```

---

### 4.3 Type-Test Patterns (`P is T` and `is T`)

#### Semantic Rule

`P is T` tests semantic type membership **first** via the shared certified membership kernel (`docs/spec/lang/typing/type-tests.md`, `TT-ONE-MEMBERSHIP-KERNEL`), then matches `P` against the narrowed value:

1. **Target resolution (`type-tests.md` §§4.2, 4.4):**
  - Static proper type `T` (`kind(T) == Type`, parsed as `CallableTypeNoUnion`; includes nominal, applied, structural, callable, exact-case `Option<Int>::Some(_)`, and parenthesized union `(A | B)`): classified via `classify(R_i is T)`.
  - Runtime carrier reference `t : TestOf<B>` (a lexical binding or member/path reference — not an arbitrary call expression, per `type-tests.md` §4.4): total at runtime; statically refines subject to `R_i & B`.
  - `Dynamic`, unapplied type constructors (`List`), or plain `Type` (without `.asTest`) are compile errors.
2. **Classification:**
  - `ProvenTrue`: runtime test may be elided; subject narrows to `R_i`; lint `pattern.type-test-always-true` when `R_i <: T` makes the test redundant.
  - `ProvenFalse` (`solve(R_i & T == Never) == Proven`): pattern space is `Never` (arm/alternative is `Impossible`).
  - `RuntimeDependent(plan)`: emits certified membership plan; narrows subject to `R_i & T` (or `R_i & B` for `TestOf<B>`) before resolving `P`.
  - `Unsupported(reason)`: compile error (missing witness / erased specialization / unavailable structural test). Never degrades to `false`.
  - `Blocked(reason)`: coverage propagates `Blocked`; never proves impossibility or exhaustiveness.
3. **Shorthand & intersection grouping:**
  - `is T` desugars to `_ is T`.
  - `(P is T) is U` tests `U` first (refining to `R_i & U`), then `T` (refining to `R_i & U & T`), then matches `P`. Bare `P is T is U` is rejected (`pattern.chained-type-test`).
4. **Coverage space:**
  - Static `T`: `space(P is T) = space_within(P, R_i & T)`. Thus `space(is T) = space(x is T) = R_i & T`.
  - Runtime `t: TestOf<B>`: reachable iff `R_i & B != Never`, consumes **no** space from `R_i` (because `t` may denote a strict subtype of `B`), and never establishes exhaustiveness.

#### Examples — Type-Test Patterns

```telos
inspect(_ value: Any) -> String {
  match value {
    0 is Int                            => "zero"
    n is (Int | String)                 => "scalar: \(n)"         // parens required for union target
    is Bool                             => "some boolean"         // shorthand for `_ is Bool`
    [head is Int, *tail] is List<Int>   => "int list head=\(head) rest=\(tail)"
    { a: x is Int, b: is String }       => "record a=\(x)"
    f is (Int) -> (Int | String)        => "fn: \(f(1))"          // parens required for union return
    Ok(is Int) | Error(is Int)          => "wrapped int"          // top-level `|` is OR-pattern
    _                                   => "other"
  }
}

matchDynamic(_ value: Any, _ shapeTest: TestOf<Shape>) -> String {
  match value {
    s is shapeTest => s.describe()      // s : Shape (Any & Shape)
    _              => "unmatched"       // required: runtime TestOf<B> consumes zero coverage space
  }
}
```

---

### 4.4 OR Patterns (`P1 | P2`) Completed

#### Normative Rules

1. **Placement:** Valid at top level and nested in any sub-pattern of any refutable site (`match`, `if let`, `while let`, `for`, `matches`, `not matches`), and in `let`/`const` declarations only when statically proven irrefutable (`remaining(Subject, P) == Never`).
2. **Left-to-right ordered execution (`I3`):** Alternatives attempt in source order; the first succeeding alternative commits its staged bindings and skips remaining alternatives.
3. **Syntactic binding-name parity:** Every syntactic alternative `P_k` of `P1 | ... | Pn` must declare the exact same set of binding names, even if one alternative is statically unreachable (`pattern.or-binding-mismatch`).
4. **Linearity:** No alternative may bind the same name twice (`pattern.duplicate-binding`).
5. **Semantic union type joining:** If reachable alternative `P_1` binds `x : T_1` and reachable alternative `P_2` binds `x : T_2`, the published binding has canonical normalized type `T_1 | T_2`.
6. **Proof intersection (`I8`):** Only branch proofs (GADT equalities, `Site::Sel` equalities, exact-case refinements) established by **every reachable alternative** survive into the enclosing scope.
7. **Coverage & per-alternative usefulness:** `space(P1 | P2) = space(P1) | space(P2)`. Each `P_k` checks sequentially against `R_{k-1}`; if `space(P_k) & R_{k-1} == Never`, diagnose `P_k` as unreachable/redundant while preserving the rest of the arm if other alternatives remain useful.

#### Examples — OR Patterns

```telos
data Result<T, E> {
  Ok(_ value: T)
  Error(_ error: E)
}

// Union-joined shared binding (`payload : Int | String`)
extractDisplay(_ res: Result<Int, String>) -> String {
  match res {
    Ok(payload) | Error(payload) => "\(payload)"
  }
}

// Nested OR patterns with literals, ranges, and type tests
parseControl(_ token: (Symbol, Int | Char)) -> String {
  match token {
    (#add | #sub, n is Int)            => "arith \(n)"
    (#open, '(' | '[' | '{')           => "delimiter"
    (#lit, (0..=9) is Int | '0'..='9') => "digit"
    _                                  => "other"
  }
}

// Irrefutable OR destructuring in `let` (remaining(Result<Int, String>, P) == Never)
let (Ok(x) | Error(x)) = res   // x : Int | String
```

---

### 4.5 Match Guards (`P if cond => body`) and Practical Exhaustiveness

#### Operational Semantics

1. Attempt `P` against snapshotted scrutinee `v` into an arm-local staging frame.
2. If `P` fails, `cond` is **not** evaluated; proceed to the next arm.
3. If `P` succeeds, evaluate `cond` **once** with `P`'s bindings in scope as **immutable** views and `P`'s positive refinements/proofs active.
4. `cond` must have static type `Bool` (truthiness ban enforced; non-`Bool` is `match.guard-non-bool`).
5. If `cond` yields `true`, commit bindings and execute `body` once.
6. If `cond` yields `false`, discard staged bindings and attempt the next arm against the original snapshotted `v`.
7. Abrupt control (`throw`, `return`, etc.) in `cond` propagates immediately; later arms do not run.

#### Flow & Proof Refinement Rules

1. **Into the arm body:** Compiler-trusted refining conditions in `cond` refine the arm body under `type-tests.md` §26 and `TDR-0106`:
  - `x is T` / `x is not T`
  - `x matches Q` / `x not matches Q`
  - `x understands sel` (`Understands<Sel>` / `UnderstandsPattern<P>`)
  - `Conforms<A, Trait>`, `Equivalent<A, B>`, `Subtype<A, B>` (`TDR-0106`: permitted in `type`/`const`/`const fn` static evaluation or closed exact types; open runtime predicates are rejected with `proof.refinement.open_runtime_condition` per `TDR-0106` D5)
  - `not C`, `C1 and C2` (checks `C2` under true facts of `C1`; body receives union of true facts).
2. **Mutation invalidation (`type-tests.md` §27):** Effects in `cond` that may mutate an outer mutable local invalidate refinements on that outer local for both the arm body and subsequent arms. Pattern bindings and snapshotted `v` are unaffected.
3. **No escape (`TDR-0106` D7):** Guard-established proof predicates cannot escape the arm body (`proof.refinement.escape`).
4. **Static evaluation (`const` / `type`):** Guards inside `const` / `type` bodies must be static-eligible (`const`-evaluable) expressions.

#### Practical Exhaustiveness & Usefulness Rules (T1077 Sound Baseline)

Given residual space `R_i` entering arm `i` (`P_i if G_i => B_i`):

1. **Pattern reachability first:** Compute `S_i = space(P_i) & R_i`.
  - `S_i == Never` (proven) → arm is `Impossible`/`Redundant` regardless of `G_i`; `R_{i+1} = R_i`.
  - `S_i` is `Blocked` → propagate `Blocked`.
2. **Constant guard classification (no SMT):**
  - **Proven `false`** (e.g., `false`, proven `x is Disjoint`, refuted `Equivalent<Int, String>`): warning `match.guard-always-false`; arm unreachable; `R_{i+1} = R_i`; arm body excluded from result join.
  - **Proven `true`** (e.g., `true`, proven `x is Super`, proven `Conforms<Int, Display>`): warning `match.guard-always-true`; arm behaves as unguarded: `R_{i+1} = R_i \ space(P_i)`.
  - **Runtime-dependent (all other `Bool` expressions):** arm is `Useful`; **`R_{i+1} = R_i`** (consumes zero coverage space!).
3. **Exhaustiveness:** Total iff `Proven(R_final == Never)`. Runtime-guarded arms therefore always require a subsequent unguarded arm covering `R_i`.

> **Design rationale:** Arbitrary guards may be effectful, non-deterministic, or call overloaded operators / `Float` comparisons, so general complement proving is unsound. Because §4.1 provides discrete `Int`/`Char` range patterns (`..0`, `0`, `1..`) and §4.3 provides `P is T` type patterns as first-class unguarded patterns, T1077 gives predictable, cliff-edge-free exhaustiveness without needing heuristic arithmetic or an SMT solver.

#### Examples — Match Guards

```telos
// Guard with pattern bindings and unguarded exhaustive fallback
evaluateMove(_ pair: (Point, Point), _ maxDist: Int) -> Symbol {
  match pair {
    (Point(x1, y1), Point(x2, y2)) if x1 == x2 and y1 == y2 => #stay
    (Point(x1, _), Point(x2, _)) if (x2 - x1).abs > maxDist  => #tooFar
    (Point(_, y1), Point(_, y2)) if (y2 - y1).abs > maxDist  => #tooFar
    _                                                        => #ok
  }
}

// Guard refines arm body via compiler-trusted predicates (`is`, `matches`, `understands`)
routePayload(_ entry: { kind: Symbol, body: Any, target: Any }) -> String {
  match entry {
    { kind: #text | #json, body, target }
      if body is String and target understands write(_) => {
        target.write(body)     // body : String, target : Understands<write(_)>
        "sent"
      }
    { kind: #batch, body, ... }
      if body matches [_, ...] => "non-empty batch"
    _ => "ignored"
  }
}

// Guard with TDR-0106 static proof predicate in static `const fn` evaluation
const fn formatOrFallback<T>(_ value: T) -> String {
  match value {
    x if Conforms<T, Display> => x.toString()   // decided statically upon specialization
    _                         => "<opaque>"
  }
}
```

---

### 4.6 Selector and Selector-Pattern Matching (Call Interception Routing)

#### Supported Forms

All forms denote canonical structural selector identity `(BasePattern, SelectorKindPattern, SlotPattern)` (`docs/spec/lang/dispatch/selectors.md`, `telos-common::selector`). Selector patterns in pattern position match **`Selector` values** (by selector membership `selector matches pattern`), not `SelectorPattern` objects by structural equality.

| Syntax | Category | Matched `Selector` Domain |
|---|---|---|
| `#name` | Exact getter | `{ (Named("name"), Getter, []) }` |
| `#name=(_)` | Exact setter | `{ (Named("name"), Setter, []) }` |
| `#render(_, debug)` | Exact method | `{ (Named("render"), Method, [Pos, Label("debug")]) }` |
| `#[_]` / `#[_]=(_)` | Exact subscript get / set | `{ (Subscript, SubscriptGet/Set, [Pos]) }` (0..255 slots admitted) |
| `#+(_)`, `#==(_)`, `#!=(_)`, `#<=>(_)` | Exact binary operator method | `{ (Named("+"), Method, [Pos]) }` etc. |
| `#-`, `#~` | Exact unary operator getter | `{ (Named("-"), Getter, []) }`, `{ (Named("~"), Getter, []) }` |
| `#render(...)` | Named method pattern | All `Method` selectors named `render` (0..255 slots) |
| `#render(_, ...)` | Named method prefix pattern | `render` methods with `>= 1` positional slot |
| `#render(_, ..., debug)` | Named method prefix + suffix | `render` methods starting with pos and ending with `debug:` |
| `#render...` | Named family pattern | Getter, setter, and all methods named `render` |
| `#name=` | Named accessor pattern | Getter `#name` OR setter `#name=(_)` |
| `#[...]` / `#[...]=(_)` | Subscript get / set pattern | All subscript getters / all subscript setters (0..255 slots) |
| `#[...]=` | Subscript accessor pattern | All subscript getters and setters |
| `#_` | Wildcard-base getter | Any named `Getter` |
| `#_=(_)` | Wildcard-base setter | Any named `Setter` |
| `#_=` | Wildcard-base accessor | Any named `Getter` or `Setter` |
| `#_()`, `#_(_)`, `#_(_, debug)` | Wildcard-base exact-slot method | Any named `Method` with those exact slots |
| `#_(...)`, `#_(_, ...)`, `#_(_, ..., debug)` | Wildcard-base method pattern | Any named `Method` matching the slot pattern |
| `#_...` | Wildcard-base family | Any named selector (`Getter`, `Setter`, or `Method`) |
| `#...` | Universal selector pattern | Every `Selector` (named or subscript; `SelectorPattern.everything`) |

Note that the five patterns `{ #_, #_=(_), #_(...), #[...], #[...]=(_) }` form a **pairwise-disjoint, complete partition** of all five `SelectorKind` variants (`Getter`, `Setter`, `Method`, `SubscriptGet`, `SubscriptSet`).

#### Symbol vs Getter-Selector Disambiguation (`#name`)

1. Scrutinee space contains `Selector` (including singleton/site selectors `Site::Sel`, `Arm::Sel`, `Sel: Selector`) and is disjoint from `Symbol` → `#name` resolves to exact getter `Selector`.
2. Scrutinee space contains `Symbol` and is disjoint from `Selector` → `#name` resolves to exact `Symbol`.
3. Scrutinee space admits **both** (`Any`, `Dynamic`, `Symbol | Selector`) → bare `#name` is rejected (`pattern.ambiguous-symbol-or-selector`); write `#name is Symbol` or `#name is Selector`. Unambiguous selector spellings (`#render(_)`, `#name=(_)`, `#[_]`, `#render...`, `#_=(_)`, `#...`) always resolve directly as `Selector`/`SelectorPattern`.

#### Static Refinement, Multi-Arm Disambiguation & Closed-Surface Exhaustiveness

1. **Plain `Selector` scrutinee:** Infinite domain. Usefulness/redundancy uses symbolic `SelectorPattern` intersection and containment (`SelectorPatternIntersection::Unrepresentable` conservatively maps to `Blocked`, never `Empty`). Exhaustiveness requires `#...`, `_`, or a proven complete partition such as `{ #_..., #[...]= }` or `{ #_, #_=(_), #_(...), #[...], #[...]=(_) }`.
2. **Typed Interception / Static Selector scrutinee (`Site::Sel`, `Arm::Sel`, `invocation.selector` where `Site |= CallSite<S>`):**
  - **Reserved `Any` base excluded (`ROOT-PROXY-LOCAL`):** Per `docs/spec/lang/dispatch/surfaces.md` and `interception.md`, reserved root selectors (`#class`, `#toString`, `#==(_)`, `#!=(_)`, `#matches(_)`, `#send(_, with)`, `#doesNotUnderstand(_)`, `#methodFor(_)`) are answered directly by the proxy and **never enter `Intercept<S>::intercept`**. The effective match domain for `CallSite<S>` is therefore strictly `S`'s **extension entries** (both required AND optional declared entries, plus declared `RestMethod` `SelectorDomain`s). Matching a reserved root selector inside `Intercept<S>` is diagnosed as `Impossible`.
  - **Exact arm `#get(_)`:**
    - Adds `Site::Sel == #get(_)` and `Arm::Sel == #get(_)` to `BranchProofEnvironment` (`SEL-MATCH-REFINES`, `INT-SITE-ARM`).
    - If `S` has a **single-arm** entry for `#get(_)`, `Arm::Arguments` and `Arm::Result` reduce directly to that arm's parameter `Tuple` and return type.
    - If `S` has a **multi-arm** route set for `#render(_)` (e.g., `render(_ x: Int) -> String` and `render(_ x: Bool) -> Int`), `#render(_)` narrows `Arm` to that selector's declared route set without collapsing the two arms; matching `invocation.arguments` inside the arm refines further to one specific arm (`CALL-MATCH-PACK`, `ARM-MATCH-DECLARED`).
  - **Pattern arm `#render(...)` / `#_=(_)`:**
    - Intersects symbolically against remaining uncovered `SelectorDomain`s of `S`. If proven empty against remaining domains, diagnose `Impossible`/`Redundant`.
    - Inside the arm body, refines active site domain to **`S::Pick<P>`** (if `S::Pick<P>` collapses to a single exact selector, yields that exact selector equality).
  - **Closed-surface exhaustiveness:**
    - When `S` has a closed extension tail (no `...` and no open row variable), coverage tracks remaining exact entries (required and optional) and `RestMethod` `SelectorDomain`s of `S`.
    - If every entry and rest domain is proven covered (`SelectorDomain::is_within_pattern` or exact match), `R_final == Never` — **exhaustive with no wildcard needed**.
    - If `S` has an open tail (`...` or row variable `**R`), or if a rest domain is partially sliced with an `Unrepresentable` complement, a covering fallback (`_` or `#...`) is required.

#### Examples — Call Interception Routing

```telos
protocol Store {
  get(_ key: String) -> Option<String>
  set(_ key: String, _ value: String) -> Unit
  delete(_ key: String) -> Bool
  count -> Int
  [_ key: String] -> Option<String>
  [_ key: String]=(_ value: String) -> Unit
}

// 1. Exhaustive closed-surface interception routing (NO wildcard needed; reserved Any base excluded by ROOT-PROXY-LOCAL)
class CachingStoreInterceptor(
  private cache: MutMap<String, String>,
)

impl Intercept<Store> for CachingStoreInterceptor {
  intercept<Site, Arm>(
    around invocation: Invocation<Store, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<Store>,
          Arm  |= Intercepted<Store>
  {
    match invocation.selector {
      // Single-arm exact entry: Arm::Arguments == (String,), Arm::Result == Option<String>
      #get(_) => {
        let (key,) = invocation.arguments
        match cache.get(key) {
          Some(hit) => Some(hit)
          None => {
            let loaded = invocation.proceed()
            if let Some(val) = loaded { cache[key] = val }
            loaded
          }
        }
      }

      #set(_, _) => {
        let (key, value) = invocation.arguments
        cache[key] = value
        invocation.proceed()
      }

      #delete(_) => {
        let (key,) = invocation.arguments
        cache.remove(key)
        invocation.proceed()
      }

      // Covers both #[_] and #[_]=(_) of Store
      #[...]= => {
        if invocation.selector matches #[_]=(_) {
          cache.clear()
        }
        invocation.proceed()
      }

      #count => invocation.proceed()
    }
  }
}

// 2. Multi-arm entry refinement: selector narrows route set, arguments narrow exact arm
protocol Formatter {
  format(_ n: Int) -> String
  format(_ b: Bool) -> Int
}

impl Intercept<Formatter> for CustomFormatterInterceptor {
  intercept<Site, Arm>(
    around invocation: Invocation<Formatter, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<Formatter>,
          Arm  |= Intercepted<Formatter>
  {
    match invocation.selector {
      #format(_) => {
        // Two arms in Formatter for #format(_); refine Arm by matching invocation.arguments
        match invocation.arguments {
          (n is Int,)  => "int:\(n)"    // Arm::Result == String
          (b is Bool,) => if b then 1 else 0   // Arm::Result == Int
        }
      }
    }
  }
}

// 3. Generic mutation-auditing interceptor for ANY surface `S` using wildcard-base patterns
class WriteAuditInterceptor<S>(private log: Logger)

impl<S> Intercept<S> for WriteAuditInterceptor<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm  |= Intercepted<S>
  {
    match invocation.selector {
      // Catches every named setter (`x.foo = v`) AND subscript setter (`x[k] = v`)
      #_=(_) | #[...]=(_) => {
        log.info("mutation: \(invocation.selector)")
        invocation.proceed()
      }

      // Still Useful: `#save=(_)` already matched arm 1, but `#save` getters & `#save(...)` methods hit here
      #save... | #delete... => {
        log.info("write op: \(invocation.selector)")
        invocation.proceed()
      }

      // Completes the exact 5-way partition of Selector alongside arm 1 — exhaustive even for open S!
      #_ | #_(...) | #[...] => invocation.proceed()
    }
  }
}
```

---

### 4.7 Compiler-Owned Binary `x matches P` and `x not matches P`

#### Semantics & Contract

1. **Compiler-owned outside the routed surface:** `x matches P` and `x not matches P` parse to a dedicated `Expr::MatchTest` node and resolve through the canonical pattern engine. Like `is`, `===`, and `understands` in `docs/spec/lang/dispatch/surfaces.md`, they have **no** surface entry and cannot be overridden, intercepted, or forwarded.
2. **Legacy migration:** Retires the legacy chainable `RelationOp::Matches` operator-send in `telos-ast`/`telos-core`. Ordinary dot-sends (`selector.matches(pattern)`, `regex.matches(text)`, `Any#matches(_)`) remain ordinary routed method calls with zero flow-refinement authority (`type-tests.md` §29).
3. **Evaluation & result type:**
  - Evaluates `x` **once** (even when statically proven true/false), then tests `P` left-to-right.
  - Result type is `Bool`.
  - `x not matches P` is semantically identical to `not (x matches P)` with complementary flow facts.
4. **Strict no-binding / no-guard rule:**
  - Bare identifiers resolve **only** to unambiguous contextual nullary variants (`None`, `North`); any identifier that would bind a variable is an error (`matches.binding-not-allowed`, hint: use `_` or `Owner::Variant`).
  - Record shorthand `{ a }` and Tuple pun `(_: a)` always bind and are always rejected (`matches.binding-not-allowed`); write `{ a: _ }` / `a: _`.
  - `name is T` is rejected; write `is T` or `_ is T`.
  - `*rest`, `**rest`, `***rest` are allowed only when their child pattern is binding-free (e.g., `*_`, `**_`, `***_`, or `*(1, _)`), though `...` is preferred for discard.
  - Guards (`if cond`) cannot appear inside `matches`.
5. **Static classification & warnings:**
  - `Proven(space(P) & Subject == Never)` → warning `matches.always-false` (`x` still evaluated once).
  - `Proven(remaining(Subject, P) == Never)` → warning `matches.always-true` (`x` still evaluated once).
  - Missing membership evidence → compile error (fail closed). `Blocked` → fail closed.
6. **Flow refinement (`type-tests.md` §§25–27 parity):**
  - For refinable `x` (stable local before mutation):
    - Positive branch (`x matches P` true / `x not matches P` false) refines `x` to `CurrentType(x) & space(P)`.
    - Negative branch (`x matches P` false / `x not matches P` true) refines `x` to `CurrentType(x) \ space(P)` when provably representable (e.g., `opt not matches None` narrows `Option<T>` to exact `Option::Some<T>`).
  - Composes identically to `is`/`is not` across `and`, `or`, `not`, `if`, `while`, and `match` guards.

#### Examples — `matches` and `not matches`

```telos
let ok = response matches Result::Ok({ status: 200..300, ... })
let isAxis = coords matches (0, _) | (_, 0)
let hasTarget = record matches { a: 3, b: _ }
let notEmpty = items not matches []

// Control-header flow refinement (note parens for named braced products before `{`)
if result matches Ok(_) {
  use(result.value)                        // result refined to exact Result::Ok<T, E>
}

if opt not matches None and opt.value > 0 {
  accept(opt.value)                        // LHS proved exact Option::Some<Int>
}

if item matches (Account { id: 1..=10, ... }) {
  grantEarlyAccess(item)                   // parens disambiguate braced pattern from `if` body
}

if item matches Account { id: 1..=10, ... } then grantEarlyAccess(item)

// Selector & type-test patterns inside `matches`
let isMutation = invocation.selector matches #_=(_) | #[...]=(_)
let isIntOption = maybe matches Some(is Int)

// Compile errors (strict no-binding context):
// x matches Some(v)          // ERROR[matches.binding-not-allowed]: use `Some(_)` or `if let Some(v) = x`
// y matches { a: 3, b }      // ERROR[matches.binding-not-allowed]: `{ b }` binds `b`; use `{ a: 3, b: _ }`
// z matches n is Int         // ERROR[matches.binding-not-allowed]: use `z matches is Int` or `z is Int`
```

---

### 4.8 Collections (`List`/`Array`/`Vector`, `Map`) & Pattern Sites

#### Sequence Patterns `[p1, ..., pn]` / `[p1, *rest]` / `[p1, ...]`

- **Admitted owners:** Strictly canonical **`List<T>`**, **`Array<T>`**, and **`Vector<T>`** by owner `DeclarationId` (never duck-typed).
- **Length rule:** Rest-free `[p1, ..., pn]` matches exact length `n`; rest form `[p1, ..., pn, *rest]` / `[p1, ..., pn, ...]` matches length `>= n`.
- **`*rest` type & value:** Preserves the matched sequence's canonical owner family (`List<T>` → `List<T>`, `Array<T>` → `Array<T>`, `Vector<T>` → `Vector<T>`). On a union `List<Int> | Array<Int>`, `*rest` binds at `List<Int> | Array<Int>`. On `Any`/`Dynamic`, matches any of the three recognized owners at runtime.
- **Coverage:** Non-negative length/prefix domain (`0`, `1`, ..., `>= k`), so `[]`, `[x]`, `[_, _, ...]` exhausts `List<T>` / `Array<T>` / `Vector<T>`.

#### Map Patterns `Map { ... }`

- **`Map {}`:** Matches empty `Map` (`size == 0`).
- **`Map { ... }`:** Matches any `Map`.
- **`Map { k1: p1, ..., kn: pn }` (optional trailing `, ...`):** Required-key subset match — checks canonical `Map` ownership, presence of each static key `k_i` (`Symbol`, `String`, `Int`, `Bool`) under `Map`'s canonical key identity (SameValueZero numeric equivalence applies only to `Map` key lookup, not pattern literals themselves), and matches each value against `p_i`. Surplus keys are allowed. Duplicate keys are `pattern.duplicate-key`.
- **Coverage:** `Empty` vs `NonEmpty` (`Map {}` + `Map { ... }` or `_` exhausts `Map<K, V>`; required-key patterns remain open/opaque).

#### Pattern-Site Policy Summary

| Site | Admitted Patterns | On Failure | Exhaustiveness / Irrefutability |
|---|---|---|---|
| `match e { P [if g] => B }` | Full recursive patterns + arm guards | Roll back staged bindings; try next arm | Required (`Proven(R_final == Never)`) |
| `e matches P` / `e not matches P` | Full recursive patterns, **no bindings**, **no guards** | Yield `false` (`true` for `not matches`) | Not required (warns always-true/false) |
| `if let P [: T] = e` | Full recursive patterns (no arm guard) | Run `else` branch with negative refinement on refinable `e` | Not required (warns irrefutable/impossible) |
| `while let P [: T] = e` | Full recursive patterns (no arm guard) | Exit loop | Not required (warns irrefutable/impossible) |
| `for P in iter` | Full recursive patterns (no arm guard) | Raise runtime pattern-mismatch error (not a filter) | Not required |
| `let P [: T] = e` | Strictly **irrefutable** on statically typed subjects (`Proven(remaining(Subject, P) == Never)`, incl. proven-total ORs like `let (Ok(x) \| Error(x)) = res`). On explicit `Dynamic` subjects, structural `Tuple`/`Record`/sequence destructuring performs a checked-boundary shape check raising on mismatch (`ADR-0046`). | Compile error if refutable on typed subject; runtime mismatch error only on `Dynamic` boundary | Single-pattern totality required on typed subjects |
| `const P [: T] = e` | Static-eligible value + strictly proven irrefutable (no `Dynamic` boundary) | Compile error | Single-pattern totality required |

---

## 5. Unified Coverage, Usefulness & Witness Algebra

All coverage, usefulness, redundancy, and irrefutability queries execute on one semantic pattern-space algebra (`type.reflection-pattern` `T1063–T1078`):

```text
R_0               = SubjectSpace(scrutinee)
Useful(i)         = Proven(Space(P_i) & R_i != Never)
R_{i+1}           = R_i \ ConsumedSpace(P_i, G_i)
Exhaustive        iff Proven(R_final == Never)
Irrefutable(P, T) iff Proven(T \ Space(P) == Never)
```

### 5.1 Constructor Domains & Precision Contract

| Domain | Constructor Decomposition | Exhaustiveness Support |
|---|---|---|
| `Never` | Empty space (0 constructors) | Always exhausted (`match absurd {}` is total) |
| `Bool` | `{ exact(true), exact(false) }` | Exact finite (2 values) |
| Closed sum `data D<...>` | Applicable exact `VariantId`s (excluding GADT-impossible cases) | Exact closed sum + recursive payload matrix |
| Nominal product `data P<...>` | Single product constructor over complete state; visible coordinates constrained, hidden fields retained for inhabitation | Exact single-constructor product + recursive child matrix |
| `Tuple` | Ordered `(pos_len, ordered_labels)` + per-lane open tails | Exact when fixed shape known; open lane requires `...` / `*` / `**` / `***` / `_` |
| `Record` | Fixed key set + bounded optional-field splitting (only on optional keys referenced in matrix) + row tail | Exact for closed records (incl. optional-presence split `{id}` vs `{id, opt}`); open rows require `{...}` / `{**r}` / `_` |
| `Char` | Disjoint sorted Unicode scalar interval sets over `[0x0000..=0xD7FF] ∪ [0xE000..=0x10FFFF]` | Exact interval cover |
| `Int` | Disjoint sorted arbitrary-precision (`BigInt`) discrete interval sets over `(-∞, +∞)` | Exact interval cover (e.g. `..0`, `0`, `1..`) |
| `String`, `Symbol` | Open infinite discrete domain; normalized exact literals tracked for duplicate/redundancy | Requires catch-all (`_`, binding, or `is String`/`is Symbol`) |
| `Selector` (open) | Symbolic `SelectorPattern` algebra + 5-kind complete partition `{#_, #_=(_), #_(...), #[...], #[...]=(_)}` | Exact partition or `#...` / `_`; symbolic subsumption flags redundant arms |
| `Site::Sel` (`CallSite<S>`) | Closed protocol `S`'s extension entries (required + optional exact entries + `RestMethod` `SelectorDomain`s), excluding reserved `Any` base | Exact closed-surface coverage via `SelectorDomain::is_within_pattern`; open `S` requires `_` / `#...` |
| Sequence (`List`/`Array`/`Vector`) | Non-negative length/prefix domain (`0`, `1`, ..., `>= k`) | Exact length cover (`[]`, `[x]`, `[_, _, ...]`) |
| `Map` | `Empty` vs `NonEmpty` (required-key subsets opaque) | `Map {}` + `Map { ... }` or `_` |
| `P is T` (static `T`) | Intersects `R_i` with `T`, decomposes `P` within `R_i & T` | Exact when `R_i \ (R_i & T) == Never` |
| `P is t` (runtime `TestOf<B>`) | Reachable iff `R_i & B != Never`; consumes **no** space | Never exhausts without fallback |
| Guarded `P if G` | `ProvenTrue` → `Space(P)`; `ProvenFalse` → `Never`; runtime `G` → consumes **no** space | Requires unguarded fallback |

### 5.2 Three-State Proof Discipline (`I6`)

Every relation query returns `Proven`, `Refuted`, or `Blocked(BlockReason)`. A `Blocked` check (including `SelectorPatternIntersection::Unrepresentable` when subtracting from an open rest domain) **never** justifies `Impossible`, `Redundant`, or `Exhaustive`.

### 5.3 Authority-Filtered Witnesses (`DATA-WITNESS-PROJECTED`)

Internal proofs retain complete state (including slot-only fields and private variants for inhabitation). User-facing diagnostics and IDE "Generate Match" consume an authority-filtered witness formatter that never reveals hidden names, positions, types, or counts, and emits strictly round-trippable Telos syntax (e.g., `[_, ...]`, `0..10`, `#render(_)`, `Account { id: _, ... }` — never placeholder pseudo-syntax).

---

## 6. Design-Review Audit: Hazards, Preclusions & Spec Amendments

### 6.1 Interaction-Hazard Check

| Hazard | Resolution in This Spec |
|---|---|
| **`|` collision: union types vs OR-patterns** | `is` takes non-union `CallableTypeNoUnion`; top-level `|` is always OR-pattern; union targets parenthesize as `n is (Int | String)` and `f is (Int) -> (Int | String)`; retires ad-hoc `pipe_starts_type_pattern_alternative` heuristic. |
| **Control-header `{` ambiguity in `if x matches P { ... }`** | Trailing `{` does not attach to `Path` in brace-delimited control headers (matching `trailing_closures_enabled == false`): `if opt matches None { ... }` and `if rec matches { a: 3, b: _ } { ... }` work directly; named braced patterns use parens `if x matches (Account { ... }) { ... }` or `then`. |
| **Legacy `RelationOp::Matches` & `Any.matches(_)`** | Legacy chainable `matches` operator-send is retired; infix `x matches P` / `x not matches P` sits outside the routed surface alongside `is`/`===`/`understands`; dot-send `x.matches(arg)` remains ordinary routed dispatch with zero proof authority. |
| **`#...` punctuation & `#name=` / `#[...]=` parser drift** | `#...` denotes `SelectorPattern.everything` (literal `"..."` symbol uses `#"..."`); `#`-prefixed selector parsing aligns with `selectors.md` (`#name=`, `#[...]=`), retiring `#name=...`; binary operators require `(_)` (`#+(_)`). |
| **Reserved `Any` base in `Intercept<S>`** | `ROOT-PROXY-LOCAL` excludes reserved root selectors from interception; closed-surface exhaustiveness quantifies strictly over `S`'s extension entries (required + optional + `RestMethod`). |
| **`#name` ambiguity: `Symbol` vs getter `Selector`** | Disambiguated by scrutinee domain; dual-domain scrutinees (`Any`, `Dynamic`, `Symbol \| Selector`) require `#name is Symbol` or `#name is Selector`. |
| **Guards ⊗ exhaustiveness & side effects** | T1077 baseline: runtime guards consume zero coverage space; guards run in source order after structural match; outer mutations invalidate outer refinements. |
| **Float NaN / `-0.0` / `Int` coercion ⊗ exactness** | `Float` excluded from literal/range patterns; `Int` uses exact `BigInt` identity (`-0 == 0`) and never matches `Float`. |
| **Wide optional Record combinatorial explosion** | Coverage splits only on optional keys referenced in the pattern matrix; untouched optional keys stay abstracted unless closed by a rest-free pattern. |
| **Ordered Tuple labels vs unordered Record fields** | Explicitly separated: Tuple labeled lane is order-sensitive (`TDR-0111`); Record keys are unordered (`T0703`). |
| **Nominal product privacy ⊗ rest capture** | Nominal products allow only visible discard `...`; binding `*rest`/`**rest`/`***rest` is restricted to anonymous `Tuple`/`Record`. |

### 6.2 Deliberate Preclusions & Deferrals

1. **User-defined extractors / active patterns:** Precluded from ordinary structural matching to preserve purity, representation independence, and sound exhaustiveness.
2. **Non-linear unification patterns (`Pair(x, x)`):** Precluded by linearity (`pattern.duplicate-binding`); use `Pair(x, y) if x == y`.
3. **Whole-value alias binding (`x @ P` / `P as x`):** Deferred; can extend `PatternAtom` orthogonally later without breaking §2.
4. **SMT-backed arbitrary guard exhaustiveness:** Excluded to prevent solver cliffs, nondeterminism, and unsoundness over effectful/overloaded guards.
5. **Filtering `for` loops:** Precluded for bare `for P in xs`; future filtering requires explicit distinct syntax.
6. **`Float` literal/range patterns:** Excluded unless a canonical static `Float` identity law is separately ratified in `type.static-value`.

### 6.3 Normative Specification Amendment Map

| Document | Action | Summary of Change |
|---|---|---|
| `docs/spec/lang/matching/README.md` *(new owner)* | **Create** | Canonical normative home for Telos pattern matching: grammar, recursive pattern semantics, coverage/exhaustiveness, guards, `matches`/`not matches`, and site contracts. |
| `docs/spec/lang/typing/type-tests.md` | **Amend §28.1** | Generalize `name is T` to `P is T` + shorthand `is T`, lock `CallableTypeNoUnion` `|` precedence and `(P is T) is U` grouping, and cross-reference `matches` flow parity. |
| `docs/spec/lang/dispatch/surfaces.md` | **Amend** | Register infix `matches` / `not matches` alongside `is`, `===`, and `understands` outside the routed `Any` surface; clarify dot-send `.matches(_)` remains ordinary non-refining behavior. |
| `docs/spec/lang/dispatch/selectors.md` | **Amend** | Add wildcard-base selector pattern syntax (`#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_...`, `#...`), clarify `#"..."` for literal `"..."` symbol, and define selector-pattern coverage/refinement. |
| `docs/spec/lang/dispatch/typed-dispatch.md` | **Amend §5** | Specify `Site::Sel` / `invocation.selector` exact vs `S::Pick<P>` refinement, single-arm vs multi-arm narrowing, and `ROOT-PROXY-LOCAL` closed-surface exhaustiveness. |
| `docs/spec/lang/typing/type/type.reflection-pattern.md` | **Amend** | Retire stale "no integer literal patterns" / "no guard syntax" deferred notes; add discrete range, selector-pattern, and `matches` laws aligned with `T1063–T1078`. |
| `docs/spec/lang/product/decomposition-and-reflection.md` | **Confirm / cross-link** | Confirm `...` discard rest on nominal products and link to `docs/spec/lang/matching/` for Tuple/Record rest rules (zero `Pack`). |
| `docs/spec/lang/objects/characters.md` | **Amend** | Cross-reference `Char` discrete range patterns and surrogate-gap exclusion. |
| `docs/workflow/plans/language/matching/*` | **Supersede C0/D10/deferred gates** | Record closure of Q1–Q3, Q5–Q8, and retirement of `D-N10` ("no guards") and stale `Pack` references. |

---

## 7. Normative Diagnostic Catalog

| Diagnostic Code | Severity | Trigger |
|---|---|---|
| `pattern.float-literal-unsupported` | Error | `Float` literal or range in pattern position. |
| `pattern.interpolated-string` | Error | Interpolated string literal in pattern position. |
| `pattern.range-domain-mismatch` | Error | Range endpoints have mismatched or non-discrete types. |
| `pattern.empty-range` | Error | `a..b` with `a >= b`, `a..=b` with `a > b`, or `..'\u{0}'`. |
| `pattern.singleton-range` | Warning | `a..=a` where exact literal `a` suffices. |
| `pattern.nominal-binding-rest` | Error | `*rest` / `**rest` / `***rest` used on a nominal product (suggest `...`). |
| `pattern.chained-type-test` | Error | Unparenthesized `P is T is U` (suggest `(P is T) is U` or guard). |
| `pattern.negated-type-test` | Error | `is not T` or `P is not T` in pattern position. |
| `pattern.type-union-parens` | Error | Ambiguous `P is A \| B` / `is A \| B` (suggest `is (A \| B)` or `is A \| is B`). |
| `pattern.or-binding-mismatch` | Error | OR-pattern alternatives declare different binding-name sets. |
| `pattern.duplicate-binding` | Error | Same variable name bound more than once in one alternative. |
| `pattern.duplicate-key` | Error | Duplicate Tuple label, Record `FieldKey`, or Map static key in one pattern. |
| `pattern.ambiguous-variant` | Error | Bare identifier matches multiple contextual nullary variants (require `Owner::Variant`). |
| `pattern.ambiguous-symbol-or-selector` | Error | Bare `#name` against dual `Symbol \| Selector` / `Any` scrutinee. |
| `pattern.type-test-always-true` | Warning | Redundant `is T` where `R_i <: T` is statically proven. |
| `match.guard-non-bool` | Error | Guard expression does not have static type `Bool`. |
| `match.guard-always-false` | Warning | Guard statically proven `false`; arm unreachable. |
| `match.guard-always-true` | Warning | Guard statically proven `true`; guard redundant. |
| `match.non-exhaustive` | Error | `R_final != Never`; emits authority-filtered round-trippable witnesses. |
| `match.unreachable-arm` | Warning | Arm or OR-alternative has `Space(P) & R_i == Never`. |
| `match.coverage-blocked` | Error | Required coverage/membership proof is `Blocked`. |
| `matches.binding-not-allowed` | Error | Variable binding, Record/Tuple pun shorthand, or named rest inside `matches`/`not matches`. |
| `matches.chained` | Error | Chained `matches` / `not matches` expression. |
| `matches.negation-order` | Error | `x matches not P` (suggest `x not matches P` or `not (x matches P)`). |
| `matches.always-true` / `matches.always-false` | Warning | Statically constant `matches` / `not matches` test. |

---

## 8. Discriminating Conformance Matrix (Specification Acceptance)

Every rule requires semantic + static + runtime + `.telosc` artifact-roundtrip conformance tests distinguishing it from rejected alternatives:

1. **Literals & Ranges:** `Int` `0` does not match `Float` `0.0` on `Number`; `-0` is redundant after `0`; `"\u{61}"` is redundant after `"a"`; arbitrary-precision `BigInt` ranges work beyond `i64`; `..0`, `0`, `1..` exhausts `Int`; `'a'..='z'` + complement exhausts `Char` across the surrogate gap; user `==` override never affects literal matching.
2. **Products & Nesting:** Closed `{a}` vs `{a, opt}` exhausts `{a: Int, opt?: String}`; `{a}` fails on `{a: 1, b: 2}` while `{a, ...}` and `{a, **rest}` succeed; `{a, **rest}` preserves optional fields and captured row tails (`T0714`); wide 30-optional-field Record coverage completes without exponential blowup; Tuple `(a: x, b: y)` rejects `(b: 2, a: 1)` (ordered labeled lane); `(a, *pos, k: v, **lab)` preserves both lanes; nominal `Account {id, name}` ignores slot-only `_passwordHash` and rejects `**rest`; nested failure inside `Ok([1, (a, 2)])` rolls back `a`.
3. **Type-Test Patterns:** `[h, *t] is List<Int>` rejects erased `Any` without witness, accepts reified `List<Int>`, refines `h: Int, t: List<Int>`; `is Int | is String` and `f is (Int) -> Int | g is (String) -> String` parse as OR-patterns; `n is (Int | String)` binds `n: Int | String`; `(x is A) is B` refines to `A & B` while `x is A is B` errors; runtime `TestOf<B>` does not satisfy exhaustiveness.
4. **OR Patterns:** `Ok(x) | Error(x)` joins `x: Int | String`; GADT equalities present in only one alternative do not leak; mismatched binding in an unreachable alternative still errors.
5. **Guards:** Guard runs only after `P` succeeds; `false` guard rolls back staged bindings and tries next arm without re-evaluating scrutinee; runtime guard never satisfies exhaustiveness; `if a is Int and b is Int` refines arm body; outer-variable mutation in guard invalidates outer refinements; open `TDR-0106` guard predicate in runtime code fails with `proof.refinement.open_runtime_condition`.
6. **Selectors & Interception:** `match invocation.selector` on closed `Store` proves exhaustiveness with zero wildcard while rejecting `#toString` as `Impossible` (`ROOT-PROXY-LOCAL`); single-arm `#get(_)` reduces `Arm::Arguments` to `(String,)` and `Arm::Result` to `Option<String>`; multi-arm `#format(_)` narrows via `invocation.arguments`; `#_=(_) | #[...]=(_)` + `#_ | #_(...) | #[...]` exhausts open `Selector`; `#name` on `Any` diagnoses Symbol/Selector ambiguity; binary operator selector `#+(_)` matches binary `+`, distinct from unary getter `#-`.
7. **`matches` / `not matches`:** `x matches Some(_)` and `y matches {a: 3, b: _}` execute without dispatching `matches(_)`; `if opt matches None { ... }` and `if rec matches {a: 3, b: _} { ... }` parse cleanly without control-header `{` collision; `if x matches (Account {id: 1, ...}) { ... }` and `if x matches Account {id: 1, ...} then ...` work cleanly; `x matches Some(v)` and `y matches {a: 3, b}` error; `if opt not matches None { opt.value }` refines `opt` to exact `Option::Some`; side effect in `f() matches _` runs once even when statically constant.
8. **Collections & Sites:** `[h, *t]` works identically across `List`, `Array`, and `Vector` in static and runtime evaluation, preserving owner family for `t`; `[0..]` vs `[0, ...]` vs `[...]` distinguish cleanly; `Map {}` matches empty map only while `Map {#a: 1}` matches supersets; `for (a, 1) in xs` raises on mismatch; `let (Ok(x) | Error(x)) = res` succeeds while `let Ok(x) = res` errors; `let (a, b) = dynVal` performs checked dynamic boundary check.

---

## 9. Audit Log (Discrepancies Found & Resolved Against Live Codebase & Specs)

1. **Removed nonexistent surface `&` type-intersection syntax:** Verified `TypeAnnotationExpr` (`telos-ast/src/ast.rs:1474`) has no infix `&`; updated `PatternTypeTarget` to `CallableTypeNoUnion` (retiring the incomplete `pipe_starts_type_pattern_alternative` heuristic at `parser.rs:2792`), fixed callable-return `|` precedence (`f is (Int) -> (Int | String)`), and replaced `P is (T & U)` with explicit grouping `(P is T) is U` or guard `x is T if x is U`.
2. **Resolved control-header `{` ambiguity for `if`/`while` + `matches`:** Verified `parse_if` / `parse_while` / `parse_expr_without_trailing_closures` (`parser.rs:10359`, `11125`, `12540`); aligned named braced patterns in brace-delimited control headers with `RecordConstruction`'s existing `trailing_closures_enabled == false` rule so `if opt matches None { ... }` and `if rec matches { a: 3, b: _ } { ... }` never misparse.
3. **Fixed operator selector spelling:** Verified against `surfaces.md:133`, `bilateral-operators.md:51`, and `parser.rs:13358`; corrected `#+`, `#==`, `#<=>` to `#+(_)`, `#==(_)`, `#<=>(_)` (`Method` with 1 positional slot) while keeping unary `#-`, `#~` as `Getter`.
4. **Resolved `#...`, `#name=`, and `#[...]=` live parser collisions:** Flagged `parse_standalone_symbol_punctuation` (`parser.rs:13506`) consuming `#...` as `"..."` and `parse_selector_spec_body` (`parser.rs:13380`) using `#name=...`; locked `#...` as `SelectorPattern.everything` (`#"..."` for literal symbol `"..."`) and unified `#name=` / `#[...]=` with `selectors.md`.
5. **Tightened `ParenOrTuplePattern` EBNF & ordered-label semantics:** Replaced loose entry list with exact two-lane EBNF enforcing positional-before-labeled and single-tail rules; explicitly contrasted order-sensitive `Tuple` labeled lane (`TDR-0111`) with unordered `Record` keys (`T0703`) and gave exact remainder types (incl. preserved optionality and `T0714` captured row tails).
6. **Reconciled `surfaces.md` `Any.matches(_)` and `ROOT-PROXY-LOCAL`:** Added `docs/spec/lang/dispatch/surfaces.md` to the amendment map; documented that reserved `Any` root selectors never enter `Intercept<S>` and are excluded from closed-surface exhaustiveness; added multi-arm `Intercept<S>` refinement (`typed-dispatch.md` §5) and exact-slot wildcard-base selector patterns (`#_()`, `#_(_)`, `#_(_, debug)`).
7. **Added bounded optional-Record splitting, `BigInt`/String normalization, and bare-identifier resolution rules:** Prevented $2^N$ blowup on wide optional Records, required `BigInt` interval bounds (`-0 == 0`), clarified `Record` bracketed vs `Map` unbracketed static keys, locked bare-identifier precedence (no outer-variable equality), and distinguished typed irrefutable `let` from `Dynamic` checked-boundary destructuring (`ADR-0046`) and `const` static irrefutability.
