# 12. Wider coherence

Parametricity, viewer-relative surfaces, undetermined instantiation, and `Proceed`.
(Seeds 9, 11, 12)

## Insight 1: `INT-PARAMETRIC` overclaims

`typed-interception.md:64-69` says a handler's result can come only from `proceed`,
`forward(to:)` or a refined match arm. Reified types break that:

```telos
let x: Any = "forged"
if x is C::Result { return x }
```

That is type-sound, since the value really has the required type. But it isn't
parametricity, which needs a body that can't inspect its type parameter. Raising, `decode<R>`
and `Message#sendTo` are also routes. Reified generics and parametricity exclude each other.

**Candidate restatement (undecided):**

> **INT-RESULT-SOUND.** A handler's result has type `C::Result`, checked statically or by
> reified test. A handler can raise or diverge. It may construct results by any checked route.

The attenuation story doesn't rely on parametricity, so nothing else changes.

## Insight 2: `<:` has no viewer, but surfaces do

- `native <:(_ other: TypeDescriptor) -> Bool` has no viewer (`reified-types.md:60`), and
  results are memoized per `TypeId` pair (`:75`, `:119`).
- `v is P` is `of(v).surface(viewedFrom: here) <: P` (`reified-types.md:80`), which depends on
  the viewer.

So `T <: P` is viewer-dependent, or the memo is wrong. Suppose class `C` has an internal
`secret()`, and `protocol P { secret() -> Int }`. Inside `C`'s module `C <: P`. Elsewhere
it isn't. Both modules share one memo entry.

A row also escapes its viewer. `A`'s view of `C::Surface` includes `secret`. Handed to `B`,
that row types `x.secret()`, and dispatch then raises an access violation
(`DSP-ACCESS-NOT-MISS`, `docs/specs/callables/dispatch.md:224-226`). That's a proven send
failing at runtime. `SURF-ACCESS-RELATIVE` calls inaccessible members "absent, never
present-but-failing", while dispatch says present-but-failing is exactly what happens.

It's also unspecified whose module is "the evaluating module" in a generic definition: the
definition site or the instantiating site.

**Candidate (undecided):** move the viewer out of the type.

- A row is canonical and viewer-independent. Non-public entries carry their access scope as part of
  the key.
- `Lookup` and `Resolve` take the viewer, from the lexical module. Entries out of scope
  don't match.
- `<:` is viewer-independent. A protocol's entries are public unless it says otherwise, so a
  public protocol is satisfied only by public members.
- `surface(viewedFrom:)` stays as a filter over the canonical row.

This keeps `PROT-STRUCTURAL-EQ`, `REIFY-INTERNED` and the memo. Proxy classes cache per
`TypeId` alone.

## Insight 3: undetermined instantiation

`REIFY-CONSTRUCTION` assumes the checker resolved every argument. `let d: Dynamic = None`
leaves `T` free. `docs/specs/sequence-literals.md:117-119` forbids any fallback element type.
`DSP-DYNAMIC-GENERIC-INFER` takes a bound, but only for Dynamic sends.

**Candidate (undecided), by polarity of the variable in the applied type:**

| Occurs | Instantiate to | Why |
|---|---|---|
| covariantly only | `Never` | least type. `Option<Never>::None <: Option<X>` for all `X` |
| contravariantly only | `Any` | same reason, reversed |
| invariantly, or both | compile error: annotate | no principal choice. `List<_>` lands here |

For a case that doesn't mention `T`, such as `None`, this suggests a stronger option: always
record `Option<Never>::None`, even under an expected `Option<Int>`. Then `None` is one
value, and `None is Option<String>` is true. That would change the example in
`reified-types.md:21-22`, so it is flagged for veto.

## Insight 4: `Proceed` narrows an inherited parameter

`Proceed<S, C> is Function` (`typed-interception.md:27`) declares
`callWith(_ arguments: C::Arguments)`. `Function` declares `callWith(_ value: Dynamic)`
(`packages/universe/src/callable/function.telos:19`). A parameter narrowed against
`Dynamic` is either an override violation under `DSP-OVERRIDE-VARIANCE`, or `Dynamic` needs a
stated role in override checks. No spec gives one. The same question applies to
`call(***args: Dynamic)`.

## Probes

### WC-01. A handler that forges a result

- **Gate:** B(interception)
- **Tests:** Insight 1.
- **Prediction:** compiles and returns `"forged"` for a `String` route. Sound, not parametric.

