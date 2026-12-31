# Match Guards, Coverage Algebra & Witness Presentation

- **Owns:** Arm-level match guards (`P if cond => body`), guard flow/proof refinement, T1077 sound guard exhaustiveness, the unified pattern-space coverage/usefulness/irrefutability lattice across all domains, three-state proof discipline, and authority-filtered round-trippable witness generation.
- **Related chapters:** [README.md](README.md), [evaluation-and-sites.md](evaluation-and-sites.md), [literals-and-ranges.md](literals-and-ranges.md), [products-sums-and-collections.md](products-sums-and-collections.md), [type-tests-and-or-patterns.md](type-tests-and-or-patterns.md), [selectors-and-interception.md](selectors-and-interception.md).

---

## 1. Match Guards (`P if cond => body`) (`MATCH-I15`)

### 1.1 Operational Semantics

For an arm `P if cond => body`:

1. Attempt `P` against snapshotted scrutinee `v` into an arm-local staging frame.
2. If `P` yields `NoMatch`, `cond` is **not** evaluated; proceed directly to the next arm.
3. If `P` yields `Match(staged)`:
   - Evaluate `cond` **once** with every binding in `staged` visible as an **immutable** local binding, and with `P`'s positive refinements and `BranchProofEnvironment` active.
   - `cond` must have static type `Bool` (`match.guard-non-bool` otherwise; Telos truthiness ban enforced).
   - If `cond` yields `true`: commit staged bindings and execute `body` once.
   - If `cond` yields `false`: discard all staged bindings and continue to the next arm against the original snapshotted `v`.
   - If `cond` transfers control abruptly (`throw`, `return`, fiber abort): propagate immediately without attempting later arms.

Guard effects on a non-selected arm (where `P` matched and `cond` returned `false`) are observable and occur strictly in source arm order.

### 1.2 Guard-to-Body Flow & Proof Refinement

Compiler-trusted refining conditions inside `cond` flow into `body` under the exact rules of `type-tests.md` §26 and `TDR-0106`:

| Guard Condition Form | Facts Propagated into `body` |
|---|---|
| `x is T` / `x is not T` | Value membership / exclusion refinement on refinable `x` |
| `x matches Q` / `x not matches Q` | Pattern-space intersection / exclusion refinement on refinable `x` |
| `x understands sel` | `Understands<Sel>` / `UnderstandsPattern<P>` evidence |
| `Conforms<A, Trait>`, `Equivalent<A, B>`, `Subtype<A, B>` | Scoped type-relation evidence (`TDR-0106`: valid in `type`/`const`/`const fn` or over closed exact types; open runtime predicates error with `proof.refinement.open_runtime_condition`) |
| `not C` | Inverted flow facts of `C` (`TDR-0106` negative proof facts prune only and never serve as evidence) |
| `C1 and C2` | `C2` checks under true facts of `C1`; `body` receives the union of true facts of both |
| `C1 or C2` | `C2` checks under false facts of `C1`; `body` receives joined value refinements (no positive `TDR-0106` proof evidence per D3) |
| Arbitrary `Bool` expression | No refinement |

- **Mutation invalidation (`type-tests.md` §27):** If `cond` mutates (or calls an effectful operation that may mutate) an outer mutable local, flow refinements on that outer local are invalidated for both `body` and all subsequent arms. Pattern bindings and snapshotted `v` remain valid.
- **No escape (`TDR-0106` D7):** Guard-established proof predicates cannot escape `body` (`proof.refinement.escape`).
- **Static evaluation (`const` / `type`):** Inside static-evaluated bodies, `cond` must be static-eligible (`const`-evaluable).

### 1.3 Practical Guard Exhaustiveness & Usefulness (T1077 Sound Baseline)

Given residual space `R_i` entering arm `i` (`P_i if G_i => B_i`):

1. **Pattern reachability first:** Compute `S_i = space(P_i) & R_i`.
   - If `Proven(S_i == Never)`: diagnose arm `Impossible`/`Redundant` regardless of `G_i`; `R_{i+1} = R_i`.
   - If `Blocked`: propagate `Blocked` (never report `Impossible` or `Exhaustive`).
2. **Constant guard classification (without SMT):** Classify `G_i` using Telos's existing static constant/proof classifier:
   - **`ProvenFalse`** (e.g., `false`, proven `x is Disjoint`, refuted `Equivalent<Int, String>`): warn `match.guard-always-false`; arm is unreachable and excluded from result joins; `R_{i+1} = R_i`.
   - **`ProvenTrue`** (e.g., `true`, proven `x is Super`, proven `Conforms<Int, Display>`): warn `match.guard-always-true`; arm behaves as unguarded and consumes `space(P_i)`: `R_{i+1} = R_i \ space(P_i)`.
   - **Runtime-dependent (all other `Bool` expressions):** arm is `Useful`; **`R_{i+1} = R_i`** (consumes zero coverage space).
3. **Exhaustiveness requirement:** A `match` is exhaustive iff `Proven(R_final == Never)`. Runtime-guarded arms therefore always require a subsequent unguarded fallback covering `R_i`.

> **Design rationale:** Arbitrary guards may have side effects, non-determinism, overloaded operators, or `Float` NaN semantics, making general complement proving unsound. Because discrete `Int`/`Char` range patterns ([literals-and-ranges.md](literals-and-ranges.md)) and `P is T` patterns ([type-tests-and-or-patterns.md](type-tests-and-or-patterns.md)) handle numeric, character, and type partitions directly without guards, T1077 keeps exhaustiveness sound, fast, and predictable with zero heuristic cliff edges.

---

## 2. Unified Coverage, Usefulness & Irrefutability Algebra (`MATCH-I16`)

