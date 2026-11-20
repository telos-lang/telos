# Design Patterns in Telos

## Typed Dispatch, Interception, Reflection, and Behavioral Composition

### Status and notation

These examples target the Telos NEXT language model as ratified in November 2026 and the current `next` branch architecture around typed dispatch, typed interception, generated proxies, capabilities, reflective method execution, and the `weave` package.

Most examples use the currently implemented interception vocabulary directly:

```telos
from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)
```

The canonical interceptor shape is:

```telos
impl<S> Intercept<S> for SomeInterceptor {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    invocation.proceed()
  }
}
```

This matters because `Site` and `Arm` are deliberately different facts.

`Site` describes the initiating caller contract. `Arm` identifies the declaration selected by runtime dispatch. A broad call such as `visit(Animal)` may therefore have a caller-visible result of `Node` while the selected arm is `visit(Dog) -> DogNode`.

Several examples use `weave` facilities such as `Registry`, `Multimethod`, `Mirror`, `SurfaceCompat`, `Inspector`, `Spy`, `Tape`, and `Replay`. Those imports are explicit.

The transforming-proxy chapters use the **authoritative NEXT transformer design**—`TransformedSurface`, `Transformation`, `MappedArmOf`, and uniform argument/result type maps. Parts of the current `weave` implementation still use the older `Rekey`/`MapResults` design. Those chapters should therefore be read as the target language/library API rather than as a claim that every line already compiles against the transitional implementation.

---

# Part I — Interception as Behavioral Composition

# Pattern 1 — Generic Decorator

## Intent

Attach additional behavior to an object without changing its class and without manually reimplementing every method of its interface.

The classical Decorator pattern makes the decorator implement the same interface as its target. That works, but a decorator normally has to forward every operation manually.

Telos replaces method-by-method forwarding with a typed universal interception law:

```text
for every valid selected arm of S:
    observe or modify the invocation
    eventually return Arm::Result
```

A logging decorator therefore does not need to know any member names.

## Complete source

```telos
from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

protocol CalculatorApi {
  add(_ left: Int, _ right: Int) -> Int
  multiply(_ left: Int, _ right: Int) -> Int
}

class Calculator {
  init Self() {}

  add(_ left: Int, _ right: Int) -> Int {
    left + right
  }

  multiply(_ left: Int, _ right: Int) -> Int {
    left * right
  }
}

class CallLog {
  _entries: List<String>

  init Self() {
    _entries = List<String>()
  }

  append(_ entry: String) -> Unit {
    _entries.append(entry)
  }

  entries -> List<String> {
    _entries
  }
}

data Logging(_ log: CallLog)

impl<S> Intercept<S> for Logging {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    self.log.append("enter \(invocation.selector)")

    let result = invocation.proceed()

    self.log.append("leave \(invocation.selector)")
    result
  }
}

class Decorate {
  // Pin the promised surface explicitly at the proxy-creation boundary.
  Self.calculator(
    _ target: CalculatorApi,
    using logging: Logging,
  ) -> CalculatorApi::Surface {
    Proxy(of: target, via: logging)
  }
}

let log = CallLog()

let calculator =
  Decorate.calculator(
    Calculator(),
    using: Logging(log)
  )

let sum = calculator.add(20, 22)
let product = calculator.multiply(6, 7)

System.print("\(sum)")
System.print("\(product)")

for entry in log.entries {
  System.print(entry)
}
```

Expected conceptual output:

```text
42
42
enter add(_,_)
leave add(_,_)
enter multiply(_,_)
leave multiply(_,_)
```

## Why this is different from the classical decorator

`Logging` does not implement:

```telos
add(...)
multiply(...)
```

and it does not depend on `CalculatorApi`.

It implements:

```telos
Intercept<S>
```

for arbitrary `S`.

The reusable abstraction is therefore not “a logging calculator.” It is:

> logging as a behavior-preserving transformation of an arbitrary callable surface.

The compiler still requires the handler to return the selected arm's result:

```telos
Arm::Result
```

so the universal decorator does not imply universal result erasure.

---

---

# Pattern 3 — Resilience Stack

## Intent

Compose retry, circuit breaking, rate limiting, timing, and tracing around a remote or unreliable service without embedding those concerns in the service itself.

## Complete source

This example uses the existing `weave` resilience components.

```telos
from universe.time.clock import SystemClock
from universe.time.duration import Duration

from weave import (
  CircuitBreaker,
  BreakerScope,
  Histogram,
  NoSleeper,
  Retry,
  RetryPolicy,
  Timing,
  Tracer,
  Tracing,
  Weave,
)

protocol CatalogApi {
  lookup(_ sku: String) -> String
}

class RemoteCatalog {
  mut _attempts: Int

  init Self() {
    _attempts = 0
  }

  lookup(_ sku: String) -> String {
    _attempts = _attempts + 1

    if _attempts <= 2 {
      throw Error("temporary backend failure")
    }

    "product:\(sku)"
  }

  attempts -> Int {
    _attempts
  }
}

let clock = SystemClock.instance
let histogram = Histogram()
let tracer = Tracer(clock)

let catalog =
  Weave.of(RemoteCatalog())
    .with(
      Timing(
        histogram,
        clock: clock
      )
    )
    .with(
      Retry(
        RetryPolicy.attempts(3),
        sleeper: NoSleeper()
      )
    )
    .with(
      CircuitBreaker(
        scope: BreakerScope::PerSelector,
        threshold: 4,
        cooldown: Duration.seconds(10),
        clock: clock
      )
    )
    .with(
      Tracing(tracer)
    )
    .build

let product = catalog.lookup("ABC-42")

System.print(product)

System.print("--- trace")
System.print(tracer.render)

System.print("--- timing")
for selector in histogram.selectors {
  let stats = histogram.stats(for: selector).unwrap
  System.print(
    "\(selector): " +
    "\(stats.count) calls, " +
    "\(stats.meanNanoseconds) ns mean"
  )
}
```

## The composition law

If the wrappers are:

```text
Tracing
CircuitBreaker
Retry
Timing
Target
```

a logical call becomes:

```text
Tracing.enter

  CircuitBreaker.admit

    Retry.attempt 1
      Timing
      Target -> failure

    Retry.attempt 2
      Timing
      Target -> failure

    Retry.attempt 3
      Timing
      Target -> success

Tracing.leave
```

The important Telos property is that retry executes:

```telos
invocation.proceed()
```

repeatedly.

`proceed` is not a one-shot continuation and does not hold a frozen method-body pointer. Each attempt is a live target send.

That makes retry semantics compatible with the dispatch model itself.

---

# Pattern 4 — Design by Contract

## Intent

Express preconditions and postconditions independently of the business implementation.

## Complete source

```telos
from universe.pack import Pack
from universe.selector import SelectorPattern

from weave import (
  Contracts,
  Weave,
)

protocol AccountApi {
  deposit(_ id: String, amount: Int) -> Int
  withdraw(_ id: String, amount: Int) -> Int
}

class AccountBook {
  _balances: Map<String, Int>

  init Self() {
    _balances = Map<String, Int>()
  }

  deposit(_ id: String, amount: Int) -> Int {
    let next = _balances.get(id).unwrapOr(0) + amount
    _balances.insert(next, for: id)
    next
  }

  withdraw(_ id: String, amount: Int) -> Int {
    let current = _balances.get(id).unwrapOr(0)

    if current < amount {
      throw Error("insufficient funds")
    }

    let next = current - amount
    _balances.insert(next, for: id)
    next
  }
}

let contracts = Contracts()

contracts.requires<Pack<String, amount: Int>>(
  SelectorPattern.from(#deposit(_, amount)),
  "deposit amount must be positive",
  |arguments| {
    arguments.amount > 0
  }
)

contracts.requires<Pack<String, amount: Int>>(
  SelectorPattern.from(#withdraw(_, amount)),
  "withdraw amount must be positive",
  |arguments| {
    arguments.amount > 0
  }
)

contracts.ensures<Int>(
  SelectorPattern.from(#deposit(_, amount)),
  "deposit must return a non-negative balance",
  |balance| {
    balance >= 0
  }
)

contracts.ensures<Int>(
  SelectorPattern.from(#withdraw(_, amount)),
  "withdraw must return a non-negative balance",
  |balance| {
    balance >= 0
  }
)

let accounts =
  Weave.of(AccountBook())
    .with(contracts)
    .build

System.print(
  "\(accounts.deposit("alice", amount: 100))"
)

System.print(
  "\(accounts.withdraw("alice", amount: 25))"
)

// Raises ContractViolation before AccountBook sees the call.
accounts.deposit("alice", amount: -500)
```

## Why contract storage may erase while invocation does not

A contract collection is heterogeneous.

One clause may inspect:

```telos
Pack<String, amount: Int>
```

while another checks:

```telos
Int
```

It is reasonable for the *collection* to erase those values internally.

The important rule is that the interception boundary remains typed. A clause re-establishes its expected value through a reified type test before use.

This pattern gives a useful general rule for Telos framework design:

> Erase heterogeneous storage when necessary; do not erase the surrounding behavioral contract merely because storage is heterogeneous.

---

# Pattern 5 — Reified Parametric Memoization

## Intent

Cache results across an arbitrary behavioral surface while preserving the selected arm's result type.

## Complete source

