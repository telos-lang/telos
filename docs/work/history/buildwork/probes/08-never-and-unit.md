# 08. `Never` and `Unit` in products

Do the laws survive substitution?

## Insight

**The `Never` collapse laws contradict other universally quantified laws.**

T0668 states `(A, Never) == Never`, and T0720 states `{ x: A, y: Never } == Never`.
Instantiate the neighboring laws:

| Law | Statement | Instance | Under T0668 |
|---|---|---|---|
| T0652 | `(A,) != (A, B)` | `A = B = Never` | both are `Never`: **false** |
| T0654 | `A != B` ⟹ `(A, B) != (B, A)` | `A = Int, B = Never` | both are `Never`: **false** |
| T0659 | `(A, B)::At<0> == A` | `B = Never` | `Never::At<0> == A`: **ill-formed or false** |
| T0664 | `(x: A, y: B) != (a: A, b: B)` | `A = Never` | both are `Never`: **false** |
| T0704 | `{ x: A } != { y: A }` | `A = Never` | both are `Never`: **false** |

(`docs/spec/lang/typing/type/type.tuple.md`, `type.record-row.md`.)

**Normalization stops being confluent.** Take `type First<T> = (Int, T)::At<0>`.
Project first, and `First<Never>` is `Int`. Substitute first, and it is `Never::At<0>`.
T0663's note forbids producing `Never` "merely to keep solving". Generic code that was
well-typed can become ill-formed after substitution. With reified frames, this would
happen at runtime.

**The law is also unevenly applied and apparently unimplemented.** It covers Tuple and
Record but not Pack. So `(Never) -> Int`'s `Arguments` stays `Pack<Never>`, while the
equivalent tuple collapses. `TypeStore::open_tuple`
(`telos-semantic/src/types/store.rs:2024-2032`) collapses the empty case to `Unit` but
has no `Never` case, and a search for `T0668` and `T0720` in the Rust crates found
nothing. Spec and code probably disagree. NV-01 confirms.

## Candidate resolution (undecided)

Replace T0668 and T0720 with a predicate, not an identity:

> `uninhabited(T)` holds when a required entry is uninhabited. Exhaustiveness and
> reachability use it. Type identity, projection and subtyping ignore it.

Pointwise subtyping still gives `(A, Never) <: (A, B)`. Nothing observable is lost,
since these types have no values. Identity, projection and substitution all become
stable, and Tuple, Pack and Record behave alike.

**`Unit` looks coherent.** `Tuple<> ≡ Unit` is implemented at formation, `Pack<>` stays
distinct (`store.rs:2451`), and expansion to empty stays stable under substitution.
NV-04 pins this down.

## Probes

### NV-01. Does the collapse exist?

- **Gate:** C, `dev check`
- **Tests:** T0668 and T0720 against the code. Accepted means the entry collapsed to
  `Never`, which is a subtype of `String`.
- **Spec prediction:** all accepted except the Pack file.
- **Prediction from source:** all rejected.

```telos
class P { Self.a(_ x: (Int, Never)) -> String { x } }
```

```telos
class P { Self.a(_ x: {y: Never}) -> String { x } }
```

```telos
class P { Self.a(_ x: Pack<Never>) -> String { x } }
```

Result: not run.

### NV-02. Confluence

- **Gate:** C, `dev check`
- **Tests:** projection across a substituted `Never`.
- **Required:** accepted, since `First<Never>` should be `Int`.

```telos
type First<T> = (Int, T)::At<0>
class P { Self.a(_ x: First<Never>) -> Int { x } }
```

Result: not run.

### NV-03. Arity with `Never`

- **Gate:** C, `dev check`
- **Tests:** T0668 against T0652 directly.
- **Under T0668:** accepted. **Under T0652:** rejected.

```telos
class P { Self.a(_ x: (Never,)) -> (Never, Never) { x } }
```

Result: not run.

### NV-04. Unit identity and stability

- **Gate:** C, `dev check`, one file per row, using the template from the README.
- **Tests:** `Unit` laws, and stability under an empty expansion.

| Setup | `S` | `T` | Spec | Result |
|---|---|---|---|---|
| | `Tuple<>` | `Unit` | yes | not run |
| | `()` | `Unit` | yes | not run |
| `type T<*P> = Tuple<*P>` | `T<>` | `Unit` | yes | not run |
| `type Q<*P> = Pack<*P>` | `Q<>` | `Unit` | no | not run |
| `type Q<*P> = Pack<*P>` | `Q<>` | `Pack<>` | yes | not run |
| | `Unit` | `(*: Int)` | yes | not run |
| | `Unit` | `(...)` | yes | not run |
| | `Pack<>` | `Pack<*: Int>` | yes | not run |
| | `{}` | `Unit` | no | not run |
| | `Unit` | `{ ... }` | no | not run |

### NV-05. Exhaustiveness over an uninhabited payload

- **Gate:** C, `dev check`
- **Tests:** whether the checker already reasons about uninhabited payloads. The
  candidate predicate would use this path.
- **Prediction:** unknown.

```telos
class P {
  Self.a(_ x: Option<(Int, Never)>) -> Int {
    match x {
      None => 0
    }
  }
}
```

| Outcome | Meaning |
|---|---|
| Accepted | Some uninhabited reasoning exists. Build the predicate on it. |
| Rejected as non-exhaustive | The predicate is new work, and the collapse law wasn't providing this benefit either. |

Result: not run.

### NV-06. Descriptor of a `Never`-entry tuple

- **Gate:** B(descriptors)
- **Tests:** that `reflect` doesn't vary with how a type was reached.
- **Required:** `true`.

```telos
wrap<T>() -> TypeDescriptor { TypeDescriptor.reflect<(Int, T)>() }
System.print(wrap<Never>() == TypeDescriptor.reflect<(Int, Never)>())
```

Result: not run.
