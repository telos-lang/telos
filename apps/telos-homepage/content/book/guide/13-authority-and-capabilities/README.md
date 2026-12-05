# 13. Authority and capabilities

**Programmer guide · Telos authority model**

Telos separates three questions that many languages allow to collapse into one:

1. **What behavior does this value have?** — a type or protocol question.
2. **What relationship has the compiler proved?** — an evidence question.
3. **What behavior may this particular runtime value activate?** — an authority question.

That separation is the foundation of Telos's capability model.

A protocol can describe a read-only view of an object. A trait can prove that a type satisfies a named semantic contract. Reflection can describe a private method. None of those facts, by themselves, are an executable grant.

An **authority-bearing capability** is different: it is an identity-bearing value that carries a bounded permission to activate behavior.

> **Important terminology:** the lowercase word *capability* names this general semantic category. The exported `Capability` class is not a superclass of every capability. It is the API that constructs one particular kind of capability: an attenuated receiver.

## Start with the distinction that matters

Suppose an account has both reading and mutation:

```telos
protocol AccountReader {
  balance() -> Int
  ...
}

class Account {
  mut _balance: Int

  init Self(_ balance: Int) {
    _balance = balance
  }

  balance() -> Int {
    _balance
  }

  withdraw(_ amount: Int) -> Unit {
    _balance = _balance - amount
  }
}

let account = Account(100)
let reader: AccountReader = account
```

The assignment changes the **static view** available through `reader`. It does not change the runtime identity of the value and does not remove `withdraw(_)` from the `Account` object.

```text
static protocol view

reader ───────────────────────────────► Account
                                         balance()
                                         withdraw(_)

same runtime object; narrower static contract
```

Now compare runtime attenuation:

```telos
from universe.proxy import Capability

let reader =
  Capability.attenuate<AccountReader, Account>(account)
```

This constructs a distinct generated object:

```text
attenuated receiver

reader
  │
  ▼
generated capability
  ├── balance() ─────────────────────► hidden Account
  └── no withdraw(_) route

new runtime identity; bounded generated surface
```

The difference is not cosmetic:

```text
static narrowing
    changes what the type checker admits through a reference

runtime attenuation
    changes which extension operations exist on the delegated runtime object
```

That is the first mental model to keep throughout this chapter.

---

## The six concepts in the model

| Concept | Meaning in Telos | Example |
|---|---|---|
| **Contract** | Description of admitted behavior | `protocol Reader` |
| **Evidence** | Compiler-established relationship supporting a judgment | `T |= Readable`, `T <: Reader` |
| **Viewer** | Lexical context whose access rules are used for proof or acquisition | code inside a class/module that can see a private member |
| **Authority** | Permission to activate bounded behavior | permission retained by a `Family` or generated capability |
| **Capability** | Identity-bearing value carrying authority provenance | `Family`, `Method`, proxy, attenuated object |
| **Possession** | Holding a reference to an already acquired capability | receiving a `Family` from another module |

These concepts are related but deliberately not interchangeable.

```text
contract        ≠ authority
descriptor      ≠ authority
type evidence   ≠ authority
runtime identity ≠ static view
```

A particularly important rule is:

> **Surface contract is not execution authority.**

A bare structural value does not secretly carry a creator's private lexical permissions. If private authority is intentionally delegated across a weaker viewer boundary, Telos represents that delegation with an explicit authority-bearing capability.

---

# Two ways to classify capability values

Telos capability types become much easier to understand if you classify them on **two independent axes**.

## Axis 1 — what shape does the capability have?

### Receiver-shaped capabilities

They look like ordinary objects to their holder.

- generated `Proxy` objects;
- generated attenuated capabilities produced by `Capability.attenuate`.

The holder sends ordinary messages to the generated receiver.

### Callable-fragment capabilities

They make behavior itself first-class.

- `Family<P>` — live bound operation authority;
- `UnboundFamily<S, P>` — live operation authority waiting for a receiver;
- `AssociatedFamily<P>` — operation authority over an associated (`::`) surface.

### Continuation capabilities

- `Proceed<S, Arm>` — authority to resume one retained intercepted operation against the original hidden target.

### Snapshot capabilities

Normatively:

- `UnboundFrozenFamily<S, P>`;
- `FrozenFamily<P>`.

They retain one captured effective implementation inventory rather than discovering later implementations.

### Exact implementation capabilities

- `Method<H, Sel, F>`;
- `BoundMethod<H, Sel, F>`;
- `DynamicMethod`.

They identify one exact implementation rather than a virtual operation.

