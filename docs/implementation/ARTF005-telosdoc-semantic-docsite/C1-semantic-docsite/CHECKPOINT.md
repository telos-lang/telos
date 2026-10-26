---
id: ARTF005.C1
program: ARTF005
kind: checkpoint
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# ARTF005.C1 — Semantic presentation and documentation surface

## Objective

Make the Telosdoc website render Telos semantics rather than reconstruct them. At the end of
this checkpoint:

1. the `MappedIterator` page shows `class MappedIterator<I: Type, U: Type> is Object`,
   `mut` storage rows, wrapped `Self.new(…)` with a linked `where` clause, a relationship
   strip, and a local hierarchy with the metaclass lane — with no `Extends:`, no `let`,
   no `@class`, no `::0`, and no filler badges;
2. product and sum `data` declarations render their components and variants inside the
   declaration shell as anchors and references;
3. every semantically meaningful name is an interactive reference with a hover card,
   including references to declarations outside the loaded bundle;
4. metaclasses are first-class pages and graph nodes;
5. a lazily loaded `/type-system` explorer shows the object model, proper-type lattice,
   traits, and a combined view as distinct relations.

The acceptance catalogue is
[08-acceptance-tests.md](../../../implementation-spec/docsite/08-acceptance-tests.md); the
objective is met only when those gates pass (or are recorded unrun with a blocker).

## Plan ledger

| Plan | Status | Completion | Verification | Objective |
|---|---|---|---|---|
| [`ARTF005.C1.P1`](ARTF005.C1.P1-semantic-docsite-implementation.md) | IN_PROGRESS | IN_PROGRESS | FOCUSED_TESTED | Slices A–E: semantic fidelity, declaration renderer, page information architecture, hierarchy and metaclasses, Type System explorer. Tasks D1, B2, B3, A1 completed; A3 findings settled. |

## Established invariants

- The compiler decides which semantic facts and relationships exist; the renderer decides
  how they look (DS-I1, DS-I9).
- Identity (typed target), spelling (display name), and qualified name are separate fields
  (DS-I2).
- `superclass`, `subclasses`, `conformances`, `implementedBy`, and `metaclass` are derived
  from `relationships` and are never independently authored (DS-I3).
- The old wire and bundle layouts are replaced, not adapted; no dual decoder exists.
- Pure presentation: nothing here changes semantic results, query kinds, or fingerprints.
- D1 established: runtime class objects and metaclasses are created only for `Class` declarations (`VM::create_class`); `Object class -> Class` is a direct superclass edge; `InstanceOf` points to `Metaclass` (`object.metaclass.Metaclass`). Trait and data declarations do not have metaclass entities (OQ-5 and OQ-11 settled).
- B2 established: `--syntax-*` CSS variables in light and dark themes satisfy WCAG AA contrast against code background and resolve outside the error hue range (AT-UI-2, AT-UI-3, AT-UI-4 verified).
- B3 established: `wrap.ts` implements Wadler/Oppen greedy line breaking matching golden tests across widths 120/80/50 (AT-UI-1 verified).
- A1 established: wire foundations in `phalcom-compiler-artifact` with typed targets (`PortableApiTargetV1`), reference table (`PortableApiReferenceV1`), `PortableApiDeclarationShapeV1`, `PortableApiMemberKindV1`, `PortableApiMutabilityV1`, `PortableApiSuperclassOriginV1`, `PortableApiTypeProvenanceV1`, `PortableApiMemberFlagsV1`, `PortableApiTokenRoleV1`, `PortableApiGroupRoleV1`, `PortableApiSignatureElementV1`, `PortableApiSignatureShapeV1`, `PortableApiRelationship`, `PortableApiMember`, `PortableApiSymbol`, W4 referential validation, and limits. Acceptance gates AT-PRES-3, AT-PRES-4, AT-PRES-5, AT-PRES-7, AT-PRES-8 verified passing (10/10 tests in `presentation_test.rs`).
- A3 settled: verified against live tree that none of `Any`, `Never`, `Unit`, `Dynamic`, or `Type` are module declarations in `packages/universe`; all are intrinsic `Foundation` forms. Verified that `AssociatedTypeRequirementId` resolves to its source-level name directly via `snapshot.trait_surfaces.get(&owner).and_then(|s| s.associated_type(req)).map(|r| r.name)`.

## Cross-program coordination

| With | Question | Needed by | Status |
|---|---|---|---|
| ARTF004.C1.P3 | Which program projects `PRESENTATION` into the canonical Universe build path, and which owns the variadic type-form lowering fix? ARTF005 consumes both. | before task A10 | pending |
| ARTF004.C1.P3 | Both edit `api_surface.rs`, `bundle.rs`, and the artifact store. Land order and rebase point must be agreed before A7/A8. | before task A7 | pending |
| Telosdoc program | Consultation on changing the API-surface half of the `PRESENTATION` wire schema in place (OQ-1). | before task A1 merges | settled: in place, proven by AT-PRES-5 stale artifact rejection |
| ARTF004.C2 | `archon doc` renderer packaging and the collection schema move to schema 2 with B1; `COLLECTION_SCHEMA` bumps in step. | with task B1 | pending |

## Active plan and next action

`ARTF005.C1.P1` is IN_PROGRESS.
- Tasks **D1**, **B2**, **B3**, and **A1** are completed and verified (AT-UI-1, AT-UI-2, AT-UI-3, AT-UI-4, AT-PRES-3, AT-PRES-4, AT-PRES-5, AT-PRES-7, AT-PRES-8 pass).
- Next action: Begin Task **A2** (`SemanticTypePresenter` in `phalcom-semantic/src/presentation/type_presenter.rs` with exhaustive `TypeData` matching, `BinderScope`, `ReferenceTableBuilder`, `SignaturePresentationReport`, and unit tests per `TypeData` form against coverage table).
