# Normative Diagnostic Catalog & Conformance Matrix

- **Owns:** Complete diagnostic code registry for pattern matching, privacy guarantees on diagnostics, discriminating conformance matrix across semantic/static/runtime/artifact layers, and deliberate preclusions/deferrals.
- **Related chapters:** All chapters in [README.md](README.md).

---

## 1. Normative Diagnostic Catalog

All diagnostics emitted to a weaker viewer must obey `DATA-DIAG-NO-LEAK` (never revealing hidden component names, positions, types, counts, or inaccessible variant details).

| Diagnostic Code | Severity | Trigger & Required Guidance |
|---|---|---|
| `pattern.float-literal-unsupported` | Error | `Float` literal or `Float` range in pattern position; direct author to use a binding + guard (`x if x == ...`). |
| `pattern.interpolated-string` | Error | Interpolated string literal in pattern position. |
| `pattern.range-domain-mismatch` | Error | Range pattern endpoints have mismatched or non-discrete types (only `Int` and `Char` admitted). |
| `pattern.empty-range` | Error | Empty discrete range (`a..b` with `a >= b`, `a..=b` with `a > b`, or `..'\u{0}'`). |
| `pattern.singleton-range` | Warning | `a..=a` range denoting a single scalar; suggest exact literal `a`. |
| `pattern.nominal-binding-rest` | Error | `*rest`, `**rest`, or `***rest` on a nominal `data` product; suggest `...` discard rest. |
| `pattern.chained-type-test` | Error | Unparenthesized `P is T is U`; suggest `(P is T) is U` or a guard `x is T if x is U`. |
| `pattern.negated-type-test` | Error | `is not T` or `P is not T` in pattern position; suggest arm order or guard. |
| `pattern.type-union-parens` | Error | Ambiguous `P is A \| B` or `is A \| B`; suggest `is (A \| B)` for a union target or `is A \| is B` for an OR-pattern. |
| `pattern.or-binding-mismatch` | Error | Syntactic OR-pattern alternatives declare different binding-name sets. |
| `pattern.duplicate-binding` | Error | Same variable name bound more than once in a single alternative. |
| `pattern.duplicate-key` | Error | Duplicate Tuple label, Record `FieldKey`, or Map static key in one pattern. |
| `pattern.ambiguous-variant` | Error | Bare identifier matches multiple contextual nullary variants; require `Owner::Variant`. |
| `pattern.ambiguous-symbol-or-selector` | Error | Bare `#name` against a scrutinee admitting both `Symbol` and `Selector` (e.g., `Any`, `Dynamic`, `Symbol \| Selector`); suggest `#name is Symbol` or `#name is Selector`. |
| `pattern.type-test-always-true` | Warning | `P is T` where `R_i <: T` is statically proven and adds no narrowing. |
| `pattern.irrefutable-if-let` | Warning | `if let P = e` or `while let P = e` where `Proven(Subject \ space(P) == Never)`. |
| `declaration.pattern_refutable` | Error | Refutable or `Blocked` pattern in a typed `let` or `const` declaration. |
| `match.guard-non-bool` | Error | Match guard expression does not have static type `Bool`. |
| `match.guard-always-false` | Warning | Guard statically proven `false`; arm is unreachable. |
| `match.guard-always-true` | Warning | Guard statically proven `true`; guard is redundant. |
| `match.non-exhaustive` | Error | `R_final != Never`; emits authority-filtered round-trippable witnesses. |
| `match.unreachable-arm` | Warning | Arm or OR-pattern alternative has `Proven(Space(P) & R_i == Never)`. |
| `match.coverage-blocked` | Error | Required coverage, exhaustiveness, or membership proof is `Blocked`. |
| `matches.binding-not-allowed` | Error | Variable binding, Record `{ a }` / Tuple `(_: a)` pun, `name is T`, or named rest inside `matches` / `not matches`; suggest `_`, `is T`, `...`, or `if let`. |
| `matches.chained` | Error | Chained `matches` / `not matches` or unparenthesized mixing with comparison/equality operators. |
| `matches.negation-order` | Error | `x matches not P`; suggest `x not matches P` or `not (x matches P)`. |
| `matches.always-true` | Warning | `matches` / `not matches` test statically proven always `true` (subject still evaluates once). |
| `matches.always-false` | Warning | `matches` / `not matches` test statically proven always `false` (subject still evaluates once). |
| `proof.refinement.escape` | Error | Branch-local GADT, selector, or `TDR-0106` guard proof escapes its arm body. |
| `proof.refinement.open_runtime_condition` | Error | Open `TDR-0106` proof predicate inside a runtime-lowered guard. |
| `type-test.invalid-target-kind` | Error | Runtime target-kind mismatch in type-test patterns (retained live code string per `MATCH001` ruling `R3`). |

