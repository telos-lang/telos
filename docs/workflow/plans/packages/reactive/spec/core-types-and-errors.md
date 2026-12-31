# Core Types, Phantom Domains, Policies, and Errors

- **Owns:** Phantom-tagged generational node identities (`SignalId`, `ComputedId`, `EffectId`, `ScopeId`, `ProxyNodeId`), `SourceId`, `SubscriberId`, `Epoch`, `NodeState` lattice, `EqPolicy<T>`, `ReadSignal<T>` / `WriteSignal<T>` capability traits, runtime isolation identity (`RuntimeId`), and the `ReactiveError` diagnostic taxonomy (`REACT-I01`–`REACT-I04`, `REACT-I25`, `REACT-I28`).
- **Modules:** `reactive.core`, `reactive.error`
- **Related chapters:** [graph-and-propagation.md](graph-and-propagation.md), [proxy-interception.md](proxy-interception.md), [transforming-proxies.md](transforming-proxies.md).
- **Upstream contracts:** `packages/slotmap/src/slot-map.telos`, `packages/state/src/observation/signal.telos`, `packages/semver/src/errors.telos`, `examples/ecom/src/foundation.telos`.

---

## 1. Phantom-Tagged Generational Identities (`REACT-I01`)

Every internal graph arena in `ReactiveRuntime` is backed by a `SlotMap<Tag, Entry>` from `packages/slotmap`. Following the typed-domain pattern of `packages/slotmap/examples/typed-domains.telos` and `examples/ecom/src/foundation.telos`, each arena owns a distinct zero-sized `const data` phantom tag:

```telos
//! reactive/src/core/identity.telos

from slotmap import SlotKey
from universe.traits import Eq

/// Zero-sized phantom tags separating reactive graph arenas at compile time.
export const data SignalTag()
export const data ComputedTag()
export const data EffectTag()
export const data ScopeTag()
export const data ProxyNodeTag()

/// Statically distinct generational handles.
export type SignalId    = SlotKey<SignalTag>
export type ComputedId  = SlotKey<ComputedTag>
export type EffectId    = SlotKey<EffectTag>
export type ScopeId     = SlotKey<ScopeTag>
export type ProxyNodeId = SlotKey<ProxyNodeTag>
```

### 1.1 Closed Graph Edge References

Dependency edges and subscriber adjacency lists never store raw `Int` indices or erased `Any` pointers. They store closed algebraic sum types whose variants carry phantom-tagged `SlotKey`s:

```telos
/// Any node that can be read as an upstream dependency source.
export data SourceId {
  SourceSignal(_ id: SignalId)
  SourceComputed(_ id: ComputedId)
}

/// Any node that subscribes to upstream invalidations.
export data SubscriberId {
  SubComputed(_ id: ComputedId)
  SubEffect(_ id: EffectId)
}

impl Eq for SourceId {
  ==(_ other: Any) -> Bool {
    if not (other is SourceId) { return false }
    match (self, other) {
      (SourceId::SourceSignal(a), SourceId::SourceSignal(b)) =>
        a.index == b.index and a.generation == b.generation
      (SourceId::SourceComputed(a), SourceId::SourceComputed(b)) =>
        a.index == b.index and a.generation == b.generation
      _ => false
    }
  }
}

impl Eq for SubscriberId {
  ==(_ other: Any) -> Bool {
    if not (other is SubscriberId) { return false }
    match (self, other) {
      (SubscriberId::SubComputed(a), SubscriberId::SubComputed(b)) =>
        a.index == b.index and a.generation == b.generation
      (SubscriberId::SubEffect(a), SubscriberId::SubEffect(b)) =>
        a.index == b.index and a.generation == b.generation
      _ => false
    }
  }
}
```

### 1.2 Visibility & Unforgeability Rules

| Symbol | Visibility | Construction Authority | User Capability |
|---|---|---|---|
| `SignalTag` .. `ProxyNodeTag` | Public (`export`) | Public (`const data`) | Type-level phantom markers only |
| `SignalId` .. `ProxyNodeId` | Public (`export type`) | `slotmap` package only | Opaque inspectable handles; cannot be forged by user code |
| `SourceId` / `SubscriberId` | Public (`export data`) | Public given valid `SlotKey` | Graph inspection, cycle diagnostics, testing assertions |
| `RuntimeId` | Public (`export const data`) | `package`-private | Prevents accidental cross-runtime node mixing (`REACT-I25`) |

---

## 2. Logical Clock (`Epoch`) and Runtime Isolation (`REACT-I03`, `REACT-I25`)

Each `ReactiveRuntime` owns an independent monotonic logical clock `Epoch`. Because Telos `Int` values are arbitrary-precision / non-wrapping in `slotmap` conventions, `Epoch` never wraps around.

