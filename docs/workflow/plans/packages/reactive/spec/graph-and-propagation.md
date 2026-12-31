# Reactive Graph, Propagation Algorithms, and Scope Ownership

- **Owns:** `ReactiveRuntime`, `Signal<T>`, `Computed<T>`, `EffectHandle`, `ReactiveScope`, 3-color push-pull propagation, early cutoff, dynamic branch pruning, cycle detection, `batch`, `untracked`, `onCleanup`, re-entrant effect wave flushing, and deterministic LIFO teardown (`REACT-I05`–`REACT-I12`, `REACT-I23`, `REACT-I26`, `REACT-I27`).
- **Modules:** `reactive.graph`, `reactive.scope`
- **Related chapters:** [core-types-and-errors.md](core-types-and-errors.md), [proxy-interception.md](proxy-interception.md), [transforming-proxies.md](transforming-proxies.md), [attributes.md](attributes.md).
- **Upstream contracts:** `packages/slotmap/src/slot-map.telos`, `packages/state/src/resources/disposable.telos`, `packages/state/src/resources/composite_disposable.telos`, `packages/telos-semantic/src/query/runtime.telos`.

---

## 1. Runtime State & Arena Architecture

A `ReactiveRuntime` is an isolated, self-contained reactive graph instance identified by a unique `RuntimeId` (`REACT-I25`). All graph nodes live in four phantom-tagged `SlotMap` arenas, and all dynamic execution context lives on three explicit stacks.

| Field | Type | Visibility | Normative Role |
|---|---|---|---|
| `_id` | `RuntimeId` | private | Unique runtime identifier for `REACT-I25` cross-runtime checks |
| `_epoch` | `Epoch` | `mut`, private | Monotonic logical clock (`Epoch.zero` initially; advances on committed source changes) |
| `_batchDepth` | `Int` | `mut`, private | Nesting depth of active `batch` / `@action` transactions (`>= 0`) |
| `_flushing` | `Bool` | `mut`, private | Reentrancy lock ensuring a single active effect-flush loop |
| `_maxFlushIterations` | `Int` | private (default `100`) | Wave ceiling guarding against non-terminating effect-writes-signal loops (`REACT-I27`) |
| `_signals` | `SlotMap<SignalTag, SignalEntry>` | private | Generational arena of source signals |
| `_computeds` | `SlotMap<ComputedTag, ComputedEntry>` | private | Generational arena of derived memoized computations |
| `_effects` | `SlotMap<EffectTag, EffectEntry>` | private | Generational arena of side-effecting observers |
| `_scopes` | `SlotMap<ScopeTag, ReactiveScope>` | private | Generational arena of hierarchical ownership scopes |
| `_trackingStack` | `List<TrackingFrame>` | private | Active dynamic dependency recording frames |
| `_scopeStack` | `List<ReactiveScope>` | private | Active lexical `createRoot` ownership stack |
| `_pendingEffects` | `List<EffectId>` | private | Queue of potentially dirty effects awaiting wave flush |

### 1.1 Internal Edge & Frame Structures

```telos
//! reactive/src/graph/internal.telos

from ..core import SourceId, SubscriberId, Epoch, NodeState

/// Recorded dependency edge pairing an upstream source with the exact Epoch
/// observed at the moment the dependency was read.
data DepEdge package(
  source: SourceId,
  observedAt: Epoch,
)

/// Active dynamic tracking frame pushed during Computed or Effect execution.
class TrackingFrame {
  package subscriber: SubscriberId
  package label: String
  package recordedDeps: List<DepEdge>
  package isPureComputed: Bool
  package activeEffectCleanups: Option<List<() -> Unit>>

  package init Self(
    subscriber: SubscriberId,
    label: String,
    isPureComputed: Bool,
    activeEffectCleanups: Option<List<() -> Unit>>,
  ) {
    self.subscriber = subscriber
    self.label = label
    self.recordedDeps = List<DepEdge>()
    self.isPureComputed = isPureComputed
    self.activeEffectCleanups = activeEffectCleanups
  }
}
```

