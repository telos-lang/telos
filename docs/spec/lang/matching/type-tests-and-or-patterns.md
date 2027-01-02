# Type-Test Patterns (`P is T`, `is T`) & OR Patterns (`P1 | P2`)

- **Owns:** Positive type-test patterns (`P is T` and shorthand `is T`), shared membership-kernel integration, runtime `TestOf<B>` targets, grouped intersection patterns `(P is T) is U`, and complete top-level and nested OR-pattern semantics (`P1 | P2`).
- **Related chapters:** [syntax-and-grammar.md](syntax-and-grammar.md), [evaluation-and-sites.md](evaluation-and-sites.md), [guards-and-coverage.md](guards-and-coverage.md).

---

## 1. Type-Test Patterns (`MATCH-I12`, `MATCH-I13`)

A type-test pattern tests semantic type membership **first** via Telos's one certified membership kernel (`docs/spec/lang/typing/type-tests.md`, `TT-ONE-MEMBERSHIP-KERNEL`), then matches the inner pattern against the narrowed value.

### 1.1 Forms

- **General postfix form:** `P is T` — tests whether value `v` inhabits `T`; if true, narrows the subject domain and attempts `P` against `v`.
- **Anonymous prefix shorthand:** `is T` — pure syntax sugar for `_ is T`.
- **Variable-binding special case:** `name is T` — `P` is `Pattern::Name(name)`; binds `name` at the strongest statically justified refinement.
- **Explicit grouped intersection:** `(P is T) is U` — tests `v is U` first (narrowing to `R_i & U`), then tests `v is T` (narrowing to `R_i & U & T`), then attempts `P`. Unparenthesized chaining `P is T is U` is forbidden (`pattern.chained-type-test`).
- **Positive only:** `is not T` and `P is not T` are forbidden in pattern position (`pattern.negated-type-test`).

### 1.2 Target Resolution & Formation

Target `T` parses as `PatternTypeTarget` (`CallableTypeNoUnion`; see [syntax-and-grammar.md](syntax-and-grammar.md) §3.1) and resolves identically to `type-tests.md` §§4.2, 4.4:

1. **Static proper type `T` (`kind(T) == Type`):**
   - Admits nominal types, applied generics (`List<Int>`), structural `Tuple`/`Record` types, callable types (`(Int) -> String`, `(Int) -> (Int | String)`), exact-case types (`Option<Int>::Some(_)`), existential trait types (`any Display`), type parameters (`T: Type`), associated projections, and parenthesized unions (`(Int | String)`).
   - Unapplied constructors (`List`), `Dynamic`, and `Kind` values (`Kind::Type`) are compile errors.
2. **Runtime carrier target `t : TestOf<B>`:**
   - Must resolve to a runtime lexical binding or path expression whose static type is `TestOf<B>` (not an arbitrary call expression, per `type-tests.md` §4.4).
   - Plain `Type`, `SubtypeOf<B>`, or `AnyForm` values are rejected (`type-test.invalid-target-kind`); obtain `TestOf<B>` first via `.asTest`.
   - Total at runtime; statically narrows subject `R_i` to `R_i & B` while retaining the exact runtime-denoted subtype as a runtime fact.

### 1.3 Classification & Execution

Given residual subject space `R_i`:

| Classification | Execution & Refinement | Coverage Contribution |
|---|---|---|
| `ProvenTrue` (`R_i <: T`) | Runtime membership test may be elided; warn `pattern.type-test-always-true` if `T` adds no narrowing; attempt `P` under `R_i`. | `space_within(P, R_i)` |
| `ProvenFalse` (`solve(R_i & T == Never) == Proven`) | Never matches; `P` not executed; arm/alternative is `Impossible`. | `Never` |
| `RuntimeDependent(plan)` (static `T`) | Execute certified membership `plan`; on true, attempt `P` under `R_i & T`. | `space_within(P, R_i & T)` |
| `RuntimeCarrier(t: TestOf<B>)` | Evaluate `t` once when reached; execute carrier test; on true, attempt `P` under `R_i & B`. | Reachable iff `R_i & B != Never`; consumes **zero** space from `R_i` |
| `Unsupported(reason)` | Compile error (missing generic witness, erased applied specialization, or unavailable structural test). Never degrades to `false`. | Compilation fails |
| `Blocked(reason)` | Coverage and usefulness become `Blocked`; never proves impossibility or exhaustiveness. | `Blocked` |

### 1.4 Zero Dispatch Authority

