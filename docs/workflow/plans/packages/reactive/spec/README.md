# Telos Reactive Package Specification (`reactive`)

- **Status:** Authoritative implementation specification (staged in `docs/workflow/plans/packages/reactive/spec/`; promotion target: `docs/spec/packages/reactive/` and `packages/reactive/`)
- **Scope:** Complete data model, semantic profile, 3-color push-pull propagation algorithms, public and package-private APIs, typed `Proxy<S>` interception routing, `Capability.attenuate` read-only confinement, `TransformSend` reactive lifting, ATTR001 attribute compilation, diagnostics, and conformance requirements for the `reactive` package.
- **Upstream language contracts:** `docs/spec/lang/dispatch/{proxies,interception,transformers,capabilities,forwarding,surfaces,selectors,authority,representation,worlds}.md`, `docs/workflow/plans/language/matching/spec/selectors-and-interception.md`, `packages/slotmap/`, `packages/state/`, `packages/attributes/`.

---

## 1. Core Principle

Reactivity in Telos is **one glitch-free push-pull dependency graph** exposed through five statically typed, interoperable surfaces — explicit atoms (`Signal`, `Computed`, `Effect`), transparent `Proxy<S>` mediation, higher-kinded `TransformSend` pipelines, `Capability.attenuate` read-only capabilities, and ATTR001 compile-time attributes (`@reactive`, `@computed`, `@action`, `@untracked`).

> **Foundational rule:** Every reactive read, write, derived computation, effect, proxy trap, transforming send, and attribute hook operates over canonical Telos semantic identities (`SlotKey<Tag>`, `Epoch`, `Selector`, `SelectorPattern`, `Protocol`, `LayoutSlot`). No public operation relies on string-keyed duck typing, unchecked storage access, forged capability authority, or unobserved glitch states.

Every layer of `reactive` — core arenas, propagation engine, proxy interceptor, transforming lift, and attribute lowering — shares one `ReactiveRuntime` and obeys one invariant set without parallel tracking stacks or duplicate dependency graphs.

---

## 2. Specification Chapters & Semantic Ownership

| Chapter | File | Normative Ownership |
|---|---|---|
| **Index & Invariants** | [README.md](README.md) | Suite authority, 16-axis semantic profile, settled package decisions, invariant registry (`REACT-I01`–`REACT-I28`), promotion map |
| **Core Types & Errors** | [core-types-and-errors.md](core-types-and-errors.md) | Phantom-tagged `SlotKey` domains, `SourceId`/`SubscriberId`, `Epoch`, `NodeState` transition lattice, `EqPolicy<T>`, `ReadSignal<T>`/`WriteSignal<T>` capability traits, `ReactiveError` diagnostic taxonomy |
| **Graph & Propagation** | [graph-and-propagation.md](graph-and-propagation.md) | `ReactiveRuntime` arenas, 3-color push-pull DAG algorithm, early cutoff, dynamic branch pruning, tracking stack & `try`/`ensure` unwind, cycle detection, `batch`, `untracked`, `onCleanup`, `ReactiveScope` LIFO ownership |
| **Proxy Interception & Attenuation** | [proxy-interception.md](proxy-interception.md) | `ReactiveInterceptor<S>`, `PROXY-TARGET-PROOF` compliance, 5-way `SelectorKind` partition, `(Selector, Key)` dependency normalization, `ObservableCarrier`, zero-allocation hot-path rules, `ReadOnlySurface<S>` via `Capability.attenuate` |
| **Transforming Proxies** | [transforming-proxies.md](transforming-proxies.md) | `Signalized<S>` (`XFORM-ADMISSION-TRIVIAL`), `ReactivePipeline<S>` (`XFORM-ADMISSION-PREMISE`), `LowerArguments<ReadSignal>`, deferred lowering, continuation capture |
| **ATTR001 Attributes** | [attributes.md](attributes.md) | `@reactive`, `@computed`, `@action`, `@untracked` via `LayoutDerive` / `ImplementationDerive`, nominal identity preservation, attribute stacking |
| **Verification & Conformance** | [verification-and-conformance.md](verification-and-conformance.md) | Conformance matrix, `hypothesis` property-based invariants, negative compile-time suite, benchmark methodology |

Each rule has one normative owner in the table above; other chapters cross-reference it rather than redefining it.

---

## 3. Summary of Settled Package Decisions

