# Operational Semantics, Binding Staging & Pattern Sites

- **Owns:** Dynamic evaluation judgment, scrutinee snapshot rule, execution order, transactional binding staging and rollback, abrupt control, result type joining, static/runtime parity, artifact durability, and site-by-site policies (`match`, `if let`, `while let`, `for`, `let`, `const`).
- **Related chapters:** [README.md](README.md), [syntax-and-grammar.md](syntax-and-grammar.md), [guards-and-coverage.md](guards-and-coverage.md), [match-predicate.md](match-predicate.md).

---

## 1. Core Evaluation Judgment

Every pattern site invokes one shared operational judgment:

```text
attempt(P, v, σ) -> Match(stagedBindings, σ')
                  | NoMatch(σ')
                  | Abrupt(abrupt, σ')
```

where `v` is the already-evaluated scrutinee value, `σ` is the store, and `stagedBindings` is an arm-local map from `BindingId` to value.

### 1.1 Fundamental Operational Laws

1. **Single scrutinee evaluation (`MATCH-I02`):**
   - `match e { ... }`, `if let P = e`, each iteration check of `while let P = e`, `let P = e`, `const P = e`, and `e matches P` / `e not matches P` evaluate `e` **exactly once** to produce `v` before attempting any pattern.
   - Structural projections may inspect immutable components of `v` as required by nested patterns without re-evaluating `e`.
2. **Ordered left-to-right, top-to-bottom execution (`MATCH-I03`):**
   - `match` attempts arms `1..n` in source order; the first arm whose pattern matches AND whose guard (if present) evaluates to `true` wins.
   - `P1 | P2` attempts `P1`; only if `P1` yields `NoMatch` does it attempt `P2`.
   - Within a `Tuple`, `Record`, nominal product, variant payload, sequence, or `Map` pattern, sub-patterns execute in source order.
   - For `P is T`, membership in `T` executes **before** attempting `P` on `v`.
3. **Transactional binding staging (`MATCH-I04`):**
   - Refutable patterns write bindings into an arm-local staging frame.
   - Bindings commit to lexical scope **only** after the entire pattern succeeds and any arm guard yields `true`.
   - If any nested child pattern yields `NoMatch`, or an OR-alternative fails partway through, or an arm guard evaluates to `false`, all staged bindings for that attempt are discarded without affecting outer scope or later alternatives.
4. **Zero user-dispatch purity (`MATCH-I06`, `MATCH-I12`):**
   - Pattern execution never invokes user-overridable `==`, `<`, `is`, `matches`, constructors, or getters.
   - Only a guard expression (or an arm body) executes arbitrary user code.
5. **Abrupt control transfer:**
   - Abrupt transfers (`throw`, `return`, `break`, `continue`, fiber abort) occurring in `e`, a guard expression, or a selected arm body propagate immediately under Telos's unified stack-unwind and `ensure` semantics.
   - An abrupt transfer in a guard does **not** fall through to subsequent arms.
6. **Cooperative fibers:**
   - Pure pattern execution contains no yield points.
   - If a guard expression yields and later resumes, the snapshotted scrutinee `v` remains live and valid; flow refinements on mutable outer variables are invalidated across the yield point (`type-tests.md` §27).

---

## 2. Static Evaluation, Artifacts & Representation Freedom

### 2.1 Static/Runtime Parity (`MATCH-I05`)

For any `(value, pattern)` pair admissible in both static evaluation (`type`, `const`, `const fn`) and runtime execution, both phases must agree on:

- `Match` vs `NoMatch`;
- selected `match` arm index;
- bound values and their exact types;
- active refinements and branch proofs;
- compile-time/static errors and `Blocked` states.

Static evaluation may discharge membership and structural tests directly through canonical semantic values and the type prover without executing VM bytecode, provided the observable semantic relation is identical.

### 2.2 Artifact & Incremental Durability (`MATCH-I21`)

