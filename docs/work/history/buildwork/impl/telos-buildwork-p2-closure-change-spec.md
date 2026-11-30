# Telos Buildwork P2 Closure — Required Document Changes and Additions

**Status:** Proposed buildwork maintenance plan  
**Scope:** `docs/work/history/buildwork/**` only  
**Repository baseline:** `telos-lang/telos`, `main`, reviewed 2026-11-06  
**Buildwork decision-log baseline:** through `BW-132`  
**Purpose:** Specify the exact documentation changes required to close the ten P2 findings identified in the ratified buildwork audit before the affected proposal areas are treated as implementation-ready.

---

## 1. Purpose and authority

This document is a **buildwork maintenance specification**. It does not itself ratify any semantic change and does not amend the current Telos language contract under `docs/specs`.

The current `docs/work/history/buildwork/README.md` states that:

- `considering/` holds undecided proposals;
- `ratified/` holds decisions settled within the future proposal;
- `probes/` holds experiments and open hypotheses;
- current normative language authority remains under `docs/specs` until buildwork decisions are adopted by their owning specifications.

The changes below therefore have two phases:

1. **Buildwork closure:** amend or add proposal documents so the future proposal is internally coherent.
2. **Specification adoption:** separately migrate the settled decisions into the current owning specifications when their owners approve adoption.

This plan intentionally avoids creating a new document where an existing ratified document already owns the semantic area. New ratified documents are proposed only where the affected rules are cross-cutting enough that leaving them distributed would create duplicated or contradictory semantic authority.

---

# 2. P2 findings covered

The plan closes these ten findings:

| ID in this plan | Finding | Existing primary owner |
|---|---|---|
| P2-01 | `MethodTable.resolve` generic semantics | `ratified/methods.md`, `ratified/route-sets.md` |
| P2-02 | `Intersection` canonicalization | `docs/spec/lang/reflection/runtime-typing.md`, current type-algebra specs |
| P2-03 | alpha-normalization of generic route descriptors | `docs/spec/lang/reflection/runtime-typing.md`, `docs/spec/lang/reflection/runtime-typing.md`, `ratified/route-sets.md` |
| P2-04 | singleton descriptor payload restriction | `docs/spec/lang/reflection/runtime-typing.md` |
| P2-05 | family authority escape enforcement | `ratified/families.md` |
| P2-06 | opaque `Product` reflection leakage | `docs/spec/lang/product/sums-and-variants.md`, reflection authority |
| P2-07 | route-set diagnostic representation | `ratified/route-sets.md`, `ratified/errors.md` |
| P2-08 | `From` static-vs-dynamic semantic divergence | `ratified/conversions.md`, `ratified/route-sets.md` |
| P2-09 | `From` purity/totality only being a law | `ratified/conversions.md` |
| P2-10 | `ProjectIdentity` cross-session semantics | `docs/spec/lang/reflection/metadata.md` |

The main architectural rule for these changes is:

> **Do not create a second semantic authority.** Descriptor normalization must reuse the canonical Telos type algebra; reflective route resolution must reuse dispatch selection; authority checks must not alter semantic type identity; conversion must not introduce a private dispatch model.

---

# 3. Required buildwork tree after this change

The existing buildwork top-level structure remains unchanged:

```text
docs/work/history/buildwork/
├── README.md
├── considering/
├── probes/
├── proto/
└── ratified/
```

Two new ratified documents should be added:

```text
docs/work/history/buildwork/ratified/
├── descriptor-canonicalization.md      # NEW
├── reflection-authority.md             # NEW
└── ... existing ratified documents
```

No new `considering/` proposal is required for the settled requirements in this plan.

One optional probe is recommended only if the implementation team cannot establish the required effect/termination metadata path for `From` without further experimentation:

```text
docs/work/history/buildwork/probes/
└── 17-from-contract-evidence.md        # OPTIONAL, only if implementation evidence is unresolved
```

The probe must not weaken the semantic contract. Its purpose is to test how the already-required `From` contract is proven, not whether the contract exists.

---

# 4. Change matrix

## 4.1 Files to create

| File | Action | Purpose |
|---|---|---|
| `docs/spec/lang/reflection/descriptor-canonicalization.md` | **Create** | One authority for normalized descriptor formation, intersection canonicalization, generic binder alpha-normalization, semantic fingerprints, and singleton descriptor admission. |
| `docs/spec/lang/reflection/authority.md` | **Create** | One authority for observation authority versus semantic identity, structural representation privacy, family capability provenance/delegation, and cache non-authority. |
| `probes/17-from-contract-evidence.md` | Optional | Implementation probe for proving termination/no-raise/effect summaries on `From`; only create if the existing semantic effect infrastructure cannot directly satisfy the ratified contract. |

## 4.2 Files to amend

| File | Required change |
|---|---|
| `README.md` | Add the two new ratified documents to the proposal-document table; add proposed BW decisions; update implementation-order gates; remove resolved open questions; add remaining new open questions only where genuinely unresolved. |
| `docs/spec/lang/reflection/runtime-typing.md` | Replace underspecified `Intersection(... normalized)` wording with a normative cross-reference to descriptor canonicalization; replace stale `Case` wording with `Variant`; restrict `Singleton`; clarify TypeId/representation identity versus semantic type equality; define canonical descriptor construction as the only interning path. |
| `docs/spec/lang/reflection/runtime-typing.md` | Separate semantic binder identity from source parameter names; update `CallableSignature`/parameter descriptor model accordingly; define normalized signature construction; cross-reference reflection authority for public metadata projection. |
| `ratified/route-sets.md` | Use semantic descriptor fingerprints rather than canonical text for route ordering; specify fixed-`G` reflective selection; add deterministic route-miss diagnostic frontier; amend `From` integration to match final conversion decision; cross-reference descriptor normalization. |
| `ratified/methods.md` | Replace incomplete `MethodTable.resolve(selector, arguments)` with fixed-`G` resolution plus Dynamic resolution that returns inferred type arguments; explicitly reuse dispatcher semantics. |
| `ratified/families.md` | Recast `FAM-ESCAPE-LINT` as deliberate capability delegation auditing; define authority provenance/no-escalation; cross-reference `reflection-authority.md`. |
| `docs/spec/lang/product/sums-and-variants.md` | Remove the unresolved opaque-Product leak by separating global `Product`/`Sum` classification from authority-sensitive representation observation; apply the same rule to variants and sums. |
| `ratified/conversions.md` | Resolve `as` versus direct `T.from` divergence; define one normal route-selection model; replace unenforced `FROM-TOTAL` prose with an enforceable semantic contract; clarify resource exhaustion. |
| `docs/spec/lang/reflection/metadata.md` | Replace bare ephemeral `ProjectIdentity(raw: Int)` equality semantics with scoped session identity; make persistence rules explicit. |
| `ratified/errors.md` | Clarify how a route-set arm miss lowers to existing `TypeError(expected, actual, site)`; no new public error type required. |
| `ratified/typed-dispatch.md` | Cross-reference the final dynamic generic inference + route selection algorithm so reflective Dynamic resolution cannot diverge; align cache wording with selected-arm argument-type dependence where necessary. |
| `ratified/surfaces.md` | Fix the existing send-typing wording that obtains `RouteFor` for a route set and then incorrectly types the send via `RouteAt`; cross-reference `ResultFor`/`Applies` for multi-arm routes. |
| `docs/spec/lang/reflection/structural.md` | Add a short privacy cross-reference if structural shape is exposed here; recognized product identity does not imply public structural-observation authority. |

## 4.3 Files that should not become new semantic owners

