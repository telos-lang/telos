# Product shape composition

Status: **authoritative for Telos NEXT**, ratified 2026-11-30.

This chapter defines reusable structural product types and compile-time product-shape
expansion. Runtime argument rest/Tuple expansion remains owned by
[Arguments and Parameters](../callables/arguments.md).

## 1. Structural product type aliases

A `type` alias may denote an ordered tuple product or an unordered record product:

```telos
type Coordinate2 = (Float, Float)

type EntityFields = {
  id: UUID
  createdAt: Instant
}
```

These aliases denote structural product types. They do not introduce nominal value
identity, storage, construction authority, or behavior.

A structural product type carries only:

- product topology;
- ordinal coordinates for an ordered product;
- labels on labeled ordered coordinates;
- `FieldKey` coordinates for an unordered product;
- component types.

It does not carry:

- constructor defaults or initializer expressions;
- getter or setter visibility;
- constructor visibility;
- class-field mutability;
- synthesized setter policy;
- inherent behavior;
- declaration-owner authority.

Those are declaration policies, not product-type identity.

## 2. One expansion vocabulary

Telos uses the existing expansion markers at both value and type/declaration levels:

```text
*    positional lane
**   labeled/keyed lane
***  complete product shape
```

At a call site these operators expand argument `Tuple` values (using internal lane composition; proper `Pack` is retired per TDR-0111) according to the argument
specification.

In a type or declaration shape they expand statically known product type shape. This
does not materialize a `Tuple` or runtime carrier and does not imply runtime conversion of Record, Tuple,
or another value into a separate Pack object.

The semantic level is determined by context; the lane vocabulary is shared.

## 3. Ordered composition

For ordered products, `*` expands the positional lane and `**` expands the labeled
lane. `***` expands both lanes while preserving their distinction.

```telos
type XY = (Float, Float)
type XYZ = (*XY, Float)

type RequestShape = (
  RequestId,
  trace: TraceId,
  timeout: Duration,
)

type AuthenticatedRequestShape = (
  ***RequestShape,
  UserId,
  permissions: PermissionSet,
)
```

The final ordered shape is lane-normalized:

```text
AuthenticatedRequestShape

positionals:
  RequestId
  UserId

labeled:
  trace
  timeout
  permissions
```

Shape expansion is not textual substitution. A complete expansion may contribute
labeled entries without preventing a later declaration contribution to the positional
lane. Duplicate labels remain invalid.

## 4. Unordered composition

For unordered products, `**` expands keyed fields:

```telos
type Identity = {
  id: UUID
}

type Audited = {
  createdAt: Instant
  updatedAt: Instant
}

type StoredEntity = {
  **Identity
  **Audited
}
```

`***` may be used when the source and destination are both complete unordered
products; it is topology-preserving complete expansion. `*` is invalid for an
unordered product because no positional lane exists.

Duplicate `FieldKey` coordinates are invalid. Expansion never silently replaces an
earlier field.

## 5. Topology preservation

Shape expansion cannot create a mixed product.

An ordered destination accepts only expansions compatible with ordered lane
semantics. An unordered destination accepts only unordered/keyed expansions.

A complete expansion of one topology into the other is invalid.

## 6. Composition from nominal data

A nominal product `data` type may be a shape source when the declaration performing
the expansion has authority to its complete composable structural shape.

```telos
data Location {
  latitude: Float
  longitude: Float
}

data NamedLocation {
  **Location
  name: String
}
```

This is structural composition, not inheritance:

```text
NamedLocation !<: Location
```

unless an independent nominal relationship establishes otherwise.

Expansion cannot be based on an authority-filtered partial view. Either the complete
shape required by the expansion is available, or the expansion is rejected. This
prevents type identity from depending on the viewer.

## 7. Expansion into `data`

A shape expanded into a `data` declaration contributes structural components.

The source type contributes shape only. Defaults, visibility, constructor authority,
and behavior are not imported.

Nameable record fields and labeled ordered coordinates use their names as component
names under the destination declaration's ordinary projection rules. Anonymous
ordered coordinates remain anonymous structural coordinates and do not acquire
invented getter names. A keyed coordinate that the destination declaration grammar
cannot name is rejected until an explicit mapping form is defined; expansion never
invents a source identifier.

If a reused component needs a declaration-specific default or visibility policy, it
must be declared with that policy at the destination rather than encoded into the
structural type alias.

## 8. Expansion into class headers

A product shape expanded into a class header contributes ordinary stored properties
under the class field/property model.

```telos
type UserState = {
  name: String
  email: Email
}

class User(
  **UserState,
)
```

The expanded properties are **immutable by default**. Product types do not carry
class storage mutability.

A mutable class property must be written explicitly with `mut` in the class
declaration rather than inferred from the structural product type.

Class-header expansion therefore preserves the boundary:

```text
structural type
  -> shape only

class declaration
  -> storage and mutability policy
```

Every coordinate expanded into a class header must provide an identifier-compatible
logical property name. Anonymous ordered coordinates and non-nameable record keys are
invalid there unless another syntax explicitly maps them to property names.

## 9. Constructor-shape forwarding

Class inheritance may use the same lane-aware expansion vocabulary with contextual
`super` as a compile-time source of the direct superclass primary-initializer
shape.

```telos
base class Entity(
  _ id: UUID,
  createdAt: Instant = now(),
)

class User(
  ***super,
  mut name: String,
) is Entity
```

Here `***super`:

- imports the complete parent primary-initializer parameter shape into the child's
  generated primary initializer;
- introduces no child field for the forwarded parameters;
- forwards the corresponding values to the parent initializer;
- preserves parent labels, positional coordinates, types, and defaultability;
- forwards explicit values exactly once;
- preserves omission/default selection so an omitted forwarded parent parameter is
  defaulted by the parent initializer under parent authority, not pre-evaluated by
  the child;
- does not create a runtime Pack.

`*super` and `**super` are lane-restricted forms. A declaration using a partial
forward must still satisfy every non-forwarded required parent parameter through
ordinary parent-initialization rules.

The generated parent initializer runs before local child field initialization, as
required by the class initialization specification.

A class that needs transformation, renaming, or arbitrary computation of parent
arguments uses an explicit `init Self(...)` and ordinary `super(...)` forwarding
instead.

## Normative invariants

| ID | Requirement |
|---|---|
| `PRODUCT-SHAPE-ONLY` | Structural product types carry shape and component types, not declaration policy. |
| `PRODUCT-EXPANSION-UNIFIED` | `*`, `**`, and `***` are the shared lane-expansion vocabulary. |
| `PRODUCT-EXPANSION-NO-PACK` | Type/declaration expansion does not materialize or imply a runtime Pack. |
| `PRODUCT-EXPANSION-TOPOLOGY` | Shape expansion preserves product topology. |
| `PRODUCT-EXPANSION-NO-COLLISION` | Duplicate labels/keys created by composition are invalid. |
| `PRODUCT-NOMINAL-SPLICE-AUTH` | Nominal-data expansion requires authority to the complete required shape. |
| `PRODUCT-CLASS-IMMUTABLE-DEFAULT` | Class-header shape expansion creates immutable stored properties by default. |
| `PRODUCT-SUPER-FORWARD` | `*super`/`**super`/`***super` forward parent constructor lanes without local storage or Pack materialization. |