```telos
from universe.time.clock import SystemClock

from weave import (
  Memoize,
  Weave,
)

class ExpensiveMath {
  mut _evaluations: Int

  init Self() {
    _evaluations = 0
  }

  square(_ value: Int) -> Int {
    _evaluations = _evaluations + 1
    value * value
  }

  concat(_ left: String, _ right: String) -> String {
    _evaluations = _evaluations + 1
    left + right
  }

  evaluations -> Int {
    _evaluations
  }
}

let target = ExpensiveMath()

let cached =
  Weave.of(target)
    .with(
      Memoize.everything(
        capacity: 128,
        clock: SystemClock.instance
      )
    )
    .build

let a = cached.square(12)
let b = cached.square(12)

let c = cached.concat("tel", "os")
let d = cached.concat("tel", "os")

System.print("\(a)")
System.print("\(b)")
System.print(c)
System.print(d)

// Expected: 2 rather than 4.
System.print("\(target.evaluations)")
```

## Type safety of a cache hit

Conceptually, the cache contains:

```text
Any
```

because one cache instance may hold:

```text
Int
String
Image
Customer
...
```

A hit cannot simply return that `Any`.

The generic interceptor must prove:

```telos
cached is Arm::Result
```

before returning it.

Consequently the cache's internal heterogeneity cannot manufacture an invalid result for the currently selected route arm.

The complete call identity should normally include at least:

```text
exact selector
fixed generic arguments
selected-arm arguments
invalidation generation
```

rather than merely a string method name.

---

# Pattern 6 — Argument Rewrite / Normalization

## Intent

Normalize, sanitize, constrain, or enrich arguments without changing the public surface.

## Complete source

```telos
from universe.pack import Pack
from universe.selector import SelectorPattern

from weave import (
  Rewrite,
  Weave,
)

class SearchService {
  query(_ text: String, limit: Int) -> List<String> {
    let results = List<String>()

    let mut index = 0
    while index < limit {
      results.append("\(text):\(index)")
      index = index + 1
    }

    results
  }
}

let normalize =
  Rewrite<Pack<String, limit: Int>>(
    pattern: SelectorPattern.from(
      #query(_, limit)
    ),

    edit: |arguments| {
      let bounded =
        if arguments.limit < 1 {
          1
        } else {
          if arguments.limit > 100 {
            100
          } else {
            arguments.limit
          }
        }

      Pack<String, limit: Int>(
        arguments.at(0),
        limit: bounded
      )
    }
  )

let search =
  Weave.of(SearchService())
    .with(normalize)
    .build

// Target receives limit = 100.
let results =
  search.query(
    "telos",
    limit: 10_000
  )

System.print("\(results.size)")
```

## The critical restriction

An ordinary interceptor may replace:

```text
Arm::Arguments
```

with another:

```text
Arm::Arguments
```

It cannot silently turn:

```text
query(String, Int)
```

into:

```text
query(QueryObject, PageSize)
```

That would be a surface transformation, not argument rewriting.

This separation is valuable:

```text
same public contract + changed values
    => interceptor

changed public argument/result types
    => transformer
```

---

# Pattern 7 — Protection Proxy as Capability Attenuation

## Intent

Give a consumer a real runtime object with less authority than the original object.

This is stronger than assigning a powerful object to a narrow static type.

## Complete source

```telos
from universe.proxy import Capability

protocol Reader {
  read(_ key: String) -> String
}

class Database {
  _values: Map<String, String>

  init Self() {
    _values = Map<String, String>()
  }

  read(_ key: String) -> String {
    _values.get(key).unwrapOr("")
  }

  write(_ key: String, value: String) -> Unit {
    _values.insert(value, for: key)
  }

  destroy() -> Unit {
    _values.clear
  }
}

let database = Database()

database.write(
  "greeting",
  value: "hello"
)

let reader =
  Capability.attenuate<Reader, Database>(
    database
  )

System.print(
  reader.read("greeting")
)

// The capability is not the Database object.
System.print(
  "\(reader is Database)"
)

let dynamic: Dynamic = reader

let writeRejected =
  (|| {
    dynamic.write(
      "greeting",
      value: "compromised"
    )
  }).attempt().isErr

let destroyRejected =
  (|| {
    dynamic.destroy()
  }).attempt().isErr

System.print("\(writeRejected)")
System.print("\(destroyRejected)")

// Original target remains unchanged.
System.print(
  database.read("greeting")
)
```

## Static narrowing versus authority narrowing

These are not equivalent:

```telos
let view: Reader = database
```

and:

```telos
let capability =
  Capability.attenuate<Reader, Database>(
    database
  )
```

The first says:

> this variable should be used through `Reader`.

The second says:

> construct another runtime object whose extension authority is exactly the closed `Reader` surface.

Dynamic sending and reflection operate on the generated capability, not on the hidden target.

That makes attenuation a security mechanism rather than merely an API convention.

---

# Pattern 8 — Revocable Capability

## Intent

Give another subsystem authority that may later be withdrawn without destroying or mutating the underlying service.

## Complete source

```telos
from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

protocol CounterApi {
  increment() -> Int
  value -> Int
}

class Counter {
  mut _value: Int

  init Self() {
    _value = 0
  }

  increment() -> Int {
    _value = _value + 1
    _value
  }

  value -> Int {
    _value
  }
}

class RevokedError is Error {}

class Revoker {
  mut _revoked: Bool

  init Self() {
    _revoked = false
  }

  revoked -> Bool {
    _revoked
  }

  revoke() -> Unit {
    _revoked = true
  }
}

data Gate(_ revoker: Revoker)

impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    if self.revoker.revoked {
      throw RevokedError(
        "\(invocation.selector): capability revoked"
      )
    }

    invocation.proceed()
  }
}

data Grant<P>(
  capability: P,
  revoker: Revoker,
)

class Grants {
  Self.counter(
    _ target: CounterApi,
  ) -> Grant<CounterApi::Surface> {
    let revoker = Revoker()

    let capability =
      Proxy(
        of: target,
        via: Gate(revoker)
      )

    Grant<CounterApi::Surface>(
      capability: capability,
      revoker: revoker
    )
  }
}

let grant =
  Grants.counter(Counter())

System.print(
  "\(grant.capability.increment())"
)

System.print(
  "\(grant.capability.increment())"
)

grant.revoker.revoke()

let rejected =
  (|| {
    grant.capability.increment()
  }).attempt().isErr

System.print("\(rejected)")
```

## Structure

The pattern deliberately separates:

```text
capability
    the authority being exercised

revoker
    the authority to destroy that authority
```

Giving a consumer the capability does not imply giving it the revoker.

That distinction is useful for leases, plugin permissions, temporary administrative access, session-scoped objects, and cancellation-sensitive service views.

---

# Pattern 9 — Capability-Oriented Application Architecture

## Intent

Assemble an application by passing narrowly attenuated capabilities instead of ambient service objects.

## Complete source

```telos
from universe.proxy import Capability

protocol UserReader {
  user(_ id: Int) -> String
}

protocol EventPublisher {
  publish(_ event: String) -> Unit
}

class Infrastructure {
  _users: Map<Int, String>
  _events: List<String>

  init Self() {
    _users = Map<Int, String>()
    _events = List<String>()
  }

  seed(_ id: Int, name: String) -> Unit {
    _users.insert(name, for: id)
  }

  user(_ id: Int) -> String {
    _users.get(id).unwrapOr("")
  }

  deleteUser(_ id: Int) -> Unit {
    _users.remove(id)
  }

  publish(_ event: String) -> Unit {
    _events.append(event)
  }

  clearEvents() -> Unit {
    _events.clear
  }

  events -> List<String> {
    _events
  }
}

class ReportingPlugin {
  _users: UserReader
  _events: EventPublisher

  init Self(
    users: UserReader,
    events: EventPublisher,
  ) {
    _users = users
    _events = events
  }

  run(_ id: Int) -> String {
    let name = _users.user(id)

    _events.publish(
      "reported user \(id)"
    )

    "report:\(name)"
  }
}

let infrastructure =
  Infrastructure()

infrastructure.seed(
  1,
  name: "Ada"
)

let users =
  Capability.attenuate<
    UserReader,
    Infrastructure
  >(infrastructure)

let events =
  Capability.attenuate<
    EventPublisher,
    Infrastructure
  >(infrastructure)

let plugin =
  ReportingPlugin(
    users: users,
    events: events
  )

System.print(plugin.run(1))

// ReportingPlugin never receives deleteUser or clearEvents.
```

## Architectural meaning

The plugin's constructor is also its authority declaration:

```telos
ReportingPlugin(
  users: UserReader,
  events: EventPublisher,
)
```

The runtime objects passed into it actually possess only those closed extension capabilities.

The system therefore aligns:

```text
dependency declaration
runtime authority
structural behavior
```

instead of treating them as three unrelated concepts.

---

# Part II — Dynamic Dispatch Patterns

# Pattern 10 — Dynamic Composite

## Intent

Build an object whose behavior is the union of several heterogeneous delegates.

## Complete source

```telos
from weave import Composite

class Users {
  init Self() {}

  user(_ id: Int) -> String {
    "user:\(id)"
  }
}

class Billing {
  init Self() {}

  invoice(_ id: Int) -> String {
    "invoice:\(id)"
  }
}

class Reports {
  init Self() {}

  report(_ id: Int) -> String {
    "report:\(id)"
  }
}

let delegates = List<Any>()
delegates.append(Users())
delegates.append(Billing())
delegates.append(Reports())

let application =
  Composite(delegates)

let dynamic: Dynamic =
  application

System.print(
  dynamic.user(10)
)

System.print(
  dynamic.invoice(20)
)

System.print(
  dynamic.report(30)
)
```

## How the composite works

A terminal miss produces a typed:

```telos
Message<TSel, A, R>
```

The composite asks each delegate's effective method table whether that exact selector and caller argument type pack resolve.

If one does:

```telos
message.send(to: delegate)
```

performs the checked send.

The forwarding operation therefore retains the caller's expected result `R`.

Dynamic discovery does not require the result to become untyped internally all the way back to the caller.

---