Do **not** create separate ratified documents named like:

```text
method-table-resolution.md
route-diagnostics.md
from-purity.md
project-identity.md
opaque-products.md
```

Those concerns already have primary owners. Creating separate files for each would make the proposal harder to keep coherent and would duplicate rules.

---

# 5. New ratified document: `descriptor-canonicalization.md`

## 5.1 Purpose

Create:

```text
docs/spec/lang/reflection/descriptor-canonicalization.md
```

This file becomes the **single buildwork authority for canonical reified descriptor formation**.

It must not redefine Telos's semantic type algebra. It must state that buildwork descriptor construction delegates to the canonical type algebra already specified under the current type specifications when adopted.

The file should cover:

1. descriptor interning and canonical formation;
2. intersection normalization;
3. union/intersection canonical member ordering as needed by descriptors;
4. generic binder alpha-normalization;
5. canonical semantic fingerprints;
6. singleton descriptor admission;
7. representation identity versus semantic type equality;
8. artifact portability of descriptor payloads.

## 5.2 Required opening status text

Recommended shape:

```markdown
# Descriptor canonicalization

Status: ratified within the future proposal on YYYY-MM-DD.

This document defines canonical formation of reified descriptor values. It does
not define a second type algebra. Semantic equivalence, subtyping, union and
intersection laws remain owned by the canonical Telos type system. Descriptor
construction normalizes through that authority before interning.
```

## 5.3 Required intersection rules

The new document must state at least these invariants.

### `DESC-INTERSECTION-NORMAL`

Every stored `TypeDescriptor::Intersection` is in canonical normalized form.

### `DESC-INTERSECTION-FLAT`

An `Intersection` never directly contains another `Intersection`.

### `DESC-INTERSECTION-IDENTITIES`

Canonical formation applies the existing type-algebra identities:

```text
A & Any     = A
A & Never   = Never
A & A       = A
A & B       = A when A <: B
```

### `DESC-INTERSECTION-CARDINALITY`

After normalization:

```text
0 members -> Any / Top
1 member  -> that member directly
2+        -> TypeDescriptor::Intersection
```

The descriptor variant therefore never stores zero or one member.

### `DESC-INTERSECTION-ORDER`

Members are sorted by a deterministic semantic descriptor fingerprint, not by:

- source order;
- display text;
- memory address;
- source binder names;
- process-local allocation IDs.

### `DESC-NO-DISTRIBUTIVE-EXPANSION`

Canonical descriptor formation does not require distribution of intersection over union.

The existing Telos normalization model deliberately permits semantic equivalence to be broader than one eager structural representation where full normalization would be pathological.

## 5.4 Required representation/equality distinction

`reified-types.md` currently over-associates hash-consing with descriptor equality. The new document must establish:

### `DESC-INTERN-REPRESENTATION`

A `TypeId` identifies one interned canonical **representation**.

### `DESC-EQUIVALENCE-SEMANTIC`

Semantic type equivalence is defined by the canonical type relation, not by pointer or intern-node equality alone.

### `DESC-CANONICAL-UNIQUE`

Within a fragment whose canonicalizer is complete, semantically equivalent values normalize to the same descriptor representation and therefore the same `TypeId`.

### `DESC-INTERN-NOT-PROOF`

Outside such fragments, distinct canonical representations may still be semantically equivalent. Intern-node identity must never be used as a substitute for semantic equivalence unless the relevant fragment explicitly guarantees canonical completeness.

This prevents the future proposal from forcing a complete normal form for every possible type expression merely to preserve descriptor interning.

## 5.5 Required alpha-normalization rules

The new document must define semantic binder identity independently from source names.

### `DESC-BINDER-SEMANTIC`

A generic binder's semantic identity is determined by its binder scope and canonical position.

Source names such as `T` and `U` are metadata only.

### `DESC-ALPHA`

These signatures have the same canonical callable descriptor:

```telos
f<T>(_ x: T) -> T
f<U>(_ x: U) -> U
```

### `DESC-BINDER-SCOPE`

Nested binders and shadowing are represented by an unambiguous canonical scheme such as:

```text
binder depth + parameter index
```

or an equivalent canonical binder identity.

The exact Rust representation is implementation-specific.

### `DESC-BOUND-NORMAL`

Generic bounds are themselves normalized and canonically ordered wherever their source order is not semantic.

Equivalent examples:

```telos
<T> where T |= Hash, T <: Value
<U> where U <: Value, U |= Hash
```

must not differ solely because of binder spelling or bound order.

### `DESC-SOURCE-NAME-METADATA`

Source parameter names remain available through declaration/reflection metadata but do not participate in callable type identity, route-set equality, protocol equality, or canonical route ordering.

## 5.6 Required semantic fingerprint rules

Introduce a buildwork concept such as:

```text
DescriptorFingerprint
```

It need not be a Telos-visible type.

Requirements:

### `DESC-FINGERPRINT-DETERMINISTIC`

The fingerprint is deterministic for the same normalized semantic representation.

### `DESC-FINGERPRINT-NO-SOURCE-NAME`

It does not include generic source binder names or source-order accidents.

### `DESC-FINGERPRINT-NO-RUNTIME-ID`

It does not use pointer addresses, session-local interner numbers, or runtime object allocation identity.

### `DESC-FINGERPRINT-ORDERING`

`ROUTE-CANONICAL` may use this fingerprint as the stable tie-breaker for otherwise unordered canonical arm packs.

If a durable artifact fingerprint is needed, the durable encoding must be explicitly portable rather than simply persisting an in-memory `TypeId`.

## 5.7 Required singleton rules

Replace the broad conceptual payload:

```telos
Singleton(_ value: Any)
```

with the invariant:

> A singleton descriptor may be formed only from a canonical static semantic value admitted by the static-value subsystem.

Required invariants:

### `DESC-SINGLETON-STATIC`

Arbitrary runtime values cannot form singleton type descriptors.

### `DESC-SINGLETON-NO-PROMOTION`

`TypeDescriptor.of(v)` does not create a singleton descriptor merely because a concrete runtime value is known.

For example:

```text
TypeDescriptor.of(3) == Int
```

remains valid.

### `DESC-SINGLETON-CANONICAL`

The descriptor interner keys singleton payloads by canonical static-value identity, not arbitrary runtime `Any` object representation.

Conceptually, an implementation may use:

```text
Singleton(StaticValueId)
```

internally even if the public reflective projection materializes a Telos value.

### `DESC-SINGLETON-NO-HEAP-CAPTURE`

A singleton descriptor never retains an arbitrary mutable runtime object graph.

### `DESC-SINGLETON-PORTABLE`

Only static values with portable artifact encodings may be persisted in portable compiled artifacts.

Session-local static values, if supported, remain nonportable.

## 5.8 Required complexity rule

Add:

### `DESC-NORMALIZATION-BOUNDED`

Descriptor normalization must terminate for supported descriptor fragments and must not require exponential distributive expansion.

Subtype-redundancy elimination may use memoized semantic relation queries.

If buildwork later introduces explicit normalization budgets, budget exhaustion must not permit the system to assert an incorrect equivalence.

## 5.9 Required cross-references

The new file should be linked from:

- `reified-types.md`;
- `reflection.md`;
- `route-sets.md`;
- `README.md`.

---

# 6. Amend `reified-types.md`

File:

```text
docs/spec/lang/reflection/runtime-typing.md
```

## 6.1 Replace stale variant terminology

The file still contains the stale shape:

```telos
Case(_ sum: TypeDescriptor, _ name: Symbol)
```

even though `BW-094` ratified:

