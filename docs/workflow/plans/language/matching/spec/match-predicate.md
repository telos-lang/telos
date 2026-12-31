# Compiler-Owned `matches` and `not matches` Expressions

- **Owns:** Syntax, compiler ownership, legacy `RelationOp::Matches` retirement, strict binding-free and guard-free rules, evaluation, constant warnings, and control-flow refinement for `x matches P` and `x not matches P`.
- **Related chapters:** [syntax-and-grammar.md](syntax-and-grammar.md), [evaluation-and-sites.md](evaluation-and-sites.md), [type-tests-and-or-patterns.md](type-tests-and-or-patterns.md), [guards-and-coverage.md](guards-and-coverage.md).

---

## 1. Compiler Ownership & Surface Boundary (`MATCH-I19`)

```telos
x matches P
x not matches P
```

`matches` and `not matches` are compiler-owned binary predicate expressions backed by a dedicated AST node (`Expr::MatchTest`) and resolved by the canonical pattern engine.

1. **Outside the routed `Any` surface:** Like `is`, `===`, and `understands` in `docs/spec/lang/dispatch/surfaces.md`, infix `matches` and `not matches` have no surface entry and cannot be overridden, intercepted, or forwarded.
2. **Retirement of legacy `RelationOp::Matches`:** Retires the legacy chainable `RelationOp::Matches` operator-send in `telos-ast` and `telos-core`.
3. **Ordinary method calls preserved:** Explicit dot-send syntax `obj.matches(arg)` (such as `SelectorPattern#matches(_)`, `Regex#matches(_)`, or `Any#matches(_)`) remains ordinary routed method dispatch with zero compiler flow-refinement authority (`type-tests.md` §29).

---

## 2. Syntax, Precedence & Negation

- **Precedence:** Comparison/equality tier (same tier as `is`, `is not`, `in`, `not in`, `understands`), tighter than `and` / `or`, looser than arithmetic, range, and postfix/call expressions.
- **Non-chaining:** `a matches P matches Q`, `a matches P is Bool`, `a < b matches P`, and `a matches P == true` are compile errors (`matches.chained`). Parenthesize when comparing the Boolean result: `(a matches P) == true`.
- **Negation:** `x not matches P` mirrors `x not in xs` and is semantically equivalent to `not (x matches P)` with identical evaluation of `x` and complementary flow facts. Writing `x matches not P` is rejected (`matches.negation-order`) with a hint to write `x not matches P` or `not (x matches P)`.
- **RHS pattern grammar:** Parses the complete `Pattern` grammar (including top-level `|`, discrete ranges, `is T`, selectors, products, sequences, maps) and stops naturally before `and`, `or`, `then`, `else`, `)`, `]`, `}`, `,`, `;`, or statement end.
- **Control-header braced-block rule:** See [syntax-and-grammar.md](syntax-and-grammar.md) §3.4. Inside brace-delimited `if`/`while`/`match` headers without `then`, bare `{ ... }` patterns and bare nullary variants (`if opt matches None { ... }`, `if rec matches { a: 3, b: _ } { ... }`) work without parentheses, while named braced patterns (`Account { ... }`, `State {}`, `Map { ... }`) require parentheses or `then`.

---

## 3. Strict No-Binding & No-Guard Contract

`matches` and `not matches` introduce **no binding scope**:

1. **Contextual nullary variants allowed:** Bare identifiers that unambiguously resolve to a contextual nullary variant of the subject's closed sum (such as `None`, `North`) are valid (`opt matches None`). Ambiguous bare variant names remain `pattern.ambiguous-variant`.
2. **Variable bindings forbidden:** Any pattern node that would introduce a variable binding is a compile error (`matches.binding-not-allowed`):
   - bare variable bindings: `x matches Some(v)` → error (hint: `Some(_)` or `if let Some(v) = x`);
   - Record pun shorthand: `y matches { a: 3, b }` → error (shorthand `{ b }` always binds `b`; hint: `{ a: 3, b: _ }`);
   - Tuple pun shorthand: `t matches (_: a)` → error (hint: `a: _`);
   - variable-binding type patterns: `x matches n is Int` → error (hint: `x matches is Int` or `x is Int`);
   - named rest captures: `xs matches [h, *tail]`, `r matches { a: 1, **rest }` → error (hint: use `...` or `*_` / `**_` / `***_`).
