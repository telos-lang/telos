# Telos Pattern Matching Specification

- **Status:** Authoritative implementation specification (staged in `docs/workflow/plans/language/matching/spec/`; promotion target: `docs/spec/lang/matching/`)
- **Scope:** Complete source syntax, operational semantics, static typing, flow/proof refinement, coverage and exhaustiveness algebra, selector-pattern routing, `matches` / `not matches` predicates, pattern-site contracts, diagnostics, and conformance requirements for Telos pattern matching.
- **Supersedes (for matching):** Deferred/open gates in `docs/workflow/plans/language/matching-old/` (`Q1`–`Q3`, `Q5`–`Q8`, `D-N10`), legacy chainable `RelationOp::Matches`, and any remaining `Pack` pattern references retired by `TDR-0111`.

---

## 1. Core Principle

Pattern matching is one compiler-owned semantic capability shared across `match`, `if let`, `while let`, `for`, `let`/`const` declarations, and the binding-free `matches` / `not matches` expressions.

> **Foundational rule:** Pattern matching consumes canonical Telos semantic identities (`VariantId`, `DataComponentId`, `VariantFieldId`, `DeclarationId`, canonical `TypeId`, `Selector`, `SelectorPattern`, `FieldKey`, and compiler-owned scalar identity). It never dispatches through user-overridable `==`, `<`, `is`, `matches`, constructors, or getters.

Every consumer — parser, checker, coverage engine, static evaluator (`type`, `const`, `const fn`), bytecode compiler, VM runtime, `.telosc` artifacts, and LSP/tooling — implements this single specification without inventing parallel type rules, ad-hoc class checks, or second sources of identity.

---

## 2. Specification Chapters & Semantic Ownership

| Chapter | File | Normative Ownership |
|---|---|---|
| **Index & Principles** | [README.md](README.md) | Suite authority, invariant registry, 18-axis semantic profile, promotion amendment map |
| **Surface Grammar** | [syntax-and-grammar.md](syntax-and-grammar.md) | Complete EBNF, precedence, `\|` disambiguation with `is`, control-header `{` rules, bare-identifier resolution |
| **Operational Semantics & Sites** | [evaluation-and-sites.md](evaluation-and-sites.md) | Evaluation order, transactional staging, result joins, static/runtime parity, `match`/`if let`/`while let`/`for`/`let`/`const` contracts |
| **Literals & Ranges** | [literals-and-ranges.md](literals-and-ranges.md) | Discrete exact literals (`Bool`, `Char`, `Int`, `String`, `Symbol`, `Unit`), `Float` exclusion, `Int`/`Char` discrete range patterns |
| **Products, Sums & Collections** | [products-sums-and-collections.md](products-sums-and-collections.md) | `Tuple`, `Record`, nominal `data` products, closed sum variants, recognized sequences (`List`/`Array`/`Vector`), `Map`, deep nesting |
| **Type Tests & OR Patterns** | [type-tests-and-or-patterns.md](type-tests-and-or-patterns.md) | `P is T` / `is T` on the one membership kernel, `TestOf<B>` targets, top-level and nested `P1 \| P2` binding/proof rules |
| **Guards & Coverage Algebra** | [guards-and-coverage.md](guards-and-coverage.md) | Arm guards (`P if cond => body`), guard refinement, T1077 sound exhaustiveness, full constructor-domain coverage lattice, authority-filtered witnesses |
| **Selectors & Interception** | [selectors-and-interception.md](selectors-and-interception.md) | Exact selectors, named/subscript/wildcard-base selector patterns, `Site::Sel` refinement, `ROOT-PROXY-LOCAL` closed-surface exhaustiveness |
| **`matches` Predicate** | [match-predicate.md](match-predicate.md) | Compiler-owned `x matches P` and `x not matches P`, binding/guard prohibition, flow refinement, legacy `RelationOp::Matches` retirement |
| **Diagnostics & Conformance** | [diagnostics-and-conformance.md](diagnostics-and-conformance.md) | Complete diagnostic code catalog, discriminating conformance matrix, deliberate preclusions |

Each rule has one normative owner in the table above; other chapters cross-reference it rather than redefining it.

---

## 3. Summary of Settled Language Decisions