All coverage, usefulness, redundancy, and irrefutability checks operate on one semantic pattern-space algebra (`type.reflection-pattern` `T1063–T1078`):

```text
R_0               = SubjectSpace(scrutinee)
Useful(i)         = Proven(Space(P_i) & R_i != Never)
R_{i+1}           = R_i \ ConsumedSpace(P_i, G_i)
Exhaustive        iff Proven(R_final == Never)
Irrefutable(P, T) iff Proven(T \ Space(P) == Never)
```

### 2.1 Constructor Domains & Precision Contract

| Domain | Constructor Decomposition | Exhaustiveness Support |
|---|---|---|
| `Never` | Empty space (0 constructors) | Always exhausted (`match absurd {}` is total) |
| `Bool` | `{ exact(true), exact(false) }` | Exact finite (2 values) |
| Closed sum `data D<...>` | Applicable exact `VariantId`s (excluding GADT-impossible cases) | Exact closed sum + recursive payload matrix |
| Nominal product `data P<...>` | Single product constructor over complete state (visible coordinates constrained; hidden fields retained for inhabitation) | Exact single-constructor product + recursive child matrix |
| `Tuple` | Ordered `(pos_len, ordered_labels)` + per-lane tails | Exact when fixed shape known; open lane requires `...` / `*` / `**` / `***` / `_` |
| `Record` | Fixed key set + bounded optional-field splitting (referenced optional keys only) + row tail | Exact for closed records (incl. `{id}` vs `{id, opt}`); open rows require `{...}` / `{**r}` / `_` |
| `Char` | Disjoint sorted Unicode scalar intervals over `[U+0000..=U+D7FF] ∪ [U+E000..=U+10FFFF]` | Exact interval cover |
| `Int` | Disjoint sorted arbitrary-precision (`BigInt`) intervals over `(-∞, +∞)` | Exact interval cover (`..0`, `0`, `1..`) |
| `String`, `Symbol` | Open infinite discrete domains; normalized exact literals tracked for redundancy | Requires catch-all (`_`, binding, or `is String`/`is Symbol`) |
| `Selector` (open) | Symbolic `SelectorPattern` algebra + 5-kind partition `{#_, #_=(_), #_(...), #[...], #[...]=(_)}` | Exact partition or `#...` / `_`; symbolic subsumption catches redundant arms |
| `Site::Sel` (`CallSite<S>`) | Closed protocol `S`'s extension entries (required + optional exact entries + `RestMethod` `SelectorDomain`s), excluding reserved `Any` base | Exact closed-surface cover via `SelectorDomain::is_within_pattern`; open `S` requires `_` / `#...` |
| Sequence (`List`/`Array`/`Vector`) | Non-negative length/prefix domain (`0`, `1`, ..., `>= k`) | Exact length cover (`[]`, `[x]`, `[_, _, ...]`) |
| `Map` | `Empty` vs `NonEmpty` (required-key subsets opaque) | `Map {}` + `Map { ... }` or `_` |
| `P is T` (static `T`) | Intersects `R_i` with `T`, decomposes `P` within `R_i & T` | Exact when `R_i \ (R_i & T) == Never` |
| `P is t` (runtime `TestOf<B>`) | Reachable iff `R_i & B != Never`; consumes zero space | Never exhausts without fallback |
| Guarded `P if G` | `ProvenTrue` → `Space(P)`; `ProvenFalse` → `Never`; runtime `G` → zero space | Requires unguarded fallback |

### 2.2 Three-State Proof Discipline

Every relation query returns one of three states:

- **`Proven`** — inclusion, disjointness, or coverage is formally established.
- **`Refuted`** — non-inclusion or overlap is formally established.
- **`Blocked(BlockReason)`** — analysis lacks certified evidence (unresolved dependency, budget/cancellation, or `SelectorPatternIntersection::Unrepresentable` when subtracting from an open rest domain).

A `Blocked` state never justifies `Impossible`, `Redundant`, or `Exhaustive`, and causes executable compilation of a match requiring that proof to fail closed (`match.coverage-blocked`).

---

## 3. Authority-Filtered Witnesses & Tooling Round-Trip (`MATCH-I17`)

Internal coverage proofs retain complete structural state (including slot-only components and inaccessible variants for accurate inhabitation checking). User-facing diagnostics, missing-case quick fixes, and IDE "Generate Match" consume an **authority-filtered observable witness** (`DATA-WITNESS-PROJECTED`):

1. **No metadata leakage (`DATA-DIAG-NO-LEAK`):** Witnesses never reveal hidden component names, positions, types, counts, or inaccessible variant identities.
2. **Coalescing:** When multiple uncovered exact variants share the same observable projected pattern, witness formatting may coalesce them only if the emitted pattern is valid for the viewer and sound; otherwise emit an admitted family pattern or `_`.
3. **Strict parse/resolve round-trip:** Every generated witness and completion skeleton must parse and resolve cleanly to the intended semantic space under [syntax-and-grammar.md](syntax-and-grammar.md). Placeholder pseudo-syntax (such as `[...]`, `<hidden>`, or bare unapplied type names) is forbidden where it does not denote the intended pattern.

---

## 4. Examples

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
        target.write(body)        // body : String, target : Understands<write(_)>
        "sent"
      }
    { kind: #batch, body, ... }
      if body matches [_, ...] => "non-empty batch"
    _ => "ignored"
  }
}

// Static `const fn` guard with TDR-0106 proof predicate
const fn formatOrFallback<T>(_ value: T) -> String {
  match value {
    x if Conforms<T, Display> => x.toString()   // proven/refuted per closed specialization
    _                         => "<opaque>"
  }
}
```
