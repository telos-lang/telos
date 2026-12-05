# Possession and delegation

**Guide 13.5 · acquisition-site authority and escaped capabilities**

A capability is useful only if it can be delegated.

Telos therefore separates the authority needed to *acquire* a capability from the authority needed to *possess and activate that already acquired capability*.

A private operation makes the rule concrete.

## Complete example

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

The `Vault` method `secret` is private. Code executing inside `Vault` may nevertheless acquire a bound family for that operation:

```telos
grant() -> Dynamic {
  &self.secret
}
```

The returned family may escape. Its holder can then activate the already-acquired operation. The current runtime suite checks that the result remains `42` even after the capability has escaped the lexical scope that originally had private access.

## What was delegated?

Not this:

```text
"you now have Vault private access"
```

but this:

```text
"you may activate this already acquired secret operation"
```

That bounded distinction is why direct outside acquisition remains illegal:

```telos compile_fail
class Vault {
  init Self() {}

  private secret -> Int = 42
}

let vault = Vault()

let stolen = &vault.secret
```

Complete negative source: [`examples/vault-family/illegal-acquisition.telos`](examples/vault-family/illegal-acquisition.telos).

## Acquisition and possession

```text
inside Vault
   |
   | secret is visible here
   v
&self.secret
   |
   | authorized acquisition
   v
Family capability
   |
   | pass / store / return
   v
less-privileged holder
   |
   '-- family.get() is allowed

but:

holder ----> vault.secret       rejected
holder ----> &vault.secret      rejected
```

This is one of the defining properties of capability-oriented authority: delegation is explicit and object-shaped.

## The viewer

The specification uses **viewer** for the lexical context whose access rules are relevant to an acquisition.

The practical reading is:

> Could this source context legitimately acquire this operation at the moment the capability was created?

If yes, the resulting capability records immutable provenance sufficient to preserve that bounded authority. The capability does not later ask the recipient to reproduce the creator's lexical privilege.

Without this rule, private capability delegation would be impossible: a capability would stop working as soon as it crossed a module or class boundary.

## Possession does not widen authority

Receiving the family above does not imply permission to:

- acquire another private selector from `vault`;
- inspect the hidden receiver out of the `Family`;
- turn the live family into an exact `Method` unless exact implementation acquisition is independently authorized;
- redirect the creator's private authority to some unrelated target.

The non-expansion rule is:

```text
authority(capability after passing)
    <=
authority(capability when acquired)
```

Binding, wrapping, storing, erasing or passing a capability does not manufacture broader authority.

## Delegation and application authorization are different phases

A domain permission token can justify an application decision to issue authority:

```text
Permission<ReadSecret>
        |
        | policy check
        v
Vault.grant(...)
        |
        v
Family capability
```

The permission value represents policy evidence. The `Family` carries the executable operation authority.

Keeping the phases separate makes authorization code easier to audit: policy evidence determines issuance; capability possession determines what was actually delegated.

## Keep the unrestricted target with the owner

The boundary is useful only if less-privileged code receives the capability rather than the unrestricted target.

```text
trusted owner
  |-- Vault ---------------------------------- retained
  |
  '-- Family<secret> ------------------------ delegated
```

If the owner also leaks `vault` through another path, the narrow capability does not erase that alias.

That limitation leads directly to [confinement is not transitive](06-confinement-is-not-transitive.md).

Runtime source seed: `telos-core/tests/core/execution/family_runtime.rs`, especially `exact_family_retains_private_operation_authority_after_escape` and `exact_family_acquisition_rejects_private_operation_from_outside`.
