# 09. Records and rows

Is Record order observable? What does a `**` binder classify? Do record rows and
selector rows really share an algebra?

## Insight

**Record order is observable, though the spec says it isn't part of identity.**
`docs/spec/lang/product/recognized-products.md:412` excludes source order from identity. But:

- `packages/universe/src/collections/record.telos:25` documents "insertion-ordered fields".
- `labelAt(_)` and `keyAt(_)` (`:36-37`) expose an index.
- The fixture `collections/labeled_spread_record_map.expected` shows
  `{#held: [1, 2], #after: ()}`. That is insertion order, since canonical order would
  put `after` first.
- `docs/spec/arch/data-representation/README.md:710` permits distinct shape IDs per presentation order.

If `{x: 1, y: 2} == {y: 2, x: 1}` but their `keyAt(0)` differ, equal values aren't
interchangeable. **Candidate (undecided):** index-based access and conversions use
canonical `FieldKey` order. The same applies to `Map.from(record)`.

**A `**` binder has three possible meanings, chosen by use.**

| Form | Meaning | Classifier |
|---|---|---|
| `<**Ls>` with `Pack<**Ls>` | ordered labeled pack | `LabeledPack<Type>` |
| `<**R>` with `{ item: Int, **R }` | unordered record row | `TypeForm<Row(Type)>` |
| `<**R>` with `protocol { name -> String, **R }` | selector row | `TypeForm<SelectorRow(_)>` |

`docs/spec/lang/typing/generic-constraints.md:252-258` says this follows "the owner grammar" for
declarations like `Record<**Fs>`. A generic method isn't an owner of that kind, and
`telos-semantic/tests/semantic/integration/record_row_polymorphism.rs:14` shows
`Self.preserve<**R>(_ value: { item: Int, **R })`. So classification seems to be inferred
from use. No rule covers one binder used in two grammars.

**The row algebra is shared in one direction only.** `SURF-KIND` says record-row laws
hold for any key domain. But `Pick`, `Omit`, `Merge`, `Override` and `AllOptional` exist
only on `Protocol` (`surfaces.md:103-121`), while
`docs/spec/lang/typing/type/type.record-row.md:338` defers "row union/difference operations"
for records. `row.rs` is still keyed by `FieldKey` alone: `RowData<K>` is proposal text.
By P2, one operator family over `RowData<K>` should serve both.

**Docs and code disagree on literals and retired names.**

- `docs/spec/lang/collection/literals.md:25` says `{k: v}` is a Map.
  `structural-products.md:323` says Record, and fixtures agree, using `Map { ... }` for
  maps. `collection-literals.md:13` also says `[a, b]` is a List, while
  `docs/specs/sequence-literals.md:51` says Array or Vector.
- `RecordFields`, `Record::Fields` and `CompleteTypePack` remain in the Universe
  (`record.telos:6`, `:74`; `tuple.telos:11-13`), although
  `docs/spec/lang/typing/type-level-domains.md:410-411` retires them, and `TL-ROW-PUBLIC` rejects
  `Record::Fields`. This may be mid-migration on LANG010.

**A good result to pin.** Record optional rules (T0710, T0711) and `SURF-OPTIONAL-SOUND`
agree: an open source lacking the key doesn't satisfy an optional target. RR-05 keeps
them together.

## Probes

### RR-01. Observable order

- **Gate:** C, `dev run`
- **Tests:** whether equal records differ observably.
- **Required:** `true`, `true`, then two equal keys, two equal labels, two equal strings.

```telos
let a = {x: 1, y: 2}
let b = {y: 2, x: 1}
System.print(a == b)
System.print(a.hash == b.hash)
System.print(a.keyAt(0))
System.print(b.keyAt(0))
System.print(a.labelAt(0))
System.print(b.labelAt(0))
System.print(Map.from(a).toString)
System.print(Map.from(b).toString)
```

Result: not run.

### RR-02. Literal forms

- **Gate:** C, `dev run`
- **Tests:** which spec reflects the code.
- **Prediction from fixtures:** `Record`, then `Map`, then a block or a closure.

```telos
System.print({a: 1}.class)
System.print(Map { a: 1 }.class)
```

```telos
let e = {}
System.print(e)
```

```telos
let l = [1, 2]
System.print(l.class)
```

Result: not run.

### RR-03. Classifying a `**` binder

- **Gate:** C, `dev check`
- **Tests:** classification by use, and a conflict between uses.
- **Required:** the first two accepted, the third rejected with a clear diagnostic.

