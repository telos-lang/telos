# Track 1 Plan: Surface Syntax, AST & Selector Algebra

- **Program:** Telos Pattern Matching Completion (`MATCHING`)
- **Track:** Track 1 — Surface Syntax, AST & Selector Algebra
- **Status:** Patch-grade implementation plan (Planning only; verified against live checkout)
- **Owned Crates / Primary Files:**
  - `telos-common/src/selector.rs`, `telos-common/tests/selector.rs`, `telos-common/tests/family_selector_patterns.rs`
  - `telos-ast/src/{ast.rs, error.rs, lexer.rs, parser.rs, selector.rs, structural_hash.rs}`
  - `telos-ast/tests/{match_syntax.rs, match_patterns.rs, family_selector_syntax.rs, parser.rs, lexer.rs, record_field_key.rs}`
  - Coordinated fixture/test migrations: `telos-core/tests/fixtures/language/arithmetic/relations_sameness_matches_understands.telos`, `telos-core/tests/core/collections/symbol_selector.rs`, `packages/telos-parser/verification/normalize-reference.rs` (see Coordinator escalations)
- **Owned Normative Spec Chapters (`docs/workflow/plans/language/matching/spec/`):**
  - `syntax-and-grammar.md` (full)
  - `literals-and-ranges.md` (lexical/AST syntax & normalization boundaries)
  - `products-sums-and-collections.md` (surface syntax & AST shapes; zero `Pack` per `TDR-0111`)
  - `type-tests-and-or-patterns.md` (`P is T`, `is T`, `CallableTypeNoUnion` `|` precedence, `(P is T) is U`)
  - `selectors-and-interception.md` (§1 lexical/structural selector-pattern syntax & `telos-common` algebra)
  - `match-predicate.md` (§§1–2 `matches` / `not matches` syntax, precedence, non-chaining, control-header `{` disambiguation, legacy `RelationOp::Matches` retirement)
  - `diagnostics-and-conformance.md` (syntax-owned diagnostics & surface conformance rows)
- **Owned Invariants:**
  - Primary owners: `MATCH-I07` (syntax/AST distinction of closed vs `...` vs `*`/`**`/`***`), `MATCH-I08` (ordered two-lane `Tuple` vs unordered `Record`, zero `Pack`), `MATCH-I13` (top-level `|` OR-pattern vs `CallableTypeNoUnion`), `MATCH-I18` (canonical `(SelectorBasePattern, SelectorKindPattern, SlotPattern)` algebra & 5-way partition), `MATCH-I19` (`Expr::MatchTest` compiler-owned non-chaining `matches` / `not matches`, retirement of `RelationOp::Matches`), `MATCH-I20` (unified recursive `Pattern` AST shared across all sites).
  - Enablers for downstream tracks: `MATCH-I01`, `MATCH-I06` (lexer Unicode escape normalization & `Float` rejection), `MATCH-I12`, `MATCH-I14`, `MATCH-I15` (`MatchArm.guard`), `MATCH-I16` (`SelectorPatternIntersection::Unrepresentable` preservation), `MATCH-I21` (`StructuralHash` precision for all new AST/selector fields).
- **Owned Diagnostic Codes:**
  - `pattern.float-literal-unsupported`
  - `pattern.interpolated-string`
  - `pattern.range-domain-mismatch` (parser for literal/mixed-domain ranges; mirrored defensively in Track 2)
  - `pattern.chained-type-test`
  - `pattern.negated-type-test`
  - `pattern.type-union-parens` (parser for unmistakable type-only RHS after `TypeTest |`; Track 2 for bare `Ident` resolving to a type in scope)
  - `matches.chained`
  - `matches.negation-order`
- **Owned Conformance Rows:**
  - Primary syntax/algebra rows: `MC-LIT-02`, `MC-LIT-03` (lexer `\u{HEX}`), `MC-LIT-06`, `MC-PROD-05`, `MC-PROD-06`, `MC-TYPE-02`, `MC-TYPE-03`, `MC-TYPE-04`, `MC-SEL-04` (algebra/5-way partition), `MC-SEL-06`, `MC-PRED-01` (AST/retirement), `MC-PRED-03`, `MC-COL-02`, `MC-COL-03` (AST `Map {}` vs `Map {...}`).

---

## Part I — Live-Codebase Exploration Report

### 1. Verified Live Inventory

#### 1.1 `telos-ast` Live State

| File | Verified Live Symbols & Line Ranges | Current Capabilities & Gaps |
|---|---|---|
| `telos-ast/src/ast.rs` | `TypeAnnotationExpr` (`1474–1560`), `RecordKeySyntax` (`2010–2042`), `Pattern` (`3107–3189`), `TuplePatternEntry` (`3192–3210`), `VariantPattern` (`3235–3267`), `RecordPatternEntry` (`3269–3294`), `MapPatternEntry` / `MapPatternKey` (`3296–3311`), `Expr` (`3360–3557`), `MatchExpr` / `MatchArm` / `MatchArmBody` (`3563–3594`), `RelationOp` (`3683–3688`), `SelectorSpecSyntax` / `ExactSelectorSyntax` / `SelectorPatternSyntax` (`4049–4160`), `SymbolLiteralKind` (`4169–4198`), `TypeTestExpr` (`4486–4498`) | `Pattern` currently has 11 variants (`Wildcard`, `Char`, `Name`, `TypeTest { name: String, ... }`, `Tuple { entries }`, `List { elements, rest: Option<Box<Pattern>> }`, `Variant`, `QualifiedProduct`, `Or`, `Record { entries, rest: Option<Box<Pattern>> }`, `Map { entries }`). Missing: `Bool`, `Int`, `String`, `Symbol`, `Selector`, `Range`, general `inner: Box<Pattern>` + `implicit_wildcard` on `TypeTest`, two-lane `Tuple` rests (`*`/`**`/`***`/`...`) and `punned: bool`, `Record` `...` vs `**rest` and `shorthand: bool`, `List` `...` vs `*rest`, `Map` `rest_range` + negative `Int` + `Bool` keys, generic `owner` on `VariantPattern`, `MatchArm.guard`, `Expr::MatchTest`. Legacy `RelationOp::Matches` still present (`3685`). `SelectorPatternSyntax` stores `base: String` + `is_subscript: bool` + non-optional `gap_range: SourceRange` (`4066–4076`). |
| `telos-ast/src/token.rs` | `Token` (`44–312`), `StringSegment` (`321–336`), `LexicalError` (`345–425`) | Already has distinct `Token::DotDot`, `Token::DotDotEqual`, `Token::DotDotDot`, `Token::Asterisk`, `Token::DoubleAsterisk`, `Token::TripleAsterisk`, `Token::Is`, `Token::Not`, `Token::If`, `Token::Then`, `Token::Match`, `Token::FatArrow`, `Token::Hash`, `Token::QuotedSymbol(String)`, `Token::Char(char)`, `Token::Int { digits, radix }`, `Token::Float(f64)`, `Token::String(String)`, `Token::StringInterp(Vec<StringSegment>)`, `Token::Underscore`. `matches` is NOT a lexer keyword (remains `Token::Identifier("matches")`). |
| `telos-ast/src/lexer.rs` | `next_token` (`295–365`), `scan_number_body` (`415–555`), `decode_multiline_body` (`978–1095`), `scan_string` (`1113–1195`), `scan_character_escape` (`1249–1306`), `scan_quoted_symbol` (`1311–1380`), `scan_operator` (`1405–1450`) | `..`, `..=`, `...` (`1435–1437`) and `***`/`**`/`*` (`1410–1412`) lex cleanly. `5..6` keeps `Token::Int("5")`, `Token::DotDot`, `Token::Int("6")` (`475–508`). `#"..."` lexes directly as `Token::QuotedSymbol(literal)` (`358`). **LIVE BUG FOUND:** `scan_string` (`1145–1190`), `decode_multiline_body` (`1030–1068`), and `scan_quoted_symbol` (`1340–1370`) only decode `\"`, `\\`, `\n`, `\t`, `\r` — they do **not** decode `\u{HEX}` (unlike `scan_character_escape` at `1249–1306`), so `MC-LIT-03` (`"\u{61}"`) currently fails lexing with `LexicalError::InvalidEscape`. |
| `telos-ast/src/error.rs` | `SyntaxError` (`28–36`), `SyntaxErrorKind` (`122–347`), `SyntaxErrorKind::code` (`351–397`) | Structured `SyntaxErrorKind::code()` already emits spec-style hyphenated codes (`type-test.legacy-is-bang`, `type-test.chained`, `data.retired-type-data`, `attr.deriving.*`). Missing pattern/matches syntax error kinds. |
| `telos-ast/src/parser.rs` | `parse_union_type` (`2761`), `pipe_starts_type_pattern_alternative` (`2792–2803`), `parse_callable_type` (`2805`), `parse_paren_type` (`2828–3120`), `parse_postfix_type` (`3294`), `parse_type_atom` (`4202`), `parse_pattern`..`parse_list_pattern` (`4683–5262`), `parse_expr_without_trailing_closures` (`10359`), `parse_range` (`10452`), `parse_binary` (`10715–10815`), `parse_is` (`10875–10945`), `parse_call` (`11015–11145`), `parse_named_selector_spec` (`11809`), `parse_callable_reference_subscript` (`11896`), `parse_property_name` (`12403`), `parse_if` (`12540`), `parse_while` (`12713`), `parse_match_expression` (`12738–12800`), `parse_selector_spec_body` (`13293–13445`), `parse_standalone_symbol_punctuation` (`13500–13510`), `exact_symbol_kind` (`14084`), `contextual_relation_op` (`14150`) | Several live bugs and gaps verified (listed in §1.3). |
| `telos-ast/src/selector.rs` | `exact_symbol_spelling` (`12–28`), `selector_from_exact_variant_pattern` (`238`), `selector_pattern_from_variant_pattern` (`250`) | Uses `telos_common::selector::*`. |
| `telos-ast/src/structural_hash.rs` | `Pattern` (`1607–1661`), `TuplePatternEntry` (`1663–1678`), `VariantPattern*` (`1680–1705`), `RecordPatternEntry` / `MapPattern*` (`1706–1725`), `Expr` (`1910–1935`), `MatchExpr` / `MatchArm` (`1938–1955`), `RelationOp` (`1965–1980`), `SelectorPatternSyntax` (`2188`), `SelectorKindPattern` (`2634–2653`), `SelectorPattern` (`2655`) | Must hash every new AST/selector variant and discriminant bit (including `Map` `rest_range.is_some()`, `Record` `shorthand`, `Tuple` `punned`, `SelectorPatternSyntax` `gap_range.is_some()`, `MatchArm.guard`, `Expr::MatchTest`). |
| `telos-ast/Cargo.toml` | `autotests = false`; `[[test]] name = "integration"` (`tests/integration.rs`) and `name = "trait_syntax"` | Dependencies: only `thiserror` and `telos-common` (no `num-bigint`). |

#### 1.2 `telos-common` Live State

| File | Verified Live Symbols & Line Ranges | Current Capabilities & Gaps |
|---|---|---|
| `telos-common/src/selector.rs` | `SelectorKind` (`12–19`), `SelectorBase` (`21–25`), `SelectorSlot` (`27–31`), `Selector` (`33–38`), `SelectorDomain` (`44–261`, `278–391`), `SurfaceRestDomain` (`395–483`), `SelectorScope` (`487–523`), `SelectorKindPattern` (`525–531`), `SelectorPattern` (`533–540`, `883–1225`), `SelectorPatternIntersection` (`546–551`), `SelectorError` (`553–576`), `selector_kind_pattern_mask` (`842–856`), `selector_pattern_contains` (`861–874`), unit tests (`1465–1846`) | `SelectorPattern.base` is `SelectorBase` (`Named \| Subscript`), lacking wildcard `Any`. `SelectorKindPattern` has `AnyNamed \| NamedAccessors \| AnySubscript \| Exact(SelectorKind)`, lacking universal `Any`. `SelectorPattern::new` rejects `!has_gap` except for `NamedAccessors`, preventing gapless wildcard-base patterns (`#_`, `#_=(_)`, `#_()`, `#_(_)`). Multiple live algebra bugs found (listed in §1.3). |
| `telos-common/Cargo.toml` | Dependencies: `thiserror` only | Zero heavy dependencies; auto-discovered integration tests `tests/selector.rs` and `tests/family_selector_patterns.rs`. |

