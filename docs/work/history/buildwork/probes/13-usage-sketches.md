# 13. Usage sketches

Do nontrivial programs hold together? Sketches found seven spec defects in one pass
(BW-055 to BW-061), so this file applies the same method to structural types.

All sketches are gate P now, and each lists the gate at which it should compile. They are
written the way a user would want to write them. Each gap names what stops that. Desk
results come from reading the specs and are not confirmed by a compiler.

## US-1. Typed decorator for any callable

Wrap any function without changing its type. Compile at C, plus any decisions below.

```telos
logged<***A, R>(_ f: (***A) -> R) -> (***A) -> R {
  |***args| {
    System.print("call")
    f(***args)
  }
}
```

Gaps:

1. Closures accept only positional arguments and `*rest`
   (`docs/spec/lang/callables/arguments.md:709-730`), so `|***args|` is invalid. A typed wrapper
   can't forward labels with a closure.
2. `(***A) -> R` as a callable type has no confirmed spelling (CS-06).

**Insight:** interception covers methods, but there's no equivalent for function values.
`Proxy` needs a surface, and `(***A) -> R`'s surface would be the open `call` protocol.
Decide whether closures gain `**` and `***`, or `logged` goes through `Proxy`.

## US-2. Partial application

Compile at C.

```telos
partial<A, *Rest, R>(_ f: (A, *Rest) -> R, _ a: A) -> (*Rest) -> R {
  |*rest| { f(a, *rest) }
}

let add3 = |x: Int, y: Int, z: Int| { x + y + z }
let add1 = partial(add3, 1)
System.print(add1.call(2, 3))
```

Gaps:

1. `(A, *Rest) -> R` needs inference through `CallableFromPacks`, which exists in
   `TypeData`. Unconfirmed from source.
2. The `*X` form is an expansion here, but a remainder in `(*Int) -> Int`
   (`surfaces.md:51`). Only `X`'s classifier separates them. That supports the `*: T` spelling.

## US-3. Reading and rewriting a labeled argument

Compile at B(interception). The corrected form of `RedactDebug` is TP-P1. A generic variant
goes further:

```telos
data ForceFlag<L: Symbol>(_ value: Bool)
impl<S, L: Symbol> Interceptor<S> for ForceFlag<L> {
  around<C>(_ inv: Invocation<S, C>) -> C::Result where C |= Intercepted<S> {
    // rewrite label L to value, if this route has it
    ???
  }
}
```

Gaps:

1. No way to ask "does `C::Arguments` have label `L`, at type `Bool`?" and refine on it.
   `Lookup` exists for records only. Pack has `::LabeledEntries`, and that has no `Lookup`.
2. No typed functional update of a Pack entry.
3. Falling back to `decode<B>` requires naming the full shape per route.

**Insight:** `CALL-MATCH-REFINES` handles known selectors. Anything generic over labels needs
ordered-lane operators parallel to row `Lookup`.

## US-4. Heterogeneous map

Compile at C, plus a typed view.

```telos
mapEntries<***Es, F: Type -> Type>(_ t: Tuple<***Es>, _ f: <T>(T) -> F<T>) -> Tuple<***Es>::Map<F> {
  ???
}
```

Gaps:

1. The result type exists (`Tuple::Map`). The body can't be written. `for` over a product
   refines per entry only in static evaluation
   (`docs/spec/lang/product/recognized-products.md:591-592`). At runtime `PositionalPackView<T>` is
   homogeneous, and `positionalView` gives `Dynamic`
   (`packages/universe/src/collections/pack.telos:48-53`).
2. Rank-2 `<T>(T) -> F<T>` is unconfirmed (DC-02).

**Insight:** no typed runtime elimination exists for heterogeneous packs. Candidate: an indexed
view, using existing GADT refinement. Each step interns a new `Pack` type at runtime, so measure
it with DC-07.