### 1.2 Arena Entry Protocols (Type-Erased Storage, Typed Handles)

Because `SlotMap<Tag, Entry>` is homogeneous per arena, `ReactiveRuntime` stores entries behind package-private protocols `SignalEntry` and `ComputedEntry`, while the user-facing `Signal<T>` and `Computed<T>` handles hold both their phantom-tagged `SlotKey` and a direct typed reference to their backing slot (`SignalSlot<T>` / `ComputedSlot<T>`). This gives **zero downcasting** on `get()`/`set()` while still allowing the runtime's Push/Verify passes to traverse arbitrary heterogeneous DAGs generically.

```telos
protocol SignalEntry {
  label -> String
  changedAt -> Epoch
  addSubscriber(_ sub: SubscriberId) -> Unit
  removeSubscriber(_ sub: SubscriberId) -> Unit
  subscribersList -> List<SubscriberId>
}

protocol ComputedEntry {
  label -> String
  state -> NodeState
  state=(_ next: NodeState) -> Unit
  changedAt -> Epoch
  verify(_ runtime: ReactiveRuntime) -> Epoch
  addSubscriber(_ sub: SubscriberId) -> Unit
  removeSubscriber(_ sub: SubscriberId) -> Unit
  subscribersList -> List<SubscriberId>
  detachAllDeps(_ runtime: ReactiveRuntime) -> Unit
}
```

---

## 2. The Three-Color Push-Pull Propagation Algorithm

### 2.1 Phase 1: Push Invalidation (`REACT-I05`, `REACT-I10`)

Invoked by `Signal<T>.set(next)`:

1. **Liveness check (`REACT-I12`):** Verify `runtime._signals.containsKey(self._id)`; if `false`, raise `ReactiveError::DisposedNode(self._label)`.
2. **Purity check (`REACT-I10`):** Call `runtime.assertWritable()`. If `_trackingStack` is non-empty and the top frame has `isPureComputed == true`, raise `ReactiveError::WriteInsideComputed(top.label)`.
3. **Equality check (`REACT-I04`):** Evaluate `let equivalent = runtime.untracked(|| { slot.policy.isEquivalent(slot.value, next) })`.
   - Running the comparator inside `untracked` guarantees that a `Custom` comparator reading auxiliary signals never accidentally leaks dependencies into an outer caller's `TrackingFrame`.
   - If `equivalent == true`, return `Unit` immediately (zero epoch bump, zero push traversal, zero effect flush).
4. **Commit & Epoch advance (`REACT-I03`):**
   - `slot.value = next`
   - `runtime._epoch = runtime._epoch.next`
   - `slot.changedAt = runtime._epoch`
5. **Color propagation (`REACT-I05`):** For each `sub` in `slot.subscribersList`, invoke `runtime.markSubscriber(sub, incoming: NodeState::Dirty)`:

```telos
private markSubscriber(_ sub: SubscriberId, incoming: NodeState) -> Unit {
  match sub {
    SubscriberId::SubComputed(cid) => {
      match _computeds.get(cid) {
        Option::None => ()
        Option::Some(node) => {
          let wasClean = match node.state {
            NodeState::Clean => true
            _ => false
          }
          let merged = node.state.merge(incoming)
          node.state = merged
          // Only recurse downstream when transitioning out of Clean.
          // Check -> Dirty does NOT recurse because downstream is already >= Check.
          if wasClean {
            for downstream in node.subscribersList {
              self.markSubscriber(downstream, incoming: NodeState::Check)
            }
          }
        }
      }
    }
    SubscriberId::SubEffect(eid) => {
      match _effects.get(eid) {
        Option::None => ()
        Option::Some(eff) => {
          if not eff._disposed {
            eff._state = eff._state.merge(incoming)
            if not eff._queued {
              eff._queued = true
              _pendingEffects.append(eid)
            }
          }
        }
      }
    }
  }
}
```

