# Design Notes: Typed Proxy Interception, Selectors, and Capability Attenuation

This document examines the design choices behind `reactive.proxy` ([../spec/proxy-interception.md](../spec/proxy-interception.md)), focusing on how Telos's dispatch and capability model solves classic problems of proxy-based reactivity without sacrificing static soundness or runtime performance.

---

## 1. Why Selector-Driven Interception Changes Proxy Reactivity

In JavaScript frameworks like MobX and Vue 3, `Proxy` interception operates on untyped string (or `Symbol`) property keys via `get(target, prop)` and `set(target, prop, value)`. Because JavaScript has no distinction at the trap level between reading a field, invoking a zero-argument getter, looking up a method tear-off to call later, or indexing a map-like object, JS reactive runtimes must inspect runtime property descriptors, wrap returned functions dynamically, and special-case `Map`/`Set`/`Array` prototypes with separate handler tables.

Telos eliminates that entire layer of guesswork at the language level. Every send in Telos carries a canonical structural `Selector` partitioned into five disjoint `SelectorKind`s (`docs/spec/lang/dispatch/selectors.md`, `selectors-and-interception.md` §1.1):
- Named getters (`#_`) and named setters (`#_=(_)`)
- Subscript getters (`#[...]`) and subscript setters (`#[...]=(_)`)
- Named methods (`#_(...)`)

Because `ReactiveInterceptor<S>` matches directly on this 5-way partition:
1. **Zero method-tear-off ambiguity:** Calling `cart.add(count: 2, at: 30)` arrives directly at the `#_(...)` arm as a method send — never as a getter read of `"add"` followed by a function call.
2. **Uniform keyed reactivity:** Any user-defined class implementing subscript operators (`[_ key: K]` and `[_ key: K]=(_ v: V)`) automatically gets fine-grained per-key dependency tracking without hardcoding special-case wrappers for `Map` or `Dict`.
3. **First-class observation patterns:** `SelectorPattern` lets developers subscribe to exact setters (`#items=(_)`), all setters (`#_=(_)`), all subscript writes (`#[...]=(_)`), or entire method families (`#save... | #delete...`) using compiler-checked syntax instead of stringly-typed event names.
4. **Zero-allocation untracked fast path:** Under `INT-NONESCAPE-VIRTUAL` and `INT-MESSAGE-LAZY`, skipping `invocation.message` and checking `if _runtime.isTracking` before touching `_memberSignals` allows untracked reads through a reactive proxy to run without heap-allocating `Invocation`, `Message`, `Tuple`, or signal entries.

---

## 2. Why `PROXY-TARGET-PROOF` Shaped the Dual `reactive` / `observable` API

A subtle but crucial language invariant in `docs/spec/lang/dispatch/proxies.md` is **`PROXY-TARGET-PROOF`**: creating `Proxy<S>(of: target, via: interceptor)` statically proves `T <: S` under the creator's lexical viewer.

During early exploration (`examples/interception/c1.telos`), it was tempting to write a single proxy `Proxy<S & Observable>(of: Cart(), via: reactive)` where the interceptor simply answered `#watch`, `#batch`, and `#version` locally without forwarding them to `Cart`. Under the ratified spec, however, `Cart </: CartSurface & Observable`, so that construction is rightly rejected by `PROXY-TARGET-PROOF`.

We evaluated three sound ways to honor `PROXY-TARGET-PROOF`:

1. **Require targets to implement `ObservableSurface`:** Rejected immediately — this defeats the primary value of proxy reactivity, which is observing plain and third-party classes without modifying their source.
2. **Pure-`S` proxy + companion `ReactiveHandle<S>` (`reactive(of: target)`):** Returns `(S, ReactiveHandle<S>)`. Because the proxy's surface is purely `S`, `T <: S` holds for every plain target `T`, and zero method names are added to `S`. Even if `T` already defines its own `version -> SemVer` or `batch(...)` method, there is zero collision!
3. **Compile-time `forward`-backed carrier (`observable(of: target)`):** Wraps `target` in an internal `ObservableCarrier<S, T>` that uses `forward S to _target` (`docs/spec/lang/dispatch/forwarding.md`) and declares `ObservableSurface` stubs, then proxies the carrier with `Proxy<S::Merge<ObservableSurface>>`.

