# 03. Tuple and Pack as values

What is the value-level relation between Tuple and Pack? (Seed 3)

## Insight

**The rule, the implementation and buildwork disagree about whether a Tuple can
stand in for a Pack.**

| Source | Says |
|---|---|
| `docs/spec/lang/callables/arguments.md:237-239`, `:354` | Expansion is a native Pack operation. Tuple, Unit, Record and Map are not implicitly converted. |
| `arguments.md:853` | `callWith`'s `arguments` "must be `Unit` or a `Tuple`". |
| `arguments.md:935-945` | Expansion fails only if the source is not Unit, Tuple, Record, Map or iterable. |
| `dispatch/dispatch_perform_parity.telos:8-10` (PASS fixture) | `***a` with `a = (4,)`, and `***()`. |
| `rest/rest_inherited_nonaccepting_fallback.telos:16-17` (PASS fixture) | `child.route(*positional)` with a tuple. |
| `selectors.md:99`, `:103`, `:106`, `:110` | `kinds: (selector.kind,)` where `PositionalPack<SelectorKind>` is declared. |
| `typed-interception.md:108` | `inv.proceed(with: (inv.arguments.0, debug: false))` where a Pack is required. |

`arguments.md` contradicts itself, so it can't settle this. Three separate authors
wrote `(...)` for a pack, including the ratified specs. That is evidence about what
people will naturally write.

**Tuple and Pack are semantically isomorphic.** Both are
`intrinsic data X<***Es>(***Es)`, two ordered lanes, immutable, with structural
equality and the same relation code (`telos-semantic/src/types/relation.rs:784`:
"Pack shares Tuple's ordered-lane relation mechanics, not its identity"). The
representation freedoms are declared unobservable
(`docs/spec/lang/product/recognized-products.md:146`). The differences that remain:

| Difference | Tuple | Pack |
|---|---|---|
| Empty | `Tuple<> ≡ Unit` | `Pack()`, distinct |
| `Never` entry (T0668) | collapses to `Never`, by law | no law |
| Library surface | iterator, `[_]`, `first`, `at` | `size`, views |
| Literal | `(a, b)` | `Pack(a, b)` |
| Static role | none | pack of types is a static value |

**A pack has no typed elimination form.** `inv.arguments.0` isn't defined by any
spec. `PositionalPackView<T>` is homogeneous, and the runtime members return
`Dynamic` (`packages/universe/src/collections/pack.telos:48-60`).

## Decision this informs

| Option | Gain | Cost |
|---|---|---|
| A. Merge Pack into Tuple | one product, no conversions | reopens TDR-0095 and `PACK-DISTINCT`; `Unit` and the static-value spelling need new rules |
| B. Keep both, with a literal rule | keeps ratified decisions; what people write becomes correct | one more elaboration rule |
| C. Keep both, explicit only | simplest rule | every site spells `Pack(...)`; the implementation's tuple spreads must go or be blessed |

**Candidate (undecided): B.** A parenthesized literal checked against a unique
expected Pack type constructs a Pack. This is literal elaboration, not value
conversion. It follows the sequence-literal family rule
(`docs/specs/sequence-literals.md:44-52`) and `SEL-LITERAL-LIFT`. `()` against a
`PositionalPack` classifier elaborates to `Pack()`. Spreads of Tuple values need
their own ruling once TP-01 reports.

## Probes

### TP-01. Spread source matrix