All semantic pattern products (`PatternResolution`, `MatchResolution`, `PatternSiteResolution`, `MatchTestResolution`, certified membership plans, `BranchProofEnvironment`, and coverage/lowering plans) are first-class compiler products that must survive:

- proof freezing and canonicalization;
- `.telosc` artifact export, import, and relocation;
- GC root censuses for reified runtime types and carriers;
- source-denied compilation and execution;
- incremental dependency tracking and invalidation matching cold-build output.

If a required witness or lowering product is absent at an artifact or lowering boundary, compilation or loading fails closed rather than falling back to a weaker check.

### 2.3 Representation Independence (`MATCH-I22`)

Lowering may emit jump tables, decision DAGs, direct slot loads, virtual matching, or rest-window elision (`ActiveRestWindow`), provided observable behavior — single scrutinee evaluation, arm order, guard effect order, transactional rollback, and exact identity — remains identical to unoptimized execution.

---

## 3. Pattern-Site Contracts (`MATCH-I20`)

All sites share the recursive `Pattern` language from [syntax-and-grammar.md](syntax-and-grammar.md), while each site owns its admissibility, failure policy, binding lifetime, and exhaustiveness rule.

| Site | Admitted Patterns | Guards? | Failure Behavior | Exhaustiveness / Irrefutability |
|---|---|---|---|---|
| `match e { P [if g] => B }` | Full recursive patterns | Yes (arm-level) | Discard staging; try next arm | Required (`Proven(R_final == Never)`) |
| `e matches P` / `e not matches P` | Full recursive patterns, **binding-free** | No | Yield `false` (`true` for `not matches`) | Not required (warns always-true/false) |
| `if let P [: T] = e` | Full recursive patterns | No | Execute `else` branch (or discard `then` branch and yield `Unit`) | Not required (warns irrefutable/impossible) |
| `while let P [: T] = e` | Full recursive patterns | No | Exit loop | Not required (warns irrefutable/impossible) |
| `for P in iter` | Full recursive patterns | No | Raise runtime pattern-mismatch error | Not required |
| `let P [: T] = e` | Strictly irrefutable on typed subjects (checked shape check on explicit `Dynamic`) | No | Compile error on typed subject; runtime mismatch error on `Dynamic` boundary | Single-pattern totality required on typed subjects |
| `const P [: T] = e` | Static-eligible + strictly irrefutable | No | Compile error | Single-pattern totality required |

---

## 4. Detailed Site Semantics

### 4.1 `match`

```telos
match subject {
  P1 [if G1] => B1
  P2 [if G2] => B2
  ...
}
```

1. Evaluate `subject` once; establish its canonical and local flow type knowledge.
2. Process arms sequentially in source order against residual space `R_i` (see [guards-and-coverage.md](guards-and-coverage.md)).
3. For each arm `i`:
   - Resolve `P_i` under `R_i`, computing staged bindings, branch refinements, and `BranchProofEnvironment`.
   - Check guard `G_i` (if present) under `P_i`'s immutable bindings and proofs.
   - Check `B_i` under `P_i`'s committed bindings, `P_i`'s branch proofs, and any compiler-trusted predicates established by `G_i`.
4. **Result typing:** Join the result types of all **reachable** normal arms (`Useful` and guard not `ProvenFalse`).
   - Arms whose body diverges (`Never`, e.g., `return` or `throw`) contribute `Never` (`T | Never == T`).
   - If all reachable arms diverge, the `match` expression has type `Never`.
   - An empty `match` on a scrutinee of static type `Never` (`match absurd {}`) is exhaustive and has type `Never`.
   - Branch-local GADT, selector, and `TDR-0106` proof facts are removed before joining results into the outer scope (`proof.refinement.escape` if a branch-local proof escapes).
5. **Exhaustiveness gate:** Executable lowering requires `Proven(R_final == Never)`. Reaching the internal `MatchInvariantFailure` trap at runtime indicates a compiler/runtime defect, never ordinary source fallthrough.

