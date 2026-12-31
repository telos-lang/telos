# Vision, Ergonomics, and Enforced Developer Style

## 1. The Thesis: Reactivity as a Native Consequence of Telos

Every mainstream reactive library is an artifact of the limitations of its host language. In JavaScript and TypeScript, fine-grained reactive libraries fall into two opposing camps: proxy-based frameworks like MobX and Vue 3 rely on untyped `Proxy` traps over string property keys — forcing brittle runtime heuristics to guess whether `obj.foo` is a field read, a getter, a method lookup, or a map entry, while losing static visibility into which selectors can mutate state — whereas signal-based frameworks like Solid and Preact Signals give up natural object ergonomics altogether, requiring developers to thread getter/setter pairs (`count()`, `setCount(...)`) through every model. In Rust, borrow-checker aliasing rules push reactive systems toward opaque arena indices and runtime `RefCell` borrows that clash with ordinary object graphs.

Telos does not inherit those compromises. Its ratified language design provides four capabilities that rarely coexist in one language:

1. **Typed, statically proven `Proxy<S>` interception** (`docs/spec/lang/dispatch/proxies.md`, `interception.md`) with an **exhaustive 5-way `SelectorKind` partition** (`#_`, `#_=(_)`, `#_(...)`, `#[...]`, `#[...]=(_)`) where matching on selectors refines `Arm::Result` statically (`SEL-MATCH-REFINES`) and non-escaping mediation compiles down to zero-allocation virtual frames (`INT-NONESCAPE-VIRTUAL`).
2. **Higher-kinded `TransformSend<S, FA, FR>` proxies** (`transformers.md`) that lift an entire structural protocol `S` into `TransformedSurface<S, FA, FR>` uniformly — turning any pure service interface into a reactive `ReadSignal` pipeline with zero code generation.
3. **Runtime capability attenuation** (`capabilities.md`) via `Capability.attenuate` and structural row algebra (`S::Omit<...>::Closed`), making read-only reactive views **unforgeable at runtime** even across `Dynamic` and reflective boundaries.
4. **ATTR001 compile-time layout and implementation attributes** (`packages/attributes`) that embed per-receiver reactive slots directly into nominal class layouts (`LayoutSlot<R, T>`), preserving nominal identity (`obj is T`) and nominal trait conformances with zero proxy indirection.

The vision for `reactive` is to harness all four pillars — backed by generational `SlotMap` arenas (`packages/slotmap`) and deterministic `Disposable` ownership (`packages/state`) — so that reactive programming in Telos feels neither bolted-on nor ceremonial. A developer should be able to write ordinary, domain-first Telos code and get glitch-free, fine-grained reactivity with the same static rigor Telos brings to types and dispatch.

---

## 2. How `reactive` Deliberately Shapes Developer Style

A flagship standard-ecosystem package does more than supply utilities; it establishes the idiomatic posture of the language. `reactive` is designed so that **the path of least resistance is also the architecturally sound path**, while anti-patterns that plague large reactive codebases are either statically unrepresentable or caught immediately at runtime.

### 2.1 Unidirectional Authority via Capability Separation

In real-world applications, reactive state decays when write authority leaks silently across architectural layers: a presentation view receives a `Cart` to render its total, and six months later someone adds `cart.coupon = ""` inside a render helper. Static "read-only interfaces" in other languages only partially deter this because downcasts, dynamic reflection, or `as any` casts punch right through them.

`reactive` enforces unidirectional dataflow at two complementary levels:

- **At the atom level (`REACT-I02`):** `ReadSignal<T>` and `WriteSignal<T>` are separate traits. Exposing `total -> ReadSignal<Int>` from a store or module withholds `.set(_)` and `.update(_)` statically.
- **At the object level (`REACT-I18`):** `readonlyView(cart)` applies `Capability.attenuate` over `S::Omit<SelectorPattern.setters>::Omit<SelectorPattern.subscriptSetters>::Closed`. The resulting capability object has no setter stubs in its generated dispatch table, closes its extension tail (`CAP-CLOSED`), rejects `Dynamic`/`Message` writes (`CAP-DYNAMIC-CONFINED`), cannot be downcast back to `Cart` (`CAP-NO-RECOVER`, `PROXY-NOT-TARGET-NOMINAL`), and cannot be bypassed even by `final` setters (`CAP-FINAL-NO-HOLE`). Yet every getter read through the attenuated capability still flows live through the underlying `ReactiveInterceptor<S>`, so effects and computeds reading `roCart.total` remain 100% reactive.

The developer habit this cultivates is immediate: **owners hold writable proxies or `WriteSignal`s; consumers receive `ReadSignal<T>` or `readonlyView(proxy)`**. Mutation sites stay concentrated in explicit actions and controllers.

### 2.2 Strictly Pure Derived State

A pervasive anti-pattern in ad-hoc reactive code is the "side-effecting computed" — a derived getter that silently mutates another signal or triggers an I/O call while being read. Such code breaks laziness (reading a value changes program state), breaks memoization, and causes subtle infinite loops.

`reactive` makes this anti-pattern fail immediately and loudly (`REACT-I10`). Because `ReactiveRuntime` distinguishes pure `Computed` tracking frames (`isPureComputed: true`) from `Effect` frames (`isPureComputed: false`), attempting to call `Signal.set` or assign a reactive proxy setter inside any `Computed` immediately raises `ReactiveError::WriteInsideComputed(label)`. Developers are guided toward a crisp mental model:
- **`Signal` / `@reactive` / Proxy setters** hold minimal source-of-truth state.
- **`Computed` / `@computed` / `Signalized<S>`** are pure, lazy, memoized functions of that state.
- **`Effect` / `watch`** are the sole homes for side effects (rendering, logging, network synchronization).

### 2.3 Structured, Tree-Shaped Lifetimes Instead of Zombie Subscriptions