```text
TypeDescriptor::Variant(sum, selector)
```

Change the descriptor declaration to the ratified vocabulary.

Recommended form:

```telos
intrinsic data TypeDescriptor {
  Applied(_ head: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)
  Variant(_ sum: TypeDescriptor, _ selector: Selector)
  Existential(_ trait: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)
  Tuple(_ elements: PositionalPack<TypeDescriptor>)
  Record(_ row: RecordRowDescriptor)
  Callable(_ signature: CallableSignature)
  Routes(_ arms: PositionalPack<CallableSignature>)
  Intersection(_ members: PositionalPack<TypeDescriptor>)
  Surface(_ surface: SurfaceDescriptor)
  Union(_ members: PositionalPack<TypeDescriptor>)
  Singleton(_ value: Any)
  Meta(_ instance: TypeDescriptor)
  Parameter(_ parameter: TypeParameterDescriptor)
  Top
  Bottom
}
```

Then immediately constrain `Singleton` via `DESC-SINGLETON-*`; the field spelling need not imply arbitrary construction.

Also replace prose references to "exact case" with "exact variant" where they refer to sum variants.

## 6.2 Rewrite `REIFY-INTERNED`

Replace any wording equivalent to:

```text
descriptors are hash-consed, so == on descriptors is identity
```

with a distinction between:

- canonical representation interning;
- semantic type equality/equivalence;
- `TypeId`.

Recommended semantic statement:

```text
REIFY-INTERNED.
Every canonical descriptor representation is hash-consed and receives a TypeId.
Representation identity is therefore cheap. Semantic type equivalence remains
the shared type relation. In fragments with complete canonicalization, equivalent
types share one representation; no broader equivalence is inferred solely from
intern-node identity.
```

## 6.3 Make descriptor construction canonical-only

Add:

### `REIFY-CANONICAL-CONSTRUCTION`

No subsystem constructs `Union`, `Intersection`, `Callable`, `Routes`, `Surface`, `Singleton` or other composite descriptors by directly allocating a raw descriptor node.

All construction goes through the canonical descriptor factory/type-algebra authority.

This should apply to:

- compiler semantic construction;
- runtime reification;
- reflection;
- artifact loading;
- VM generic instantiation.

## 6.4 Cross-reference the new authority

Add near the descriptor declaration:

```text
Canonical descriptor formation is specified by
[descriptor-canonicalization.md](../../../../spec/lang/reflection/descriptor-canonicalization.md).
```

---

# 7. Amend `reflection.md`

File:

```text
docs/spec/lang/reflection/runtime-typing.md
```

## 7.1 Split semantic generic binders from source metadata

The current structure embeds:

```telos
TypeParameterDescriptor(
  name: Symbol,
  kind: Kind,
  variance: Variance,
  bounds: PositionalPack<BoundDescriptor>,
)
```

directly in `CallableSignature`.

That is acceptable only if `name` is explicitly excluded from semantic identity. The document currently does not make that distinction strong enough.

Choose one of these two specification shapes.

### Preferred shape

Introduce a semantic binder descriptor:

```telos
intrinsic data GenericParameterDescriptor(
  index: Int,
  kind: Kind,
  variance: Variance,
  bounds: PositionalPack<BoundDescriptor>,
)
```

and keep source-name metadata on declaration objects.

Then:

```telos
intrinsic data CallableSignature(
  generics: PositionalPack<GenericParameterDescriptor>,
  parameters: PositionalPack<ParameterDescriptor>,
  result: TypeDescriptor,
  isConst: Bool,
)
```

### Acceptable transitional shape

Keep `name` in `TypeParameterDescriptor`, but add a normative rule that descriptor structural equality/hashing for canonical callable types ignores the name component.

This is less clean because the proposal otherwise claims descriptors are ordinary structural `intrinsic data`. The preferred model avoids making one field magically nonstructural.

## 7.2 Declaration parameter metadata

`TypeConstructor.parameters` may continue to expose source parameter names because a declaration parameter has a stable owning declaration.

Its semantic identity should still be:

```text
TypeConstructor + parameter index
```

not the source spelling.

Add a rule equivalent to:

### `REFL-PARAMETER-IDENTITY`

Reflection exposes source parameter names, but semantic parameter references are owner/index or binder-scope/index identities. Renaming a type parameter without changing its semantic declaration does not alter the represented type.

## 7.3 Bound normalization

State that the `bounds` field shown by canonical descriptor reflection is already normalized according to `DESC-BOUND-NORMAL`.

If source-order inspection is desired for tooling, it belongs in source/declaration metadata, not canonical semantic descriptors.

## 7.4 Authority cross-reference

Add a short rule:

```text
REFL-AUTHORITY.
Reflection authority controls which metadata may be observed. It does not
change semantic type identity. The general authority rules are specified by
reflection-authority.md.
```

---

# 8. New ratified document: `reflection-authority.md`

## 8.1 Purpose

Create:

```text
docs/spec/lang/reflection/authority.md
```

The existing proposal scatters authority rules across:

- `RELF-NO-UNWRAP`;
- viewer-relative surfaces;
- family captured authority;
- private metadata;
- future structural reflection.

This file should establish the common model.

Its purpose is not to add a general effect/capability type system. It defines the authority boundary for buildwork reflection and first-class reflective capabilities.

## 8.2 Core distinction

The document must establish:

### `AUTH-IDENTITY-INDEPENDENT`

Authority never changes the semantic identity of a type, selector, declaration, product, sum, family fragment or descriptor.

### `AUTH-OBSERVATION-RELATIVE`

Authority may restrict the metadata a caller may observe about an otherwise identical semantic entity.

### `AUTH-CACHE-NOT-AUTHORITY`

Caching or interning information obtained under stronger authority must never make that information observable to a weaker caller.

A cache stores data, not permission.

## 8.3 Structural reflection privacy

Add:

### `AUTH-STRUCTURAL-CLASSIFICATION`

Whether a type is a `Product` or `Sum` is a global semantic fact and does not depend on the viewing module.

### `AUTH-STRUCTURAL-SHAPE`

The structural shape of an opaque/private `data` declaration is observable only with sufficient authority.

This includes:

- product field/component shape;
- private component types;
- private variant universe;
- private variant payload shape.

### `AUTH-NO-VIEWER-CONFORMANCE`

Trait conformance must not vary by viewer merely to hide structural metadata.

Do **not** solve opaque products by making:

```text
T |= Product
```

true inside the owner and false outside.

## 8.4 Static associated-shape rule

The file should settle the key abstraction leak:

> An unconditional public associated type projection cannot return private structure.

Therefore add one of these models.

### Recommended model

`Product` and `Sum` remain classification traits and do not unconditionally expose private shape.

Conceptually:

```telos
sealed trait Product {
  type Kind: ProductKind
}
```

Full shape is obtained through an authority-sensitive reflective operation.

A separate compiler-derived public structural capability may expose static shape only when the entire shape is globally public.

For example, conceptually:

```telos
sealed trait StructuralProduct |= Product {
  type Shape: ProductShape
}
```

The exact public trait name may be chosen elsewhere.

### Required invariant

`AUTH-STATIC-SHAPE-PUBLIC`:

> A static associated `Shape` projection is available only when exposing it cannot reveal information inaccessible to any valid user of that projection.

## 8.5 Family capability authority

The same document should centralize the interpretation of `FAM-AUTHORITY-CAPTURED`.

Add:

### `AUTH-CAPABILITY-PROVENANCE`

A family created with access to non-public members carries the creator's authority as hidden provenance.

### `AUTH-CAPABILITY-NO-ESCALATE`

