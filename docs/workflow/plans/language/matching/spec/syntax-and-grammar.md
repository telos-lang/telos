# Surface Grammar, Precedence & Disambiguation

- **Owns:** Complete EBNF for `match`, `matches` / `not matches`, `if let`, `while let`, `for`, `let`/`const`, and recursive `Pattern` syntax; operator precedence; lexical disambiguations; bare-identifier resolution order.
- **Related chapters:** [README.md](README.md), [evaluation-and-sites.md](evaluation-and-sites.md), [type-tests-and-or-patterns.md](type-tests-and-or-patterns.md), [selectors-and-interception.md](selectors-and-interception.md), [match-predicate.md](match-predicate.md).

---

## 1. Site-Level Surface Grammar

### 1.1 `match` Expression

```ebnf
MatchExpr       ::= "match" ScrutineeExpr "{" Newline* MatchArm* "}"
MatchArm        ::= Pattern MatchGuard? "=>" Newline* MatchArmBody (Newline | ";")*
MatchGuard      ::= "if" Expr
MatchArmBody    ::= LexicalBlock
                  | ThrowStmt
                  | ReturnStmt
                  | Expr
```

- `ScrutineeExpr` parses with trailing closures and bare `Path { ... }` record construction disabled (mirroring `parse_expr_without_trailing_closures`), so `{` unambiguously opens the arm block.
- `MatchGuard` is arm-level only. In `P1 | P2 if cond => body`, the guard attaches to the entire OR-pattern `(P1 | P2)`.
- Because `if` is a reserved keyword that cannot begin a pattern continuation, `Pattern MatchGuard? "=>"` is LL(1) unambiguous.

### 1.2 `matches` and `not matches` Expressions

```ebnf
MatchTestExpr   ::= ComparisonExpr "matches" Pattern
                  | ComparisonExpr "not" "matches" Pattern
```

- Precedence sits at the comparison/equality tier (same tier as `is`, `is not`, `in`, `not in`, `understands`), binding tighter than `and` / `or` and looser than arithmetic, range, and postfix/call expressions.
- Non-chaining: `a matches P matches Q`, `a matches P is Bool`, `a < b matches P`, and `a matches P == true` are syntax errors (`matches.chained`); parenthesize as `(a matches P) == true`.
- `x matches not P` is rejected (`matches.negation-order`) with a diagnostic directing the author to `x not matches P` or `not (x matches P)`.
- `Pattern` on the right-hand side parses the complete `Pattern` grammar (including top-level `|`, discrete ranges, `is T`, and selectors) and terminates naturally before `and`, `or`, `then`, `else`, `)`, `]`, `}`, `,`, `;`, or statement-ending newline.

### 1.3 Other Pattern Sites

```ebnf
IfLetExpr       ::= "if" "let" Pattern ( ":" TypeForm )? "=" ControlHeaderExpr ConditionalConsequent ConditionalAlternative?
WhileLetExpr    ::= "while" "let" Pattern ( ":" TypeForm )? "=" ControlHeaderExpr LoopBody
ForLane         ::= Pattern ( "at" Ident )? "in" Expr
LetBinding      ::= "let" "mut"? Pattern ( ":" TypeForm )? "=" Expr
ConstBinding    ::= "const" Pattern ( ":" TypeForm )? "=" Expr
```

`IfLetExpr`, `WhileLetExpr`, `ForLane`, `LetBinding`, and `ConstBinding` do not admit arm guards (`if cond`). Use `if let P = e` followed by a nested condition or `match`.

---

## 2. Recursive `Pattern` Grammar (Normative EBNF)

