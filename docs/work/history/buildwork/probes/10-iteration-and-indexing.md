# 10. Iteration and indexing

Do static and runtime views of the lanes agree? Is Pack a collection?

## Insight

**Static and runtime iteration appear to disagree on labeled entries.**

- Static: `for value in orderedProduct` visits positional entries, and
  `for [label]: value in orderedProduct` visits labeled entries
  (`docs/spec/lang/product/recognized-products.md:565-573`).
- Runtime: `Tuple#iterator` runs `rawAt(0..size)`, and `size` counts both lanes
  (`packages/universe/src/collections/tuple.telos:56`, `:201-206`), so `for v in (1, x: 2)`
  would yield `1` and `2`.
- `first`, `last`, `at(_)` and `Tuple::Element` also span both lanes
  (`telos-semantic/src/types/projection.rs:1229-1246`).

The same source text therefore means different things in a `const` context and at
runtime.

**The index domain is stated two ways.**

- `docs/spec/lang/typing/type/type.tuple.md:34`: "`N` is the fixed positional arity".
- T0663 in the same file: `N == arity(***Es)`.
- The code uses a linear index over both lanes, positional first
  (`projection.rs:1107-1112`).

So is `(Int, x: String)::At<1>` valid? By the first statement it is out of range. By the
other two it is `String`.

**Buildwork uses Pack as a general collection, and it isn't one.** Ratified specs call
members that `packages/universe/src/collections/pack.telos` doesn't have:

| Site | Call |
|---|---|
| `selectors.md:49`, `methods.md:118` | `.count` |
| `selectors.md:86` | `.startsWith` |
| `selectors.md:94` | `.contains` |
| `methods.md:87` | `.filter` |

Pack has `size`, `positionalSize`, `labeledSize`, `isEmpty`, two views, `==` and `hash`.
Canonical calls Pack "specialized for variadic structural transport"
(`structural-products.md:128`), yet also makes `Variants` a Pack, "not a special
reflection collection" (`docs/spec/lang/product/sums-and-variants.md:39`). A corpus fixture also calls
`numbers.each(...)` on a rest pack (`rest/rest_coexistence.telos:15`), and no `each` is
declared in `pack.telos`.

**Candidate (undecided):** `impl<T> PositionalPack<T>` gets a small read-only sequence
surface (`size`, `at`, `contains`, `startsWith`, iteration, `map`, `filter`). Descriptors
keep Pack. Alternatively, descriptors move to `Vector`, which fits immutability but loses
`SUM-PACK` uniformity.

**`PositionalPackView<T>` is homogeneous.** Heterogeneous packs view as `Dynamic`
(`pack.telos:48-53`). See US-4 in [13-usage-sketches.md](13-usage-sketches.md).

## Probes

### II-01. Runtime lanes

- **Gate:** C, `dev run`
- **Tests:** what runtime iteration and size do with labeled entries.
- **Prediction from source:** `1`, `2`, `2`, `Some(1)`, `Some(2)`.

```telos
let t = (1, x: 2)
for v in t { System.print(v) }
System.print(t.size)
System.print(t.first)
System.print(t.last)
```

Result: not run.

### II-02. Static lanes

- **Gate:** C, `dev run`
- **Tests:** the same loop in a static context.
- **Spec prediction:** a count of `1`, positional only.

```telos
type Count<T>: Int {
  let mut n = 0
  for v in T { n = n + 1 }
  n
}
const c = Count<(Int, x: String)>
System.print(c)
```

| II-01 and II-02 | Meaning |
|---|---|
| Disagree | Choose one lane rule. Candidate: `for v in t` is positional everywhere, with labeled entries through `for [label]: v`. |
| Agree | The spec text is wrong or the probe misread it. Update the spec. |

Result: not run.

### II-03. Index domain

- **Gate:** C, both modes
- **Tests:** the three statements of `N`, at type and value level.
- **Prediction from source:** `String` at type level, `"a"` at runtime.

```telos
class P { Self.a(_ x: (Int, x: String)::At<1>) -> String { x } }
```

```telos
System.print((1, x: "a")[1])
```

```telos
class P { Self.b(_ x: (Int, x: String)::At<-1>) -> String { x } }
```

Result: not run.

### II-04. Pack's actual surface

- **Gate:** C, `dev run`, one file per row
- **Tests:** which members buildwork assumes actually exist.
- **Prediction from source:** only `size` and `isEmpty` work on Pack. `each` is unknown.

| Expression | Assumed by | Result |
|---|---|---|
| `Pack(1, 2).size` | `pack.telos` | not run |
| `Pack(1, 2).isEmpty` | `pack.telos` | not run |
| `Pack(1, 2).count` | `selectors.md:49` | not run |
| `Pack(1, 2).contains(1)` | `selectors.md:94` | not run |
| `Pack(1, 2).startsWith(Pack(1))` | `selectors.md:86` | not run |
| `Pack(1, 2).filter(\|x\| { x > 1 })` | `methods.md:87` | not run |
| `Pack(1, 2).each(\|x\| { System.print(x) })` | `rest_coexistence.telos:15` | not run |

Also run `for v in Pack(1, 2) { System.print(v) }`. `TAIL-NOT-ITERABLE` allows it for
finite entries, but only static iteration is specified.

### II-05. Rest fixture as written

- **Gate:** C, `dev run`
- **Tests:** whether the `each` in `rest_coexistence.telos` still works. If not, the
  corpus has drifted from `pack.telos`, and other rest fixtures need review.
- **Expected per fixture:** `-1`, then `6`.

```telos
class Adder {
  sum(_ a: Int, _ b: Int) -> Int { return -1 }
  sum(*numbers: PositionalPack<Int>) -> Int {
    let mut total = 0
    numbers.each(|n| { total = total + n })
    return total
  }
}
let a = Adder.new()
System.print(a.sum(1, 2))
System.print(a.sum(1, 2, 3))
```

Result: not run.

### II-06. Pack views

- **Gate:** C, `dev run`
- **Tests:** view behavior across lanes, and that rest in one lane preserves the other
  (`docs/spec/lang/product/recognized-products.md:138`).

```telos
let p = Pack(1, 2, x: 3)
match p.positionalView {
  PositionalPackView::Entry(v, rest) => {
    System.print(v)
    System.print(rest.positionalSize)
    System.print(rest.labeledSize)
  }
  PositionalPackView::Empty => System.print("empty")
}
```

- **Spec prediction:** `1`, `1`, `1`. The declared `rest` type is
  `PositionalPack<T>`, whose labeled lane is closed, so a `labeledSize` of `1` would
  contradict the view's type.

Result: not run.