Moving, storing, binding, converting, or wrapping a family cannot increase its authority.

### `AUTH-CAPABILITY-POSSESSION`

Possession of an authority-bearing family is itself capability to invoke the captured fragment.

This is deliberate capability delegation, analogous to a closure that captures private authority.

### `AUTH-DELEGATION-EXPLICIT`

Crossing a module authority boundary with a family containing non-public capability must be auditable and explicitly marked when the compiler can identify the boundary.

The exact syntax may remain a separate source-syntax decision, but the semantic distinction must be ratified:

```text
acquiring authority != delegating already-acquired authority
```

### `AUTH-LINT-NOT-SAFETY`

`FAM-ESCAPE-LINT` is an auditing mechanism, not the fundamental safety mechanism. Access safety comes from controlled acquisition plus immutable provenance.

## 8.6 Proxy compatibility

Cross-reference:

```text
REFL-NO-UNWRAP
```

and state:

- proxy attenuation is an observation/capability boundary;
- privileged cached reflection cannot unwrap later through a weaker handle;
- final/sacred rules remain separate and continue to govern interception eligibility.

This new file does not resolve the previously identified proxy physical-type/finality P0/P1 issues; it only provides the authority foundation relevant to the P2 items.

---

# 9. Amend `sums-and-variants.md`

File:

```text
docs/spec/lang/product/sums-and-variants.md
```

## 9.1 Close the existing open item

Remove the open item:

```text
Product on opaque data
```

by adopting the authority model from `reflection-authority.md`.

## 9.2 Change `Product` shape exposure

The current proposal shape:

```telos
trait Product {
  type Kind: ProductKind
  type Shape: ProductShape
}
```

must not remain universally available for opaque products unless `Shape` is proven not to expose private representation.

Recommended replacement:

```telos
sealed trait Product {
  type Kind: ProductKind
}
```

Then define public structural shape through one of:

1. authority-sensitive reflection on the type descriptor; and/or
2. a compiler-derived structural-reflection capability only for globally visible structure.

## 9.3 Apply the same rule to `Sum`

Do not fix only products.

Audit and amend:

- `Sum` associated variant metadata;
- `Variant.shape`;
- `Enum.variants`;
- any static variant-universe aliases.

Required rule:

### `VARIANT-PRIVACY`

A caller may know that a value belongs to a sum while being unable to enumerate or inspect non-public variants/payload fields.

Matching/exhaustiveness remains governed by the language's source visibility and sum rules; reflection must not become a bypass.

## 9.4 Preserve global compiler-derived conformance

Explicitly state:

```text
Product and Sum conformance is global and compiler-derived.
Visibility affects observation of shape metadata, not conformance.
```

---

# 10. Amend `families.md`

File:

```text
docs/work/history/buildwork/ratified/families.md
```

## 10.1 Replace the security interpretation of `FAM-ESCAPE-LINT`

Current wording makes the lint appear to "guard" captured authority.

Rewrite the Authority section so:

- `FAM-AUTHORITY-CAPTURED` remains;
- the family is explicitly described as a capability;
- captured authority is immutable provenance;
- escape diagnostics audit delegation;
- possession after legitimate delegation is sufficient to activate the family.

## 10.2 Add family-specific invariants

Recommended additions:

### `FAM-AUTHORITY-PROVENANCE`

A family records the authority under which its fragment was acquired.

### `FAM-AUTHORITY-NO-ESCALATE`

No operation on a family may increase that authority.

### `FAM-DELEGATION-CAPABILITY`

A family containing private/non-public members may be intentionally delegated; after delegation, the receiver need not independently possess the original module's lexical access.

### `FAM-DELEGATION-DIAGNOSTIC`

Returning, exporting, storing into public/exported state, or passing across a module boundary an authority-bearing family is diagnosed unless the delegation is explicitly marked where the compiler can prove such a boundary.

### `FAM-DELEGATION-GENERALITY`

If the language later adopts non-delegable private authority, the restriction must apply to closures and equivalent capabilities as well. A family-only non-delegation rule is not sufficient.

## 10.3 Do not type-index authority

Add a non-goal:

> `Family<P>` and related family types are not parameterized by module authority. Authority is capability provenance, not part of the behavioral surface type.

---

# 11. Amend `methods.md`

File:

```text
docs/work/history/buildwork/ratified/methods.md
```

## 11.1 Replace the current incomplete resolver

Current:

```telos
native resolve(
  _ selector: Selector,
  for arguments: PositionalPack<TypeDescriptor>,
) -> Option<DynamicMethod>
```

is insufficient for generic route sets because route semantics require `G` to be fixed before arm selection.

Replace it with two semantic operations.

Recommended surface:

```telos
intrinsic data MethodResolution(
  method: DynamicMethod,
  typeArguments: PositionalPack<TypeDescriptor>,
)

impl MethodTable {
  native lookup(_ selector: Selector) -> PositionalPack<DynamicMethod>

  /// Route selection after the generic instantiation is already fixed.
  native resolve(
    _ selector: Selector,
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<DynamicMethod>

  /// Exactly the generic-inference + selection path of a Dynamic send.
  native resolveDynamic(
    _ selector: Selector,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodResolution>

  const count -> Int { entries.count }
}
```

Exact names can change, but the two operations must remain semantically distinct.

## 11.2 Add invariants

### `MTH-RESOLVE-FIXED-G`

`resolve(sel, G, args)` performs route selection after substituting the supplied `G`.

### `MTH-RESOLVE-DYNAMIC`

`resolveDynamic(sel, args)` runs the same Dynamic generic inference used by dispatch and then performs the fixed-`G` resolution.

### `MTH-RESOLVE-SAME-KERNEL`

Neither reflective API implements an independent route-selection algorithm.

### `MTH-RESOLUTION-CARRIES-G`

A dynamically resolved generic method exposes the exact `G` used to instantiate the route set.

### `MTH-TABLE-SCOPE`

Resolution searches only the arms represented by that `MethodTable`; it does not independently discover inaccessible, conditional, unloaded, or otherwise absent arms.

---

# 12. Amend `route-sets.md`

File:

```text
docs/work/history/buildwork/ratified/route-sets.md
```

This file receives several changes.

## 12.1 Canonical ordering

Current `ROUTE-CANONICAL` uses:

```text
canonical text of the arm pack
```

as a tie-breaker.

Replace this with:

```text
canonical semantic descriptor fingerprint of the normalized arm pack
```

Add:

### `ROUTE-CANONICAL-NO-SOURCE`

Route ordering never depends on source binder spelling, source declaration order, display formatting or process-local IDs.

Cross-reference `descriptor-canonicalization.md`.

## 12.2 Reflective fixed-`G` selection

Amend the Reflection section to align with the new `MethodTable` API.

The semantic order is:

```text
table's effective arm set
→ fix/substitute G
→ test runtime argument descriptors
→ select least admitting arm
```

Dynamic reflective resolution is:

```text
table's effective arm set
→ DSP-DYNAMIC-GENERIC-INFER
→ fixed-G resolution
```

## 12.3 Route-set diagnostic frontier

Add a normative diagnostic subsection.

### `ROUTE-DIAG-FIRST-SLOT`

When an instantiated route set has no admitting arm, identify the first argument slot at which the viable arm frontier becomes empty.

### `ROUTE-DIAG-FRONTIER`

For each slot:

1. start with all candidate arms in the instantiated set;
2. retain only arms that admitted every preceding slot;
3. test the current slot;
4. if none remain, that slot is the failure site.

### `ROUTE-DIAG-EXPECTED-UNION`

