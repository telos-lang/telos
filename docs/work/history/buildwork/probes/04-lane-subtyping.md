# 04. Lane subtyping

Is `PACK-SUB` right? What do labeled slots require? What is `...` versus `Any`?
(Seed 7)

## Insight

**`PACK-SUB` is new text for a rule that already exists, and it is narrower.**

`surfaces.md:54-57` allows only same-shape covariance plus one top. The code and
canonical spec already use the lane rule for Tuple and Pack alike
(`telos-semantic/src/types/relation.rs:440-508`, `:756-760`, `:784-789`;
`docs/spec/lang/typing/tuple-and-record-typing.md` §9 to §11). The lane rule also answers the
handoff's ordering question, because it compares labels by position
(`relation.rs:488-491`).

`PACK-SUB` can't derive `Pack<Int, Int> <: Pack<*: Int>`. Yet every binder of
`PositionalPack<T>` needs exactly that, because `Pack(Int, String)` must inhabit
`Pack<*: Type>`.

**Candidate (undecided):** replace `PACK-SUB` with one sentence: Pack uses Tuple's
lane rules. This also fits P2.

**`...` and `Any` have the same inhabitants but aren't mutual subtypes.**

- `tuple-and-record-typing.md:181` says `...` "does not denote `Any`".
- `:466` says an unconstrained source is not a subtype of a typed target, which
  `relation.rs:505` implements. So `(*: ...) </: (*: Any)`.
- But every entry inhabits `Any`, so the two types have equal inhabitants. A value
  with static type `(*: ...)` can't be assigned to `(*: Any)`, though `is (*: Any)`
  would always answer true.
- Records repeat this: T0711 gives `{ ... } </: { x?: B, ... }`
  (`docs/spec/lang/typing/type/type.record-row.md:123-131`). At `B = Any` it holds for
  `{ **: Any }` but not `{ ... }`.
- `PACK-SUB` says every complete pack is below `Pack<***: Any>`, which contradicts
  the lane rule when the source is `Pack<***: ...>`.

The only visible distinction found is in projection: `(*: ...)::Element` stays
symbolic while `(*: Any)::Element` is `Any`
(`telos-semantic/src/types/projection.rs:1236-1237`).

**Candidate (undecided):** `...` normalizes to a typed remainder at `Any`, if LS-03
finds no other use. Otherwise state what `...` admits that `Any` doesn't. This
interacts with the `Any` class redesign, which must keep `Any` as true top.

**Callable subtyping doesn't use the pack relation.** `CallShape` implies the law
`F <: G ⟹ G::Arguments <: F::Arguments`. But `relation.rs:863-872` requires equal
parameter counts, labels and rest modes. So `(*: Int) -> R` is not below
`(Int, Int) -> R`, although `Pack<Int, Int> <: Pack<*: Int>`. This is incomplete,
not unsound. It matters for routes, because send typing accepts `x.sum(1, 2)`
through `Understands` while `<:` rejects the same shape. See
[07-rest-dispatch.md](07-rest-dispatch.md).

## Probes

### LS-01. Pack matrix

- **Gate:** C, `dev check`, one file per row, using the template from the README.
- **Tests:** implemented behavior against `PACK-SUB` and the lane rule.

| # | `S` | `T` | Lane rule | `PACK-SUB` | Result |
|---|---|---|---|---|---|
| 1 | `Pack<Int, Int>` | `Pack<*: Int>` | yes | not derivable | not run |
| 2 | `Pack<Int, x: Int>` | `Pack<***: Any>` | yes | yes | not run |
| 3 | `Pack<*: Int>` | `Pack<***: Any>` | yes | yes | not run |
| 4 | `Pack<*: Int>` | `Pack<Int>` | no | no | not run |
| 5 | `Pack<x: Int, y: Int>` | `Pack<y: Int, x: Int>` | no | no | not run |
| 6 | `Pack<x: Int, y: Int>` | `Pack<x: Int, **: Int>` | yes | not derivable | not run |
| 7 | `Pack<x: Int, y: Int>` | `Pack<y: Int, **: Int>` | no | no | not run |
| 8 | `Pack<Int>` | `Pack<*: ...>` | yes | not derivable | not run |
| 9 | `Pack<***: ...>` | `Pack<***: Any>` | **no** | **yes** | not run |
| 10 | `Pack<Int>` | `Pack<Number>` | yes | yes | not run |
| 11 | `Pack<*: Int>` | `Pack<**: Int>` | no | no | not run |

| Outcome | Meaning |
|---|---|
| Rows 1, 6, 8 hold | `PACK-SUB` undersells the code. Replace it with the lane rule. |
| Row 9 fails | `AnyMessage` over `Pack<***: Any>` misses `Pack<***: ...>`. Read with LS-03. |

