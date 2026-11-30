# Evidence: 13-usage-sketches.md

Source spec: `docs/work/history/buildwork/probes/13-usage-sketches.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

## Method

- Binary: `target/debug/telos` built from `575b7e6ad` with `cargo build -p telos-cli --bin telos -j 2`.
- Universe: `telos universe ensure` into a scratch state dir (`artifacts` not touched), output `universe.telosc`, ~1m26s, once for all runs.
- Each fenced `telos` block is one package: `main.telos` (the block) plus an empty root `.telos` marker, entry `main`, name `probe`, version `0.1.0`.
- Check: `telos check --package-root D --name probe --version 0.1.0 --entry main --universe U --color never --plain`.
- Run (only when check exits 0): `telos compile ... --output out.telosc --state state`, then `telos run --universe U out.telosc`.
- Deviation from the README: the README names `telos dev check` / `telos dev run`. Those recompile the Universe from source on every call (about 2.5 minutes each, measured), so 170+ blocks were not feasible. The canonical artifact pipeline is used instead. `dev` was spot-checked on six probes (see `README.md` in this directory). Exit codes: 0 ok, 3 check errors, 70 internal/project error, 5 runtime error.
- Original `C.new()` forms fail on both paths with `does not understand 'new()'` (this build; `C()` works). Blocks that used `.new()` were also run as `_nw` variants, where `.new()` is replaced by `()`. Both results are listed; the `_nw` result is the usable one. Rows marked `_nw` are such variants.
- Probe-spec predictions are quoted in each probe below as written by the spec author. They are not results.

## Summary

| Probe | Gate | Block | Check exit | Diagnostic codes | Run exit | Run output (stdout) |
|---|---|---|---|---|---|---|
| None | None | 13_pre_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| None | None | 13_pre_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| None | None | 13_pre_3 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| None | None | 13_pre_4 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| None | None | 13_pre_5 | 3 | type.annotation.unsupported, type.annotation.unresolved | not-run (check failed) | — |
| None | None | 13_pre_6 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| None | None | 13_pre_7 | 3 | syntax.message | not-run (check failed) | — |
| None | None | 13_pre_8 | 3 | syntax.unrecognized_token | not-run (check failed) | — |

## Analysis

**Status: every sketch fails to compile. The failures are mostly the gaps the sketches were written to expose. Recorded for the gap list; these are sketches, not probes.** Each sketch is a snippet (`*_pre_N` block in the evidence) and was checked as one file.

- US-1 `logged<***A, R>(_ f: (***A) -> R)`: parse error at `(` (expected `)`). Closures and `***` callable types are not parseable here. Confirms gaps 1 and 2.
- US-2 `partial<A, *Rest, R>(_ f: (A, *Rest) -> R, ...)`: parse error at `*Rest` inside a callable type. Confirms that a callable remainder is not usable in type position (see 02 CS-06).
- US-3 `ForceFlag<L: Symbol>`: the `???` body is a non-token (`syntax.unrecognized_token`); the sketch is deliberately incomplete. The gap (no label lookup on `C::Arguments`) is not checkable from this run.
- US-4 `mapEntries` (`Tuple<***Es>::Map<F>`) and the `PackView<P>` intrinsic (`13_pre_5`): `unresolved type Ts`, `unresolved type H`, and `generic pack contributions require an explicit *`. The indexed-view candidate does not type-check as written.
- US-5 `withId<**R>(_ r: { **R }, ...)`: parse error at `r` (row-variable record syntax in a parameter). Confirms that record row-variable signatures are not yet supported in this spelling.
- US-6 `class Remote { private let client: Client ...}`: **`syntax.message`: "`let` is not field syntax; use `_field` or `mut _field`"**. The sketch uses the wrong field spelling for this build; with the correct field syntax the dNU body still depends on `Message` (unresolved) and on the setter return rule (gap 1), which is not reached.
- US-7 `zipAll<*Ts>(*sources: *(Ts::Map<List>))`: parse error at `:`. Confirms that the `*: *(...)` lane annotation on a callable parameter is not parseable.
- Insight snippets `12_pre_1` (forged result, `unresolved type C`), `14_pre_1` (`type Late<T> = () -> T`, argument mismatch) and `15_pre_1` (`//!` candidate source note, parse error) are not probes and were not analysed further.

## Per-probe evidence

### None — None

- Gate: None; block `13_pre_1` (spec line 14).
- Source (`main.telos`):

