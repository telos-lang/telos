# Pattern 2 — Typed Aspect-Oriented Programming

## Intent

Apply cross-cutting concerns such as tracing, auditing, metrics, policy enforcement, and diagnostics across a whole behavioral surface.

Unlike traditional AOP, Telos does not require a second pointcut language or an unchecked invocation envelope.

## Complete source

```telos
from universe.proxy import Proxy
from universe.callable.dispatch import (
  CallSite,
  Intercept,
  Intercepted,
  Invocation,
)
from universe.reflect.type_descriptor import TypeDescriptor

protocol BankApi {
  deposit(_ id: String, amount: Int) -> Int
  balance(_ id: String) -> Int
}

class Bank {
  _balances: MutMap<String, Int>

  init Self() {
    _balances = MutMap<String, Int>()
  }

  deposit(_ id: String, amount: Int) -> Int {
    let next = _balances.get(id).unwrapOr(0) + amount
    _balances.insert(next, for: id)
    next
  }

  balance(_ id: String) -> Int {
    _balances.get(id).unwrapOr(0)
  }
}

class AuditLog {
  events: List<String>

  init Self() {
    _events = List<String>()
  }

  record(_ text: String) -> Unit {
    _events.append(text)
  }
}

data Auditing(_ audit: AuditLog)

impl<S> Intercept<S> for Auditing {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let message = invocation.message

    self.audit.record(
      "call \(invocation.selector) " +
      "expects \(message.expects) " +
      "selected \(TypeDescriptor.reflect<Arm::Result>())"
    )

    let result = invocation.proceed()

    self.audit.record(
      "returned \(invocation.selector)"
    )

    result
  }
}

class Aspects {
  Self.bank(
    _ target: BankApi,
    via interceptor: Auditing,
  ) -> BankApi::Surface {
    Proxy(of: target, via: interceptor)
  }
}

let audit = AuditLog()
let bank = Aspects.bank(Bank(), via: Auditing(audit))

bank.deposit("alice", amount: 100)
bank.deposit("alice", amount: 25)

System.print("\(bank.balance("alice"))")

for event in audit.events {
  System.print(event)
}
```

## Analysis

The aspect can observe three different levels of information:

```text
invocation.selector
    exact operation identity

invocation.message
    caller-visible argument/result contract

Arm
    actual runtime-selected implementation contract
```

That is richer than a Java-style:

```java
Method method;
Object[] args;
Object result;
```

because caller contract and runtime specialization remain distinct.

A tracing system can therefore report:

```text
caller expected: Number
selected arm:    Int
```

without inventing either fact after the call has been erased.

