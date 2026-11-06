# State

`state` provides explicit runtime slots and access policies. Each container is
an identity-bearing object. Aliases of the same container observe the same
state. Telos data values are shallowly immutable: a fixed component can still
refer to an object that supports mutation.

```telos
from state import Cell, OnceCell, Lazy, RefCell

data Statistics(requests: Cell<Int>)
let statistics = Statistics(requests: Cell<Int>.new(0))
statistics.requests.set(statistics.requests.value + 1)

data Session(user: Cell<Option<User>>)
session.user.set(Option::Some(user))
session.user.set(Option::None)
```

A mutable collection needs no cell just to change its contents:

```telos
data Model(items: List<Item>)
model.items.append(item)
```

Use `Cell<List<Item>>` when the slot must be able to designate a different
list. `Cell.with` reads the value before calling its callback and does not write
anything afterward, so a reentrant `set` remains in effect. `Cell` does not
provide callback-based update: overwriting a reentrant change would require a
separate policy.

`OnceCell<T>` begins empty and can be initialized only once. `trySet` returns
the rejected value on failure. It does not expose callback initialization.
`Lazy<T>` takes an initializer and caches its first successful result. Recursive
access raises `LazyInitializationCycleError`; abnormal completion restores the
initializer for a later retry. Neither abstraction freezes a stored object.

```telos
data Module(syntax: OnceCell<SyntaxTree>)
data Package(index: Lazy<SearchIndex>)
let index = Lazy<SearchIndex>.new(|| { buildIndex() })
let value = index.value
```

`RefCell<T>` permits multiple shared handles or one exclusive handle. Handles
must be released explicitly; there is no automatic lexical destruction.
Acquisition raises `BorrowError` or `BorrowMutError`, while `tryBorrow` and
`tryBorrowMut` return those errors in `Result`. Using or releasing a released
handle raises `ReleasedBorrowError`.

```telos
let cell = RefCell<State>.new(state)
let first = cell.borrow()
let second = cell.borrow()
inspect(first.value)
inspect(second.value)
// cell.borrowMut() would raise while either shared handle is active.
second.release()
first.release()
let mutable = cell.borrowMut()
mutable.set(next)
mutable.release()
```

`RefCell<T>` also owns acquisition and release around a scoped callback. A mutable
callback receives a `BorrowedMut<T>` slot, not a language reference. It expires
when the callback exits, even if returned from the callback. Conflicting
reentrant access fails; shared access can be nested. `tryWith` and `tryWithMut`
return acquisition errors, while exceptions from callbacks propagate after
cleanup.

```telos
let cell = RefCell<State>.new(state)
cell.with(|value| { inspect(value) })
cell.withMut(|slot| {
  slot.set(update(slot.value))
  callback.call() // conflicting access to cell fails until this scope ends
})
```

The discipline covers access through the container, not mutation through
other aliases of a stored object. A callback that suspends retains its access
until it exits; another cooperative fiber may therefore encounter a conflict.
These containers do not provide shared-memory thread synchronization or static
values.

The source relies on package-visible initializers, generic callbacks and
`try`/`ensure` cleanup. These have not been checked with a compiler in this
package. Verify their interaction, including cleanup on fiber abort and
non-local control transfers, when a usable toolchain is available.

## Additional state policies

`LateInit<T>` adds a required-value read to a `OnceCell`: reading before
initialization or assigning twice raises an error. `ResetCell<T>` restores its
original value, while `TakeCell<T>` supports taking and refilling a slot.
Resetting an object value restores the original identity, not a copy.

```telos
let scope = LateInit<Scope>.new()
scope.set(rootScope)
let current = scope.value

let mode = ResetCell<Mode>.new(Mode::Normal)
mode.set(Mode::Tracing)
mode.reset()
```