At the failure slot:

```text
expected =
  normalized union of the substituted parameter type at that slot
  across the arms viable before testing the slot
```

Example:

```telos
f(_ x: Int)
f(_ x: String)
```

called with `Bool` reports conceptually:

```text
expected: Int | String
actual: Bool
```

### `ROUTE-DIAG-SUBSTITUTED`

The expected types are reported after receiver generic substitution and route `G` substitution.

### `ROUTE-DIAG-ASSIGNED`

If the failed slot is a setter/subscript assigned-value slot, lower the error site to `TypeCheckSite::Assigned(selector)` rather than an ordinary positional argument site.

### `ROUTE-DIAG-BOUNDED`

Diagnostic explanation is bounded and deterministic. Very large route sets may truncate candidate-arm presentation while preserving the exact semantic `expected`, `actual` and failure site.

## 12.4 Internal failure representation

Permit an internal, non-public structure such as:

```text
RouteSelectionFailure {
    selector
    failingSlot
    actualType
    expectedTypes
    viableArms
}
```

but explicitly state:

> This is diagnostic/implementation data, not a new public Telos error hierarchy.

Runtime lowering remains the existing `TypeError`.

## 12.5 `From` integration

Replace the current exact-bind rule if the recommended conversion resolution is adopted.

Withdraw or amend:

```text
CONV-AS-EXACT
FROM-EXACT-WITNESS
```

and replace with:

### `CONV-AS-STATIC-ADMISSION`

For static source type `S`, `T |= From<S>` proves that the conversion route set covers `S`.

### `CONV-AS-SEND`

After `as` chooses user conversion under `AS-ORDER`, the conversion uses the ordinary selecting `T.from(e)` route.

### `CONV-AS-AGREE`

For the same value, target and dispatch world:

```text
e as T
```

and:

```text
T.from(e)
```

select the same conversion arm.

### `CONV-RUNTIME-SPECIALIZE`

A runtime subtype may select a more-specific conversion arm, provided static `From<S>` evidence proves coverage for the static source type.

This removes the proposal's current semantic divergence between the two spellings.

---

# 13. Amend `typed-dispatch.md`

File:

```text
docs/work/history/buildwork/ratified/typed-dispatch.md
```

## 13.1 Make Dynamic generic inference the reusable kernel

Retain `DSP-DYNAMIC-GENERIC-INFER`, but add:

### `DSP-DYNAMIC-INFER-SHARED`

The Dynamic generic-inference operation is a compiler/runtime semantic service used by:

- Dynamic sends;
- `MethodTable.resolveDynamic`;
- any reflective operation that claims to answer which Dynamic route would be invoked.

Reflection does not reproduce the algorithm independently.

## 13.2 Align multi-arm cache wording

The current single-site cache wording must be compatible with route sets.

Clarify that a selected arm can only be cached when the cache key or secondary guard includes the runtime argument-type information necessary to distinguish arms.

A permitted model is:

```text
send-site receiver cache
  -> route-set head / effective entry
  -> argument-TypeId decision cache
  -> selected arm
```

or another semantically equivalent PIC/decision-tree structure.

Do not specify a cache representation as semantic behavior.

## 13.3 Cross-reference diagnostics

State that a Dynamic entry miss inside an existing route-set entry uses `ROUTE-DIAG-*` and becomes `TypeError`, not dNU.

---

# 14. Amend `surfaces.md`

File:

```text
docs/work/history/buildwork/ratified/surfaces.md
```

## 14.1 Fix the send-typing inconsistency

The current "Typing a send" section says, for a multi-arm route:

1. require coverage;
2. type using `RouteFor<T, sel, G, A>`;
3. then type the send by `RouteAt<T, sel, G>`.

That final step is wrong because `RouteAt` intentionally does not reduce for a multi-arm route set.

Replace the phase with:

```text
If the instantiated selector has one arm:
    type the send by RouteAt<T, sel, G>.

If it has multiple arms:
    require T |= Applies<sel, G, A>
    and type the send by RouteFor<T, sel, G, A>,
    with result ResultFor<T, sel, G, A>.
```

Update `SURF-TYPING-MATCHES-DISPATCH` accordingly.

This is not one of the ten P2 findings in isolation, but it is required for the method/route changes to leave the proposal internally consistent.

---

# 15. Amend `errors.md`

File:

```text
docs/work/history/buildwork/ratified/errors.md
```

## 15.1 Keep `TypeError`

Do not introduce a new public error type such as `RouteError`.

Add a short subsection specifying that a route-set arm miss lowers to:

```telos
TypeError(
  expected: <normalized union from ROUTE-DIAG-EXPECTED-UNION>,
  actual: <actual reified argument type>,
  site: <Argument or Assigned>,
)
```

## 15.2 Distinguish selector absence

Preserve:

```text
selector absent entirely -> terminal dispatch miss / dNU rules
selector entry exists but no arm admits -> TypeError
```

This distinction is central to route-set semantics.

## 15.3 Static diagnostics remain richer

State that the compiler may present route candidates, uncovered atoms and meet-arm explanations without changing the runtime public error representation.

---

# 16. Amend `conversions.md`

File:

```text
docs/work/history/buildwork/ratified/conversions.md
```

This file requires the largest semantic amendment.

## 16.1 Replace exact-witness divergence

Current:

```text
FROM-EXACT-WITNESS
CONV-AS-EXACT
```

makes:

```telos
x as T
```

potentially choose a different implementation from:

```telos
T.from(x)
```

when the runtime source is a subtype of its static type.

Replace this with the route-set agreement rules specified in §12.5.

The new model is:

```text
static From<S> evidence:
    admission / coverage proof

ordinary route-set selection:
    runtime specialization
```

## 16.2 Preserve `AS-ORDER`

Keep the precedence:

1. subsumption;
2. compiler-owned literal adoption;
3. user-defined `From`.

Subsumption remains identity-preserving and therefore wins before conversion.

## 16.3 Preserve `AS-DYNAMIC`

Keep:

> `Dynamic` never discovers user-defined `From` solely at runtime.

`dyn as T` remains the Dynamic-to-typed boundary behavior rather than runtime conversion lookup.

## 16.4 Replace unenforced `FROM-TOTAL`

The current wording:

```text
cannot fail and has no side effects; this is a law, not a checked property
```

must be replaced with an enforceable semantic contract.

Add these distinct invariants.

### `FROM-TERMINATES`

Every `From<S>` implementation has proven termination under the language's termination model.

### `FROM-NO-RAISE`

Every `From<S>` implementation has no ordinary raised-error exit.

### `FROM-PURE`

Every `From<S>` implementation's effect summary is within the conversion-pure effect set.

The allowed pure set may include allocation required to create the returned immutable/value result; it must exclude externally observable mutation, I/O, scheduling, nondeterminism/environmental reads, or unknown opaque effects unless the effect model explicitly classifies an operation as observationally pure.

### `FROM-UNKNOWN-REJECTED`

Unknown effect, raise, or termination evidence does not satisfy the `From` contract.

### `FROM-NATIVE-EVIDENCE`

A native implementation must provide its semantic effect/raise/termination facts through the canonical native metadata pipeline. There is no separate hand-maintained `From` allowlist.

## 16.5 Clarify resource exhaustion

Replace literal "can't fail" with:

> A `From` conversion has no domain-level conversion failure. For every source value in its admitted source type it produces a target value under ordinary runtime resource availability. Ambient resource exhaustion and fatal VM failure are not modeled as conversion-domain failure.

This avoids the impossible promise that allocating a converted value can never encounter OOM.

