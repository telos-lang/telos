# Nominal Products, Closed Sums, Anonymous Products & Collections

- **Owns:** Pattern semantics for anonymous ordered `Tuple`, anonymous unordered `Record`, nominal `data` products (ordered and unordered), closed sum `data` variants, recognized sequence patterns (`List`/`Array`/`Vector`), `Map` patterns, and arbitrary recursive nesting.
- **Related chapters:** [README.md](README.md), [syntax-and-grammar.md](syntax-and-grammar.md), [evaluation-and-sites.md](evaluation-and-sites.md), [guards-and-coverage.md](guards-and-coverage.md).

Proper `Pack` (`Pack<...>`, `Pack()`) is retired per `TDR-0111` and does not exist in the pattern language. `Tuple` is the sole public ordered anonymous product; `Record` is the sole public unordered anonymous product.

---

## 1. Anonymous Ordered Product: `Tuple` (`MATCH-I07`, `MATCH-I08`)

`Tuple` patterns mirror `docs/spec/lang/typing/tuple-and-record-typing.md` and `TDR-0111`. A `Tuple` consists of two independent **ordered** lanes:

1. the **positional lane** (0-based indexed entries);
2. the **labeled lane** (ordered, uniquely `Symbol`-labeled entries).

Labeled entries never advance the positional index.

### 1.1 Closed-by-Default Exactness

Rest-free `Tuple` patterns match exact lane shapes:

- `()` matches `Unit` (`Tuple<>`: 0 positional, 0 labeled).
- `(a,)` matches exactly 1 positional, 0 labeled.
- `(a, b)` matches exactly 2 positional, 0 labeled.
- `(a, name: n)` matches exactly 1 positional and 1 labeled entry `#name`.
- `(_: name)` is the restricted pun for `name: name`; it always binds variable `name` (never a contextual nullary variant).

**Ordered labeled lane:** Unlike `Record`, `Tuple` labeled entries are **order-sensitive** (`TDR-0111`, `tuple-and-record-typing.md` §10.1):

- `(a: x, b: y)` matches `(a: 1, b: 2)` and does **not** match `(b: 2, a: 1)`.
- Labeled remainders (`**lab`, `...`) match only trailing labeled entries occurring **after** the fixed labeled prefix in order.

### 1.2 Discard (`...`) and Capture (`*`, `**`, `***`) Remainders

| Pattern | Positional Lane | Labeled Lane | Remainder Type on Closed Subject |
|---|---|---|---|
| `(a, b, ...)` | `>= 2` (trailing discarded) | closed (`0`) | — |
| `(k: v, ...)` | closed (`0`) | prefix `[#k]` (trailing discarded) | — |
| `(a, ..., k: v, ...)` | `>= 1` (trailing discarded) | prefix `[#k]` (trailing discarded) | — |
| `(...)` | open (discarded) | open (discarded) | — |
| `(a, *pos)` | `>= 1`; `pos` captures positional tail | closed (`0`) | `(Int, String, Bool)` → `pos: (String, Bool)` |
| `(k: v, **lab)` | closed (`0`) | prefix `[#k]`; `lab` captures labeled tail | `(k: Int, m: String)` → `lab: (m: String)` |
| `(a, *pos, k: v, **lab)` | `>= 1`; captures positional tail | prefix `[#k]`; captures labeled tail | each lane keeps its exact residual `Tuple` type |
| `(a, k: v, ***all)` | `>= 1`; captures remaining pos | prefix `[#k]`; captures remaining lab | `(Int, String, k: Bool, m: Char)` → `all: (String, m: Char)` |

Remainder typing on open `Tuple` subjects preserves lane bounds:

- On `(Int, *: Number)`, `(a, *pos)` binds `a: Int`, `pos: (*: Number)`.
- On `(k: Int, **: String)`, `(k: v, **lab)` binds `v: Int`, `lab: (**: String)`.
- On `(Int, ***)` / `(...)`, `(a, ***all)` binds `a: Int`, `all: (...)`.

Remainder sub-patterns are recursive `Tuple` patterns: `(head, *(second, third))` is valid, whereas `(head, *[a, b])` is rejected because a `Tuple` remainder is a `Tuple`, not a `List`.

### 1.3 Well-Formedness

