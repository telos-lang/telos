# Higher-Kinded Transforming Proxies (`reactive.transform`)

- **Owns:** `Same<T>`, `Signalized<S>`, `ReactivePipeline<S>`, `TransformOptions`, `SignalizingTransformer<S>`, `LiftingTransformer<S>`, `signalize`, and `liftPipeline` (`REACT-I20`, `REACT-I21`, `REACT-I23`).
- **Module:** `reactive.transform`
- **Related chapters:** [core-types-and-errors.md](core-types-and-errors.md), [graph-and-propagation.md](graph-and-propagation.md), [proxy-interception.md](proxy-interception.md).
- **Upstream contracts:** `docs/spec/lang/dispatch/transformers.md`, `docs/spec/lang/dispatch/type-map-recipes.md`, `docs/spec/lang/dispatch/surfaces.md`, `docs/spec/lang/dispatch/representation.md`.

---

## 1. Type-Level Surface Transformations

`reactive.transform` defines two canonical type-level transformations over any protocol `S |= Protocol` using Telos's uniform surface-mapping primitives (`TransformedSurface<S, FA, FR> = S::MapArguments<FA>::MapResults<FR>`):

```telos
//! reactive/src/transform/types.telos

from ..core import ReadSignal

/// Identity type function (`TMAP-IDENTITY`).
export type Same<T> = T

/// Uniformly lifts every non-reserved return type `R` of `S` into `ReadSignal<R>`.
/// Preserves labels, exact selectors, generic binders, bounds, and rest topology.
/// Admitted unconditionally for every valid `S` by `XFORM-ADMISSION-TRIVIAL`.
export type Signalized<S> = TransformedSurface<S, Same, ReadSignal>

/// Uniformly lifts every non-reserved argument slot `Pi` into `ReadSignal<Pi>` and
/// every return type `R` into `ReadSignal<R>`.
/// Requires explicit admission premise `ReactivePipeline<S> |= Protocol` (`XFORM-ADMISSION-PREMISE`).
export type ReactivePipeline<S> = TransformedSurface<S, ReadSignal, ReadSignal>
```

### 1.1 Admission Contract Matrix

| Surface Alias | Argument Map `FA` | Result Map `FR` | Normative Admission Rule | Extra `where` Premise Required? |
|---|---|---|---|---|
| `Signalized<S>` | `Same` (identity) | `ReadSignal` (covariant) | `XFORM-ADMISSION-TRIVIAL` | **No** — admitted for every admitted `S` |
| `ReactivePipeline<S>` | `ReadSignal` (covariant) | `ReadSignal` (covariant) | `XFORM-ADMISSION-PREMISE` | **Yes** — requires `ReactivePipeline<S> |= Protocol` |

#### Why `ReactivePipeline<S>` Enforces `XFORM-ADMISSION-PREMISE`

Under `docs/spec/lang/dispatch/transformers.md` §6, applying a covariant argument map `FA = ReadSignal` to a protocol that has two disjoint overloaded arms on the same selector — for example:

```telos
protocol AmbiguousFormatter {
  format(_ x: Int) -> String
  format(_ x: String) -> String
}
```

produces mapped domains `ReadSignal<Int>` and `ReadSignal<String>` that overlap at `ReadSignal<Never>`. Because `AmbiguousFormatter` has no meet arm for `Never`, `ROUTE-APPLIED-MEET` rejects `TransformedSurface<AmbiguousFormatter, ReadSignal, ReadSignal>` as ill-formed (`XFORM-FORMATION`).

Conversely, any protocol whose same-selector arms remain coherent under `ReadSignal` (including all single-arm protocols such as `TaxService` or `QuoteService`, and multi-arm protocols with distinct arities/labels such as `price(_ offering, context:)` vs. `price(_ offering, context:, quantity:)`) discharges `ReactivePipeline<S> |= Protocol` cleanly at the concrete call site.

---

## 2. Configuration (`TransformOptions`)

```telos
//! reactive/src/transform/options.telos

from ..core import EqPolicy
from ..scope import ReactiveScope

export data TransformOptions private(
  scope: Option<ReactiveScope>,
  useStructuralEq: Bool,
)

impl TransformOptions {
  /// Default: attaches generated Computed nodes to the active ReactiveScope (if any)
  /// and uses EqPolicy::Identity on lifted ReadSignal outputs (universal for any T).
  Self.default -> TransformOptions = TransformOptions(
    scope: Option::None,
    useStructuralEq: false,
  )

  with(scope: ReactiveScope) -> TransformOptions =
    TransformOptions(scope: Option::Some(scope), useStructuralEq: self.useStructuralEq)

  with(useStructuralEq: Bool) -> TransformOptions =
    TransformOptions(scope: self.scope, useStructuralEq: useStructuralEq)
}
```