# Pattern 11 — Broadcast / Observer Fan-Out

## Intent

Deliver one operation to every delegate capable of handling it.

## Complete source

```telos
from weave import Broadcast

class ConsoleSink {
  init Self() {}

  notify(_ message: String) -> Unit {
    System.print(
      "console: \(message)"
    )
  }
}

class AuditSink {
  _entries: List<String>

  init Self() {
    _entries = List<String>()
  }

  notify(_ message: String) -> Unit {
    _entries.append(message)
  }

  entries -> List<String> {
    _entries
  }
}

class MetricsSink {
  mut _count: Int

  init Self() {
    _count = 0
  }

  notify(_ message: String) -> Unit {
    _count = _count + 1
  }

  count -> Int {
    _count
  }
}

let audit = AuditSink()
let metrics = MetricsSink()

let delegates = List<Any>()
delegates.append(ConsoleSink())
delegates.append(audit)
delegates.append(metrics)

let broadcaster =
  Broadcast(delegates)

let dynamic: Dynamic =
  broadcaster

dynamic.notify(
  "account opened"
)

dynamic.notify(
  "deposit accepted"
)

System.print(
  "\(audit.entries.size)"
)

System.print(
  "\(metrics.count)"
)
```

## Pattern interpretation

This is simultaneously:

```text
Observer
Event fan-out
Composite
Dynamic forwarding
```

but the delegates need no common nominal observer superclass.

The behavioral criterion is simply:

> does this delegate's effective surface admit this message?

That is a reflection-based structural interpretation of Observer.

---

# Pattern 12 — Failover Chain

## Intent

Attempt an operation against several implementations until one succeeds.

## Complete source

```telos
from weave import Failover

class PrimaryStore {
  init Self() {}

  load(_ key: String) -> String {
    throw Error(
      "primary unavailable"
    )
  }
}

class SecondaryStore {
  init Self() {}

  load(_ key: String) -> String {
    if key == "known" {
      return "secondary-value"
    }

    throw Error(
      "secondary miss"
    )
  }
}

class OfflineStore {
  init Self() {}

  load(_ key: String) -> String {
    "offline:\(key)"
  }
}

let stores = List<Any>()
stores.append(PrimaryStore())
stores.append(SecondaryStore())
stores.append(OfflineStore())

let storage =
  Failover(stores)

let dynamic: Dynamic =
  storage

System.print(
  dynamic.load("known")
)

System.print(
  dynamic.load("other")
)

System.print(
  "\(storage.failovers)"
)
```

## Distinguishing failover from retry

Retry means:

```text
same target
same operation
multiple fresh deliveries
```

Failover means:

```text
same represented operation
different targets
```

The distinction matters operationally.

A retry may preserve locality, affinity, credentials, or transaction state associated with one service.

Failover deliberately changes the receiver.

---

# Pattern 13 — Reflective Command Bus

## Intent

Dispatch explicit command objects to handlers discovered from typed declaration metadata.

## Complete source

```telos
from weave import (
  Handles,
  Registry,
)

class Deposit {
  _account: String
  _amount: Int

  init Self(
    account: String,
    amount: Int,
  ) {
    _account = account
    _amount = amount
  }

  account -> String {
    _account
  }

  amount -> Int {
    _amount
  }
}

class Withdraw {
  _account: String
  _amount: Int

  init Self(
    account: String,
    amount: Int,
  ) {
    _account = account
    _amount = amount
  }

  account -> String {
    _account
  }

  amount -> Int {
    _amount
  }
}

class Accounts {
  _balances: Map<String, Int>

  init Self() {
    _balances = Map<String, Int>()
  }

  deposit(
    _ account: String,
    amount: Int,
  ) -> Int {
    let next =
      _balances.get(account)
        .unwrapOr(0) + amount

    _balances.insert(
      next,
      for: account
    )

    next
  }

  withdraw(
    _ account: String,
    amount: Int,
  ) -> Int {
    let current =
      _balances.get(account)
        .unwrapOr(0)

    if current < amount {
      throw Error(
        "insufficient funds"
      )
    }

    let next =
      current - amount

    _balances.insert(
      next,
      for: account
    )

    next
  }
}

class AccountCommands {
  _accounts: Accounts

  init Self(
    _ accounts: Accounts,
  ) {
    _accounts = accounts
  }

  @Handles
  deposit(
    _ command: Deposit,
  ) -> Int {
    _accounts.deposit(
      command.account,
      amount: command.amount
    )
  }

  @Handles
  withdraw(
    _ command: Withdraw,
  ) -> Int {
    _accounts.withdraw(
      command.account,
      amount: command.amount
    )
  }
}

let accounts =
  Accounts()

let bus =
  Registry.standard.discover(
    AccountCommands(accounts)
  )

let afterDeposit: Int =
  bus.dispatch<Deposit, Int>(
    Deposit(
      account: "alice",
      amount: 100
    )
  )

let afterWithdrawal: Int =
  bus.dispatch<Withdraw, Int>(
    Withdraw(
      account: "alice",
      amount: 30
    )
  )

System.print(
  "\(afterDeposit)"
)

System.print(
  "\(afterWithdrawal)"
)
```

## What reflection contributes

`Registry.discover` does not rely on naming conventions such as:

```text
handle*
on*
visit*
```

It asks the effective method table for declarations carrying the typed attribute:

```telos
@Handles
```

The method's reflected parameter type becomes the command domain.

The registry stores an exact `DynamicMethod`, allowing invocation without accidentally re-running sibling selection through an unrelated method family.

---

# Pattern 14 — Hierarchical Event Bus

## Intent

Allow handlers to subscribe to semantic event supertypes while more-specific handlers coexist.

## Complete source

```telos
from weave import (
  Handles,
  Registry,
)

base class DomainEvent {}

class AccountEvent is DomainEvent {
  _account: String

  init Self(
    account: String,
  ) {
    super()
    _account = account
  }

  account -> String {
    _account
  }
}

class AccountClosed is AccountEvent {
  init Self(
    account: String,
  ) {
    super(
      account: account
    )
  }
}

class EventHandlers {
  _log: List<String>

  init Self() {
    _log = List<String>()
  }

  @Handles
  domain(
    _ event: DomainEvent,
  ) -> Unit {
    _log.append(
      "domain"
    )
  }

  @Handles
  account(
    _ event: AccountEvent,
  ) -> Unit {
    _log.append(
      "account:\(event.account)"
    )
  }

  @Handles
  closed(
    _ event: AccountClosed,
  ) -> Unit {
    _log.append(
      "closed:\(event.account)"
    )
  }

  log -> List<String> {
    _log
  }
}

let handlers =
  EventHandlers()

let events =
  Registry.standard.discover(
    handlers
  )

let delivered =
  events.publish(
    AccountClosed(
      account: "alice"
    )
  )

System.print(
  "\(delivered)"
)

for entry in handlers.log {
  System.print(entry)
}
```

The intended semantic ordering is:

```text
AccountClosed
AccountEvent
DomainEvent
```

because publication orders applicable handlers from most-specific to least-specific.

## Why this is stronger than string topics

A topic system might publish:

```text
"account.closed"
```

Telos instead dispatches on semantic type relations:

```text
AccountClosed <: AccountEvent <: DomainEvent
```

A handler registered for `AccountEvent` automatically covers new subclasses unless a more-specific rule is introduced.

---

# Pattern 15 — Multimethod as Visitor Replacement

## Intent

Define an open operation whose behavior depends on several runtime argument types.

## Complete source

```telos
from weave import Multimethod

base class Shape {}

class Circle is Shape {
  _radius: Int

  init Self(
    radius: Int,
  ) {
    super()
    _radius = radius
  }

  radius -> Int {
    _radius
  }
}

class Rectangle is Shape {
  _width: Int
  _height: Int

  init Self(
    width: Int,
    height: Int,
  ) {
    super()
    _width = width
    _height = height
  }

  width -> Int {
    _width
  }

  height -> Int {
    _height
  }
}

let intersects =
  Multimethod<Bool>.named(
    "intersects"
  )

intersects.on2<Shape, Shape>(
  |left, right| {
    false
  }
)

intersects.on2<Circle, Circle>(
  |left, right| {
    left.radius + right.radius > 0
  }
)

intersects.on2<Circle, Rectangle>(
  |circle, rectangle| {
    circle.radius > 0
      and rectangle.width > 0
      and rectangle.height > 0
  }
)

intersects.on2<Rectangle, Circle>(
  |rectangle, circle| {
    rectangle.width > 0
      and rectangle.height > 0
      and circle.radius > 0
  }
)

let first: Shape =
  Circle(radius: 10)

let second: Shape =
  Rectangle(
    width: 20,
    height: 5
  )

let result =
  intersects.call2(
    first,
    second
  )

System.print(
  "\(result)"
)
```

## Visitor comparison

The traditional Visitor version would place a method such as:

```text
accept(visitor)
```

on every shape.

The multimethod leaves both shape classes unaware of the operation.

That is useful when:

```text
the operation changes independently
AND
the participating classes should remain domain-pure
```

The tradeoff is that multimethod selection becomes an explicit runtime object with its own ambiguity rules and cache.

Native Telos route sets should remain preferred when the dispatch relation naturally belongs to a receiver's behavior.

---

# Pattern 16 — Native Typed Dispatch as Strategy Selection

## Intent

Let the language's route system select the most-specific strategy instead of constructing an explicit Strategy object hierarchy.

## Complete source