- Positional entries precede labeled entries.
- At most one positional rest (`*` or positional `...`), placed at the end of the positional lane.
- At most one labeled rest (`**` or labeled `...`), placed at the end of the labeled lane.
- At most one complete rest (`***`), mutually exclusive with `*`, `**`, and lane-local `...`.
- Labels within the labeled lane must be unique (`pattern.duplicate-key`).

---

## 2. Anonymous Unordered Product: `Record` (`MATCH-I07`, `MATCH-I08`)

`Record` patterns mirror `docs/spec/lang/typing/type/type.record-row.md`. A `Record` is an **unordered** product keyed by `FieldKey = Symbol | String | Int | Bool`.

### 2.1 Key Identity & Syntax

- Unordered identity (`T0703`): `{ a: x, b: y }` and `{ b: y, a: x }` match identical `Record` values.
- Symbol keys use bare `name`, `#name`, or quoted `#"name"`.
- Non-symbol or computed `FieldKey`s use bracketed static expressions: `{ ["content-type"]: ct, [0]: first, [true]: flag }`.
- Shorthand `{ name }` expands to `name: name` and always introduces a variable binding `name`.
- Duplicate `FieldKey`s in one pattern are compile errors (`pattern.duplicate-key`).

### 2.2 Closed-by-Default Exactness, Discard (`...`), and Capture (`**rest`)

- `{}` matches the exact empty `Record<>` (zero fields).
- `{ a, b: p }` matches a `Record` whose key set is **exactly** `{ #a, #b }`. Surplus keys fail to match.
- `{ a, b: p, ... }` matches any `Record` containing `#a` and `#b`, discarding all other keys.
- `{ a, b: p, **rest }` matches any `Record` containing `#a` and `#b`, binding `rest` to a `Record` containing all remaining keys with `#a` and `#b` removed from its row type.
- `{ ... }` matches any `Record` (`{ ... }`).
- `...` and `**rest` are mutually exclusive and must appear last.

#### Exact Static Typing of `**rest`

| Subject Record Type | Pattern | Type of `rest` |
|---|---|---|
| `{ a: Int, b: String, c?: Bool }` | `{ a, **rest }` | `{ b: String, c?: Bool }` (preserves optionality) |
| `{ a: Int, b: String }` | `{ a, b, **rest }` | `{}` (exact empty `Record<>`) |
| `{ a: Int, **: String }` | `{ a, **rest }` | `{ **: String }` |
| `{ a: Int, ... }` | `{ a, **rest }` | `{ ... }` |
| `{ a: Int, **R }` (captured tail) | `{ a, **rest }` | `R` (preserves captured tail correlation per `T0714`) |

### 2.3 Optional Field Partitioning & Bounded Coverage

Closed-by-default matching partitions optional Record fields cleanly without extra syntax:

- Given `user: { id: Int, email?: String }`:
  - `{ id }` matches **only** when `email` is absent.
  - `{ id, email }` matches **only** when `email` is present (binding `email: String`).
  - Together, `{ id }` and `{ id, email }` exhaust `{ id: Int, email?: String }`.
- Given open `row: { id: Int, email?: String, ... }`:
  - `{ id }` matches only exact 1-key `{ id: _ }` (absent `email` and empty tail).
  - `{ id, email }` matches only exact 2-key `{ id: _, email: _ }` (empty tail).
  - `{ id, email, ... }` matches present `email` with arbitrary extra keys.
  - `{ id, ... }` matches regardless of `email` presence or tail and exhausts `row`.

**Bounded splitting rule:** To prevent $2^N$ blowup on records with many optional fields, coverage branches **only** on optional keys referenced by at least one pattern in the match matrix. Untouched optional keys remain abstracted as one untouched-optional-row component (constrained to `Absent` only by closed rest-free patterns).

---

## 3. Nominal Products: `data` Ordered & Unordered (`MATCH-I07`, `MATCH-I09`)

Governed jointly with `docs/spec/lang/product/decomposition-and-reflection.md`.

### 3.1 Contextual & Qualified Forms

- **Ordered nominal product** (`data Point(_ x: Int, _ y: Int)`):
  - Contextual: `(x, y)` (when the established subject type resolves to `Point`; never structurally coerces one nominal owner into another).
  - Qualified: `Point(x, y)`, `Point(x, ...)`, `geometry.Point(x, y)`.
  - Applied generic: `Pair<Int>(a, b)`.
  - All-hidden projected surface: `State()` (establishes nominal membership, observes zero fields).