---

## 2. Discriminating Conformance Matrix

Every row below specifies an executable conformance obligation that distinguishes the ratified rule from a plausible defective alternative. Unless noted as compile-only, each row requires semantic, static-evaluation (where static-eligible), runtime, and source-denied `.telosc` artifact parity.

### 2.1 Literals & Discrete Ranges

| ID | Scenario | Required Behavior | Rules Out |
|---|---|---|---|
| `MC-LIT-01` | `match (1.0 as Number) { 1 => #int, _ => #other }` | Selects `#other` (`1` matches `Int` only, never `Float` `1.0`) | Cross-type `Int`/`Float` coercion |
| `MC-LIT-02` | `match n { 0 => 1, -0 => 2, _ => 3 }` | `-0` diagnosed `match.unreachable-arm` (`-0 == 0 == 0x0 == 0_0`) | Raw token text identity |
| `MC-LIT-03` | `match s { "a" => 1, "\u{61}" => 2, _ => 3 }` | `"\u{61}"` diagnosed `match.unreachable-arm` | Unnormalized escape comparison |
| `MC-LIT-04` | `match n { ..0 => -1, 0 => 0, 1.. => 1 }` on `Int` | Proven exhaustive with no `_`; handles values beyond `i64` | `i64`-bounded interval arithmetic |
| `MC-LIT-05` | `match c { '\u{0}'..='\u{D7FF}' => 1, '\u{E000}'..='\u{10FFFF}' => 2 }` on `Char` | Proven exhaustive with no `_`; surrogate gap not reported missing | Raw `u32` code-point interval gap |
| `MC-LIT-06` | `match x { 3.14 => ... }` and `match x { 0.0..1.0 => ... }` | Compile error `pattern.float-literal-unsupported` | Ad-hoc Float pattern matching |
| `MC-LIT-07` | User overrides `==` on a type or subclass; literal pattern executes | Pattern ignores user `==` completely | Method-dispatch equality in patterns |

### 2.2 Nominal Products, Sums, Tuples, Records & Nesting

| ID | Scenario | Required Behavior | Rules Out |
|---|---|---|---|
| `MC-PROD-01` | `match r { { id } => 0, { id, tag } => 1 }` on `{ id: Int, tag?: String }` | Proven exhaustive; `{ id }` matches only when `tag` absent | Open-by-default Record patterns |
| `MC-PROD-02` | `match { a: 1, b: 2 } { { a } => 1, { a, ... } => 2 }` | Selects arm 2; closed `{ a }` rejects surplus `b` | Implicit Record width matching |
| `MC-PROD-03` | `{ a, **rest }` on `{ a: Int, b?: String }` and `{ a: Int, **R }` | `rest : { b?: String }` and `rest : R` (`T0714` correlation preserved) | Losing optionality or row-variable identity |
| `MC-PROD-04` | Wide Record `{ id: Int, f1?: Int, ..., f30?: Int }` matched with `{ id, f1, ... }` + `{ id, ... }` | Proven exhaustive in polynomial time without $2^{30}$ blowup | Naive full optional powerset expansion |
| `MC-PROD-05` | `match (b: 2, a: 1) { (a: x, b: y) => 1, _ => 2 }` on `Tuple` | Selects arm 2 (Tuple labeled lane is ordered) | Treating labeled Tuples as unordered Records |
| `MC-PROD-06` | `match (1, 2, 3, k: "x", m: "y") { (a, *pos, k: kv, **lab) => ... }` | `a=1`, `pos=(2, 3)`, `kv="x"`, `lab=(m: "y")` | Conflating positional and labeled lanes |
| `MC-PROD-07` | `Account { id, name }` where `_passwordHash` is slot-only | Rest-free exact over visible surface; `Account { id, **rest }` errors (`pattern.nominal-binding-rest`); diagnostics never mention `_passwordHash` | Leaking hidden slots or binding rest on nominal data |
| `MC-PROD-08` | `Ok([1, (a, 2)])` against `Ok([1, (99, 3)])` | Whole arm fails; staged binding `a` rolled back and never visible | Partial binding leak on nested failure |
| `MC-PROD-09` | `evalInt(expr: Expr<Int>)` matching only `Expr::LitInt(_)` | Proven exhaustive; GADT-impossible `LitBool`/`Pair` omitted | Ignoring GADT result equalities in coverage |