```telos
base class Document {
  _text: String

  init Self(
    text: String,
  ) {
    _text = text
  }

  text -> String {
    _text
  }
}

class MarkdownDocument is Document {
  init Self(
    text: String,
  ) {
    super(
      text: text
    )
  }
}

class HtmlDocument is Document {
  init Self(
    text: String,
  ) {
    super(
      text: text
    )
  }
}

base class Rendered {
  _text: String

  init Self(
    text: String,
  ) {
    _text = text
  }

  text -> String {
    _text
  }
}

class MarkdownRendered is Rendered {
  init Self(
    text: String,
  ) {
    super(
      text: text
    )
  }
}

class HtmlRendered is Rendered {
  init Self(
    text: String,
  ) {
    super(
      text: text
    )
  }
}

class Renderer {
  init Self() {}

  render(
    _ document: Document,
  ) -> Rendered {
    Rendered(
      text: document.text
    )
  }

  render(
    _ document: MarkdownDocument,
  ) -> MarkdownRendered {
    MarkdownRendered(
      text: "markdown:\(document.text)"
    )
  }

  render(
    _ document: HtmlDocument,
  ) -> HtmlRendered {
    HtmlRendered(
      text: "html:\(document.text)"
    )
  }
}

let renderer =
  Renderer()

let document: Document =
  MarkdownDocument(
    text: "# Telos"
  )

let rendered =
  renderer.render(document)

System.print(
  rendered.text
)
```

## Pattern interpretation

A classical Strategy implementation might construct:

```text
MarkdownRenderer
HtmlRenderer
PlainRenderer
```

and then choose one.

Here the strategy relation is already encoded in the route set.

The language checks coherence properties of that route set instead of leaving selection order to an application-level conditional.

---

# Pattern 17 — Typed Reflective Invocation

## Intent

Invoke behavior reflectively while choosing deliberately between proven sends, dynamic checked sends, and exact reflected method execution.

## Complete source

```telos
from universe.message import Message
from universe.pack import Pack
from universe.selector import Selector

from weave import Send

class Calculator {
  init Self() {}

  add(
    _ left: Int,
    _ right: Int,
  ) -> Int {
    left + right
  }
}

let calculator =
  Calculator()

let selector =
  Selector.parse(
    "add(_,_)"
  ).unwrap

let dynamicResult =
  Send.erased<
    Pack<Int, Int>,
    Int
  >(
    calculator,
    selector,
    20,
    22
  )

match dynamicResult {
  Result::Ok(value) => {
    System.print(
      "\(value)"
    )
  }

  Result::Error(error) => {
    System.print(
      error.message
    )
  }
}

let exact =
  Send.exact<
    Pack<Int, Int>,
    Int
  >(
    calculator,
    selector,
    20,
    22
  )

match exact {
  Option::Some(
    Result::Ok(value)
  ) => {
    System.print(
      "exact: \(value)"
    )
  }

  Option::Some(
    Result::Error(error)
  ) => {
    System.print(
      error.message
    )
  }

  Option::None => {
    System.print(
      "no reflected entry"
    )
  }
}
```

## Three distinct semantics

A good Telos framework should not collapse these operations:

```text
proven typed send
    compiler has Call evidence

Message / Dynamic send
    checked runtime boundary

DynamicMethod.invoke
    execute one exact reflected entry
```

Those operations answer different questions.

Using the weakest necessary boundary produces clearer and safer framework code.

---

# Pattern 18 — Plugin Registry with Executable Reflection

## Intent

Discover extension methods through attributes and retain exact executable method handles.

## Complete source

```telos
from weave import (
  Handles,
  Registry,
)

base class CompilerNode {}

class NumberNode is CompilerNode {
  _value: Int

  init Self(
    value: Int,
  ) {
    super()
    _value = value
  }

  value -> Int {
    _value
  }
}

class AddNode is CompilerNode {
  _left: Int
  _right: Int

  init Self(
    left: Int,
    right: Int,
  ) {
    super()
    _left = left
    _right = right
  }

  left -> Int {
    _left
  }

  right -> Int {
    _right
  }
}

class Optimizers {
  @Handles
  number(
    _ node: NumberNode,
  ) -> Int {
    node.value
  }

  @Handles
  add(
    _ node: AddNode,
  ) -> Int {
    node.left + node.right
  }
}

let plugins =
  Registry.standard.discover(
    Optimizers()
  )

let number: Int =
  plugins.dispatch<
    NumberNode,
    Int
  >(
    NumberNode(
      value: 7
    )
  )

let addition: Int =
  plugins.dispatch<
    AddNode,
    Int
  >(
    AddNode(
      left: 20,
      right: 22
    )
  )

System.print(
  "\(number)"
)

System.print(
  "\(addition)"
)
```

## Why executable reflection matters

A purely descriptive reflection API could identify:

```text
method name
parameter names
result type
```

but would then need another unchecked mechanism to invoke the method.

Telos's `DynamicMethod` is deliberately executable through a checked boundary.

That lets reflection-backed extension systems remain within the same semantic model as ordinary dispatch.

---

# Part III — Reflection and Testing Patterns

# Pattern 19 — Semantic Mirror

## Intent

Inspect an object's actual behavioral surface without cooperation from its class.

## Complete source

```telos
from weave import Mirror

class User {
  _id: Int
  _name: String

  init Self(
    id: Int,
    name: String,
  ) {
    _id = id
    _name = name
  }

  id -> Int {
    _id
  }

  name -> String {
    _name
  }

  rename(
    _ name: String,
  ) -> Unit {
    _name = name
  }
}

let user =
  User(
    id: 10,
    name: "Ada"
  )

let mirror =
  Mirror.of(user)

System.print(
  mirror.render
)

System.print(
  "getters:"
)

for entry in mirror.getters {
  System.print(
    "\(entry.selector)"
  )
}

System.print(
  "methods:"
)

for entry in mirror.methods {
  System.print(
    "\(entry.selector)"
  )
}
```

## Why this is a pattern, not merely debugging

Semantic mirrors can become the basis of:

```text
object explorers
API documentation
RPC generation
schema adapters
dependency diagnostics
testing infrastructure
compatibility tools
plugin systems
```

The crucial distinction is that the reflected object is its actual reified semantic surface, including generated proxy surfaces.

Reflection over a proxy therefore describes the proxy, not its hidden target.

---

# Pattern 20 — Structural Snapshot Testing

## Intent

Take a comparable snapshot of an arbitrary object's observable public getter state.

## Complete source

```telos
from weave import (
  Inspector,
  SnapshotDiff,
)

class Address {
  _city: String

  init Self(
    city: String,
  ) {
    _city = city
  }

  city -> String {
    _city
  }
}

class User {
  _name: String
  _address: Address

  init Self(
    name: String,
    address: Address,
  ) {
    _name = name
    _address = address
  }

  name -> String {
    _name
  }

  address -> Address {
    _address
  }
}

let inspector =
  Inspector.standard(
    depth: 4
  )

let before =
  inspector.snapshot(
    User(
      name: "Ada",
      address: Address(
        city: "London"
      )
    )
  )

let after =
  inspector.snapshot(
    User(
      name: "Ada",
      address: Address(
        city: "Paris"
      )
    )
  )

System.print(
  "--- before"
)

System.print(
  Inspector.render(before)
)

System.print(
  "--- after"
)

System.print(
  Inspector.render(after)
)

System.print(
  "--- delta"
)

for delta in SnapshotDiff.between(
  before,
  after
) {
  System.print(
    "\(delta.path): " +
    "\(delta.before) -> " +
    "\(delta.after)"
  )
}
```

## Important caveat

The inspector discovers public zero-argument getters and sends them.

A getter can still have effects unless the language or application constrains it.

`Inspector` therefore excludes obvious command-shaped `Unit` getters, but an API intended for automated introspection should still follow a disciplined getter convention.

---

# Pattern 21 — Behavioral Compatibility Checker

## Intent

Determine whether one reflected surface safely covers another.

## Complete source

```telos
from weave import (
  Mirror,
  SurfaceCompat,
  Viewer,
)

base class Shape {
  area -> Number {
    0
  }

  name -> String {
    "shape"
  }
}

class Circle is Shape {
  _radius: Int

  init Self(
    radius: Int,
  ) {
    super()
    _radius = radius
  }

  area -> Int {
    3 * _radius * _radius
  }

  name -> String {
    "circle"
  }

  radius -> Int {
    _radius
  }
}

let required =
  Mirror.reflect<Shape>()
    .descriptor

let candidate =
  Mirror.reflect<Circle>()
    .descriptor

let report =
  SurfaceCompat.between(
    required,
    candidate,
    viewer: Viewer.library
  )

System.print(
  "compatible: \(report.isCompatible)"
)

if not report.isCompatible {
  System.print(
    report.render
  )
}

System.print(
  "additional selectors:"
)

for selector in report.added {
  System.print(
    "\(selector)"
  )
}
```

## What is being checked

For callable substitution, parameter and result variance matter.

Very roughly, candidate route:

```text
A_candidate -> R_candidate
```

may cover required route:

```text
A_required -> R_required
```

when:

```text
A_required <: A_candidate
R_candidate <: R_required
```

That is:

```text
parameters contravariant
results covariant
```

The reflected surface therefore supports a real behavioral compatibility analysis rather than a name-only interface comparison.

---

# Pattern 22 — Spy

## Intent

Observe interactions with a real object without implementing a target-specific spy class.

## Complete source

```telos
from weave import Weave
from weave.testing import (
  CallLog,
  Spy,
)

class Mailer {
  mut _sent: Int

  init Self() {
    _sent = 0
  }

  send(
    _ address: String,
    body: String,
  ) -> Unit {
    _sent = _sent + 1
  }

  sent -> Int {
    _sent
  }
}

let target =
  Mailer()

let log =
  CallLog()

let mailer =
  Weave.of(target)
    .with(
      Spy(log)
    )
    .build

mailer.send(
  "ada@example.test",
  body: "Hello"
)

mailer.send(
  "grace@example.test",
  body: "Hi"
)

System.print(
  "\(target.sent)"
)

System.print(
  "\(log.timesCalled(#send(_, body)))"
)
```