6. **Conditional flush:** If `runtime._batchDepth == 0`, call `runtime.flushEffects()`.

**Termination & Complexity Proof:** Because `wasClean` becomes `false` on the very first visit to any `Computed` node in a push wave, each reachable `Computed` node's outgoing edges are traversed **at most once**, even in dense diamond lattices with exponentially many paths. Push time is strictly $O(|V_{\text{affected}}| + |E_{\text{affected}}|)$ with zero user closure calls.

---

### 2.2 Phase 2: Lazy Pull, Early Cutoff & Dynamic Branch Pruning (`REACT-I06`, `REACT-I09`, `REACT-I26`)

Invoked by `Computed<T>.get()`, `Computed<T>.peek()`, or upstream verification inside `anyDepChanged`:

```telos
package verify(_ runtime: ReactiveRuntime) -> Epoch {
  // 1. Cycle detection (REACT-I09)
  if _evaluating {
    let path = runtime.activeCyclePath(closing: _label)
    throw ReactiveError::CycleDetected(path)
  }

  // 2. O(1) Clean fast path
  match _state {
    NodeState::Clean => { return _changedAt }

    // 3. Lazy Check verification with early cutoff (REACT-I06)
    NodeState::Check => {
      if not runtime.anyDepChanged(_deps) {
        _state = NodeState::Clean
        return _changedAt
      }
      _state = NodeState::Dirty
    }

    NodeState::Dirty => ()
  }

  // 4. Dirty recomputation with dynamic branch pruning (REACT-I26)
  let selfSub = SubscriberId::SubComputed(_id)
  runtime.detachDeps(selfSub, _deps)
  _deps.clear()

  let frame = TrackingFrame(
    subscriber: selfSub,
    label: _label,
    isPureComputed: true,
    activeEffectCleanups: Option::None,
  )

  _evaluating = true
  runtime.pushFrame(frame)
  let nextValue = try {
    _compute.call()
  } ensure {
    runtime.popFrame()
    _evaluating = false
    runtime.attachDeps(selfSub, frame.recordedDeps)
    _deps.appendAll(frame.recordedDeps)
  }

  // 5. Equality cutoff check (REACT-I04)
  let changed = match _cached {
    Option::None => true
    Option::Some(prev) =>
      not runtime.untracked(|| { _policy.isEquivalent(prev, nextValue) })
  }

  if changed {
    _cached = Option::Some(nextValue)
    _changedAt = runtime.epoch
  }

  _state = NodeState::Clean
  _changedAt
}
```

#### Critical Subtleties of Phase 2

1. **Ordered edge verification prevents unnecessary work on short-circuited branches:** Suppose a `Computed` computes `if flag.get() then expensive.get() else 0`. Its `_deps` list records `[flag, expensive]` in evaluation order. When both `flag` and `expensive` change in a batch (`flag` flips to `false`), `anyDepChanged` checks `flag` **first**, sees `flag.changedAt != observedAt`, breaks immediately, and recomputes the `Computed` — which reads `flag` (`false`) and never even triggers `expensive.verify`!
2. **Exception preservation:** If `_compute.call()` throws an exception, `ensure` pops `frame`, resets `_evaluating = false`, and re-attaches whatever partial `recordedDeps` were read prior to the throw — while leaving `_state` as `NodeState::Dirty` (because `_state = NodeState::Clean` is after the `try`/`ensure`). Thus, fixing an upstream dependency and reading again cleanly recovers and retries the computation.
3. **Deduplication of recorded edges:** `attachDeps` deduplicates `(source, subscriber)` pairs so reading the same `Signal` five times inside one `Computed` registers at most one subscriber link on the source.

---

### 2.3 Phase 3: Wave-Based Effect Flush (`REACT-I07`, `REACT-I08`, `REACT-I27`)