### 2.3 Type-Test Patterns & OR Patterns

| ID | Scenario | Required Behavior | Rules Out |
|---|---|---|---|
| `MC-TYPE-01` | `match v { [h is Int, *t] is List<Int> => ..., _ => ... }` on reified `Any` | Accepts `List<Int>`, rejects `List<String>`, refines `h: Int`, `t: List<Int>` | Erased raw-class `List` test |
| `MC-TYPE-02` | `match v { n is Int \| String => ... }` vs `n is (Int \| String)` vs `is Int \| is String` | First errors (`pattern.type-union-parens`); second tests union; third is OR-pattern | Greedy `\|` union swallowing OR-patterns |
| `MC-TYPE-03` | `match f { g is (Int) -> Int \| h is (String) -> String => ... }` vs `f is (Int) -> (Int \| String)` | First parses as OR-pattern; second parses union return type | Callable return `->` swallowing OR `\|` |
| `MC-TYPE-04` | `(x is A) is B` vs `x is A is B` | First valid (tests `B` then `A`, binds `x: A & B`); second errors (`pattern.chained-type-test`) | Unparenthesized `is` chaining |
| `MC-TYPE-05` | `match v { s is runtimeTest => ... }` (`runtimeTest: TestOf<Any>`) without `_` | Non-exhaustive error (`match.non-exhaustive`) | Treating runtime `TestOf<B>` as total cover |
| `MC-OR-01` | `match res { Ok(x) \| Error(x) => x }` on `Result<Int, String>` | Compiles; `x : Int \| String`; GADT/case-specific facts not leaked across `\|` | Requiring exact equal types or unioning proofs |
| `MC-OR-02` | `ImpossibleCase(a) \| ValidCase(b)` | Compile error `pattern.or-binding-mismatch` despite first alternative being impossible | Ignoring binding parity on unreachable branches |

### 2.4 Match Guards

| ID | Scenario | Required Behavior | Rules Out |
|---|---|---|---|
| `MC-GRD-01` | `match f() { Some(n) if sideEffect(n) => 1, Some(n) => 2, None => 3 }` when `sideEffect` returns `false` | `f()` runs once; `sideEffect` runs once; staged `n` rolls back; arm 2 runs and returns `2` | Scrutinee re-evaluation or binding corruption |
| `MC-GRD-02` | `match n { x if x > 0 => 1, x if x <= 0 => 2 }` without unguarded fallback | Compile error `match.non-exhaustive` (`T1077`) | Unsound heuristic guard exhaustiveness |
| `MC-GRD-03` | `match x { v if false => 1, _ => 2 }` and `match x { v if true => 1 }` | First warns `match.guard-always-false`; second warns `match.guard-always-true` and proves exhaustive | Ignoring constant guard classification |
| `MC-GRD-04` | `match entry { { body, target } if body is String and target understands write(_) => target.write(body), _ => () }` | Arm body sees `body: String` and `target: Understands<write(_)>` | Dropping trusted guard refinements |
| `MC-GRD-05` | Guard mutates outer `let mut y: Animal` before arm body / next arm | Prior `Dog` refinement on `y` invalidated in arm body and later arms | Stale flow refinement across guard mutation |
| `MC-GRD-06` | `match x { v if Conforms<T, Display> => ... }` in runtime generic function | Compile error `proof.refinement.open_runtime_condition` (`TDR-0106` D5) | Unsound open runtime proof guard |

### 2.5 Selectors & Interception Routing

| ID | Scenario | Required Behavior | Rules Out |
|---|---|---|---|
| `MC-SEL-01` | `match invocation.selector` over closed `Store` covering `#get(_)`, `#set(_, _)`, `#delete(_)`, `#[...]=`, `#count` | Proven exhaustive with zero `_`; adding `#toString` warns `match.unreachable-arm` (`ROOT-PROXY-LOCAL`) | Requiring reserved `Any` selectors in interceptors |
| `MC-SEL-02` | `#get(_)` arm in `Intercept<Store>` | `Site::Sel == #get(_)`; `Arm::Arguments` reduces to `(String,)`, `Arm::Result` to `Option<String>` | Unreduced parametric `Arm` after exact match |
| `MC-SEL-03` | `#format(_)` on multi-arm `Formatter` followed by `match invocation.arguments` | Selector arm narrows route set; nested arguments match reduces to individual arm result type | Collapsing multi-arm entry to one arbitrary arm |
| `MC-SEL-04` | `#_=(_) \| #[...]=(_)` + `#save...` + `#_ \| #_(...) \| #[...]` on generic `Intercept<S>` | `#save...` is `Useful`; whole match proven exhaustive via 5-way `SelectorKind` partition | Treating partial overlap as redundant or missing 5-way totality |
| `MC-SEL-05` | `match x { #name => 1, _ => 2 }` where `x: Any` vs `x: Symbol` vs `x: Selector` | `Any` errors (`pattern.ambiguous-symbol-or-selector`); `Symbol` matches symbol; `Selector` matches getter selector | Silent arbitrary `#name` disambiguation |
| `MC-SEL-06` | `match sel { #+(_) => 1, #- => 2, _ => 3 }` | `#+(_)` matches binary `+` method; `#-` matches unary `-` getter | Conflating binary and unary operator selectors |