## Why this test double is generic

The spy does not subclass `Mailer`.

It records:

```text
selector
fixed generic arguments
selected-arm arguments
result or failure
```

for arbitrary intercepted operations.

A single implementation can therefore spy on a calculator, repository, compiler service, domain aggregate, or remote client.

---

# Pattern 23 — Type-Safe Stub

## Intent

Replace selected operations with canned answers while allowing all other calls to continue normally.

## Complete source

```telos
from weave import Weave
from weave.testing import (
  Stubs,
  Stubbing,
)

class ExchangeRates {
  init Self() {}

  rate(
    _ pair: String,
  ) -> Float {
    // Imagine network access.
    1.234
  }

  source -> String {
    "live"
  }
}

let stubs =
  Stubs()

stubs.returning(
  #rate(_),
  1.5
)

let rates =
  Weave.of(
    ExchangeRates()
  )
    .with(
      Stubbing(stubs)
    )
    .build

let value =
  rates.rate(
    "EUR/USD"
  )

System.print(
  "\(value)"
)

// Unstubbed selector proceeds normally.
System.print(
  rates.source
)
```

## The important safety property

Internally a stub answer is heterogeneous:

```text
Any
```

The interceptor must prove:

```telos
answer is Arm::Result
```

before returning it.

If the configuration instead supplied:

```telos
"one point five"
```

for a `Float` arm, the test double raises a stub-type error instead of violating the method contract.

---

# Pattern 24 — Record / Replay Differential Testing

## Intent

Capture real calls against one implementation and replay them against another.

## Complete source

```telos
from weave import Weave
from weave.testing import (
  Divergence,
  Recording,
  Replay,
  Tape,
)

class OldPricing {
  init Self() {}

  price(
    _ quantity: Int,
  ) -> Int {
    quantity * 10
  }
}

class NewPricing {
  init Self() {}

  price(
    _ quantity: Int,
  ) -> Int {
    quantity * 10
  }
}

class BrokenPricing {
  init Self() {}

  price(
    _ quantity: Int,
  ) -> Int {
    quantity * 11
  }
}

let tape =
  Tape()

let old =
  Weave.of(
    OldPricing()
  )
    .with(
      Recording(tape)
    )
    .build

old.price(1)
old.price(2)
old.price(10)

let good =
  Replay.against(
    tape,
    NewPricing()
  )

System.print(
  "new implementation divergences: \(good.size)"
)

let bad =
  Replay.against(
    tape,
    BrokenPricing()
  )

System.print(
  "broken implementation divergences: \(bad.size)"
)

for divergence in bad {
  match divergence {
    Divergence::Value(
      selector,
      recorded,
      replayed,
    ) => {
      System.print(
        "\(selector): " +
        "\(recorded) != \(replayed)"
      )
    }

    _ => {
      System.print(
        "\(divergence)"
      )
    }
  }
}
```

## Why `Invocation.message` is important

The recorder can close over:

```telos
invocation.message
```

rather than reconstructing a future call from:

```text
string selector
List<Any>
```

The captured message retains the caller-side selector, argument contract, and expected result boundary.

This makes record/replay a first-class use of Telos's typed message model.

---

# Part IV — Surface Transformation

# Pattern 25 — Typed Adapter by Surface Transformation

## Intent

Transform the result type of every operation in an API without rewriting each member manually.

### Authoritative NEXT transformer model

The following example targets the ratified `Transformation` model. The current `weave` transformer implementation still reflects the earlier result-only `Rekey` design.

Suppose a repository throws errors:

```telos
protocol Repository {
  load(_ key: String) -> String
  save(_ key: String, value: String) -> Unit
}
```

We want another surface where every result becomes:

```text
Result<R, Error>
```

## Complete target-design source

```telos
from universe.proxy import Proxy
from universe.callable.transform import (
  Transformation,
  TransformSend,
)

type Same<T> = T
type Attempted<T> = Result<T, Error>

class Repository {
  _values: Map<String, String>

  init Self() {
    _values = Map<String, String>()
  }

  load(
    _ key: String,
  ) -> String {
    match _values.get(key) {
      Option::Some(value) => value

      Option::None => {
        throw Error(
          "missing \(key)"
        )
      }
    }
  }

  save(
    _ key: String,
    value: String,
  ) -> Unit {
    _values.insert(
      value,
      for: key
    )
  }
}

data CatchErrors()

impl<S> TransformSend<
  S,
  Same,
  Attempted
> for CatchErrors {
  transformSend<
    Site,
    ExposedArm
  >(
    around transformation:
      Transformation<
        S,
        Same,
        Attempted,
        Site,
        ExposedArm
      >
  ) -> Attempted<
    ExposedArm::Source::Result
  >
  {
    let arguments =
      transformation.arguments

    try {
      Result::Ok(
        transformation.proceed(
          with: arguments
        )
      )
    } catch error {
      Result::Error(error)
    }
  }
}

let raw =
  Repository()

let safe =
  Proxy.transforming<
    Repository::Surface,
    Same,
    Attempted
  >(
    raw,
    via: CatchErrors()
  )

safe.save(
  "answer",
  value: "42"
)

match safe.load("answer") {
  Result::Ok(value) => {
    System.print(value)
  }

  Result::Error(error) => {
    System.print(
      error.message
    )
  }
}

match safe.load("missing") {
  Result::Ok(value) => {
    System.print(value)
  }

  Result::Error(error) => {
    System.print(
      "handled: \(error.message)"
    )
  }
}
```

## Pattern interpretation

The adapter is not translating one nominal interface into another manually.

It is mapping the entire behavioral row:

```text
(...Pi...) -> R
```

to:

```text
(...Pi...) -> Result<R, Error>
```

Uniform type-level API transformations can therefore become library abstractions.

---

# Pattern 26 — Virtual Proxy / Lazy Surface Transformation

## Intent

Turn every operation result into a deferred computation.

Again, this uses the authoritative transforming-proxy model.

## Complete target-design source

```telos
from universe.proxy import Proxy
from universe.callable.transform import (
  Transformation,
  TransformSend,
)

type Same<T> = T
type Deferred<T> = () -> T

class Reports {
  mut _runs: Int

  init Self() {
    _runs = 0
  }

  generate(
    _ id: Int,
  ) -> String {
    _runs = _runs + 1
    "report:\(id):run:\(_runs)"
  }

  runs -> Int {
    _runs
  }
}

data Postpone()

impl<S> TransformSend<
  S,
  Same,
  Deferred
> for Postpone {
  transformSend<
    Site,
    ExposedArm
  >(
    around transformation:
      Transformation<
        S,
        Same,
        Deferred,
        Site,
        ExposedArm
      >
  ) -> Deferred<
    ExposedArm::Source::Result
  >
  {
    let continuation =
      transformation.continuation

    let arguments =
      transformation.arguments

    || {
      continuation.call(
        with: arguments
      )
    }
  }
}

let target =
  Reports()

let lazy =
  Proxy.transforming<
    Reports::Surface,
    Same,
    Deferred
  >(
    target,
    via: Postpone()
  )

let first =
  lazy.generate(10)

let second =
  lazy.generate(20)

// No target operation had to run merely to obtain the thunks.

System.print(
  first.call()
)

System.print(
  first.call()
)

System.print(
  second.call()
)

System.print(
  "\(target.runs)"
)
```

## The deeper point

This is a generalized Virtual Proxy:

```text
R
    becomes
() -> R
```

for every operation in the surface.

Because the continuation is repeatable, invoking the returned computation twice means two fresh target deliveries unless the transformer itself memoizes.

---

# Part V — Higher-Order Architectural Patterns

# Pattern 27 — Behavioral Membrane

## Intent

Combine authority restriction, interception, and behavioral adaptation into a controlled boundary around a powerful object.

## Complete source

This version uses stable attenuation and interception facilities. Error transformation can be inserted as another layer once the new transformer surface is fully migrated.

```telos
from universe.proxy import (
  Capability,
  Proxy,
)
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

protocol QueryApi {
  query(_ text: String) -> String
}

class Database {
  init Self() {}

  query(
    _ text: String,
  ) -> String {
    "result:\(text)"
  }

  execute(
    _ text: String,
  ) -> Unit {
    System.print(
      "executed \(text)"
    )
  }

  dropEverything() -> Unit {
    System.print(
      "DANGEROUS"
    )
  }
}

class Audit {
  _entries: List<String>

  init Self() {
    _entries = List<String>()
  }

  record(
    _ value: String,
  ) -> Unit {
    _entries.append(value)
  }

  entries -> List<String> {
    _entries
  }
}

data Audited(_ audit: Audit)

impl<S> Intercept<S> for Audited {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    self.audit.record(
      "\(invocation.selector)"
    )

    invocation.proceed()
  }
}

class Membrane {
  Self.wrap(
    _ target: QueryApi,
    audit: Audit,
  ) -> QueryApi::Surface {
    Proxy(
      of: target,
      via: Audited(audit)
    )
  }
}

let database =
  Database()

let restricted =
  Capability.attenuate<
    QueryApi,
    Database
  >(
    database
  )

let audit =
  Audit()

let pluginDatabase =
  Membrane.wrap(
    restricted,
    audit: audit
  )

System.print(
  pluginDatabase.query(
    "select users"
  )
)

let dynamic: Dynamic =
  pluginDatabase

let escaped =
  (|| {
    dynamic.dropEverything()
  }).attempt().isErr

System.print(
  "authority escape rejected: \(escaped)"
)

for entry in audit.entries {
  System.print(
    "audit: \(entry)"
  )
}
```