1. **Unified single-graph architecture:** Explicit `Signal`/`Computed`/`Effect`, `Proxy<S>` wrappers, `TransformSend` pipelines, `Capability.attenuate` views, and `@reactive`/`@computed`/`@action` nominal classes all register `DepEdge`s inside the same `ReactiveRuntime`. Cross-mode diamonds are glitch-free by construction.
2. **Generational `SlotMap` storage:** All graph nodes (`SignalEntry`, `ComputedEntry`, `EffectEntry`, `ReactiveScope`, `ProxyNode`) live in phantom-tagged `SlotMap<Tag, Entry>` arenas from `packages/slotmap`. Disposed handles fail closed via generation mismatch rather than risking ABA aliasing or dangling references.
3. **Three-color push-pull propagation (`Clean | Check | Dirty`):** Writes push color marks and advance a monotonic `Epoch` without executing user code. Reads lazily verify upstream epochs in original read order and short-circuit on equality cutoff (`EqPolicy<T>`). Effects flush topologically once on outermost transaction exit.
4. **Strict `PROXY-TARGET-PROOF` compliance:** `reactive<S, T>(of: target)` returns `(S, ReactiveHandle<S>)` so `T <: S` holds directly for any plain class `T` without selector collisions. Augmented dot-syntax `S::Merge<ObservableSurface>` is provided separately via a compile-time `forward S to _target` carrier (`observable(of: target)`).
5. **Exhaustive 5-way `SelectorKind` routing:** `ReactiveInterceptor<S>` routes over `{ #_, #_=(_), #_(...), #[...], #[...]=(_) }` (excluding reserved `Any` root selectors per `ROOT-PROXY-LOCAL`), guaranteeing exhaustive interception for any generic protocol `S`.
6. **Runtime-confined read-only views:** `readonlyView<S>` uses `Capability.attenuate` over `S::Omit<SelectorPattern.setters>::Omit<SelectorPattern.subscriptSetters>::Closed`, enforcing read-only confinement against static sends, `Dynamic`/`Message` sends, reflection, and `final` setters (`CAP-DYNAMIC-CONFINED`, `CAP-NO-RECOVER`, `CAP-FINAL-NO-HOLE`).
7. **Higher-kinded reactive lifting:** `Signalized<S> = TransformedSurface<S, Same, ReadSignal>` is admitted unconditionally (`XFORM-ADMISSION-TRIVIAL`), while `ReactivePipeline<S> = TransformedSurface<S, ReadSignal, ReadSignal>` carries an explicit `where ReactivePipeline<S> |= Protocol` admission premise (`XFORM-ADMISSION-PREMISE`) and lowers argument slots lazily inside the `Computed` tracking frame.
8. **Deterministic explicit ownership:** `ReactiveScope` integrates `state.resources.Disposable` and `CompositeDisposable` for idempotent LIFO teardown of child scopes, effects, cleanups, and proxy watchers; the package never relies on GC finalizers.
9. **Pure computeds & decoupled equality:** Mutating reactive state inside a `Computed` raises `ReactiveError::WriteInsideComputed`. Equality suppression is decoupled from `Eq` via `EqPolicy<T>` (`Structural`, `Identity`, `Custom`, `AlwaysNotify`).

---

## 4. 16-Axis Semantic Profile

