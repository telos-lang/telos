# Attributes and trait derivation

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: coordination between attribute layout/implementation
products and independently authorized nominal derivation such as
`deriving (Eq, Hash)`.

## 1. Two distinct mechanisms

**Attribute derivation** means a `LayoutDerive` or
`ImplementationDerive` protocol that derives physical representation or
implementation behind existing declarations.

**Nominal trait derivation** means a language-owned `deriving X` rule that may
establish conformance/witness products.

They are deliberately not equivalent.

> **ATTR-DERIVING-AUTHORITY.** `Attribute`, `LayoutDerive` and
> `ImplementationDerive` never manufacture `T |= Trait` evidence. Only an
> independently specified derivation request/rule has that authority.

## 2. Candidate Eq/Hash opt-in policy and accepted-owner amendment

The accepted `docs/spec/lang/traits/derivation.md` currently describes when
the compiler may derive Eq/Hash evidence for data and identity-bearing classes,
but it does not make this candidate's explicit source opt-in the owner of that
decision.

The accepted owner now states the explicit opt-in (DERIVE-EXPLICIT in
`docs/spec/lang/traits/derivation.md`). The parser elaborates each accepted
request into one ordinary conformance (`telos-ast/src/derivation.rs`) before
any semantic phase, so checking, coherence and compilation see one evidence
source.

The policy:

- Eq derivation is requested explicitly with `deriving Eq` or as one member of
  a parenthesized derivation list;
- Hash derivation is requested explicitly with `deriving Hash` or as one
  member of that list;
- `Hash` remains independent of `Eq`; requesting Hash never implicitly
  requests Eq;
- the compiler still accepts a requested derivation only when the accepted
  Eq/Hash evidence/law requirements are satisfied for the exact applied type;
- promotion of this candidate therefore **amends** the accepted derivation
  owner from implicit/may-derive wording to explicit opt-in wording.

Multiple derivation names form an unordered semantic request set:

```telos
data point (
  x: Int,
  y: Int,
) deriving (Eq, Hash)

data point2 (
  x: Int,
  y: Int,
) deriving (Hash, Eq)
```

The two declarations request the same Eq/Hash derivation capabilities. Source
order has no wrapper/composition meaning. The compiler may dependency-order
the derivation implementations internally.

Duplicate requests in one clause are rejected as redundant declaration input:

```telos
data invalid (_ value: Int) deriving (Eq, Eq)
```

This differs intentionally from attribute order, which is semantic for
implementation transforms and interceptors.

**ATTR-DERIVATION-SET.** A parenthesized `deriving (...)` clause denotes an
unordered duplicate-free set of derivation requests.

## 3. Representation plus Eq/Hash

```telos
data packet (
  @bits(3)
  flags: Int,

  @bits(5)
  mode: Int,
) deriving (Eq, Hash)
```

Two operations occur:

1. `@bits` chooses physical backing for already-declared logical components;
2. `deriving (Eq, Hash)` authorizes Eq/Hash derivation under its own laws.

The attribute does not cause `packet |= Eq` or `packet |= Hash`.

## 4. Logical derivation boundary

Nominal derivation observes semantic declaration state, not implementation
storage:

```text
logical state:
  flags: Int
  mode: Int

possible physical representation:
  packed storage chosen by @bits

Eq/Hash derivation inputs:
  flags, mode

not derivation inputs:
  raw packed word as extra state
  caches
  locks
  reactive nodes
  breaker counters
  wrapper/interceptor identity
```

**ATTR-DERIVE-LOGICAL.** Hidden slots and physical representation never become
implicit logical components.

## 5. Storage adapters

A `StorageRepresentation<T>` preserves the logical `T` domain. Nominal
derivation therefore asks for evidence required by the logical component type,
not by the adapter's `Physical` associated type.

A weak handle cannot turn pointer identity into derived equality. An atomic
word cannot make the machine word rather than its logical value the Hash
witness domain.

## 6. Identity-bearing class state

Class attributes may reserve locks/caches/etc. Those are operational state and
do not silently join identity Eq/Hash.

```telos
class cache {
  @synchronized
  get(_ key: Key) -> Option<Value> { ... }
} deriving (Eq, Hash)
```

