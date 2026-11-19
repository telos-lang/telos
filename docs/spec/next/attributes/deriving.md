# Attributes and trait derivation

Status: **candidate normative specification for Telos NEXT**, 2026-11-19.

Semantic ownership: coordination between attribute layout/implementation products and independently authorized trait derivation such as `deriving Eq, Hash`.

## 1. Two different meanings of derivation

This specification uses two intentionally separate concepts:

1. **attribute implementation derivation** — `LayoutDerive` may derive layout, a storage adapter, an implementation transform, or a body for a callable that already exists;
2. **trait derivation** — `deriving Eq, Hash`, `deriving Enum`, `deriving Init`, or another language-authorized derivation may create nominal conformance/witness products under its own specification.

An attribute implementation derivation is not authority to perform trait derivation.

**ATTR-DERIVING-AUTHORITY.** Only an explicit or otherwise independently specified derivation request/rule may create derived nominal conformance. `Attribute` and `LayoutDerive` conformance alone never creates `T |= Trait` evidence.

## 2. Source example

```telos
data packet(
  @bits(width: 3) flags: Int,
  @bits(width: 5) mode: Int,
) deriving Eq, Hash
```

There are two separate actions:

- `@bits` chooses a physical representation for the already-declared components;
- `deriving Eq, Hash` authorizes the language's Eq/Hash derivation.

`@bits` does not itself make `packet |= Eq` or `packet |= Hash`.

## 3. Logical derivation boundary

Trait derivation observes semantic declaration state, not physical attribute state.

For data:

```text
logical components:  flags: Int, mode: Int
physical layout:     packed machine word chosen by @bits

Eq/Hash inputs:      flags, mode
Eq/Hash inputs:      NOT packed word bits as independent state
```

This preserves the accepted data rule that declared components are complete semantic state and prevents representation choices from changing equality/hash.

**ATTR-DERIVE-LOGICAL.** Hidden slots, physical storage cells, adapter identity, cache state, locks, reactive nodes and interceptor state are never implicit derivation components.

## 4. Storage adapters and derived witnesses

A `StorageRepresentation<T>` must present the same logical `T` values through its read/write contract. A built-in derivation consumes the logical component value or compiler semantic product, not the adapter's `Physical` associated type.

Consequently an atomic or weak representation does not change which trait evidence is required for the logical component.

Example:

```telos
data handle(
  @weak parent: Option<Node>,
) deriving Eq
```

If such a weak representation is admitted for data at all, Eq derivation still asks whether the **logical** `Option<Node>` satisfies the Eq rule. It does not derive equality from the weak-handle address.

## 5. Hidden class state

Identity-bearing classes may reserve hidden state for attributes. That state is not automatically part of identity Eq/Hash derivation.

```telos
class cache deriving Eq, Hash {
  @synchronized
  get(_ key: Key) -> Option<Value> { ... }
}
```

The hidden lock is operational state and cannot affect class identity equality/hash.

## 6. Attribute metadata consumed by a derivation

A derivation specification may explicitly define passive metadata attributes that refine **how that derivation interprets declared logical structure**, provided it preserves the derivation's laws.

The consuming derivation owns the semantics. The metadata attribute itself has no derivation authority.

For example, a future serialization derivation could define:

```telos
data jsonName(name: String)
impl Attribute for jsonName {}

data user(
  @jsonName(name: "user_id") id: UserId,
  name: String,
) deriving Json
```

`jsonName` is passive metadata. `deriving Json` is the authority that consumes it.

## 7. Eq/Hash law coordination

`Eq` and `Hash` have stronger law obligations than ordinary metadata-driven code generation.

This proposal therefore does **not** introduce generic `@ignoreEq`, `@hashByIdentity`, or arbitrary Eq/Hash customization hooks. Such attributes could silently break:

- Eq reflexivity/symmetry/transitivity;
- key-equivalence/hash agreement;
- data's logical-state model;
- consistency between a derived Eq and derived Hash.

Any future Eq/Hash customization must amend the accepted Eq/Hash derivation specification and define the law-preserving pair as one coherent design.

## 8. Existing method declaration requirement

When an attribute wants to provide behavior that happens to satisfy a trait requirement, the behavior still needs an existing callable declaration unless the trait derivation owner itself synthesizes a canonical witness declaration.

Example without trait synthesis:

```telos
class settings {
  @config(key: "DATABASE_URL")
  databaseUrl -> String
}
```

`@config` can provide `databaseUrl` because the declaration exists.

Invalid:

```telos
@configObject
class settings {}

// configObject attempts to invent databaseUrl -> String
```

The latter violates `ATTR-NO-ARBITRARY-MEMBERS`.

## 9. Derivation-owned synthesized witnesses

A compiler-owned derivation such as `deriving Init` may itself be specified to synthesize callable declarations. Those declarations are authorized by the derivation specification, not by an attribute.

Once such a declaration exists in the formation transaction, an attribute may transform it only if:

- the derivation owner permits transformation;
- the attribute target is canonical and typed;
- the transform preserves the synthesized callable contract;
- no derivation law is invalidated.

This gives a clean authority chain:

```text
source `deriving X`
    ↓ authorizes
derivation owner creates conformance/witness declaration
    ↓ exposes canonical target
attribute may transform implementation if X permits it
```

## 10. Ordering

The lifecycle is:

```text
declare logical structure and deriving requests
    ↓
attribute layout planning
    ↓
trait derivation over logical state + representation facts
    ↓
implementation validation
    ↓
dynamic binding
    ↓
freeze/publication
```

Layout planning precedes trait derivation so representation constraints are known, but trait derivation never mistakes physical layout for semantic state.

## 11. Generic derivation

Attribute constraints and derivation constraints compose under ordinary generic proof.

```telos
data box<T>(
  @compact value: T,
) deriving Eq
  where T |= Eq
```

A representation attribute may impose additional representation evidence. Both sets of conditions must be provable for the exact generic application before publication/specialization uses the corresponding product.

## 12. Failure cases

| Case | Result |
|---|---|
| layout attribute reserves hidden lock on class deriving Hash | lock ignored by derivation |
| packed data storage with `deriving Eq, Hash` | derive over logical components |
| attribute calls an imagined `addConformance(Eq)` API | impossible; no such capability exists |
| provider fills declared method used as explicit trait witness | legal if ordinary conformance checking accepts it |
| attribute tries to synthesize missing trait requirement method | rejected unless independent derivation already created canonical target |
| passive metadata is consumed by a derivation whose spec names it | legal |
| passive metadata attempts to change Eq laws without Eq spec amendment | no effect / reject if claimed as derivation input |

## 13. Derivation invariants

| ID | Rule |
|---|---|
| ATTR-DERIVING-AUTHORITY | attribute protocols never create nominal conformance |
| ATTR-DERIVE-LOGICAL | derivation consumes logical state, not hidden/physical state |
| ATTR-DERIVE-METADATA-OWNER | only the derivation spec decides which attributes affect that derivation |
| ATTR-DERIVE-EQ-HASH-LAWS | Eq/Hash customization requires explicit law-preserving specification |
| ATTR-DERIVE-EXISTING-WITNESS | attribute-provided behavior targets an existing callable/witness declaration |
| ATTR-DERIVE-CHAIN | derivation-owned synthesized declarations retain derivation authority/provenance |
