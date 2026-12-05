# Confinement is not transitive

**Guide 13.6 · authority graphs, returned values and membranes**

`Capability.attenuate` confines calls made *on the generated capability*. It does not recursively rewrite the authority carried by every value that can be reached through an admitted operation.

That boundary is essential to understand before calling an application "least authority."

## A complete example

```telos
from universe.proxy import Capability

class Account {
  mut _balance: Int

  init Self(_ balance: Int) {
    _balance = balance
  }

  balance() -> Int {
    _balance
  }

  deposit(_ amount: Int) -> Unit {
    _balance = _balance + amount
  }
}

protocol DirectoryReader {
  primary() -> Account
}

class Directory {
  _primary: Account

  init Self(_ primary: Account) {
    _primary = primary
  }

  primary() -> Account {
    _primary
  }

  replace(_ account: Account) -> Unit {
    _primary = account
  }
}

let account = Account(40)
let directory = Directory(account)

let reader =
  Capability.attenuate<DirectoryReader, Directory>(directory)

let returned = reader.primary()
returned.deposit(2)

let balance = returned.balance()
```

Complete source: [`examples/non-transitive-confinement/main.telos`](examples/non-transitive-confinement/main.telos).

The generated `DirectoryReader` capability omits `Directory.replace(_)`. That is real confinement of the directory receiver.

But `primary()` returns an `Account`. The returned value is the original account object, and its own authority has not been attenuated merely because it crossed through an attenuated directory.

## Draw the authority graph

```text
DirectoryReader capability
        |
        | primary()
        v
      Account
      |     |
      |     '-- deposit(_)
      '-- balance()
```

Receiver attenuation says:

```text
"these are the operations you can invoke on this generated receiver"
```

It does not say:

```text
"every object reachable from those operations is recursively restricted"
```

## Arguments and callbacks create the same problem

Authority can cross a boundary in several directions:

```text
caller
  |
  | arguments / callbacks
  v
restricted service
  |
  | results / errors / nested services
  v
caller
```

A callback may carry authority back into trusted code. A returned object may expose mutation. An error or descriptor may reveal information the boundary intended to hide. These are application-level authority-graph questions.

## Behavioral membranes

A **membrane** is a policy that mediates capability-valued traffic across a boundary instead of restricting only the outer receiver.

A membrane may need to:

- wrap returned capabilities;
- wrap or constrain callbacks and capability-valued arguments;
- preserve identity relationships so the same underlying object maps consistently;
- sanitize errors or reflective information;
- define termination and aliasing behavior.

That is substantially more than calling `Capability.attenuate` once.

The pattern-level treatment belongs in [Behavioral Membrane](../../patterns/capabilities/authority-delegation/behavioral-membrane.md).

## What attenuation still guarantees

On the attenuated object itself:

- omitted extension selectors have no forwarding route;
- erasure to `Dynamic` does not recover those routes;
- reflection observes the generated capability rather than unwrapping the hidden target;
- reserved root operations remain local to the generated object.

The non-transitive rule identifies where the boundary ends; it does not weaken that receiver boundary.

## Practical review question

Whenever you issue a capability, ask:

> What other capabilities can be reached through every admitted argument, result, callback and error path?

If the answer includes more authority than intended, attenuate those values independently or introduce a membrane/policy layer that mediates them.

That question is often more useful than asking whether the top-level protocol "looks read-only."