```telos
//! reactive/src/core/clock.telos

from universe.traits import Eq, PartialOrd
from universe.ordering import Ordering

/// Monotonic logical clock scoped to one ReactiveRuntime.
/// Package-private constructor prevents callers from forging epochs.
export const data Epoch package(_ value: Int)

impl Epoch {
  package const Self.zero -> Epoch = Epoch(0)
  package const next -> Epoch = Epoch(self.value + 1)
  const raw -> Int = self.value
}

impl Eq for Epoch {
  ==(_ other: Any) -> Bool =
    if other is Epoch then self.value == other.value else false
}

impl PartialOrd for Epoch {
  <=>(_ other: Epoch) -> Ordering = self.value <=> other.value
}

/// Unique identity for a ReactiveRuntime instance to enforce REACT-I25.
export const data RuntimeId package(_ raw: Int)

impl Eq for RuntimeId {
  ==(_ other: Any) -> Bool =
    if other is RuntimeId then self.raw == other.raw else false
}
```

### 2.1 Epoch Semantics

1. **Initial value:** A newly constructed `ReactiveRuntime` begins at `Epoch.zero` (`raw == 0`).
2. **Advancement rule:** `runtime._epoch` advances by `+1` **only** when a `Signal<T>.set` commits a non-equivalent value under `EqPolicy<T>` (`REACT-I04`). Reading signals, evaluating computeds, or writing equivalent values does **not** advance `runtime._epoch`.
3. **Computed `changedAt` rule:** When a `Computed<T>` recomputes and produces a value **not equivalent** to its previous cached value, it stamps `computed._changedAt = runtime._epoch`. If the recomputed value **is equivalent**, `computed._changedAt` remains unchanged (enabling early cutoff for all downstream `Check` subscribers).
4. **Runtime isolation (`REACT-I25`):** Every `Signal<T>`, `Computed<T>`, `EffectHandle`, and `ReactiveScope` retains a reference to its owning `ReactiveRuntime` (and `RuntimeId`). Reading a `Signal` owned by `rtA` inside a `Computed` owned by `rtB` does **not** record a `DepEdge` in `rtB` (or raises `ReactiveError::CrossRuntimeEdge` in strict mode — see §5).

---

## 3. Three-Color Node State Lattice (`NodeState`)

```telos
/// Three-state push-pull coloring for Computed and Effect nodes.
export data NodeState {
  /// Verified up-to-date against every recorded upstream DepEdge.
  Clean
  /// At least one transitive upstream dependency changed; requires lazy verification.
  Check
  /// A direct upstream dependency changed (or never evaluated); must recompute.
  Dirty
}

impl NodeState {
  const rank -> Int {
    match self {
      NodeState::Clean => 0
      NodeState::Check => 1
      NodeState::Dirty => 2
    }
  }

  /// Join in the Clean < Check < Dirty lattice.
  const merge(_ incoming: NodeState) -> NodeState {
    if incoming.rank > self.rank then incoming else self
  }
}
```

### 3.1 Normative Push Transition Table

During Phase 1 Push invalidation (`graph-and-propagation.md` §2.1), every visit to a subscriber node applies the following exact state machine:

| Current `node.state` | Incoming Mark | Next `node.state` | Recurse `Check` to Downstream? | Rationale |
|---|---|---|---|---|
| `Clean` | `Dirty` | `Dirty` | **Yes** | Direct dependent invalidated; transitive dependents may now be stale. |
| `Clean` | `Check` | `Check` | **Yes** | Transitive dependent possibly stale; propagate `Check` further. |
| `Check` | `Dirty` | `Dirty` | **No** | Already propagated `Check` downstream when entering `Check`; upgrading to `Dirty` only affects this node's own pull rule. |
| `Check` | `Check` | `Check` | **No** | Idempotent; downstream already marked. |
| `Dirty` | `Dirty` | `Dirty` | **No** | Already maximally dirty; downstream already marked. |
| `Dirty` | `Check` | `Dirty` | **No** | Severity never regresses during Push. |

*Notice the subtle optimization in row 3 (`Check -> Dirty` does **not** need to recurse `Check` downstream):* because transitioning `Clean -> Check` already guaranteed that every reachable downstream node is at least `Check`, upgrading a `Check` node to `Dirty` later in the same wave cannot make any downstream node strictly more dirty than `Check`. Every reachable edge in the affected subgraph is therefore traversed **at most once** per write wave!

---

## 4. Equality Suppression Policy (`EqPolicy<T>`) (`REACT-I04`, `REACT-I28`)

```telos
//! reactive/src/core/policy.telos

from universe.traits import Eq

/// Determines whether a candidate value is equivalent to the previously stored value.
export data EqPolicy<T> {
  /// Structural equality using `==`.
  Structural
  /// Reference/object identity using `===`.
  Identity
  /// Custom equivalence predicate; returns `true` to suppress propagation.
  Custom(_ same: (T, T) -> Bool)
  /// Always treats writes as changes (never suppresses propagation).
  AlwaysNotify
}

impl<T> EqPolicy<T> {
  isEquivalent(_ previous: T, _ next: T) -> Bool {
    match self {
      EqPolicy::Structural => previous == next
      EqPolicy::Identity => previous === next
      EqPolicy::Custom(same) => same.call(previous, next)
      EqPolicy::AlwaysNotify => false
    }
  }
}
```

### 4.1 Constructor Defaulting Matrix (`REACT-I28`)