- **Gate:** C, both `dev check` and `dev run`
- **Tests:** which sources each marker accepts, with one file per row.
- **Why:** it decides between `ARG-PACK` and the failure table as implementation truth.

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C.new().all(***SOURCE))
```

Use `pos(*SOURCE)` and `lab(**SOURCE)` for the other markers.

| Marker | `SOURCE` | `ARG-PACK` text | Failure table | Fixture evidence | Result |
|---|---|---|---|---|---|
| `*` | `(1, 2)` | reject | accept | accept | not run |
| `*` | `()` | reject | accept | none | not run |
| `*` | `[1, 2]` | reject | accept | none read | not run |
| `*` | `Pack(1, 2)` | accept | not listed | none | not run |
| `**` | `(x: 1)` | reject | accept | none | not run |
| `**` | `{x: 1}` | reject | accept | none | not run |
| `**` | `Map { x: 1 }` | reject | accept | none | not run |
| `**` | `Pack(x: 1)` | accept | not listed | none | not run |
| `***` | `(1, x: 2)` | reject | accept | accept | not run |
| `***` | `()` | reject | accept | accept | not run |
| `***` | `Pack(1, x: 2)` | accept | not listed | none | not run |
| `***` | `[1]` | reject | reject | none | not run |

### TP-02. `callWith`

- **Gate:** C, `dev run`
- **Tests:** three readings of one method. `packages/universe/src/callable/function.telos:16-19`
  says "a single argument". `docs/spec/lang/callables/callable-values.md:406-436` says
  complete forwarding. `arguments.md:853` says Unit or Tuple.
- **Why:** `Proceed` declares `callWith(_ arguments: C::Arguments)` and is a `Function`.

```telos
let f = |a, b| { a + b }
System.print(f.callWith((1, 2)))
```

```telos
let f = |a, b| { a + b }
System.print(f.callWith(Pack(1, 2)))
```

```telos
let f = |a| { a }
System.print(f.callWith(1))
```

Result: not run.

### TP-03. Identity

- **Gate:** C, `dev run`
- **Tests:** `PACK-DISTINCT` at runtime.
- **Spec prediction:** `false`, `false`, then `Pack`, `Tuple`, `Pack`, `Tuple`.

```telos
System.print(Pack() == ())
System.print(Pack(1) == (1,))
System.print(Pack().class)
System.print(().class)
System.print(Pack(1, x: 2).class)
System.print((1, x: 2).class)
```

Result: not run.

### TP-04. No implicit value conversion

- **Gate:** C, `dev check`
- **Tests:** that static typing separates them, in both directions.
- **Spec prediction:** all rejected.

```telos
let p: Pack<Int> = (1,)
```

```telos
let t: (Int,) = Pack(1)
```

```telos
let e: Pack<> = ()
```

| Outcome | Meaning |
|---|---|
| All rejected | The literal rule in option B is a real language change. |
| Any accepted | An implicit path exists already. Find out whether it is literal-only. |

Result: not run.

### TP-05. Explicit bridges

- **Gate:** C, `dev run`
- **Tests:** whether expansion already provides lane-preserving conversion in both
  directions. If so, no new API is needed. `(***complete)` from a tuple exists in
  `collections/tuple_pure_expansion_forms.telos:13`.
- **Spec prediction:** `true`, `true`.

```telos
let t = (1, x: 2)
let p = Pack(1, x: 2)
System.print((***p) == t)
System.print(Pack(***t) == p)
```

Result: not run.

### TP-06. Projection forms

- **Gate:** C, `dev run`
- **Tests:** what a handler can use in place of `inv.arguments.0`. One file each,
  since each may fail to compile.
- **Observed:** the first fails to parse on the stale 2026-11-04 binary. Re-run.

```telos
System.print((1, 2).0)
```

```telos
System.print(Pack(1, x: 2)[0])
```

```telos
System.print(Pack(1, x: 2).x)
```

```telos
match Pack(1, 2, x: 3) {
  Pack(a, *rest, x: q) => System.print(a)
}
```

```telos
match (1, 2, 3) {
  (a, *rest) => { System.print(a); System.print(rest); System.print(rest.class) }
}
```

| Outcome | Meaning |
|---|---|
| Pack pattern works | The cheapest typed replacement: destructure under `CALL-MATCH-REFINES`. |
| Only tuple pattern works | Packs need a pattern, or a Tuple bridge in the handler. |
| `rest.class` is `Tuple` or `Pack` | Tells which product a rest pattern yields. |

Result: not run.

### TP-P1. `RedactDebug` under option B

- **Gate:** P, then B(interception)
- **Tests:** whether the ratified example can be written correctly.
- **Desk result:** it type-checks only if a Pack pattern exists (TP-06) and
  `C::Arguments` refines to a closed Pack in the arm.

```telos
data RedactDebug()
impl Interceptor<Renderer> for RedactDebug {
  around<C>(_ inv: Invocation<Renderer, C>) -> C::Result where C |= Intercepted<Renderer> {
    match C::Sel {
      #render(_, debug) => {
        let Pack(doc, debug: _) = inv.arguments
        inv.proceed(with: Pack(doc, debug: false))
      }
      _ => inv.proceed()
    }
  }
}
```

Result: desk only.