```telos
logged<***A, R>(_ f: (***A) -> R) -> (***A) -> R {
  |***args| {
    System.print("call")
    f(***args)
  }
}
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ")" before the unexpected token
  context:
    found: `f`
    expected: ")"
  context: source: <scratch>/pkg/13_pre_1/main.telos
````


### None — None

- Gate: None; block `13_pre_2` (spec line 38).
- Source (`main.telos`):

```telos
partial<A, *Rest, R>(_ f: (A, *Rest) -> R, _ a: A) -> (*Rest) -> R {
  |*rest| { f(a, *rest) }
}

let add3 = |x: Int, y: Int, z: Int| { x + y + z }
let add1 = partial(add3, 1)
System.print(add1.call(2, 3))
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ")" before the unexpected token
  context:
    found: `f`
    expected: ")"
  context: source: <scratch>/pkg/13_pre_2/main.telos
````


### None — None

- Gate: None; block `13_pre_3` (spec line 60).
- Source (`main.telos`):

```telos
data ForceFlag<L: Symbol>(_ value: Bool)
impl<S, L: Symbol> Interceptor<S> for ForceFlag<L> {
  around<C>(_ inv: Invocation<S, C>) -> C::Result where C |= Intercepted<S> {
    // rewrite label L to value, if this route has it
    ???
  }
}
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected "true" or "false" or "nil" or "module" or "self" or "super" or identifier or string or number or "(" or "not" or "-" or "|" or "{" before the unexpected token
  context:
    found: `??`
    expected: "true", "false", "nil", "module", "self", "super", identifier, string, number, "(", "not", "-", "|", "{"
  context: source: <scratch>/pkg/13_pre_3/main.telos
````


### None — None

- Gate: None; block `13_pre_4` (spec line 84).
- Source (`main.telos`):

```telos
mapEntries<***Es, F: Type -> Type>(_ t: Tuple<***Es>, _ f: <T>(T) -> F<T>) -> Tuple<***Es>::Map<F> {
  ???
}
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/13_pre_4/main.telos
````


### None — None

- Gate: None; block `13_pre_5` (spec line 103).
- Source (`main.telos`):

```telos
intrinsic data PackView<P> {
  Empty where P == Pack<>
  Entry<H, *Ts>(_ head: H, _ rest: Pack<*Ts>) where P == Pack<H, *Ts>
}
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/13_pre_5/main.telos:3:58]
 3 |   Entry<H, *Ts>(_ head: H, _ rest: Pack<*Ts>) where P == Pack<H, *Ts>
   :                                                          ------------
   :                                                          `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
error[type.annotation.unresolved]: unresolved type `H`
   +-[<scratch>/pkg/13_pre_5/main.telos:3:25]
 3 |   Entry<H, *Ts>(_ head: H, _ rest: Pack<*Ts>) where P == Pack<H, *Ts>
   :                         -
   :                         `-- unresolved type `H`
   `----
error[type.annotation.unresolved]: unresolved type `Ts`
   +-[<scratch>/pkg/13_pre_5/main.telos:3:42]
 3 |   Entry<H, *Ts>(_ head: H, _ rest: Pack<*Ts>) where P == Pack<H, *Ts>
   :                                          --
   :                                          `-- unresolved type `Ts`
   `----
````


### None — None

- Gate: None; block `13_pre_6` (spec line 114).
- Source (`main.telos`):

```telos
withId<**R>(_ r: { **R }, _ id: Int) -> { id: Int, **R } {
  { **r, id: id }
}

type Partial<T> = T::Surface::AllOptional          // protocol only today

patch<**R>(_ base: { **R }, _ changes: Partial<{ **R }>) -> { **R } { ??? }
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ")" before the unexpected token
  context:
    found: `r`
    expected: ")"
  context: source: <scratch>/pkg/13_pre_6/main.telos
````


### None — None

- Gate: None; block `13_pre_7` (spec line 139).
- Source (`main.telos`):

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

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.message]: `let` is not field syntax; use `_field` for an immutable field or `mut _field` for a mutable field
  context: source: <scratch>/pkg/13_pre_7/main.telos
````


### None — None

- Gate: None; block `13_pre_8` (spec line 181).
- Source (`main.telos`):

```telos
zipAll<*Ts>(*sources: *(Ts::Map<List>)) -> List<Tuple<*Ts>> { ??? }
```

- `telos check` exit 3 (4.3s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ")" before the unexpected token
  context:
    found: `:`
    expected: ")"
  context: source: <scratch>/pkg/13_pre_8/main.telos
````