#### 1.3 Verified Live Bugs & Collisions Discovered

1. **Lexer missing `\u{HEX}` in double-quoted & quoted-symbol strings (`telos-ast/src/lexer.rs:1145-1190, 1030-1068, 1340-1370`):** `"\u{61}"` fails with `LexicalError::InvalidEscape`, blocking `MC-LIT-03`.
2. **`Map` pattern `#"quoted"` key misclassified as `String` (`telos-ast/src/parser.rs:5055-5058`):** `Token::QuotedSymbol(name)` produces `MapPatternKey::String(name)` instead of `MapPatternKey::Symbol(name)`!
3. **`parse_pattern_label` unreachable `Token::Hash` + `Token::QuotedSymbol` arm (`telos-ast/src/parser.rs:4976`):** `#"..."` lexes directly as `Token::QuotedSymbol`, never `Token::Hash` followed by `Token::QuotedSymbol`.
4. **`CallableTypeNoUnion` leak inside `parse_paren_type` (`telos-ast/src/parser.rs:2833, 2989`):** Both `() -> T` and `(params) -> T` call `parse_type_after_arrow()` -> `parse_union_type()`, which swallows top-level `|` in `f is (Int) -> Int | g is (String) -> String` (`MC-TYPE-03`) unless `allow_union_return: bool` is threaded through `parse_paren_type`.
5. **Pattern chained/negated `is` diagnostic mismatch (`telos-ast/src/parser.rs:4754, 4759`):** `n is not Int` emits unstructured `SyntaxErrorKind::Message` (`"syntax.message"`), and `n is Int is String` emits `SyntaxErrorKind::ChainedTypeTest` (`"type-test.chained"`) instead of spec `"pattern.negated-type-test"` and `"pattern.chained-type-test"`.
6. **Lost shorthand / pun distinction in AST (`telos-ast/src/parser.rs:5015, 5190`):** `{ name }` and `(_: name)` desugar identically to `{ name: name }` and `name: name`, erasing the mandatory-binding rule (`syntax-and-grammar.md` §3.7, `match-predicate.md` §3) when `name` matches a contextual nullary variant like `None`.
7. **Control-header `{` vs `then` hazard (`telos-ast/src/parser.rs:12561, 12729`):** `parse_if`/`parse_while` unconditionally set `trailing_closures_enabled = false` before seeing `then`, and `parse_tuple_pattern` never re-enables it inside `(...)`. Without an explicit header-aware rule, both `if item matches (Account { ... }) { ... }` and `if item matches Account { ... } then ...` break.
8. **`#...` collision & `#name=...` vs `#name=` / `#[...]=` asymmetry (`telos-ast/src/parser.rs:13293–13445, 13506`):** `parse_standalone_symbol_punctuation` swallows `#...` as getter `Exact("...")`; `parse_selector_spec_body` accepts retired `#name=...` while rejecting `#name=` and `#[...]=` (even though `parse_named_selector_spec:11850` and `parse_callable_reference_subscript:11906` already accept `name=` and `[...]=`).
9. **`telos-common` `SelectorPattern` algebra bugs (`telos-common/src/selector.rs`):**
   - `SelectorPattern::intersection` (`1106–1118`): `!self.has_gap` rejects `NamedAccessors` (`#foo=`), so `foo=.intersection(foo=)` and `foo=.intersection(foo)` erroneously return `Unrepresentable` instead of `Pattern(foo=)` / `Pattern(foo)`.
   - `selector_pattern_contains` (`865–869`): returns `false` for `contains(foo..., foo=)` because `!candidate.has_gap` requires `Exact(kind)`.
   - `try_decode_pattern` (`1169–1177`): `strip_suffix('=')` does not check `looks_like_named_base(base)`, mis-decoding operator strings like `"=="` or `"!="` as `Named("="), NamedAccessors`.
   - `try_decode_pattern("foo=...")` (`1179`, tested at `1491`): strips `"..."` leaving `Named("foo="), AnyNamed` rather than a setter pattern, colliding with `encode()` of `Exact(Setter)` with `has_gap: true` (`893`).
   - `SelectorDomain::intersects` (`217–219`): compares `self.fixed.base != pattern.base` directly and omits `SelectorKindPattern::Any`.
10. **Artifact wire-tag collision (`telos-compiler-artifact/src/executable/semantic.rs:545–580`):** `PortableSurfaceRestDomainV1::read` peeks `u8 == 2` to distinguish `Declared` from `LegacyPattern(SelectorPatternV1)` (which starts with `SelectorBaseV1`: `0 => Named, 1 => Subscript`). Adding tag `2 => Any` directly to `SelectorBaseV1` would corrupt `PortableSurfaceRestDomainV1` decoding! (Escalated to Track 4 & Coordinator.)
11. **Zero `Pack` pattern remnants verified (`TDR-0111`):** No `Pattern::Pack` variant exists in `telos-ast/src/ast.rs` (only call-argument `PackItem`/`PackLabel` and type-level `TypePackRemainderSyntax`/`TypePackExpansionSyntax`, which are distinct from retired proper `Pack` patterns).

---

### 2. Reuse vs Refactor vs Delete/Retire Matrix

| Component | Disposition | Rationale & Live Reference |
|---|---|---|
| `Token::DotDot`, `DotDotEqual`, `DotDotDot`, `Asterisk`, `DoubleAsterisk`, `TripleAsterisk`, `Hash`, `QuotedSymbol`, `Char`, `Int`, `Float`, `String`, `StringInterp`, `Is`, `Not`, `If`, `Then`, `Match`, `FatArrow` | **REUSE** | Already lexed cleanly in `telos-ast/src/token.rs` & `lexer.rs`. Keep `matches` contextual (`Token::Identifier("matches")`) — verified live `.telos` files use `let matches = ...` and `obj.matches(...)`. |
| `scan_string`, `decode_multiline_body`, `scan_quoted_symbol` | **REFACTOR** | Share Unicode `\u{HEX}` (and `\0`) escape decoding with `scan_character_escape` (`telos-ast/src/lexer.rs:1249–1306`) so `MC-LIT-03` normalizes `"\u{61}"` to `"a"`. |
| `Pattern::Wildcard`, `Char`, `Name`, `QualifiedProduct`, `Or` | **REUSE** | Keep intact; extend `Pattern` with `Bool`, `Int`, `String`, `Symbol`, `Selector`, `Range`. |
| `Pattern::TypeTest` | **REFACTOR** | Generalize `name: String` (`ast.rs:3121`) -> `inner: Box<Pattern>` + `implicit_wildcard: bool` to support `P is T`, `is T`, and `(P is T) is U`. |
| `Pattern::Tuple` / `TuplePatternEntry` | **REFACTOR** | Replace flat `entries: Vec<TuplePatternEntry>` (`ast.rs:3136`) with explicit two-lane fields (`positionals`, `positional_rest`, `labeled`, `labeled_rest`, `complete_rest`) + `TupleLabeledPatternEntry { punned }` + `TuplePatternRest`. |
| `Pattern::Record` / `RecordPatternEntry` | **REFACTOR** | Change `rest: Option<Box<Pattern>>` -> `Option<RecordPatternRest>` (`Discard \| Capture`); add `shorthand: bool` to `RecordPatternEntry` (`ast.rs:3269`). |
| `Pattern::List` | **REFACTOR** | Change `rest: Option<Box<Pattern>>` -> `Option<SequencePatternRest>` (`Discard \| Capture`). |
| `Pattern::Map` / `MapPatternKey` | **REFACTOR** | Add `rest_range: Option<SourceRange>` (`Map {}` vs `Map {...}`); add `negative: bool` to `MapPatternKey::Int` and `MapPatternKey::Bool(bool)`; fix `QuotedSymbol` bug (`parser.rs:5055`). |
| `VariantPattern` / `VariantPatternArgument` | **REFACTOR** | Upgrade `owner: Option<StaticSymbolRef>` (`ast.rs:3236`) -> `owner: Option<TypeAnnotation>` so `Option<Int>::Some(x)` parses; add `punned: bool` to `VariantPatternArgument`. |
| `MatchArm` | **REFACTOR** | Add `guard: Option<MatchGuard>` (`ast.rs:3571`). |
| `Expr::MatchTest` | **NEW** | Dedicated `MatchTestExpr { subject, negated, pattern, op_range, range }` (`ast.rs`). |
| `RelationOp::Matches` | **DELETE / RETIRE** | Retired per `match-predicate.md` §1 (`ast.rs:3685`, `parser.rs:10778, 14152, 14540`, `structural_hash.rs:1973`). |
| `pipe_starts_type_pattern_alternative` | **DELETE / RETIRE** | Replaced completely by `CallableTypeNoUnion` (`parser.rs:2765, 2767, 2792–2803`). |
| `Token::DotDotDot => "..."` in `parse_standalone_symbol_punctuation` | **DELETE / RETIRE** | Superseded by universal selector pattern `#...` (`parser.rs:13506`); literal `"..."` symbol uses `#"..."`. |
| `#name=...` setter-pattern syntax | **DELETE / RETIRE** | Superseded by `#name=` (`NamedAccessors`) and `#name=(_)` (`Exact(Setter)`) (`parser.rs:13380`, `telos-common/src/selector.rs:893, 1491`). |
| `SelectorPattern` & `SelectorKindPattern` (`telos-common`) | **REFACTOR** | Keep `SelectorBase` untouched on `Selector`; introduce `SelectorBasePattern { Named, Subscript, Any }` on `SelectorPattern.base`; add `SelectorKindPattern::Any`; add `everything()`, `as_exact_selector()`, `is_subset_of()`, `universal_kind_mask()`, `covers_all_selectors()`; fix `intersection()`, `try_decode_pattern()`, `SelectorDomain::intersects()`. |
| `SelectorPatternSyntax` (`telos-ast`) | **REFACTOR** | Replace `base: String` + `is_subscript: bool` with `base: SelectorPatternBaseSyntax { Named, Subscript, Wildcard }` and `gap_range: Option<SourceRange>`. |

---

### 3. Workspace-Wide Blast-Radius Audit

Every downstream crate impacted by Track 1 AST and `telos-common` changes has been mapped from live source:

