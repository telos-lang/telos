# Design Notes: Propagation Engine, Arenas, and Ownership

This document discusses the algorithmic and systems-level choices behind `reactive.graph` and `reactive.scope` ([../spec/graph-and-propagation.md](../spec/graph-and-propagation.md)), explaining why each alternative was chosen or rejected in the context of Telos's runtime and standard library.

---

## 1. Choosing the Propagation Algorithm

Every fine-grained reactive library faces a fundamental tension among four goals:
1. **Glitch-freedom:** No observer should ever observe an inconsistent intermediate state in a diamond dependency graph ($A \to B$, $A \to C$, $(B, C) \to D$).
2. **Laziness:** Derived values (`Computed`) that nobody reads should never waste CPU recomputing.
3. **Early cutoff:** If an upstream `Computed` recomputes to a value equivalent to its previous output (e.g., `isFree: total == 0` stays `false` when `total` changes from `10` to `20`), downstream derivations and effects should not re-run.
4. **$O(1)$ clean reads:** Reading an unchanged `Computed` inside a hot render or query loop must not walk the ancestor graph.

### Why Eager Push Falls Short
Classic observer / Rx-style push systems notify subscribers immediately upon every write. In a diamond graph, mutating `A` notifies `B`, which notifies `D` (reading stale `C` — a glitch), and then notifies `C`, which notifies `D` a second time. Fixing eager push requires maintaining dynamic topological heights or Kahn-style priority queues on every write, and even then eager push still recomputes unread `Computed` nodes unless complicated reference-counted activation/deactivation protocols are bolted on.

### Why Pure Pull Falls Short
Salsa-style pure-pull memoization (similar to `packages/telos-semantic/src/query/runtime.telos`) solves glitches and laziness effortlessly by bumping a single global revision on write and verifying dependencies on read. That model is ideal for a compiler where reads are coarse-grained queries (e.g., "typecheck module M") and writes are whole-file edits. In an interactive or event-driven reactive application, however, thousands of fine-grained reads happen between writes; walking ancestor edges on every `Clean` read after an unrelated signal changed elsewhere in the app adds avoidable latency.

### Why Three-Color Push-Pull Wins for Telos
The three-color push-pull model (`Clean < Check < Dirty`, popularized in modern form by Reactively and Alien-Signals) hits all four goals simultaneously:
- Writes perform a pure, user-code-free color push (`Dirty` to direct subscribers, `Check` to transitive subscribers). Because `Check -> Dirty` does not recurse downstream, every affected edge is visited at most once.
- Unread `Dirty` or `Check` subgraphs sit idle at zero execution cost until someone actually reads them.
- `Clean` reads return in $O(1)$ with zero traversal and zero allocations.
- `Check` reads walk their recorded `(SourceId, observedAt)` edges in original read order and flip back to `Clean` without executing their compute closure whenever upstream epochs are unchanged (early cutoff).

---

## 2. Why Generational `SlotMap` Arenas Beat Direct Reference Graphs

In a garbage-collected language like Telos, it is tempting to build the reactive graph out of direct object references (`Signal` holds `List<Computed | Effect>`, `Computed` holds `List<Signal | Computed>`). We deliberately rejected direct reference graphs in favor of `packages/slotmap` arenas (`SlotMap<SignalTag, ...>`, `SlotMap<ComputedTag, ...>`, `SlotMap<EffectTag, ...>`, `SlotMap<ScopeTag, ...>`) for three concrete reasons:

1. **Mid-Flush Disposal Safety:** During an effect flush wave, Effect 1 frequently disposes Effect 2 (for example, toggling a conditional UI branch or closing a session). With `SlotMap` generational keys, Effect 2's `EffectId` in the snapshotted `wave` list immediately resolves to `Option::None` in $O(1)$ — no stale callback can ever run, and no `ConcurrentModification` hazard occurs on live subscriber lists.
2. **ABA Immunity:** When a disposed slot is reused for a newly created node, `SlotMap` increments the slot's generation (`packages/slotmap/DESIGN.md`). Any code still holding an old handle fails closed with `ReactiveError::DisposedNode` rather than silently reading or mutating an unrelated node.
3. **Static Domain Safety:** Using zero-sized `const data` phantom tags (`SignalTag`, `ComputedTag`, `EffectTag`, `ScopeTag`) makes it impossible for internal runtime code to pass a `SignalId` into `_computeds` or an `EffectId` into `_scopes`. This directly continues the flagship Telos idiom established in `packages/slotmap` and `examples/ecom`.

