# 06. Reification and descriptors of products

What is `of(v)` for a product? Do descriptors represent every type? (Seeds 4, 5)

## Insight

**`of(v)` is contradictory for transparent products.**

Take `let t: (Number, Any) = (1, "a")`:

| Source | Exact type of `t` | `t is (Int, String)` |
|---|---|---|
| `REIFY-CONSTRUCTION` (`reified-types.md:19-22`): arguments come from the checker's instantiation | `(Number, Any)` | false, by `REIFY-TYPETEST` |
| `docs/spec/lang/typing/type-tests.md:1089-1091`: membership validates elements recursively | not stored | true |

The two values `(1, "a")` built under different static types would be `==`, hash
alike and be interchangeable as Map keys, yet differ under `is`. Products are
declared transparent, and that isn't compatible with a stored instantiation.

**Candidate (undecided): STRUCT-OF.** A transparent product stores no type arguments.
`of` of a Tuple, Pack or Record is the product of `of` of its entries, and it is
always closed. Open forms appear only through `reflect<T>`. The reasoning:

- It preserves substitutivity of equal products, up to element `==` that crosses
  types, such as a possible `1 == 1.0`. See SR-04.
- It makes `is` agree with `type-tests.md`.
- It removes a per-tuple cost that `reified-types.md:113-119` doesn't count: an exact
  `TypeId` can't be a site constant when entries have wider static types.
- `MSG-CALLER-TYPED` still holds. `A` records the caller's static types, and `of`
  of the `arguments` component is a subtype.

**Descriptors can't distinguish types the relation must distinguish.**
`REIFY-ONE-RELATION` runs `<:` over descriptors, so descriptor equality must imply
type equality. It doesn't:

| Form | Descriptor (`reified-types.md:38-52`, `reflection.md:58-73`) | Loss | Code model |
|---|---|---|---|
| Tuple | `Tuple(_ elements: PositionalPack<TypeDescriptor>)` | labels, both remainders | `TupleType` (`telos-semantic/src/types/store.rs:75-79`) |
| Pack | none; only `Applied`, which is positional | labels, remainders | `PackType` (`store.rs:98-102`) |
| Record tail | `RowTail { Closed, Open }` | key and value types of the tail | `AnonymousRecordRemainder` (`telos-semantic/src/types/row.rs:23-26`) |
| Rest parameter | `Rest(_ element)` | lane, lane contract | `RestValueContract` |
| Intersection | none | whole form | law `type.intersection`; shape in `docs/spec/lang/typing/type-values.md:263` |
| Applied argument | `TypeDescriptor` only | `F: Type -> Type`, pack binders, rows | `StaticArgument` (`store.rs:232`) |
| Type parameter | `kind: Kind` | `N: Int`, binder mode | `ParameterClassifier` |

Seed 4 is therefore wider than Pack. `{x: Int, **: String}` and `{x: Int, ...}` get
the same descriptor, so `<:` can't answer for them. That falsifies `REFL-TOTAL` in
substance, even when a value is returned.

**Two reflection ontologies now exist.**

| Concept | Current specification | Buildwork proposal |
|---|---|---|
| A reified type | `Type` value; `reify(Int) === Int` (`type-values.md:102`) | `TypeDescriptor` |
| Its structure | `TypeShape`, one level, `Type` in recursive positions (`type-values.md:251-267`) | `TypeDescriptor` cases, structurally recursive |
| Record shape | `UnorderedShape`, `UnorderedTail` (`packages/universe/src/reflection/structural.telos:105-120`) | `RecordRowDescriptor`, `RowTail` |
| Presence | `Presence` (`structural.telos:81`) | `Presence` again (`reflection.md:69`) |
| Type arguments | `G: PositionalPack<Type>` | `typeArguments: PositionalPack<TypeDescriptor>` |

The proposal differs from the current specification, but it never says what
happens to `Type`, and `docs/spec/lang/reflection/runtime-typing.md:40` calls
`TypeDescriptor` internal. There is also a real technical cost. A structurally
interned recursive descriptor needs a binder for recursive protocols, while
`REFLECTION-SHALLOW` avoids this by holding `Type` references.

**Candidate (undecided):** `Type` stays the one reified type term, and the
`TypeDescriptor` enum becomes its one-level `shape`, reusing `OrderedShape` and
`UnorderedShape` with tails strengthened where needed.

**Reification in the code is unconfirmed, and evidence leans against it.** The handoff
records a belief that `List<Int>` is reified already. A search of `telos-core/src/heap`
for `type_args`, `instantiation` and `specialization` found no per-instance storage,
and `type-tests.md:26` defines `type-test.erased-specialization`. SR-03 settles it.