| Change | Exact Workspace Consumers (Verified via `rg`) | Impact & Owner Track |
|---|---|---|
| **`Pattern` new variants & field refactors** (`TypeTest`, `Tuple`, `Record`, `List`, `Map`, `Variant.owner`, `Bool`, `Int`, `String`, `Symbol`, `Selector`, `Range`) | **41 files outside `telos-ast`:** `telos-semantic/src/checker/{pattern.rs, statement.rs, context.rs, static_body.rs}`, `telos-semantic/src/checker/coverage/{pattern.rs, usefulness.rs}`, `telos-semantic/src/source_index/{builder.rs, occurrence.rs}`, `telos-semantic/src/{advisory/flow.rs, phase_evidence.rs, expectations.rs, module_bindings.rs, static_callable.rs, static_eval/machine.rs, cli_derive_plan.rs, db/static_fingerprint.rs, session.rs}`, `telos-core/src/compiler/lib/{patterns.rs, mod.rs, match_expr.rs, loops.rs, product_opt.rs}`, `telos-core/src/compiler/attributes.rs`, `telos-core/src/modules/semantic_lowering.rs`, `telos-modules/src/interface.rs`, `telos-lsp/src/{completion.rs, navigation.rs, inlay_hints.rs}` | Track 2 (semantic/source_index/static_eval), Track 3 (coverage/LSP), Track 4 (compiler/lowering). |
| **`MatchArm.guard` addition** | Pattern-match destructuring of `MatchArm { .. }` across `telos-semantic/src/{checker/expression.rs, advisory/analyzer.rs, source_index/builder.rs, source_index/occurrence.rs, static_eval/machine.rs, phase_evidence.rs, static_callable.rs, expectations.rs}`, `telos-core/src/compiler/lib/{match_expr.rs, product_opt.rs}`, `telos-core/src/modules/semantic_lowering.rs`, `telos-lsp/src/{navigation.rs, semantic_tokens.rs}` | Track 2, Track 3, Track 4. |
| **`Expr::MatchTest` addition** | Mirrors `Expr::TypeTest` (**18 files outside `telos-ast`:** `telos-semantic/src/{checker/expression.rs, checker/flow/predicate.rs, advisory/analyzer.rs, artifact/operational.rs, phase_evidence.rs, source_index/builder.rs, source_index/occurrence.rs, static_callable.rs, static_eval/machine.rs}`, `telos-core/src/compiler/{attributes.rs, lib/expr.rs, lib/product_opt.rs}`, `telos-core/src/modules/semantic_lowering.rs`, `telos-lsp/src/semantic_tokens.rs`) | Track 2 (typing/flow/static_eval), Track 3 (LSP), Track 4 (lowering/opt). |
| **`RelationOp::Matches` removal** | **4 files outside `telos-ast`:** `telos-semantic/src/checker/expression.rs:9997`, `telos-core/src/compiler/lib/expr.rs:4230`, `packages/telos-parser/verification/normalize-reference.rs:44`, plus live test `telos-ast/src/parser.rs:14540`. | Track 1 (`telos-ast`), Track 2 (`expression.rs`), Track 4 (`expr.rs`), Coordinator (`packages/telos-parser`). |
| **Live `.telos` files using infix `matches`, `#...`, or `#name=...`** | 1. `telos-core/tests/fixtures/language/arithmetic/relations_sameness_matches_understands.telos:30-34`: lines 30 & 32 (`"abc" matches "abc"` / `"def"`) remain valid; **line 34** `(#+(_) matches SelectorPattern(#+...))` breaks because RHS is now a `Pattern`, not an expression (must migrate to `(#+(_) matches #+...)` and/or `SelectorPattern(#+...).matches(#+(_))`).<br>2. `packages/telos-parser/{src/grammar/expressions.telos:375,390,506, tests/differential_test.telos:179,184}`: self-hosted parser tests legacy `a matches b` as a comparison chain.<br>3. `telos-core/tests/core/collections/symbol_selector.rs:25`: asserts `#... == #"..."` (must migrate: `#...` is now universal `SelectorPattern`, not `Symbol("...")`).<br>4. `telos-ast/tests/{parser.rs:592, family_selector_syntax.rs:463, lexer.rs:531}`: `#...` as punctuation symbol & `#name=...`.<br>5. All other `.telos` hits (`packages/universe/src/{any.telos, selector.telos}`, `packages/cli/`, `packages/semver/`, `packages/telos-semantic/`, `packages/weave*`) are variable names `matches` or method `.matches(...)` — **unaffected** because `matches` stays contextual! | Track 1 updates `telos-ast` tests; Track 4 updates `telos-core` fixture/test; Coordinator rules on `packages/telos-parser`. |
| **`SelectorPattern.base: SelectorBasePattern` & `SelectorKindPattern::Any`** | **Exact consumer set (16 implementation files outside `telos-common`):** `telos-ast/src/{ast.rs, parser.rs, structural_hash.rs}`, `telos-core/src/heap/selector_pattern.rs:45-55`, `telos-core/src/primitive/{selector_pattern.rs:216, family.rs:50,219-236}`, `telos-core/src/vm/send.rs:196,2840-2930,3516`, `telos-core/src/artifact/{materialize.rs:1531, project.rs:316, semantic.rs:3172, semantic_materialize.rs:1344}`, `telos-compiler-artifact/src/{executable/constant.rs:89-116, executable/semantic.rs:545-580, semantic/type_store.rs:359-361, semantic/world.rs:3818-3838,9395-9425}`, `telos-type-meta/src/type_node.rs:240-266`, `telos-semantic/src/types/{row.rs:842, projection.rs:311, artifact.rs:2005-2066}`, `telos-semantic/src/metadata/{export.rs, import.rs:48-96}`, `telos-semantic/src/artifact/{export.rs:4902, import.rs:5012, denotation_import.rs:260}`, `telos-semantic/src/traits.rs:260`, `telos-semantic/src/advisory/analyzer.rs:698`, `telos-modules/src/{interface.rs:913, compiler_artifact.rs:322,450,509}`. **Note:** Keeping `SelectorBase` unchanged on exact `Selector` leaves all ~150+ `Selector.base` sites untouched! | Track 1 (`telos-common`, `telos-ast`), Track 2/3 (`telos-semantic`), Track 4 (`telos-core`, `telos-compiler-artifact`, `telos-type-meta`, `telos-modules`). |

---

## Part II — Architectural & Patch-Grade Implementation Plan

### 1. Implementation Authority Contract (`AGENTS.md`)

- **FIXED (must preserve verbatim):**
  1. `matches` stays a contextual identifier (`Token::Identifier("matches")`), never a reserved lexer keyword.
  2. `RelationOp::Matches` is deleted; `Expr::MatchTest` is the sole AST node for `x matches P` and `x not matches P`.
  3. `PatternTypeTarget` parses `CallableTypeNoUnion` with top-level `|` forbidden both after `PostfixType` and after `->` in callable types; `pipe_starts_type_pattern_alternative` is deleted.
  4. `Pattern::Tuple` enforces strict two-lane ordering (positionals before labeled; at most one positional rest, at most one labeled rest, complete `***` mutually exclusive with lane-local rests); `()` is empty `Tuple<>`; `(P)` is grouping; `(...)` is complete discard rest. Proper `Pack` patterns remain absent (`TDR-0111`).
  5. `RecordPatternEntry.shorthand`, `TupleLabeledPatternEntry.punned`, `VariantPatternArgument.punned`, and `Pattern::Map.rest_range` preserve exact surface distinctions required by semantic rules (`{ name }` / `(_: name)` always bind; `Map {}` vs `Map {...}`).
  6. `SelectorBase` on exact `Selector` remains `{ Named(String), Subscript }`. `SelectorPattern.base` uses `SelectorBasePattern { Named(String), Subscript, Any }`, and `SelectorKindPattern` adds `Any`.
  7. `SelectorPattern::intersection` never returns `Empty` when a shorter crossing selector exists — it must return `SelectorPatternIntersection::Unrepresentable` (`MATCH-I16`).
  8. Exact spec diagnostic code strings in `SyntaxErrorKind::code()`: `pattern.float-literal-unsupported`, `pattern.interpolated-string`, `pattern.range-domain-mismatch`, `pattern.chained-type-test`, `pattern.negated-type-test`, `pattern.type-union-parens`, `matches.chained`, `matches.negation-order`.
  9. `StructuralHash` hashes every semantically significant new AST/selector field (never raw spans) so incremental fingerprints remain exact (`MATCH-I21`).

- **MECHANICALLY FLEXIBLE (implementer may adapt locally):**
  - Private helper function names and decomposition inside `telos-ast/src/parser.rs`, `lexer.rs`, and `telos-common/src/selector.rs`.
  - Whether `Pattern::Tuple` fields live inline on the enum variant or in a `TuplePattern` struct (as long as the exact fields and helpers match Track 2/3/4 contracts).
  - Exact prose wording of `#[error(...)]` messages in `SyntaxErrorKind` provided every required guidance hint from `diagnostics-and-conformance.md` §1 is included and `code()` is exact.
  - Private helper methods on `SelectorPattern` / `SelectorBasePattern` (e.g., `has_zero_slots`, `slots_combined`).

- **VERIFY-FIRST (check before editing each file):**
  - Verify `telos-ast/src/parser.rs` line offsets and any concurrent edits before applying patches (checkout has unrelated modified files per `git status --short`).
  - Confirm Coordinator ruling on `PortableSurfaceRestDomainV1` tag allocation (`telos-compiler-artifact/src/executable/semantic.rs:545–580`) and `a matches P is Bool` before finalizing cross-track codec/parser tests.
  - Verify `telos-ast/tests/snapshots/` insta snapshots only change where deliberately updated (e.g., if `lexer.rs:531` is kept or updated).

---

### 2. Detailed Data-Structure & Algorithm Designs

#### 2.1 `telos-common/src/selector.rs` — Selector Algebra

##### Types & Constructors
```rust
/// Structural base matcher for a [`SelectorPattern`].
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SelectorBasePattern {
    Named(String),
    Subscript,
    Any,
}

impl From<SelectorBase> for SelectorBasePattern {
    fn from(base: SelectorBase) -> Self {
        match base {
            SelectorBase::Named(name) => Self::Named(name),
            SelectorBase::Subscript => Self::Subscript,
        }
    }
}

impl SelectorBasePattern {
    pub fn as_exact(&self) -> Option<SelectorBase> {
        match self {
            Self::Named(name) => Some(SelectorBase::Named(name.clone())),
            Self::Subscript => Some(SelectorBase::Subscript),
            Self::Any => None,
        }
    }
    pub fn as_named(&self) -> Option<&str> {
        match self {
            Self::Named(name) => Some(name.as_str()),
            Self::Subscript | Self::Any => None,
        }
    }
    pub fn is_any(&self) -> bool { matches!(self, Self::Any) }
    pub fn matches(&self, base: &SelectorBase) -> bool {
        match (self, base) {
            (Self::Any, _) => true,
            (Self::Named(a), SelectorBase::Named(b)) => a == b,
            (Self::Subscript, SelectorBase::Subscript) => true,
            _ => false,
        }
    }
    pub fn is_subset_of(&self, container: &Self) -> bool {
        match (self, container) {
            (_, Self::Any) => true,
            (Self::Named(a), Self::Named(b)) => a == b,
            (Self::Subscript, Self::Subscript) => true,
            _ => false,
        }
    }
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Any, x) | (x, Self::Any) => Some(x.clone()),
            (Self::Named(a), Self::Named(b)) if a == b => Some(Self::Named(a.clone())),
            (Self::Subscript, Self::Subscript) => Some(Self::Subscript),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SelectorKindPattern {
    Any,             // #... (all 5 SelectorKinds; requires SelectorBasePattern::Any)
    AnyNamed,        // #name..., #_... (Getter | Setter | Method)
    NamedAccessors,  // #name=, #_= (Getter | Setter)
    AnySubscript,    // #[...]= (SubscriptGet | SubscriptSet)
    Exact(SelectorKind),
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SelectorPattern {
    pub base: SelectorBasePattern,
    pub kind: SelectorKindPattern,
    pub prefix: Box<[SelectorSlot]>,
    pub suffix: Box<[SelectorSlot]>,
    pub has_gap: bool,
}
```
Update `SelectorError::IncompatiblePatternKind { base: SelectorBasePattern, kind: SelectorKindPattern }` and add convenience constructors on `SelectorPattern`:
- `pub fn everything() -> Self` (`base: Any, kind: Any, prefix: [], suffix: [], has_gap: true`).
- `pub fn wildcard_named(kind: SelectorKindPattern, prefix, suffix, has_gap) -> Result<Self, SelectorError>` (for `#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_...`).
- `pub fn as_exact_selector(&self) -> Option<Selector>` — returns `Some(Selector)` iff `!self.has_gap`, `SelectorKindPattern::Exact(kind) = self.kind`, `let Some(base) = self.base.as_exact()`, and `self.suffix.is_empty()`. (Protects `row.rs` & `projection.rs` from misreading `#_()`, `#_(_)`, `#_`, `#_=(_)` as single exact selectors!)

