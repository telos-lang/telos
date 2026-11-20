# weave

Typed interception, reflection mirrors and reflective dispatch for Telos.

`weave` is a library people can use, and a deliberate load test of the language's
reflection, typed dispatch and typed interception. Every feature is built on the
ratified surface (`docs/buildwork/ratified/typed-interception.md`, `typed-dispatch.md`,
`reflection.md`, `methods.md`, `families.md`) and nothing else: no private hooks, no
untyped escape hatches.

> **Status (2026-11-19): the library type-checks; it does not yet build, and tests, example and
> benches are blocked.** Blockers, each with a re-runnable probe, are in `probes/README.md`
> (`scripts/probe.sh`). Originally the package was authored against the
> ratified specifications and the declarations in `packages/universe`. Several of those
> declarations are still stubs or absent (see `docs/DESIGN.md`, "What Universe must provide").
> Expect a first compile to find syntax and checker disagreements; `docs/DESIGN.md` lists the
> known risks.

## What is in it

| Module | Purpose | Reflection feature it leans on |
|---|---|---|
| `weave.intercept` | Aspects as typed interceptors: `Timing`, `Tracing`, `Memoize`, `Retry`, `CircuitBreaker`, `RateLimiter`, `Metered`, `Contracts`, `Rewrite`, `Gate`; transformers `Catching`, `Timed`, `Postponing`, `Quieting`; `Weave` stack builder | `Invocation<S, Site, Arm>`, `proceed`, `proceed(with:)`, `forward(to:)`, `message`, `Proxy(of:via:)`, `Proxy.transforming`, `Capability.attenuate`, reified `Arm::Result` |
| `weave.mirror` | `Mirror`, `TypeText`, `MethodIndex`, `SurfaceCompat`, `Conformance`, `Inspector`, `SnapshotDiff` | `TypeDescriptor` (all 16 forms), `surface(viewedFrom:)`, `SurfaceDescriptor`, `MethodTable`, `DynamicMethod`, `isSubtype`, `Behavior` |
| `weave.dispatch` | `Multimethod`, `Registry` (command bus), `Composite`/`Broadcast`/`Failover` (dNU), `Send` | `Message`, `resolveDynamic`, `DynamicMethod#invoke`, `perform<C>`, `doesNotUnderstand`, typed attributes |
| `weave.testing` | `Spy`, `Stubbing`, `Tape`/`Replay`, and `Expect` (testkit assertion failures over doubles) | `Invocation#message` as a replayable value |
| `weave.fixtures` | Sample banking and shape services shared by weave's tests, benchmarks and examples | n/a |
| `weave.bench` | `Bench` harness with drift detection | n/a |

## A taste

```telos
from weave import Weave, Timing, Retry, RetryPolicy, NoSleeper, Histogram, Contracts

let histogram = Histogram()
let service = Weave.of(accounts)
  .with(Timing(histogram, clock: clock))                              // innermost
  .with(Retry(RetryPolicy.attempts(3), sleeper: NoSleeper()))
  .with(Contracts())                                                  // outermost: runs first
  .build

service.deposit("alice", amount: 25)      // typed exactly like accounts.deposit
```

An interceptor is an ordinary trait implementation. This is the whole of `Spy`'s shape:

```telos
data Spy(_ log: CallLog)

impl<S> Intercept<S> for Spy {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let outcome = Attempt.run<Arm::Result>(|| { inv.proceed() })
    ...
  }
}
```

The result is `Arm::Result`, so the handler cannot invent a value of the wrong type. When a
handler returns something it did not get from `proceed` (a cached value, a stub), it proves the
type first with a reified test: `if cached is Arm::Result { return cached }`.

## Things worth knowing

- **A proxy is not an instance of its target's class.** It has the target's *surface*
  (INT-RESULT-IS-SURFACE). Types that hold a woven value must be written against a surface
  (`Accounts::Surface`, or a `protocol { ... }`), not the nominal class.
- **Final members are intercepted like any other** (PROXY-FINAL-MEDIATED). Finality limits
  inheritance only; `audit()` in the fixtures reaches every handler.
- **Layers are added inside out.** The last `.with` runs first.
- **Memoize only pure selectors.** `Memoize.everything` is for pure targets; use `MemoRule`
  patterns for the rest.
- **Reflection is viewer-relative.** Every mirror query takes a viewer; the default is the
  weave module, which sees public members.

## Layout

```
Archon.toml
src/        library (intercept, mirror, dispatch, testing, bench, support)
tests/src/  twelve suites, run by `archon test`
benchmarks/ standalone scripts; see below
examples/   service_stack
scripts/    measure-memory.sh
docs/DESIGN.md   design, spec-invariant coverage, what Universe must provide, risks
docs/HANDOFF.md  handoff for remaining work
```

## Running

```sh
archon test                                              # twelve suites
archon run --example service_stack
archon bench --bench intercept_overhead     # layer and aspect cost
archon bench --bench dispatch_paths         # reflective send ladder
archon bench --bench reflection_cost        # descriptor and mirror cost
archon bench --bench memory_churn           # retention and drift
packages/weave/scripts/measure-memory.sh memory_churn   # peak RSS, run from repo root
```

Benchmarks print tab-separated `##bench` records:
`name, iterations, best, median, worst (ns/op), drift (%)`.