```telos
package flushEffects() -> Unit {
  if _flushing or _pendingEffects.size == 0 { return }
  _flushing = true
  let mut iterations = 0

  try {
    while _pendingEffects.size > 0 {
      iterations = iterations + 1
      if iterations > _maxFlushIterations {
        for eid in _pendingEffects {
          if let Option::Some(eff) = _effects.get(eid) {
            eff._queued = false
          }
        }
        _pendingEffects.clear()
        throw ReactiveError::EffectLoopLimitExceeded(_maxFlushIterations)
      }

      // Snapshot current wave and clear queue so re-entrant writes enqueue into the next wave.
      let wave = List<EffectId>()
      wave.appendAll(_pendingEffects)
      _pendingEffects.clear()

      for eid in wave {
        self.runEffectIfNeeded(eid)
      }
    }
  } ensure {
    _flushing = false
  }
}
```

#### Effect Execution Rules

For each `eid` in `wave`:
1. Look up `eff = _effects.get(eid)`. If `Option::None` (disposed by an earlier effect in the same wave, `REACT-I12`) or `eff._disposed == true`, skip silently.
2. Reset `eff._queued = false`.
3. Check `eff._state`:
   - `Clean` → skip.
   - `Check` → call `anyDepChanged(eff._deps)`. If `false`, set `eff._state = Clean` and skip (**early cutoff suppresses the effect completely**).
   - `Dirty` (or `Check` with changed dep) → proceed to step 4.
4. Run `eff.runCleanups()` in reverse registration order.
5. Detach old `eff._deps` and clear `eff._deps`.
6. Push `TrackingFrame(subscriber: SubEffect(eid), label: eff._label, isPureComputed: false, activeEffectCleanups: Option::Some(eff._cleanups))`.
7. Execute `eff._run.call()` inside `try ... ensure`:
   - In `ensure`: pop frame, attach `frame.recordedDeps` (unless `eff._disposed` became `true` during its own run!), and set `eff._state = Clean`.
