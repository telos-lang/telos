# Architectural Decision Records & Design Compendium (`reactive`)

This document is the complete ADR compendium for `reactive`, consolidating cross-cutting architectural choices and trade-offs alongside the focused deep-dives in [propagation-and-ownership.md](propagation-and-ownership.md) and [proxy-and-capability-design.md](proxy-and-capability-design.md).

---

## Summary Index of ADRs

| ADR | Topic | Decision | Detailed Reference |
|---|---|---|---|
| **ADR-01** | Propagation Algorithm | 3-color push-pull (`Clean < Check < Dirty` + monotonic `Epoch`) | [propagation-and-ownership.md](propagation-and-ownership.md) §1 |
| **ADR-02** | Graph Storage | Generational `SlotMap<Tag, Entry>` arenas with phantom tags | [propagation-and-ownership.md](propagation-and-ownership.md) §2 |
| **ADR-03** | `PROXY-TARGET-PROOF` Compliance | Primary `reactive` (`(S, ReactiveHandle<S>)`) + `forward`-backed `observable` | [proxy-and-capability-design.md](proxy-and-capability-design.md) §2 |
| **ADR-04** | Shallow vs. Deep Proxying | Shallow-by-default; explicit nested composition via `@reactive` or nested proxies | [proxy-and-capability-design.md](proxy-and-capability-design.md) §3 |
| **ADR-05** | Read-Only Views | Runtime confinement via `Capability.attenuate` (`readonlyView` + `readonlyViewAs`) | [proxy-and-capability-design.md](proxy-and-capability-design.md) §4 |
| **ADR-06** | Dual-Mode Object Reactivity | Unify `Proxy<S>` and ATTR001 `@reactive`/`@computed`/`@action` on one `ReactiveRuntime` | §1 below |
| **ADR-07** | Transforming Proxy Lifting | Expose both `Signalized<S>` (`XFORM-ADMISSION-TRIVIAL`) and `ReactivePipeline<S>` (`XFORM-ADMISSION-PREMISE`) | §2 below |
| **ADR-08** | Equality Suppression | Explicit `EqPolicy<T>` (`Structural \| Identity \| Custom \| AlwaysNotify`) instead of universal `T \|= Eq` | §3 below |
| **ADR-09** | Cooperative Fibers & Reentrancy | Single-runtime cooperative-fiber safety with `try ... ensure`, wave-locked effect flushing, synchronous `Computed` | [propagation-and-ownership.md](propagation-and-ownership.md) §4 |
| **ADR-10** | Post-M5 Extensibility | Async `Resource<T, E>`, fiber-local tracking, multi-runtime attributes, and devtools graph inspection | §4 below |

---

## 1. ADR-06: Dual-Mode Object Reactivity (`Proxy<S>` vs. ATTR001 Attributes)

### The Tension
Under Telos's ratified proxy semantics (`docs/spec/lang/dispatch/proxies.md`), a generated `Proxy<S>` is a structural capability, never an instance of nominal class `T` (`PROXY-NOT-TARGET-NOMINAL`), and does not inherit `T`'s nominal trait conformances (`Eq`, `Hash`, `PartialOrd`). That invariant is vital for capability soundness, but it creates a real ergonomic friction for first-party domain models that need `order is Order` type tests, nominal trait bounds, or minimal dispatch overhead.

### Options Considered
1. **Proxy-only:** Force every reactive object to be a structural `Proxy<S>`. Simple API surface, but breaks nominal `is` checks and trait conformances across domain code.
2. **Attribute-only:** Require `@reactive`/`@computed`/`@action` on every reactive class. Preserves nominal identity, but makes third-party classes, standard library collections, and dynamic `SelectorPattern` watching impossible.
3. **Unified Dual-Mode (Chosen):** Provide both `reactive.proxy` and `reactive.attr`, backed by the **exact same `ReactiveRuntime`** (`REACT-I23`).

### Why Dual-Mode Wins
Rather than fighting Telos's nominal/structural boundary, dual-mode reactivity **embraces** it:
- When you own the class and need nominal identity (`x is UserProfile`), nominal trait conformances, or zero proxy wrapper allocation, annotate properties with `@reactive` and getters with `@computed`.
- When you do not own the class, need keyed subscript tracking across arbitrary containers, want `SelectorPattern` mutation auditing, or need `Capability.attenuate` read-only views, wrap the instance in `reactive<S, T>(of: target)`.
- Because both register `DepEdge`s inside the same `ReactiveRuntime`, developers never face a "two-world" impedance mismatch when combining them in a single `Computed` or `batch`.

---