### 4.2 `if let`

```telos
if let P [: T] = expr {
  thenBranch
} else {
  elseBranch
}
```

1. Evaluate `expr` once; if `: T` is present, check `expr` against `T` (establishing the pattern's subject domain).
2. Attempt `P` against the resulting value.
3. On `Match`: commit bindings into `thenBranch`, activate `P`'s positive refinements and branch proofs (plus stable-scrutinee refinement if `expr` is a refinable binding). Bindings do not leak into `elseBranch` or after the join.
4. On `NoMatch`: discard staged bindings and execute `elseBranch` (if present). When `expr` is a refinable local binding, `elseBranch` receives the sound negative refinement `CurrentType(expr) \ space(P)` (e.g., `if let Some(x) = opt { ... } else { ... }` refines `opt` to exact `Option::None` in `else`). Without `else`, `if let` discards any `thenBranch` value and evaluates to `Unit`, matching `if` without `else`.
5. Static warnings: emit `pattern.irrefutable-if-let` when `Proven(Subject \ space(P) == Never)` and `match.unreachable-arm` when `Proven(space(P) & Subject == Never)`.

### 4.3 `while let`

```telos
while let P [: T] = expr {
  body
}
```

1. Each iteration evaluates `expr` freshly once.
2. Attempt `P` against that iteration's value into a fresh staging frame.
3. On `Match`: commit iteration-local bindings and positive refinements for `body`, then loop back. Bindings and refinements never carry across iterations.
4. On `NoMatch`: discard staged bindings and exit the loop. Post-loop flow follows sound loop fixed-point rules (mutation inside `body` invalidates refinements on mutated outer variables).

### 4.4 `for` Lanes

```telos
for P [at index] in iterable {
  body
}
```

1. Evaluate `iterable` once under the canonical `Iterable`/`Iterator` protocol.
2. On each yielded element, attempt `P` once:
   - On `Match`: commit iteration-local bindings (plus `index: Int` if `at index` is present) and execute `body`.
   - On `NoMatch`: raise the compiler-synthesized pattern-mismatch runtime error (`for pattern did not match iterable value`).
3. Bare `for P in iterable` is a **required-match** site, never an implicit filter. Static iteration models the same required-match contract.

### 4.5 `let` and `const` Declarations

```telos
let P [: T] = expr
let mut P [: T] = expr
const P [: T] = expr
```

1. **Statically typed `let`:** `P` must be statically proven irrefutable against the established subject type:
   ```text
   Irrefutable(P, Subject) iff Proven(Subject \ Space(P) == Never)
   ```
   This admits wildcards, bare bindings, closed nominal products, closed tuples, closed records (without missing/optional required mismatches), single-variant sums, and proven-total OR-patterns with consistent bindings (e.g., `let (Ok(x) | Error(x)) = result`). Any refutable or `Blocked` pattern is rejected (`declaration.pattern_refutable`).
2. **Explicit `Dynamic` boundary (`let` only):** When the subject's static type is explicitly `Dynamic`, structural `Tuple`, `Record`, and recognized-sequence destructuring (`let (a, b) = d`, `let { a, b } = d`, `let [h, *t] = d`) lowers to a checked-boundary shape check that raises a runtime mismatch error on shape failure (`ADR-0046`).
3. **`const` declarations:** Require both a static-eligible initializer and strictly proven irrefutability (`Dynamic` is never admitted).
4. **Mutability (`let mut`):** Applies to all leaf bindings introduced by `P`; bindings stage and commit atomically once destructuring succeeds.
5. **Runtime `TestOf<B>` in declarations:** Always refutable (runtime carriers consume zero coverage space) and therefore rejected in `let` and `const`.

### 4.6 `matches` and `not matches`

Governed completely by [match-predicate.md](match-predicate.md).