Telos intentionally omits non-deterministic GC finalizers (mirroring `packages/state`'s explicit `Disposable` and `Subscription` model). Without structured ownership, reactive effects easily outlive the view, session, or request that created them, continuing to fire on stale state and leaking memory.

`reactive` makes structured ownership the default idiom through `rt.createRoot |scope| { ... }`. Effects created inside an active scope bind automatically to that scope; proxy `SelectorPattern` watchers and `state.resources` handles (`CancellationSource`, `Subscription`) attach via `scope.own(...)`; and nested `createRoot` blocks form a parent-child tree. Calling `scope.dispose()` tears down the entire subtree in strict LIFO order (`REACT-I11`) and advances every `SlotMap` generation (`REACT-I12`), guaranteeing that zero zombie callbacks can fire after disposal.

### 2.4 Atomic Domain Actions Without Manual Batching Boilerplate

When a domain method updates multiple fields — for example, `cart.add(count: 2, at: 30)` updating both `items` and `unitPrice`, or `profile.upgradeToWholesale()` updating both `tier` and `discountBps` — observers must never witness a torn state where one field has changed and the other has not.

Because Telos's `SelectorKind` grammar cleanly separates getters (`#_`), setters (`#_=(_)`), pure query methods (`#get... | #is... | #compute...`), and general methods (`#_(...)`), `ReactiveInterceptor<S>` automatically executes non-query methods inside `runtime.batch` (`REACT-I16`). On nominal classes, `@action` expresses the exact same transactional boundary declaratively. Developers write normal domain methods that maintain class invariants, and the reactive graph observes every method call as one atomic state transition.

### 2.5 Selector-Pattern Observation Over Stringly-Typed Events

In untyped reactive frameworks, watching broad categories of mutations requires stringly-typed event buses (`"cart:items:changed"`, `"meta:*"`) that drift out of sync with actual method and field names. In `reactive`, the **Telos selector grammar itself is the observation vocabulary**:

- `handle.watch(#items=(_), ...)` watches one exact setter.
- `handle.watch(#[...]=(_), ...)` watches every keyed subscript write of any arity.
- `handle.watch(#_=(_), ...)` watches every named property write on the object.
- `handle.watch(#save... | #delete..., ...)` watches whole method families.

Because `SelectorPattern` is a compiler-checked first-class value (`docs/spec/lang/dispatch/selectors.md`), watchers never rely on fragile string prefixes or reflection conventions.

---

## 3. Five Entry Points, One Unified Graph

A key ergonomic insight of `reactive` is that different parts of a real Telos codebase have genuinely different constraints. Rather than forcing every class into a single mold, `reactive` provides five interoperable entry points backed by **one** `ReactiveRuntime`:

| Scenario | Idiomatic Entry Point | Why This Mode Fits Best |
|---|---|---|
| Local UI state, counters, filter flags, library internals | `Signal<T>`, `Computed<T>`, `Effect` | Minimal ceremony, explicit `ReadSignal<T>`/`WriteSignal<T>` split, custom `EqPolicy<T>`. |
| Third-party or plain domain classes you cannot/should not annotate | `reactive<S, T>(of: obj, in: rt)` | Zero changes to `T`, exhaustive 5-way `SelectorKind` tracking, keyed subscript isolation, `SelectorPattern` watchers. |
| Single-object dot-syntax observation (`cart.watch(...)`) | `observable<S, T>(of: obj, in: rt)` | Uses compile-time `forward S to _target` carrier so `PROXY-TARGET-PROOF` holds cleanly while exposing `ObservableSurface`. |
| First-party domain models needing nominal identity (`x is User`) or nominal traits (`Eq`, `Hash`) | `@reactive`, `@computed`, `@action`, `@untracked` | ATTR001 `LayoutSlot` storage keeps nominal class identity intact with zero proxy wrapper indirection. |
| Pure stateless domain services (`TaxService`, `QuoteService`) | `signalize(of: svc)` / `liftPipeline(of: svc)` | `Proxy.transforming` lifts the entire protocol into reactive `ReadSignal` inputs/outputs without rewriting the service. |
| Crossing module, plugin, or presentation boundaries | `readonlyView(proxy)` | `Capability.attenuate` provides runtime-confined read-only tracking that cannot be downcast or bypassed. |

Because all five modes register `DepEdge`s inside the exact same `ReactiveRuntime` (`REACT-I23`), a single `Computed` can seamlessly read an explicit `Signal<String>`, an `@reactive` property on a nominal `UserProfile`, and a `readonlyView` of a `Proxy`-wrapped `Cart` — and receive a single glitch-free update when all three change inside one `batch`.

---

## 4. Boundary & Interoperability with `packages/state`

`reactive` is designed to **complement and build upon** `packages/state`, not duplicate or obsolete it:

- **`packages/state` owns explicit, single-slot access policies and deterministic state machines:** `Cell`, `OnceCell`, `LateInit`, `RefCell`, `ValidatedCell`, `GuardedCell`, `VersionedCell`, `TransactionalCell`, `HistoryCell`, `Store` (explicit reducer), `StateMachine`, `Lens`, `ScopedValue`, `ReentrancyGuard`, and resource primitives (`Disposable`, `CompositeDisposable`, `Subscription`, `CancellationSource`).
- **`packages/reactive` owns automatic dependency-tracking graphs, glitch-free propagation, proxy/transforming mediation, and ATTR001 reactive classes:** `ReactiveRuntime`, `Signal`, `Computed`, `EffectHandle`, `ReactiveScope`, `reactive`/`observable`/`readonlyView`, `signalize`/`liftPipeline`, and `@reactive`/`@computed`/`@action`/`@untracked`.

The two packages interoperate directly at the resource layer: `Signal`, `Computed`, `EffectHandle`, and `ReactiveScope` all implement `state.resources.Disposable`, `ReactiveHandle.watch` returns `state.observation.Subscription`, and `ReactiveScope.own(...)` manages any `state` resource alongside reactive effects in one unified teardown tree.