## Membrane composition

The important structure is:

```text
Database
   ↓
Capability.attenuate<QueryApi>
   ↓
Audit proxy
   ↓
untrusted consumer
```

The consumer cannot escape the closed capability merely because the outer object supports reflection or Dynamic sending.

---

# Pattern 28 — Selector-Indexed Policy Object

## Intent

Represent operational policy as data indexed by semantic selector patterns.

## Complete source

```telos
from universe.proxy import Proxy
from universe.selector import (
  Selector,
  SelectorPattern,
)
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

data OperationPolicy(
  pattern: SelectorPattern,
  maxCalls: Int,
)

class PolicyTable {
  _rules: List<OperationPolicy>
  _counts: Map<Selector, Int>

  init Self() {
    _rules = List<OperationPolicy>()
    _counts = Map<Selector, Int>()
  }

  add(
    _ policy: OperationPolicy,
  ) -> PolicyTable {
    _rules.append(policy)
    self
  }

  admit(
    _ selector: Selector,
  ) -> Bool {
    for rule in _rules {
      if rule.pattern.matches(
        selector
      ) {
        let used =
          _counts.get(selector)
            .unwrapOr(0)

        if used >= rule.maxCalls {
          return false
        }

        _counts.insert(
          used + 1,
          for: selector
        )

        return true
      }
    }

    true
  }
}

data PolicyGate(
  _ policies: PolicyTable,
)

impl<S> Intercept<S> for PolicyGate {
  intercept<Site, Arm>(
    around invocation:
      Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    if not self.policies.admit(
      invocation.selector
    ) {
      throw Error(
        "\(invocation.selector): " +
        "policy denied call"
      )
    }

    invocation.proceed()
  }
}

class Api {
  init Self() {}

  read(
    _ key: String,
  ) -> String {
    "value:\(key)"
  }

  delete(
    _ key: String,
  ) -> Unit {
    ()
  }
}

let policies =
  PolicyTable()
    .add(
      OperationPolicy(
        pattern:
          SelectorPattern.from(
            #read(_)
          ),
        maxCalls: 3
      )
    )
    .add(
      OperationPolicy(
        pattern:
          SelectorPattern.from(
            #delete(_)
          ),
        maxCalls: 1
      )
    )

let api =
  Proxy(
    of: Api(),
    via: PolicyGate(policies)
  )

api.read("a")
api.read("a")
api.read("a")

let rejectedRead =
  (|| {
    api.read("a")
  }).attempt().isErr

api.delete("a")

let rejectedDelete =
  (|| {
    api.delete("b")
  }).attempt().isErr

System.print(
  "\(rejectedRead)"
)

System.print(
  "\(rejectedDelete)"
)
```

## Generalization

The policy record can grow to include:

```text
timeout
retry class
authorization role
cacheability
audit level
rate limit
idempotency
transaction mode
```

The operation key remains a semantic selector or selector pattern rather than a framework-specific string route.

---

# Pattern 29 — Authorization Aspect

## Intent

Centralize access control without embedding policy tests in every domain method.

## Complete source

```telos
from universe.proxy import Proxy
from universe.selector import Selector
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

data Role {
  Reader
  Writer
  Admin
}

data Actor(
  name: String,
  role: Role,
)

class Authorization {
  require(
    _ actor: Actor,
    selector: Selector,
  ) -> Unit {
    let allowed =
      if selector == #read(_) {
        true
      } else {
        if selector == #write(_, value) {
          actor.role == Role::Writer
            or actor.role == Role::Admin
        } else {
          if selector == #destroy() {
            actor.role == Role::Admin
          } else {
            false
          }
        }
      }

    if not allowed {
      throw Error(
        "\(actor.name) may not invoke \(selector)"
      )
    }
  }
}

data Access(
  actor: Actor,
  authorization: Authorization,
)

impl<S> Intercept<S> for Access {
  intercept<Site, Arm>(
    around invocation:
      Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    self.authorization.require(
      self.actor,
      selector: invocation.selector
    )

    invocation.proceed()
  }
}

class Store {
  _values: Map<String, String>

  init Self() {
    _values = Map<String, String>()
  }

  read(
    _ key: String,
  ) -> String {
    _values.get(key).unwrapOr("")
  }

  write(
    _ key: String,
    value: String,
  ) -> Unit {
    _values.insert(
      value,
      for: key
    )
  }

  destroy() -> Unit {
    _values.clear
  }
}

let actor =
  Actor(
    name: "alice",
    role: Role::Writer
  )

let store =
  Proxy(
    of: Store(),
    via: Access(
      actor: actor,
      authorization: Authorization()
    )
  )

store.write(
  "answer",
  value: "42"
)

System.print(
  store.read("answer")
)

let rejected =
  (|| {
    store.destroy()
  }).attempt().isErr

System.print(
  "\(rejected)"
)
```

## Design note

Authorization and attenuation solve different problems.

Authorization asks:

> Is this particular call permitted right now?

Attenuation asks:

> Should this operation exist in the recipient's authority surface at all?

Security-sensitive architecture can use both:

```text
closed capability
+
per-call policy
```

---

# Pattern 30 — Transaction Boundary / Unit of Work

## Intent

Place transaction lifecycle around domain operations without forcing each domain method to manage transactions.

## Complete source

```telos
from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

class Transaction {
  mut _committed: Bool
  mut _rolledBack: Bool

  init Self() {
    _committed = false
    _rolledBack = false
  }

  commit() -> Unit {
    _committed = true
  }

  rollback() -> Unit {
    _rolledBack = true
  }

  committed -> Bool {
    _committed
  }

  rolledBack -> Bool {
    _rolledBack
  }
}

class Database {
  _transactions: List<Transaction>

  init Self() {
    _transactions = List<Transaction>()
  }

  begin() -> Transaction {
    let transaction =
      Transaction()

    _transactions.append(
      transaction
    )

    transaction
  }

  transactions -> List<Transaction> {
    _transactions
  }
}

data Transactional(
  _ database: Database,
)

impl<S> Intercept<S> for Transactional {
  intercept<Site, Arm>(
    around invocation:
      Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let transaction =
      self.database.begin()

    try {
      let result =
        invocation.proceed()

      transaction.commit()
      result
    } catch error {
      transaction.rollback()
      throw error
    }
  }
}

class Orders {
  init Self() {}

  place(
    _ id: Int,
  ) -> String {
    "order:\(id)"
  }

  fail(
    _ id: Int,
  ) -> String {
    throw Error(
      "order rejected"
    )
  }
}

let database =
  Database()

let orders =
  Proxy(
    of: Orders(),
    via: Transactional(
      database
    )
  )

System.print(
  orders.place(10)
)

let failed =
  (|| {
    orders.fail(20)
  }).attempt().isErr

System.print(
  "\(failed)"
)

for transaction in database.transactions {
  System.print(
    "commit=\(transaction.committed), " +
    "rollback=\(transaction.rolledBack)"
  )
}
```

## Caution

Transactions are not automatically compositional.

A production interceptor must define what happens when intercepted operations nest:

```text
start another transaction?
join existing?
create savepoint?
require-new?
forbid nesting?
```

Interception makes the boundary reusable; it does not decide the database semantics.

---

# Pattern 31 — Single-Flight / Request Coalescing

## Intent

Ensure equivalent concurrent requests share one in-flight computation.

Unlike memoization, the result need not remain cached after completion.

## Complete source

This example uses Telos `Future<T>` as the shared in-flight value.

```telos
from universe.concurrency.future import Future

class Loader {
  mut _calls: Int

  init Self() {
    _calls = 0
  }

  load(
    _ key: String,
  ) -> Future<String> {
    _calls = _calls + 1

    Future.async<String>(
      || {
        "value:\(key)"
      }
    )
  }

  calls -> Int {
    _calls
  }
}

class SingleFlight {
  _loader: Loader
  _inFlight: Map<String, Future<String>>

  init Self(
    _ loader: Loader,
  ) {
    _loader = loader
    _inFlight =
      Map<String, Future<String>>()
  }

  load(
    _ key: String,
  ) -> Future<String> {
    match _inFlight.get(key) {
      Option::Some(existing) => {
        existing
      }

      Option::None => {
        let future =
          _loader.load(key)

        _inFlight.insert(
          future,
          for: key
        )

        future
          .map<String>(
            |value| {
              _inFlight.remove(key)
              value
            }
          )
          .catch(
            |error| {
              _inFlight.remove(key)
              throw error
            }
          )
      }
    }
  }
}

let loader =
  Loader()

let coalesced =
  SingleFlight(loader)

let first =
  coalesced.load("users")

let second =
  coalesced.load("users")

let values =
  Future.all<String>(
    List<Future<String>>(
      first,
      second
    )
  ).await

System.print(
  "\(values.at(0))"
)

System.print(
  "\(values.at(1))"
)

System.print(
  "real loads: \(loader.calls)"
)
```

## Interception generalization

A generic `SingleFlight` interceptor can key operations by:

```text
selector
fixed G
selected Arm::Arguments
```

and hold:

```text
Future<Arm::Result>
```

behind type-erased storage with reified validation on lookup.

That is the interception analogue of `Memoize`, except completed entries are removed rather than retained.

---

# Pattern 32 — Behavior-Oriented Dependency Injection

## Intent

Depend on structural behavior rather than concrete implementation classes.

## Complete source

