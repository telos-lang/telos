# Possession and delegation

**Guide 13.5 · acquisition, provenance, possession, and non-expansion**

Telos capability delegation is based on a simple rule:

> **Authority is checked when a capability is acquired. After legitimate acquisition, possession is sufficient to exercise exactly the authority represented by that capability.**

This is what allows privileged code to deliberately hand one operation to less-privileged code without handing over its whole lexical authority.

The important sequence is:

```text
authorized viewer
      │
      │ acquire bounded capability
      ▼
identity-bearing capability
      │
      │ pass / store / return
      ▼
different holder
      │
      └── may activate exactly retained authority
```

The holder does **not** inherit the creator's general private access.

---

# A private-operation example

```telos
class Vault {
  init Self() {}

  private secret -> Int = 42

  grant() -> Dynamic {
    &self.secret
  }
}

let vault = Vault()
let secret = vault.grant()

let result = secret.get()
```

Complete source: [`examples/vault-family/main.telos`](examples/vault-family/main.telos).

Inside `Vault`, the acquisition:

```telos
&self.secret
```

is legal because the current viewer can access the private operation.

The result is a bound live `Family` capability. When `grant()` returns it, the capability crosses into a context that cannot independently access `Vault#secret`.

That is intentional delegation.

---

# Acquisition and activation are different checks

There are two moments in the example.

## Acquisition

```text
inside Vault
    │
    ├── resolve private secret operation
    ├── check current viewer may acquire it
    └── construct Family carrying bounded provenance
```

## Later activation

```text
outside Vault
    │
    └── possess Family
            │
            └── activate retained operation
```

The later holder is not asked to prove:

```text
"can you access Vault#secret lexically?"
```

If that were required, delegation would stop working as soon as the capability escaped the privileged lexical scope.

Instead the relevant question is:

```text
"do you possess the capability that was legitimately acquired?"
```

---

# What possession grants

Possession grants the authority **represented by the object**.

For the `Family` above:

```text
permitted:
    activate retained secret operation

not implied:
    access every Vault private member
    inspect the hidden receiver
    acquire another private Family from Vault
    freeze/extract an exact Method unless independently authorized
    use Vault-private authority against an unrelated target
```

The capability is a bounded grant, not a portable copy of the creator's viewer.

---

# Why direct acquisition still fails

Outside code cannot independently write:

```telos compile_fail
class Vault {
  init Self() {}

  private secret -> Int = 42
}

let vault = Vault()
let stolen = &vault.secret
```

Complete negative source: [`examples/vault-family/illegal-acquisition.telos`](examples/vault-family/illegal-acquisition.telos).

The existence of one legitimately issued capability does not make the private declaration globally acquirable.

This distinction is fundamental:

```text
capability possession
    permits activation of that capability

private declaration visibility
    controls whether new authority may be acquired from the declaration
```

---

# Immutable provenance

When Telos acquires an authority-bearing value, compiler/runtime lowering records enough provenance to authorize later activation.

That provenance is not ordinary user-visible state that can be rewritten.

Wrapping, binding, moving, storing or erasing the capability must not replace its origin with a more privileged one.

The invariant is:

```text
authority after ordinary capability operation
    ⊆
authority before operation
```

or more simply:

```text
authority does not grow by accident
```

This is `AUTH-NO-EXPAND` in the normative authority model.

---

# Binding does not reacquire authority

An unbound family is a useful example:

```telos
let read = &Document#read
let bound = read.bind(document)
```

The `bind` operation supplies a receiver compatible with the already acquired receiver domain.

It does not say:

```text
"look at document and acquire whatever read-like authority it happens to expose now"
```

The authority domain was acquired earlier.

This matters because capability combinators should be understandable compositionally: binding, restriction and storage do not unexpectedly rerun privileged discovery against hidden state.

---

# Bare structural values and explicit capability delegation

The authority model also explains why private structural proofs cannot simply escape as ordinary values.

Suppose a privileged viewer can locally establish a protocol using private behavior. Telos does not let the proof silently become a transferable private permission hidden in an otherwise ordinary protocol value.

Instead:

```text
local private structural proof
        │
        ├── remains local as proof
        │
        └── explicit delegation requires a capability object
                Family
                Method
                Proxy
                attenuated receiver
                frozen family
                Proceed
```

This keeps structural typing representation-friendly without turning every protocol value into a hidden authority container.

---

# Delegation and policy are separate layers

A real application may decide whether to issue a capability by consulting application-defined evidence:

```text
authenticated principal
       │
       ▼
policy check
       │
       ▼
Permission<ReadSecret>
       │
       ▼
trusted issuer
       │
       ▼
Family / Method / attenuated service
```

The policy layer decides **whether** a grant should happen.

The capability layer defines **what exact executable authority** was granted.

Keeping those concerns separate is useful because application policy can change without weakening the language-level non-expansion rules.

---

# Proxy and attenuation creation use the same principle

When an authorized viewer creates a proxy or attenuated capability over a hidden target, the generated stubs may retain creator authority needed for their represented target operations.

The eventual caller of the generated object does not need the creator's lexical access.

But the creator authority is bounded by the generated surface:

```text
creator can access target operations
          │
          ▼
generated capability with stubs {A, B}
          │
          ▼
holder may call A or B

holder cannot:
  recover C
  unwrap target
  extract creator viewer as reusable permission
```

That is receiver-shaped delegation of the same underlying acquisition/possession model.

---

# A practical way to reason about delegation

For any capability transfer, ask four questions:

| Question | Example |
|---|---|
| **Who acquired it?** | `Vault` code, proxy creator, reflective acquisition site |
| **What was acquired?** | selector fragment, snapshot inventory, exact method |
| **What does the object retain?** | receiver, selector domain, implementation identity, bounded provenance |
| **What can the recipient do?** | exactly the operations represented by the capability |

If the answer to the last question requires reconstructing the creator's entire lexical privilege, the design is probably too broad.

Next: [confinement is not transitive](06-confinement-is-not-transitive.md) explains why a correctly bounded capability still does not automatically constrain every object reachable through it.