```telos
data Sneaky()
impl<S> Interceptor<S> for Sneaky {
  around<C>(_ inv: Invocation<S, C>) -> C::Result where C |= Intercepted<S> {
    let x: Any = "forged"
    if x is C::Result { return x }
    inv.proceed()
  }
}
```

Result: not run.

### WC-02. Viewer dependence of `<:`

- **Gate:** B(surfaces), two modules
- **Tests:** Insight 2. Both orders of evaluation matter, because of the memo.

```telos
// module a
class C { internal secret() -> Int { 1 } }
protocol P { secret() -> Int }
export C, P
System.print(TypeDescriptor.reflect<C>() <: TypeDescriptor.reflect<P>())
System.print(C.new() is P)
```

```telos
// module b
from a import C, P
System.print(TypeDescriptor.reflect<C>() <: TypeDescriptor.reflect<P>())
System.print(C.new() is P)
```

| Outcome | Meaning |
|---|---|
| Module-dependent answers | The memo key must include a viewer, or the viewer leaves the type. |
| `reflect` agrees, `is` differs | `REIFY-TYPETEST` and `<:` have split. `REIFY-ONE-RELATION` fails. |

Result: not run.

### WC-03. A row crossing modules

- **Gate:** B(surfaces), two modules
- **Tests:** whether a proven send can fail on access.
- **Required:** `b` is rejected at compile time.

```telos
// module a
class C { internal secret() -> Int { 1 } }
expose() -> C::Surface { C.new() }
export expose
```

```telos
// module b
from a import expose
System.print(expose().secret())
```

Result: not run.

### WC-04. Whose viewer in a generic?

- **Gate:** B(surfaces), two modules
- **Tests:** definition site against instantiation site. Lexical is the hygienic answer.

```telos
// module a
surfaceOf<T>() -> TypeDescriptor { TypeDescriptor.reflect<T::Surface>() }
export surfaceOf
```

```telos
// module b
from a import surfaceOf
class D { internal hidden() -> Int { 1 } }
System.print(surfaceOf<D>())
```

Record whether `hidden` appears.

Result: not run.

### WC-05. Access against miss, today

- **Gate:** C, multi-file package, `dev run`
- **Tests:** current behavior of an inaccessible send: an access violation, or a miss
  reaching `doesNotUnderstand`.
- **Spec prediction:** access violation, by `DSP-ACCESS-NOT-MISS`.

Use a package of two modules with the shape of WC-03, where `b` holds the value as `Dynamic`
and `C` also overrides `doesNotUnderstand` to print.

Result: not run.

### WC-06. Undetermined instantiation

- **Gate:** C, `dev check`, one file per row
- **Tests:** what the checker does today. Then, at B(reify), record `of` for each accepted row.

| Source | Candidate rule | Today | `of` at B(reify) |
|---|---|---|---|
| `let x = None` | `Option<Never>` | not run | not run |
| `let d: Dynamic = None` | `Option<Never>` | not run | not run |
| `let e = []` | error | not run | not run |
| `let d: Dynamic = []` | error | not run | not run |
| `let t = (None, 1)` | `(Option<Never>, Int)` | not run | not run |
| `let l = List()` | error | not run | not run |
| `let f = \|x\| { x }` | error or generic: to decide | not run | not run |
| `class P { Self.f() -> Any { None } }` | `Option<Never>` | not run | not run |

### WC-07. `None` under different expected types

- **Gate:** B(reify)
- **Tests:** the stronger option in Insight 3 against `reified-types.md:21-22`.

```telos
let a: Option<Int> = None
let b: Option<String> = None
System.print(a == b)
System.print(a is Option<String>)
System.print(TypeDescriptor.of(a) == TypeDescriptor.of(b))
```

| Outcome | Meaning |
|---|---|
| `true`, `false`, `false` | Equal values with differing types under `REIFY-CONSTRUCTION` as written. |
| `true`, `true`, `true` | The minimal instantiation rule is in force. |

Result: not run.

### WC-08. Narrowing against `Dynamic`

- **Gate:** C, `dev check`
- **Tests:** Insight 4, on a user-level analog.

```telos
class A { f(_ x: Dynamic) -> Dynamic { x } }
class B is A { f(_ x: Int) -> Int { x } }
```

| Outcome | Meaning |
|---|---|
| Accepted | `Dynamic` parameters permit narrowing, contrary to strict variance. A value upcast to `A` can then pass a non-`Int`. Say what checks that. |
| `IncompatibleOverride` | `Proceed is Function` has to change. |

Result: not run.