##### Formation Invariants Enforced by `SelectorPattern::new`
1. `validate_slots(&prefix)?`, `validate_slots(&suffix)?`, no `Label` in `prefix` combined with `Positional` in `suffix`, and `prefix.len() + suffix.len() <= u8::MAX as usize`.
2. Canonical `(base, kind, has_gap)` admissibility table:
   - `(Named(name), AnyNamed)`: `validate_named_base(name)?`, `name != "_"`, `prefix.is_empty() && suffix.is_empty() && has_gap`.
   - `(Named(name), NamedAccessors)`: `validate_named_base(name)?`, `name != "_"`, `prefix.is_empty() && suffix.is_empty() && !has_gap`.
   - `(Named(name), Exact(Method))`: `validate_named_base(name)?`, `name != "_"`, `has_gap == true` (gapless named exact uses `SelectorPattern::exact`).
   - `(Named(_), Exact(Getter | Setter))`: rejected by `new` (exact getter/setter uses `SelectorPattern::exact`; retired `#name=...`).
   - `(Subscript, AnySubscript | Exact(SubscriptGet | SubscriptSet))`: `has_gap == true`.
   - `(Any, Any)`: `prefix.is_empty() && suffix.is_empty() && has_gap`.
   - `(Any, AnyNamed)`: `prefix.is_empty() && suffix.is_empty() && has_gap`.
   - `(Any, NamedAccessors | Exact(Getter | Setter))`: `prefix.is_empty() && suffix.is_empty() && !has_gap`.
   - `(Any, Exact(Method))`: `has_gap == true` (any prefix/suffix) OR `!has_gap && suffix.is_empty()` (`#_()`, `#_(_)`, `#_(_, debug)`).
   - All other `(base, kind)` pairs (notably `(Any, AnySubscript | Exact(SubscriptGet | SubscriptSet))` and `(Named(_), Any)`) return `Err(SelectorError::IncompatiblePatternKind { base, kind })`, guaranteeing canonical uniqueness.