```ebnf
Pattern         ::= OrPattern

OrPattern       ::= TypeTestPattern ( "|" Newline* TypeTestPattern )*

TypeTestPattern ::= "is" PatternTypeTarget
                  | PatternAtom ( "is" PatternTypeTarget )?

(* Proper non-union type form, OR runtime binding/path of static type TestOf<B>.
   Inside delimiters `(...)`, `<...>`, `{...}`, full TypeForm (including `|`) is admitted. *)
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

IntLiteralPat   ::= "-"? IntToken                         (* exact arbitrary-precision Int; no `--` *)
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
                  | "(" Pattern ")"                       (* Grouping — never a 1-tuple *)
                  | "(" "..." ","? ")"                    (* Complete open any-tuple: equivalent to (***_) *)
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
                  | Ident                                 (* Shorthand for `Ident: Ident` — always binds *)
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
                  | Path TypeArgs? "{" NominalRecordBody? "}"   (* disabled directly before control `{`; see §3.4 *)
                  | Path TypeArgs? "::" Ident VariantSuffix?    (* e.g. Option<Int>::Some(x), Owner::Case* *)
                  | Ident "*"                                   (* Contextual whole variant family: Case* *)
                  | Ident                                       (* Contextual nullary variant OR binding; see §3.7 *)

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
                  | Ident                                       (* Shorthand `Ident: Ident` — always binds *)
```

---

## 3. Normative Disambiguation Rules

### 3.1 `|` Precedence: OR-Patterns vs Union Types (`MATCH-I13`)

`OrPattern` sits strictly above `TypeTestPattern`. `PatternTypeTarget` parses `CallableTypeNoUnion` and never consumes a bare top-level `|`. This replaces any ad-hoc `| ident is` lookahead heuristic:

- `is Int | is String` parses as `(is Int) | (is String)`.
- `n is Int | Ok(n)` parses as `(n is Int) | Ok(n)`.
- `f is (Int) -> Int | g is (String) -> String` parses as `(f is (Int) -> Int) | (g is (String) -> String)`.
- `x matches is Int | Some(_)` parses as `x matches ((is Int) | Some(_))`.
- Union targets inside `is` require parentheses: `n is (Int | String)` and `f is (Int) -> (Int | String)`.
- Inside `<...>`, `(...)`, and `{...}`, full `TypeForm` (including `|`) remains active: `xs is List<Int | String>` and `{ a: Int | String }` need no extra parentheses.
- Writing `n is Int | String` or `is Int | String` produces diagnostic `pattern.type-union-parens` suggesting `is (Int | String)` for a union target or `is Int | is String` for an OR-pattern.

### 3.2 Chained `is` and Negated `is not` in Patterns

- **No unparenthesized chaining:** `P is T is U` is a syntax error (`pattern.chained-type-test`). Because Telos `TypeAnnotationExpr` has no infix `&` intersection syntax, testing two proper types simultaneously uses either explicit grouping `(P is T) is U` (outer `is U` runs first, then inner `P is T`, refining to semantic `Subject & U & T`) or an arm guard (`x is T if x is U`).
- **No `is not` in patterns:** `is not T` and `P is not T` are syntax errors (`pattern.negated-type-test`). Express negation through arm ordering, `P if x is not T => ...`, or `x is not T` / `x not matches is T`.

### 3.3 Grouping vs Empty, 1-Element, and Open Tuples

- `()` is `Unit` (`Tuple<>`).
- `(P)` is always pattern grouping, never a 1-element tuple. Grouping controls precedence in `(P1 | P2) is T`, `(P is T) is U`, and control-header braced patterns.
- `(P,)` is a 1-positional tuple pattern; `(label: P)` is a 1-labeled tuple pattern.
- `(...)` alone is the complete open tuple pattern (equivalent to `(***_)`), matching `tuple-and-record-typing.md` §6.
- `(..., k: v)` opens the positional lane before a labeled lane (`(*_, k: v)`).

### 3.4 Control-Header Braced-Block Disambiguation (`if` / `while` + `matches`)

Inside a brace-delimited control header where a trailing `{` opens the control body (`if ... {`, `while ... {`, `match ... {` without `then`), a `{` immediately following a `Path` or `Path<Args>` does **not** attach as a nominal braced product or `Map` pattern — matching Telos's existing `trailing_closures_enabled == false` rule for `RecordConstruction` expressions:

```telos
// Unambiguous without parens: `{` opens the `if` / `while` body
if opt matches None { handleEmpty() }
while state matches Idle { poll() }

// Unambiguous without parens: bare `{` starts the Record pattern atom itself
if rec matches { a: 3, b: _ } { handleRec() }
if rec matches {} { handleEmptyRec() }

// Named braced patterns in brace-delimited headers: parenthesize OR use `then`
if item matches (Account { id: 1..=10, ... }) { grant(item) }
if item matches (State {}) { reset() }
if headers matches (Map { "accept": _ }) { negotiate() }
if item matches Account { id: 1..=10, ... } then grant(item)

// Outside brace-delimited control headers: no parens needed
let ok = item matches Account { id: 1..=10, ... }
match item { Account { id: 1..=10, ... } => grant(item), _ => () }
```

### 3.5 `..` / `..=` (Range) vs `...` (Structural Discard Rest)

`..` (`Token::DotDot`), `..=` (`Token::DotDotEqual`), and `...` (`Token::DotDotDot`) are distinct tokens:

- `[0..]` — 1-element sequence whose single element matches the `Int` range `0..`.
- `[0, ...]` — sequence of length `>= 1` starting with `0` and discarding trailing elements.
- `[...]` — any recognized sequence of length `>= 0`.
- Bare `..` is never a valid pattern (use `_`).

### 3.6 Interpolated Strings and Float Literals

- Interpolated strings (`"hi \(name)"`) are syntax errors in pattern position (`pattern.interpolated-string`).
- `Float` literals and `Float` ranges (`3.14`, `-0.0`, `0.0..1.0`) are compile errors (`pattern.float-literal-unsupported`).

### 3.7 Deterministic Bare-Identifier Resolution

A bare identifier `ident` (not followed by `(`, `{`, `::`, `*`, or `is`) resolves in one fixed order:

1. If the established scrutinee domain determines a single unambiguous contextual nullary variant named `ident` → `Variant` singleton pattern.
2. If multiple contextual nullary variants named `ident` apply ambiguously → compile error `pattern.ambiguous-variant` (require `Owner::Variant`).
3. Otherwise:
   - In binding-allowed sites (`match`, `if let`, `while let`, `for`, `let`, `const`) → fresh variable binding `Binding(ident)`.
   - In binding-free sites (`matches`, `not matches`) → compile error `matches.binding-not-allowed` (hint: `_` or `Owner::Variant`).

Additional binding rules:

- Patterns **never** compare against outer runtime variables or `const` bindings by bare name. Write a guard (`x if x == limit`) to compare against an existing value.
- Record shorthand `{ name }` and Tuple pun `(_: name)` **always** introduce a variable binding `name` (never contextual nullary variants) and are therefore always rejected in `matches` / `not matches`.

### 3.8 Neutral Parsing of Nominal Products vs Variants

Bare `Name(...)`, `Name { ... }`, and applied `M.Name<T>(...)` / `M.Name<T> { ... }` are parsed neutrally without capitalization heuristics. Semantic resolution classifies the target into a canonical nominal `Product` or closed-sum `Variant` (see [products-sums-and-collections.md](products-sums-and-collections.md)). Ambiguous targets are compile errors.

### 3.9 Selector Literal & Pattern Lexical Rules

- No whitespace may appear between `#` and the selector/symbol body.
- Binary operator selectors carry their positional slot: `#+(_)`, `#==(_)`, `#!=(_)`, `#<=>(_)` (`SelectorKind::Method`). Unary operator selectors without arguments (`#-`, `#~`) denote `SelectorKind::Getter`.
- `#...` denotes the universal selector pattern (`SelectorPattern.everything`), superseding bare punctuation `#...`; a literal symbol spelled `"..."` uses quoted symbol syntax `#"..."`.
- `#name=` (`NamedAccessors`) and `#[...]=` (`AnySubscript`) are accepted uniformly in `#`-prefixed selector literals and patterns (retiring `#name=...`).
- `#name` ambiguity between `Symbol` and getter `Selector` is resolved semantically from the scrutinee domain (see [selectors-and-interception.md](selectors-and-interception.md) §2).