```telos
intrinsic data PackView<P> {
  Empty where P == Pack<>
  Entry<H, *Ts>(_ head: H, _ rest: Pack<*Ts>) where P == Pack<H, *Ts>
}
```

## US-5. Record update and partial records

Compile at C, plus row operators.

```telos
withId<**R>(_ r: { **R }, _ id: Int) -> { id: Int, **R } {
  { **r, id: id }
}

type Partial<T> = T::Surface::AllOptional          // protocol only today

patch<**R>(_ base: { **R }, _ changes: Partial<{ **R }>) -> { **R } { ??? }
```

Gaps:

1. `withId` requires `R` to lack `id` (RR-04).
2. `AllOptional`, `Pick` and `Omit` exist only for selector rows, and the result of `Partial`
   above is a protocol, not a record (RR-P1).
3. `patch` needs iteration over a row with correlated types. `UnorderedShapeView` is
   type-level only.

**Insight:** selector rows have richer operators than records, though records came first. By P2,
share them.

## US-6. A dNU bridge with labels and a setter

Compile at B(dispatch). This is the kind of `Dynamic` interop DNU-LINT permits.

```telos
class Remote {
  private let client: Client

  doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<***: ...> {
    match message.selector.kind {
      SelectorKind::Setter => {
        client.write(message.selector.toString, message.assigned.get())
        ()                                          // ??? R
      }
      SelectorKind::Method => {
        let args = message.decode<Pack<String, retries: Int>>().get()
        client.call(message.selector, args).decode<R>().get()
      }
      _ => super.doesNotUnderstand(message)
    }
  }
}

let r: Dynamic = Remote(client)
r.timeout = 5
let v: Int = r.fetch("k", retries: 2)
```

Gaps:

1. The setter arm must return `R`. A setter's route returns `Unit`, but `R` is the caller's
   expectation, which is `Any` when unused. `()` isn't known to be `R` without a test. A
   setter-specific refinement `R :> Unit` isn't stated.
2. `Message#assigned -> Option<Any>` works, but `decode` must treat the value as a final
   positional, so `decode<Pack<Int>>` on `timeout=(_)` passes. Confirm against
   `MSG-OF-CHECKED`.
3. `A`'s bound depends on the level decision in [01-pack-levels.md](01-pack-levels.md).
4. `message.selector.kind` works only if `Selector` keeps `kind` public. It does
   (`selectors.md:34-38`).

**Insight:** `DNU-RESULT-TYPED` reads cleanly for getters but needs a stated answer for setters.

## US-7. Typed zip

Compile at C, plus a decision on `Map` inversion.

```telos
zipAll<*Ts>(*sources: *(Ts::Map<List>)) -> List<Tuple<*Ts>> { ??? }
```

Gaps:

1. Inferring `Ts` from `Ts::Map<List>` means inverting `Map`, which needs `F` to be injective.
   `TupleZipView` uses `Dynamic` today for this reason
   (`packages/universe/src/collections/tuple.telos:297-357`).
2. The element construction hits the US-4 gap.

**Insight:** `Map<F>` is usable only in the forward direction, unless constructor injectivity is
exploited. Decide whether constructors count as injective for inference, as they do in most
languages with higher-kinded types. A test fixture shows the forward form:
`data MapCarrier<*Ts> { args: Pack<*(Ts::Map<Wrap>)> }`
(`telos-semantic/tests/semantic/incremental/pack_types.rs:330`).

## What the sketches add

| Sketch | New requirement | Related decision |
|---|---|---|
| US-1 | closures forwarding labels, or function proxies | 02 |
| US-2 | one rest spelling in callable types | 02 |
| US-3 | ordered-lane lookup and update | 03, 09 |
| US-4 | indexed Pack view | 03, 10 |
| US-5 | shared row operators | 09 |
| US-6 | a setter rule for `DNU-RESULT-TYPED` | 01, 02 |
| US-7 | constructor injectivity in inference | 04 |
