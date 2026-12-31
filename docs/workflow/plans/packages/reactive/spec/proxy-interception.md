# Typed Proxy Interception, Selector Routing, and Capability Attenuation

- **Owns:** `ProxyOptions`, `ReactiveInterceptor<S>`, `ReactiveHandle<S>`, `ObservableSurface`, `Observable<S>`, `ObservableCarrier<S, T>`, `ObservableInterceptor<S>`, `reactive`, `observable`, `ReadOnlySurface<S>`, `readonlyView`, and `readonlyViewAs` (`REACT-I13`–`REACT-I19`).
- **Module:** `reactive.proxy`
- **Related chapters:** [core-types-and-errors.md](core-types-and-errors.md), [graph-and-propagation.md](graph-and-propagation.md), [transforming-proxies.md](transforming-proxies.md), [attributes.md](attributes.md).
- **Upstream contracts:** `docs/spec/lang/dispatch/{proxies,interception,capabilities,forwarding,surfaces,selectors,authority,representation}.md`, `docs/workflow/plans/language/matching/spec/selectors-and-interception.md`.

---

## 1. Proxy Construction & `PROXY-TARGET-PROOF` Compliance (`REACT-I13`, `REACT-I19`)

Per `docs/spec/lang/dispatch/proxies.md`:
- `Proxy<S>(of: target, via: interceptor)` requires `S |= Protocol`, `T <: S` under the creator's lexical viewer (`PROXY-TARGET-PROOF`), and `I |= Intercept<S>`.
- A `Dynamic` target is rejected at compile time (`PROXY-TARGET-NOT-DYNAMIC`).
- The returned proxy has structural surface `S`, not nominal target `T` (`PROXY-RESULT-SURFACE`, `PROXY-NOT-TARGET-NOMINAL`), and is never `const`-eligible (`PROXY-NOT-CONST`).

`reactive.proxy` provides two strictly sound constructors that discharge `PROXY-TARGET-PROOF` without forging conformances.

### 1.1 Configuration (`ProxyOptions`)

Following Telos's preset + chained labeled builder idiom (cf. `PrettyOptions` in `packages/universe`):

```telos
//! reactive/src/proxy/options.telos

from universe.selector import SelectorPattern

export data ProxyOptions private(
  queryPattern: SelectorPattern,
  batchActions: Bool,
  trackSubscripts: Bool,
)

impl ProxyOptions {
  /// Default policy: `#get... | #is... | #compute...` run as pure tracked queries,
  /// all other methods auto-batch as atomic actions, and subscripts track per-key.
  Self.default -> ProxyOptions = ProxyOptions(
    queryPattern: #get... | #is... | #compute...,
    batchActions: true,
    trackSubscripts: true,
  )

  /// Treats every method as a pure query (disables automatic action batching).
  Self.unbatched -> ProxyOptions = ProxyOptions(
    queryPattern: #_(...),
    batchActions: false,
    trackSubscripts: true,
  )

  with(queryPattern: SelectorPattern) -> ProxyOptions =
    ProxyOptions(queryPattern: queryPattern, batchActions: self.batchActions, trackSubscripts: self.trackSubscripts)

  with(batchActions: Bool) -> ProxyOptions =
    ProxyOptions(queryPattern: self.queryPattern, batchActions: batchActions, trackSubscripts: self.trackSubscripts)

  with(trackSubscripts: Bool) -> ProxyOptions =
    ProxyOptions(queryPattern: self.queryPattern, batchActions: self.batchActions, trackSubscripts: trackSubscripts)
}
```

### 1.2 Primary Constructor: Pure-Surface Proxy + Companion Handle (`reactive`)

```telos
export fn reactive<S, T>(
  of target: T,
  in runtime: ReactiveRuntime = ReactiveRuntime.current,
  options: ProxyOptions = ProxyOptions.default,
) -> (S, ReactiveHandle<S>)
  where S |= Protocol,
        T <: S
{
  let interceptor = ReactiveInterceptor<S>(runtime, options)
  let proxy: S = Proxy<S>(of: target, via: interceptor)
  (proxy, ReactiveHandle<S>.create(interceptor))
}
```

- Because the promised surface is `S` itself, `T <: S` discharges directly for any plain class `T`.
- Zero selector names are injected into `S`, so classes that already declare `#watch`, `#batch`, or `#version` never collide with reactive controls.
- All reactive controls (`watch`, `version`, `batch`, `dispose`) live on the returned `ReactiveHandle<S>`.

### 1.3 Ergonomic Companion: Forward-Backed Augmented Proxy (`observable`, `REACT-I19`)