**Scope Ownership Rule:** When a `Signalized<S>` or `ReactivePipeline<S>` method call constructs a `Computed<R>`, if `options.scope` is `Some(s)` (or `runtime.activeScope` is `Some(s)`), the returned `Computed` is registered with `s.own(computed)` so disposing the enclosing scope automatically disposes all pipeline nodes created within it.

---

## 3. `SignalizingTransformer<S>` (`REACT-I20`)

`SignalizingTransformer<S>` lifts any protocol `S` into `Signalized<S>`. Every call captures the repeatable continuation `t.continuation` (`INT-PROCEED-REPEATABLE`, `INT-PROCEED-ESCAPABLE`) and original arguments `t.arguments` (valid because `FA = Same` makes `ExposedArm::Arguments == ExposedArm::Source::Arguments`), returning a lazy, memoized `Computed<ExposedArm::Source::Result>`:

```telos
//! reactive/src/transform/signalize.telos

from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite, Intercepted, MappedArmOf, Transformation, TransformSend,
)
from ..core import EqPolicy, ReadSignal
from ..graph import ReactiveRuntime, Computed
from .types import Same, Signalized
from .options import TransformOptions

export class SignalizingTransformer<S> where S |= Protocol {
  _runtime: ReactiveRuntime
  _options: TransformOptions

  package init Self(_ runtime: ReactiveRuntime, _ options: TransformOptions) {
    _runtime = runtime
    _options = options
  }
}

impl<S> TransformSend<S, Same, ReadSignal> for SignalizingTransformer<S>
  where S |= Protocol
{
  transformSend<Site, ExposedArm>(
    around t: Transformation<S, Same, ReadSignal, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<Signalized<S>>,
          ExposedArm |= Intercepted<Signalized<S>>,
          ExposedArm |= MappedArmOf<S, Same, ReadSignal>
  {
    let proceed = t.continuation
    let args = t.arguments
    let policy: EqPolicy<ExposedArm::Source::Result> =
      if _options.useStructuralEq then EqPolicy::Structural else EqPolicy::Identity

    let computed = Computed<ExposedArm::Source::Result>.inRuntime(
      _runtime,
      label: "signalize:\(t.selector)",
      policy: policy,
      compute: || { proceed.call(with: args) },
    )

    match _options.scope {
      Option::Some(scope) => scope.own(computed)
      Option::None => {
        if let Option::Some(active) = _runtime.activeScope {
          active.own(computed)
        }
      }
    }

    computed
  }
}

export fn signalize<S, T>(
  of target: T,
  in runtime: ReactiveRuntime = ReactiveRuntime.current,
  options: TransformOptions = TransformOptions.default,
) -> Signalized<S>
  where S |= Protocol,
        T <: S
{
  let transformer = SignalizingTransformer<S>(runtime, options)
  Proxy.transforming<S, T, Same, ReadSignal, SignalizingTransformer<S>>(
    of: target,
    via: transformer,
  )
}
```

### 3.1 Stacking `signalize` Over a `reactive` Proxy (`PROXY-STACK-MAPPED`)

When `target` is itself a reactive proxy (`let (cart, _) = reactive<CartSurface, Cart>(of: Cart(), in: rt)`), calling `let sigCart = signalize<CartSurface, CartSurface>(of: cart, in: rt)` composes cleanly under `PROXY-STACK-MAPPED`:
- Calling `let totalSig: ReadSignal<Int> = sigCart.total` returns a memoized `Computed<Int>`.
- On first `.get()`, `proceed.call(with: ())` performs a live send to `cart.total` inside the `Computed`'s `TrackingFrame`, which reads `cart.items` and `cart.unitPrice` through `ReactiveInterceptor<CartSurface>` and subscribes `totalSig` automatically.
- Updating `cart.items = 10` marks `totalSig` `Dirty`, and re-reading `totalSig.get()` invokes the repeatable `Proceed` continuation live (`INT-PROCEED-LIVE`).

---

## 4. `LiftingTransformer<S>` & `LowerArguments<ReadSignal>` (`REACT-I21`)

`LiftingTransformer<S>` pairs `LowerArguments<ReadSignal>` with `TransformSend<S, ReadSignal, ReadSignal>` to turn any pure domain service into a live reactive dataflow node:

```telos
//! reactive/src/transform/pipeline.telos

from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite, Intercepted, LowerArguments, MappedArmOf, Transformation, TransformSend,
)
from ..core import EqPolicy, ReadSignal
from ..graph import ReactiveRuntime, Computed
from .types import ReactivePipeline
from .options import TransformOptions

export class LiftingTransformer<S> where S |= Protocol {
  _runtime: ReactiveRuntime
  _options: TransformOptions

  package init Self(_ runtime: ReactiveRuntime, _ options: TransformOptions) {
    _runtime = runtime
    _options = options
  }
}

impl<S> LowerArguments<ReadSignal> for LiftingTransformer<S> where S |= Protocol {
  lower<T>(_ signal: ReadSignal<T>) -> T {
    signal.get()
  }
}

impl<S> TransformSend<S, ReadSignal, ReadSignal> for LiftingTransformer<S>
  where S |= Protocol,
        ReactivePipeline<S> |= Protocol
{
  transformSend<Site, ExposedArm>(
    around t: Transformation<S, ReadSignal, ReadSignal, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<ReactivePipeline<S>>,
          ExposedArm |= Intercepted<ReactivePipeline<S>>,
          ExposedArm |= MappedArmOf<S, ReadSignal, ReadSignal>
  {
    let proceed = t.continuation
    let policy: EqPolicy<ExposedArm::Source::Result> =
      if _options.useStructuralEq then EqPolicy::Structural else EqPolicy::Identity

    let computed = Computed<ExposedArm::Source::Result>.inRuntime(
      _runtime,
      label: "pipeline:\(t.selector)",
      policy: policy,
      compute: || {
        // CRITICAL: `t.lowered(using: self)` MUST execute inside this closure
        // so each `ReadSignal<Pi>.get()` registers a live DepEdge on `computed`.
        let loweredArgs = t.lowered(using: self)
        proceed.call(with: loweredArgs)
      },
    )

    match _options.scope {
      Option::Some(scope) => scope.own(computed)
      Option::None => {
        if let Option::Some(active) = _runtime.activeScope {
          active.own(computed)
        }
      }
    }

    computed
  }
}

export fn liftPipeline<S, T>(
  of target: T,
  in runtime: ReactiveRuntime = ReactiveRuntime.current,
  options: TransformOptions = TransformOptions.default,
) -> ReactivePipeline<S>
  where S |= Protocol,
        T <: S,
        ReactivePipeline<S> |= Protocol
{
  let transformer = LiftingTransformer<S>(runtime, options)
  Proxy.transforming<S, T, ReadSignal, ReadSignal, LiftingTransformer<S>>(
    of: target,
    via: transformer,
  )
}
```

### 4.1 Normative Ordering & Escape Invariants

1. **Deferred lowering (`REACT-I21`):** `t.lowered(using: self)` must execute **inside** the `Computed` closure, never eagerly before constructing `Computed`. Eager lowering would read input signals once outside any `TrackingFrame`, producing a permanently stale output.
2. **Typed pack preservation (`XFORM-LOWER-PACK-SHAPE`, `XFORM-LOWER-NO-DYNAMIC`):** `t.lowered(using: self)` lowers positional, labeled, and rest-lane slots uniformly while preserving all labels and arities without crossing a `Dynamic` boundary.
3. **Escape promotion (`INT-ESCAPE-PROMOTE`, `INT-GC-REENTRY-ROOT`):** Because `t` and `proceed` are captured by the escaping `Computed` closure, the VM promotes their captures to GC-traced storage automatically.
4. **Purity requirement:** Because `proceed.call(with: loweredArgs)` executes inside a pure `Computed` frame (`isPureComputed == true`), calling a mutating setter or mutating method on a `Signalized<S>` or `ReactivePipeline<S>` proxy raises `ReactiveError::WriteInsideComputed` (`REACT-I10`). Transforming proxies are designed for pure query/service protocols, not mutating command interfaces.

---

## 5. Complete Public API Summary

| Symbol | Kind | Signature / Definition |
|---|---|---|
| `Same<T>` | `export type` | `type Same<T> = T` |
| `Signalized<S>` | `export type` | `TransformedSurface<S, Same, ReadSignal>` |
| `ReactivePipeline<S>` | `export type` | `TransformedSurface<S, ReadSignal, ReadSignal>` |
| `TransformOptions` | `export data` | `TransformOptions.default`, `.with(scope:)`, `.with(useStructuralEq:)` |
| `signalize` | `export fn` | `<S, T>(of target: T, in runtime: ReactiveRuntime, options: TransformOptions) -> Signalized<S>` |
| `liftPipeline` | `export fn` | `<S, T>(of target: T, in runtime: ReactiveRuntime, options: TransformOptions) -> ReactivePipeline<S>` (`where ReactivePipeline<S> \|= Protocol`) |
