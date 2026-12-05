# Authority under the hood

**Guide 13.7 · how the compiler and runtime preserve the authority model**

The source-level rules from this chapter depend on one implementation principle:

> **Authority is established at acquisition/creation time and carried by the resulting identity-bearing capability. The runtime does not reconstruct authority later from selector names, descriptors or the target's full surface.**

That principle appears in several different pipelines.

---

# 1. Live `Family` acquisition

For:

```telos
class Vault {
  init Self() {}
  private secret -> Int = 42

  grant() -> Dynamic {
    &self.secret
  }
}
```

the conceptual acquisition pipeline is:

```text
source: &self.secret
        │
        ▼
resolve selector / route domain
        │
        ▼
check current viewer may acquire it
        │
        ▼
construct identity-bearing Family
        │
        ├── hidden receiver
        ├── selector-domain specification
        └── immutable acquisition provenance
```

After that object escapes, activation does not ask whether the new caller can see `Vault#secret`.

The holder exercises the already acquired capability.

For a live `Family`, activation still performs live dispatch:

```text
Family activation
      │
      ▼
fresh ordinary send in current world
      │
      ▼
current effective implementation
```

This is why operation authority and exact implementation authority must be distinct.

---

# 2. `Family.restrict` proves non-expansion

Restriction starts with an existing capability:

```telos
let broad = &channel.transfer(...)
let narrow = broad.restrict<IntegerTransfer>()
```

The important implementation rule is not just "create another Family."

It is:

```text
requested restricted fragment
         │
         ▼
compiler-certified coverage/non-expansion evidence
         │
         ▼
runtime authenticates requested fragment
against retained acquisition inventory
         │
         ▼
new smaller Family
```

The runtime does not go back to the hidden receiver and reacquire a fresh family as if the restriction call had the original creator's authority.

That would allow a restriction API to become an authority expansion API.

---

# 3. Attenuation creation is compiler-certified

For:

```telos
Capability.attenuate<Reader, File>(file)
```

the compiler establishes:

```text
File::Surface <: Reader::Requirements::Open
```

under the creator's viewer.

It then projects the required routable, non-reserved capability entries into creation evidence.

In the compiler/runtime boundary this is represented through `ProxyCreationSpec`.

Conceptually:

```text
chosen protocol S
      │
      ├── prove target coverage
      ├── determine required generated routes
      └── retain creation authority provenance
      │
      ▼
ProxyCreationSpec
  selectors = certified capability scope
  handler   = none
  transform = none
      │
      ▼
native attenuation creation
```

The native boundary fails closed without the certified source-site evidence.

A `Dynamic` target is not accepted as a substitute for the static proof.

---

# 4. Generated receiver representation

Attenuated capabilities and intercepting proxies reuse generated proxy machinery.

The generated instance contains hidden state, but the state differs by mode.

## Attenuated capability

```text
generated instance
┌───────────────────────────────┐
│ target slot                   │────► hidden target
│                               │
│ generated forwarding stubs    │
└───────────────────────────────┘
```

## Intercepting proxy

```text
generated instance
┌───────────────────────────────┐
│ target slot                   │────► hidden target
│ interceptor slot              │────► handler
│                               │
│ generated intercepting stubs  │
└───────────────────────────────┘
```

At the VM level, both use `MethodKind::ProxyStub`. The runtime stub metadata determines whether delivery is direct forwarding or interception.

This is a shared implementation substrate, not a claim that attenuation and interception have the same semantics.

---

# 5. Stub activation

For attenuation:

```text
caller
  │
  │ reader.read()
  ▼
method lookup on generated class
  │
  ▼
ProxyStubDelivery::Forward
  │
  ▼
load hidden target
  │
  ▼
fresh ordinary target dispatch
```

For interception:

```text
caller
  │
  ▼
generated ProxyStub
  │
  ▼
select source Site / Arm
  │
  ▼
proven handler dispatch
  │
  ▼
Invocation<S,Site,Arm>
  │
  ├── handler returns result directly
  ├── proceed()
  └── forward(to: other)
```

The generated stub is therefore the runtime authority entry point.

Only operations with stubs enter either pipeline.

---

# 6. Missing selectors fail on the generated object

Suppose an attenuated capability does not contain `write(_)`.

```text
cap.write(99)
    │
    ▼
lookup on generated capability
    │
    ▼
no stub
    │
    ▼
terminal miss on capability
```

The VM does not ask:

```text
"does the hidden target happen to understand write(_)?"
```

This is the runtime enforcement of the closed capability shape.

