# 02. Call shapes, rest annotations and assigned values

What does `***x: T` mean? Does a callable signature round-trip through
`CallShape`? Where does a setter's value live? (Seeds 6, 8)

## Insight

**Rest annotations have one meaning in the checker, a second in the corpus, and a
third in buildwork.**

The checker has three contracts (`telos-semantic/src/checker/declaration_signature.rs:475-565`):

| Source | Contract | Meaning |
|---|---|---|
| `*xs` | `Unconstrained` | no constraint |
| `*xs: T` | `Element(T)` | **each entry** has type `T`, and `T` must be a proper type (`:486-495`) |
| `*xs: *P` | `Lane(P)` | the lane's shape is `P`, projected from the operand (`:531-536`) |

The local binding is a Pack in every case.

Against that:

- **Buildwork** writes `***arguments: C::Arguments` (`typed-dispatch.md:112`),
  `***arguments: A` (`:74`) and `***arguments: ArgsAt<H, Sel, G>` (`methods.md:27`),
  intending the whole pack. To the checker this is `Element`: every entry would
  have type `C::Arguments`. If `C::Arguments` is a static pack, it is
  `KindExpectedType` instead. The correct spelling is `***arguments: ***C::Arguments`.
- **Corpus fixtures** also read the annotation as the whole pack:
  `*tail: PositionalPack<Dynamic>`
  (`telos-core/tests/fixtures/language/rest/rest_lanes.telos:7`) and
  `sum(*numbers: PositionalPack<Int>)` (`rest/rest_coexistence.telos:13`). They are
  marked PASS, with calls like `a.sum(1, 2, 3)`. Under `Element`, that would be an
  argument mismatch.
- **A semantic test** states the element reading outright:
  `*packs: Pack<*P>` accepts `C.consume(Pack(1, "a"))` and rejects
  `C.consume(1, "a")` (`rest_contracts.rs:335-340`, intent only, see the README's
  side finding).

**Callable types have two spellings.** `surfaces.md:51` writes `(*Int) -> Int`.
`reflection.md:61` writes `*: T`. In tuple types, `*Ts` is an expansion and `*: T`
is a remainder (`docs/spec/lang/typing/tuple-and-record-typing.md:88-98`), so `*Int` reads as
an expansion of `Int`.

**The descriptor loses information.** `ParameterDescriptor::Rest(_ element)`
(`reflection.md:61`) has no lane and only models `Element`. It can't represent
`**xs`, `***xs`, `*xs: *P` or `*args: *(Animal, String)`, all of which the checker
accepts. So `CallableSignature` can't reproduce `CallShape::Arguments`.

**The setter value has two homes.** `MSG-ASSIGNED-IN-PACK` (`typed-dispatch.md:93`)
and `surfaces.md:39` make it the last positional, and BW-062 ratifies that.
`ParameterDescriptor::Assigned` (`reflection.md:62`) keeps a separate lane, and
`docs/spec/lang/callables/arguments.md:774-825` says it is "not appended to the
ordinary positional lane". The pack form is representable, because
`Pack<K, V, debug: D>` keeps positionals before labels even for `[_,debug]=(_)`.

## Candidate resolutions (undecided)

- Spell whole-pack rest as a lane: `***arguments: ***C::Arguments`. Fix the corpus
  fixtures or make the annotation's reading explicit.
- Replace `Rest(element)` with `Rest(lane, contract)`, where `contract` is
  `Unconstrained`, `Element(T)` or `Lane(pack type)`, mirroring the checker.
- Delete `ParameterDescriptor::Assigned`. Selector kind identifies the assigned
  value. Fold `arguments.md:774-825` to match BW-062.
- Use one callable spelling, `(*: Int) -> Int`, aligned with tuple remainders.

## Probes

### CS-01. Element reading baseline

- **Gate:** C, `dev check`
- **Tests:** `*xs: T` is per entry. Re-establishes `rest_plain_annotation_remains_element_contract`.
- **Spec prediction:** the first accepted, the second an argument mismatch.

```telos
class C {
  Self.a(*xs: Int) -> Int { xs.size }
  Self.run() -> Int { C.a(1, 2) }
}
```

```telos
class C {
  Self.a(*xs: Int) -> Int { xs.size }
  Self.run() -> Int { C.a(1, "bad") }
}
```

Result: not run.

### CS-02. Whole-pack annotation as the corpus writes it

- **Gate:** C, both `dev check` and `dev run`
- **Tests:** which reading is real, and whether `dev run` enforces it.
- **Spec prediction:** `dev check` rejects under the element reading. The fixture
  suggests `dev run` passes.

```telos
class C {
  Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
}
System.print(C.b(1, 2))
```

| `dev check` | `dev run` | Meaning |
|---|---|---|
| rejects | prints 2 | Fixtures are wrong under the checker, or `dev run` skips the contract. Decide which. |
| accepts | prints 2 | A whole-pack special case exists that `declaration_signature.rs` doesn't show. Find it. |
| rejects | fails | Fixtures are stale. |