When callers want reactive controls directly on the proxied receiver via dot-syntax (`cart.watch(#items=(_), ...)`), `observable` merges `ObservableSurface` into `S` and discharges `PROXY-TARGET-PROOF` through a package-private `forward`-backed carrier (`docs/spec/lang/dispatch/forwarding.md`):

```telos
export protocol ObservableSurface {
  watch(_ pattern: SelectorPattern, _ onEvent: (Selector, Any) -> Unit) -> Subscription
  batch(_ body: () -> Unit) -> Unit
  version -> Int
}

export type Observable<S> = S::Merge<ObservableSurface>

/// Package-private carrier statically satisfying `Observable<S>` via compile-time
/// `forward S to _target`. The fallback stubs are never reached through the proxy.
class ObservableCarrier<S, T>
  where S |= Protocol,
        T <: S,
        Observable<S> |= Protocol
{
  private _target: T
  forward S to _target

  package init Self(_ target: T) {
    _target = target
  }

  watch(_ pattern: SelectorPattern, _ onEvent: (Selector, Any) -> Unit) -> Subscription {
    unreachable("intercepted by ObservableInterceptor")
  }

  batch(_ body: () -> Unit) -> Unit {
    unreachable("intercepted by ObservableInterceptor")
  }

  version -> Int {
    unreachable("intercepted by ObservableInterceptor")
  }
}

export fn observable<S, T>(
  of target: T,
  in runtime: ReactiveRuntime = ReactiveRuntime.current,
  options: ProxyOptions = ProxyOptions.default,
) -> Observable<S>
  where S |= Protocol,
        T <: S,
        Observable<S> |= Protocol
{
  let carrier = ObservableCarrier<S, T>(target)
  let interceptor = ObservableInterceptor<S>(runtime, options)
  Proxy<Observable<S>>(of: carrier, via: interceptor)
}
```

**Collision Soundness:** Because `S::Merge<ObservableSurface>` rejects incompatible shared selectors at compile time (`surfaces.md`), a target whose surface already defines an incompatible `version` or `watch` fails statically at the `observable` call site, directing the developer to use `reactive(of: target)` instead.

---

## 2. Exhaustive 5-Way `SelectorKind` Routing (`REACT-I14`, `REACT-I15`, `REACT-I16`)

Per `ROOT-PROXY-LOCAL` (`surfaces.md`, `selectors-and-interception.md` §4.1), reserved `Any` root selectors (`#class`, `#toString`, `#==(_)`, `#!=(_)`, `#matches(_)`, `#send(_, with)`, `#doesNotUnderstand(_)`, `#methodFor(_)`) execute locally on the generated proxy and never enter `Intercept<S>::intercept`.

For any generic surface `S`, `ReactiveInterceptor<S>` exhaustively partitions every extension send using the exact 5-way `SelectorKind` partition `{ #_, #_=(_), #_(...), #[...], #[...]=(_) }`:

