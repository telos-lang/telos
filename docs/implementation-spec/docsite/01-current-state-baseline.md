# 01 — Current-state baseline

**Baseline:** `main` at `23a38e316`. Every row tagged `[V]` was read in this worktree while
authoring this document, and is cited by greppable symbol. Rows tagged `[R]` come from the
originating audit brief and are scheduled for verification inside the task that fixes them.

The baseline separates two things the audit conflated for emphasis: what is **architecturally
sound and must be kept**, and what is a **projection defect to remove**.

## 1. What is sound and stays

| Fact | Evidence |
|---|---|
| The compiler owns a symbol/signature/relationship graph and publishes it in `PRESENTATION`. | `PresentationSectionV1` carries `symbols`, `signatures`, `relationships`, `records` in `phalcom-compiler-artifact/src/presentation.rs`. [V] |
| The projection is built from canonical semantic authority, not from source text. | `build_api_surface` in `phalcom-semantic/src/api_surface.rs` walks `SemanticSnapshot` (`hierarchy`, `conformance_index`, `surfaces`, `data_semantics`, `enum_semantics`, `trait_surfaces`). [V] |
| Stable cross-package identities already exist and are budget-decodable. | `StableDeclarationRef`, `StableCallableRef`, `StableFieldRef`, `StableDataComponentRef`, `StableVariantRef`, `StableVariantFieldRef`, `StableTypeMemberRef` in `phalcom-type-meta/src/identity.rs`. [V] |
| Field mutability is already a canonical semantic fact. | `FieldSemanticSignature::mutable` in `phalcom-semantic/src/signature.rs`; `FieldSemanticRecord { mutability: FieldMutabilityRef, … }` in `phalcom-type-meta/src/declaration.rs`. [V] |
| Declared-type provenance is already tracked. | `DeclaredTypeFact { state, basis: DeclaredTypeBasis }` in `phalcom-semantic/src/declaration_type.rs`, and `PublishedTypeAuthority` mapped in `phalcom-semantic/src/metadata/export.rs`. [V] |
| The bundle projection resolves links through one `LinkIndex` shared with the static site. | `Resolver` in `telos-doc-site/src/bundle.rs`; `LinkIndex` in `links.rs`. [V] |
| The renderer is schema-validated and routed. | `apiDocBundleSchema`, `parseBundle`, `parseCollection` in `apps/telos-docs/src/schema/api-docs.ts`; TanStack routes under `src/routes/`. [V] |
| Packages and collections have a route model. | `packages.$package.$version.*` routes and `DocumentationCollection` (`COLLECTION_SCHEMA`). [V] |

No part of the compiler → artifact → bundle → React pipeline is replaced. The redesign widens
what flows through it.

## 2. Verified projection defects