## Axis 2 — what kind of authority does it carry?

Telos defines three authority categories:

| Authority category | Meaning | Representative capability types |
|---|---|---|
| **Operation authority** | Invoke a bounded operation contract while implementation selection may remain live | `Family`, `UnboundFamily`, `AssociatedFamily`, proxy stubs, attenuated stubs, `Proceed` |
| **Snapshot authority** | Invoke/routes among one captured effective implementation inventory | `UnboundFrozenFamily`, `FrozenFamily` |
| **Implementation authority** | Invoke one exact acquired implementation identity | `Method`, `BoundMethod`, `DynamicMethod` |

The categories answer a different question from the capability's shape. An attenuated receiver and a `Family` look different to source code, but both normally carry **operation authority**.

---

# What is not an authority-bearing capability?

Several Telos mechanisms are intentionally nearby but distinct.

### A protocol

```telos
protocol Reader {
  read() -> Int
}
```

describes structural behavior. It does not itself carry a target, implementation identity, or hidden permission.

### Trait evidence

```telos
where T |= Readable
```

proves a named conformance relationship. It does not automatically issue a runtime authority object.

### Application permission data

```telos
Permission<ApprovePurchase>
```

can represent a policy decision, but the language does not automatically turn that data into executable method authority.

### A descriptor

`MethodDescriptor` tells you about an implementation. Observation is not execution permission. Exact execution requires separate acquisition of `DynamicMethod` or `Method` authority.

---

# The life cycle of authority

Most Telos capability behavior can be understood as one pipeline:

```text
1. contract/evidence exists
           │
           ▼
2. authorized context acquires capability
           │
           ▼
3. runtime capability stores immutable provenance
           │
           ▼
4. capability may be passed to another holder
           │
           ▼
5. possession permits exactly its bounded authority
           │
           ├── activation
           └── restriction to a smaller capability

ordinary capability operations do not expand the authority domain
```

This gives Telos a useful delegation property:

> The recipient does not need to inherit the creator's lexical privileges. It only needs possession of the capability that the creator deliberately issued.

At the same time, the recipient cannot use that capability as a general-purpose token for unrelated private behavior.

---

# Chapter map

The rest of Chapter 13 builds the model in layers:

1. [Contracts, evidence and authority](01-contracts-evidence-and-authority.md) — what the type system proves, what a viewer means, and why those proofs are not executable permission.
2. [Authority-bearing values](02-authority-bearing-values.md) — receiver capabilities, families, continuations, restriction and the main capability types.
3. [Runtime attenuation](03-attenuation.md) — how `Capability.attenuate` turns a structural contract into a smaller runtime receiver.
4. [Operation, snapshot and implementation authority](04-operation-snapshot-and-implementation-authority.md) — the three authority categories and their dispatch/world semantics.
5. [Possession and delegation](05-possession-and-delegation.md) — authorized acquisition, immutable provenance, private authority delegation and non-expansion.
6. [Confinement is not transitive](06-confinement-is-not-transitive.md) — where receiver confinement ends and why authority graphs still matter.
7. [Authority under the hood](07-authority-under-the-hood.md) — compiler evidence, runtime objects, generated stubs, exact-method acquisition, and fail-closed behavior.

## Scope

This chapter explains Telos's **language-level authority model**. It is not a claim that any object graph becomes automatically secure merely because one value is attenuated. Authentication, policy, revocation, resource lifetime, native-code trust and transitive membranes remain application/system concerns built on top of these primitives.

The pattern catalogue applies these mechanisms to larger designs such as [revocable capabilities](../../patterns/capabilities/authority-delegation/revocable-capability.md), [restricted families](../../patterns/capabilities/authority-delegation/restricted-family.md), and [behavioral membranes](../../patterns/capabilities/authority-delegation/behavioral-membrane.md).

## Current implementation note

The chapter describes the ratified Telos authority model while keeping examples grounded in current `feat/const-data` APIs and regression tests. Exact-selector attenuation, private live-family acquisition and `Family.restrict` have production runtime coverage. Some normative callable names are still represented through migration/legacy Universe surfaces, and generic/symbolic attenuation remains narrower in the implementation than in the ratified model. Those differences are called out where they affect code.

Normative owners: [authority](../../../../../../docs/spec/lang/dispatch/authority.md), [attenuated capabilities](../../../../../../docs/spec/lang/dispatch/capabilities.md), [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md), [proxies](../../../../../../docs/spec/lang/dispatch/proxies.md), and [interception](../../../../../../docs/spec/lang/dispatch/interception.md).
