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
| [`ARTF005.C1.P1`](ARTF005.C1.P1-semantic-docsite-implementation.md) | IN_PROGRESS | IN_PROGRESS | FOCUSED_TESTED | Slices A–E: semantic fidelity, declaration renderer, page information architecture, hierarchy and metaclasses, Type System explorer. Tasks D1, B2, B3, A1, A2 completed (5 of 32); A4, A5, A6, A7 implemented; A5 and A7 gates partly open; A3 findings settled. |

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
- A2 established (3b5c20a68): `SemanticTypePresenter` in `phalcom-semantic/src/presentation/type_presenter.rs` covers all 28 `TypeData` variants; AT-ASSOC-5 passes.
- A4 implemented (3b5c20a68): `api_surface.rs` rewritten with module and declaration symbols, `PortableApiDeclarationShapeV1`, presenter-rendered headers (keyword `is`), `Inherits`/`MetaclassOf`/`ConformsTo` edges. AT-CLASS-5 closed (cbd228856): origin reads the parsed `is` clause (`superclass_clause_written`). Not asserted: that explicit and implicit forms render identically.
- A5 implemented (7049299bc): `api_surface/members.rs` `MemberProjector` projects variants, data components, trait requirements, class and instance callables, and fields, each with typed target, selector-encoded anchor, signature, provenance and flags; non-public members filtered under Public retention. Field mutability closed (609813fcc): instance fields read `field_signatures`, render `mut name: T` or bare `name: T` (no `let`); data components render bare. Trait associated types projected (3b878bae8; anchor `Name:assoc`, doc attaches to the whole `type X` declaration); AT-ASSOC-1/3/4 pass at the compiler layer. Open: AT-STOR-3/4/5, wire/bundle/DOM layers of AT-STOR-1, class-side fields; `TypeMember` not projected; `Function`/`Constant` symbols not emitted.
- A7 implemented (c20d620ce, b58096e8c): `VariantField` members, `Contains`/`Refines`/`Requires`/`Implements`/`Overrides` edges, `MetaclassOf` as class to `Metaclass(decl)`; the wire symbol carries no `superclass`/`conformances` and `telos-doc-site` derives them from relationships. AT-GRAPH-6 wire half passes (W4.5 roundtrip). Open: AT-GRAPH-5 needs `derive_indexes` and `metaclass` (A8); `InstanceOf` and `Subtypes` wait on D2/D3.
- A6 gate AT-SIDE-1/5 (4cc3b52af): the presenter no longer renders `@class` in stored callable signatures; dispatch side is member metadata. `stored_callable_signatures_carry_no_dispatch_side_syntax` asserts `@class` and `Self.` absent; its source does not yet use `Self`, so the `Self.` half is unexercised.
- Groundwork for A8-A10 (d3deb234a, b58096e8c): `telos-doc-site/src/bundle.rs` reads the new wire (element streams through the reference table); package presentation export re-enabled under `ArtifactIdentityScope`; `encode` writes symbols and signatures in id order. The reference table order is a producer contract (`ReferenceTableBuilder::finish`). Bundle schema 2 (A8), static-site acceptance (A9) and the Universe rebuild (A10) are not done; `artifacts/universe.telosc` is still stale.
- Known unrelated failure: `associated_denotation_rejects_member_without_primary_owner_authority` in `phalcom-compiler-artifact` fails; not confirmed pre-existing.
- A3 settled: verified against live tree that none of `Any`, `Never`, `Unit`, `Dynamic`, or `Type` are module declarations in `packages/universe`; all are intrinsic `Foundation` forms. Verified that `AssociatedTypeRequirementId` resolves to its source-level name directly via `snapshot.trait_surfaces.get(&owner).and_then(|s| s.associated_type(req)).map(|r| r.name)`.

## Cross-program coordination

| With | Question | Needed by | Status |
|---|---|---|---|
| ARTF004.C1.P3 | Which program projects `PRESENTATION` into the canonical Universe build path, and which owns the variadic type-form lowering fix? ARTF005 consumes both. | before task A10 | pending |
| ARTF004.C1.P3 | Both edit `api_surface.rs`, `bundle.rs`, and the artifact store. Land order and rebase point must be agreed before A7/A8. | before task A8 | agreed 2026-10-27: ARTF005 lands on main first; ARTF004.C1.P3 rebases its uncommitted edits (`api_surface.rs`, `bundle.rs`, `package_artifact.rs`, `acceptance.rs` in the main checkout) onto the new wire. The ARTF004.C1.P3 owner still needs to be told. |
| Telosdoc program | Consultation on changing the API-surface half of the `PRESENTATION` wire schema in place (OQ-1). | before task A1 merges | settled: in place, proven by AT-PRES-5 stale artifact rejection |
| ARTF004.C2 | `archon doc` renderer packaging and the collection schema move to schema 2 with B1; `COLLECTION_SCHEMA` bumps in step. | with task B1 | pending |