| # | Symptom on the `MappedIterator` page | Cause | Evidence |
|---|---|---|---|
| D1 | Class header omits `is Object`. | `format_declaration_signature` skips the superclass when its name is or ends in `Object`. | Condition `!super_name.ends_with(".Object") && super_name != "Object"`. [V] |
| D2 | A separate `Extends: object.object.Object` line. | The page renders `symbol.superclass` verbatim, a dotted stable id used as a display string. | `Extends:` in `api.$symbol.tsx` and `packages.$package.$version.api.$symbol.tsx`. [V] |
| D3 | `let _done`, `let _mapper`, `let _upstream`. | `format_field_signature` and `format_declared_field_signature` emit the keyword `let` unconditionally and read no mutability. | Both functions in `api_surface.rs` push `Keyword "let"`. [V] |
| D4 | Data components are published as fields. | `build_api_surface` pushes data components with `kind: PortableApiSymbolKind::Field`, although `PortableDocumentationOwnerV1` already has a `DataComponent` owner. | `component.local_name` loop in `build_api_surface`. [V] |
| D5 | `@class new(...)` and a `CLASS` badge on class methods. | `format_callable_signature` and `format_requirement_signature` prepend a `Modifier` token `"@class "` when `side == DispatchSide::Class`; the page also renders `member.side` as a badge. | `member-list.tsx` renders `<Badge>{member.side}</Badge>`. [V] |
| D6 | A type such as `(<I as Iterator>::Item) -> U` is one red span with no links. | Parameter and return types go through `store.format_type(...)` into a single `Type` token with `target: None`. Only `Conforms` constraints link their trait. | `format_callable_signature`, `format_term`, `format_constraint`. [V] |
| D7 | Associated projection can print `<I as Iterator>::0`. | `TypeStore::format_type` prints `projection.requirement.index` for `TypeData::AssociatedProjection`. The numeric index is deliberately the canonical identity (`AssociatedTypeRequirementId`) but must never reach documentation. | `TypeData::AssociatedProjection` arm in `phalcom-semantic/src/types/store.rs`. [V] |
| D8 | All types read as errors. | `--api-type` is `oklch(0.5 0.15 25)` (hue 25, red) and `text-api-type` colours every `type` span. | `src/styles.css`; `spanClass.type` in `api-signature.tsx`. [V] |
| D9 | Cross-package references silently become plain text. | `format_api_tokens` copies `target` only when it is in the bundle's `resolvable` set, with the comment that anything else is "unlinked text". | `format_api_tokens` in `bundle.rs`. [V] |
| D10 | Relationship truth is duplicated. | `PortableApiSymbol` carries `superclass` and `conformances` while `relationships` also holds `Inherits`/`ConformsTo` edges, built side by side in `build_api_surface`. | Both are pushed in the same loop. [V] |
| D11 | `Undocumented.` under every undocumented member. | Unconditional fallback paragraph. | `member-list.tsx`, and symbol routes. [V] |
| D12 | The symbol page exists twice. | Two route files of nearly equal size render the same page for root and package-scoped routes. | `api.$symbol.tsx` (142 lines), `packages.$package.$version.api.$symbol.tsx` (139 lines). [V] |
| D13 | Sidebar module headings are upper-cased flat dotted names. | `ModuleTree` renders `moduleLabel(module.path)` in `uppercase` as one flat list per module. | `module-tree.tsx`. [V] |
| D14 | No metaclass in the model. | `PortableApiSymbolKind` has no metaclass kind and `PortableApiRelationshipKind` has no `MetaclassOf`/`InstanceOf`. | enum definitions in `presentation.rs`. [V] |
| D15 | No hover primitive. | `src/components/ui/` contains badge, button, command, scroll-area, separator, sheet; no hover card or popover. | directory listing. [V] |
| D16 | Real wiring defect to note: the mapper field has no declared type. | The Universe source is `mut _mapper` with no annotation; the field type shown depends on inference. | `class MappedIterator<I, U>` in `packages/universe/src/collections/iteration/package.ph`. [V] |

D16 is not a presentation bug. It is why type provenance (§7 of
[02](02-semantic-presentation-model.md)) is a requirement: an inferred field type must not
be presented as if the author wrote it.

## 3. Facts the design depends on

1. `AssociatedTypeRequirementId` is `{ owner: DeclarationId, index: u32 }` and its doc
   comment states the index, "rather than the spelling", is canonical. [V] The source-level
   name therefore has to be looked up from the owning trait's header; the presenter
   (§3 of [03](03-signature-presentation.md)) owns that lookup. Whether the trait header
   exposes the requirement's name directly or through its source index is [O] and is the
   first thing task A3 verifies.
2. `StableDataComponentRef` and `StableVariantFieldRef` identify by **index**, not name. [V]
   Names live in the member record, so a target carries both identity and anchor.