## 16.6 Distinguish enforceable contract from algebraic law

State explicitly:

```text
Compiler-enforced:
  termination
  no ordinary raises
  permitted effect set

Library/semantic law:
  meaning preservation
  losslessness or fidelity where a specific API promises it
```

Do not let "lossless" silently become a compiler theorem unless separately specified.

## 16.7 Trait requirement semantics

The source syntax need not require authors to repeat effect attributes on each implementation if the trait itself semantically requires them.

Recommended wording:

> `From<S>` carries an intrinsic semantic implementation requirement. Any witness is accepted only when the implementation satisfies `FROM-TERMINATES`, `FROM-NO-RAISE`, and `FROM-PURE`.

This keeps user-facing declarations concise.

---

# 17. Optional probe: `probes/17-from-contract-evidence.md`

Create this file **only if required** to validate implementation feasibility.

It must answer implementation questions, not reopen the semantic decision.

Recommended scope:

```markdown
# Probe 17: From contract evidence

Question:
Can the current compiler effect, exit and termination products prove the
ratified From contract for source and native implementations without a
parallel analysis path?

Required evidence:
- pure terminating source conversion accepted;
- raising conversion rejected;
- mutation rejected;
- I/O rejected;
- nontermination/unknown termination rejected;
- opaque helper call rejected unless its summary proves the contract;
- native conversion admitted only with canonical native metadata;
- generic From implementation checks after substitution;
- a more-specific route-set From arm is subject to the same contract.

Non-goal:
This probe does not decide whether From is pure/total. That decision is already
ratified by conversions.md.
```

If the existing semantic effect work already proves these cases, do not create the probe.

---

# 18. Amend `reflection-metadata.md`

File:

```text
docs/spec/lang/reflection/metadata.md
```

## 18.1 Replace ambiguous ephemeral identity

Current conceptual representation:

```telos
native data ProjectIdentity internal(raw: Int)
```

cannot by itself prevent two different sessions from producing equal `raw` values.

Replace the semantic model with scoped identity.

Recommended conceptual form:

```telos
native primitive class ProjectSessionToken internal {}

native data ProjectIdentity internal {
  Stable(_ key: StableProjectIdentity)
  Session(_ session: ProjectSessionToken, _ local: Int)
}
```

The exact `StableProjectIdentity` representation remains an implementation/metadata decision and need not be exposed publicly yet.

## 18.2 Required invariants

### `PROJECT-ID-SCOPE`

Ephemeral equality includes session identity and local identity.

### `PROJECT-ID-NO-CROSS-SESSION`

Two ephemeral identities from different sessions never compare equal merely because their local integer IDs match.

### `PROJECT-ID-SESSION-OPAQUE`

The session token is not public reflection authority.

### `PROJECT-ID-NO-PERSIST-SESSION`

A session-local identity cannot be written into a portable artifact or durable metadata representation.

### `PROJECT-ID-STABLE-PORTABLE`

Only the stable case may participate in durable cross-session identity.

## 18.3 Preserve `isStable`

The public query may remain:

```telos
isStable -> Bool
```

The underlying case/token does not need to be exposed.

## 18.4 Update `REFL-IDENTITY-OPAQUE`

Amend the invariant to state that opaque identity values still have semantically correct equality/hashing within their defined scope. "Opaque" must not mean "caller is responsible for avoiding invalid equality comparisons."

---

# 19. Amend `recognized-products.md`

File:

```text
docs/spec/lang/reflection/structural.md
```

If the document exposes product shape metadata, add a brief cross-reference:

> Recognition as `Tuple`, `Record`, `Pack`, or compiler-derived `Product` is not itself authority to inspect non-public structural representation. Structural observation follows `reflection-authority.md`.

Recognized built-in products whose structure is intrinsically public continue to expose their shape normally.

---

# 20. Amend `README.md`

File:

```text
docs/work/history/buildwork/README.md
```

## 20.1 Add proposal-document rows

Add:

| Document | Proposed layer | Proposed coverage |
|---|---|---|
| `docs/spec/lang/reflection/descriptor-canonicalization.md` | L0/L6 support | canonical descriptor formation, intersection normalization, generic alpha-normalization, singleton admission, semantic fingerprints |
| `docs/spec/lang/reflection/authority.md` | L5/L6 support | observation authority, private structural reflection, capability provenance/delegation, cache non-authority |

Do not assign a new independent architecture layer unless the project wants to renumber the proposal. These are cross-cutting support contracts.

## 20.2 Update implementation order

Amend step 3:

```text
3. Reified types and descriptors.
   Before descriptor interning is frozen, implement descriptor canonicalization:
   intersection normalization, alpha-normalized binders, canonical descriptor
   fingerprints and singleton-static-value admission.
```

Amend step 5 or 6:

```text
Before public structural Product/Sum reflection is considered complete,
implement reflection-authority structural privacy.
```

Amend step 7:

```text
Route sets include reflective fixed-G/Dynamic resolution and ROUTE-DIAG
diagnostics. From does not land until its route-selection agreement and
effect/termination contract are enforceable.
```

Amend step 8:

```text
Families implement captured authority as capability provenance and explicit
delegation auditing.
```

## 20.3 Remove resolved open questions

Remove or narrow:

```text
Variants: Product on opaque data
```

because this plan closes it through reflection authority.

Remove the current conversion open question concerning direct `X.from(a)` with multiple `From` applications if the new `CONV-AS-SEND` model is ratified; ordinary route-set selection is then the answer.

Keep package ownership/orphan coherence open only if it remains unresolved independently of this change.

## 20.4 Add only genuinely remaining open questions

Possible remaining questions after this plan:

- exact source spelling for explicit family capability delegation;
- exact stable payload source for `ProjectIdentity::Stable`;
- whether public structural shape uses a named capability trait, descriptor reflection only, or both;
- whether buildwork adopts existing effect/termination source syntax directly or introduces new surface syntax when `From` is implemented.

These are syntax/representation decisions. They must not reopen the semantic invariants ratified by this closure.

---

# 21. Proposed decision-log amendments

The current decision log ends at `BW-132`. The following IDs are proposed starting at `BW-133`.

They should be inserted only after the corresponding text has been reviewed and accepted.