Whatever exact class Eq/Hash derivation policy is accepted remains the owner of
the witness. The hidden synchronization slot is irrelevant unless that owner
explicitly specifies otherwise.

## 7. Passive metadata consumed by a derivation

A derivation owner may explicitly define passive attributes as inputs.

For example a future JSON derivation might specify:

```telos
data jsonName(_ name: String)
impl Attribute for jsonName {}

data user (
  @jsonName("user_id")
  id: UserId,

  name: String,
) deriving Json
```

`jsonName` has no derivation authority itself. `deriving Json` owns the
meaning of that metadata.

## 8. Eq/Hash customization remains closed

This proposal does not introduce generic `@ignoreEq`, `@hashByIdentity`,
or other arbitrary Eq/Hash customization.

Those hooks could violate:

- Eq reflexivity/symmetry/transitivity;
- canonical key-equivalence/hash agreement;
- data's complete logical-state model;
- coordination between Eq and Hash witnesses.

Any such feature must amend the Eq/Hash owner and define a law-preserving
policy there.

## 9. Derived callable targets

A compiler-owned derivation may be specified to create a canonical witness or
callable declaration.

Once that declaration exists, an implementation attribute may transform it
only if:

- the derivation owner permits mediation/transformation;
- a canonical typed target is exposed;
- the transform preserves the exact contract;
- the derivation law remains valid.

Authority flows:

```text
source deriving X
  ↓
X's compiler-owned derivation creates witness/conformance/callable product
  ↓
canonical target may become transformable if X permits it
  ↓
attribute transforms implementation only
```

The attribute never becomes the origin of the conformance.

## 10. Explicit method witnesses

An attribute may provide a body for an already-declared method that later serves
as an ordinary explicit trait witness:

```telos
class settings {
  @config("DATABASE_URL")
  databaseUrl -> String
}
```

Conformance checking sees the completed ordinary method and applies the normal
trait rules. The provider does not call an `addConformance` API.

## 11. Ordering

```text
logical structure + deriving requests
  ↓
layout derivation
  ↓
nominal trait derivation over logical state
  ↓
implementation derivation
  ↓
registration
  ↓
dynamic binding
  ↓
freeze/publication
```

This lets representation eligibility be known without giving layout ownership
of conformance semantics.

## 12. Generic declarations

Ordinary generic constraints compose:

```telos
data box<T> where T |= Eq (
  @compact
  value: T,
) deriving Eq
```

The attribute may add its own representation eligibility constraints through
its applicable `LayoutDerive` conformance. Both sets of evidence must hold for
the relevant exact application.

## 13. Failure matrix

| Case | Result |
|---|---|
| class derives Hash and an attribute reserves a lock | lock excluded from derivation |
| data uses packed storage with Eq/Hash derivation | derive over logical components |
| attribute attempts `addConformance(Eq)` | impossible: no authority/API |
| provided ordinary method later satisfies a trait requirement | normal conformance rules decide |
| attribute attempts to synthesize a missing trait method | rejected unless an independent derivation already created that callable |
| derivation spec explicitly consumes passive metadata | legal |
| passive metadata attempts to rewrite Eq/Hash law without owner amendment | no authority |

## 14. Derivation invariants

| ID | Rule |
|---|---|
| ATTR-DERIVING-AUTHORITY | attribute protocols do not create nominal conformance |
| ATTR-DERIVATION-SET | multiple derivation names are an unordered duplicate-free request set |
| ATTR-DERIVE-LOGICAL | nominal derivation consumes logical state |
| ATTR-DERIVE-METADATA-OWNER | only a derivation owner decides which attributes influence it |
| ATTR-DERIVE-EQ-HASH-LAWS | Eq/Hash customization requires an explicit law-preserving owner amendment |
| ATTR-DERIVE-EXISTING-WITNESS | provider/transformer behavior targets an already-declared or derivation-owned callable |
| ATTR-DERIVE-PROVENANCE | derivation-created products retain derivation provenance after implementation transformation |

## CLI metadata

The [CLI derivation rule](../../lang/traits/derivation.md#cli-argument-conformance)
owns the explicit request and witness. Field roles, aliases, help and
defaults are inputs to that rule. An attribute on its own supplies no
`CliArguments` evidence.
