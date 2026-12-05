# Contracts, evidence and authority

**Guide 13.1 · the type system describes and proves behavior; capabilities delegate authority**

Before looking at `Family`, `Method` or `Capability.attenuate`, separate four different kinds of information that appear close together in Telos source:

```text
contract       what behavior is described?
evidence       what relationship has the compiler proved?
viewer         under whose access rules was it proved/acquired?
authority      what may this runtime value actually activate?
```

A large part of Telos's authority model exists to prevent these categories from being accidentally converted into one another.

---

## 1. A trait requirement is evidence, not a permission token

Consider a generic reporting function:

```telos
trait Readable {
  read -> Int
}

data Snapshot(_ balance: Int)

impl Readable for Snapshot {
  read -> Int = balance
}

fn report<T>(_ source: T) -> Int
  where T |= Readable
{
  source.read
}

let result = report(Snapshot(42))
```

Complete source: [`examples/report-contract/main.telos`](examples/report-contract/main.telos).

The constraint:

```telos
where T |= Readable
```

means that the compiler has admitted a `Readable` conformance for `T`. That evidence lets the checker reason about the trait-owned requirement `read`.

It does **not** mean:

- `Snapshot` has become a special runtime token;
- the caller gained a hidden private privilege;
- unrelated operations on the value disappeared;
- a new runtime wrapper was created.

The negative example makes the point clear:

```telos compile_fail
trait Readable {
  read -> Int
}

fn report<T>(_ source: T) -> Int
  where T |= Readable
{
  source.read
}

data Unreadable()

let result = report(Unreadable())
```

Complete source: [`examples/report-contract/reject.telos`](examples/report-contract/reject.telos).

The failure is a **missing proof**. No runtime authorization decision has occurred.

---

## 2. A protocol is a structural contract

Protocols answer a different question:

```telos
protocol ReportSource {
  read -> Int
  ...
}
```

A value can satisfy this contract because its visible structural surface covers the required operation. The open tail (`...`) explicitly allows additional extension behavior.

The distinction is:

| Syntax | Meaning |
|---|---|
| `T |= Readable` | admitted nominal conformance evidence |
| `T <: ReportSource` | structural subtype/coverage relation |

Both are type-system judgments. Neither is automatically an authority-bearing wrapper.

If an object has:

```text
read
write
delete
```

and an open protocol view exposes only `read`, the object has not been mutated into a read-only object. Code that still possesses the original reference can still use its other operations.

That is why Telos says:

```text
surface contract != execution authority
```

---

## 3. The viewer determines which proofs and acquisitions are legitimate

Telos uses **viewer** for the lexical context whose access rules are used when proving or acquiring behavior.

Suppose a class has a private operation:

```telos
class Vault {
  private secret -> Int = 42
}
```

Inside an authorized `Vault` context, `secret` is visible. Outside it, it is not.

That difference matters both to type proofs and capability acquisition.

A useful picture is:

```text
inside authorized viewer                outside weaker viewer

Vault#secret visible                    Vault#secret hidden
        │                                       │
        ├── local proof may use it              └── cannot independently prove/acquire it
        └── capability may explicitly capture it
```

The viewer is **not** itself a runtime permission object. A protocol type does not secretly carry "the viewer that originally proved this type" as ambient authority.

---

## 4. Bare structural values do not smuggle private authority

This rule is easy to miss and important enough to state directly:

> Ordinary structural subsumption does not delegate private callable authority across a weaker viewer boundary.

If a local structural proof depends on behavior that the destination viewer could not access, that private proof cannot simply escape as an ordinary bare protocol value and thereby become globally usable private authority.

Intentional delegation requires one of two things:

1. the destination can independently establish the needed public/accessible proof; or
2. the authorized source explicitly creates an **authority-bearing capability** such as a `Family`, `Method`, proxy, attenuated receiver, frozen family or continuation.

This avoids a dangerous hidden rule such as:

```text
"if a privileged module once proved this protocol,
 everyone holding the value now inherits that module's private access"
```

Telos does not work that way.

---

## 5. Application evidence is another separate category

Applications often model authorization decisions as ordinary typed values:

```telos
const data PermissionKind {
  ApprovePurchase
  IssueRefund
}

data Permission<P: PermissionKind> private(
  _ principal: Int,
)
```

This can be excellent application design. The type parameter records which policy decision was made, and restricted construction can make casual forgery difficult.

But `Permission<ApprovePurchase>` is still **application-defined evidence**. The VM does not inspect that type and automatically grant access to a private method.

A typical architecture deliberately connects policy evidence to executable authority:

```text
authenticated principal / policy state
              │
              ▼
Permission<ApprovePurchase>
              │
              │ trusted issuer checks it
              ▼
        authority-bearing value
        Family / Method / attenuated service / proxy
```

The first object answers **why the application chose to grant**. The second carries **what can actually be executed**.

---

## 6. Descriptors are knowledge, not authority

Reflection introduces one more nearby category.

A `MethodDescriptor` can tell code:

- which selector is involved;
- which holder declared it;
- its callable signature;
- implementation metadata.

That does not make the method executable.

Telos deliberately separates:

```text
MethodDescriptor
    descriptive metadata
    no implementation authority

DynamicMethod / Method
    acquired exact implementation capability
    executable
```

Exact method acquisition is a separate authority check.

This separation prevents a reflective browser, debugger or documentation tool from becoming an accidental authority escalation mechanism merely because it can observe metadata.

---

## 7. A compact taxonomy

| Thing | Primary role | Identity-bearing authority? | Typical question |
|---|---|---:|---|
| Protocol | structural contract | no | "Does this surface provide these calls?" |
| Trait evidence | named conformance proof | no | "Has `T` established this semantic contract?" |
| Application permission data | domain evidence | only by application convention | "Did policy approve this action?" |
| `MethodDescriptor` | reflective description | no | "What implementation is described here?" |
| `Family` | live operation capability | yes | "May I invoke this operation domain?" |
| Frozen family | snapshot capability | yes | "May I invoke within this captured implementation inventory?" |
| `Method` / `DynamicMethod` | exact implementation capability | yes | "May I execute this exact implementation?" |
| Proxy / attenuated receiver | generated receiver capability | yes | "Which object operations are delegated, and how?" |
| `Proceed` | continuation capability | yes | "May I resume this retained intercepted operation?" |

The rest of the chapter is about the authority-bearing rows of this table.

Next: [authority-bearing values](02-authority-bearing-values.md).