`ValidatedCell<T, E>.create` validates its initial value. `GuardedCell<T, E>`
checks each transition against the current and proposed values. Rejected values
leave the slot unchanged. A validator can inspect the old value, but nested
validation or mutation through the same cell raises `ReentrancyError`.
Validators must not mutate the candidate or stored objects through other aliases
if their invariants depend on object contents.

```telos
let percentage = ValidatedCell<Int, RangeError>.create(50, |value| {
  if value >= 0 and value <= 100 {
    Result::Ok(())
  } else {
    Result::Error(RangeError.new("percentage out of range"))
  }
})
```

`VersionedCell<T>` increments its generation on each explicit replacement,
including an equal replacement. `WatchCell<T>` adds a `Signal<T>` read and
subscribe capability. Observers receive shallow `Change<T>` records in
registration order. Each change selects its observers at mutation time. Changes
made by an observer are queued until the current event finishes. Cancelling a
subscription affects future selections, not an event already selected. If an
observer raises, dispatch stops, pending notifications are discarded, and the
committed values remain in place. Cancel subscriptions explicitly.

```telos
let status = WatchCell<Status>.new(Status::Idle)
let subscription = status.subscribe(|change| {
  print(change.current)
})
status.set(Status::Running)
subscription.cancel()
```

`Memo<T>` caches a result until invalidated; `Computed<T>` offers the same
mechanism as an explicitly invalidated derived value. Neither tracks
requirements automatically. Recursive computation fails, failed computation can
be retried, and invalidation during computation fails. `Memoized<K, V>` caches
per key and detects same-key recursion. `LazyMap` is omitted because its
suggested interface has the same behavior as `Memoized`.

```telos
let index = Memo<SearchIndex>.new(|| { buildIndex() })
let first = index.value
index.invalidate()
let second = index.value

let parse = Memoized<String, SyntaxTree>.new(|source| { parseSource(source) })
let syntax = parse.get(source)
```

`TransactionalCell<T>` stages slot replacement in a scoped `Transaction<T>`.
Only an explicit `commit` publishes the working value. Leaving the callback
without a commit rolls back; a commit remains in effect if the callback later
fails. Nested transactions fail, and escaped handles expire. `HistoryCell<T>`
keeps shallow undo and redo values; a new replacement clears the redo future.
Neither transactions nor history can reverse mutations made through aliases of
an object stored as a value.

```telos
state.transaction(|tx| {
  tx.set(candidate)
  if candidate.isValid {
    tx.commit()
  }
})

let document = HistoryCell<Document>.new(initial)
document.set(edit1)
document.set(edit2)
document.undo()
document.redo()
```

`ReentrancyGuard` rejects nested callback entry. `RecursionGuard<K>` rejects an
active key while allowing other keys to nest. Both release their state using
`ensure`; keys must keep stable equality and hashing while active. Guards and
scoped operations remain active across callback suspension and never block.

A producer can expose only its observation surface:

```telos
class Session {
  private _user: WatchCell<Option<User>>

  user -> Signal<Option<User>> {
    _user
  }
}
```

The producer keeps the `WatchCell`; the `Signal` surface provides reads and
subscriptions. `Computed` intentionally does not implement `Signal`: merely
marking a cached value dirty does not establish a derived change event.

## Stores and state machines

A `Reducer<S, A>` computes a state from a state and an action. A `Store<S, A>`
owns the current state and publishes each successful dispatch. A
`Dispatcher<A>` exposes dispatch authority without a state-reading selector;
`Signal<S>` exposes reads and subscriptions without dispatch authority.
Reducers should be deterministic and side-effect free. A reducer that reenters
its store is rejected. An observer may dispatch after the current commit; its
notification is queued by `WatchCell`.

```telos
data CounterAction {
  Increment
  Decrement
  Add(_ amount: Int)
  Reset
}

let counter = Store<Int, CounterAction>.reducing(0, |state, action| {
  match action {
    CounterAction::Increment => state + 1
    CounterAction::Decrement => state - 1
    CounterAction::Add(amount) => state + amount
    CounterAction::Reset => 0
  }
})
counter.dispatch(CounterAction::Increment)
counter.dispatch(CounterAction::Add(4))
```