Result: not run.

### CS-03. Element reading taken literally

- **Gate:** C, `dev check`
- **Tests:** the other side of CS-02.
- **Spec prediction:** accepted under the element reading.

```telos
class C {
  Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
  Self.run() -> Int { C.b(Pack(1), Pack(2)) }
}
```

Result: not run.

### CS-04. Lane annotation with a proper product operand

- **Gate:** C, `dev check`
- **Tests:** whether `***X` accepts a proper Pack type. L1 needs this. A Tuple
  operand has precedent in `*args: *(Animal, String)` (`rest_contracts.rs:54`).
- **Spec prediction:** unknown for Pack, accepted for Tuple.

```telos
class C {
  Self.a(***xs: ***Pack<Int, debug: Bool>) -> Int { xs.size }
  Self.run() -> Int { C.a(1, debug: true) }
}
```

```telos
class C {
  Self.a(***xs: ***(Int, debug: Bool)) -> Int { xs.size }
  Self.run() -> Int { C.a(1, debug: true) }
}
```

Result: not run.

### CS-05. Lane annotation with an abstract operand

- **Gate:** C, `dev check`
- **Tests:** the form `perform` needs, where the operand is a parameter or a
  projection. `project_complete` must stay symbolic rather than fail.
- **Spec prediction:** unknown. This is the key feasibility check for L1.

```telos
class C {
  Self.a<A>(***xs: ***A) -> Int where A <: Pack<***: ...> { xs.size }
}
```

```telos
trait Shape { type Arguments }
class C {
  Self.b<S>(_ s: S, ***xs: ***S::Arguments) -> Int where S |= Shape { xs.size }
}
```

| Outcome | Meaning |
|---|---|
| Both accepted | The `perform` spelling works with L1. |
| Failed to project | `project_complete` needs symbolic support, or `Arguments` must stay a static pack (L2). |

Result: not run.

### CS-06. Callable type spellings

- **Gate:** C, `dev check`
- **Tests:** which spelling exists and what it means. A search found no callable
  rest type in `packages/` or `telos-semantic/tests`, only the classifier form
  `(*Type) -> Type` (`docs/spec/lang/typing/type-level-domains.md:266`).
- **Spec prediction:** unknown.

```telos
let f: (*Int) -> Int = |*xs| { xs.size }
System.print(f.call(1, 2))
```

```telos
let f: (*: Int) -> Int = |*xs| { xs.size }
System.print(f.call(1, 2))
```

```telos
class C {
  Self.a<*Ts>(_ f: (*Ts) -> Int) -> Int { 0 }
}
```

Result: not run.

### CS-07. Setter and subscript transport today

- **Gate:** C, `dev run`
- **Tests:** what `Message` carries today for assigned values, against
  `arguments.md:774-825` and BW-062.
- **Spec prediction:** a separate assigned value per `arguments.md`. Unknown in code.

```telos
class Spy {
  doesNotUnderstand(_ message: Dynamic) -> Dynamic {
    System.print(message.selector)
    System.print(message.args)
    return ()
  }
}
let s = Spy.new()
s.name = 1
s[2] = 3
s[2, debug: true] = 3
```

| Outcome | Meaning |
|---|---|
| `args` includes the value | The runtime already matches BW-062. |
| `args` excludes it | BW-062 needs a runtime change as well as a fold. Size it. |

Result: not run.

### CS-P1. Signature round trip

- **Gate:** P, then B(descriptors)
- **Tests:** the law `CallShape::Arguments == fold(signature.parameters)`, for
  every parameter form the checker accepts.
- **Desk result:** with `Rest(element)`, rows 2, 3, 4, 5 and 6 can't be
  represented, and rows 7 and 8 lose their lanes.

| # | Declaration | Required `Arguments` |
|---|---|---|
| 1 | `*xs: Int` | `Pack<*: Int>` |
| 2 | `**xs: Int` | `Pack<**: Int>` |
| 3 | `***xs: Int` | `Pack<***: Int>` |
| 4 | `*xs: *(A, B)` | `Pack<A, B>` |
| 5 | `<*P>(*xs: *P)` | `Pack<*P>` |
| 6 | `<***E>(***xs: ***E)` | `Pack<***E>` |
| 7 | `*a: Int, **b: String` | `Pack<*: Int, **: String>` |
| 8 | `_ a: Int, *xs: Int, to b: B, **k: C` | `Pack<Int, *: Int, to: B, **: C>` |
| 9 | setter `name=(_: String)` | `Pack<String>` |
| 10 | `[_ k: K, debug d: D] = (v: V)` | `Pack<K, V, debug: D>` |

Once descriptors exist, run this table as a test: rebuild each `Arguments` from its
signature and compare by `==`.

Result: desk only.