##### Matching, Containment, Intersection & 5-Way Partition Algorithms
1. **`matches(&self, selector: &Selector) -> bool`**:
   - Check `self.base.matches(&selector.base)`.
   - Check `selector_kind_pattern_mask(&self.kind) & exact_kind_bit(selector.kind) != 0`.
   - For named-only kinds (`AnyNamed | NamedAccessors | Exact(Getter | Setter | Method)`), require `matches!(selector.base, SelectorBase::Named(_))`.
   - If `matches!(selector.kind, SelectorKind::Getter | SelectorKind::Setter)`: require `selector.slots.is_empty()` and return `true` (slot checks don't apply to `AnyNamed`/`Any`/`NamedAccessors`/`Exact(Getter|Setter)`).
   - For slotted kinds: require `(self.has_gap && selector.slots.len() >= min_len) || (!self.has_gap && selector.slots.len() == min_len)` and `starts_with(&self.prefix)` and `ends_with(&self.suffix)`.
2. **`is_subset_of(&self, container: &SelectorPattern) -> bool`** (public):
   - Require `self.base.is_subset_of(&container.base)` and `mask(self.kind) & !mask(container.kind) == 0`.
   - If `mask(self.kind) & SLOTTED_KINDS_MASK == 0` (only `Getter`/`Setter`/`NamedAccessors`): return `true`.
   - If `matches!(container.kind, SelectorKindPattern::Any | SelectorKindPattern::AnyNamed)`: return `true` (by invariant, `container` has empty `prefix`/`suffix` and `has_gap`).
   - Otherwise both are slotted:
     - `!self.has_gap && !container.has_gap`: `combined(self) == combined(container)`.
     - `!self.has_gap && container.has_gap`: `let s = combined(self); s.len() >= container.prefix.len() + container.suffix.len() && s.starts_with(&container.prefix) && s.ends_with(&container.suffix)`.
     - `self.has_gap && !container.has_gap`: `self.prefix.len() + self.suffix.len() == u8::MAX as usize && combined(self) == combined(container)`.
     - `self.has_gap && container.has_gap`: `self.prefix.starts_with(&container.prefix) && self.suffix.ends_with(&container.suffix)`.
3. **`intersection(&self, other: &SelectorPattern) -> SelectorPatternIntersection`**:
   - Step 1: `let Some(base) = self.base.intersect(&other.base) else { return Empty; };`
   - Step 2: `let mask = selector_kind_pattern_mask(&self.kind) & selector_kind_pattern_mask(&other.kind);`
     - If `mask == 0` -> `Empty`.
     - `let Some(kind) = selector_kind_pattern_from_mask(mask) else { return Unrepresentable; };`
     - Canonicalize `base`: if `mask & SUBSCRIPT_KINDS_MASK != 0 && mask & NAMED_KINDS_MASK == 0`, force `base = SelectorBasePattern::Subscript`.
   - Step 3 (zero-slot kinds only: `mask & SLOTTED_KINDS_MASK == 0`):
     - Return `Pattern(SelectorPattern { base, kind, prefix: Box::default(), suffix: Box::default(), has_gap: false })`. (Fixes live `NamedAccessors` bug!)
   - Step 4 (mixed zero-slot + slotted kinds: `kind` is `Any` or `AnyNamed`):
     - Both inputs necessarily have empty prefix/suffix and `has_gap == true`; return `Pattern(SelectorPattern { base, kind, prefix: Box::default(), suffix: Box::default(), has_gap: true })`.
   - Step 5 (pure slotted kinds: `Exact(Method | SubscriptGet | SubscriptSet)` or `AnySubscript`):
     - Both `!has_gap`: equal combined slots -> `Pattern(base, kind, slots, [], false)`, else `Empty`.
     - Exactly one `!has_gap` (`fixed`) and one `has_gap` (`gapped`): if `fixed` matches `gapped`'s slot constraints -> `Pattern(base, kind, fixed_slots, [], false)`, else `Empty`.
     - Both `has_gap`:
       - Prefix or suffix elementwise conflict -> `Empty`.
       - Pick `longer_prefix` and `longer_suffix`.
       - If `longer_prefix` has a `Label` and `longer_suffix` has a `Positional` -> `Empty`.
       - If one directly contains the other's slot pattern (`p1.starts_with(p2) && s1.ends_with(s2)` or symmetric) -> `Pattern(base, kind, narrower_p, narrower_s, true)`.
       - Crossing check: let `min_len = (p1.len() + s1.len()).max(p2.len() + s2.len())`, `concat_len = longer_prefix.len() + longer_suffix.len()`. For every `len` in `min_len..concat_len.min(u8::MAX as usize + 1)`: construct candidate `slots[0..len]` by overlaying `longer_prefix` on `[0..P]` and `longer_suffix` on `[len - S..len]`; if every overlapping index agrees AND `validate_slots(&slots).is_ok()`, a shorter valid selector satisfies both -> return **`Unrepresentable`**.
       - If no shorter valid selector exists and `concat_len <= u8::MAX as usize`: return `Pattern(base, kind, longer_prefix, longer_suffix, true)`.
       - Else (`concat_len > 255` and no shorter valid selector exists): return `Empty`.
4. **Universal 5-Way Partition Helpers**:
   - `pub const UNIVERSAL_KIND_MASK: u8 = 0b11111;`
   - `pub fn universal_kind_mask(&self) -> u8` (returns exact bitmask for `#...` = `0b11111`, `#_...` = `0b00111`, `#_=` = `0b00011`, `#_` = `0b00001`, `#_=(_)` = `0b00010`, `#_(...)` = `0b00100`, `#[...]=` = `0b11000`, `#[...]` = `0b01000`, `#[...]=(_)` = `0b10000`; `0` for all narrower patterns).
   - `pub fn covers_all_selectors<'a>(patterns: impl IntoIterator<Item = &'a SelectorPattern>) -> bool`
   - `pub fn witness_for_kind_bit(bit: u8) -> Option<SelectorPattern>` (maps each missing bit `1,2,4,8,16` directly to `#_`, `#_=(_)`, `#_(...)`, `#[...]`, `#[...]=(_)` for Track 3 witness generation!).
5. **`encode()` & `try_decode_pattern(text)` & `is_exact_selector_syntax(text)`**:
   - `encode()`:
     - `(Any, Any)` -> `"..."`
     - `(Any, AnyNamed)` -> `"_..."`
     - `(Any, NamedAccessors)` -> `"_="`
     - `(Any, Exact(Getter))` -> `"_"`
     - `(Any, Exact(Setter))` -> `"_=(_)"`
     - `(Any, Exact(Method))` -> `format!("_({slots})")`
     - `(Named(n), NamedAccessors)` -> `format!("{n}=")`
     - `(Named(n), AnyNamed)` -> `format!("{n}...")`
     - `(Named(n), Exact(Method))` -> `format!("{n}({slots})")`
     - `(Subscript, AnySubscript)` -> `format!("[{slots}]=")`
     - `(Subscript, Exact(SubscriptGet))` -> `format!("[{slots}]")`
     - `(Subscript, Exact(SubscriptSet))` -> `format!("[{slots}]=(_)")`
   - `try_decode_pattern(text)`:
     - Check `"..."` -> `everything()`.
     - Check `"_..."` -> `(Any, AnyNamed, [], [], true)`.
     - Check `"_"` -> `(Any, Exact(Getter), [], [], false)`.
     - Check `"_=(_)"` -> `(Any, Exact(Setter), [], [], false)`.
     - Check `"_="` -> `(Any, NamedAccessors, [], [], false)`.
     - Check `text.strip_prefix("_(")` + `strip_suffix(')')`: if inner contains `"..."`, parse with `parse_pattern_slots_strict` -> `(Any, Exact(Method), p, s, true)`; else parse with `parse_slots_strict` -> `(Any, Exact(Method), slots, [], false)`.
     - Check `[...]`, `[...]=(_)`, `[...]=` (existing subscript paths).
     - Check `text.strip_suffix('=')` **guarded by `looks_like_named_base(base)`** -> `(Named(base), NamedAccessors, [], [], false)`.
     - Check `text.strip_suffix("...")` guarded by `!base.is_empty() && !base.ends_with('=') && !base.contains('(') && !base.contains(')')` -> `(Named(base), AnyNamed, [], [], true)`.
     - Otherwise named method pattern `head(inner)` with gap.
   - `is_exact_selector_syntax(text)`: `!is_selector_pattern_syntax(text) && !text.contains("...") && Selector::try_decode_exact(text).is_ok()`.
6. **`SelectorDomain` updates (`telos-common/src/selector.rs:155-260`)**:
   - In `SelectorDomain::intersects`: replace `self.fixed.base != pattern.base` with `!pattern.base.matches(&self.fixed.base)`, and admit `SelectorKindPattern::Any` alongside `AnyNamed | Exact(Method)`.
   - Verify `SelectorDomain::is_within_pattern` and `SelectorDomain::restrict` work identically for wildcard-base patterns (`#...`, `#_...`, `#_(...)`, `#_(_)`, `#_(_, ...)`).
7. **`rebase_selector_pattern` (`telos-common/src/selector.rs:1229`)**:
   - Return `Err(SelectorError::SubscriptAliasUnsupported)` for `Subscript` and a new `SelectorError::WildcardBaseAliasUnsupported` (or `InvalidSyntax`) for `SelectorBasePattern::Any`.

---

#### 2.2 `telos-ast/src/ast.rs` — Complete Pattern, MatchArm, MatchTest & Selector AST

```rust
#[derive(Debug, Clone)]
pub enum Pattern {
    /// `_` wildcard matching any value and binding nothing.
    Wildcard { range: SourceRange },
    /// Exact `Bool` literal (`true` / `false`).
    Bool { value: bool, range: SourceRange },
    /// Exact `Char` Unicode scalar literal.
    Char { value: char, range: SourceRange },
    /// Exact arbitrary-precision `Int` literal (`0`, `-7`, `0xFF`, `1_000`).
    /// Canonical `BigInt` normalization (`-0 == 0 == 0x0`) occurs in semantic analysis.
    Int {
        digits: String,
        radix: u32,
        negative: bool,
        range: SourceRange,
    },
    /// Exact non-interpolated UTF-8 `String` literal (escapes normalized by lexer).
    String { value: String, range: SourceRange },
    /// Quoted symbol literal `#"..."` — strictly a `Symbol` pattern (never a `Selector`).
    Symbol { value: String, range: SourceRange },
    /// `#`-prefixed exact selector, bare `#name` (disambiguated semantically between
    /// `Symbol` and getter `Selector`), or selector pattern (`#render(...)`, `#_=(_)`, `#...`).
    Selector {
        spec: SelectorSpecSyntax,
        range: SourceRange,
    },
    /// Discrete `Int` or `Char` range pattern (`a..b`, `a..=b`, `..b`, `..=b`, `a..`).
    Range {
        lower: Option<PatternRangeEndpoint>,
        upper: Option<PatternRangeEndpoint>,
        inclusive: bool,
        op_range: SourceRange,
        range: SourceRange,
    },
    /// Bare identifier (contextual nullary variant or variable binding; §3.7).
    Name { name: String, range: SourceRange },
    /// Positive type-test pattern `P is T` or prefix shorthand `is T` (`_ is T`).
    TypeTest {
        /// Inner pattern matched after membership succeeds (`Wildcard` for `is T`).
        inner: Box<Pattern>,
        /// `true` for prefix shorthand `is T`, `false` for explicit `P is T` (including `_ is T`).
        implicit_wildcard: bool,
        /// Parsed via `CallableTypeNoUnion` (static proper type or `TestOf<B>` binding/path).
        target: TypeAnnotation,
        op_range: SourceRange,
        range: SourceRange,
    },
    /// Anonymous two-lane ordered `Tuple` pattern (also Unit `()` when empty/no rests,
    /// and open `(...)` when `complete_rest = Some(Discard)`). Zero `Pack` (`TDR-0111`).
    Tuple {
        positionals: Vec<Pattern>,
        positional_rest: Option<TuplePatternRest>,
        labeled: Vec<TupleLabeledPatternEntry>,
        labeled_rest: Option<TuplePatternRest>,
        complete_rest: Option<TuplePatternRest>,
        range: SourceRange,
    },
    /// Recognized sequence pattern (`List`/`Array`/`Vector`): `[p1, ..., pn]`, `[p1, *rest]`, `[p1, ...]`.
    List {
        elements: Vec<Pattern>,
        rest: Option<SequencePatternRest>,
        range: SourceRange,
    },
    /// Closed-sum variant pattern OR neutrally parsed bare `Name(...)` (classified semantically).
    Variant(VariantPattern),
    /// Qualified or applied nominal product pattern (`Account { ... }`, `Pair<Int>(a, b)`, `geometry.Point(x, ...)`).
    QualifiedProduct {
        target: TypeAnnotation,
        shape: Box<Pattern>,
        range: SourceRange,
    },
    /// Disjunctive OR-pattern `P1 | P2 | ...`.
    Or { alternatives: Vec<Pattern>, range: SourceRange },
    /// Anonymous unordered `Record` pattern `{ a, b: p, [k]: p, ... | **rest }`.
    Record {
        entries: Vec<RecordPatternEntry>,
        rest: Option<RecordPatternRest>,
        range: SourceRange,
    },
    /// Explicit `Map` pattern: `Map {}` (`rest_range == None && entries.is_empty()` -> empty map),
    /// `Map { ... }` (`rest_range.is_some() && entries.is_empty()` -> any map), or required-key subset.
    Map {
        entries: Vec<MapPatternEntry>,
        rest_range: Option<SourceRange>,
        range: SourceRange,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternRangeEndpoint {
    Int {
        digits: String,
        radix: u32,
        negative: bool,
        range: SourceRange,
    },
    Char {
        value: char,
        range: SourceRange,
    },
}

#[derive(Debug, Clone)]
pub struct TupleLabeledPatternEntry {
    pub label: String,
    pub label_range: SourceRange,
    pub pattern: Pattern,
    /// `true` for restricted pun `_: ident` (always binds; never a contextual nullary variant).
    pub punned: bool,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub enum TuplePatternRest {
    Discard { range: SourceRange },
    Capture {
        pattern: Box<Pattern>,
        op_range: SourceRange,
        range: SourceRange,
    },
}

#[derive(Debug, Clone)]
pub enum SequencePatternRest {
    Discard { range: SourceRange },
    Capture {
        pattern: Box<Pattern>,
        op_range: SourceRange,
        range: SourceRange,
    },
}

#[derive(Debug, Clone)]
pub enum RecordPatternRest {
    Discard { range: SourceRange },
    Capture {
        pattern: Box<Pattern>,
        op_range: SourceRange,
        range: SourceRange,
    },
}

#[derive(Debug, Clone)]
pub struct RecordPatternEntry {
    pub key: RecordKeySyntax,
    pub pattern: Pattern,
    /// `true` for `{ name }` shorthand (always binds; never a contextual nullary variant).
    pub shorthand: bool,
    pub range: SourceRange,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum MapPatternKey {
    Symbol(String),
    String(String),
    Int { digits: String, radix: u32, negative: bool },
    Bool(bool),
}

#[derive(Debug, Clone)]
pub struct VariantPattern {
    /// Supports both `Option::Some(x)` (`Reference`) and `Option<Int>::Some(x)` (`Application`).
    pub owner: Option<TypeAnnotation>,
    pub base: String,
    pub base_range: SourceRange,
    pub mode: VariantPatternMode,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct VariantPatternArgument {
    pub label: Option<String>,
    pub label_range: Option<SourceRange>,
    pub pattern: Pattern,
    /// `true` for restricted pun `_: ident`.
    pub punned: bool,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<MatchGuard>,
    pub branch: MatchArmBody,
    pub arrow_range: SourceRange,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct MatchGuard {
    pub if_range: SourceRange,
    pub condition: Box<Expr>,
    pub range: SourceRange,
}

/// Compiler-owned `subject matches P` / `subject not matches P` predicate.
#[derive(Debug, Clone)]
pub struct MatchTestExpr {
    pub subject: Expr,
    pub negated: bool,
    pub pattern: Pattern,
    pub op_range: SourceRange,
    pub range: SourceRange,
}

// In `Expr`: add `MatchTest(Box<MatchTestExpr>)`
// In `RelationOp`: REMOVE `RelationOp::Matches` (retain `Binary(BinaryOp)` and `Understands`)

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorPatternBaseSyntax {
    Named(String),
    Subscript,
    Wildcard,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectorPatternSyntax {
    pub base: SelectorPatternBaseSyntax,
    pub kind: SelectorKindPattern,
    pub prefix: Vec<SelectorSlotSyntax>,
    pub suffix: Vec<SelectorSlotSyntax>,
    pub gap_range: Option<SourceRange>,
    pub base_range: SourceRange,
    pub range: SourceRange,
}
```
Helper methods to provide on AST types for Track 2/3 ergonomics:
- `SelectorSpecSyntax::is_ambiguous_symbol_or_getter(&self) -> bool`: `matches!(self, Self::Exact(e) if e.kind == SelectorKind::Getter && !e.is_subscript)`.
- `Pattern::is_unit_tuple(&self) -> bool`: `matches!(self, Self::Tuple { positionals, positional_rest: None, labeled, labeled_rest: None, complete_rest: None, .. } if positionals.is_empty() && labeled.is_empty())`.
- `TuplePatternRest::is_capture(&self) -> bool`, `RecordPatternRest::is_capture(&self) -> bool`, `SequencePatternRest::is_capture(&self) -> bool`.

---

#### 2.3 `telos-ast/src/parser.rs` — Key Parsing Algorithms & Edge Cases

##### Algorithm A: `CallableTypeNoUnion` (`MATCH-I13`, `MC-TYPE-02`, `MC-TYPE-03`)
1. Delete `pipe_starts_type_pattern_alternative` (`parser.rs:2792–2803`) and its two calls in `parse_union_type` (`2765, 2767`).
2. Add internal parameterized helpers:
   - `parse_callable_type_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation>`
   - `parse_postfix_type_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation>`
   - `parse_type_atom_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation>`
   - `parse_paren_type_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation>`
3. Keep `parse_callable_type(&mut self)` calling `parse_callable_type_impl(true)` and add `parse_callable_type_no_union(&mut self)` calling `parse_callable_type_impl(false)`.
4. Inside `parse_paren_type_impl(allow_union_return)`:
   - Parameters/elements inside `(...)` ALWAYS call `self.parse_type_form()` (unions permitted inside delimiters: `(Int | String)`, `(Int | String) -> Bool`).
   - Return type after `->` (at both `() -> R` line 2834 and `(params) -> R` line 2989) calls `self.parse_type_after_arrow()` when `allow_union_return == true`, and `{ self.skip_newlines(); self.parse_callable_type_no_union()? }` when `allow_union_return == false`!
   - Same rule in `parse_callable_type_impl` for `PostfixType -> R`.
5. Inside `<...>` (`parse_generic_argument`) and `{...}` (`parse_record_type`), full `parse_type_form()` remains unchanged (`List<Int | String>`, `{ a: Int | String }`).

##### Algorithm B: `OrPattern` & `TypeTestPattern` & `pattern.type-union-parens`
1. `parse_or_pattern`:
   ```rust
   let first = self.parse_type_test_pattern()?;
   if !matches!(self.peek(), Token::Pipe) { return Ok(first); }
   let mut alternatives = vec![first];
   while self.eat(&Token::Pipe) {
       self.skip_newlines();
       let prev_is_type_test = matches!(alternatives.last(), Some(Pattern::TypeTest { .. }));
       if prev_is_type_test && self.at_unmistakable_type_only_after_or_pipe() {
           // Consumes the type target for clean recovery and emits `pattern.type-union-parens`
           return Err(self.error_pattern_type_union_parens());
       }
       alternatives.push(self.parse_type_test_pattern()?);
   }
   ```
   - `at_unmistakable_type_only_after_or_pipe()` detects syntactically non-pattern type forms following `TypeTest |`:
     - `any Ident` (`self.is_existential_type_ahead()`)
     - `protocol { ... }` (`self.is_protocol_type_ahead()`)
     - `Self` (bare `Token::Identifier("Self")` not followed by `::` / `(` / `{`)
     - `Path<TypeArgs>` not followed by `::`, `(`, or `{` (e.g., `n is Int | List<String>`)
     - `(...) -> ...` (balanced `(...)` immediately followed by `Token::Arrow`, e.g., `f is Int | (Int) -> String`)
   - Bare `Ident` (e.g., `n is Int | String` vs `is Int | None`): parsed neutrally as `Pattern::Or([TypeTest, Name])` without capitalization heuristics; **Track 2** inspects `Pattern::Or` alternatives following a `TypeTest` and emits `pattern.type-union-parens` whenever the bare `Name` does not resolve to a contextual nullary variant and resolves to a type in scope (leaving `is Int | None` valid!).
2. `parse_type_test_pattern`:
   - If `self.eat(&Token::Is)`:
     - Check `Token::Not` -> `Err(SyntaxErrorKind::PatternNegatedTypeTest)`.
     - Parse `target = self.parse_callable_type_no_union()?`.
     - Check trailing `Token::Is` -> `Err(SyntaxErrorKind::PatternChainedTypeTest)`.
     - Emit `Pattern::TypeTest { inner: Box::new(Pattern::Wildcard { range: op_range }), implicit_wildcard: true, target, op_range, range }`.
   - Else:
     - `atom = self.parse_pattern_atom()?`. (Note: grouped `(P is T)` returns `Pattern::TypeTest` from `parse_pattern_atom`, so outer `is U` legally wraps it as `(P is T) is U`!)
     - If `self.eat(&Token::Is)`:
       - Check `Token::Not` -> `Err(SyntaxErrorKind::PatternNegatedTypeTest)`.
       - Parse `target = self.parse_callable_type_no_union()?`.
       - Check trailing `Token::Is` -> `Err(SyntaxErrorKind::PatternChainedTypeTest)`.
       - Emit `Pattern::TypeTest { inner: Box::new(atom), implicit_wildcard: false, target, op_range, range }`.

##### Algorithm C: Control-Header `{` Disambiguation (`syntax-and-grammar.md` §3.4, `MC-PRED-03`)
1. Add field `in_then_capable_header: bool` (default `false`) to `Parser`.
   - `parse_if` (`12561`) and `parse_while` (`12729`) call `parse_expr_in_then_capable_header()` which sets `trailing_closures_enabled = false` AND `in_then_capable_header = true` (restoring both on exit).
   - `parse_match_expression` (`12741`), `if let` (`12549`), `while let` (`12720`) use `parse_expr_without_trailing_closures()` (`trailing_closures_enabled = false`, `in_then_capable_header = false` for `match`, `true` for `if let`/`while let`).
2. Inside ANY delimited sub-pattern (`parse_tuple_pattern`, `parse_list_pattern`, `parse_record_pattern`, `parse_map_pattern`, `parse_variant_pattern_suffix`), save and temporarily set `trailing_closures_enabled = true` and `in_then_capable_header = false` (always restored on return/error via small closure/guard).
3. Helper `brace_pattern_allowed_in_header(&self) -> bool` called before attaching `{` to `Path TypeArgs?` or `Map` in `parse_identifier_or_variant_pattern`:
   - If `self.trailing_closures_enabled` -> `true`.
   - If `!self.in_then_capable_header` -> `false`.
   - Scan forward from current `Token::LBrace` to its matching `Token::RBrace` (balanced `{`/`}`). If unmatched -> `false`.
   - After that `}`, scan forward at delimiter depth 0 (skipping balanced `(...)`/`[...]`/`{...}`):
     - Return `true` if `Token::Then` is reached.
     - Return `false` on `Token::Else | Token::Semicolon | Token::RBrace | Token::Eof`, or a `Token::Newline` not followed by `Token::Then | Token::Pipe | Token::And | Token::Or`.
4. Result: `if opt matches None { ... }`, `if rec matches { a: 3, b: _ } { ... }`, `if item matches (Account { ... }) { ... }`, `if headers matches (Map { ... }) { ... }`, `if item matches Account { ... } then ...`, and `if headers matches Map { ... } then ...` all parse unambiguously without backtracking.

##### Algorithm D: `matches` / `not matches` in `parse_binary` (`match-predicate.md` §§1–2)
1. Remove `Token::Identifier("matches") => Some(RelationOp::Matches)` from `contextual_relation_op` (`14152`) and remove `RelationOp::Matches` from `parse_binary` (`10778`).
2. Inside `parse_binary` loop (`10725`), gated on `min_prec <= 3`:
   - Recognize `matches` (`Token::Identifier(s) if s == "matches"`) or `not matches` (`Token::Not` followed by `Token::Identifier(s) if s == "matches"`).
   - **Pre-chain check (`matches.chained`):** If `chain_operands.is_some()`, OR if `!self.was_parenthesized(&left)` and `matches!(&left, Expr::TypeTest(_) | Expr::Membership(_) | Expr::IsMembership(_) | Expr::MatchTest(_) | Expr::ComparisonChain(_) | Expr::Binary(b) if matches!(b.op, BinaryOp::Equal | BinaryOp::Same | BinaryOp::NotEqual | BinaryOp::LessThan | BinaryOp::LessThanOrEqual | BinaryOp::GreaterThan | BinaryOp::GreaterThanOrEqual | BinaryOp::Compare))` -> return `Err(SyntaxError { kind: SyntaxErrorKind::MatchesChained, range: op_range })`.
   - Consume `matches` (or `not` + `matches`), `self.skip_newlines()`.
   - **Negation-order check (`matches.negation-order`):** If `matches!(self.peek(), Token::Not)` -> return `Err(SyntaxError { kind: SyntaxErrorKind::MatchesNegationOrder, range })`.
   - Parse `pattern = self.parse_pattern()?`.
   - **Post-chain check (`matches.chained`):** If `self.peek()` is `matches`, `not matches`, `understands`, `in`, `not in`, `==`, `===`, `!=`, `<`, `<=`, `>`, `>=`, `<=>` -> return `Err(SyntaxError { kind: SyntaxErrorKind::MatchesChained, range })`. (Note: `Token::Is` after a bare `PatternAtom` was already consumed into `Pattern::TypeTest` per `TypeTestPattern`; see Coordinator Escalation #2!)
   - Return `left = Expr::MatchTest(Box::new(MatchTestExpr { subject: left, negated, pattern, op_range, range }))`.

##### Algorithm E: Two-Lane `Tuple`, Nominal Products, Variants, `Record`, `List`, `Map`, Ranges, Guards, Selectors
- **Two-lane `Tuple` (`parse_tuple_pattern` & `parse_nominal_tuple_pattern`):**
  - Shared core `parse_tuple_pattern_inner(&mut self, allow_grouping_unwrap: bool, start: usize)`.
  - Handle `()` immediately -> empty `Pattern::Tuple`.
  - Track state `(seen_labeled, positional_rest, labeled_rest, complete_rest)` mirroring `parse_paren_type` (`3022–3106`):
    - `***P` -> `complete_rest = Capture(P)`; reject if any other rest exists or anything follows.
    - `...` as sole item (`(...)` or `(...,)`) -> `complete_rest = Discard`.
    - `...` before labeled entries or at end of positional-only entries -> `positional_rest = Discard`.
    - `...` after labeled entries -> `labeled_rest = Discard`.
    - `*P` -> `positional_rest = Capture(P)` (must precede labeled lane; no duplicates).
    - `**P` -> `labeled_rest = Capture(P)` (must be terminal in labeled lane; no duplicates).
    - `_: ident` -> `TupleLabeledPatternEntry { label: ident, pattern: Name(ident), punned: true, ... }`.
    - `label: P` / `#label: P` / `#"q": P` -> `TupleLabeledPatternEntry { punned: false, ... }`.
    - Positional `P` -> reject if `seen_labeled` or `positional_rest.is_some()` or `complete_rest.is_some()`.
  - If `allow_grouping_unwrap && positionals.len() == 1 && !had_trailing_comma && labeled.is_empty() && positional_rest.is_none() && labeled_rest.is_none() && complete_rest.is_none()` -> return `positionals.pop().unwrap()` (grouping!).
- **`Record` (`parse_record_pattern`):** Accept `...` (`RecordPatternRest::Discard`) or `**P` (`RecordPatternRest::Capture`), mutually exclusive and terminal; set `shorthand: true` when `:` is omitted on a bare symbol key, `false` otherwise.
- **`List` (`parse_list_pattern`):** Skip newlines inside `[...]`; accept `...` (`SequencePatternRest::Discard`) or `*P` (`SequencePatternRest::Capture`), terminal.
- **`Map` (`parse_map_pattern`):** Skip newlines inside `Map { ... }`; accept `...` alone (`Map { ... }`) or trailing `, ...`; accept keys `#ident`, `#"quoted"` (fixed to `MapPatternKey::Symbol`!), `"plain"`, `Int` (including `-Int`), `Bool`; emit `pattern.interpolated-string` on `Token::StringInterp` and `pattern.float-literal-unsupported` on `Token::Float` / `-Float`.
- **Nominal Products & Variants (`parse_identifier_or_variant_pattern`):**
  - Parse `Path`, then if `matches!(self.peek(), Token::Less | Token::ShiftLeft) && self.is_type_arguments_ahead()` parse `TypeArgs`.
  - Check `::` first -> `Pattern::Variant` with `owner: Some(target)` (`Option<Int>::Some(x)`!).
  - Check `Map` + `{` + `brace_pattern_allowed_in_header()` -> `parse_map_pattern`.
  - Check `{` + `brace_pattern_allowed_in_header()` -> `Pattern::QualifiedProduct { target, shape: parse_record_pattern() }`.
  - Check `(`:
    - If bare single identifier (`members.is_empty() && type_args.is_none()`): scan/parse; if `*`/`**`/`***` or two-lane `...` occurs, emit `Pattern::QualifiedProduct { target: Reference(Name), shape: Tuple }` so Track 2 handles two-lane nominal discard and `pattern.nominal-binding-rest`; otherwise emit `Pattern::Variant` (`ExactCall` or `CallablePattern`) with `VariantPatternArgument` supporting `punned: bool` (`_: ident`) and `#label:`/`#"q":`!
    - Else (`M.Point(...)`, `Pair<Int>(...)`): emit `Pattern::QualifiedProduct { target, shape: parse_nominal_tuple_pattern() }`.
  - Check bare `Ident *` -> `VariantPatternMode::WholeFamily`.
  - Else bare `Ident` -> `Pattern::Name`.
- **Match Guards (`parse_match_expression`):**
  - Between `parse_pattern()` and `=>`: if `self.eat_past_newlines(&Token::If)` -> parse `condition = self.parse_expr()?` (`trailing_closures_enabled == true`, since `=>` terminates guard) and construct `MatchGuard { if_range, condition: Box::new(condition), range }`.
  - Call `self.skip_newlines_if_followed_by(&Token::FatArrow)` before `self.expect(&Token::FatArrow, ...)`.
- **Selector Patterns (`parse_selector_spec_body`):**
  - Handle `#[...]`, `#[...]=(_)`, `#[...]=`.
  - Handle `#...` BEFORE `parse_standalone_symbol_punctuation` -> `SelectorPatternBaseSyntax::Wildcard, SelectorKindPattern::Any, gap_range: Some(dot_range)`.
  - Handle `#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(_, debug)`, `#_(...)`, `#_(_, ...)`, `#_(_, ..., debug)`, `#_...`.
  - Handle `#name=`, `#name=(_)`, reject `#name=...` with explicit migration error. (Gate `=` suffix on `looks_like_named_base(&base)` and adjacency `self.prev_end == self.cur_start()`.)

---

### 3. Ordered Implementation Tasks (`T1..T10`) & File Touch Map

Tasks are grouped into 4 coherent buildable slices.

#### Slice 1 — `telos-common` Selector Algebra Foundation
- **T1 (`MODIFY` `telos-common/src/selector.rs`):** Introduce `SelectorBasePattern`, add `SelectorKindPattern::Any`, switch `SelectorPattern.base` to `SelectorBasePattern`, add `everything()`, `wildcard_named()`, `as_exact_selector()`, `is_subset_of()`, `universal_kind_mask()`, `covers_all_selectors()`, `witness_for_kind_bit()`. Fix `intersection()` (including `NamedAccessors` & exact crossing-overlap check), `try_decode_pattern()` (all 23 forms + `looks_like_named_base` guard + `#name=...` retirement), `is_exact_selector_syntax()`, and `SelectorDomain::intersects()`.
- **T2 (`MODIFY` `telos-common/tests/selector.rs`, `telos-common/tests/family_selector_patterns.rs`, `telos-common/src/selector.rs` unit tests):** Update retired `"foo=..."` test cases; add comprehensive unit/integration tests for wildcard-base encode/decode round-trip, exact 5-way partition, `is_subset_of`, crossing `Unrepresentable` vs exact `Pattern` intersection, `SelectorDomain::intersects`/`is_within_pattern`/`restrict` with wildcard bases, and `MC-SEL-04` algebra.

#### Slice 2 — `telos-ast` Lexer, Errors, AST & Structural Hashing
- **T3 (`MODIFY` `telos-ast/src/lexer.rs`):** Extract shared `\u{HEX}` (and `\0`) escape decoder used by `scan_character_escape`, `scan_string`, `decode_multiline_body`, and `scan_quoted_symbol` (`MC-LIT-03`). Add lexer unit tests.
- **T4 (`MODIFY` `telos-ast/src/error.rs`):** Add `SyntaxErrorKind` variants with exact spec codes: `PatternFloatLiteralUnsupported`, `PatternInterpolatedString`, `PatternRangeDomainMismatch`, `PatternChainedTypeTest`, `PatternNegatedTypeTest`, `PatternTypeUnionParens`, `MatchesChained`, `MatchesNegationOrder`.
- **T5 (`MODIFY` `telos-ast/src/ast.rs`, `telos-ast/src/selector.rs`, `telos-ast/src/structural_hash.rs`):** Apply all AST additions/refactors (`Pattern`, `PatternRangeEndpoint`, `TupleLabeledPatternEntry`, `TuplePatternRest`, `SequencePatternRest`, `RecordPatternRest`, `RecordPatternEntry.shorthand`, `MapPatternKey`, `VariantPattern.owner`, `VariantPatternArgument.punned`, `MatchGuard`, `MatchArm.guard`, `MatchTestExpr`, `Expr::MatchTest`, `RelationOp::Matches` removal, `SelectorPatternBaseSyntax`, `SelectorPatternSyntax`). Update `telos-ast/src/selector.rs` and `telos-ast/src/structural_hash.rs` with complete discriminant coverage.

#### Slice 3 — `telos-ast` Parser Grammar & Disambiguations
- **T6 (`MODIFY` `telos-ast/src/parser.rs` — Type Targets & Selector Specs):** Implement `CallableTypeNoUnion` (`allow_union_return` threaded into `parse_callable_type_impl`/`parse_paren_type_impl`) and delete `pipe_starts_type_pattern_alternative`. Upgrade `parse_selector_spec_body` for `#...`, all `#_*` wildcard-base forms, `#name=`, `#[...]=`, retiring `#name=...` and removing `DotDotDot` from `parse_standalone_symbol_punctuation`.
- **T7 (`MODIFY` `telos-ast/src/parser.rs` — Patterns & Guards):** Implement full `OrPattern`, `TypeTestPattern` (`P is T`, `is T`, `(P is T) is U`, `pattern.type-union-parens`, `pattern.chained-type-test`, `pattern.negated-type-test`), `RangeOrScalarPattern` (`Bool`, `Int`, `-Int`, `Char`, `String`, `StringInterp` error, `Float`/`Float` range error, discrete ranges + domain-mismatch error), `Symbol`/`Selector` patterns, two-lane `Tuple` + `()` + `(...)` + `*`/`**`/`***`/`...` + `_: ident`, `Record` `...`/`**rest`/`shorthand`, `List` `...`/`*rest`, `Map` `{}`/`{...}`/negative `Int`/`Bool`/fixed `QuotedSymbol`, `Option<Int>::Some(x)` + neutral nominal/variant parsing, and `MatchArm.guard` (including multi-line `if` before `=>`).
- **T8 (`MODIFY` `telos-ast/src/parser.rs` — `matches` / `not matches` & Control-Header `{`):** Retire `RelationOp::Matches` from `contextual_relation_op` and `parse_binary`; implement `parse_match_test` at `min_prec <= 3` with pre/post `matches.chained` and `matches.negation-order`; implement `in_then_capable_header` + `brace_pattern_allowed_in_header` + delimited-pattern `trailing_closures_enabled` restoration; update unit test at `parser.rs:14530` to use `understands` for chaining and add `matches.chained` test.

#### Slice 4 — `telos-ast` Test Suite & Coordinated Cross-Crate Migration
- **T9 (`MODIFY` `telos-ast/tests/{match_syntax.rs, match_patterns.rs, family_selector_syntax.rs, parser.rs, record_field_key.rs, lexer.rs}`):** Update legacy tests (`#...` punctuation at `parser.rs:592`, `#name=...` at `family_selector_syntax.rs:463`, `TypeTest` / `Tuple` / `Map` AST assertions); add thorough parser & structural-hash test coverage for every new grammar production, error code, control-header case, and round-trip invariant.
- **T10 (Coordinated Handoff / Migration Stubs across Workspace — gated with Tracks 2–4):** Coordinate with Tracks 2, 3, and 4 on the workspace compile boundary (`Pattern`, `MatchArm`, `Expr::MatchTest`, `RelationOp::Matches`, `SelectorPattern.base`, `SelectorKindPattern::Any`), plus migrating `telos-core/tests/fixtures/language/arithmetic/relations_sameness_matches_understands.telos:34` and `telos-core/tests/core/collections/symbol_selector.rs:25`.

---

### 4. Cross-Boundary Interface Contracts

#### Provides To Other Tracks

| Consumer Track | Contract Provided by Track 1 |
|---|---|
| **Track 2 (Semantic Resolution, Flow, Sites, Static Eval)** | 1. Complete `Pattern` AST covering all literals (`Bool`, `Char`, `Int { digits, radix, negative }`, normalized `String`, quoted `Symbol`), `Selector { spec: SelectorSpecSyntax }` (with `spec.is_ambiguous_symbol_or_getter()`), `Range { lower, upper, inclusive }`, generalized `TypeTest { inner, implicit_wildcard, target }`, two-lane `Tuple` (enforcing lane order & rest exclusivity by construction), `Record { entries, rest: Option<RecordPatternRest> }` with `entry.shorthand`, `List { elements, rest: Option<SequencePatternRest> }`, `Map { entries, rest_range }` with negative `Int`/`Bool`/fixed `Symbol` keys, `VariantPattern` with `owner: Option<TypeAnnotation>` and `arg.punned`, `MatchArm.guard: Option<MatchGuard>`, and `Expr::MatchTest { subject, negated, pattern }`.<br>2. Guaranteed parser-owned rejections with exact codes: `pattern.float-literal-unsupported`, `pattern.interpolated-string`, `pattern.range-domain-mismatch`, `pattern.chained-type-test`, `pattern.negated-type-test`, `matches.chained`, `matches.negation-order`, plus syntactic `pattern.type-union-parens`.<br>3. Neutral parsing of `Name(...)` / `Path<T>(...)` / `Account { **rest }` / `Point(x, *rest)` so Track 2 classifies nominal vs variant and emits `pattern.nominal-binding-rest` cleanly.<br>4. Exact `StructuralHash` updates for incremental semantic DB stability (`MATCH-I21`). |
| **Track 3 (Coverage, Selectors/Interception, Witness/Tooling)** | 1. Complete `telos-common::selector` algebra: `SelectorBasePattern { Named, Subscript, Any }`, `SelectorKindPattern::Any`, `SelectorPattern::everything()`, `SelectorPattern::as_exact_selector()`, `SelectorPattern::is_subset_of()`, exact-or-`Unrepresentable` `SelectorPattern::intersection()`, `SelectorPattern::universal_kind_mask()`, `SelectorPattern::covers_all_selectors()`, `SelectorPattern::witness_for_kind_bit()`, and wildcard-aware `SelectorDomain::{intersects, is_within_pattern, restrict}`.<br>2. Full AST fidelity (`implicit_wildcard`, `shorthand`, `punned`, `Map.rest_range`, `SelectorPatternSyntax` spans) so witnesses, quick-fixes, inlay hints, and semantic tokens round-trip verbatim through `telos_ast::parse_source` (`MATCH-I17`).<br>3. Exact `SyntaxError::code()` on every pattern/matches parse error ready for LSP publication. |
| **Track 4 (Lowering, VM, Artifacts, Incremental, Opt)** | 1. Clean `Expr::MatchTest` node and complete removal of `RelationOp::Matches`.<br>2. `MatchArm.guard` with exact `if_range` / `condition` spans.<br>3. `SelectorPattern::encode()` / `try_decode_pattern()` canonical round-trip for all 23 selector-pattern forms (including wildcard-base `#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_...`, `#...`) and `is_exact_selector_syntax()` disjointness so `SelectorPattern.call(_)` / `from(_)` work cleanly.<br>4. Explicit notice of the `PortableSurfaceRestDomainV1` tag `2` collision (`executable/semantic.rs:545–580`) and all 4 artifact codecs carrying `SelectorPattern` (`constant.rs`, `type_store.rs`, `world.rs`, `module_world_v8.rs`). |

#### Expects From Other Tracks

| Provider Track | Contract Expected by Track 1 |
|---|---|
| **Track 2** | 1. Semantic emission of `pattern.type-union-parens` when a bare `Pattern::Name` following `TypeTest \|` in `Pattern::Or` is not a contextual nullary variant and resolves to a type in scope (suppressing secondary `pattern.or-binding-mismatch` / `matches.binding-not-allowed`).<br>2. Semantic emission of `pattern.empty-range`, `pattern.singleton-range` (warning), `pattern.duplicate-key`, `pattern.nominal-binding-rest`, `pattern.ambiguous-symbol-or-selector` (using `SelectorSpecSyntax::is_ambiguous_symbol_or_getter()`), and `matches.binding-not-allowed` (honoring `shorthand: true` and `punned: true` as mandatory bindings).<br>3. BigInt canonicalization of `Pattern::Int`, `PatternRangeEndpoint::Int`, and `MapPatternKey::Int`.<br>4. Updating `telos-semantic` exhaustive matches on `Pattern`, `MatchArm`, `Expr::MatchTest`, `RelationOp`, and `SelectorPattern.base` (using `as_exact_selector()` in `row.rs:842` and `projection.rs:311`). |
| **Track 3** | 1. Updating `telos-semantic/src/checker/coverage/` and `telos-lsp/` exhaustive matches on new `Pattern` variants, `MatchArm.guard`, `Expr::MatchTest`, and `SelectorPattern.base`.<br>2. Forwarding `SyntaxError::code()` into `Diagnostic.code` in `telos-lsp/src/diagnostics.rs:22–30` so IDE clients receive the spec codes emitted by Track 1.<br>3. Ensuring generated witnesses (`MATCH-I17`) round-trip through Track 1's `telos_ast::parse_source`. |
| **Track 4** | 1. Updating `RuntimeSelectorBase` (`telos-core/src/heap/selector_pattern.rs`), `selector_pattern_base` (`telos-core/src/primitive/selector_pattern.rs:216`), `telos-core/src/vm/send.rs`, `telos-core/src/compiler/lib/{expr.rs, patterns.rs, match_expr.rs}`, and all 4 artifact codecs (`telos-compiler-artifact`, `telos-type-meta`, `telos-modules`) for `SelectorBasePattern::Any`, `SelectorKindPattern::Any`, `Expr::MatchTest`, `MatchArm.guard`, and `RelationOp::Matches` removal.<br>2. Migrating `relations_sameness_matches_understands.telos:34` and `symbol_selector.rs:25` once lowering lands. |

---

## Part III — Diagnostics, Conformance & Verification Plan

### 1. Diagnostic Code Reconciliation Table

Every discrepancy between live code and `docs/workflow/plans/language/matching/spec/diagnostics-and-conformance.md` §1 is explicitly flagged below:

| Spec Catalog Code | Severity | Live Code Status (Verified) | Discrepancy? | Track 1 Action |
|---|---|---|---|---|
| `pattern.float-literal-unsupported` | Error | Missing in `telos-ast/src/error.rs` & `telos-semantic/src/diagnostic.rs` | Missing | Add `SyntaxErrorKind::PatternFloatLiteralUnsupported` -> `"pattern.float-literal-unsupported"`. |
| `pattern.interpolated-string` | Error | Missing | Missing | Add `SyntaxErrorKind::PatternInterpolatedString` -> `"pattern.interpolated-string"`. |
| `pattern.range-domain-mismatch` | Error | Missing | Missing | Add `SyntaxErrorKind::PatternRangeDomainMismatch` -> `"pattern.range-domain-mismatch"` (mirrored defensively in Track 2). |
| `pattern.chained-type-test` | Error | Live `parser.rs:4759` emits `SyntaxErrorKind::ChainedTypeTest` -> `"type-test.chained"` | **YES (code mismatch!)** | Add `SyntaxErrorKind::PatternChainedTypeTest` -> `"pattern.chained-type-test"`; keep `ChainedTypeTest` (`"type-test.chained"`) for expression `a is B is C` only. |
| `pattern.negated-type-test` | Error | Live `parser.rs:4754` emits `SyntaxErrorKind::Message(...)` -> `"syntax.message"` | **YES (unstructured!)** | Add `SyntaxErrorKind::PatternNegatedTypeTest` -> `"pattern.negated-type-test"`. |
| `pattern.type-union-parens` | Error | Missing | Missing | Add `SyntaxErrorKind::PatternTypeUnionParens` -> `"pattern.type-union-parens"` (type-only RHS after `TypeTest \|`); Track 2 adds matching `DiagnosticCode::PatternTypeUnionParens` for bare `Ident` type names. |
| `matches.chained` | Error | Missing (legacy `parser.rs:10778` allowed chaining!) | Missing | Add `SyntaxErrorKind::MatchesChained` -> `"matches.chained"`. |
| `matches.negation-order` | Error | Missing | Missing | Add `SyntaxErrorKind::MatchesNegationOrder` -> `"matches.negation-order"`. |
| *(Cross-track audit note — Track 2/3 owned)* | — | Live `telos-semantic/src/diagnostic.rs:510–521` has `"match.non_exhaustive"`, `"match.arm_redundant"`, `"match.pattern.impossible"`, `"match.pattern.or_redundant"`, `"match.pattern.duplicate_binding"`, `"match.pattern.or_binding_mismatch"`, `"match.analysis.blocked"` | **YES (underscore & naming drift vs spec hyphenated codes!)** | Flagged to Coordinator & Tracks 2/3 for coordinated alignment (`match.non-exhaustive`, `match.unreachable-arm`, `pattern.duplicate-binding`, `pattern.or-binding-mismatch`, `match.coverage-blocked`). |
| *(LSP bridge note — Track 3 owned)* | — | Live `telos-lsp/src/diagnostics.rs:22–30` omits `code` on `syntax_error_to_diagnostic` | **YES (drops syntax code in LSP!)** | Flagged to Track 3 / Coordinator to set `code: Some(NumberOrString::String(error.code().to_string()))`. |

---

### 2. Conformance & Invariant Traceability Matrix

| Conformance / Invariant | Requirement (Track 1 Slice) | Task(s) | Exact Test Target |
|---|---|---|---|
| `MC-LIT-02` | `-0`, `0`, `0x0`, `0_0` parse into `Pattern::Int { digits, radix, negative }` | T5, T7, T9 | `telos-ast --test integration match_syntax` |
| `MC-LIT-03` | Lexer decodes `"\u{61}"` to `"a"` in `Token::String` & `Token::QuotedSymbol` | T3, T9 | `telos-ast --test integration lexer` |
| `MC-LIT-06` | `3.14`, `-0.0`, `0.0..1.0`, `..1.0`, `0..1.0` emit `pattern.float-literal-unsupported` | T4, T7, T9 | `telos-ast --test integration match_syntax` |
| `MC-PROD-05`, `MC-PROD-06`, `MATCH-I08` | Ordered two-lane `Tuple` (`(a, *pos, k: kv, **lab)`, `(..., k: v)`, `()`, `(...)`, `(***all)`), ordered `labeled`, zero `Pack` | T5, T7, T9 | `telos-ast --test integration match_patterns` |
| `MATCH-I07` | Distinct `RecordPatternRest::Discard` (`...`) vs `Capture` (`**rest`), `shorthand: bool`, `punned: bool`, `TuplePatternRest::Discard` vs `Capture` | T5, T7, T9 | `telos-ast --test integration record_field_key` & `match_patterns` |
| `MC-TYPE-02`, `MC-TYPE-03`, `MATCH-I13` | `CallableTypeNoUnion` (`is Int \| is String`, `n is (Int \| String)`, `f is (Int) -> Int \| g is (String) -> String`, `f is (Int) -> (Int \| String)`, `pattern.type-union-parens`) | T4, T6, T7, T9 | `telos-ast --test integration match_syntax` |
| `MC-TYPE-04` | `(x is A) is B` parses cleanly; `x is A is B` emits `pattern.chained-type-test`; `is not T` / `P is not T` emit `pattern.negated-type-test` | T4, T7, T9 | `telos-ast --test integration match_syntax` |
| `MC-SEL-04`, `MC-SEL-06`, `MATCH-I18` | All 23 selector forms parse & normalize; 5-way partition `covers_all_selectors`; `intersection()` returns `Pattern` / `Empty` / `Unrepresentable`; `#+(_)` vs `#-` | T1, T2, T6, T9 | `telos-common --lib selector`, `telos-common --test family_selector_patterns`, `telos-ast --test integration family_selector_syntax` |
| `MC-PRED-01`, `MC-PRED-03`, `MATCH-I19` | `Expr::MatchTest`, `RelationOp::Matches` deleted, `matches.chained`, `matches.negation-order`, all 12 control-header `{` / `then` cases | T4, T5, T8, T9 | `telos-ast --lib`, `telos-ast --test integration match_syntax` |
| `MC-COL-02` | `[0..]` (Range element) vs `[0, ...]` (`Discard` rest) vs `[...]` | T5, T7, T9 | `telos-ast --test integration match_syntax` |
| `MC-COL-03` | `Map {}` (`rest_range: None`) vs `Map { ... }` (`rest_range: Some`) vs `Map { #a: 1 }` (`Symbol` key fix) | T5, T7, T9 | `telos-ast --test integration match_patterns` |
| `MATCH-I15` | `MatchArm.guard` single-line & multi-line `P\n  if cond => body` | T5, T7, T9 | `telos-ast --test integration match_syntax` |
| `MATCH-I21` | `StructuralHash` distinguishes `Map {}` vs `Map {...}`, `#_()` vs `#_(...)`, `{a}` vs `{a: a}`, `guard`, `negated`, `implicit_wildcard` | T5, T9 | `telos-ast --test integration match_syntax` |

---

### 3. Verification Commands (`BUILD` / `STABILIZE` / `CERTIFY`)

#### `BUILD` Mode (Run narrowly per completed slice — verified against live `Cargo.toml`)
```sh
# After Slice 1 (T1–T2): telos-common selector algebra
RUSTFLAGS='' cargo test -p telos-common --lib selector
RUSTFLAGS='' cargo test -p telos-common --test selector
RUSTFLAGS='' cargo test -p telos-common --test family_selector_patterns

# After Slices 2–3 (T3–T8): telos-ast compilation & unit tests
RUSTFLAGS='' cargo check -p telos-ast --all-targets
RUSTFLAGS='' cargo test -p telos-ast --lib

# After Slice 4 (T9): focused telos-ast integration modules
RUSTFLAGS='' cargo test -p telos-ast --test integration match_syntax
RUSTFLAGS='' cargo test -p telos-ast --test integration match_patterns
RUSTFLAGS='' cargo test -p telos-ast --test integration family_selector_syntax
RUSTFLAGS='' cargo test -p telos-ast --test integration record_field_key
RUSTFLAGS='' cargo test -p telos-ast --test integration lexer
RUSTFLAGS='' cargo test -p telos-ast --test integration parser
```
> **DO NOT RUN during `BUILD`:** Do NOT run `cargo test --workspace`, `cargo clippy --workspace`, `telos-core`, or `telos-semantic` tests during Slices 1–3 before T10 cross-track consumer migrations are landed — downstream crates will intentionally fail to compile on exhaustive `Pattern`, `MatchArm`, `RelationOp`, and `SelectorPattern.base` matches until coordinated with Tracks 2–4.

#### `STABILIZE` Mode (After T9 + coordinated T10 migration across Tracks 2–4)
```sh
RUSTFLAGS='' cargo test -p telos-common
RUSTFLAGS='' cargo test -p telos-ast
RUSTFLAGS='' cargo check --workspace --all-targets
RUSTFLAGS='' cargo test -p telos-core --test core collections::symbol_selector
RUSTFLAGS='' cargo test -p telos-core --test language-corpus relations_sameness_matches_understands
```

#### `CERTIFY` Mode (Checkpoint / Release Gate Only)
```sh
cargo fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
```

---

### 4. Open Decisions & Escalations for Coordinator

1. **CRITICAL — `PortableSurfaceRestDomainV1` Wire-Tag Collision (`telos-compiler-artifact/src/executable/semantic.rs:545–580`):**
   - `PortableSurfaceRestDomainV1::read` peeks byte `2` to detect `Declared` vs `LegacyPattern(SelectorPatternV1)`, whose first byte is `SelectorBaseV1` (`0 => Named, 1 => Subscript`).
   - **Decision needed:** Should Track 4 encode `SelectorBasePatternV1::Any` as tag **`3`** (leaving `2` reserved for `PortableSurfaceRestDomainV1::Declared` for byte-compatible decoding), OR introduce a separate `SelectorBasePatternV1` / bump the executable & semantic artifact schema version? (Recommendation: bump schema or allocate `SelectorBasePatternV1` with tag `3 => Any` while keeping `SelectorBaseV1` unchanged for exact `Selector`s — Track 4 to confirm.)
2. **SPEC TENSION — `a matches P is Bool` vs `TypeTestPattern` (`syntax-and-grammar.md` §1.2 vs §2):**
   - `syntax-and-grammar.md` §1.2 lists `a matches P is Bool` under `matches.chained`, while §2 defines `MatchTestExpr ::= ComparisonExpr "matches" Pattern` and `TypeTestPattern ::= PatternAtom ( "is" PatternTypeTarget )?`.
   - For any bare `PatternAtom` `P` (e.g., `x matches [_, ...] is List<Int>`, `x matches 0 is Int`, `x matches Some(_) is Option<Int>`), `P is T` is a valid `TypeTestPattern` (required by `MC-TYPE-01` and `match-predicate.md` §3's `z matches n is Int` example!).
   - **Ruling needed:** Confirm that `x matches P is T` parses `P is T` as a `TypeTestPattern` (consistent with §2 and `match-predicate.md` §3), while `a is T matches P` emits `matches.chained` and `x matches P is T is U` emits `pattern.chained-type-test` (and update `syntax-and-grammar.md` §1.2's example from `a matches P is Bool` to `a is T matches P` on spec promotion).
3. **`SelectorPattern::base` Native Method on Wildcard-Base Patterns (`packages/universe/src/selector.telos:94`, `telos-core/src/primitive/selector_pattern.rs:216`):**
   - Live native `SelectorPattern#base -> Symbol` currently returns `#[]` for `Subscript` and `#name` for `Named(name)`.
   - **Ruling needed:** For `SelectorBasePattern::Any`, should `SelectorPattern#base` return `#_` (for `#_*` named wildcards) and `#...` (for universal `#...`), or `#_` for all `Any`, or migrate `SelectorPattern#base` to `Option<Symbol>` / `SelectorBasePattern`? (Impacts Track 4 & Universe artifact regeneration.)
4. **Self-Hosted `packages/telos-parser` Sync (`packages/telos-parser/{src/grammar/expressions.telos, tests/differential_test.telos, verification/normalize-reference.rs}`):**
   - Retiring `RelationOp::Matches` breaks `packages/telos-parser/verification/normalize-reference.rs:44` (compile error) and diverges from `packages/telos-parser/tests/differential_test.telos:179` (`"a matches b"`).
   - **Ruling needed:** Should Track 1 update `normalize-reference.rs` + `packages/telos-parser` (switching the differential test to `understands` and/or adding `MatchTest`), or is `packages/telos-parser` updated in a separate follow-up?
5. **Cross-Track Merge / Staging Order for Breaking AST & `SelectorPattern` Enum Changes:**
   - Changing `Pattern`, `MatchArm`, `RelationOp`, and `SelectorPattern.base` touches 41+ files across `telos-semantic`, `telos-core`, `telos-compiler-artifact`, `telos-type-meta`, `telos-modules`, and `telos-lsp`.
   - **Decision needed:** Confirm whether Track 1 lands first with temporary compile-preserving compatibility shims/exhaustive arms across downstream crates (a thin "compile-green bridge" commit), OR whether Track 1 + Tracks 2–4 integrate on one feature branch in slice order (Track 1 T1–T9 -> Track 2/3/4 wiring).
6. **LSP Syntax Diagnostic Code Publication (`telos-lsp/src/diagnostics.rs:22–30`):**
   - `syntax_error_to_diagnostic` currently omits `code`, so Track 1's new spec diagnostic codes (`matches.chained`, `pattern.float-literal-unsupported`, etc.) won't appear as structured LSP `Diagnostic.code` unless Track 3 wires `code: Some(NumberOrString::String(error.code().to_string()))`. Recommend approving this 1-line addition in Track 3.
