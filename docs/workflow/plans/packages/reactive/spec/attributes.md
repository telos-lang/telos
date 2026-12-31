# ATTR001 Compile-Time Reactive Attributes (`reactive.attr`)

- **Owns:** `@reactive`, `@computed`, `@action`, and `@untracked` attribute declarations, `LayoutDerive` slot reservations, `ImplementationDerive` transforms, attribute stacking rules, and nominal identity preservation (`REACT-I22`, `REACT-I23`).
- **Module:** `reactive.attr`
- **Related chapters:** [core-types-and-errors.md](core-types-and-errors.md), [graph-and-propagation.md](graph-and-propagation.md), [proxy-interception.md](proxy-interception.md).
- **Upstream contracts:** `packages/attributes/README.md`, `packages/attributes/src/{clamped,counted,traced_getter}.telos`.

---

## 1. Motivation & Nominal Identity Guarantee (`REACT-I22`)

Generated proxies (`reactive.proxy`) work on any unmodified class, but by `PROXY-NOT-TARGET-NOMINAL` they do **not** preserve nominal class identity (`proxy is UserProfile == false`) or nominal trait conformances (`Eq`, `Hash`, `PartialOrd`).

`reactive.attr` uses Telos's ATTR001 attribute system (`LayoutDerive` + `ImplementationDerive`) to compile fine-grained reactivity directly into first-party nominal classes:

1. **Nominal identity preserved:** `profile is UserProfile` remains `true`, and all nominal trait `impl`s on `UserProfile` remain directly usable.
2. **Zero proxy indirection:** Per-receiver reactive state lives in private compiler-reserved `LayoutSlot<R, T>` slots directly on the instance layout (cf. `packages/attributes/src/counted.telos`), eliminating external proxy wrappers and identity-map lookups.
3. **Single-graph unity (`REACT-I23`):** All `@reactive` properties, `@computed` getters, and `@action` methods bind to `ReactiveRuntime.current`, interoperating seamlessly with explicit `Signal<T>`s and `Proxy<S>` objects in the same diamond DAG.

---

## 2. Attribute Catalog & Target Matrix

| Attribute | Parameters | Applicable ATTR001 Target | `LayoutDerive` Reservation | Runtime Behavior |
|---|---|---|---|---|
| `@reactive` | None | `MutablePropertyTarget<R, T>` | `LayoutSlot<R, Signal<Int>>` (`#reactivePropSlot`) | Getter subscribes active `TrackingFrame`; setter checks `assertWritable()`, commits backing field, and bumps slot signal. |
| `@computed` | Optional `byIdentity: Bool` (default `false`) | `GetterTarget<R, T>` | `LayoutSlot<R, Computed<T>>` (`#reactiveComputedSlot`) | Lazily allocates a per-receiver `Computed<T>` wrapping `invocation.proceed()` and returns `computed.get()`. |
| `@action` | None | `CallableTarget<R, A, Out>` | None | Wraps invocation in `ReactiveRuntime.current.batch(\|\| { invocation.proceed() })`. |
| `@untracked` | None | `GetterTarget<R, T>` or `CallableTarget<R, A, Out>` | None | Wraps invocation in `ReactiveRuntime.current.untracked(\|\| { invocation.proceed() })`. |

---

## 3. Normative Attribute Implementations

### 3.1 `@reactive` (Mutable Property Transform)

```telos
//! reactive/src/attr/reactive_prop.telos

from universe.attribute import (
  Attribute, MutablePropertyTarget,
  LayoutContext, LayoutDerive, LayoutSlot,
  ImplementationContext, ImplementationDerive,
  GetterImplementationInvocation, GetterImplementationTransform,
  SetterImplementationInvocation, SetterImplementationTransform,
)
from ..core import EqPolicy
from ..graph import ReactiveRuntime, Signal

export const data reactive()
impl Attribute for reactive {}

impl<R, T> LayoutDerive<R, MutablePropertyTarget<R, T>> for reactive {
  deriveLayout(
    _ target: MutablePropertyTarget<R, T>,
    _ context: LayoutContext<R, MutablePropertyTarget<R, T>>,
  ) -> Unit {
    context.reserve<Signal<Int>>(#reactivePropSlot)
  }
}

const data reactiveGetter<R>(_ slot: LayoutSlot<R, Signal<Int>>)
const data reactiveSetter<R>(_ slot: LayoutSlot<R, Signal<Int>>)

impl<R, T> GetterImplementationTransform<R, T> for reactiveGetter<R> {
  invoke(_ invocation: GetterImplementationInvocation<R, T>) -> T {
    let rt = ReactiveRuntime.current
    if rt.isTracking {
      let sig = self.slot.getOrInit(invocation.receiver, || {
        Signal<Int>.inRuntime(rt, 0, policy: EqPolicy::AlwaysNotify, label: "attr.prop")
      })
      let _ = sig.get()
    }
    invocation.proceed()
  }
}

impl<R, T> SetterImplementationTransform<R, T> for reactiveSetter<R> {
  invoke(_ invocation: SetterImplementationInvocation<R, T>) -> Unit {
    let rt = ReactiveRuntime.current
    rt.assertWritable()
    invocation.proceed()
    let sig = self.slot.getOrInit(invocation.receiver, || {
      Signal<Int>.inRuntime(rt, 0, policy: EqPolicy::AlwaysNotify, label: "attr.prop")
    })
    sig.set(sig.peek() + 1)
  }
}

impl<R, T> ImplementationDerive<R, MutablePropertyTarget<R, T>> for reactive {
  deriveImplementation(
    _ target: MutablePropertyTarget<R, T>,
    _ context: ImplementationContext<R, MutablePropertyTarget<R, T>>,
  ) -> Unit {
    let slot = context.layout<Signal<Int>>(#reactivePropSlot)
    context.transformGetter(target.getter, using: reactiveGetter<R>(slot))
    context.transformSetter(target.setter, using: reactiveSetter<R>(slot))
  }
}
```