| Proposed ID | Decision |
|---|---|
| **BW-133** | `DESC-INTERN-REPRESENTATION`, `DESC-EQUIVALENCE-SEMANTIC`: `TypeId` identifies an interned canonical descriptor representation; semantic type equivalence remains the canonical type relation and is not universally reduced to intern-node identity. |
| **BW-134** | `DESC-INTERSECTION-*`: descriptor intersections use the canonical Telos intersection/normalization laws; flatten, deduplicate, eliminate `Any`, collapse `Never`, remove redundant supertypes where known, collapse 0/1-member forms, and never require distributive expansion. |
| **BW-135** | `DESC-BINDER-SEMANTIC`, `DESC-ALPHA`, `DESC-BOUND-NORMAL`: generic descriptor identity uses canonical binder scope/index, not source names; bounds are alpha-normalized and canonically ordered where order is nonsemantic. |
| **BW-136** | `DESC-SINGLETON-*`: singleton descriptors may contain only canonical static semantic values; ordinary runtime values are never promoted into singleton descriptors; arbitrary runtime heap graphs cannot enter descriptor interning. |
| **BW-137** | `ROUTE-CANONICAL-NO-SOURCE`: canonical route ordering uses normalized semantic descriptor fingerprints, not rendered/source text. |
| **BW-138** | `MTH-RESOLVE-FIXED-G`, `MTH-RESOLVE-DYNAMIC`, `MTH-RESOLUTION-CARRIES-G`: reflective method resolution separates fixed generic instantiation from Dynamic generic inference and uses the same dispatch kernel. |
| **BW-139** | `ROUTE-DIAG-*`: route-set misses report the first impossible slot; expected type is the normalized union of substituted parameter types from the viable frontier; runtime lowering remains `TypeError`. |
| **BW-140** | `AUTH-IDENTITY-INDEPENDENT`, `AUTH-OBSERVATION-RELATIVE`, `AUTH-CACHE-NOT-AUTHORITY`: authority restricts observation/capability, never semantic type identity; cached privileged data is not permission. |
| **BW-141** | `AUTH-STRUCTURAL-*`: `Product`/`Sum` conformance is global; opaque product/sum/variant representation is authority-sensitive; conformance never becomes viewer-relative merely to hide structure. |
| **BW-142** | `FAM-AUTHORITY-PROVENANCE`, `FAM-AUTHORITY-NO-ESCALATE`, `FAM-DELEGATION-CAPABILITY`: families are first-class capabilities carrying creator authority; deliberate delegation is allowed and auditable; escape linting is not the underlying safety boundary. Amends BW-035 and BW-046. |
| **BW-143** | `CONV-AS-STATIC-ADMISSION`, `CONV-AS-SEND`, `CONV-AS-AGREE`: `From<S>` statically proves conversion coverage, while `as` executes the same ordinary route-set selection as direct `T.from(e)` for a fixed dispatch world. Supersedes `FROM-EXACT-WITNESS` in BW-121 and `CONV-AS-EXACT` in BW-132. |
| **BW-144** | `FROM-TERMINATES`, `FROM-NO-RAISE`, `FROM-PURE`, `FROM-UNKNOWN-REJECTED`: every `From` implementation must have compiler-recognized termination, no-raise, and permitted-effect evidence; unknown evidence does not satisfy the trait contract. |
| **BW-145** | `FROM-RESOURCE-ORTHOGONAL`: `From` has no domain-level conversion failure; ambient resource exhaustion/fatal VM failure is outside the conversion-domain guarantee. |
| **BW-146** | `PROJECT-ID-*`: ephemeral `ProjectIdentity` equality is scoped by session identity; session-local identities are nonportable; only stable identities may survive across sessions. Amends BW-083. |
| **BW-147** | `SURF-MULTIARM-TYPING`: multi-arm sends are typed through `Applies`/`RouteFor`/`ResultFor`; `RouteAt` is used only where an instantiated selector has one arm. |
| **BW-148** | `REIFY-CANONICAL-CONSTRUCTION`: every composite reified descriptor is constructed through one canonical descriptor/type-algebra authority before interning. |

The project may split or combine these IDs during ratification, but the semantic content should remain grouped by authority.

---

# 22. Supersession and amendment map

The README decision log must state the relationship to previous decisions.

## 22.1 BW-121

Current relevant part:

```text
FROM-TOTAL, FROM-EXACT-WITNESS
```

Amend as follows:

- `FROM-TOTAL` is replaced by the enforceable trio:
  - `FROM-TERMINATES`;
  - `FROM-NO-RAISE`;
  - `FROM-PURE`;
- `FROM-EXACT-WITNESS` is superseded by `CONV-AS-STATIC-ADMISSION` + `CONV-AS-SEND`.

Other BW-121 rules remain unless separately changed:

- `AS-CHECK`;
- `AS-ORDER`;
- `AS-NO-DOWNCAST`;
- `AS-DYNAMIC`;
- `AS-ONE-STEP`;
- no `Into`.

## 22.2 BW-130

BW-130 introduced:

```text
RouteDescriptor
TypeDescriptor::Routes
Intersection
```

Amend it by stating that these descriptor forms are subject to the canonicalization rules of BW-133 through BW-137.

## 22.3 BW-132

BW-132 currently ratifies:

```text
CONV-AS-EXACT
CONV-SEND
CONV-ORPHAN
```

Amend:

- withdraw `CONV-AS-EXACT`;
- retain ordinary direct-send `CONV-SEND`;
- add `CONV-AS-SEND` so both syntaxes agree;
- retain orphan/coherence rules unless changed independently.

## 22.4 BW-035 / BW-046

Retain captured family authority, but amend the interpretation:

```text
FAM-ESCAPE-LINT does not prevent authority escape by itself.
It detects capability delegation.
```

Add provenance/no-escalation semantics.

## 22.5 BW-083

Retain opaque Project identity representation and `isStable`, but amend the equality scope so ephemeral IDs cannot collide across sessions.

## 22.6 BW-094

Ensure all stale `Case` descriptor text is removed in favor of the already-ratified `Variant(sum, selector)` representation.

---

# 23. Document-level acceptance criteria

The buildwork closure is complete only when every criterion below is true.

## 23.1 Descriptor authority

- [ ] `descriptor-canonicalization.md` exists.
- [ ] `reified-types.md` no longer leaves "normalized" undefined.
- [ ] generic source parameter names no longer define canonical callable type identity.
- [ ] route ordering no longer depends on canonical rendered text.
- [ ] arbitrary `Any` values cannot semantically enter singleton descriptor interning.
- [ ] `TypeId` and semantic type equivalence are no longer conflated.
- [ ] stale `Case` terminology is removed where BW-094 already superseded it.

## 23.2 Reflective route resolution

- [ ] `MethodTable.resolve` receives fixed `G`, or an equivalent API expresses the same information.
- [ ] a separate Dynamic-resolution operation returns inferred `G`.
- [ ] reflective resolution explicitly uses the same inference/selection kernel as dispatch.
- [ ] table resolution searches only the table's represented arms.

## 23.3 Diagnostics

- [ ] no-arm route misses have one deterministic first-failing-slot algorithm.
- [ ] `TypeError.expected` for a route miss is specified.
- [ ] `Assigned` failures are distinguished from ordinary argument failures.
- [ ] static route diagnostics may expose richer candidate information without changing runtime error types.
- [ ] large diagnostic candidate sets have bounded presentation rules.

## 23.4 Authority

- [ ] `reflection-authority.md` exists.
- [ ] authority affects observation, not semantic type identity.
- [ ] cached privileged metadata is explicitly not authority.
- [ ] `Product`/`Sum` conformance does not vary by viewer.
- [ ] opaque product/sum/variant structure is not exposed by an unconditional public associated type.
- [ ] family authority is described as hidden capability provenance.
- [ ] deliberate delegation and accidental delegation are distinguished.

## 23.5 Conversions

- [ ] `as` and direct `T.from` no longer have unexplained divergent route selection.
- [ ] exact-witness conversion wording is removed if runtime route selection is adopted.
- [ ] `From` termination/no-raise/effect requirements are separately stated.
- [ ] unknown semantic evidence cannot satisfy `From`.
- [ ] native `From` evidence uses the canonical native metadata path.
- [ ] resource exhaustion is explicitly outside the domain-level no-failure guarantee.
- [ ] `Dynamic` still does not perform runtime discovery of user `From` conversions.

## 23.6 Reflection metadata

- [ ] ephemeral `ProjectIdentity` equality includes a session scope.
- [ ] session identity is opaque.
- [ ] session-local identity cannot be serialized into portable artifacts.
- [ ] stable identity's exact key source remains separately documented if not yet settled.

---

# 24. Recommended authoring order

Apply the documentation changes in this order.

## Phase A — descriptor foundation