| Constructor Form | Constraint | Default `EqPolicy<T>` | Use Case |
|---|---|---|---|
| `Signal.of(_ initial: T)` | `where T |= Eq` | `EqPolicy::Structural` | Standard value types (`Int`, `String`, `Money`, `Version`, `data` records) |
| `Signal.byIdentity(_ initial: T)` | None | `EqPolicy::Identity` | Reference classes, closures, capabilities without `Eq` |
| `Signal.withPolicy(_ initial: T, policy: EqPolicy<T>)` | None | Explicit `policy` | Custom comparators (e.g., epsilon float tolerance, field projection) or `AlwaysNotify` |
| Internal proxy version signals | `Int` | `EqPolicy::AlwaysNotify` | Target mutation already happened in-place; version counter always advances |

### 4.2 Purity Contract for `EqPolicy::Custom`

A custom comparator `same: (T, T) -> Bool` executes inside `untracked` (`REACT-I08`) and must be pure and side-effect-free. If `same` raises an exception during `Signal.set`, the old value remains in place and `Epoch` does not advance.

---

## 5. Capability-Separated Signal Traits (`REACT-I02`)

```telos
//! reactive/src/core/traits.telos

/// Covariant read-only reactive observation capability.
/// Carries zero mutation selectors; safe to expose across module boundaries.
export trait ReadSignal<T> {
  /// Reads the current value and records a DepEdge on the active TrackingFrame (if any).
  get() -> T

  /// Reads the current value without recording a DepEdge.
  /// Still verifies/recomputes a stale Computed so peek() never returns a glitchy value.
  peek() -> T
}

/// Write capability for source signals, intentionally decoupled from ReadSignal<T>.
export trait WriteSignal<T> {
  /// Replaces the stored value; propagates invalidation iff EqPolicy reports a change.
  set(_ next: T) -> Unit

  /// Reads the current value untracked via peek(), applies `transform`, and commits via set().
  update(_ transform: (T) -> T) -> Unit
}
```

### 5.1 Crucial Semantic Detail: `peek()` vs. `untracked(|| { get() })`

For both `Signal<T>` and `Computed<T>`, `peek()` is **guaranteed to return an up-to-date value** — it does not return a stale cached value on a `Dirty` or `Check` `Computed`. Instead, `peek()` runs `verify(runtime)` without pushing a `DepEdge` onto the caller's `TrackingFrame`. Thus `node.peek()` is semantically equivalent to `runtime.untracked(|| { node.get() })`, avoiding the common footgun where peeking a lazy derived value returns outdated data.

---

## 6. Error Taxonomy (`reactive.error`)

Following `packages/semver/src/errors.telos`, all reactive runtime failures are modeled as one closed algebraic sum type:

```telos
//! reactive/src/error/errors.telos

export data ReactiveError {
  /// Direct or indirect cyclic Computed evaluation; `path` lists node labels in order.
  CycleDetected(_ path: List<String>)
  /// Attempted to read or write a Signal, Computed, or Effect whose SlotMap slot was disposed.
  DisposedNode(_ label: String)
  /// Attempted to register an effect, cleanup, or child scope on a disposed ReactiveScope.
  DisposedScope(_ scopeId: Int)
  /// Attempted to mutate a Signal or reactive Proxy while evaluating a pure Computed.
  WriteInsideComputed(_ computedLabel: String)
  /// Effect flush exceeded `_maxFlushIterations` (non-terminating effect-writes-signal loop).
  EffectLoopLimitExceeded(_ limit: Int)
  /// Attempted to track or wire a node owned by a different ReactiveRuntime.
  CrossRuntimeEdge(_ expectedRuntime: Int, _ actualRuntime: Int)
  /// Proxy selector could not be mapped to a canonical getter/subscript dependency key.
  InvalidSelectorMapping(_ selector: String)
}
```

### 6.1 Error Recovery & State-Consistency Guarantee

Every variant of `ReactiveError` is raised **before** corrupting `ReactiveRuntime` state, or unwound cleanly through `try ... ensure` (`REACT-I08`):

| Variant | Trigger Site | Post-Exception Runtime State |
|---|---|---|
| `CycleDetected` | `Computed.verify` | `_evaluating` reset to `false`; `_trackingStack` restored; node remains `Dirty` for later safe reads once cycle breaks. |
| `DisposedNode` | `Signal.{get,peek,set}`, `Computed.{get,peek}` | No mutation; no edge recorded. |
| `DisposedScope` | `ReactiveScope.attachChild` / `Effect` creation | No leaked effect or orphaned `SlotMap` entry. |
| `WriteInsideComputed` | `ReactiveRuntime.assertWritable` | Write aborted before value commit; `Epoch` unchanged. |
| `EffectLoopLimitExceeded` | `ReactiveRuntime.flushEffects` | `_pendingEffects` cleared; `_flushing` reset to `false`; runtime remains usable. |
| `CrossRuntimeEdge` | `ReactiveRuntime.trackRead` | No cross-runtime `SlotKey` inserted; caller frame remains intact. |
| `InvalidSelectorMapping` | `ReactiveInterceptor.depKeyFor` | Target send aborted or unrecorded; `_actionDepth` unwound. |