The same generated-object principle explains why reflection observes the capability's own generated behavior rather than substituting the hidden target.

---

# 7. `Proceed` carries hidden-target continuation authority

During interception, `Invocation.continuation` can produce:

```telos
Proceed<S, Arm>
```

That capability retains the original intercepted operation.

Each activation performs a fresh live send with:

- the retained selector;
- fixed route generics;
- arguments checked against `Arm::Arguments`;
- creator/stub authority for the original hidden target.

Conceptually:

```text
Proceed<S,Arm>
    │
    ├── original hidden target
    ├── retained operation contract
    └── bounded creator/stub authority
    │
    ▼
fresh live target send
```

The hidden target remains opaque.

---

# 8. `forward(to:)` deliberately does not reuse hidden-target authority

This distinction prevents a confused-deputy problem.

```telos
invocation.proceed()
```

means:

```text
resume the original hidden-target operation
using the bounded authority captured for that operation
```

But:

```telos
invocation.forward(to: other)
```

means:

```text
send the retained operation to an explicit different target
```

The second operation cannot spend the proxy creator's private hidden-target authority on arbitrary objects selected by the handler.

Authority for `other` must come from the forwarding call site or from authority carried by `other` itself if it is a capability.

This is a direct application of:

```text
authority provenance belongs to the capability's represented target/scope
not to the selector text in isolation
```

---

# 9. Reflection separates description from acquisition

Runtime method tables expose descriptions:

```text
Behavior.methods
Behavior.effectiveMethods
        │
        ▼
MethodDescriptor
```

Exact executable authority requires a separate acquisition:

```text
MethodDescriptor
      │
      │ Behavior.acquire(...)
      │ viewer / holder / route checks
      ▼
DynamicMethod
      │
      │ checked typed narrowing
      ▼
Method<H,Sel,F>
```

A frozen snapshot can internally retain executable arms needed for its own routing without granting the holder separate exact-method authority for every arm.

That distinction is subtle but important:

> **The ability of a snapshot to execute one of its internal routes does not imply the authority to extract that route as an independently executable Method capability.**

---

# 10. Why authority is not encoded as "permission types everywhere"

Telos could have tried to make every protocol value carry the lexical viewer or a phantom permission parameter.

It deliberately does not.

Instead:

```text
ordinary value/type
    carries semantic type information

identity-bearing capability
    carries hidden authority provenance
```

This has two useful consequences:

1. ordinary structural values remain ordinary values rather than universal runtime permission wrappers;
2. explicit authority delegation is visible in program structure through acquisition of capability objects.

The cost is that the language/runtime must carefully preserve capability provenance across binding, storage, conversion, generated stubs and continuation creation.

---

# 11. Fail-closed rules

The implementation repeatedly chooses failure over authority reconstruction.

| Boundary | Fail-closed rule |
|---|---|
| Attenuation | no certified creation evidence → no capability synthesis |
| Dynamic target | no static coverage proof → proxy/attenuation creation rejected |
| Family restriction | no certified restriction scope → runtime restriction rejected |
| Exact method | descriptor observation alone → no executable Method |
| Proxy reflection | hidden target/interceptor not exposed |
| Missing generated selector | no fallback to hidden target |
| Explicit forwarding | no borrowing creator authority for arbitrary target |

These are all instances of one rule:

```text
descriptive information
    cannot manufacture
executable authority
```

---

# 12. Map from language concept to implementation area

| Language concept | Primary implementation area |
|---|---|
| attenuation API | `packages/universe/src/proxy.telos` |
| live families | `packages/universe/src/callable/family.telos`, `unbound_family.telos` |
| exact methods | `packages/universe/src/callable/method.telos` |
| reflection/acquisition | `packages/universe/src/behavior.telos` and reflective route types |
| proxy creation evidence | `telos-core/src/modules/semantic_lowering.rs` |
| native proxy/attenuation creation | `telos-core/src/primitive/proxy.rs` |
| generated proxy/capability classes and stubs | `telos-core/src/vm/proxy.rs` |
| typed interception/continuations | `telos-core/src/vm/interception.rs` |

The implementation terminology is useful for understanding performance and debugging, but the user-facing model should remain:

```text
authorized acquisition
    → identity-bearing bounded capability
    → possession
    → activation / restriction without expansion
```

That is the invariant all of these components are preserving.

Normative owners: [authority](../../../../../../docs/spec/lang/dispatch/authority.md), [attenuated capabilities](../../../../../../docs/spec/lang/dispatch/capabilities.md), [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md), and [interception](../../../../../../docs/spec/lang/dispatch/interception.md).