```telos
protocol UserStore {
  find(
    _ id: Int,
  ) -> String

  save(
    _ id: Int,
    name: String,
  ) -> Unit
}

class MemoryUsers {
  _users: Map<Int, String>

  init Self() {
    _users = Map<Int, String>()
  }

  find(
    _ id: Int,
  ) -> String {
    _users.get(id).unwrapOr("")
  }

  save(
    _ id: Int,
    name: String,
  ) -> Unit {
    _users.insert(
      name,
      for: id
    )
  }
}

class UserService {
  _store: UserStore

  init Self(
    _ store: UserStore,
  ) {
    _store = store
  }

  register(
    _ id: Int,
    name: String,
  ) -> Unit {
    _store.save(
      id,
      name: name
    )
  }

  display(
    _ id: Int,
  ) -> String {
    _store.find(id)
  }
}

let service =
  UserService(
    MemoryUsers()
  )

service.register(
  10,
  name: "Ada"
)

System.print(
  service.display(10)
)
```

The injected object could instead be:

```text
real database
attenuated capability
proxy with metrics
recording proxy
stub
remote adapter
transactional wrapper
```

without changing `UserService`, provided the object satisfies `UserStore`.

---

# Pattern 33 — Interface Segregation as Authority Segregation

## Intent

Turn a narrow dependency protocol into an actual runtime authority boundary.

## Complete source

```telos
from universe.proxy import Capability

protocol Reader {
  get(_ key: String) -> String
}

protocol Writer {
  put(
    _ key: String,
    value: String,
  ) -> Unit
}

class Storage {
  _values: Map<String, String>

  init Self() {
    _values = Map<String, String>()
  }

  get(
    _ key: String,
  ) -> String {
    _values.get(key).unwrapOr("")
  }

  put(
    _ key: String,
    value: String,
  ) -> Unit {
    _values.insert(
      value,
      for: key
    )
  }

  clearAll() -> Unit {
    _values.clear
  }
}

class Reporter {
  _reader: Reader

  init Self(
    _ reader: Reader,
  ) {
    _reader = reader
  }

  report(
    _ key: String,
  ) -> String {
    "report:\(_reader.get(key))"
  }
}

let storage =
  Storage()

storage.put(
  "answer",
  value: "42"
)

let reader =
  Capability.attenuate<
    Reader,
    Storage
  >(
    storage
  )

let reporter =
  Reporter(reader)

System.print(
  reporter.report("answer")
)
```

## Architectural equation

Classical Interface Segregation says:

```text
Reporter depends only on Reader.
```

Capability attenuation adds:

```text
Reporter receives an object that possesses only Reader authority.
```

The principle moves from design guidance into runtime structure.

---

# Pattern 34 — Compile-Time Façade by Forwarding

## Intent

Expose a stable façade over another component without manually repeating every member.

Telos has a source-level forwarding construct:

```telos
forward S to member
```

which generates ordinary proven sends.

## Complete source

```telos
protocol UserApi {
  find(
    _ id: Int,
  ) -> String

  create(
    _ name: String,
  ) -> Int
}

class Users {
  _next: Int
  _users: Map<Int, String>

  init Self() {
    _next = 1
    _users = Map<Int, String>()
  }

  find(
    _ id: Int,
  ) -> String {
    _users.get(id).unwrapOr("")
  }

  create(
    _ name: String,
  ) -> Int {
    let id = _next
    _next = _next + 1

    _users.insert(
      name,
      for: id
    )

    id
  }
}

class ApplicationFacade {
  private let users: UserApi

  init Self(
    _ users: UserApi,
  ) {
    self.users = users
  }

  forward UserApi to users

  health -> String {
    "ok"
  }
}

let facade =
  ApplicationFacade(
    Users()
  )

let id =
  facade.create(
    "Ada"
  )

System.print(
  facade.find(id)
)

System.print(
  facade.health
)
```

## Why compile-time forwarding is distinct from interception

Forwarding generates ordinary methods that perform proven sends.

It is suitable for:

```text
façades
delegation
composition
prototype-like extension
```

when no runtime mediation is required.

Interception is suitable when every call must pass through runtime policy.

---

# Pattern 35 — Typed Prototype-Like Delegation

## Intent

Build objects by extending another object's behavior rather than subclassing it.

Telos does not need an alternative dynamic object model to obtain prototype-like reuse. Structural protocols plus compile-time forwarding already support a useful typed form of delegation.

## Complete source

```telos
protocol Named {
  name -> String
  describe() -> String
}

class BasePrototype {
  _name: String

  init Self(
    name: String,
  ) {
    _name = name
  }

  name -> String {
    _name
  }

  describe() -> String {
    "object:\(_name)"
  }
}

class CountedPrototype {
  private let parent: Named
  mut _count: Int

  init Self(
    parent: Named,
  ) {
    self.parent = parent
    _count = 0
  }

  forward Named to parent

  increment() -> Int {
    _count = _count + 1
    _count
  }

  count -> Int {
    _count
  }
}

let base =
  BasePrototype(
    name: "prototype"
  )

let counted =
  CountedPrototype(
    parent: base
  )

System.print(
  counted.name
)

System.print(
  counted.describe()
)

System.print(
  "\(counted.increment())"
)

System.print(
  "\(counted.increment())"
)

System.print(
  "\(counted.count)"
)
```

The resulting behavioral shape is conceptually:

```text
name -> String
describe() -> String
increment() -> Int
count -> Int
```

without `CountedPrototype` inheriting from `BasePrototype`.

This is a statically tractable form of prototype-style behavioral extension.

A richer future prototype package could make construction data-driven while retaining the same underlying principles:

```text
surface derivation
delegation
callable members
typed forwarding
reflection
```

---

# Pattern 36 — Dynamic Configuration inside a Static Behavioral Envelope

## Intent

Select implementations and policies at runtime while preserving a statically meaningful protocol at the boundary.

This pattern is the broader architectural synthesis of the previous chapters.

## Complete source

```telos
from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

protocol SearchApi {
  search(
    _ query: String,
  ) -> List<String>
}

class LocalSearch {
  init Self() {}

  search(
    _ query: String,
  ) -> List<String> {
    let results =
      List<String>()

    results.append(
      "local:\(query)"
    )

    results
  }
}

class RemoteSearch {
  init Self() {}

  search(
    _ query: String,
  ) -> List<String> {
    let results =
      List<String>()

    results.append(
      "remote:\(query)"
    )

    results
  }
}

class TraceLog {
  _entries: List<String>

  init Self() {
    _entries =
      List<String>()
  }

  append(
    _ value: String,
  ) -> Unit {
    _entries.append(value)
  }

  entries -> List<String> {
    _entries
  }
}

data Trace(
  _ log: TraceLog,
)

impl<S> Intercept<S> for Trace {
  intercept<Site, Arm>(
    around invocation:
      Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    self.log.append(
      "\(invocation.selector)"
    )

    invocation.proceed()
  }
}

class SearchFactory {
  Self.make(
    remote: Bool,
    traced: Bool,
    log: TraceLog,
  ) -> SearchApi {
    let target: SearchApi =
      if remote {
        RemoteSearch()
      } else {
        LocalSearch()
      }

    if traced {
      // Helper boundary keeps the promised surface fixed.
      SearchFactory.traced(
        target,
        log: log
      )
    } else {
      target
    }
  }

  Self.traced(
    _ target: SearchApi,
    log: TraceLog,
  ) -> SearchApi::Surface {
    Proxy(
      of: target,
      via: Trace(log)
    )
  }
}

let log =
  TraceLog()

let search: SearchApi =
  SearchFactory.make(
    remote: true,
    traced: true,
    log: log
  )

for result in search.search(
  "typed dispatch"
) {
  System.print(result)
}

for entry in log.entries {
  System.print(
    "trace: \(entry)"
  )
}
```

## The principle

The dynamic choices are:

```text
local versus remote implementation
traced versus untraced execution
```

The static envelope remains:

```telos
SearchApi
```

This is an important Telos interpretation of dynamic behavior:

> runtime choice does not require static ignorance.

---

# Part VI — Composite Patterns

Individual patterns become substantially more interesting when combined. Telos's main advantage is not that it implements isolated GoF recipes more concisely; it is that the same semantic substrate allows patterns to compose without each framework inventing a new invocation model.

# Pattern 37 — Secure Audited Service Capability

## Intent

Combine least authority, runtime revocation, and auditing.

## Complete source

```telos
from universe.proxy import (
  Capability,
  Proxy,
)
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)

protocol AccountReader {
  balance(
    _ id: String,
  ) -> Int
}

class Accounts {
  _balances: Map<String, Int>

  init Self() {
    _balances = Map<String, Int>()
  }

  balance(
    _ id: String,
  ) -> Int {
    _balances.get(id).unwrapOr(0)
  }

  deposit(
    _ id: String,
    amount: Int,
  ) -> Int {
    let next =
      self.balance(id) + amount

    _balances.insert(
      next,
      for: id
    )

    next
  }
}

class SecurityState {
  mut _revoked: Bool
  _audit: List<String>

  init Self() {
    _revoked = false
    _audit = List<String>()
  }

  revoke() -> Unit {
    _revoked = true
  }

  revoked -> Bool {
    _revoked
  }

  record(
    _ message: String,
  ) -> Unit {
    _audit.append(message)
  }

  audit -> List<String> {
    _audit
  }
}

data SecurityBoundary(
  _ state: SecurityState,
)

impl<S> Intercept<S> for SecurityBoundary {
  intercept<Site, Arm>(
    around invocation:
      Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    if self.state.revoked {
      throw Error(
        "capability revoked"
      )
    }

    self.state.record(
      "\(invocation.selector)"
    )

    invocation.proceed()
  }
}

class Boundary {
  Self.secure(
    _ reader: AccountReader,
    state: SecurityState,
  ) -> AccountReader::Surface {
    Proxy(
      of: reader,
      via: SecurityBoundary(
        state
      )
    )
  }
}

let accounts =
  Accounts()

accounts.deposit(
  "alice",
  amount: 100
)

let restricted =
  Capability.attenuate<
    AccountReader,
    Accounts
  >(
    accounts
  )

let security =
  SecurityState()

let reader =
  Boundary.secure(
    restricted,
    state: security
  )

System.print(
  "\(reader.balance("alice"))"
)

security.revoke()

let denied =
  (|| {
    reader.balance("alice")
  }).attempt().isErr

System.print(
  "\(denied)"
)

for entry in security.audit {
  System.print(entry)
}
```