**`argumentTypes` drops labels** (`typed-dispatch.md:76`). Seed 5 is confirmed.
Candidate: `argumentType -> Type`, the reified `A`, which holds lanes, labels and
everything else.

## Probes

### SR-01. Widened tuple against `is`

- **Gate:** C, `dev run`
- **Tests:** which row of the first table is real today.
- **Prediction:** `true`, `true` by `type-tests.md`; `false`, `true` by `REIFY-CONSTRUCTION`.

```telos
let t: (Number, Any) = (1, "a")
System.print(t is (Int, String))
System.print(t is (Number, Any))
```

Result: not run.

### SR-02. Structural forms at runtime

- **Gate:** C, both modes
- **Tests:** open targets are decided or diagnosed
  (`type-test.structural-test-unavailable`, `type-tests.md:28`). `REFL-TOTAL` forbids
  the second.
- **Spec prediction:** `true`, `true`, `true`, `false`, `true`.

```telos
let t = (1, "a")
System.print(t is (Int, *: ...))
System.print(t is (*: Any))
System.print(t is (...))
System.print((1, x: 2) is (*: ...))
System.print((1, x: 2) is (...))
```

Result: not run.

### SR-03. Is `List<Int>` reified?

- **Gate:** C, both modes
- **Tests:** the handoff's unverified belief.
- **Prediction:** a diagnostic or a wrong answer on the second line.

```telos
let a = List<Int>()
System.print(a is List<Int>)
System.print(a is List<String>)
System.print(a.class)
```

| Outcome | Meaning |
|---|---|
| `true`, `false` | Reified. Find where it is stored, then revise the cost section. |
| `type-test.erased-specialization` | Not reified. Implementation order step 3 (reified types) is larger than it looks. |
| `true`, `true` | Unsound today. Report at once. |

Result: not run.

### SR-04. Equal values, exact types

- **Gate:** C for `==`, B(reify) for `of`
- **Tests:** the substitutivity claim behind STRUCT-OF, and its limit.

```telos
System.print((1,) == (1.0,))
System.print({x: 1} == {x: 1.0})
```

```telos
data Box<+T>(_ value: T)
System.print(Box<Number>(1) == Box<Int>(1))
System.print(TypeDescriptor.of(Box<Number>(1)) == TypeDescriptor.of(Box<Int>(1)))
```

| Outcome | Meaning |
|---|---|
| Numeric `==` crosses types | Equal does not imply same type, even under STRUCT-OF. State the law up to element `==`. |
| `Box` equal with differing types | The nominal case has the same tension. Decide if `==` compares reified arguments. |

Result: not run.

### SR-05. Descriptor injectivity

- **Gate:** P, then B(descriptors)
- **Tests:** `reflect<A> == reflect<B> ⟺ A ≡ B`, for pairs of distinct types.
- **Desk result under current definitions:** every row below except the last two
  collapses or can't be represented.

| `A` | `B` | Desk result | Result |
|---|---|---|---|
| `(x: Int)` | `(y: Int)` | same | not run |
| `(Int,)` | `(x: Int)` | same | not run |
| `(Int,)` | `(Int, *: Int)` | same | not run |
| `Pack<x: Int>` | `Pack<y: Int>` | no form | not run |
| `Pack<Int>` | `Pack<*: Int>` | no form | not run |
| `{x: Int, ...}` | `{x: Int, **: String}` | same | not run |
| `{**[String]: Int}` | `{**[Symbol]: Int}` | same | not run |
| `(*: Int) -> Int` | `(**: Int) -> Int` | same | not run |
| `A & B` | `B & A` | no form | not run |
| `Holder<List>` | `Holder<Option>` | no form | not run |
| `Vector<Int, 3>` | `Vector<Int, 4>` | distinct through `Singleton` | not run |
| `(Int,)` | `(Number,)` | distinct | not run |

### SR-06. Reflection round trip

- **Gate:** B(descriptors)
- **Tests:** for every form in SR-05, `reflect<A>` is total, and `<:` on descriptors
  matches the checker on each pair from LS-01 and LS-04.
- **Why:** this is `REIFY-ONE-RELATION` as a test.

Result: not run.

### SR-07. Message reflection keeps labels

- **Gate:** B(dispatch)
- **Tests:** a caller's labels survive into reflection on a miss.
- **Spec prediction today:** fails, by `typed-dispatch.md:76`.

```telos
class Spy {
  doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<***: ...> {
    System.print(message.argumentTypes)
    super.doesNotUnderstand(message)
  }
}
let d: Dynamic = Spy.new()
d.render(1, debug: true)
```

Result: not run.