**Zero-Allocation Untracked Optimization:** Just like `ReactiveInterceptor<S>`, `reactiveGetter` checks `if rt.isTracking` before calling `self.slot.getOrInit(...)`. Reading an `@reactive` property outside any `Computed` or `Effect` never allocates a `Signal<Int>` slot!

### 3.2 `@computed` (Memoized Derived Getter Transform)

```telos
//! reactive/src/attr/computed_getter.telos

from universe.attribute import (
  Attribute, GetterTarget,
  LayoutContext, LayoutDerive, LayoutSlot,
  ImplementationContext, ImplementationDerive,
  GetterImplementationInvocation, GetterImplementationTransform,
)
from ..core import EqPolicy
from ..graph import ReactiveRuntime, Computed

export const data computed(_ byIdentity: Bool = false)
impl Attribute for computed {}

impl<R, T> LayoutDerive<R, GetterTarget<R, T>> for computed {
  deriveLayout(
    _ target: GetterTarget<R, T>,
    _ context: LayoutContext<R, GetterTarget<R, T>>,
  ) -> Unit {
    context.reserve<Computed<T>>(#reactiveComputedSlot)
  }
}

const data computedGetterTransform<R, T>(
  _ slot: LayoutSlot<R, Computed<T>>,
  _ byIdentity: Bool,
)

impl<R, T> GetterImplementationTransform<R, T> for computedGetterTransform<R, T> {
  invoke(_ invocation: GetterImplementationInvocation<R, T>) -> T {
    let rt = ReactiveRuntime.current
    let policy: EqPolicy<T> =
      if self.byIdentity then EqPolicy::Identity else EqPolicy::Structural

    let node = self.slot.getOrInit(invocation.receiver, || {
      Computed<T>.inRuntime(
        rt,
        label: "attr.computed",
        policy: policy,
        compute: || { invocation.proceed() },
      )
    })
    node.get()
  }
}

impl<R, T> ImplementationDerive<R, GetterTarget<R, T>> for computed {
  deriveImplementation(
    _ target: GetterTarget<R, T>,
    _ context: ImplementationContext<R, GetterTarget<R, T>>,
  ) -> Unit {
    let slot = context.layout<Computed<T>>(#reactiveComputedSlot)
    context.transformGetter(
      target,
      using: computedGetterTransform<R, T>(slot, self.byIdentity),
    )
  }
}
```

### 3.3 `@action` and `@untracked`

- **`@action`:** Implements `ImplementationDerive<R, CallableTarget<R, A, Out>>` with zero layout slots, wrapping `invocation.proceed()` in `ReactiveRuntime.current.batch(|| { invocation.proceed() })`. Nested `@action` methods coalesce into one outermost flush.
- **`@untracked`:** Implements `ImplementationDerive` on both `GetterTarget<R, T>` and `CallableTarget<R, A, Out>` with zero layout slots, wrapping `invocation.proceed()` in `ReactiveRuntime.current.untracked(|| { invocation.proceed() })`.

---

## 4. Attribute Stacking & Composition Rules

ATTR001 transforms compose outer-to-inner in declaration order. When stacking `@reactive` with value-normalizing or validating attributes such as `@clamped(0, 100)` (`packages/attributes/src/clamped.telos`):

```telos
class Thermostat {
  @get
  @set
  @clamped(0, 100)
  @reactive
  mut _targetTemp: Int = 22

  init Self() {}
}
```

1. **Recommended order (`@clamped` outer, `@reactive` inner):** `@clamped` clamps `150 -> 100` *before* `@reactive` proceeds and notifies subscribers, so observers immediately read `100` and never see an unclamped value.
2. **If a validation attribute rejects and throws before `proceed()`:** `@reactive`'s setter transform is never entered (or fails before bumping `sig`), so rejected writes never advance `Epoch` or trigger effects.
3. **Do not stack `@computed` and `@reactive` on the same declaration:** `@reactive` targets `MutablePropertyTarget` while `@computed` targets `GetterTarget`; the ATTR001 target system rejects mismatched combinations statically.

---

## 5. Lifecycle & Slot Cleanup

- Because `@reactive` allocates its `Signal<Int>` lazily on first tracked read or write and holds no strong references from the runtime back to the receiver `R` when zero subscribers are attached, an unobserved nominal instance imposes zero ongoing graph overhead.
- When an `Effect` or `ReactiveScope` observing an `@reactive` property or `@computed` getter disposes, its `SubEffect`/`SubComputed` link is detached from the attribute's `Signal<Int>` / `Computed<T>` slot cleanly (`REACT-I11`, `REACT-I12`).
- **Multi-runtime note:** In M1–M4, attributes bind to `ReactiveRuntime.current`. Parameterized runtime routing (e.g., an instance implementing a `HasReactiveRuntime` trait or `@reactive(runtime: #rt)`) is reserved as a backward-compatible post-M5 extension.
