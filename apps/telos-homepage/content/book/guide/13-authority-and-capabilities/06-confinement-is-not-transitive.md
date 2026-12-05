# Confinement is not transitive

**Guide 13.6 · an attenuated receiver is a boundary, not a recursive sandbox**

Runtime attenuation gives a strong guarantee about **one generated receiver**:

> operations omitted from that receiver's generated surface are not available through that receiver, even after erasure to `Dynamic`.

It does not give a different, much stronger guarantee:

> every object reachable through admitted calls is recursively stripped of authority.

Those are different properties.

---

# A returned object can carry its own authority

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

The attenuation does exactly what it promises:

```text
DirectoryReader capability
    primary()      ✓
    replace(_)     ✗
```

But `primary()` returns the original `Account` object.

That object still has:

```text
Account
    balance()      ✓
    deposit(_)     ✓
```

So the authority graph is:

```text
generated DirectoryReader capability
             │
             │ primary()
             ▼
          Account
          ├── balance()
          └── deposit(_)
```

The first boundary is sound. It simply ends at the returned `Account`.

---

# Think in authority graphs, not interface names

A protocol name such as `Reader`, `ReadOnlyRepository` or `SafeService` is not a proof that the entire reachable graph is read-only or safe.

The actual question is:

```text
what identity-bearing capabilities can be reached
from every admitted operation?
```

For each operation, inspect:

- capability-valued arguments;
- returned objects;
- callbacks;
- closures;
- nested services;
- exceptions/errors that embed objects;
- reflection/descriptors;
- global/native resources used internally.

This is why capability design is naturally graph-shaped.

---

# Arguments can import authority

Suppose a restricted service accepts a callback:

```text
caller ── callback capability ──► restricted service
```

The callback may let trusted service code perform actions in the caller's authority domain.

That can be intended. It can also be an authority leak if the service stores or invokes the callback outside the expected scope.

The outer receiver's attenuation does not alter the callback.

---

# Results can export authority

The previous `Account` example demonstrates the opposite direction:

```text
restricted service ── returned Account capability ──► caller
```

If the return type itself carries broad authority, the caller receives it.

A read-only outer protocol does not automatically rewrite broad return values into read-only nested capabilities.

---

# Calls can delegate authority indirectly

Even a result that is not itself a capability can encode access to one:

```text
Result<Token, Error>
Closure
Iterator over capability-bearing values
object containing a service field
```

The right audit unit is the reachable authority graph, not only the immediate method signature.

---

# Behavioral membranes

When an application wants **transitive mediation across a boundary**, it needs a stronger construction than one outer attenuation.

A membrane can mediate values crossing the boundary in both directions:

```text
outside
   │
   │ wrapped arguments / callbacks
   ▼
┌─────────────────────────────┐
│          membrane           │
│                             │
│   restricted inner object   │
└─────────────────────────────┘
   │
   │ wrapped results / errors
   ▼
outside
```

Depending on the policy, a membrane may need to:

- attenuate returned capabilities;
- wrap callback capabilities before passing them inward;
- preserve object identity so repeated crossings map consistently;
- avoid leaking hidden receivers through reflection;
- sanitize errors and metadata;
- define how cycles and aliasing are handled;
- define revocation/lifetime behavior.

Those are application architecture concerns built on the language capability model.

See the [Behavioral Membrane pattern](../../patterns/capabilities/authority-delegation/behavioral-membrane.md).

---

# Restriction, revocation and lifetime are different concepts

Another common source of confusion is treating all "less authority" mechanisms as interchangeable.

## Restriction

```text
broad capability
      │
      ▼
smaller permanent authority domain
```

Examples:

- `Capability.attenuate`;
- `Family.restrict`.

## Revocation

```text
same delegated operation
      │
      ▼
future admission may be disabled by shared state
```

Revocation normally requires a gate/interceptor/shared revoker design. It is not implied by attenuation.

## Lifetime / resource validity

```text
capability exists
      │
      ▼
underlying resource may become closed/expired
```

That is yet another concern. Telos capability possession does not automatically create linearity, ownership or affine lifetime semantics.

Keeping these axes distinct makes system designs much easier to reason about.

---

# What attenuation guarantees—and what it does not

| Property | Attenuation |
|---|---:|
| Omitted extension selector unavailable on generated receiver | yes |
| `Dynamic` erasure recovers omitted selector | no |
| Hidden target automatically exposed | no |
| Reserved root behavior forwarded to target | no |
| Returned objects recursively attenuated | no |
| Existing raw aliases revoked | no |
| Application principal authenticated | no |
| Native code sandboxed | no |
| Capability automatically revocable | no |
| Resource lifetime enforced | no |

This is not a weakness in the mechanism. It is a precise boundary.

A capability system is easier to use correctly when each primitive makes a narrow guarantee instead of pretending to solve the entire authority graph implicitly.

---

# A practical review technique

For every capability you delegate, draw this:

```text
CAPABILITY
  │
  ├── operation A
  │      ├── arguments -> ?
  │      └── result    -> ?
  │
  ├── operation B
  │      ├── callbacks -> ?
  │      └── result    -> ?
  │
  └── reflection / errors / globals -> ?
```

Then ask:

> Which edges lead to another identity-bearing value that can perform behavior?

Those edges are the places where authority crosses the boundary.

Next: [authority under the hood](07-authority-under-the-hood.md) shows how Telos implements these bounds without attaching ambient permission to ordinary types.
