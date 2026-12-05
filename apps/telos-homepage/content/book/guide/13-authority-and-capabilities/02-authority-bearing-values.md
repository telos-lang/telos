# Authority-bearing values

**Guide 13.2 · live operation authority and restriction**

Some Telos values do more than describe behavior. They carry the right to activate behavior that was acquired in an authorized context.

```text
                    executable authority
                            |
          +-----------------+------------------+
          |                 |                  |
       operation         snapshot          implementation
       authority         authority          authority
          |                 |                  |
        Family        frozen family          Method
        Proxy                              DynamicMethod
      Capability
       Proceed
```

This page focuses on live operation capabilities and restriction. Snapshot and exact implementation authority are developed in the next document.

## A `Family` is a live operation capability

A bound family can be acquired directly from a receiver:

```telos
class Meter {
  init Self() {}

  value -> Int = 41
}

let meter = Meter()
let operation = &meter.value

let result = operation.get()
```

`operation` is an identity-bearing value. It retains a hidden receiver and a selector-domain specification. Activating it starts live dispatch; it is not a copied integer and it is not necessarily a frozen method pointer.

Receiver binding can also be separated from acquisition:

```telos
let operation = &Meter#value
let result = operation.bind(Meter()).get()
```

The first value is an unbound operation capability. Binding it produces a live `Family`. Both forms have direct runtime coverage in the family execution suite.

## Restriction reduces an already acquired operation domain

A family can represent more than one call shape. `Family.restrict<Q>()` creates a smaller live capability without reacquiring omitted behavior from the hidden receiver.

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

The broad family admits both `transfer` routes. The restricted family retains only the required closed surface of `IntegerTransfer`:

```text
broad Family
  |-- transfer(Int) -> Int
  '-- transfer(String, limit: Int) -> String
                 |
                 | restrict<IntegerTransfer>()
                 v
restricted Family
  '-- transfer(Int) -> Int
```

Current runtime regressions also erase a restricted family and attempt the omitted labeled route. The omitted route remains unavailable: erasure does not give the runtime permission to reacquire the broader family.

This is the callable counterpart to receiver attenuation:

| Operation | Starts with | Produces |
|---|---|---|
| `Capability.attenuate<S>(target)` | receiver authority | smaller closed receiver authority |
| `family.restrict<Q>()` | family authority | smaller live operation authority |

Both obey the same principle:

```text
restriction may reduce captured authority
restriction must not reacquire or expand authority
```

## `Method` is stronger and more exact

A `Family` says, roughly, "you may invoke this admitted operation domain through live dispatch." A `Method` or `DynamicMethod` says "you possess this exact acquired implementation capability."

That distinction matters when new implementations can be published or when subclass/route selection would otherwise choose another implementation.

`MethodDescriptor` is not the same thing. A descriptor can expose the holder, selector, signature and metadata needed for observation while carrying no executable implementation authority.

```text
MethodDescriptor
    describes

Method / DynamicMethod
    executes an acquired exact implementation
```

Reflection therefore does not automatically convert knowledge into authority.

## Proxies and continuations are operation capabilities too

Generated proxies carry a bounded operation surface. `Proceed<S, Arm>` carries the authority to resume a selected intercepted operation against its hidden target. Both are identity-bearing values with opaque captures.

Their detailed control flow belongs in the mediation chapter. The authority rule needed here is simpler:

> Possessing a proxy or continuation permits the bounded operation represented by that capability; it does not reveal the hidden target or grant arbitrary authority over that target.

## Behavioral type and authority provenance are separate

`Family<P>` is parameterized by its behavioral fragment `P`. It is not parameterized by module-private authority.

```text
behavioral contract       capability provenance
        |                         |
        | type relation           | acquisition history
        v                         v
what may be called        why this value may call it
```

The behavioral type tells the compiler what calls are admissible. The capability object's immutable provenance records where its authority came from.

Next: [operation, snapshot and implementation authority](04-operation-snapshot-and-implementation-authority.md).