- **Unordered nominal product** (`data Account { id: Int, name: String, _secret: String }`):
  - Contextual: `{ id, name }`.
  - Qualified: `Account { id, name }`, `Account { id, ... }`, `Box<String> { value }`.
  - All-hidden projected surface: `Secret {}`.

### 3.2 Viewer Projection Authority (`DATA-DECOMP-PROJECTED`)

1. Patterns observe only components in the lexical viewer's projection surface (components with an accessible synthesized getter).
2. Slot-only components (`_secret`) are never destructurable at any authority.
3. Rest-free nominal product patterns are exact over the **viewer's visible projection surface** — hidden components never force a rest marker and never leak count, names, types, or positions into diagnostics (`DATA-DIAG-NO-LEAK`).
4. `...` discards unmatched **visible** components only.
5. **No binding rest on nominal products:** `*rest`, `**rest`, and `***rest` are compile errors (`pattern.nominal-binding-rest`) on nominal products. Nominal products are neither anonymous `Tuple`s nor `Record`s, and rest capture cannot soundly materialize hidden state.
6. **Applied generic targets:** `Pair<Int>(a, b)` tests both nominal ownership and generic specialization via the certified membership kernel (`type-tests-and-or-patterns.md`). Omitted generic arguments resolve from the subject; missing specialization evidence fails closed rather than erasing to `Any` or `Dynamic`.
7. **Not construction or getter dispatch:** Nominal product patterns read canonical `DataComponentId` projections directly. Constructor defaults, constructor visibility, and user-defined getters do not govern pattern admission or execution.

---

## 4. Closed Sums: `data` Variants (`MATCH-I10`)

Governed jointly with `docs/spec/lang/product/sums-and-variants.md` and `docs/spec/lang/objects/enums.md`.

### 4.1 Variant Pattern Forms

- **Explicitly qualified:** `Result::Ok(v)`, `Option<Int>::Some(n)`, `Option::None`, `Event::Created(id, source: s)`.
- **Contextual (unqualified):** `Ok(v)`, `None` when the subject domain unambiguously determines the owning sum.
- **Whole variant family:** `Case*` / `Owner::Case*` (matches every reachable viewer-admitted exact variant belonging to that family).
- **Selector-gap family:** `Case(first, ..., label: last)` (matches every reachable viewer-admitted exact variant in that family matching the prefix/suffix selector slots).

### 4.2 Projected Candidate Sets & GADT Proofs

1. **Projected candidate selection (`SUM-PATTERN-PROJECTED-CANDIDATES`):** A constructor-shaped variant pattern selects every reachable, viewer-admitted exact variant of the resolved family whose observable payload shape satisfies the pattern. Distinct canonical `VariantId`s are retained; hidden constructor slots cannot disambiguate decomposition.
2. **Multi-candidate joining:** When a projected or family pattern admits multiple reachable exact cases, shared bindings join via semantic union (`T1 | T2`) and branch proofs intersect across all admitted candidates (same rule as OR patterns).
3. **Single-candidate exact refinement & GADT equalities:** When a variant pattern selects one exact `VariantId`, it refines the scrutinee to that exact-case type (exposing exact-case-only behavior) and adds case-local generic substitutions and GADT result equalities to `BranchProofEnvironment`.
4. **GADT impossibility:** Cases whose result equations contradict the applied scrutinee type are excluded from exhaustiveness obligations (`Impossible` if written explicitly).
5. **Sum roots are not products (`SUM-PRODUCT-DISJOINT`):** Root structural requirements on a sum root do not turn the sum root into a product; sum values match via variant patterns (or `is` / nested patterns), never root-level product patterns.

---

## 5. Recognized Sequences & `Map` Patterns (`MATCH-I11`)

### 5.1 Sequence Patterns (`[p1, ..., pn]`, `[p1, *rest]`, `[p1, ...]`)

- **Admitted owners:** Strictly the recognized canonical indexed sequence family — **`List<T>`**, **`Array<T>`**, and **`Vector<T, N: Int>`** (resolved by canonical `DeclarationId`, never duck-typed by `size`/`at(_)`).
- **Length semantics:**
  - `[p1, ..., pn]` matches exact length `n`. On `Vector<T, ConstInt(m)>`, matches iff `m == n` (otherwise `Impossible`).
  - `[p1, ..., pn, *rest]` and `[p1, ..., pn, ...]` match length `>= n` (`...` is discard shorthand for `*_`). On `Vector<T, ConstInt(m)>`, requires `m >= n` (otherwise `Impossible`).