---

## 3. Explicit `ReactiveScope` Ownership vs. Ambient Effects and GC Finalizers

A recurring debate in reactive library design is whether `Effect`s should be auto-cleaned by GC finalizers / weak references or owned explicitly by lexical scopes.

Telos's `packages/state` already established a clear ecosystem principle: **resource lifetimes are explicit, deterministic, and idempotent** (`Disposable`, `CompositeDisposable`, `Subscription`), never left to GC timing. Relying on weak references for reactive effects is notoriously treacherous anyway: if an `Effect` captures only a `Signal` and writes to a log or UI sink, nobody outside the `Signal` holds a strong reference to the `Effect` — a weak subscriber list would prematurely collect the live effect!

`ReactiveScope` solves this cleanly by mirroring structured concurrency:
- Every long-lived reactive subtree starts with `rt.createRoot |scope| { ... }`.
- Nested scopes attach to their parent automatically; effects and `onCleanup` hooks attach to the innermost active scope.
- `scope.own(...)` bridges seamlessly into `packages/state` (`Subscription`, `CancellationSource`, `CompositeDisposable`).
- Disposing a scope tears down children, cleanups, and resources in deterministic **LIFO order** (`REACT-I11`), matching stack-unwinding intuition so child effects never observe a half-torn-down parent context.

---

## 4. Subtle Edge-Case Design Notes

### 4.1 Why `peek()` Verifies Instead of Returning Raw Cache
A common bug in lazy reactive runtimes is implementing `computed.peek()` as "return `_cached` without tracking." If `computed` is `Dirty` because an upstream signal changed inside a `batch`, returning `_cached` would silently hand the caller a stale, glitchy value! In `reactive`, `peek()` always runs `verify(runtime)` without pushing a `DepEdge` onto the caller's `TrackingFrame`. Thus `peek()` is always fresh and never subscribes.

### 4.2 Why `untracked` Does Not Bypass `WriteInsideComputed`
It might seem convenient to allow `untracked(|| { otherSignal.set(1) })` inside a `Computed`. We intentionally prohibit this (`REACT-I10`): a `Computed` is a lazy, memoized pure function whose execution count and timing are implementation details of pull verification and early cutoff. Allowing side-effecting writes inside a `Computed` — even inside `untracked` — makes program state depend on whether a cache hit occurred. All writes belong in actions or `Effect`s.

### 4.3 Abnormal Unwind Inside `batch`
Suppose a `batch` commits `a.set(1)`, then throws an error before reaching `b.set(2)`. What should happen in `ensure` when `_batchDepth` returns to `0`?
- **Option A:** Still flush `_pendingEffects` inside `ensure`. Risk: an effect could throw a second exception that masks the original error, or observe the half-finished batch (`a == 1`, `b == old`).
- **Option B (Chosen):** `ensure` restores `_batchDepth = 0` without flushing effects on abnormal unwind. Downstream `Computed`s remain marked `Dirty`/`Check` so any subsequent read still sees consistent values (`a == 1`), while effects are not fired on a failed transaction and the original exception propagates cleanly.

### 4.4 Re-Entrant Effect Waves and Loop Protection
Unlike `Computed`s, `Effect`s are legitimately allowed to write signals (for example, synchronizing derived state into a secondary store or clearing a transient flag). Rather than executing nested flushes recursively on the call stack (which can overflow the stack and reorder observers unpredictably), `_flushing` acts as a breadth-first wave lock: writes made by an effect during Wave 1 enqueue newly dirtied effects for Wave 2. Capping waves at `_maxFlushIterations` (default `100`, configurable via `ReactiveRuntime.withMaxFlushIterations`) catches accidental infinite loops deterministically with `ReactiveError::EffectLoopLimitExceeded` (`REACT-I27`).

### 4.5 Cooperative Fibers
Because Telos fibers are cooperative and `ReactiveRuntime` uses an explicit stack rather than OS-thread-local locks, synchronous `Computed` and `Effect` bodies are completely safe across fiber switches outside their execution. Suspending a fiber *while* a `TrackingFrame` is on `_trackingStack` would attribute reads from another fiber to the suspended `Computed`; therefore, `Computed` evaluators must remain synchronous (async data fetching will be modeled as a higher-level `Resource<T, E>` built on top of `Signal` + `CancellationSource` in a future extension rather than suspending inside `Computed`).
