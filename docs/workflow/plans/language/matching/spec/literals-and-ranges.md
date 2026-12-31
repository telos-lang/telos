# Discrete Literal Patterns & Discrete Range Patterns

- **Owns:** Exact literal patterns (`Bool`, `Char`, `Int`, `String`, `Symbol`, `Unit`), canonical value normalization, `Float` exclusion, and discrete `Int`/`Char` range patterns (`a..b`, `a..=b`, `..b`, `..=b`, `a..`).
- **Related chapters:** [syntax-and-grammar.md](syntax-and-grammar.md), [guards-and-coverage.md](guards-and-coverage.md), [selectors-and-interception.md](selectors-and-interception.md).

---

## 1. Exact Literal Patterns (`MATCH-I06`)

An exact literal pattern tests semantic exactness (`staticEquivalent` / `exact(v)` in `type.exact`) using compiler-owned scalar identity. It never dispatches user-overridable `==` and never performs cross-type numeric coercion.

| Literal Form | Examples | Semantic Type Space | Canonical Identity & Normalization |
|---|---|---|---|
| **Boolean** | `true`, `false` | `exact(true)`, `exact(false)` | Closed 2-value domain (`Bool == exact(true) \| exact(false)`). |
| **Character** | `'a'`, `'\n'`, `'\u{1F642}'` | `exact(ch)` | Unicode scalar value (`U+0000..=U+D7FF`, `U+E000..=U+10FFFF`). Escape spelling does not affect identity (`'a' == '\u{61}'`). |
| **Integer** | `0`, `42`, `-7`, `0xFF`, `1_000` | `exact(n)` | Arbitrary-precision mathematical `Int` identity (`-0`, `0`, `0x0`, `0_0` all normalize to `exact(0)`). Representation-independent across immediate and heap big integers. |
| **String** | `"ok"`, `"line\n"` | `exact(s)` | Exact UTF-8 scalar sequence identity (`"a"` and `"\u{61}"` normalize to `exact("a")`). Interpolated strings are forbidden (`pattern.interpolated-string`). |
| **Symbol** | `#ok`, `#"a-b"` | `exact(#ok)` | Canonical interned `Symbol` identity when the scrutinee domain is `Symbol` (see [selectors-and-interception.md](selectors-and-interception.md) §2 for `#name` disambiguation against `Selector`). |
| **Unit** | `()` | `Unit == exact(())` | Unique nullary `Tuple<>` singleton. |
| **Exact Selector** | `#render(_)`, `#name=(_)`, `#[_]` | `exact(#sel)` | Canonical `(Base, Kind, Slots)` identity; specified in [selectors-and-interception.md](selectors-and-interception.md). |

### 1.1 No Numeric Cross-Coercion

In Telos, `1 == 1.0` holds under ordinary equality while `1 === 1.0` is `false` (`values.md`, `numeric-types.md`). Pattern matching follows exactness:

- Matching a scrutinee of type `Number` (or `Int | Float` or `Any`) against `1` matches **only** the `Int` value `1` (`exact(1) <: Int <: Number`), never the `Float` value `1.0`.
- Matching a scrutinee of static type `Float` against `1` is statically `Impossible` (`Float & exact(1) == Never`).

### 1.2 Exclusion of `Float` Literals and `Float` Ranges

`Float` literals (`0.0`, `-0.0`, `3.14`) and `Float` ranges (`0.0..1.0`) are **forbidden** in pattern position (`pattern.float-literal-unsupported`).

- IEEE-754 binary64 has signed zeroes (`+0.0` vs `-0.0`), non-reflexive `NaN`, and no ratified static exact-identity law in `type.static-value`.
- Match floating-point values using a binding and an explicit guard:

```telos
match x {
  v if v.isNaN => "nan"
  v if v == 0.0 => "zero"
  v if v > 0.0 => "positive"
  _ => "negative"
}
```

---

## 2. Discrete Range Patterns (`Int` and `Char`)

Range patterns match discrete intervals over the two compiler-owned totally ordered scalar domains: arbitrary-precision **`Int`** and Unicode scalar **`Char`**.

### 2.1 Syntax & Denoted Interval Sets

| Syntax | `Int` Mathematical Set | `Char` Unicode Scalar Set |
|---|---|---|
| `a..b` | `{ x ∈ ℤ \| a ≤ x < b }` | `{ c ∈ Scalar \| a ≤ c < b }` |
| `a..=b` | `{ x ∈ ℤ \| a ≤ x ≤ b }` | `{ c ∈ Scalar \| a ≤ c ≤ b }` |
| `..b` | `{ x ∈ ℤ \| x < b }` | `{ c ∈ Scalar \| U+0000 ≤ c < b }` |
| `..=b` | `{ x ∈ ℤ \| x ≤ b }` | `{ c ∈ Scalar \| U+0000 ≤ c ≤ b }` |
| `a..` | `{ x ∈ ℤ \| a ≤ x }` | `{ c ∈ Scalar \| a ≤ c ≤ U+10FFFF }` |

