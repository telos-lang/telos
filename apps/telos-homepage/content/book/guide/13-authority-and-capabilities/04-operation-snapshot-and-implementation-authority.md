# Operation, snapshot and implementation authority

**Guide 13.4 · live dispatch, frozen inventories and exact implementations**

Telos distinguishes three kinds of executable authority because "I can invoke this operation" and "I can execute this exact implementation" are not the same promise.

```text
                 same logical behavior
                         |
          +--------------+--------------+
          |              |              |
       operation       snapshot     implementation
       authority       authority       authority
          |              |              |
        Family       frozen family     Method
        Proxy                         DynamicMethod
       Proceed
```

## A pricing example

Pricing is a useful domain because all three choices can be reasonable: ordinary callers may want current dispatch, historical workflows may want a captured implementation inventory, and tooling may need one exact acquired implementation.

```telos
from universe.message import Message
from universe.pack import Pack
from universe.selector import Selector

class DiscountPolicy {
  _percent: Int

  init Self(_ percent: Int) {
    _percent = percent
  }

  apply(_ cents: Int) -> Int {
    cents - (cents * _percent / 100)
  }
}

let policy = DiscountPolicy(10)
let selector = Selector.parse("apply(_)").unwrap

let direct = policy.apply(1000)

let live = &policy.apply(_)
let liveResult = live(1000)

let unbound = &DiscountPolicy#apply(_)
let unboundResult = unbound.bind(policy)(1000)

let frozen = DiscountPolicy.frozenFamily(selector)
let frozenResult = frozen.bind(policy)(1000)

let method =
  frozen.methodFor<Pack<Int>, #apply(_)>(selector).unwrap

let message =
  Message<Selector, Pack<Int>, Int>(
    for: selector,
    with: Pack(1000),
  ).unwrap

let exactResult = method.invoke(message, on: policy)
```

Complete source: [`examples/pricing-authority/main.telos`](examples/pricing-authority/main.telos).

This example follows the same callable API shape used by `examples/ecom/src/historical_pricing.telos`.

## Live operation authority

```telos
let live = &policy.apply(_)
let liveResult = live(1000)
```

The `Family` is bound to `policy` and retains the admitted selector domain. Activation starts a fresh live send in the current dispatch world.

An unbound family separates the operation from its receiver:

```telos
let unbound = &DiscountPolicy#apply(_)
let unboundResult = unbound.bind(policy)(1000)
```

Neither form means "capture this one method body forever." They carry operation authority.

That distinction is directly exercised by runtime tests: a legally acquired private live family can survive escape, and a later activation can observe a replacement implementation while the original receiver remains private.

## Snapshot authority

```telos
let frozen = DiscountPolicy.frozenFamily(selector)
let frozenResult = frozen.bind(policy)(1000)
```

A frozen family captures an effective implementation inventory in one dispatch world. Later publication does not add, remove or replace arms in that inventory.

It may still perform route selection *within* the captured inventory. A frozen family is therefore not the same thing as an exact method.

```text
live Family
    latest admitted implementation inventory

frozen family
    captured admitted implementation inventory
    route selection may still occur inside it
```

## Exact implementation authority

Exact acquisition is explicit:

```telos
let method =
  frozen.methodFor<Pack<Int>, #apply(_)>(selector).unwrap
```

The acquired method is an executable handle to one implementation arm. Invoking it does not turn back into ordinary selector lookup and subclass redispatch.

The corresponding `MethodDescriptor` is only metadata. Observation does not imply exact execution authority.

```text
MethodDescriptor
    selector, holder, signature, metadata
    no executable authority

Method / DynamicMethod
    acquired exact implementation
    executable authority
```

## Frozen behavior is not frozen data

This distinction is critical:

```text
frozen dispatch != immutable receiver
```

A captured implementation may still read mutable fields, call other live operations, use clocks, perform I/O, or observe other changing resources. Freezing implementation discovery does not take a transitive snapshot of program state.

If historical reproducibility requires immutable input or configuration, capture those values explicitly.

## Choosing the authority category

| Requirement | Best fit |
|---|---|
| Invoke an admitted operation and observe current dispatch | `Family` |
| Retain a stable effective arm inventory | frozen family |
| Execute one exact acquired implementation | `Method` / `DynamicMethod` |
| Describe an implementation for tooling | `MethodDescriptor` |

Do not acquire stronger authority only because it is available. Exact implementation handles couple code to implementation identity and bypass virtual redispatch by design.

## Relationship to attenuation

`Capability.attenuate` restricts the receiver's exposed operation surface. Its admitted forwarding stubs still perform live target sends. It does **not** freeze whichever target method happened to implement the route when the capability was created.

The two axes remain independent:

```text
which operations are granted?      attenuation / family restriction
which implementation world?       live / snapshot / exact
```

Normative owner: [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md).