## Active plan and next action

`ARTF005.C1.P1` is IN_PROGRESS.
- Tasks **D1**, **B2**, **B3**, **A1**, and **A2** are completed and verified (AT-UI-1/2/3/4, AT-PRES-3/4/5/7/8, AT-ASSOC-5 pass). A4, A5, A6, A7 are implemented with the open gates listed above. Baseline: `associated_denotation_rejects_member_without_primary_owner_authority` in `phalcom-compiler-artifact` also fails at c20d620ce, so it predates this work.
- A8 started (this commit): `telos-doc-site/src/doc_id.rs` (`DocIds`, spec 04 §2) and `indexes.rs` (`derive_indexes`, §6) are pure and tested; `bundle.rs` now derives `superclass`/`subclasses`/`conformances`/`implementedBy`/`metaclass` through `derive_indexes` (AT-GRAPH-5 bundle half, AT-DET-2 for the indexes). Then added: `referenceIndex` (id, displayName, qualifiedName, kind, state `local`/`external`, package, summary) and a `ref` doc id on every signature token; unpublished targets stay `external`, keep both names and do not link (AT-REF-3/5/6 bundle half, AT-DET-1/3). The `collection` state needs a multi-bundle `collect` call and is not produced yet. Then added `searchDocuments` (one per symbol and member, sorted by doc id, `tokens` = names plus header type parameters) and AT-DET-4 (no layout keys in the bundle). Then added member `id` (`<symbol id>#<anchor>`), `compactSignature` and `relationLine` (`Subclass of X` / `Conforms to X`, capped at 120 chars) on local reference entries. AT-DET-2 now holds for the whole bundle (`bundle_is_independent_of_section_order`): edges are sorted by (source, target, kind) and deduplicated, members by anchor, modules by path; the reference table order stays a producer contract. Remaining for A8: the `collection` state (needs a multi-bundle `collect`), symbol ids still the bare dotted form, and the `BUNDLE_SCHEMA` 2 bump with the TS schema (B1). Previously listed as not yet: `compactSignature`/`relationLine`, `BUNDLE_SCHEMA` 2 and the TS schema (B1). The schema stays 1 and the changes are additive so `apps/telos-docs` keeps parsing.
- A9 (this commit): the static site and `telos doc` pass on the new wire (`doc_goldens`, `doc_site`, `site_writer`). Two findings: (1) the package API surface read `snapshot.documentation`, which a package snapshot does not populate, so symbol summaries were empty on the real path (unit fixtures hid it); `project_documentation_section` now passes the image's documentation index. (2) The coverage line moves from `4/4` to `4/6` in the goldens because the total is now the count of eligible entities (modules, declarations, members), not the record count; the numerator is still the record count, so the two do not yet share one definition (known gap, unchanged). Only coverage lines changed in the goldens; page bodies are identical.
- A10 partial (2026-10-27, scratch only): `telos universe ensure --state packages/universe/.telos --output <scratch>` succeeded in 116 s, peak footprint 1.5 GB (the memory fear did not materialise with one build and no concurrent heavy job). The artifact is 28.9 MB (was 27.5 MB) and now has a PRESENTATION section: 244 public symbols, 659 references (529 local, 130 external), 1938 search documents. AT-ASSOC-2 holds: zero `::<digits>` in the bundle JSON. NOT passing: documentation is empty (`documented` 0 of 2114, no summaries) because `canonical_artifact.rs` reads `snapshot.documentation`, which the canonical snapshot does not populate, the same class of bug A9 fixed for packages. Fixing it belongs to the open ARTF004.C1.P3 question of who owns the Universe PRESENTATION projection. The tracked `artifacts/universe.telosc` was not replaced and nothing binary was committed; the main checkout holds its own modified copy.
- A10 documentation fix (this commit): `project_universe_documentation` now builds the `DocumentationIndex` from `formal.sources()` (the canonical session only builds it at `PresentationLevel::Full`) and projects both records and the API surface from it. Cold `telos universe build --state <scratch>` (`ensure` reuses the cached artifact when sources are unchanged, so it hid the fix): 111 s, 1.56 GB peak, 29.4 MB. Bundle from it: 244 symbols, 192 with a summary, coverage 1266 documented of 2115, zero `::<digits>` (AT-ASSOC-2 still holds). No automated regression test: a Universe build is about two minutes, so none was added. `Object` is absent from the public symbol list, unexplained. `artifacts/universe.telosc` was then replaced in this worktree with that build (29.4 MB, PRESENTATION with documentation; `telos doc artifact` reads it, and `package_documentation` still passes against it). The main checkout's modified copy conflicts and must take this one or be regenerated at rebase.
- B1 (this commit): `apps/telos-docs/src/schema/api-docs.ts` is schema 2 (`SUPPORTED_SCHEMA` and `COLLECTION_SCHEMA` 2, Rust `BUNDLE_SCHEMA` 2). Added `referenceIndex`, `searchDocuments`, span `ref`, member `id`, symbol `metaclass`. `parseBundle` rejects an unknown `ref` (AT-REF-5), duplicate reference ids, and no longer deletes unknown link targets. The real Universe bundle (244 symbols, 659 references) parses under it. Deviations: the span shape stays the producer's flat `{kind,text,target?,ref?}` list (spec 04 §4's `tok/gs/ge/br` union is not adopted; layout groups are dropped by the producer), and the `collection` state is accepted but never produced. Fixtures `small` and `comprehensive` were NOT regenerated from a producer: they are hand-written, so they were migrated mechanically (added `referenceIndex`, `ref`, member `id`). `pnpm test` 17 pass, `pnpm typecheck` clean; Rust `telos-doc-site` and `doc_site` pass at schema 2.
- C1 (this commit): `components/docs/symbol-page.tsx` holds the one symbol-page body; `api.$symbol.tsx` and `packages.$package.$version.api.$symbol.tsx` are adapters (about 30 lines each) that only supply a `SymbolPageLinks` (router `Link` for the default package, plain anchors under the package base path). `tests/symbol-routes.test.ts` is the AT-UI-7 grep gate. The page content is unchanged on purpose: `Extends:`/badges/`Undocumented.` go in C2. `pnpm typecheck` clean, `pnpm test` 18 pass, `pnpm build` prerenders. Not browser-checked.
- C2 (this commit): `Extends:` and the four id lists are gone from `SymbolPage`, replaced by `RelationshipStrip` (rows `Conforms to`, `Metaclass`, `Hierarchy`; each only when nonempty; more than 5 collapse behind a count). Member rows lost the side and kind badges (only `deprecated` remains) and the per-member `Undocumented.`; an undocumented declaration with no body shows the one sentence "No documentation has been written for this declaration.". Logic lives in `lib/relationships.ts` (`ancestorChain`, `stripRows`, cycle-safe, tested). Gates: AT-CLASS-2, AT-SIDE-6, AT-UI-6 as source greps in `tests/relationships.test.ts`, not rendered-DOM checks. Deviations: subclasses and `Implemented by` stay as two plain sections until the hierarchy section (D4) exists, so no data disappears; the strip's `View →` link and the metaclass link are absent (no hierarchy or metaclass pages yet); `Metaclass` shows `<Name> class` as text. The fixtures have no superclass, so the hierarchy row is covered by unit tests only. `pnpm typecheck` clean, 24 tests pass, `pnpm build` prerenders; not browser-checked.
- C3 (this commit): section list and TOC now come from one place, `lib/sections.ts` (`memberSections`, `tocEntries`, `shapeOf`), so the TOC cannot name a section the page omits (AT-UI-5, unit-tested on the data, not on rendered DOM). Order is per shape (class: Storage, Constructors, Instance methods, Class methods; data sum: Variants first; data product: Components first; trait: Associated types then Requirements, methods being renamed). Class fields are now titled `Storage` with id `storage` (was `fields`), so old `#fields` deep links on class pages no longer land. The metaclass shape is not modelled (no metaclass pages yet), and `Hierarchy`/`Conformances` TOC entries from spec 05 §10.1 wait for D4. `pnpm typecheck` clean, 29 tests pass, `pnpm build` prerenders; not browser-checked.
- Next action: close the remaining gates (A5 projections and AT-STOR-3/4/5, `Self.` coverage, AT-ASSOC-1/3/4), then A8 (bundle producer schema 2), A9, and A10 (regenerate `artifacts/universe.telosc` with free memory).
