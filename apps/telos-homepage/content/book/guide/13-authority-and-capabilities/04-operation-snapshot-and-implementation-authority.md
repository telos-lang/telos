# Operation, snapshot and implementation authority

**Guide 13.4 · three different meanings of "I can call this behavior"**

Telos does not treat all executable handles as equivalent.

There are three authority categories:

```text
operation authority
    invoke an admitted operation contract
    implementation selection may remain live

snapshot authority
    invoke/rout among one captured effective implementation inventory

implementation authority
    invoke one exact acquired implementation identity
```

The distinction matters whenever dispatch can evolve, route selection can choose among arms, or code needs a stable implementation identity.

---

# 1. Operation authority — "invoke this operation"

Representative types:

- `Family<P>`;
- `UnboundFamily<S, P>`;
- `AssociatedFamily<P>`;
- generated proxy stubs;
- generated attenuation stubs;
- `Proceed<S, Arm>`.

Operation authority is about **what operation may be invoked**, not which method body is permanently captured.

For a live family:

```telos
let apply = &policy.apply(_)
let result = apply(1000)
```

activation performs a fresh live send in the current dispatch world.

For an attenuated receiver:

```text
generated read() stub
       │
       ▼
fresh ordinary target send
```

For `Proceed`:

```text
retained selector + fixed generics + retained arm contract
       │
       ▼
fresh send to original hidden target
```

These values look different at source level, but they share the same authority category.

---

# 2. Snapshot authority — "retain this effective inventory"

Normative types:

- `UnboundFrozenFamily<S, P>`;
- `FrozenFamily<P>`.

A snapshot freezes **implementation discovery**, not necessarily one exact arm and not the receiver's data.

At acquisition time, the frozen family captures the effective methods admitted by its selector fragment in one dispatch world.

Later activation may still route among those captured arms:

```text
frozen inventory
  ├── arm A
  ├── arm B
  └── arm C
       │
       └── normal least-arm selection may choose among A/B/C

later-published arm D is not discovered
```

This is why snapshot authority is not just a `Method` with a different name.

> **Current source note:** the current Universe still exposes parts of this behavior through migration/legacy `MethodFamily` / `BoundMethodFamily` APIs. The authority model and ratified specification use `UnboundFrozenFamily` / `FrozenFamily` terminology.

---

# 3. Implementation authority — "invoke this exact implementation"

Representative types:

- `Method<H, Sel, F>`;
- `BoundMethod<H, Sel, F>`;
- `DynamicMethod`.

A `Method` denotes one exact implementation arm. Invocation does not perform selector lookup to discover a newer override or another route.

Conceptually:

```text
operation authority

selector/fragment
      │
      ▼
live or snapshot route selection
      │
      ▼
implementation chosen


implementation authority

already acquired exact implementation
      │
      ▼
invoke that implementation
```

Exact authority is intentionally stronger and more coupled to implementation identity.

---

# A pricing example

The current Ecom pricing code makes the distinctions concrete. A standalone version is included at [`examples/pricing-authority/main.telos`](examples/pricing-authority/main.telos).

The important shapes are:

```telos
let policy = DiscountPolicy(10)
let selector = Selector.parse("apply(_)").unwrap

// ordinary dispatch
let direct = policy.apply(1000)

// live operation authority
let live = &policy.apply(_)
let liveResult = live(1000)

// unbound live operation authority
let unbound = &DiscountPolicy#apply(_)
let unboundResult = unbound.bind(policy)(1000)

// captured implementation inventory
let frozen = DiscountPolicy.frozenFamily(selector)
let frozenResult = frozen.bind(policy)(1000)

// exact implementation authority acquired from the snapshot
let method =
  frozen.methodFor<Pack<Int>, #apply(_)>(selector).unwrap
```

Read those lines as an authority progression:

```text
ordinary send
    no first-class retained capability

&policy.apply(_)
    retain live operation authority

DiscountPolicy.frozenFamily(...)
    retain snapshot authority

frozen.methodFor(...)
    separately acquire exact implementation authority
```

The last transition is deliberately **not automatic**.

Possessing a snapshot that can execute a captured route does not imply permission to extract every implementation in that snapshot as an exact executable handle.

---

# `MethodDescriptor` is not the fourth authority category

A descriptor is observation.

```text
MethodDescriptor
  selector
  holder
  signature
  metadata
       │
       │ separate authorized acquisition
       ▼
DynamicMethod
       │
       │ checked typed narrowing
       ▼
Method<H,Sel,F>
```

This preserves a useful property: tools can inspect method metadata without thereby gaining the right to execute private or otherwise inaccessible implementations.

---

# World behavior

The three categories differ most clearly when method publication changes the world.

| Capability | What later publication can change |
|---|---|
| live `Family` | later activation can observe a newly effective implementation consistent with retained proof |
| attenuated/proxy stub | target/handler sends are live within retained operation authority |
| `Proceed` | every call performs a fresh target send |
| frozen family | captured inventory does not add/remove/replace arms |
| `Method` / `BoundMethod` / `DynamicMethod` | captured implementation identity does not change |

The distinction is about **dispatch identity**, not arbitrary state.

---

# Frozen behavior is not frozen state

A frozen family or exact method can still execute code that reads:

- mutable receiver fields;
- mutable objects reachable from the receiver;
- the clock;
- files/network state;
- other live sends.

So:

```text
frozen implementation discovery
        ≠
snapshot of all data observed by the implementation
```

Historical/replay code that needs stable data must capture stable data separately.

---

# The categories are not a simple "more power" ladder

It is tempting to draw:

```text
Family < FrozenFamily < Method
```

and call it a strength ordering. That is too simplistic.

They grant **different forms of authority**:

- a live family can follow evolving virtual dispatch;
- a frozen family retains a bounded inventory;
- a method fixes one implementation identity.

Exact implementation authority is more specific, not universally "better." It also bypasses some dynamic substitution that live operation authority intentionally preserves.

Choose the category that matches the semantic requirement.

| Requirement | Capability model |
|---|---|
| "Call this operation normally, but pass it as a value" | `Family` |
| "Keep this operation domain but do not discover later implementations" | frozen family |
| "Run exactly this acquired implementation" | `Method` / `DynamicMethod` |
| "Give another component only these receiver operations" | attenuation |
| "Mediate these receiver operations" | proxy |
| "Resume this intercepted operation" | `Proceed` |

Normative owner: [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md) and [authority](../../../../../../docs/spec/lang/dispatch/authority.md).
