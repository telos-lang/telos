# Contracts, evidence and authority

**Guide 13.1 · complete source example · compiler relationships before runtime authority**

A useful way to understand Telos is to stop using the word *capability* for every abstraction that narrows a program. Telos has several independent relationships that can all make code more precise, but only some of them carry executable runtime authority.

## Nominal evidence is a compiler relationship

Start with a small reporting function:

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

The important line is:

```telos
where T |= Readable
```

The `|=` relation asks for admitted conformance evidence. The compiler can therefore type `source.read` according to the `Readable` trait contract.

What it does **not** say is that the `Snapshot` value was issued as a security token, that the caller has a special runtime privilege, or that other operations on the value have somehow ceased to exist.

The corresponding negative example is equally important:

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

`Unreadable` lacks the required conformance, so `report(Unreadable())` must be rejected. That is a type/evidence failure, not an authorization denial.

## Structural contracts are different again

A protocol answers a structural question:

```telos
protocol ReportSource {
  read -> Int
  ...
}
```

A value may satisfy such a requirement because its visible surface covers the protocol. The central relation is subtyping rather than nominal conformance:

```text
T |= Trait        admitted nominal evidence
T <: Protocol     structural compatibility
```

Here the open tail permits compatible providers to have additional extension behavior. Protocols are especially useful for consumer-owned service contracts, but an ordinary protocol view remains a typing relationship. If a concrete receiver has more operations, merely storing it under a protocol type does not erase those operations from the receiver.

## Domain permission values are application evidence

Applications can also model permissions as data:

```telos
const data PermissionKind {
  ApprovePurchase
  IssueRefund
}

data Permission<P: PermissionKind> private(_ principal: Int)
```

Such a value can make an application policy decision explicit in the type system. It can be difficult to forge because construction is restricted. It can carry a principal, scope, expiry information, or other domain evidence.

That is valuable, but it is still a different category from a `Family`, `Method` or attenuated object. The VM does not infer executable method authority merely because application code possesses `Permission<ApprovePurchase>`.

A common design is to combine the two:

```text
policy evidence
Permission<ApprovePurchase>
          |
          | checked by trusted application code
          v
bounded executable authority
Family / attenuated service / proxy
```

The application decides *whether* to issue authority; the language capability carries the executable authority that was actually issued.

## The categories

| Mechanism | Establishes a relation | Can execute behavior | Runtime authority boundary |
|---|---:|---:|---:|
| Trait conformance | yes | through the trait contract | not by itself |
| Protocol view | yes | through admitted typed sends | not by itself |
| Application permission value | application-defined | normally no | only according to application policy |
| `Family` | yes | yes | bounded operation authority |
| `Method` / `DynamicMethod` | yes | yes | exact implementation authority |
| Attenuated receiver | yes | yes | closed receiver authority |
| `MethodDescriptor` | descriptive only | no | no |

The last row is particularly important. Reflection may tell you that an implementation exists without giving you an executable handle to it.

## What the compiler knows

For the reporting example the compiler knows:

```text
Snapshot |= Readable
          |
          v
Readable::read is admitted for T
          |
          v
report(Snapshot(42)) is well typed
```

No runtime capability synthesis is required. There is no hidden target, generated proxy class or runtime authority provenance involved in the conformance proof.

That is why the same mechanism should not be described as runtime confinement.

## Rule of thumb

Use the weakest mechanism that expresses the real requirement:

- a trait for a named semantic contract and conformance evidence;
- a protocol for a consumer-owned structural surface;
- an application evidence value for a domain decision that must be represented explicitly;
- an authority-bearing capability when possession of a particular runtime value must control what can actually be activated.

The [capability-contract patterns](../../patterns/capabilities/capability-contract/README.md) develop the design side of these choices. This Guide chapter owns the language-level distinction.