The outer security policy cannot increase authority removed by the inner attenuation layer.

That monotonicity is exactly what one wants from a security membrane.

---

# Pattern 38 — Observable Command Architecture

## Intent

Combine command dispatch, typed interception, metrics, and replay.

## Complete source

```telos
from weave import (
  Handles,
  Registry,
  Weave,
)
from weave.testing import (
  Recording,
  Tape,
)

class Increment {
  _amount: Int

  init Self(
    amount: Int,
  ) {
    _amount = amount
  }

  amount -> Int {
    _amount
  }
}

class Counter {
  mut _value: Int

  init Self() {
    _value = 0
  }

  increment(
    _ amount: Int,
  ) -> Int {
    _value = _value + amount
    _value
  }

  value -> Int {
    _value
  }
}

class Commands {
  _counter: Counter::Surface

  init Self(
    _ counter: Counter::Surface,
  ) {
    _counter = counter
  }

  @Handles
  increment(
    _ command: Increment,
  ) -> Int {
    _counter.increment(
      command.amount
    )
  }
}

let tape =
  Tape()

let counter =
  Weave.of(
    Counter()
  )
    .with(
      Recording(tape)
    )
    .build

let bus =
  Registry.standard.discover(
    Commands(counter)
  )

let first: Int =
  bus.dispatch<
    Increment,
    Int
  >(
    Increment(
      amount: 10
    )
  )

let second: Int =
  bus.dispatch<
    Increment,
    Int
  >(
    Increment(
      amount: 32
    )
  )

System.print(
  "\(first)"
)

System.print(
  "\(second)"
)

System.print(
  "recorded target calls: \(tape.size)"
)
```

This cleanly separates:

```text
domain commands
handler discovery
domain target
behavioral observation
replayability
```

without requiring a single giant application framework.

---

# Pattern 39 — Behavioral Migration Harness

## Intent

Establish both structural and behavioral confidence before replacing one implementation with another.

## Complete source

```telos
from weave import (
  Mirror,
  SurfaceCompat,
  Viewer,
  Weave,
)
from weave.testing import (
  Recording,
  Replay,
  Tape,
)

class OldEngine {
  init Self() {}

  evaluate(
    _ value: Int,
  ) -> Int {
    value * 2
  }
}

class NewEngine {
  init Self() {}

  evaluate(
    _ value: Int,
  ) -> Int {
    value + value
  }
}

let compatibility =
  SurfaceCompat.between(
    Mirror.reflect<OldEngine>()
      .descriptor,
    Mirror.reflect<NewEngine>()
      .descriptor,
    viewer: Viewer.library
  )

if not compatibility.isCompatible {
  throw Error(
    compatibility.render
  )
}

let tape =
  Tape()

let old =
  Weave.of(
    OldEngine()
  )
    .with(
      Recording(tape)
    )
    .build

old.evaluate(1)
old.evaluate(10)
old.evaluate(100)
old.evaluate(-5)

let divergences =
  Replay.against(
    tape,
    NewEngine()
  )

if divergences.size > 0 {
  throw Error(
    "replacement diverged " +
    "\(divergences.size) times"
  )
}

System.print(
  "replacement structurally and behaviorally accepted"
)
```

## Two different claims

The surface compatibility test establishes approximately:

> The candidate supports the required behavioral contracts.

Replay establishes:

> For this recorded workload, the candidate behaved the same.

Neither subsumes the other.

Together they form a much stronger migration gate.

---

# Part VII — A Unifying Interpretation

The examples above can be organized by the transformation they perform over behavior.

## Surface-preserving execution decorators

These have the conceptual form:

```text
S -> S
```

Examples include:

```text
logging
tracing
timing
retry
circuit breaking
authorization
contracts
transactions
memoization
spies
recording
revocation
rate limiting
```

Their common abstraction is:

```telos
Intercept<S>
```

The handler is parametric over:

```text
Site
Arm
```

and must produce:

```text
Arm::Result
```

That is why one implementation can cover a heterogeneous surface without weakening its individual methods.

## Surface transformers

These have the form:

```text
S -> F(S)
```

or more precisely:

```text
TransformedSurface<S, FA, FR>
```

They can express uniform API transformations such as:

```text
R -> Result<R, Error>
R -> Option<R>
R -> () -> R
R -> (R, Duration)

Box<T> -> T
Json<T> -> T
Validated<T> -> T
```

across every mapped operation.

This is substantially more powerful than classical Decorator because the public API itself changes in a type-directed way.

## Surface restriction and synthesis

These have the form:

```text
T -> S
```

Examples include:

```text
Capability.attenuate
generated Proxy
compile-time forwarding
façades
delegating prototype-like objects
```

The behavioral surface becomes the shape of the produced object, not merely an interface annotation attached to the original nominal receiver.

## Reflective behavior interpretation

These operate on reified semantic objects:

```text
TypeDescriptor
SurfaceDescriptor
MethodTable
DynamicMethod
Message<TSel,A,R>
```

and enable:

```text
command buses
multimethods
event dispatch
plugin discovery
snapshot inspection
compatibility analysis
record/replay
dynamic composites
failover
```

The recurring design rule is:

> Use reflection to discover behavior, but cross into execution through a checked or proven invocation mechanism.

That prevents “reflection” from becoming synonymous with “unchecked.”

---

# The Most Important Design Pattern in Telos

There is a pattern behind all the patterns.

Call it **Typed Behavioral Mediation**.

The participants are:

```text
Surface S
    what behavior is promised

Site
    what the caller knows

Arm
    what dispatch selected

Invocation<S, Site, Arm>
    the mediation capability

Proceed<S, Arm>
    repeatable live continuation

Proxy
    generated implementation of S

Message<TSel,A,R>
    reified receiver-independent send

TypeDescriptor
    reified semantic type

DynamicMethod
    checked executable reflection
```

The canonical structure is:

```text
caller
  |
  | proven or checked call contract
  v
generated behavioral boundary
  |
  | route resolution
  v
selected Arm
  |
  | typed Invocation
  v
policy / decorator / aspect
  |
  | zero or more live proceeds
  v
target
```

What makes this pattern unusually expressive is that the mediation layer receives enough information to distinguish:

```text
what operation the caller requested
what the caller believed its types to be
what generic arguments were already fixed
which route arm actually won
what argument contract that arm declares
what result that arm is allowed to produce
```

while remaining unable to forge arbitrary result values.

That is the key abstraction on which `weave` should continue to build.

---

# Designing Telos Libraries with These Patterns

A good Telos library should follow several principles.

First, **prefer structural behavioral dependencies over unnecessary nominal dependencies**. If a component needs only `read`, do not require the database class.

Second, **attenuate at authority boundaries**. A narrow static annotation is not the same as a narrow capability.

Third, **use interception when the public surface remains unchanged**.

Fourth, **use transformation when argument or result types themselves change**.

Fifth, **use compile-time forwarding for straightforward delegation** rather than reflection.

Sixth, **use native typed route sets when dispatch belongs naturally to a receiver**, and use first-class `Multimethod` objects when the dispatch relation should itself be independently extensible data.

Seventh, **erase only where heterogeneity actually requires erasure**. A registry may internally store `Any`; that does not mean its external call boundary should become `Dynamic`.

Eighth, **retain `Message` rather than reconstructing calls from strings and arbitrary arrays** when calls need to escape, replay, forward, or cross a dynamic boundary.

Ninth, **keep reflection descriptive until explicit execution is required**. A `DynamicMethod` invocation should be intentional.

Tenth, **treat generated surfaces as real objects with honest identity**, not as magical aliases for hidden targets.

---

# Closing Perspective

The classical design-pattern literature arose partly because mainstream object-oriented languages had relatively rigid mechanisms:

```text
single dispatch
nominal interfaces
inheritance
object composition
```

Developers repeatedly reconstructed higher-order behavioral abstractions from those primitives.

Telos has a different opportunity.

Its fundamental vocabulary already contains:

```text
structural behavioral surfaces
typed multi-arm dispatch
reified caller contracts
selected-arm evidence
typed interception
repeatable continuations
generated proxy types
runtime capability attenuation
semantic type reflection
checked reflective invocation
first-class messages
typed attributes
compile-time forwarding
```

Consequently many design patterns can be expressed one level higher.

A Decorator is not necessarily another class implementing the same interface.

It can be:

```text
Intercept<S>
```

A Protection Proxy is not merely an object that checks permissions.

It can be:

```text
Capability.attenuate<S>
```

A Visitor need not require `accept`.

It can be a native route set or first-class multimethod.

A Command Bus need not be a dictionary of erased handlers.

It can be reflected `DynamicMethod` bindings selected through the semantic subtype lattice.

A test spy need not subclass the target.

It can intercept an arbitrary surface.

A migration test need not compare only nominal interfaces.

It can compare semantic surfaces and replay reified calls.

An adapter need not manually reproduce twenty methods.

It can map an entire behavioral surface through type functions.

The result is a language in which design patterns increasingly become **ordinary typed composition over behavior**.

That is the direction worth preserving.

The goal should not be to add language syntax for every pattern in this book. The stronger achievement is to make the language primitives rich enough that the patterns become small, comprehensible Telos libraries whose safety follows from the same type, dispatch, reflection, and authority model as ordinary code.