1. **Discrete literals & ranges:** Admit exact discrete literals (`Bool`, `Char`, unbounded `Int` including negative, non-interpolated `String`, `Symbol`, `Unit`, exact `Selector`) plus discrete `Int` and `Char` ranges (`a..b`, `a..=b`, `..b`, `..=b`, `a..`). Exclude `Float` literals and `Float` ranges (use guards). Never perform `Int`/`Float` cross-coercion.
2. **Closed-by-default products (zero `Pack`):** Proper `Pack` is retired (`TDR-0111`). Rest-free patterns are closed/exact by default across `Tuple`, `Record`, and nominal `data` products (relative to the viewer's projection surface). `...` discards unmatched visible entries on all three. `**rest` captures remaining keys on anonymous `Record`; `*pos`, `**lab`, and `***all` capture remaining lanes on anonymous `Tuple`.
3. **General positive type-test patterns:** Admit `P is T` and prefix shorthand `is T` (`_ is T`) on the one certified membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`), supporting static proper types `T` and runtime bindings/paths `t: TestOf<B>`. Forbid `is not` in pattern position and unparenthesized `P is T is U`.
4. **Unambiguous `|` precedence:** Top-level `|` in pattern position is always OR-pattern. `is` takes a non-union type form (`CallableTypeNoUnion`), so `is Int | is String` and `n is Int | Ok(n)` parse directly as OR-patterns while union targets parenthesize as `n is (Int | String)` and `f is (Int) -> (Int | String)`.
5. **Complete OR patterns:** Admit top-level and nested `P1 | P2` across refutable sites (and `let` when proven total). Require syntactic binding-name parity across all alternatives, join differing binding types via Telos union (`T1 | T2`), and intersect branch proof facts across reachable alternatives.
6. **Practical match guards:** Arm-level `P if cond => body` (`Bool` condition, truthiness banned). T1077 sound exhaustiveness: `ProvenTrue` guards consume `space(P)`, `ProvenFalse` guards warn unreachable, runtime guards consume zero residual space. Compiler-trusted predicates in `cond` refine the arm body.
7. **Selector & selector-pattern routing:** Support exact selectors, named/subscript patterns, and wildcard-base patterns (`#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_...`, `#...`). Refine `Site::Sel` (exact equality or `S::Pick<P>`) and prove closed-surface exhaustiveness over `CallSite<S>` extension entries (excluding reserved `Any` root selectors per `ROOT-PROXY-LOCAL`).
8. **Compiler-owned `matches` / `not matches`:** Non-chaining comparison-tier binary expressions outside the routed `Any` surface. Strictly binding-free and guard-free; induce positive and negative flow refinement in `if`/`and`/`or`/guards. Retire legacy chainable `RelationOp::Matches` while leaving `.matches(...)` method sends untouched.
9. **Locked collection & site boundaries:** Sequence `[head, *tail]` / `[head, ...]` recognizes canonical `List`, `Array`, and `Vector` (never duck-typed) with `*tail` preserving the matched sequence owner family. `Map {}` matches empty maps (`size == 0`), `Map { ... }` matches any map, and non-empty `Map {k: p}` is required-key subset matching. `for P in xs` raises on mismatch; typed `let P = e` requires proven irrefutability.

---

## 4. Complete 18-Axis Semantic Profile

| Axis | Normative Rule |
|---|---|
| **Syntax** | Unified LL(1)-friendly grammar in [syntax-and-grammar.md](syntax-and-grammar.md) shared across all pattern sites. |
| **Values** | `match` yields the selected arm's value; `matches`/`not matches` yields `Bool`; captured `*rest`/`**rest`/`***rest` materialize fresh immutable `Tuple`, `Record`, or recognized sequence values (elidable when discarded). |
| **Identity** | Canonical `VariantId`, `DataComponentId`, `VariantFieldId`, `DeclarationId`, `TypeId`, `FieldKey`, `Selector`, `SelectorPattern`, and `BindingId`. Never source spelling, display strings, or physical storage offsets. |
| **Evaluation** | Scrutinee evaluates once. Runtime `TestOf<B>` targets in `is t` and guard expressions evaluate left-to-right only when reached, at most once per arm attempt. |
| **Binding** | Linear per alternative (`pattern.duplicate-binding`). Shadowing introduces a fresh `BindingId`. Pattern bindings are immutable inside guards; committed arm bindings obey site rules. `matches`/`not matches` forbid bindings. |
| **Store** | Pure structural reads during pattern execution; mutations arise only from explicit effects inside a reached guard or arm body. |
| **Dispatch** | Zero selector dispatch during pattern matching. Guard expressions and arm bodies use ordinary dispatch. |
| **Access** | Viewer-scoped projection authority for nominal products and variant payloads (`DATA-DECOMP-PROJECTED`). Slot-only components are unmatchable; diagnostics and witnesses never leak hidden shape (`DATA-DIAG-NO-LEAK`). |
| **Control** | Abrupt control (`throw`, `return`, `break`, `continue`, fiber abort) inside scrutinee, guard, or arm body propagates immediately under ordinary unwind/`ensure` semantics without trying later arms. |
| **Effects** | Pure patterns have no observable effects. Effects in a guard of a non-selected arm (whose structural pattern succeeded and whose guard evaluated to `false`) are observable and preserved in arm order. |
| **Modules** | All semantic identities and certified evidence survive module boundaries, `.telosc` artifacts, and source-denied imports. Visibility respects module/package authority. |
| **Fibers** | Pure pattern checks contain no yield points. Guards and arm bodies follow cooperative fiber scheduling; if a guard yields and resumes, the snapshotted scrutinee remains valid and outer mutable refinements invalidate. |
| **Reflection** | Pattern space and runtime reflection share `type.reflection-pattern` (`T1050–T1078`). Reflection cannot bypass slot-only restrictions or alter selector/variant identity. |
| **Typing** | Scrutinee must have completed static typing (or explicit `Dynamic`). Patterns check against residual space `R_i`; reachable normal arms join to produce the `match` result type. |
| **Analysis** | Three-state coverage (`Proven` / `Missing(witnesses)` / `Blocked(reason)`), usefulness (`Useful` / `Redundant` / `Impossible`), and sound flow refinement across `match`, `if let`, `while let`, `matches`, and `not matches`. |
| **Proving** | Branch proofs (GADT equalities, `Site::Sel` equalities, `TDR-0106` guard proofs) are region-scoped and cannot escape their branch (`proof.refinement.escape`). `Blocked` never collapses to `false` or `Exhaustive`. |
| **Lowering** | Consumes certified lowering products (`MatchLoweringSpec`, `PatternSiteLoweringSpec`, `MatchTestLoweringSpec`). Optimizations (decision DAGs, switch tables, rest-window elision, virtual matching) preserve exact order, effects, and staging. |
| **Tests** | Discriminating conformance fixtures in [diagnostics-and-conformance.md](diagnostics-and-conformance.md) covering semantic, static, runtime, and source-free artifact parity. |

---

## 5. Normative Invariant Registry

| ID | Invariant | Owning Chapter |
|---|---|---|
| `MATCH-I01` | Every identity-bearing pattern resolves to canonical semantic IDs before lowering; later phases never re-resolve from spelling or class names. | [README.md](README.md) |
| `MATCH-I02` | A scrutinee expression evaluates exactly once per `match`, `if let`, `while let` test, or `matches` / `not matches` evaluation. | [evaluation-and-sites.md](evaluation-and-sites.md) |
| `MATCH-I03` | Arms, OR-alternatives, and sub-patterns test in deterministic source order; the first succeeding alternative/arm wins. | [evaluation-and-sites.md](evaluation-and-sites.md) |
| `MATCH-I04` | Pattern bindings stage into arm-local slots and commit only after the entire pattern succeeds and any arm guard returns `true`; failure rolls back all staged bindings. | [evaluation-and-sites.md](evaluation-and-sites.md) |
| `MATCH-I05` | Static evaluation (`type`, `const`, `const fn`) and runtime execution agree on match/no-match, selected arm, bindings, refinements, and errors. | [evaluation-and-sites.md](evaluation-and-sites.md) |
| `MATCH-I06` | Exact literal and discrete range patterns use compiler-owned scalar identity and mathematical/Unicode order; they never invoke user `==`, `<`, or numeric coercion. | [literals-and-ranges.md](literals-and-ranges.md) |
| `MATCH-I07` | Rest-free `Tuple`, `Record`, and nominal product patterns are closed/exact relative to their observable surface; `...` discards visible extras without exposing hidden state. | [products-sums-and-collections.md](products-sums-and-collections.md) |
| `MATCH-I08` | `Tuple` labeled lanes are ordered (`Symbol`-keyed); `Record` fields are unordered (`FieldKey`-keyed). Proper `Pack` is retired. | [products-sums-and-collections.md](products-sums-and-collections.md) |
| `MATCH-I09` | Nominal product patterns bind only viewer-projectable components; slot-only state and binding rest (`*`/`**`/`***`) are forbidden on nominal products. | [products-sums-and-collections.md](products-sums-and-collections.md) |
| `MATCH-I10` | Sum roots are not products; variant patterns select all reachable viewer-admitted exact cases with distinct canonical `VariantId`s. | [products-sums-and-collections.md](products-sums-and-collections.md) |
| `MATCH-I11` | Sequence patterns admit only canonical `List`, `Array`, and `Vector` by owner identity (never duck-typed) and preserve the matched sequence owner family in `*rest`. | [products-sums-and-collections.md](products-sums-and-collections.md) |
| `MATCH-I12` | `P is T` and `is T` execute through the single certified membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`) with zero selector dispatch authority. | [type-tests-and-or-patterns.md](type-tests-and-or-patterns.md) |
| `MATCH-I13` | Top-level `|` in patterns is always OR-pattern; `PatternTypeTarget` parses non-union `CallableTypeNoUnion`. | [syntax-and-grammar.md](syntax-and-grammar.md) |
| `MATCH-I14` | OR-pattern alternatives require identical syntactic binding names, join binding types via semantic union (`T1 \| T2`), and intersect branch proofs across reachable alternatives. | [type-tests-and-or-patterns.md](type-tests-and-or-patterns.md) |
| `MATCH-I15` | Guards require static type `Bool`, evaluate only after `P` succeeds, and consume zero residual coverage space unless statically proven `true` (`T1077`). | [guards-and-coverage.md](guards-and-coverage.md) |
| `MATCH-I16` | Coverage is three-state proof (`Proven` / `Refuted` / `Blocked`); a `Blocked` or `Unrepresentable` result never justifies `Impossible`, `Redundant`, or `Exhaustive`. | [guards-and-coverage.md](guards-and-coverage.md) |
| `MATCH-I17` | Public witnesses and IDE code generation are authority-filtered (`DATA-WITNESS-PROJECTED`) and must round-trip cleanly through parsing and semantic resolution. | [guards-and-coverage.md](guards-and-coverage.md) |
| `MATCH-I18` | Selector and selector-pattern matching operates on canonical `(BasePattern, SelectorKindPattern, SlotPattern)` identity and excludes reserved `Any` root selectors inside `Intercept<S>` (`ROOT-PROXY-LOCAL`). | [selectors-and-interception.md](selectors-and-interception.md) |
| `MATCH-I19` | `x matches P` and `x not matches P` are compiler-owned non-chaining predicates outside the routed `Any` surface, strictly binding-free and guard-free, with positive/negative flow refinement. | [match-predicate.md](match-predicate.md) |
| `MATCH-I20` | Pattern sites share one recursive pattern language while preserving distinct failure and irrefutability policies (`match`, `matches`, `if let`, `while let`, `for`, `let`, `const`). | [evaluation-and-sites.md](evaluation-and-sites.md) |
| `MATCH-I21` | All pattern semantic products, coverage/lowering plans, and membership witnesses survive `.telosc` artifact export/import and incremental invalidation with cold-build parity. | [evaluation-and-sites.md](evaluation-and-sites.md) |
| `MATCH-I22` | Representation choices and lowering optimizations preserve exact evaluation count, arm order, staging, and observable effects. | [evaluation-and-sites.md](evaluation-and-sites.md) |

---

## 6. Promotion Map (When Promoting to `docs/spec/`)

During implementation, this directory (`docs/workflow/plans/language/matching/spec/`) is the single working authority for matching. When promoted to `docs/spec/lang/matching/`, apply these cross-specification amendments alongside the directory move:

| Target Document in `docs/spec/` | Required Amendment on Promotion |
|---|---|
| `docs/spec/README.md` | Register `lang/matching/` in the accepted areas index. |
| `docs/spec/lang/typing/type-tests.md` | Amend §28.1 from `name is T` to `P is T` / `is T`, record `CallableTypeNoUnion` `\|` precedence and `(P is T) is U`, and cross-link `matches` flow parity. |
| `docs/spec/lang/dispatch/surfaces.md` | Place infix `matches` / `not matches` alongside `is`, `===`, and `understands` outside the routed `Any` surface; clarify dot-send `.matches(_)` remains ordinary non-refining behavior. |
| `docs/spec/lang/dispatch/selectors.md` | Add wildcard-base selector pattern forms (`#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_...`, `#...`), clarify `#"..."` for literal `"..."` symbol, and link selector-pattern matching/coverage. |
| `docs/spec/lang/dispatch/typed-dispatch.md` | Amend §5 with single-arm vs multi-arm `Site::Sel` refinement, `S::Pick<P>` pattern narrowing, and `ROOT-PROXY-LOCAL` closed-surface exhaustiveness. |
| `docs/spec/lang/typing/type/type.reflection-pattern.md` | Retire stale deferred notes ("no integer literal patterns", "no guard syntax"); link discrete range, selector-pattern, and `matches` laws to `T1063–T1078`. |
| `docs/spec/lang/product/decomposition-and-reflection.md` | Cross-link `lang/matching/products-sums-and-collections.md` for complete `Tuple`/`Record`/nominal product rest rules (zero `Pack`). |
| `docs/spec/lang/objects/characters.md` | Cross-link `Char` discrete range patterns and surrogate-gap exclusion. |