3. **Binding-free rest patterns allowed:** Discard `...` is preferred; binding-free `*`, `**`, `***` with non-binding child patterns (such as `*_`, `**_`, `***_`, or `*(1, _)`) are also admitted since they introduce zero bindings.
4. **No guards:** Guards (`if cond`) are not part of `Pattern` and cannot appear inside `matches` or `not matches`. Write `x matches P and cond`.

---

## 4. Typing, Evaluation & Constant Classification

1. **Subject requirement:** `x` must have completed static typing (or authorized `Dynamic`), identical to `type-tests.md` §4.1.
2. **Result type:** `Bool`.
3. **Evaluation (`MATCH-I02`):** `x` evaluates **exactly once**, even when the result is statically proven constant. Side effects, throws, or divergence in `x` are preserved identically to unoptimized execution.
4. **Constant classification:**
   - `Proven(space(P) & Subject == Never)`: warning `matches.always-false` (for `not matches`: `matches.always-true`); result is `false` (or `true`) after evaluating `x`.
   - `Proven(Subject \ space(P) == Never)`: warning `matches.always-true` (for `not matches`: `matches.always-false`); result is `true` (or `false`) after evaluating `x`.
5. **Fail-closed certification:** Missing membership evidence (`Unsupported`) or `Blocked` coverage/relation proofs are compile errors and never degrade to `false`.
6. **Static evaluation parity:** `x matches P` and `x not matches P` execute identically in `type`, `const`, and `const fn` static evaluation.

---

## 5. Control-Flow Refinement

When `x` is a refinable expression (such as an immutable local or an unmutated binding under `type-tests.md` §§25–27):

- **Positive branch** (`x matches P` true, or `x not matches P` false): narrows `x` to `CurrentType(x) & space(P)` (e.g., exact variant `Result::Ok<T, E>`, exact literal union `exact(1) | exact(2)`, closed record presence, or exact `Selector`).
- **Negative branch** (`x matches P` false, or `x not matches P` true): narrows `x` to `CurrentType(x) \ space(P)` when representable (e.g., `opt not matches None` refines `Option<T>` to exact `Option::Some<T>`).
- **Boolean composition:** Participates identically to `is` / `is not` across `and`, `or`, `not`, `if`, `while`, and `match` guards.
- **Runtime `TestOf<B>` inside `P`:** Contributes positive refinement `CurrentType(x) & B` when matched, and contributes no negative exclusion on failure (because `TestOf<B>` may denote a strict subtype of `B`).
- **Mutation invalidation:** Reassignment, aliased mutation, or opaque effects invalidate refinements on mutated variables (`type-tests.md` §27).

---

## 6. Examples

```telos
// Concise binding-free pattern predicates
let ok = response matches Result::Ok({ status: 200..300, ... })
let isAxis = coords matches (0, _) | (_, 0)
let hasTarget = record matches { a: 3, b: _ }
let notEmpty = items not matches []
let isMutation = invocation.selector matches #_=(_) | #[...]=(_)
let isIntOption = maybe matches Some(is Int)

// Flow refinement in `if` and short-circuit `and`
if result matches Ok(_) {
  use(result.value)                        // result refined to exact Result::Ok<T, E>
}

if opt not matches None and opt.value > 0 {
  accept(opt.value)                        // LHS proved exact Option::Some<Int>
}

// Named braced patterns in brace-delimited control headers
if item matches (Account { id: 1..=10, ... }) {
  grantEarlyAccess(item)
}

if item matches Account { id: 1..=10, ... } then grantEarlyAccess(item)

// Ordinary routed `.matches(_)` method call remains untouched (zero refinement authority)
let matched: Bool = selectorPattern.matches(sel)

// Compile-time rejections (strict no-binding context):
// x matches Some(v)        // ERROR[matches.binding-not-allowed]: use `Some(_)` or `if let Some(v) = x`
// y matches { a: 3, b }    // ERROR[matches.binding-not-allowed]: `{ b }` binds `b`; use `{ a: 3, b: _ }`
// z matches n is Int       // ERROR[matches.binding-not-allowed]: use `z matches is Int` or `z is Int`
// a matches P matches Q    // ERROR[matches.chained]: `matches` cannot be chained
// a matches not P          // ERROR[matches.negation-order]: use `a not matches P` or `not (a matches P)`
```