8. **Exception policy during flush:** If an effect throws, `ensure` restores `_trackingStack` and `_flushing = false`, and the exception propagates to the caller of the outermost write or `batch`. Already-committed signal values remain committed (matching `packages/state`'s `WatchCell` and `StateBatch` commit semantics).

---

## 3. Scoped Control Primitives (`batch`, `untracked`, `createRoot`, `onCleanup`)

| Primitive | Nesting Behavior | Unwind Guarantee (`REACT-I08`) | Interaction Rules |
|---|---|---|---|
| `batch<R>(_ body: () -> R) -> R` | Increments `_batchDepth`; only outermost exit (`0`) flushes effects. | `ensure` decrements `_batchDepth` and flushes on `0` even if `body` throws? **Normative rule:** if `body` throws, `_batchDepth` still decrements to `0`, and pending effects for already-committed writes **do not** run during abnormal unwind (cleared/left marked `Dirty` on `Computed`s so subsequent reads are still consistent, while effects do not mask the original exception). | Reads inside `batch` always see newly written values immediately (glitch-free pull). |
| `untracked<R>(_ body: () -> R) -> R` | Saves and clears `_trackingStack` (or pushes an opaque tracking barrier). | `ensure` restores the exact prior `_trackingStack`. | Does **not** lift `isPureComputed` write-prohibition if called inside a `Computed`? **Clarification:** `untracked` suspends dependency recording only; it does **not** disable `WriteInsideComputed` protection. |
| `createRoot<R>(_ body: (ReactiveScope) -> R) -> R` | Allocates a new `ReactiveScope`. If `_scopeStack` is non-empty, attaches the new scope as a child of the enclosing scope (`scope.attachChild`). | `ensure` pops `_scopeStack`. | Returning a value from `body` leaves the scope alive until the caller explicitly calls `scope.dispose()`. |
| `onCleanup(_ cleanup: () -> Unit) -> Unit` | Attaches `cleanup` to the innermost active `Effect` (runs before next re-run and on disposal); if no `Effect` is running, attaches to the innermost active `ReactiveScope` (runs on scope disposal). | No-op if neither an `Effect` nor a `ReactiveScope` is active (or raises in strict debug builds). | Cleanups execute in strict LIFO order. |

---

## 4. Structured Ownership & Generational Disposal (`ReactiveScope`, `REACT-I11`, `REACT-I12`)

```telos
//! reactive/src/scope/scope.telos

from state.resources import Disposable, CompositeDisposable
from ..core import ScopeId, RuntimeId
from ..error import ReactiveError

export class ReactiveScope {
  package _id: ScopeId
  package _runtimeId: RuntimeId
  mut _disposed: Bool
  _children: List<ReactiveScope>
  _cleanups: List<() -> Unit>
  _disposables: CompositeDisposable
  _onSelfDispose: () -> Unit

  package init Self.create(
    _ id: ScopeId,
    runtimeId: RuntimeId,
    onSelfDispose: () -> Unit,
  ) {
    _id = id
    _runtimeId = runtimeId
    _disposed = false
    _children = List<ReactiveScope>()
    _cleanups = List<() -> Unit>()
    _disposables = CompositeDisposable()
    _onSelfDispose = onSelfDispose
  }

  id -> ScopeId = _id

  /// Registers a cleanup callback executed in LIFO order when this scope disposes.
  /// If already disposed, raises ReactiveError::DisposedScope.
  onCleanup(_ cleanup: () -> Unit) -> Unit {
    if _disposed {
      throw ReactiveError::DisposedScope(_id.index)
    }
    _cleanups.append(cleanup)
  }

  /// Takes ownership of any `state.resources.Disposable` (EffectHandle, Subscription, etc.).
  own(_ resource: Disposable) -> Unit {
    if _disposed {
      resource.dispose()
      throw ReactiveError::DisposedScope(_id.index)
    }
    _disposables.add(resource)
  }

  package attachChild(_ child: ReactiveScope) -> Unit {
    if _disposed {
      child.dispose()
      throw ReactiveError::DisposedScope(_id.index)
    }
    _children.append(child)
  }
}

impl Disposable for ReactiveScope {
  isDisposed -> Bool = _disposed

  dispose() -> Unit {
    if _disposed { return }
    _disposed = true

    // 1. Dispose child scopes in reverse creation order (LIFO).
    let mut i = _children.size - 1
    while i >= 0 {
      _children[i].dispose()
      i = i - 1
    }
    _children.clear()

    // 2. Run scope-local cleanups in reverse registration order (LIFO).
    let mut j = _cleanups.size - 1
    while j >= 0 {
      _cleanups[j].call()
      j = j - 1
    }
    _cleanups.clear()

    // 3. Dispose attached Disposables (effects, proxy subscriptions, cancellation tokens).
    _disposables.dispose()

    // 4. Remove this scope from ReactiveRuntime._scopes (advances SlotMap generation).
    _onSelfDispose.call()
  }
}
```

### 4.1 Node Disposal Semantics

- **Disposing an `EffectHandle`:** Runs `eff.runCleanups()`, detaches `SubEffect(eid)` from all `eff._deps`, marks `eff._disposed = true`, and calls `runtime._effects.remove(eid)` (advancing the `SlotMap` generation).
- **Disposing a `Computed<T>`:** Detaches `SubComputed(cid)` from all upstream `_deps`, drops its cached value, and removes `cid` from `runtime._computeds`. Subsequent `.get()` or `.peek()` raises `ReactiveError::DisposedNode`.
- **Disposing a `Signal<T>`:** Clears its subscriber list and removes `sid` from `runtime._signals`. Subsequent `.get()`, `.peek()`, or `.set()` raises `ReactiveError::DisposedNode`.

---

## 5. Complete Public & Package-Private API Surface

### 5.1 `ReactiveRuntime`

| Member | Visibility | Signature |
|---|---|---|
| `init Self()` | Public | `() -> ReactiveRuntime` |
| `Self.withMaxFlushIterations(_ limit: Int)` | Public | `(Int) -> ReactiveRuntime` |
| `Self.current` | Public | `-> ReactiveRuntime` (ambient default runtime) |
| `id` | Public | `-> RuntimeId` |
| `epoch` | Public | `-> Epoch` |
| `batch` | Public | `<R>(_ body: () -> R) -> R` |
| `untracked` | Public | `<R>(_ body: () -> R) -> R` |
| `createRoot` | Public | `<R>(_ body: (ReactiveScope) -> R) -> R` |
| `onCleanup` | Public | `(_ cleanup: () -> Unit) -> Unit` |
| `activeScope` | Public | `-> Option<ReactiveScope>` |
| `trackRead` | `package` | `(_ source: SourceId, observedAt: Epoch, runtimeId: RuntimeId) -> Unit` |
| `assertWritable` | `package` | `() -> Unit` |
| `notifySourceChanged` | `package` | `(_ source: SourceId, subscribers: List<SubscriberId>) -> Unit` |
| `flushEffects` | `package` | `() -> Unit` |
| `anyDepChanged` | `package` | `(_ deps: List<DepEdge>) -> Bool` |
| `attachDeps` / `detachDeps` | `package` | `(_ sub: SubscriberId, _ deps: List<DepEdge>) -> Unit` |

### 5.2 `Signal<T>`, `Computed<T>`, and `EffectHandle`

| Type | Constructors | Public Members | Conforms To |
|---|---|---|---|
| `Signal<T>` | `Self.of(_ initial: T)` (`where T \|= Eq`), `Self.byIdentity(_ initial: T)`, `Self.inRuntime(_ rt: ReactiveRuntime, _ initial: T, policy: EqPolicy<T>, label: String)` | `id -> SignalId`, `get() -> T`, `peek() -> T`, `set(_ next: T) -> Unit`, `update(_ f: (T) -> T) -> Unit`, `asReadOnly -> ReadSignal<T>`, `dispose() -> Unit`, `isDisposed -> Bool` | `ReadSignal<T>`, `WriteSignal<T>`, `Disposable` |
| `Computed<T>` | `Self.of(_ compute: () -> T)` (`where T \|= Eq`), `Self.inRuntime(_ rt: ReactiveRuntime, label: String, policy: EqPolicy<T>, compute: () -> T)` | `id -> ComputedId`, `get() -> T`, `peek() -> T`, `dispose() -> Unit`, `isDisposed -> Bool` | `ReadSignal<T>`, `Disposable` |
| `EffectHandle` | `Self.create(_ run: () -> Unit)`, `Self.inRuntime(_ rt: ReactiveRuntime, scope: Option<ReactiveScope>, label: String, run: () -> Unit)` | `id -> EffectId`, `dispose() -> Unit`, `isDisposed -> Bool` | `Disposable` |

---

## 6. Complexity & Performance Guarantees

| Operation | Worst-Case Time | Allocation Profile |
|---|---|---|
| `Signal.get()` (untracked) | $O(1)$ | 0 heap allocations |
| `Signal.get()` (tracked) | $O(1)$ amortized | 1 `DepEdge` appended to active `TrackingFrame` |
| `Computed.get()` (`Clean`) | $O(1)$ | 0 heap allocations |
| `Computed.get()` (`Check`, early cutoff) | $O(\text{in-degree})$ | 0 user closure invocations |
| `Signal.set()` (equivalent value) | $O(1)$ | 0 push visits, 0 epoch advance |
| `Signal.set()` (Push phase) | $O(\|V_{\text{affected}}\| + \|E_{\text{affected}}\|)$ | Each affected edge visited at most once |
| `ReactiveScope.dispose()` | $O(\text{owned nodes + incident edges})$ | Slots returned to `SlotMap` intrusive freelist |
