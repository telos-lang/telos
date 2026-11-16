# Dispatch type-map recipes

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

Uniform surface transformations use higher-order type maps such as:

```telos
FA: Type -> Type
FR: Type -> Type
```

Dispatch needs these maps to have stable identity across checking, artifacts,
runtime reification, generated proxy types and caches. This document specifies
that dispatch-facing identity.

It does not define extensional equality between arbitrary type-level functions.

## 1. Closed map recipes

A type map used by a reified dispatch transformation must be a **closed
canonical type-map recipe**.

Conceptually:

```text
TypeMapRecipe {
  declarationOrLambdaIdentity
  ownerIdentity
  parameterIdentity
  capturedGroundTypeArguments
  normalizedTypeExpression
}
```

A recipe contains no unresolved lexical runtime capture. Every captured type
needed to apply the map at runtime is itself ground/reifiable.

Example:

```telos
type Attempted<E><T> = Result<T, E>
```

specialized with `E = IOError` is represented conceptually as:

```text
TypeMapRecipe(
  declaration = Attempted,
  captures = [IOError]
)
```

Applying that recipe to `String` produces the canonical type recipe for
`Result<String, IOError>`.

- **TMAP-CLOSED.** A dispatch-reified type map has no unresolved free type
  variables except its declared map parameter.
- **TMAP-GROUND-CAPTURES.** Captured type arguments are ground/reifiable at the
  point where the map itself must be reified.
- **TMAP-APPLICATION-CANONICAL.** Applying a canonical map recipe to a canonical
  type descriptor produces the same canonical result type as ordinary static
  type evaluation.

## 2. Intensional identity

Map identity is **intensional**.

Two recipes are the same map identity only when their canonical normalized
recipes are identical. The compiler/runtime never attempts to prove:

```text
forall T. F<T> == G<T>
```

merely to decide whether `F` and `G` are the same dispatch map.

Therefore two separately declared maps may happen to produce equal types for
all currently observed inputs while still having distinct map identities.

- **TMAP-INTENSIONAL.** Type-map identity is canonical recipe identity, not
  extensional function equality.
- **TMAP-NO-EXTENSIONAL-PROOF.** Dispatch admission, generated-type identity and
  caches never require universal equivalence proofs between independent map
  declarations.
- **TMAP-RESULT-TYPE-EQUALITY.** Distinct map identities may still produce the
  same canonical result type for a particular application; ordinary type
  equality governs those results.
- **TMAP-IDENTITY.** A recipe whose normalized type expression is exactly its
  map parameter is an identity recipe. For an identity recipe `F`, `F<T>`
  normalizes to `T`, `MapPack<P, F>` to `P`, and `S::MapArguments<F>` /
  `S::MapResults<F>` to `S`, for every `T`, `P` and `S` including symbolic
  ones. This is application normalization only: two distinct identity recipes
  keep distinct recipe identities (TMAP-INTENSIONAL) while producing equal
  types (TMAP-RESULT-TYPE-EQUALITY).
- **TMAP-VARIANCE.** A recipe's variance in its map parameter is computed from
  its normalized type expression and the declared variances of the types it
  applies, the same way declaration variance is checked. A recipe in which the
  parameter does not occur is constant, which counts as covariant. A symbolic
  recipe (a `Type -> Type` type parameter) has no known variance; no rule may
  assume covariance of it unless a ground recipe is substituted.
- **TMAP-MAPPACK-SYMBOLIC.** For a non-identity recipe `F` and a symbolic pack
  `P`, `MapPack<P, F>` is a normal form. It reduces slotwise only once the slot
  structure of `P` is known. A symbolic rest pack keeps its lane and lane kind;
  only the pack contents become `MapPack<P, F>` (XFORM-PACK-REST).

## 3. Canonicalization

Recipe canonicalization includes the semantic identity required to distinguish
the type-level computation:

- declaration or type-lambda semantic identity;
- declaration owner/module identity;
- declared map-parameter identity by owner/index rather than source spelling;
- captured ground type arguments in canonical order;
- normalized type expression/recipe body required by the reified type system.

Source-local temporary IDs, compiler-process pointers and runtime closure
allocation identities are not semantic recipe identity.

Equivalent source-loaded, artifact-loaded and runtime-reified forms of the
same closed semantic recipe canonicalize to the same identity.

- **TMAP-PORTABLE.** Portable artifacts store semantic recipe identity, never
  process-local addresses/IDs.
- **TMAP-ALPHA-STABLE.** Renaming bound type parameters does not change recipe
  identity.
- **TMAP-OWNER-STABLE.** Parameter/declaration identities use canonical owners
  and indices so separate loader instances agree.

## 4. Surface mapping provenance

`Protocol::MapArguments<F>` and `MapResults<F>` retain the canonical recipe
identity of `F` as part of their **mapping derivation**, even though transparent
protocol structural equality is determined by the resulting normalized row.

This distinction matters:

```text
mapped surface structural type
    may equal another mapped surface structurally

mapping derivation
    still remembers the exact source arm + canonical F recipe
```

`MappedArmOf<S,FA,FR>` therefore refers to canonical map recipes plus the
source declared arm. It is not reverse-engineered from the exposed row.

- **TMAP-DERIVATION-PROVENANCE.** Mapping derivations retain source-arm and
  canonical map-recipe identities.
- **TMAP-PROTOCOL-EQUALITY-SEPARATE.** Map provenance is not added to transparent
  Protocol structural equality.
- **TMAP-NO-REKEY.** Equal-looking rows do not permit source correspondence to
  be fabricated.

## 5. Generated proxy identity and caches

A transforming generated proxy type may use canonical `FA`/`FR` recipe
identities as synthesis-key inputs. This keeps generated type identity stable
without attempting extensional map comparison.

Cache keys may use interned recipe IDs within one runtime, provided those IDs
are derived from the canonical semantic recipe and do not leak into portable
artifacts as process-local identity.

- **TMAP-GENERATED-KEY.** Transforming proxy synthesis keys use canonical
  type-map recipes.
- **TMAP-CACHE-SAFE.** Runtime intern handles are cache accelerators for
  canonical recipes, not independent semantic identities.

## 6. Reification

An active ground Transformation can reify:

- its source Protocol;
- its exposed transformed Protocol;
- `FA` and `FR` canonical recipes;
- mapped argument/result applications needed by the selected arm;
- source/mapped arm provenance.

Reflection exposes recipe/descriptive identity, not executable authority.

## Invariants

| ID | Statement |
|---|---|
| TMAP-CLOSED | reified dispatch maps are closed recipes |
| TMAP-GROUND-CAPTURES | map captures are ground/reifiable |
| TMAP-INTENSIONAL | map identity is intensional canonical recipe identity |
| TMAP-NO-EXTENSIONAL-PROOF | dispatch never proves universal map equivalence for identity |
| TMAP-PORTABLE | recipe identity survives source/artifact/runtime loading |
| TMAP-DERIVATION-PROVENANCE | mapping retains source arm + map recipe provenance |
| TMAP-PROTOCOL-EQUALITY-SEPARATE | transparent protocol equality ignores derivation provenance |
| TMAP-GENERATED-KEY | transforming proxy identity may key on canonical FA/FR recipes |
| TMAP-IDENTITY | identity recipes normalize away in application, including over symbolic types |
| TMAP-MAPPACK-SYMBOLIC | non-identity MapPack over a symbolic pack is a normal form |
| TMAP-VARIANCE | recipe variance is computed from the normalized expression; symbolic recipes have none |
