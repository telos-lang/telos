# Authority-bearing values

**Guide 13.2 · the capability types and how they differ**

A Telos capability is not one nominal superclass or one wrapper type. It is a semantic role played by several identity-bearing runtime values.

What they share is more important than their syntax:

- they are acquired or constructed through an authorized operation;
- they retain bounded authority provenance;
- they can be passed independently of the creator's lexical context;
- possession permits activation of exactly the represented authority;
- ordinary operations may preserve or reduce that authority, not enlarge it.

The capability types differ in **what they represent**.

---

# Receiver-shaped operation capabilities

## Attenuated receiver

```telos
let reader =
  Capability.attenuate<Reader, File>(file)
```

The result is a generated object whose callable extension surface is bounded by `Reader::Closed`. The holder uses ordinary sends:

```telos
reader.read()
```

The capability hides its target and directly forwards admitted stubs to it.

The exported `Capability` class is the constructor API for this feature; the generated result is not simply an instance of a universal `Capability` base class.

## Proxy

```telos
let service =
  Proxy<Service>(of: target, via: interceptor)
```

A proxy is also a generated receiver capability, but its admitted calls are **mediated** rather than directly forwarded.

At the authority level:

```text
attenuated receiver
    generated stub ──► hidden target

intercepting proxy
    generated stub ──► handler ──► optional proceed ──► hidden target
```

Both have their own runtime identity and expose only their generated surface. The difference is what happens after an admitted stub is entered.

Detailed interception belongs to the mediation chapter; here the important point is that the proxy itself is the capability.

---

# Callable operation capabilities

## `Family<P>` — live bound operation authority

A family makes a method/selector domain first-class:

```telos
class Meter {
  init Self() {}
  value -> Int = 41
}

let meter = Meter()
let value = &meter.value

let result = value.get()
```

`value` carries:

- a hidden receiver;
- an admitted selector-domain specification;
- acquisition authority provenance.

Activation performs a **live** operation send. The family does not necessarily freeze which method body will service the operation.

This is why `Family` is operation authority rather than implementation authority.

## `UnboundFamily<S, P>` — operation authority without a receiver

```telos
let value = &Meter#value
let result = value.bind(Meter()).get()
```

The unbound family has already acquired the operation domain, but has not retained a receiver.

Binding supplies a compatible receiver:

```text
UnboundFamily<S,P>
        │
        │ bind(receiver)
        ▼
     Family<P>
```

Binding is not a second authority acquisition. It cannot broaden the operation domain.

## `AssociatedFamily<P>` — operation authority over `::` behavior

Associated families represent callable authority over associated/class-side surfaces that do not require an instance receiver in the same sense as ordinary bound families.

The important conceptual point is that **associated behavior can also be captured as an identity-bearing operation capability** rather than being reduced to an untyped function pointer.

---

# Restricting a family

Families are especially useful for showing that capability restriction is an operation on **already acquired authority**.

```telos
from universe.callable.dispatch import Protocol
from universe.callable.family import Family

protocol BothTransfer {
  transfer(_ value: Int) -> Int
  transfer(_ value: String, limit: Int) -> String
}

protocol IntegerTransfer {
  transfer(_ value: Int) -> Int
}

class Channel {
  init Self() {}

  transfer(_ value: Int) -> Int {
    value + 1
  }

  transfer(_ value: String, limit: Int) -> String {
    value
  }
}

let channel = Channel()

let broad: Family<BothTransfer> =
  &channel.transfer(...)

let integers =
  broad.restrict<IntegerTransfer>()

let result: Int = integers(41)
```

Complete source: [`examples/restricted-channel/main.telos`](examples/restricted-channel/main.telos).

The authority transformation is:

```text
Family<BothTransfer>
  ├── transfer(Int)
  └── transfer(String, limit: Int)
             │
             │ restrict<IntegerTransfer>()
             ▼
Family<IntegerTransfer::Closed>
  └── transfer(Int)
```

Crucially, restriction does **not** ask the hidden receiver for a fresh family. It authenticates that the new fragment is contained within the authority already retained by the original family.

That is why erased/dynamic use cannot reacquire the omitted route.

---

# Continuation capability: `Proceed<S, Arm>`

Interception produces another kind of operation capability.

`Proceed<S, Arm>` represents the authority to resume one retained source operation against the proxy's hidden original target.

Conceptually:

```text
intercepted call
      │
      ▼
Invocation<S,Site,Arm>
      │
      └── continuation
              │
              ▼
        Proceed<S,Arm>
              │
              └── fresh live send of retained operation
                  to original hidden target
```

`Proceed` is:

- typed by the retained arm contract;
- repeatable;
- escapable;
- live on every activation;
- opaque with respect to its hidden target/captures.

It does **not** mean "general permission to send the same selector anywhere."

That distinction becomes important when comparing `proceed()` with explicit `forward(to:)` in [authority under the hood](07-authority-under-the-hood.md).

---

# Snapshot capability types

Normatively, Telos distinguishes:

- `UnboundFrozenFamily<S, P>`;
- `FrozenFamily<P>`.

A frozen family retains a captured **effective implementation inventory**. It may still perform route selection among the captured arms, but it does not discover implementations published later.

That makes snapshot authority stronger than live operation authority along one axis: implementation inventory retention.

It is still not the same as acquiring each exact implementation individually.

> **Current source note:** parts of the current Universe are still migrating through legacy `MethodFamily` / `BoundMethodFamily` surfaces. The normative model and authority semantics use `UnboundFrozenFamily` / `FrozenFamily`.

---

# Exact implementation capability types

## `Method<H, Sel, F>`

A typed `Method` denotes one exact implementation arm under its holder/selector/arm contract.

It does not perform ordinary virtual redispatch when invoked.

## `BoundMethod<H, Sel, F>`

A `BoundMethod` combines one exact method capability with a receiver. Binding does not turn the method back into a live family.

## `DynamicMethod`

`DynamicMethod` is the runtime/erased exact implementation capability produced by checked acquisition. It can be narrowed to a typed `Method` only after the relevant holder, selector, route and type checks.

Compare all three to `MethodDescriptor`:

```text
MethodDescriptor
    observation only

DynamicMethod
    acquired exact executable capability

Method<H,Sel,F>
    typed exact executable capability

BoundMethod<H,Sel,F>
    exact capability + bound receiver
```

---

# One table for the main capability types

| Type / value | Shape | Authority category | Receiver retained? | Implementation policy |
|---|---|---|---:|---|
| attenuated receiver | ordinary generated object | operation | hidden target | live target send |
| proxy | ordinary generated object | operation | hidden target | mediated, then optional live target send |
| `Family<P>` | callable | operation | yes | live |
| `UnboundFamily<S,P>` | bindable callable capability | operation | no | live after bind |
| `AssociatedFamily<P>` | callable | operation | associated owner | live |
| `Proceed<S,Arm>` | callable continuation | operation | hidden original target | fresh live send |
| `UnboundFrozenFamily<S,P>` | bindable snapshot | snapshot | no | frozen inventory |
| `FrozenFamily<P>` | callable snapshot | snapshot | yes | frozen inventory |
| `Method<H,Sel,F>` | exact executable handle | implementation | no | exact |
| `BoundMethod<H,Sel,F>` | callable exact handle | implementation | yes | exact |
| `DynamicMethod` | erased exact handle | implementation | explicit receiver at invoke | exact |

This table is the capability vocabulary used by the rest of the Guide.

Next: [runtime attenuation](03-attenuation.md) examines the receiver-shaped case in detail, and [operation, snapshot and implementation authority](04-operation-snapshot-and-implementation-authority.md) compares the three authority categories directly.