A `StateMachine<S, E>` instead calculates `Option<S>` from a state and event.
`None` rejects the event with an `InvalidTransition` containing the state and
event; it does not change the version or notify observers. It is not a
`Dispatcher`, whose API cannot report rejection. A `GuardedCell` is different:
its caller proposes the next state, while a state machine computes it from an
event. Transition callbacks should be pure: `preview`, `canSend`, and `send`
may each invoke the callback.

```telos
data DoorState {
  Closed
  Open
  Locked
}
data DoorEvent {
  Open
  Close
  Lock
  Unlock
}

let door = StateMachine<DoorState, DoorEvent>.new(DoorState::Closed, |state, event| {
  match (state, event) {
    (DoorState::Closed, DoorEvent::Open) => Option::Some(DoorState::Open)
    (DoorState::Closed, DoorEvent::Lock) => Option::Some(DoorState::Locked)
    (DoorState::Open, DoorEvent::Close) => Option::Some(DoorState::Closed)
    (DoorState::Locked, DoorEvent::Unlock) => Option::Some(DoorState::Closed)
    _ => Option::None
  }
})
let opened = door.send(DoorEvent::Open)
let rejected = door.send(DoorEvent::Lock)
```

## Projections and events

`Lens<S, T>` describes a read and a replacement; `then` composes two lenses.
`CellView` and `MappedCell` bind such a relation to a `Cell` without caching a
separate value. Their callbacks must not change the source through an alias:
`Cell` has no revision check to detect that change. A view rejects a nested
write through the same view while its callbacks run.

```telos
data Profile(name: String, age: Int)
data AppState(profile: Profile)

let profileLens = Lens<AppState, Profile>.new(
  |app| { app.profile },
  |app, profile| { AppState(profile: profile) }
)
let nameLens = Lens<Profile, String>.new(
  |profile| { profile.name },
  |profile, name| { Profile(name: name, age: profile.age) }
)
let app = Cell<AppState>.new(initial)
let name = CellView<AppState, String>.new(app, profileLens.then(nameLens))
name.set("Ada")
```

`Emitter<T>` publishes occurrences; `Event<T>` exposes subscription without
an emission selector. It shares `WatchCell`'s queued notification rules and
retains the most recent payload internally. It does not replay that payload to
new subscribers.

`MappedSignal`, `DistinctSignal`, and `CombinedSignal` use explicit upstream
subscriptions and expose `dispose` to disconnect them. An upstream callback selected before disposal can still publish afterward.
They expect signals whose `subscribe` does not synchronously replay an initial value, and require
pure mapping, comparison, and combination callbacks. Their `value` getters
read the latest source values. Notifications occur when upstream notifications
are delivered, using the latest source values; queued intermediate values can
therefore be skipped; they use their own version sequence. Changes to both combined
inputs may produce two notifications. A failure in upstream notification can
prevent a derived notification even though a direct read sees committed state.

## Lifecycle, revisions, and batching

`Disposable` gives resources explicit, idempotent cleanup. A
`CompositeDisposable` attempts all owned resources in insertion order and
propagates the first raised error after the attempts. A non-error control
transfer can interrupt traversal and release remaining resources without calling
them. Adding to a disposed composite immediately disposes the new resource. `Subscription.dispose`
cancels the registration.

A `CancellationSource` exposes a read-only `CancellationToken`. Cancellation
is a single transition. Late token subscribers do not receive a replay; check
`isCancelled` after subscribing. These are cooperative state policies, not
thread synchronization.

```telos
let cancellation = CancellationSource.new()
let token = cancellation.token
runTask(token)
cancellation.cancel()
```

`VersionedCell` exposes a typed `revision` alongside its existing integer
`version`. Snapshot revisions are relative to the originating cell; they are
not globally unique. `setIfRevision` and `replaceIfRevision` reject stale
revisions with `RevisionMismatch` and leave state unchanged. They are logical
checks, not atomic operations across shared-memory threads.