- **`*rest` owner preservation:** `*rest` materializes a sequence of the **same canonical owner family** as the matched scrutinee (`List<T>` → `List<T>`, `Array<T>` → `Array<T>`, `Vector<T, N>` → `Vector<T, N - k>` for known `ConstInt(n)` with prefix length `k`, or `Vector<T, N>` when `k == 0`; symbolic `k > 0` fails closed with `Blocked` rather than degrading to `Array<T>` or an unsound extent). Runtime `Array` `*rest` always allocates a fresh mutable `Array`. On a union subject `List<Int> | Array<Int>`, `*rest` has type `List<Int> | Array<Int>`. On `Any`/`Dynamic`, the runtime check accepts any of the three recognized owners and slices with that owner's family.
- **Coverage:** Non-negative length/prefix domain (`len == 0`, `len == 1`, ..., `len >= k`). On `Vector<T, ConstInt(n)>`, coverage knows exact length `n` and decrements through `Vector<T, n - 1>` down to `Vector<T, 0>`; symbolic `Vector<T, N>` produces `Blocked(ReflectionBoundary)`. Thus `[]`, `[x]`, and `[_, _, ...]` exhaust `List<T>`, `Array<T>`, or `Vector<T, N>`.

### 5.2 `Map` Patterns (`Map { ... }`)

- **`Map {}`:** Matches an **empty** canonical `Map` (`size == 0`).
- **`Map { ... }`:** Matches **any** canonical `Map`.
- **`Map { k1: p1, ..., kn: pn }` (optional trailing `, ...`):** Required-key subset match. Verifies canonical `Map` ownership, tests presence of each static key `k_i` (`Symbol`, `String`, `Int`, `Bool`) using `Map`'s canonical key equivalence, and recursively matches each value against `p_i`. Surplus keys are allowed. Duplicate static keys are compile errors (`pattern.duplicate-key`).
- **Coverage:** Tracks `Empty` vs `NonEmpty`; required-key subset patterns remain opaque. `Map {}` + `Map { ... }` (or `_`) exhausts `Map<K, V>`.

---

## 6. Deep Recursive Nesting

Every coordinate, field, payload element, sequence element, remainder (`*`/`**`/`***`), map value, type-test inner pattern (`P is T`), and OR-alternative accepts any recursive `Pattern`. Failure at any nested depth rolls back all staged bindings for the enclosing attempt (`MATCH-I04`).

---

## 7. Examples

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

// Nominal products, ordered Tuple, unordered Record with exact optional-field split
describeShape(_ item: Point | Account | (Int, label: String) | { id: Int, tag?: String }) -> String {
  match item {
    Point(0, 0)                   => "origin"
    Point(x, ...)                 => "point at x=\(x)"
    Account { id: 1..=100, name } => "early account \(name)"   // _passwordHash hidden; rest-free exact
    Account { id, ... }           => "account #\(id)"
    (n, label: "primary")         => "primary \(n)"
    (_, label: l)                 => "labeled \(l)"
    { id, tag }                   => "tagged \(id): \(tag)"    // tag present
    { id }                        => "untagged \(id)"          // tag absent — exhaustive
  }
}

// Tuple two-lane remainder capture + Record remainder capture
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

// GADT nested matching (LitBool and Pair are impossible for Expr<Int>)
evalInt(_ expr: Expr<Int>) -> Int {
  match expr {
    Expr::LitInt(0) => 0
    Expr::LitInt(n) => n
  }
}

// Recognized sequence + Map nested matching
inspectPayload(_ items: Array<Int>, _ headers: Map<String, String>) -> String {
  match (items, headers) {
    ([], Map {})                          => "empty"
    ([only], Map { "mode": "single" })    => "single \(only)"
    ([head, *tail], Map { "tag": t, ... }) => "head=\(head) rest=\(tail) tag=\(t)"  // tail : Array<Int>
    ([_, ...], _)                         => "non-empty"
    ([], _)                               => "empty items with headers"
  }
}
```