## 2. ADR-07: Higher-Kinded Transforming Proxies (`Signalized<S>` and `ReactivePipeline<S>`)

### The Opportunity
In almost every other language, connecting a pure, stateless business service (such as `QuoteService` or `TaxService` in `examples/ecom`) to a reactive UI or computation graph requires writing repetitive boilerplate adapter wrappers:

```telos
// Boilerplate without TransformSend:
let taxSignal = Computed.of(|| {
  taxService.computeTax(discounted.get(), region: region.get())
})
```

For a service with 15 methods, teams end up maintaining a parallel `ReactiveTaxService` wrapper class that drifts out of sync whenever a method signature or label changes.

Telos's `TransformSend<S, FA, FR>` + `LowerArguments<FA>` (`docs/spec/lang/dispatch/transformers.md`) eliminates that entire boilerplate class: `liftPipeline<TaxService, SimpleTaxService>(of: SimpleTaxService())` synthesizes a statically typed `ReactivePipeline<TaxService>` where every method accepts `ReadSignal` arguments and returns a live `ReadSignal` result, with every label and generic binder preserved by construction.

### Handling `XFORM-ADMISSION-PREMISE` Honestly
We considered hiding `ReactivePipeline<S>` behind a restricted subset or exposing only `Signalized<S>` (which is unconditionally admitted by `XFORM-ADMISSION-TRIVIAL`). We chose to expose **both** with crystal-clear boundaries:
- **`Signalized<S>`** works on *every* protocol `S` with zero extra `where` bounds — ideal for lifting reactive objects (`signalize(of: reactiveCart)`) into fine-grained `ReadSignal` handles.
- **`ReactivePipeline<S>`** carries `where ReactivePipeline<S> |= Protocol` explicitly so the compiler catches overloaded protocols whose arms would collide under covariant `ReadSignal` lifting (`XFORM-ADMITTED`) at compile time rather than failing dynamically.

---

## 3. ADR-08: Explicit `EqPolicy<T>` vs. Mandatory `T |= Eq`

### Options Considered
1. **Require `T |= Eq` on `Signal<T>` and `Computed<T>`:** Guarantees structural early cutoff everywhere, but makes it impossible to store closures, `Proxy` capabilities, `Subscription`s, or non-`Eq` classes in a `Signal`.
2. **Never suppress equal writes:** Simplest implementation, but destroys early cutoff in deep reactive chains (e.g., `isFree = total == 0` firing downstream effects on every non-zero price change).
3. **Algebraic `EqPolicy<T>` with smart defaults (Chosen):**
   - `Signal.of(_ initial: T) where T |= Eq` defaults to `EqPolicy::Structural`.
   - `Signal.byIdentity(_ initial: T)` (unconstrained) defaults to `EqPolicy::Identity`.
   - `EqPolicy::Custom(same)` supports epsilon float comparisons or key-field comparisons.
   - `EqPolicy::AlwaysNotify` supports event pulses and internal proxy version counters.

This gives 95% of call sites automatic structural early cutoff with zero ceremony while keeping `Signal<T>` and `Computed<T>` universally polymorphic over all Telos types (`REACT-I28`).

---

## 4. ADR-10: Post-M5 Extensibility Roadmap

To keep M1–M5 focused, verifiable, and rock-solid, four valuable higher-level features are deliberately deferred beyond M5 while ensuring our M1–M4 core abstractions accommodate them cleanly without breaking changes:

1. **Async `Resource<T, E>`:** A reactive async primitive built directly on top of `Signal<ResourceState<T, E>>` (`Idle | Loading | Ready(T) | Failed(E)`), `Effect`, and `state.resources.CancellationSource` (automatically cancelling stale in-flight fetches when upstream input signals change).
2. **Fiber-Local Tracking Contexts:** Once Telos exposes first-class fiber-local storage in `universe`, `ReactiveRuntime._trackingStack` can be keyed per-fiber so independent fibers sharing one runtime can evaluate `Computed`s concurrently without cross-attributing dependencies.
3. **Parameterized Runtime Routing for Attributes:** Extending `@reactive` / `@computed` with an optional runtime-provider hook (e.g., `@reactive(via: #runtime)`) for nominal classes that need to participate in isolated non-default `ReactiveRuntime` instances (such as parallel test harnesses).
4. **Graph Inspection & Devtools Snapshots:** Because all nodes live in `SlotMap` arenas with human-readable labels and `Epoch` stamps, exporting a read-only diagnostic snapshot (`runtime.snapshotGraph()`) for CLI/LSP debugging can be layered on with zero changes to core propagation.
