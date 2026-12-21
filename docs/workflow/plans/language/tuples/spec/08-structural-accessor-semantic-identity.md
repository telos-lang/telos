# Structural accessor semantic identity

**Status:** Draft implementation specification  
**Depends on:** `06-structural-ordinal-access.md`, `07-structural-labeled-access.md`
**Owns:** Canonical checked structural projection identity, source-site authority and semantic publication.

## Purpose

This document defines how the semantic analyzer records Tuple structural access.

Tuple component access must be represented as structural evidence, not as a compiler-synthesized ordinary callable.

This avoids creating callable identities for every Tuple shape/component and gives lowering a direct physical projection contract.

## Why not synthesize ordinary getters

A design that materializes a getter declaration for every Tuple label or ordinal would create unnecessary:

- `CallableId` entries;
- signatures;
- route-set entries;
- method-table entries;
- artifact metadata;
- dispatch obligations;
- callable-body analysis;
- incremental dependency edges.

The component already exists by virtue of the Tuple type. The compiler needs a projection fact, not a behavior declaration.

## Canonical semantic fact

The checker should record a semantic result equivalent to:

```rust
pub enum TupleSlotCoordinate {
    Positional(u32),
    Labeled(u32),
}

pub struct StructuralProductProjection {
    pub owner_form: TypeId,
    pub slot: TupleSlotCoordinate,
    pub value_type: TypeId,
}
```

The exact Rust names may differ. The required canonical information is normative.

Source spelling is intentionally absent from canonical projection identity. `t.2` and `t.other` are the same semantic projection when both resolve to the same Tuple component, for example `Labeled(0)`.

A lane-relative slot is stronger than a total logical index for open Tuple types. A fixed label remains `Labeled(i)` even when an open positional remainder makes its total runtime offset variable.

## Owner form

`owner_form` is the canonical receiver Tuple type that established projection authority.

It is included so imported artifacts and downstream lowering can validate that the structural fact belongs to the expected product family and shape.

For generic receivers, the owner may be a specialized canonical Tuple type derived from generic evidence.

## Source coordinate is non-canonical metadata

The AST/source index preserves how the programmer addressed the component.

For:

```telos
t.2
```

the source spelling is ordinal. For:

```telos
t.other
```

the source spelling is labeled.

That distinction is useful for diagnostics, source mapping, refactoring, and hover presentation, but it is **not part of the canonical semantic projection identity**. Once both accesses resolve to the same lane-relative `slot` and `value_type`, downstream optimization and artifact semantics should see the same projection.

An implementation may retain an optional source-coordinate annotation alongside the canonical fact, but changing `.2` to `.other` must not create a different projection fingerprint when the addressed component is unchanged.

## Lane-relative slot

`slot` is the canonical structural Tuple coordinate consumed by lowering:

```text
Positional(i)
Labeled(i)
```

Both indexes are zero-based within their own lane.

This coordinate is representation independent and remains stable under open tails. It deliberately does not encode a total runtime offset, because `Labeled(i)` may follow a runtime-varying number of positional entries.

It also does not encode:

- heap offsets;
- slice root offsets;
- metadata pool offsets;
- scalar-replacement local slots.

Those are chosen later from physical representation information.

## Value type

`value_type` is the exact static result type proven by the Tuple shape.

The semantic fact is invalid if the analyzer cannot establish a guaranteed fixed component coordinate and sound exact static payload bound under spec 25. A unique payload type is not sufficient.

This means an unresolved open-lane ordinal or unproved dynamic label cannot publish a structural projection fact.

## Relationship to existing `DataExpansionField`

The current checker already publishes:

```rust
AssociatedResolutionKind::DataExpansionField {
    logical_index,
    value_type,
}
```

for closed Record/Pack structural properties, and semantic lowering turns it into `GetDataProductSlot`.

Stable Tuples should generalize this concept rather than invent an unrelated mechanism.

A preferred end-state is a neutral associated-resolution variant such as:

```rust
AssociatedResolutionKind::StructuralProductProjection {
    slot,
    value_type,
}
```

or a dedicated Tuple projection variant if that yields simpler artifact validation.

The name `DataExpansionField` should not remain the final authority for Tuple access because a Tuple component is not necessarily a data-expansion field.

## Semantic ownership

The checker, not the VM, proves:

- receiver is Tuple;
- source coordinate is valid;
- fixed label exists when label syntax is used;
- ordinal is determined when ordinal syntax is used;
- canonical lane-relative slot;
- exact result type.

The VM receives only validated executable information.

This keeps dynamic shape interpretation out of the common static access path.

## Associated resolution publication

Structural projection should use the same source-expression association machinery already used for direct data-component and expansion-field lowering.

The publication must survive:

- semantic artifact export/import;
- incremental reuse;
- module lowering;
- executable artifact materialization.

A downstream compiler should not need to re-run Tuple shape analysis merely to recover the canonical lane-relative slot.