```telos
class C { Self.a<**R>(_ x: { item: Int, **R }) -> { item: Int, **R } { x } }
```

```telos
class C { Self.b<**L>(_ x: Pack<**L>) -> Pack<**L> { x } }
```

```telos
class C { Self.c<**R>(_ x: { item: Int, **R }, _ y: Pack<**R>) -> Int { 0 } }
```

| Outcome | Meaning |
|---|---|
| Third accepted | One binder denotes two domains. A soundness hole for `DOM-CLASSIFY`. |
| All as required | Use-based inference works. Specify it, then extend it to selector rows. |

Result: not run.

### RR-04. Lacks at instantiation

- **Gate:** C, `dev check`
- **Tests:** row collision is caught through the solver's lacks constraint
  (`telos-semantic/src/types/row_solver.rs:241`), not by last-write-wins.
- **Required:** rejected, since `R` would have to contain `tag`.

```telos
class C {
  Self.tagged<**R>(_ value: { name: String, **R }) -> { name: String, tag: String, **R } {
    { **value, tag: "entity" }
  }
  Self.run() -> Unit { C.tagged({ name: "a", tag: 1 }) }
}
```

Result: not run.

### RR-05. Record and protocol parity

- **Gate:** B(surfaces)
- **Tests:** the shared row laws, using a getter protocol as the mirror of each record
  row. Results must match row for row.

| Record `S`, `T` | Protocol `S`, `T` | Expected | Result |
|---|---|---|---|
| `{x: Int}`, `{x?: Int}` | `exact {x -> Int}`, `{x? -> Int}` | yes | not run |
| `{}`, `{x?: Int}` | `exact {}`, `{x? -> Int}` | yes | not run |
| `{...}`, `{x?: Int, ...}` | `{}`, `{x? -> Int}` | no | not run |
| `{x?: Int}`, `{x: Int}` | `exact {x? -> Int}`, `{x -> Int}` | no | not run |
| `{x: Int, y: Int}`, `{x: Int}` | `exact {x -> Int, y -> Int}`, `exact {x -> Int}` | no | not run |

Protocols are open by default and records closed by default. That is why the `exact`
forms appear.

### RR-06. Key domains in lookup

- **Gate:** C, static evaluation in `dev check`
- **Tests:** `Lookup` is "the strongest result justified by key-domain information"
  (`structural-products.md:491`). `docs/spec/lang/typing/tuple-and-record-typing.md` doesn't
  document `**[K]:`, though `packages/universe/src/reflection/structural.telos:102`
  uses it.
- **Spec prediction:** the Symbol key is `Absent` against a String-keyed tail.

```telos
type Shape = { **[String]: Int }
const a = (Shape::UnorderedShape)::Lookup<#x>
const b = (Shape::UnorderedShape)::Lookup<"x">
System.print(a)
System.print(b)
```

Result: not run.

### RR-07. Spread collisions

- **Gate:** C, both modes
- **Tests:** "a collision ... is an error, never overwrite/last-write-wins"
  (`structural-products.md:477-478`).
- **Required:** both rejected.

```telos
System.print({a: 1, **{a: 2}})
```

```telos
System.print({**{a: 1}, **{a: 2}})
```

Result: not run.

### RR-08. Retired names

- **Gate:** C, `dev check`
- **Tests:** whether user code sees the retirement diagnostics, while the Universe
  continues to use those names.
- **Spec prediction:** `domain.retired-pack-kind`, `domain.retired-row-kind`.

```telos
data A<***Es: CompleteTypePack>(***Es)
```

```telos
data B<**Fs: RecordFields> { **Fs }
```

Result: not run.

### RR-P1. Generic row operators

- **Gate:** P
- **Tests:** whether each `Protocol` operator has a meaning on record rows.
- **Desk result:** all of them do, except the selector-specific `MapArguments`.

| Operator | Record meaning |
|---|---|
| `Lookup<K>` | exists, as `UnorderedShape::Lookup` |
| `Pick`, `Omit` | key-pattern selection |
| `Merge`, `Override` | deferred by `type.record-row.md:338` |
| `AllOptional` | every field `?` |
| `Exact` | close the tail |
| `MapResults<F>` | map field types (`Record::Map` exists today) |
| `MapArguments<F>` | no record meaning |

`Resolve` has no record meaning either, as records have no rest entries.

Result: desk only.