| Axis | Normative Rule |
|---|---|
| **Values** | `Signal<T>` and `Computed<T>` hold arbitrary Telos values `T` (data, classes, closures, capabilities). Value replacement is shallow; nested mutable objects require explicit reactivity (proxy, attribute, or nested signal). |
| **Identity** | Graph nodes are identified by phantom-tagged generational `SlotKey<Tag>` handles. Proxy identity follows `PROXY-IDENTITY` (`proxy === target` is `false`); nominal attribute classes preserve `obj is T`. |
| **Typing** | Read and write capabilities are separated (`ReadSignal<T>` vs. `WriteSignal<T>`). Cross-domain `SlotKey` use, `Dynamic` proxy targets, unattenuated writes, and incoherent `ReactivePipeline<S>` overloads are compile errors. |
| **Evaluation** | `Computed<T>` is strictly lazy: evaluators run only on demand when `Dirty` (or `Check` with a verified upstream epoch change). `Effect` runs eagerly on creation and on outermost transaction exit. |
| **Tracking** | Dynamic dependency tracking uses an explicit `TrackingFrame` stack. Old dependencies are detached and replaced on every re-evaluation (automatic dynamic branch pruning). |
| **Store** | All graph mutations occur inside `ReactiveRuntime`'s `SlotMap` arenas and stacks. Pure `Computed` frames prohibit reactive writes (`REACT-I10`). |
| **Dispatch** | Proxy interception uses typed `Invocation<S, Site, Arm>` and `Transformation<S, FA, FR, Site, ExposedArm>`. Reserved `Any` selectors stay proxy-local (`ROOT-PROXY-LOCAL`). |
| **Authority** | `readonlyView<S>` enforces runtime authority confinement via `Capability.attenuate`. `Proceed` uses creator authority only for its hidden target (`AUTH-PROCEED-HIDDEN-TARGET`). |
| **Control** | Abrupt control (`throw`, `return`, fiber abort) inside `batch`, `untracked`, `createRoot`, `Computed`, or `Effect` unwinds every runtime stack via `try ... ensure` (`REACT-I08`). |
| **Effects** | Side effects are isolated to `Effect`, `SelectorPattern` watchers, and explicit actions. Effects run at most once per outermost batch/action (`REACT-I07`). |
| **Ownership** | Lifetimes are managed by explicit `ReactiveScope` trees implementing `state.resources.Disposable`. Teardown is idempotent and strictly LIFO (`REACT-I11`). |
| **Modules** | Public APIs export opaque typed wrappers (`Signal<T>`, `Computed<T>`, `ReactiveHandle<S>`, `ReactiveScope`). Arena mutation and `Epoch` construction are `package`-private. |
| **Fibers** | `ReactiveRuntime` is cooperative-fiber safe under `try ... ensure` without shared-memory locking. Suspending a fiber mid-`Computed` is unsupported and diagnosed by convention (see `design/architecture-decisions.md` ADR-08). |
| **Performance** | Untracked `Signal.get()`, `Clean` `Computed.get()`, and untracked proxy getter reads execute in $O(1)$ with zero heap allocations (`INT-NONESCAPE-VIRTUAL`, `INT-MESSAGE-LAZY`). |
| **Diagnostics** | All contract violations raise structured `ReactiveError` sum variants with human-readable paths/labels; no silent corruption or stale-slot aliasing. |
| **Verification** | Every invariant `REACT-I01`–`REACT-I28` has discriminating unit, `hypothesis` property-based, and negative compile-time fixtures in `pkg/tests/`. |

---

## 5. Normative Invariant Registry