```telos
let snapshot = document.snapshot
let result = expensiveWork(snapshot.value)
match document.setIfRevision(snapshot.revision, result) {
  Result::Ok(revision) => { useRevision(revision) }
  Result::Error(mismatch) => { discardStaleResult(mismatch) }
}
```

A `StateBatch` coordinates explicitly associated `BatchedCell` instances;
ordinary `WatchCell` instances are not implicitly batched. Reads see mutations
immediately. On successful outermost exit, each changed cell publishes one
change with its earliest previous value and latest current value, in the order
cells first changed. Observers are selected at flush time. A failed outer scope
or interrupted flush discards pending notifications without reverting state.
Events emitted through `Emitter` remain individual occurrences.

```telos
let batch = StateBatch.new()
let left = BatchedCell<Int>.new(0, batch)
let right = BatchedCell<Int>.new(0, batch)
batch.run(|| {
  left.set(1)
  left.set(2)
  right.set(3)
})
```

## Dirty, scoped, and accumulated state

`DirtyCell<T>` records whether an explicit replacement has occurred since its
last clean point. Replacing a value marks it dirty even if the replacement
compares equal. `markClean` adopts the current value as the baseline; `revert`
restores that baseline, clears the flag, and returns the previous current
value. The baseline is shallow: changes to a mutable object through another
alias are not tracked or undone.

```telos
let draft = DirtyCell<String>.new("first")
draft.set("second")
draft.markClean()
draft.set("third")
let previous = draft.revert() // previous is "third"; current is "second"
```

`ScopedValue<T>` temporarily exposes a value while a callback runs. Nested
scopes restore the previous active value, and `ensure` removes a scope after an
abnormal exit. Overlapping scopes that finish out of order leave the newest
still-active scope visible. The object is shared across fibers, not fiber-local:
a suspended callback can observe a value entered by another fiber.

```telos
let mode = ScopedValue<String>.new("normal")
mode.with("verbose", || {
  print(mode.value)
  mode.with("trace", || { print(mode.value) })
  print(mode.value)
})
```

`ScannedSignal<A, S>` folds delivered `Event<A>` occurrences into a readable
accumulator. It publishes each successful step using `WatchCell`, does not
replay the initial value to subscribers, and requires explicit disposal of its
upstream subscription. A callback selected before disposal can still run.
The step should be deterministic and side-effect free; a recursive step raises
`ReentrancyError`. A failed step leaves the accumulator unchanged. Source
notification failure can still prevent later occurrences from being delivered.

```telos
let amounts = Emitter<Int>.new()
let total = ScannedSignal<Int, Int>.new(amounts, 0, |sum, amount| {
  sum + amount
})
let subscription = total.subscribe(|change| { print(change.current) })
amounts.emit(2)
amounts.emit(3)
subscription.cancel()
total.dispose()
```

## Module organization

The package groups its implementation into namespaces. Types remain available
from the `state` root, and the earlier flat module paths re-export the same
source declarations.

| Namespace | Contents |
| --- | --- |
| `state.cells` | Replaceable, one-time, resettable, takeable, and dirty slots |
| `state.access` | Checked borrows, reentrancy and recursion guards, scoped values |
| `state.validation` | Value and transition validation |
| `state.versioning` | Versioned values and revision checks |
| `state.observation` | Signals, events, subscriptions, and derived signals |
| `state.cache` | Lazy and memoized computations |
| `state.model` | Reducers, stores, dispatch, and state machines |
| `state.views` | Lenses and source-bound projections |
| `state.resources` | Disposal and cancellation |
| `state.coordination` | Transactions, history, and batched publication |

For example, `Cell` may be imported from either `state` or `state.cells`:

```telos
from state.cells import Cell
from state.observation import Signal, WatchCell
```
