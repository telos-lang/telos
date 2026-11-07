# Reflection authority

Status: ratified within the future proposal on 2026-11-06, revised 2026-11-07.

This document defines the authority boundary for reflection and first-class
reflective capabilities. It does not introduce a general effect or capability
type system. These rules complement viewer-relative surfaces
([surfaces.md](surfaces.md)), descriptors ([reflection.md](reflection.md)),
families ([families.md](families.md)), and proxy reflection
([typed-interception.md](typed-interception.md)).

## Identity and observation

- **AUTH-IDENTITY-INDEPENDENT.** Authority never changes the semantic identity
  of a type, selector, declaration, product, sum, family fragment, or
  descriptor.
- **AUTH-OBSERVATION-RELATIVE.** Authority may restrict which metadata a caller
  can observe about an otherwise identical semantic entity.
- **AUTH-CACHE-NOT-AUTHORITY.** Metadata cached or interned under stronger
  authority is not thereby observable to a weaker caller. A cache stores data,
  not permission.
- **AUTH-DESCRIPTOR-PROJECTION.** A canonical descriptor preserves semantic
  identity, but its raw storage is not permission to inspect private structural
  fields. Public metadata queries use viewer-aware projections.

## Structural reflection

- **AUTH-STRUCTURAL-CLASSIFICATION.** Whether a type is a `Product` or `Sum`
  is a global semantic fact and does not depend on the viewing module.
- **AUTH-STRUCTURAL-SHAPE.** The shape of an opaque or private `data`
  declaration is observable only with sufficient authority. This includes
  product components and their types, the private variant universe, and
  private variant payload shape.
- **AUTH-NO-VIEWER-CONFORMANCE.** Trait conformance does not vary by viewer to
  hide structural metadata. `T |= Product` and `T |= Sum` remain global facts.
- **AUTH-STATIC-SHAPE-PUBLIC.** A public static associated `Shape` projection
  is available only when exposing it cannot reveal information inaccessible
  to any valid user of that projection.

`Product` and `Sum` remain classification traits and do not unconditionally
expose private shape. Full shape comes from authority-sensitive descriptor
reflection. A compiler-derived public structural capability may expose static
shape when the entire shape is globally public; its exact name and API remain
open.

Canonical descriptor identity may be compared independently of authority, but
the raw stored descriptor representation is not itself a public structural
reflection API. Viewer-aware projection controls which private selector,
variant, component, and payload metadata can be observed.

This applies equally to products, sums, and variants: knowing that a value
belongs to a sum does not grant authority to enumerate private variants or
inspect their payloads. Reflection cannot bypass source visibility or
exhaustiveness rules.

`Sum.variants(viewedFrom:)` is structural reflection and therefore remains
viewer-relative. `Enum`, by contrast, is an ordinary behavioral capability.
A sum opts into compiler-generated enumeration only by writing `deriving Enum`.
That explicit declaration intentionally exports the ability to construct and
enumerate its nullary values through the `Enum` API, even when a variant is
otherwise non-public; it does not export the hidden variant's selector, name,
descriptor metadata or structural reflection.

## Family capability provenance

- **AUTH-CAPABILITY-PROVENANCE.** A family that includes non-public members
  carries hidden provenance for the authority under which its fragment was
  acquired.
- **AUTH-CAPABILITY-NO-ESCALATE.** Moving, storing, binding, converting, or
  wrapping a family cannot increase its authority.
- **AUTH-CAPABILITY-POSSESSION.** Possession of a legitimately delegated,
  authority-bearing family is sufficient to invoke its captured fragment.
- **AUTH-DELEGATION-EXPLICIT.** Crossing a module authority boundary with a
  family containing non-public capability must be auditable and explicitly
  marked when the compiler can identify the boundary. Acquiring authority and
  delegating authority already acquired are distinct acts; the exact source
  syntax remains open.
- **AUTH-LINT-NOT-SAFETY.** `FAM-ESCAPE-LINT` audits delegation. It is not the
  safety boundary. Safety comes from controlled acquisition and immutable
  provenance.

The same non-delegation rule, if adopted later, must cover closures and
equivalent capabilities rather than families alone.

## Proxies

`REFL-NO-UNWRAP` remains the reflection boundary for proxies:

- proxy attenuation limits observation and capability;
- privileged cached reflection cannot unwrap through a weaker handle;
- final and sacred member rules remain separate and govern interception
  eligibility.

The exact generated proxy type and target-effective finality follow PROXY-GENERATED-TYPE and FIN-TARGET-EFFECTIVE. Authority to observe a safe stub does not grant access to target state.

## Examples and future tests

For an opaque `data Rational private(numerator: Int, denominator: Int)` outside
its owner, `Rational |= Product` may remain true while full private
`ProductShape` is unavailable. Inside the owner, privileged reflection can
observe it. A runtime cache populated inside the owner must still hide that
shape from an unprivileged viewer.

A family created with access to a private selector may be intentionally
returned as a capability. Its recipient may invoke that fragment, but cannot
manufacture a stronger family or recover unrelated private authority.

Future implementation tests should verify global `Product`/`Sum` conformance,
viewer-sensitive shape projection without changing descriptor identity, cache
non-authority, immutable family provenance across wrapping/binding, and
explicit delegation diagnostics where the compiler can identify the boundary.
