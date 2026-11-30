# P3 type forms, reification and reflection authority — audit

Status: **non-normative consolidation checkpoint**, 2026-11-16; superseded for ownership/disposition on 2026-11-29.
Branch: `next`. This is an inventory and dependency classification, not
a claim of full P3 implementation or safe deletion.

**Supersession note.** The `KEEP` dispositions below describe the November 16 checkpoint. On 2026-11-29 the referenced type-form/reification/reflection buildwork was reconciled with the implementation, consolidated into authoritative owners under `docs/spec/lang`, and the corresponding ratified buildwork copies were removed. This document remains historical audit evidence only.

## Owner and residue matrix

| Legacy buildwork proposal | Current authoritative owner | Residual future/open contract | Disposition |
|---|---|---|---|
| former type-forms proposal | [typing/type-values](../../spec/lang/typing/type-values.md) | `Never` witness-free vacuous conformance, blanket Narrow witness, trait variance, Any source representation | PROMOTED 2026-11-29; remaining caveats tracked in [typing migration status](../../spec/lang/typing/migration-status.md) |
| former reified-types proposal | [runtime-typing](../../spec/lang/reflection/runtime-typing.md) | unsupported-form fail-closed behavior, runtime representation/lifetime, relation cache/world discipline | PROMOTED 2026-11-29 with totality claims narrowed to implemented exact/fail-closed semantics |
| former descriptor-canonicalization proposal | [descriptor canonicalization](../../spec/lang/reflection/descriptor-canonicalization.md) | completeness/performance of normalizers and artifact fingerprint evolution | PROMOTED 2026-11-29 |
| former reflection descriptor proposal | [runtime-typing](../../spec/lang/reflection/runtime-typing.md) + [callable reflection](../../spec/lang/dispatch/callable-reflection.md) | implementation lag where runtime surfaces have not yet caught up to accepted callable specs | PROMOTED 2026-11-29; dispatch ownership remains separate |
| former reflection-authority proposal | [reflection authority](../../spec/lang/reflection/authority.md), [dispatch authority](../../spec/lang/dispatch/authority.md), [worlds](../../spec/lang/dispatch/worlds.md) | deliberate delegation source syntax and additional authority/proxy tests | PROMOTED 2026-11-29; no second capability system |
| former reflection-metadata proposal | [reflection metadata](../../spec/lang/reflection/metadata.md) | future removal of remaining compatibility tables/hooks | PROMOTED 2026-11-29 while current compatibility surfaces remain specified |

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

No `docs/work/history/buildwork/ratified/` document is deleted in this checkpoint.
No runtime/compiler behavior, artifact format, or normative current type
relation is changed; full source and test certification remain open.