3. **The metaclass tower is a runtime invariant, not semantic-snapshot data.** [V] The
   parallel rule `(X class).superclass == (X.superclass) class` is enforced at the single
   site `VM::create_class` (`phalcom-core/src/vm/api.rs`) and tested by
   `metaclass_superclass_parallels_instance_superclass`,
   `user_subclass_metaclass_parallels_superclass`, and
   `user_class_metaclass_superclass_parallels_instance_superclass` in
   `phalcom-core/tests/core/object_model/invariants.rs`; ADR-0035 cites them. A search of
   `phalcom-semantic/src` finds "metaclass" only in `dispatch.rs`, so `SemanticSnapshot` has
   no metaclass entity to project. [V] The runtime test file also asserts that `Behavior`
   is the shared abstract superclass of `Class` and `Metaclass` (`behavior_class_exists_in_tower`).
   The statement `Object class -> Class` is quoted in the originating brief [R] and is not
   re-derived here. The object-model document that `CLAUDE.md` links
   (`docs/__unstructured__/spec/current/object-model.md`) is absent from this worktree [V],
   and `docs/specs/vm/values-and-objects.md` lists "metaclass tower semantics in full" as
   deferred. Consequently the presentation must **derive** metaclass entities and edges by
   the language rule from superclass edges (a single documented function), and cross-check
   that derivation against the runtime; task D1 establishes how, and whether `Object class`
   reaches `Class` directly or through `Behavior` (OQ-5, OQ-11).
4. The type algebra places `Never <: A` and `A <: Any`. [R] `docs/specs/typing/type/`
   contains the relevant specifications. The Type System explorer's lattice mode
   encodes only edges the compiler publishes, so this fact is checked by acceptance test
   (§6 of [08](08-acceptance-tests.md)) rather than assumed by the renderer.
5. Product `data` is a nominal transparent immutable value product (ADR-0080,
   `docs/decisions/accepted/0080-data-is-a-nominal-transparent-immutable-value-product.md`). [V]
   Its components are not mutable class fields, which settles the vocabulary used for D4.
6. The committed `artifacts/universe.telosc` is stale and lacks `PRESENTATION`, per the
   ARTF004.C1.P3 continuation handoff. [V] Regenerating it is therefore part of any
   verification that reads real Universe declarations such as `Object` and `Iterator`.
7. The React application's dependency install is currently blocked by the configured
   minimum release-age policy. [V] `@xyflow/react`, `elkjs`, and any shadcn hover-card
   dependency must respect that policy; they are not worked around (OQ-8).

## 4. Concurrent-work hazard

`phalcom-semantic/src/api_surface.rs`, `telos-doc-site/src/bundle.rs`, and
`phalcom-core/src/modules/canonical_artifact.rs` are also edited by ARTF004.C1.P3, which is
IN_PROGRESS. [V] The main checkout carries uncommitted edits in the artifact store files.
ARTF005 tasks that touch these files rebase onto whatever P3 has landed. The plan states
this as a dependency, not a hope ([09](09-implementation-plan.md) §7, risk R1).

## 5. Overlap with ARTF004.C1.P3

The P3 checkpoint ledger (`docs/implementation/ARTF004-telosdoc-website/C1/CHECKPOINT.md`,
"P3 status") lists as missing several items this program specifies in full. [V]

| P3 gap | Owned here by |
|---|---|
| Slice 2: no `ApiTypeExpr` tree, bounds, or `where` structure | the recursive element stream ([03](03-signature-presentation.md)) |
| Slice 3: endpoint validation, no `PRESENTATION` v2 | typed relationship endpoints and W4/W1 ([02](02-semantic-presentation-model.md)); the version question is OQ-1 |
| Slice 4: bundle still schema 1, no semantic renderer | bundle schema 2 ([04](04-bundle-and-reference-index.md)) and Slice B |

P3 keeps Slice 1 (manifest authority), Slice 5 (Universe and multi-package site), Slice 6
(completeness, performance), and its two blockers: the variadic type-form lowering failure
and the Universe artifact lacking `PRESENTATION`. The second blocker is also ARTF005's
prerequisite for real-Universe verification (task A10); ARTF005 consumes that fix and does
not duplicate it. Whether P3 or ARTF005 projects `PRESENTATION` into the canonical Universe
build path must be settled between the two before A10 starts, and is recorded in the
ARTF005 checkpoint.