```telos
//! reactive/src/proxy/interceptor.telos

from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
from universe.selector import Selector, SelectorKind, SelectorPattern
from state.observation.subscription import Subscription
from ..core import EqPolicy
from ..graph import ReactiveRuntime, Signal
from .options import ProxyOptions

class ReactiveInterceptor<S> where S |= Protocol {
  _runtime: ReactiveRuntime
  _options: ProxyOptions
  _memberSignals: IndexedDict<String, Signal<Int>>
  _versionSignal: Signal<Int>
  _watchers: List<(SelectorPattern, (Selector, Any) -> Unit)>
  _pendingWatches: List<(Selector, Any)>
  mut _actionDepth: Int

  package init Self(_ runtime: ReactiveRuntime, _ options: ProxyOptions) {
    _runtime = runtime
    _options = options
    _memberSignals = IndexedDict<String, Signal<Int>>()
    _versionSignal = Signal<Int>.inRuntime(
      runtime, 0, policy: EqPolicy::AlwaysNotify, label: "proxy.version"
    )
    _watchers = List<(SelectorPattern, (Selector, Any) -> Unit)>()
    _pendingWatches = List<(Selector, Any)>()
    _actionDepth = 0
  }

  /// Resolves or lazily allocates the version signal for a canonical member key.
  /// Never allocates on untracked reads if the key has not been subscribed yet (REACT-I17).
  private trackMember(_ key: String) -> Unit {
    if not _runtime.isTracking { return }
    let sig = self.signalFor(key)
    let _ = sig.get()
  }

  private notifyMember(_ key: String) -> Unit {
    _runtime.batch(|| {
      match _memberSignals.get(key) {
        Option::Some(sig) => { sig.set(sig.peek() + 1) }
        Option::None => ()
      }
      _versionSignal.set(_versionSignal.peek() + 1)
    })
  }

  private signalFor(_ key: String) -> Signal<Int> {
    match _memberSignals.get(key) {
      Option::Some(sig) => sig
      Option::None => {
        let fresh = Signal<Int>.inRuntime(
          _runtime, 0, policy: EqPolicy::AlwaysNotify, label: "proxy:\(key)"
        )
        let _ = _memberSignals.insert(fresh, for: key)
        fresh
      }
    }
  }
}

impl<S> Intercept<S> for ReactiveInterceptor<S> where S |= Protocol {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm  |= Intercepted<S>
  {
    match invocation.selector {
      // 1. Named setters & subscript setters:
      //    Verify writable, proceed, notify matching getter/subscript key, enqueue watchers.
      #_=(_) | #[...]=(_) => {
        _runtime.assertWritable()
        let result = invocation.proceed()
        let key = self.depKeyForWrite(invocation.selector, invocation.arguments)
        self.notifyMember(key)
        if _watchers.size > 0 {
          _pendingWatches.append((invocation.selector, invocation.arguments))
          if _actionDepth == 0 {
            self.flushWatchers()
          }
        }
        result
      }

      // 2. Named getters & subscript getters:
      //    Zero-allocation pass-through when untracked; otherwise register DepEdge.
      #_ | #[...] => {
        if _runtime.isTracking {
          let key = self.depKeyForRead(invocation.selector, invocation.arguments)
          self.trackMember(key)
        }
        invocation.proceed()
      }

      // 3. Pure query methods (configurable via ProxyOptions.queryPattern):
      //    Run in caller's active TrackingFrame without opening an action batch.
      #_(...) if invocation.selector matches _options.queryPattern => {
        invocation.proceed()
      }

      // 4. All other methods (Actions):
      //    Automatic batching coalesces multiple inner writes into one flush.
      #_(...) => {
        if not _options.batchActions {
          return invocation.proceed()
        }
        _actionDepth = _actionDepth + 1
        _runtime.batch(|| {
          try {
            invocation.proceed()
          } ensure {
            _actionDepth = _actionDepth - 1
            if _actionDepth == 0 {
              self.flushWatchers()
            }
          }
        })
      }
    }
  }
}
```

### 2.1 Dependency Key Normalization (`REACT-I15`)

| Incoming Send | `SelectorKind` | `invocation.arguments` | Canonical Dependency Key |
|---|---|---|---|
| `obj.items` | `Getter` (`#items`) | `()` | `named:#items` |
| `obj.items = 5` | `Setter` (`#items=(_)`) | `(5,)` | `named:#items` (strips `=(_)` via `selector.baseName`) |
| `obj["a"]` | `SubscriptGet` (`#[_]`) | `("a",)` | `sub:1:("a",)` |
| `obj["a"] = "x"` | `SubscriptSet` (`#[_]=(_)`) | `("a", "x")` | `sub:1:("a",)` (strips trailing assigned value `"x"` per `SEL-SETTER-VALUE-EXTERNAL`) |
| `grid[r, c]` | `SubscriptGet` (`#[_, _]`) | `(r, c)` | `sub:2:(r, c)` |
| `grid[r, c] = v` | `SubscriptSet` (`#[_, _]=(_)`) | `(r, c, v)` | `sub:2:(r, c)` (strips trailing assigned value `v`, retains arity `2` + `(r, c)`) |

**Keyed Subscript Isolation:** Mutating `cart["note"] = "gift"` notifies **only** subscribers of `sub:1:("note",)` (and `_versionSignal`), leaving subscribers of `cart["coupon"]` completely clean. When `ProxyOptions.trackSubscripts == false`, all subscript accesses coalesce onto a single coarse key `sub:all`.

### 2.2 `ObservableInterceptor<S>` Exact Selector Refinement

`ObservableInterceptor<S>` delegates to an inner `ReactiveInterceptor<S>` and adds three exact-selector arms at the top of `match invocation.selector`:
- `#watch(_, _)` → `Arm::Result` statically refines to `Subscription` (`SEL-MATCH-REFINES`), registers watcher locally, never calls `proceed()`.
- `#batch(_)` → `Arm::Result` statically refines to `Unit`, runs `_inner.runBatch(body)`, never calls `proceed()`.
- `#version` → `Arm::Result` statically refines to `Int`, returns `_inner.readVersion()`, never calls `proceed()`.
- All other arms delegate to the exact 5-way partition above.

---

## 3. `SelectorPattern` Watcher Delivery Semantics