1. Create `docs/spec/lang/reflection/descriptor-canonicalization.md`.
2. Amend `docs/spec/lang/reflection/runtime-typing.md`.
3. Amend `docs/spec/lang/reflection/runtime-typing.md`.
4. Amend `ratified/route-sets.md` canonical ordering.
5. Update README with the descriptor decisions.

Reason: every later route, method and conversion document depends on stable descriptor identity.

## Phase B — route reflection and diagnostics

6. Amend `ratified/methods.md`.
7. Amend `ratified/typed-dispatch.md`.
8. Amend `ratified/route-sets.md` reflection/diagnostic sections.
9. Amend `ratified/surfaces.md`.
10. Amend `ratified/errors.md`.

Reason: reflective route resolution must have the same phase order and failure model as the actual dispatcher.

## Phase C — authority

11. Create `docs/spec/lang/reflection/authority.md`.
12. Amend `docs/spec/lang/product/sums-and-variants.md`.
13. Amend `ratified/families.md`.
14. Add any small cross-reference in `recognized-products.md`.
15. Update README open questions.

Reason: structural reflection and capability delegation should use one authority model rather than separate ad hoc rules.

## Phase D — conversions

16. Amend `ratified/conversions.md`.
17. Amend the `From` section of `ratified/route-sets.md`.
18. Add the optional `probes/17-from-contract-evidence.md` only if implementation evidence requires it.
19. Update README BW-121/BW-132 supersession notes.

Reason: conversion semantics should be fixed only after route-set semantics are unambiguous.

## Phase E — metadata identity

20. Amend `docs/spec/lang/reflection/metadata.md`.
21. Add BW-146 or equivalent.
22. Final README consistency pass.

---

# 25. Cross-document consistency checks

After editing, perform repository-wide searches under `docs/buildwork` for these terms.

## 25.1 Stale conversion rules

Search:

```text
FROM-EXACT-WITNESS
CONV-AS-EXACT
```

Expected result after ratification:

- historical/supersession references only;
- no active semantic rule still claims exact witness invocation for `as`.

## 25.2 Stale variant vocabulary

Search:

```text
TypeDescriptor::Case
Case(
exact case
```

Expected result:

- no active descriptor definition using `Case`;
- historical text only where explicitly marked.

## 25.3 Unqualified singleton payload claims

Search:

```text
Singleton(_ value: Any)
singleton descriptor
```

Every active occurrence must either:

- refer to canonical static values; or
- cross-reference `DESC-SINGLETON-*`.

## 25.4 Canonical route text

Search:

```text
canonical text
source order
```

Ensure `ROUTE-CANONICAL` no longer uses source-rendered type text as the semantic ordering key.

## 25.5 Product shape

Search:

```text
Product::Shape
type Shape: ProductShape
Variant.shape
Variants
```

Any public static shape operation must respect `AUTH-STATIC-SHAPE-PUBLIC`.

## 25.6 Family escape

Search:

```text
FAM-ESCAPE-LINT
guards FAM-AUTHORITY
```

Update wording so the lint is not described as the safety mechanism.

## 25.7 ProjectIdentity

Search:

```text
ProjectIdentity
raw: Int
isStable
```

Ensure no active text implies a bare local integer is globally meaningful identity.

---

# 26. Verification scenarios that should be embedded in the ratified documents

The ratified documents should include concise worked examples, not only abstract invariants.

## 26.1 Alpha-equivalent routes

```telos
protocol A {
  map<T>(_ x: T) -> T
}

protocol B {
  map<U>(_ x: U) -> U
}
```

Required conclusion:

```text
A::Surface == B::Surface
```

assuming no other difference.

## 26.2 Canonical intersection

```text
A & B
B & A
A & A & B
A & Any & B
```

must normalize to one canonical representation when no stronger reduction applies.

## 26.3 Singleton rejection

Conceptually invalid:

```text
Singleton(mutableList)
Singleton(openFile)
Singleton(arbitraryClosure)
```

Conceptually valid where the static-value system admits them:

```text
Singleton(#render(_))
Singleton(canonicalStaticSymbol)
```

## 26.4 Generic reflective resolution

```telos
class C {
  f<T>(_ x: T) -> T
}
```

`resolveDynamic` over an `Int` argument must return:

```text
method = C.f arm
G      = Pack<Int>
```

using exactly the Dynamic inference semantics.

## 26.5 Route miss

```telos
class C {
  f(_ x: Int)
  f(_ x: String)
}
```

Dynamic `f(true)`:

```text
expected = Int | String
actual   = Bool
site     = Argument(#f(_), 0)
```

## 26.6 Opaque product

```telos
data Rational private(numerator: Int, denominator: Int)
```

Outside the owner:

```text
Rational |= Product           // may remain true
full private ProductShape     // not observable without authority
```

Inside the owner, privileged reflection may observe the full shape.

## 26.7 Family delegation

A privileged module can intentionally return a family for a private selector. The recipient can invoke the delegated capability, but reflection cannot manufacture a stronger family or recover unrelated private authority.

## 26.8 Conversion agreement

```telos
impl From<Animal> for Description { ... }
impl From<Dog> for Description { ... }

let x: Animal = Dog()

x as Description
Description.from(x)
```

For the same dispatch world both choose the same `Dog` arm.

## 26.9 Effectful conversion rejection

Reject:

```telos
impl From<A> for B {
  Self.from(_ a: A) -> B {
    log(a)
    B(a)
  }
}
```

if logging is an observable effect.

Reject an implementation that may raise or whose termination/effect summary is unknown.

## 26.10 Project session identity

```text
Session(S1, 17) != Session(S2, 17)
Session(S1, 17) == Session(S1, 17)
```

and neither Session form is portable.

---

# 27. Non-goals of this closure

This document does not resolve unrelated higher-priority audit findings.

In particular it does **not** by itself close:

- conditional-surface runtime dispatch;
- `Hash` key equivalence for composite numeric values;
- proxy finality through protocol erasure;
- physical runtime proxy type versus attenuated reflective view;
- route-set world-age/global-arm loading semantics;
- exact-arm `Method.bind` versus whole-selector bound family;
- the broader Dynamic `G` inference contradiction if the route-set document still permits per-arm inference elsewhere;
- `Never::Surface`;
- trait parameter variance;
- proxy allocation/continuation optimization;
- Bool/Nil tower placement.

Where one of those issues is a prerequisite for an implementation, implementation must remain gated on the corresponding higher-priority closure.

This P2 work should not be used to declare the entire buildwork proposal implementation-ready.

---

# 28. Definition of done

The P2 buildwork closure is complete when:

1. the two new ratified documents exist;
2. all listed existing documents are amended consistently;
3. the README decision log records the new decisions and supersessions;
4. no active text still relies on source binder names for semantic route/type identity;
5. no active text treats arbitrary `Any` as a valid singleton descriptor payload;
6. `MethodTable` reflection has explicit generic-instantiation semantics;
7. route-set runtime diagnostics have a deterministic `expected` type;
8. family authority is explicitly capability provenance rather than a lint-based safety story;
9. opaque structural representation cannot escape through unconditional `Product::Shape` or equivalent reflection;
10. `as` and direct `T.from` have one stated route-selection model;
11. `From`'s termination/no-raise/effect requirements are compiler-recognizable obligations rather than prose-only laws;
12. `ProjectIdentity` cannot collide semantically merely because two sessions reused the same local integer;
13. repository-wide consistency searches show no unresolved stale terminology or superseded active rules;
14. every new invariant has at least one worked semantic example and a corresponding future implementation-test requirement.

At that point the ten P2 findings are specification-closed inside buildwork. They may still require implementation work and later adoption into `docs/specs`, but the future proposal will have one coherent semantic answer for each issue.