### LS-02. Tuple parity

- **Gate:** C, `dev check`
- **Tests:** the same 11 rows with `Pack<...>` written as `(...)`. Results must match
  LS-01. `(Int,)` stands for `Pack<Int>`.
- **Why:** it pins "one lane relation" before anything depends on it.

Result: not run.

### LS-03. `...` against `Any`

- **Gate:** C, `dev check` and `dev run`
- **Tests:** static non-equivalence against runtime agreement, and any other
  observable difference.

Subtype rows, one file each, using the template:

| `S` | `T` | Spec | Result |
|---|---|---|---|
| `(*: Any)` | `(*: ...)` | yes | not run |
| `(*: ...)` | `(*: Any)` | no | not run |
| `{ **: Any }` | `{ ... }` | yes | not run |
| `{ ... }` | `{ **: Any }` | no | not run |
| `{ ... }` | `{ x?: Any, ... }` | no (T0711) | not run |
| `{ **: Any }` | `{ x?: Any, ... }` | yes (T0711) | not run |

Runtime:

```telos
let t = (1, "a")
System.print(t is (*: Any))
System.print(t is (*: ...))
System.print({x: 1} is { **: Any })
System.print({x: 1} is { ... })
```

Projection:

```telos
class Probe {
  Self.a(_ x: (*: Any)::Element) -> Any { x }
  Self.b(_ x: (*: ...)::Element) -> Any { x }
}
```

| Outcome | Meaning |
|---|---|
| Inhabitants agree, only `Element` differs | Normalize `...` to `Any`, or give `Element` a value and drop the distinction. |
| A real value separates them | Record the value. The candidate fails. |

### LS-04. Record matrix and transitivity

- **Gate:** C, `dev check`
- **Tests:** each triple must satisfy: if the first two rows hold, the third must.

| `A` | `B` | `C` | `A<:B` | `B<:C` | Then `A<:C` | Result |
|---|---|---|---|---|---|---|
| `{}` | `{x?: Int}` | `{x?: Int, ...}` | yes | yes | yes | not run |
| `{x: Int}` | `{x?: Int}` | `{x?: Number}` | yes | yes | yes | not run |
| `{x: Int, **: String}` | `{**: Int \| String}` | `{x?: Int \| String, ...}` | yes | yes | yes | not run |
| `{x: Int, y: String}` | `{x: Int, ...}` | `{...}` | yes | yes | yes | not run |
| `{x: Int}` | `{x: Int, ...}` | `{x: Int, y?: String, ...}` | yes | no | n/a | not run |

Result: not run.

### LS-05. Exhaustive property test

- **Gate:** C, Rust test in `telos-semantic`, `RUST_TEST_THREADS=2`
- **Tests:** algebraic laws over every small shape, rather than chosen examples.
- **Domain:** Tuple, Pack and Record, each lane with at most two fixed entries,
  labels from `{x, y}`, entry types from `{Int, Number, Any}`, and remainders from
  `{Closed, Typed(Int), Typed(Any), Unconstrained}`.
- **Laws:**
  1. Reflexivity: `A <: A`.
  2. Transitivity: `A <: B`, `B <: C` ⟹ `A <: C`.
  3. Antisymmetry: `A <: B`, `B <: A` ⟹ same `TypeId`. Failures are normalization gaps.
  4. Soundness against a finite model: enumerate value shapes, and require
     `A <: B` ⟹ `inhabitants(A) ⊆ inhabitants(B)`.
  5. Completeness report: list every pair with `inhabitants(A) ⊆ inhabitants(B)`
     and not `A <: B`. This reports rather than fails, and it should find the `...`
     cases mechanically.

Result: not run.

### LS-06. Callable against pack

- **Gate:** C, `dev check`
- **Tests:** the law `F <: G ⟹ G::Arguments <: F::Arguments`, in both directions.

| `F` | `G` | Pack law | `relation.rs` prediction | Result |
|---|---|---|---|---|
| `(Number) -> Int` | `(Int) -> Int` | yes | yes | not run |
| `(*: Int) -> Int` | `(Int, Int) -> Int` | yes | no | not run |
| `(Int, Int) -> Int` | `(*: Int) -> Int` | no | no | not run |
| `(x: Int) -> Int` | `(y: Int) -> Int` | no | no | not run |

Spelling depends on CS-06 in [02-call-shapes.md](02-call-shapes.md).

| Outcome | Meaning |
|---|---|
| Row 2 is no | Callable and pack relations differ. Decide whether routes derive from the pack relation (`REIFY-ONE-RELATION` argues yes). |

Result: not run.