## No callable target

A structural projection fact has no `InvocationTargetId::Behavioral`.

It does not resolve to:

- a Tuple getter;
- a Pack getter;
- DNU;
- a synthetic closure;
- a native primitive.

The operation's semantic authority is the receiver type shape itself.

## Access-control behavior

Tuple structural components are public structural state by definition. They do not participate in nominal field visibility rules.

This matches recognized-product semantics.

A private/protected access check is therefore not attached to a Tuple structural projection.

## Collision behavior

Spec 07 owns the semantic resolution order for bare named properties on a statically known Tuple. The associated-resolution implementation follows it:

```text
1. resolve ordinary applicable bare-property behavior
2. on definitive behavioral miss only, try fixed structural Tuple label
3. otherwise preserve ordinary diagnostics/dynamic behavior
```

Ordinal syntax has only the structural branch.

This order should be encoded explicitly in checker tests to avoid regressions during Pack removal.

## Generic evidence

If a type parameter is constrained strongly enough to prove an exact/fixed Tuple component, structural access may resolve through that evidence.

If the generic evidence proves only an open lane without fixed label/ordinal identity, no structural projection is published.

The implementation should reuse canonical receiver specialization rather than invent a parallel generic Tuple accessor mechanism.

## Specialized explicit lookup evidence

Structural projection facts are distinct from checked canonical callable lookup products. A specialized explicit lookup retains receiver authority, selected operation/callable authority, static key, payload type, expression type, presence, and optional fixed-slot proof as defined in `25-tuple-lookup-and-slice-shape-calculus.md`. The same underlying slot may serve dot, raising subscript, or Option-returning lookup, but these are not interchangeable complete semantic products. Generic/symbolic evidence must be normalized or validated after substitution; no unresolved fact authorizes unchecked reads.

## Artifact schema

Portable semantic artifacts must encode enough information to validate and reproduce structural projection without selector lookup.

At minimum, the canonical portable semantic fact needs:

```text
owner/reference authority
lane (positional or labeled)
lane-relative index
value type
```

Source-coordinate spelling remains source metadata and need not be serialized into the canonical projection product. Checked named sites must nevertheless retain the behavioral-miss dependency and label authority in the surrounding resolution/reuse evidence; a change introducing an applicable getter invalidates the old named resolution. This site-level dependency is distinct from the canonical slot fingerprint. If owner identity can be reconstructed from the containing semantic site and validated there, the portable form may omit redundant data, but the validator must still reject forged lane coordinates or incompatible value types.

## Fingerprinting

The semantic fingerprint of a structural projection must depend on its lane-relative slot, result type, and relevant owner shape identity.

It must **not** depend on whether source spelled the access by ordinal or label, and it must not depend on physical layout or runtime representation.

A physical layout change should not invalidate semantic analysis when the Tuple semantic shape is unchanged.

## Source tools

Hover/definition/source-semantic APIs may present a structural projection as a field-like access, but should not invent a source declaration that does not exist.

A tooling descriptor may report:

```text
Tuple component
source spelling: ordinal/label
canonical slot: Positional(i)/Labeled(i)
result type
```

rather than linking to a synthetic getter.

## Verification

Unit tests should inspect semantic products directly and assert that:

- `t.0` publishes structural projection, not callable resolution;
- `t.label` publishes structural projection, not callable resolution;
- ordinal and label spellings that address the same component have the same canonical projection identity;
- a colliding applicable Tuple getter wins; explicit Symbol/ordinal access retains data access;
- invalid/open-indeterminate coordinates publish no projection;
- artifact export/import preserves the projection exactly;
- physical layout changes do not change semantic projection identity.

## Reuse and portable validation completeness

Canonical checked projection identity and site-resolution authority are separate products. For a named site, the reuse dependency set includes the applicable behavioral lookup domain (including candidates, visibility and generic applicability) and the negative result establishing definitive miss. A declaration addition/removal or constraint change that alters that result invalidates the site even if the receiver shape, slot and payload fingerprint remain unchanged. An ordinal site has no behavioral-miss dependency.

A canonical explicit lookup site additionally depends on the selected callable contract revision, checked static key or symbolic key term and its lexical substitutions, required static-value dependencies, and the refined result contract (25). A const value change invalidates the affected refinement even when the argument's ordinary Int/Symbol/Range type does not change. Portable evidence must relocate all referenced identities and validate those dependencies in the receiving semantic authority; a raw process-local TypeId or slot is not a portable proof.

At an untrusted artifact boundary, reject evidence with missing receiver/operation/key authority, false presence, incompatible result, wrong label/slot, invalid coordinate width, unresolved evidence asserted executable, or stale named behavioral-miss authority. A canonical fingerprint match is a reuse key, not a substitute for validation. Reconstructing evidence is permitted only through the same semantic relation, never by inspecting optimizer patterns.