| ID | Invariant | Owning Chapter |
|---|---|---|
| `REACT-I01` | Node handles carry distinct phantom `SlotKey<Tag>` domains (`SignalTag`, `ComputedTag`, `EffectTag`, `ScopeTag`, `ProxyNodeTag`); cross-domain key use is a compile error. | [core-types-and-errors.md](core-types-and-errors.md) |
| `REACT-I02` | `ReadSignal<T>` exposes read/peek authority only and never carries a write selector; `WriteSignal<T>` carries mutation authority separately. | [core-types-and-errors.md](core-types-and-errors.md) |
| `REACT-I03` | `Epoch` is strictly monotonic per `ReactiveRuntime`; its constructor is `package`-private, and it advances on committed source changes without wrapping or regressing. | [core-types-and-errors.md](core-types-and-errors.md) |
| `REACT-I04` | `EqPolicy<T>` is evaluated before advancing a node's `changedAt` epoch; equivalent writes suppress downstream invalidation without firing effects. | [core-types-and-errors.md](core-types-and-errors.md) |
| `REACT-I05` | Push invalidation marks direct dependents `Dirty` and transitive dependents `Check` under the `Clean < Check < Dirty` lattice without invoking any user closure. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I06` | Pull verification of a `Check` node inspects recorded upstream `(SourceId, observedAt)` edges in original read order and flips back to `Clean` without recomputing if all upstream epochs match (early cutoff). | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I07` | In any finite DAG, an `Effect` executes at most once per outermost `batch` or `@action` and never observes a mixed-epoch diamond state (glitch-freedom). | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I08` | Every tracking frame push, `untracked` pause, `batch` depth increment, flush lock, and `createRoot` scope entry is paired with `try ... ensure` unwind cleanup. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I09` | Direct or indirect cyclic evaluation of a `Computed` raises `ReactiveError::CycleDetected` with the active node chain and leaves the graph state consistent. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I10` | Mutating a signal or proxy setter while a pure `Computed` frame is innermost raises `ReactiveError::WriteInsideComputed`. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I11` | Disposing a `ReactiveScope` is idempotent and runs teardown in strict LIFO order: child scopes, scope cleanups, then attached `Disposable` resources. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I12` | Disposing any node advances its `SlotMap` generation; subsequent accesses through stale handles fail closed with `ReactiveError::DisposedNode` (or skip silently in flush queues) without aliasing reused slots. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I13` | `reactive<S, T>(of: target)` requires `S |= Protocol` and `T <: S` under the creator's viewer (`PROXY-TARGET-PROOF`); `Dynamic` targets are rejected at compile time. | [proxy-interception.md](proxy-interception.md) |
| `REACT-I14` | `ReactiveInterceptor<S>` exhaustively partitions all non-reserved sends via `{ #_, #_=(_), #_(...), #[...], #[...]=(_) }`; reserved `Any` selectors stay proxy-local (`ROOT-PROXY-LOCAL`). | [proxy-interception.md](proxy-interception.md) |
| `REACT-I15` | Setter writes `#name=(_)` invalidate the matching getter key `#name`; subscript writes `#[k1, ..., kn]=(_)` strip the trailing assigned value and invalidate only the matching index tuple `(k1, ..., kn)`. | [proxy-interception.md](proxy-interception.md) |
| `REACT-I16` | Non-query methods intercepted by `ReactiveInterceptor<S>` execute inside an automatic `batch` transaction, coalescing all inner mutations into one graph flush and one watcher flush. | [proxy-interception.md](proxy-interception.md) |
| `REACT-I17` | The hot read/write interception path never evaluates `invocation.message` and never escapes `invocation` or `invocation.continuation` (`INT-NONESCAPE-VIRTUAL`, `INT-MESSAGE-LAZY`). | [proxy-interception.md](proxy-interception.md) |
| `REACT-I18` | `readonlyView<S>` returns `ReadOnlySurface<S>` via `Capability.attenuate`, confining writes against static sends, `Dynamic`/`Message` sends, reflection, and `final` setters (`CAP-DYNAMIC-CONFINED`, `CAP-NO-RECOVER`, `CAP-FINAL-NO-HOLE`). | [proxy-interception.md](proxy-interception.md) |
| `REACT-I19` | `observable<S, T>` discharges `PROXY-TARGET-PROOF` for `S::Merge<ObservableSurface>` via a compile-time `forward S to _target` carrier without forging conformances. | [proxy-interception.md](proxy-interception.md) |
| `REACT-I20` | `Signalized<S> = TransformedSurface<S, Same, ReadSignal>` is admitted unconditionally for every valid `S` (`XFORM-ADMISSION-TRIVIAL`). | [transforming-proxies.md](transforming-proxies.md) |
| `REACT-I21` | `ReactivePipeline<S> = TransformedSurface<S, ReadSignal, ReadSignal>` lowers argument slots via `LowerArguments<ReadSignal>` lazily inside the `Computed` tracking frame and requires `ReactivePipeline<S> |= Protocol` (`XFORM-ADMISSION-PREMISE`). | [transforming-proxies.md](transforming-proxies.md) |
| `REACT-I22` | `@reactive`, `@computed`, and `@action` preserve nominal class identity (`x is T`), nominal trait conformances, and per-receiver `LayoutSlot` isolation. | [attributes.md](attributes.md) |
| `REACT-I23` | Cross-mode dependency edges (Explicit ↔ Proxy ↔ Transforming ↔ Attribute ↔ Attenuated) resolve through the same `ReactiveRuntime` with identical glitch-freedom and early-cutoff guarantees. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I24` | All positive, negative, property-based (`hypothesis`), and benchmark invariants are verified with deterministic seeds and zero unchecked escape hatches. | [verification-and-conformance.md](verification-and-conformance.md) |
| `REACT-I25` | `ReactiveRuntime` instances are completely isolated: nodes created in `rtA` never advance `rtB._epoch` and never leak `SlotKey`s across runtimes. | [core-types-and-errors.md](core-types-and-errors.md) |
| `REACT-I26` | Dynamic branch pruning detaches all previously recorded upstream edges on every `Computed` or `Effect` re-evaluation; unread conditional branches hold zero live subscriptions. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I27` | Re-entrant writes inside an `Effect` are queued for subsequent flush waves and bounded by `_maxFlushIterations`, raising `ReactiveError::EffectLoopLimitExceeded` on non-terminating cycles. | [graph-and-propagation.md](graph-and-propagation.md) |
| `REACT-I28` | `Signal<T>` and `Computed<T>` never require `T |= Eq` globally; unconstrained constructors default to `EqPolicy::Identity` while `T |= Eq` constructors default to `EqPolicy::Structural`. | [core-types-and-errors.md](core-types-and-errors.md) |

---

## 6. Promotion Map (When Promoting to `packages/reactive/` and `docs/spec/packages/`)

| Artifact | Staging Path | Promotion Target |
|---|---|---|
| Authoritative Specs | `docs/workflow/plans/packages/reactive/spec/**` | `docs/spec/packages/reactive/**` |
| Design Rationale & ADRs | `docs/workflow/plans/packages/reactive/design/**` | `packages/reactive/DESIGN.md` (and `docs/design/` if retained) |
| Package Source, Tests, Examples, Bench | `docs/workflow/plans/packages/reactive/pkg/**` | `packages/reactive/**` |
| Workspace Registration | `Archon.toml` / workspace manifest | Register `packages/reactive` in root workspace & CI test matrix |