Providing **`reactive` as the primary API** and **`observable` as an ergonomic companion** gives Telos developers the best of both worlds: zero-collision purity by default, and single-object dot ergonomics (`cart.watch(...)`) whenever `S` has no selector conflict with `ObservableSurface`, with 100% static soundness in both cases.

---

## 3. Shallow by Default vs. Implicit Deep Proxying

Vue 3 and MobX default to **deep proxying**: reading `order.customer` through a reactive proxy automatically wraps the returned `Customer` object in a newly allocated reactive proxy on the fly. We deliberately chose **shallow-by-default proxying** in `reactive.proxy` for three Telos-specific reasons:

1. **Nominal identity hazards (`PROXY-NOT-TARGET-NOMINAL` & `PROXY-IDENTITY`):** In Telos, a generated proxy is *not* an instance of nominal class `Customer` (`proxy is Customer == false`), and it does not inherit nominal trait conformances like `Eq` or `Hash`. If reading `order.customer` silently wrapped `Customer` in a structural proxy, passing `order.customer` to a function expecting nominal `Customer` or `where T |= Hash` would either fail to typecheck or break `===` identity checks against an unproxied reference!
2. **Predictable surface boundaries:** Creating a Telos `Proxy<S>` requires an explicit or viewer-relative protocol `S` and captures creator authority (`AUTH-PROXY-CREATOR`). Implicitly synthesizing proxies at arbitrary getter return sites would silently mint new authority-bearing capabilities without the developer's explicit intent.
3. **Clean explicit composition:** In Telos, developers already have a superior, zero-ambiguity way to build deep reactive object graphs: compose nested models from `@reactive` nominal classes (which preserve `obj is Customer` and nominal traits!) or explicitly store `reactive(...)` proxies and `Signal<T>` fields at the exact boundaries where reactivity is wanted.

---

## 4. Runtime Capability Confinement vs. Static Read-Only Interfaces

Most languages treat "read-only reactive state" as a purely static type annotation (`Readonly<Cart>` in TypeScript). That protects honest callers from typos, but it is not a real boundary: any dynamic boundary, unsafe cast, or reflective dispatch can still mutate the underlying object.

Telos's `Capability.attenuate` (`docs/spec/lang/dispatch/capabilities.md`) lets `reactive` offer **true runtime authority confinement** via `readonlyView(cart)` and `readonlyViewAs<R, S>(cart)`.

### Why Both `readonlyView` and `readonlyViewAs` Exist
- **`readonlyView<S>(source)`** uses Telos's row-algebra operator `S::Omit<SelectorPattern.setters>::Omit<SelectorPattern.subscriptSetters>::Closed` to strip every `#_=(_)` setter and `#[...]=(_)` subscript setter automatically with zero boilerplate. This is ideal for pure data/property models whose mutations occur through setters and subscripts.
- **`readonlyViewAs<R, S>(source)`** exists because a domain class like `Cart` often also exposes **mutating action methods** (`add(count:, at:)`, `clear()`) whose `SelectorKind` is `Method`, not `Setter`. No syntactic pattern can automatically distinguish a mutating method from a pure query method on an arbitrary third-party surface. By passing an explicit read protocol `R` (e.g., `protocol CartReadView { items -> Int; unitPrice -> Int; total -> Int }`), `readonlyViewAs<CartReadView, CartSurface>(cart)` confines both setters *and* mutating methods with `CAP-CLOSED` and `CAP-DYNAMIC-CONFINED`, while keeping live reactive tracking on every retained getter.

---

## 5. Pure-Query Classification and `ProxyOptions`

By default, `ProxyOptions.default` classifies methods matching `#get... | #is... | #compute...` as pure tracked queries (which run inside the caller's `TrackingFrame` without opening a batch) and treats all other methods as transactional actions (which auto-batch via `runtime.batch`).

Because naming conventions vary across domains (e.g., `examples/ecom` uses `total`, `quote`, `price`, and `statement`), `ProxyOptions` follows Telos's preset + chained `with(...)` builder convention (`ProxyOptions.default.with(queryPattern: #get... | #is... | #price... | #quote...)`). This keeps the 90% case zero-config while giving domain authors full selector-pattern precision without needing to subclass or fork `ReactiveInterceptor<S>`.