1. **Snapshot Selection:** `flushWatchers()` snapshots both `_pendingWatches` (draining it) and the current `_watchers` list before invoking callbacks. Adding or cancelling a watcher inside a callback affects subsequent flushes, not the currently executing wave (matching `packages/state`'s `WatchCell` rule).
2. **Pattern Matching:** Each `(sel, payload)` in the drained batch is tested against each watcher's `SelectorPattern` via `if sel matches pattern` (compiler-owned `matches` predicate, `MATCH-I19`).
3. **Disposal:** `handle.watch(pattern, callback)` returns a `state.observation.Subscription` (`Disposable`) that can be cancelled directly or attached to a `ReactiveScope` via `scope.own(...)`.
4. **Exception Policy:** If a watcher throws, remaining queued watcher callbacks in the drained batch are discarded and the exception propagates, while already-committed target mutations and reactive graph updates remain intact.

---

## 4. Zero-Allocation Hot Path Contract (`REACT-I17`)

Per `docs/spec/lang/dispatch/representation.md` (`INT-NONESCAPE-VIRTUAL`, `INT-MESSAGE-LAZY`, `INT-ARGUMENT-VIEW`):

1. `ReactiveInterceptor<S>::intercept` **never** evaluates `invocation.message`.
2. `ReactiveInterceptor<S>::intercept` **never** escapes `invocation` or `invocation.continuation` into heap fields or closures.
3. On untracked reads (`not _runtime.isTracking`), the getter arm skips `depKeyForRead` and `signalFor` entirely, executing only `invocation.proceed()` with zero heap allocations.
4. On writes with zero watchers (`_watchers.size == 0`), `_pendingWatches` is never appended to and `flushWatchers` is never called.

---

## 5. Runtime-Confined Read-Only Reactive Views (`REACT-I18`)

```telos
//! reactive/src/proxy/readonly.telos

from universe.capability import Capability
from universe.selector import SelectorPattern

/// Structural row stripping all named setters and subscript setters and closing the tail.
export type ReadOnlySurface<S> =
  S::Omit<SelectorPattern.setters>::Omit<SelectorPattern.subscriptSetters>::Closed

/// Produces a runtime-confined read-only reactive capability over a reactive proxy.
export fn readonlyView<S>(_ source: S) -> ReadOnlySurface<S>
  where S |= Protocol,
        ReadOnlySurface<S> |= Protocol,
        S::Surface <: ReadOnlySurface<S>::Requirements::Open
{
  Capability.attenuate<ReadOnlySurface<S>, S>(source)
}

/// Produces a runtime-confined view restricted to an explicit read protocol `R`
/// (recommended when `S` also exposes mutating action methods such as `add(...)`).
export fn readonlyViewAs<R, S>(_ source: S) -> R::Closed
  where R |= Protocol,
        S |= Protocol,
        S::Surface <: R::Requirements::Open
{
  Capability.attenuate<R, S>(source)
}
```

### Normative Confinement Guarantees

1. **Compile-time & runtime rejection:** Omitted setters (and omitted mutating methods under `readonlyViewAs`) have no generated stubs (`CAP-CLOSED`, `CAP-NO-EXTRA`). Static sends fail typechecking; `Dynamic` and `Message` sends hit the capability's terminal miss (`CAP-DYNAMIC-CONFINED`).
2. **Unwrap & downcast immunity:** `ro is Cart`, `ro as Cart`, and `TypeDescriptor.of(ro)` observe only the generated capability type (`PROXY-NOT-TARGET-NOMINAL`, `CAP-REFLECTION-CONFINED`, `CAP-NO-RECOVER`).
3. **Finality immunity:** `final` target setters cannot bypass attenuation (`CAP-FINAL-NO-HOLE`).
4. **Live tracking intact:** Retained getter stubs forward live sends to `source` (`PROXY-STACK-ORDER`), so every read through `ro` still enters `ReactiveInterceptor<S>` and records live `DepEdge`s.

---

## 6. Shallow Reactivity Policy, Identity, Finality & Stacking

1. **Shallow by default:** `ReactiveInterceptor<S>` tracks reads and writes on the direct surface `S` of the wrapped target. It does **not** implicitly auto-wrap returned child objects in new proxies (see `design/proxy-and-capability-design.md` §3 for rationale). Nested reactive objects are composed explicitly by storing already-reactive proxies, `@reactive` nominal classes, or `Signal<T>` fields.
2. **Proxy vs. Target Identity (`PROXY-IDENTITY`):** `proxy === target` is `false`. Mutations performed directly on the unproxied raw `target` bypass `ReactiveInterceptor<S>` and will not notify the graph; constructors should pass fresh target instances directly into `reactive(of: Cart())` without retaining an alias to the raw target.
3. **Finality (`PROXY-FINAL-MEDIATED`):** Non-reserved `final` getters, setters, and methods on the target are intercepted identically to non-final members.
4. **Stacking (`PROXY-STACK-ORDER`):** Wrapping a reactive proxy in an outer logging, timing, or policy proxy executes outermost-to-innermost; each layer's `proceed()` is a live send to its immediate target.