- `a..=b` has an explicit inclusive upper bound; unbounded inclusive `a..=` is not valid syntax.
- Bare `..` is not a pattern (use `_`).
- Range comparison uses compiler-owned mathematical integer order / Unicode scalar order, never user-overridable `<` or `<=>`.

### 2.2 Well-Formedness Rules

1. **Domain uniformity:** Both endpoints of a bounded range must belong to the same discrete domain (`Int` or `Char`). Mixing `'a'..10` is `pattern.range-domain-mismatch`.
2. **Non-emptiness:**
   - `a..b` requires `a < b`; otherwise compile error `pattern.empty-range`.
   - `a..=b` requires `a <= b`; if `a > b`, compile error `pattern.empty-range`.
   - `..'\u{0}'` is empty and rejected with `pattern.empty-range`.
   - `a..=a` (or `a..b` where `b == a + 1`? No — `a..a+1` is idiomatic when expressing half-open slices, so only `a..=a` emits warning `pattern.singleton-range`, normalized to `exact(a)`).
3. **Subject compatibility:**
   - An `Int` range pattern has space contained in `Int`; against a scrutinee disjoint from `Int` (e.g., `String` or `Float`), the pattern is `Impossible`.
   - A `Char` range pattern has space contained in `Char`; against a scrutinee disjoint from `Char` (e.g., `Int`), the pattern is `Impossible`.
4. **`Char` surrogate-gap exclusion:**
   - Valid `Char` values occupy `[U+0000..=U+D7FF] ∪ [U+E000..=U+10FFFF]`.
   - Surrogate code points (`U+D800..=U+DFFF`) are not inhabitants of `Char`.
   - A range spanning the gap (e.g., `'\u{D7FF}'..='\u{E000}'`) denotes `{ U+D7FF, U+E000 }` with no missing gap between them.
   - `'\u{0}'..='\u{10FFFF}'` covers the entire `Char` domain.
5. **Arbitrary-precision bounds:**
   - `Int` range endpoints and coverage interval arithmetic use exact arbitrary-precision `BigInt` values, never fixed-width `i64`/`u64`.
   - Adjacent integer intervals coalesce cleanly: `..0`, `0`, and `1..` (or `..0` and `0..`) partition `Int` with empty remainder (`R_final == Never`).

---

## 3. Coverage & Redundancy Behavior

- **`Bool`:** Finite 2-constructor domain (`true`, `false`). Matching both exhausts `Bool`; repeating either is `Redundant`.
- **`Int`:** Disjoint sorted union of `BigInt` intervals over `(-∞, +∞)`. Exact literal `n` is the point interval `[n, n]`. Overlapping intervals subtract precisely; an arm whose interval is completely covered by earlier unguarded arms is `Redundant`. Exhaustive iff the union of unguarded intervals covers `(-∞, +∞)`.
- **`Char`:** Disjoint sorted union of Unicode scalar intervals over `[U+0000..=U+D7FF] ∪ [U+E000..=U+10FFFF]`. Surrogates are excluded from gap computation. Exhaustive iff every valid scalar is covered.
- **`String` & `Symbol`:** Open infinite discrete domains. Normalized exact literals are tracked for duplicate/redundancy diagnostics (`"a"` followed by `"\u{61}"` is `Redundant`), and exhaustiveness always requires a catch-all (`_`, binding, or `is String`/`is Symbol`).

---

## 4. Examples

```telos
// Exhaustive Int partitioning via arbitrary-precision discrete ranges (no `_` needed)
classifyInt(_ n: Int) -> String {
  match n {
    ..0      => "negative"
    0        => "zero"
    1..=9    => "single digit"
    10..100  => "two digits"
    100..    => "large"
  }
}

// Exhaustive Char classification across Unicode scalars (surrogate gap handled automatically)
classifyChar(_ ch: Char) -> Symbol {
  match ch {
    '0'..='9'                 => #digit
    'a'..='z' | 'A'..='Z'     => #letter
    ' ' | '\t' | '\n' | '\r'  => #whitespace
    '\u{0}'..='\u{10FFFF}'    => #other
  }
}

// Exactness without numeric coercion on Number (`0` matches Int 0, never Float 0.0)
inspectNumber(_ num: Number) -> String {
  match num {
    0        => "exact int zero"
    1..=10   => "small positive int"
    n is Int => "other int: \(n)"
    f is Float if f == 0.0 => "float zero"
    _        => "other float"
  }
}

// Normalized exact String, Symbol, Bool, and Int matching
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