### 2.6 `matches` / `not matches` & Collections / Sites

| ID | Scenario | Required Behavior | Rules Out |
|---|---|---|---|
| `MC-PRED-01` | `x matches Some(_)` and `y matches { a: 3, b: _ }` on class overriding `.matches(_)` | Ignores overridden `.matches(_)`; executes compiler pattern match | Legacy `RelationOp::Matches` method send |
| `MC-PRED-02` | `x matches Some(v)`, `y matches { a: 3, b }`, `z matches n is Int` | Compile error `matches.binding-not-allowed` for all three | Allowing accidental bindings or shorthand puns in `matches` |
| `MC-PRED-03` | `if opt matches None { ... }`, `if rec matches { a: 3, b: _ } { ... }`, `if item matches (Account { id: 1, ... }) { ... }` | All parse cleanly without control-header `{` ambiguity | Mis-parsing `if`-body `{` as braced product pattern |
| `MC-PRED-04` | `if opt not matches None and opt.value > 0 { ... }` | Refines `opt` to exact `Option::Some<Int>` on RHS and body | Missing negative flow refinement on `not matches` |
| `MC-PRED-05` | `sideEffect() matches _` | Warns `matches.always-true`; `sideEffect()` executes exactly once | Eliding scrutinee evaluation on constant `matches` |
| `MC-COL-01` | `[h, *t]` across `List<Int>`, `Array<Int>`, `Vector<Int>` in static & runtime | Matches all three; `t` preserves `List<Int>` / `Array<Int>` / `Vector<Int>`; rejects duck-typed class with `size`/`at(_)` | `List`-only runtime class test or duck typing |
| `MC-COL-02` | `[0..]` vs `[0, ...]` vs `[...]` on `List<Int>` | `[0..]` matches 1-element list `>= 0`; `[0, ...]` matches `>= 1` starting with `0`; `[...]` matches any list | Lexer/parser conflation of `..` and `...` |
| `MC-COL-03` | `Map {}` vs `Map { #a: 1 }` against `Map { #a: 1, #b: 2 }` | `Map {}` fails (`size != 0`); `Map { #a: 1 }` succeeds (subset) | `Map {}` swallowing non-empty maps |
| `MC-SITE-01` | `let (Ok(x) \| Error(x)) = res` vs `let Ok(x) = res` vs `let (a, b) = dynVal` | First succeeds (`x: T \| E`); second errors (`declaration.pattern_refutable`); third emits checked `Dynamic` shape check | Rejecting total ORs or allowing refutable typed `let` |
| `MC-SITE-02` | `for (1, x) in [(1, 10), (2, 20)]` | Iteration 1 runs with `x=10`; iteration 2 raises pattern-mismatch error | Silent filtering `for` behavior |
| `MC-ART-01` | Export provider package containing all new pattern forms to `.telosc`; compile & run consumer source-denied | Exact behavioral, refinement, and diagnostic parity with direct source compilation | Dropping pattern metadata or membership plans across artifacts |

---

## 3. Deliberate Preclusions & Deferred Extensions

The following are explicitly outside this specification and require separate specification proposals if ever added:

1. **User-defined extractors / active patterns** — excluded from ordinary structural matching to preserve purity, representation independence, and sound exhaustiveness.
2. **Non-linear unification patterns (`Pair(x, x)`)** — precluded by linearity; use `Pair(x, y) if x == y`.
3. **Whole-value alias binding (`x @ P` / `P as x`)** — deferred; orthogonal future extension to `PatternAtom`.
4. **SMT-backed arbitrary guard exhaustiveness** — excluded to prevent solver nondeterminism, compile-time cliffs, and unsoundness over effectful guards.
5. **Filtering `for` loops** — precluded for bare `for P in xs`; future filtering requires distinct surface syntax.
6. **`Float` literal and `Float` range patterns** — excluded unless a canonical static `Float` identity law is ratified in `type.static-value`.