An ordinary method named `is`, `is!`, or `matches` never supplies pattern membership or flow-refinement authority. Overriding such a method cannot alter `P is T` or `is T`.

---

## 2. OR Patterns (`P1 | P2`) (`MATCH-I14`)

An OR pattern `P1 | P2 | ... | Pn` denotes the ordered union of its alternative pattern spaces.

### 2.1 Placement

- Valid at top level and arbitrarily nested inside any sub-pattern of any refutable site (`match`, `if let`, `while let`, `for`, `matches`, `not matches`).
- Valid in `let`/`const` declarations **only** when statically proven irrefutable (`Proven(Subject \ space(P1 | ... | Pn) == Never)`), e.g., `let (Ok(v) | Error(v)) = result`.

### 2.2 Evaluation Order & Staging

Alternatives test strictly left-to-right (`MATCH-I03`):

1. Attempt `P1` against `v` into an alternative-local staging frame.
2. If `P1` succeeds, commit its staged bindings into the enclosing arm's staging frame and skip `P2..Pn`.
3. If `P1` fails, discard `P1`'s partial staged bindings and attempt `P2`, continuing through `Pn`.
4. If all alternatives fail, the OR pattern yields `NoMatch`.

### 2.3 Binding Consistency, Linearity & Type Joining

1. **Linearity:** No single alternative `P_k` may bind the same identifier more than once (`pattern.duplicate-binding`).
2. **Syntactic binding-name parity:** Every syntactic alternative `P_1, ..., P_n` must declare the **exact same set of binding names** (`pattern.or-binding-mismatch`). Parity is enforced across all syntactic alternatives, including any alternative statically classified as unreachable, so refactoring an unreachable branch never silently alters binding validity.
3. **Semantic union type join:** For each shared binding name `x`, if reachable alternatives bind `x` at types `T_1, ..., T_m`, the published binding receives the canonical normalized union type `T_1 | ... | T_m`.
4. **Proof intersection (`MATCH-I14`):** Only branch proofs (GADT equalities, `Site::Sel` equalities, exact-case refinements) provably established by **every reachable alternative** survive outside the OR pattern. Alternative-local GADT equations never leak across `|`.

### 2.4 Coverage & Per-Alternative Usefulness

- **Pattern space:** `space(P1 | ... | Pn) = space(P1) | ... | space(Pn)`.
- **Sequential alternative usefulness:** Starting from residual `R^{(0)} = R_i`, alternative `P_k` is checked against `R^{(k-1)}`:
  - If `Proven(space(P_k) & R^{(k-1)} == Never)`, emit `match.unreachable-arm` on `P_k` alone (the enclosing arm remains `Useful` if another alternative is useful).
  - Update `R^{(k)} = R^{(k-1)} \ space(P_k)`.

---

## 3. Examples

```telos
// Type-test patterns: anonymous `is T`, union targets `(A | B)`, nested destructuring, grouped intersection
inspect(_ value: Any) -> String {
  match value {
    0 is Int                           => "zero"
    n is (Int | String)                => "scalar: \(n)"
    is Bool                            => "boolean"
    [head is Int, *tail] is List<Int>  => "int list head=\(head) rest=\(tail)"
    { a: x is Int, b: is String }      => "record a=\(x)"
    f is (Int) -> (Int | String)       => "fn: \(f(1))"
    (rw is Readable) is Writable       => "read-write: \(rw)"
    Ok(is Int) | Error(is Int)         => "wrapped int"
    _                                  => "other"
  }
}

// Runtime TestOf<B> carrier inside a pattern
matchWithCarrier(_ value: Any, _ shapeTest: TestOf<Shape>) -> String {
  match value {
    s is shapeTest => s.describe()     // s : Shape (Any & Shape)
    _              => "unmatched"      // required: runtime TestOf<B> consumes zero space
  }
}

// OR patterns: union-joined shared bindings, nested ORs, and irrefutable `let`
data Result<T, E> {
  Ok(_ value: T)
  Error(_ error: E)
}

extractDisplay(_ res: Result<Int, String>) -> String {
  match res {
    Ok(payload) | Error(payload) => "\(payload)"   // payload : Int | String
  }
}

parseToken(_ token: (Symbol, Int | Char)) -> String {
  match token {
    (#add | #sub, n is Int)            => "arith \(n)"
    (#open, '(' | '[' | '{')           => "delimiter"
    (#lit, (0..=9) is Int | '0'..='9') => "digit"
    _                                  => "other"
  }
}

let (Ok(v) | Error(v)) = res           // valid irrefutable `let`; v : Int | String
```
