# P3 type forms, reification and reflection authority — audit

Status: **non-normative consolidation checkpoint**, 2026-11-16.
Branch: `next`. This is an inventory and dependency classification, not
a claim of full P3 implementation or safe deletion.

## Owner and residue matrix

| Legacy buildwork proposal | Current authoritative owner | Residual future/open contract | Disposition |
|---|---|---|---|
| `ratified/type-forms.md` | [typing/type-values](../../spec/lang/typing/type-values.md) | `Never` witness-free vacuous conformance, `asTest`/Narrow synthesis, `Meta` refinement, trait variance, Any representation | KEEP, tracked in [typing migration status](../../spec/lang/typing/migration-status.md) |
| `ratified/reified-types.md` | [runtime-typing](../../spec/lang/reflection/runtime-typing.md) | total exact runtime type recovery; lifetime/TypeId ownership; relation cache/world discipline; full callable/existential/frame reification | KEEP, current owner intentionally fails closed |
| `ratified/descriptor-canonicalization.md` | runtime-typing + [canonical type-map recipes](../../spec/lang/dispatch/type-map-recipes.md) where applicable | intersection/union normalization, alpha binders, canonical portable fingerprints, singleton admission, bounded normalizer | KEEP until compiler/runtime proof |
| `ratified/reflection.md` | runtime-typing + [callable reflection](../../spec/lang/dispatch/callable-reflection.md) | stronger exact descriptor/typed-Behavior APIs and total reflection assumptions | KEEP, do not duplicate dispatch semantics |
| `ratified/reflection-authority.md` | [runtime-typing](../../spec/lang/reflection/runtime-typing.md), [dispatch authority](../../spec/lang/dispatch/authority.md), [worlds](../../spec/lang/dispatch/worlds.md) | private Product/Sum shape projection, family provenance/delegation source syntax, proxy observation tests | KEEP, no second capability system |
| `ratified/reflection-metadata.md` | [reflection metadata](../../spec/lang/reflection/metadata.md) | proposal to remove `ExportTable`, module `__` compatibility hooks, convert attribute root to trait, migrate further snapshot types | KEEP: those compatibility surfaces are current |

## Current contract that must not be weakened

1. A `TypeDescriptor` is source-owned intrinsic data reflecting semantic type
   identities, not the live runtime `Class` or `Behavior` used for dispatch.
2. Reification of runtime types that cannot be accurately described is
   **fail-closed**, not approximated by class spelling, `Dynamic` descriptors,
   or invented source-less descriptor cases.
3. Type identity is authority-independent; observable metadata is viewer
   relative. Cache/interner possession grants no access.
4. Executable reflective method capabilities and descriptive route/surface
   descriptors are distinct; they use accepted dispatch/world/authority rules.
5. `ExportTable` and compatibility Module hooks remain current until
   explicitly migrated; the future metadata redesign does not repeal them.

## Source evidence and contradictions

- `packages/universe/src/type/type.telos` has the canonical classifier
  declarations, `intrinsic type Any`, `Never`, `Meta`, `TestOf`,
  `Narrow`, and an explicit comment that synthesized `Narrow` for
  `TestOf` is absent.
- `packages/universe/src/any.telos` independently declares the root
  `export primitive abstract base class Any`; accepted class-tower and
  type-value pages present conflicting source-form representations of `Any`.
  Resolve at canonical semantic-identity level, not by renaming blindly.
- `packages/universe/src/reflect/type_descriptor.telos` declares
  `intrinsic data TypeDescriptor` with `Applied`, `Variant`,
  `Intersection`, `Union`, `Singleton`, `Top`, `Bottom` and other
  source-owned forms. Its source comment calls these canonical interned
  descriptors; this is **not** proof that every normalization/fingerprint
  law in the buildwork proposal is implemented.
- `packages/universe/src/behavior.telos` still has
  `Behavior#>>(_ selector: Selector) -> Option<Object>`. This is an
  implementation-lag surface relative to richer accepted callable
  specifications, not grounds to relax those specifications.

## Required investigation order

1. Resolve canonical `Any` module/class/classifier identity, type
   formation, importer/export rules, and reflection semantics.
2. Prove or reject each `Never` vacuous-trait proof condition in the solver,
   including supertrait elaboration and associated/static requirements.
3. Verify `TestOf` compiler-derived `Narrow` witness and `asTest` API.
4. Audit exact runtime reification and fail-closed cases before considering
   totality claims; inspect generic environment retention and VM boundaries.
5. Audit canonical normalization (intersection and unions), binder alpha
   identity, fingerprints, singleton safety and artifact portability.
6. Reconcile reflection authority and metadata cleanup with
   dispatch/structural/current source, then consider legacy deletions.
7. Audit inbound live references, update indexes, and delete *only*
   documents with no unique semantic or still-useful future information.

No `docs/buildwork/ratified/` document is deleted in this checkpoint.
No runtime/compiler behavior, artifact format, or normative current type
relation is changed; full source and test certification remain open.
