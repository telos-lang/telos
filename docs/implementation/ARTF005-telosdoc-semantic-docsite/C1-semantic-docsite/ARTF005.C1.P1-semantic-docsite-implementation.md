---
id: ARTF005.C1.P1
program: ARTF005
checkpoint: ARTF005.C1
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# ARTF005.C1.P1 — Semantic docsite implementation

## Goal

Deliver the Telosdoc semantic presentation redesign end to end: restore the semantic
distinctions the compiler already knows (mutability, effective superclass, dispatch side,
associated-member names, data components, metaclasses, type provenance), publish them as a
lossless presentation graph, and build the declaration renderer, page architecture,
metaclass and hierarchy views, and Type System explorer on top.

The technical content is the specification set in
[docs/implementation-spec/docsite/](../../../implementation-spec/docsite/README.md). This
plan is the executable ledger: ordered tasks, owners of each acceptance gate, and the
status of each. Where this plan and the specification disagree, the specification is
corrected in the same change; neither is allowed to drift.

## Ordering rule

Slices land in order **A → B → C → D → E**. A graph or a visual layer is not built before
the data it displays is complete. Three tasks have no data dependency and may run early:
**B2**, **B3**, **D1**. Tasks inside slice A are strictly serial. No two writers touch
`phalcom-semantic/src/api_surface.rs` or `telos-doc-site/src/bundle.rs` at once.

## Tasks

Status of every task is `PROPOSED` until started. Size: S / M / L (relative). The technical
decomposition of each is in
[09-implementation-plan.md](../../../implementation-spec/docsite/09-implementation-plan.md).

### Slice A — semantic fidelity (compiler, wire, bundle producer)

| # | Task | Size | Gates |
|---|---|---|---|
| A1 | Wire foundations: typed targets, reference table, member/shape/provenance enums, element stream, validation, limits; resolve OQ-1 | L | AT-PRES-3/4/5/7/8 |
| A2 | `SemanticTypePresenter` with exhaustive `TypeData` matching | L | AT-ASSOC-5 |
| A3 | Associated-member name resolution; `Foundation` vs `Declaration` decision | M | AT-ASSOC-1/3/4 |
| A4 | Declaration headers: effective superclass, origin, shapes | M | AT-CLASS-1/3/4/5/6 |
| A5 | Members: kind split, mutability, storage/component signatures, provenance | L | AT-STOR-1/2/4/5, AT-DATA-1/2/5, AT-PRES-1/2 |
| A6 | Context-free callable signatures; remove `@class` | M | AT-SIDE-1/5 |
| A7 | Typed relationship endpoints; delete `superclass`/`conformances` wire fields | M | AT-GRAPH-5/6 |
| A8 | Bundle producer schema 2: doc ids, reference index, derived indexes, search documents | L | AT-REF-3/5/6, AT-DET-1…4, AT-GRAPH-5 |
| A9 | Keep the static HTML site building on the new wire | S | static-site acceptance |
| A10 | Rebuild the Universe artifact with `PRESENTATION`; real-Universe gate for slice A | M | AT-ASSOC-2, 08 §13 |

**Slice A exit gate:** every gate above passes on the fixture package and the rebuilt
Universe; the static site builds. The React app is unchanged; end-to-end `archon doc` is
not claimed until B1.

### Slice B — declaration renderer

| # | Task | Size | Gates |
|---|---|---|---|
| B1 | Zod schema 2, `parseBundle`/`parseCollection`, regenerated fixtures, `COLLECTION_SCHEMA` bump | M | AT-REF-5 |
| B2 | `--syntax-*` CSS tokens, role→class map | S | AT-UI-2/3/4 (PASSED) |
| B3 | `wrap.ts` pure wrapping layout with golden tests | M | AT-UI-1 (PASSED) |
| B4 | Hover card primitive, `SemanticReference`, `symbol-hover-card`, `hrefFor` (blocked on OQ-8) | M | AT-REF-1/2 |
| B5 | `SemanticSignature`/`SemanticToken`; delete `api-signature.tsx` | M | AT-STOR-1 (DOM) |
| B6 | `DeclarationShell`: class storage, product, sum, variant elision, `Self.` injection | L | AT-CLASS-2, AT-SIDE-2/4, AT-DATA-1/3/4 |

**Slice B exit gate:** the `MappedIterator`-shaped fixture page matches the specification
([05 §14](../../../implementation-spec/docsite/05-declaration-pages.md)); AT-UI-1…4 pass.

### Slice C — page information architecture

| # | Task | Size | Gates |
|---|---|---|---|
| C1 | `SymbolPage` extraction; both symbol routes become adapters | M | AT-UI-7 |
| C2 | Relationship strip; remove `Extends:`, badges, filler `Undocumented.` | M | AT-CLASS-2, AT-SIDE-6, AT-UI-6 |
| C3 | Nonempty-only member sections; shape-aware TOC | M | AT-UI-5 |
| C4 | Module tree sidebar; virtualisation threshold measured on the Universe bundle | M | AT-UI-8 |
| C5 | Search over `searchDocuments` with the query grammar | M | — |

**Slice C exit gate:** no `Extends:` or filler text remains; both routes are adapters; the
tree and TOC behave per [05 §10–§11](../../../implementation-spec/docsite/05-declaration-pages.md).

### Slice D — hierarchy and metaclasses

| # | Task | Size | Gates |
|---|---|---|---|
| D1 | State the metaclass rule from `VM::create_class` and the runtime invariant tests (the tower is runtime-owned; the semantic snapshot has none): which declarations get a class object, top of the chain, `InstanceOf` target; place the runtime-conformance test; settle OQ-5 and OQ-11 | S | feeds D2 (DONE) |
| D2 | Compiler: `metaclass_projection` deriving `Metaclass` symbols/shapes and `MetaclassOf`/`InstanceOf`/metaclass `Inherits` edges from superclass edges, plus the runtime-conformance test | L | AT-GRAPH-1/2/3/7 |
| D3 | Compiler: `Subtypes` covering edges, `Any`/`Never` flags, `Dynamic` outside (OQ-4) | M | AT-GRAPH-4 |
| D4 | Bundle: metaclass pages from class-side members; node `counts`/`headline`; graph section | M | AT-GRAPH-7 |
| D5 | UI: metaclass page, relationship-strip row, local hierarchy with metaclass lane, plain-list fallback for the static site | L | AT-REF-1, AT-SIDE-3 |

**Slice D exit gate:** a class page links its metaclass page; the metaclass page renders
`new(…)` without `Self.`; the parallel-rule edges hold for every class in the fixtures and
the Universe.

### Slice E — Type System explorer

| # | Task | Size | Gates |
|---|---|---|---|
| E1 | Graph data placement from measured size; `/type-system` route and lazy chunk (blocked on OQ-8) | M | AT-PERF-1 |
| E2 | React Flow scaffold, custom nodes and edges, controls, minimap | M | — |
| E3 | ELK layered layout with ports and lane alignment, worker, layout cache, fixed seed | L | AT-PERF-3 |
| E4 | Legend, relation toggles, mode switch, inspector sheet | M | AT-GRAPH-4 (rendered) |
| E5 | Search/recenter, filters, ancestors/descendants/isolate-path, URL state, keyboard navigation | L | — |
| E6 | Full Universe acceptance, perf baselines recorded, specification reconciled, status flipped | M | AT-PERF-2, 08 §13 |

**Slice E exit gate:** lattice mode shows `Never` bottom, `Any` top, and `Dynamic` outside;
URL state round-trips; the entry chunk contains no graph library.

## Working rules

- Commit at each green checkpoint, never a non-compiling tree; one logical task per
  commit where practical. Stage narrow explicit paths only; never `git add -A`; never
  `checkout -b` on a shared tree. This worktree's branch is the integration point.
- Verify each commit from a clean checkout of the SHA before recording it as verified.
- Do not run `cargo fmt` over untouched files: the main branch is hand-formatted and a
  workspace format pass re-wraps whole files.
- Rustdoc on every public item added or changed.
- Heavy builds one at a time; check load before any timing comparison.
- Record the actual result of every gate in the checkpoint, including gates that did not
  run and why. A claim of "landed" is re-checked against the tree, not carried forward.
- When a task discovers work outside this plan, add it to `ARTF005.C1.P2` instead of
  expanding P1.

## Blockers and decisions required

| Item | Owner | Blocks |
|---|---|---|
| OQ-1 decided: in place, else bump if A1 cannot prove stale-artifact rejection; Telosdoc consultation still required | Telosdoc owner | A1 merge |
| OQ-8: release-age policy for the new frontend dependencies | owner/environment | B4, E1 |
| P3 coordination: who projects Universe `PRESENTATION`; land order for shared files | ARTF004.C1.P3 | A7, A10 |
| OQ-4, OQ-5, OQ-11: lattice publication, metaclass scope, `InstanceOf` target | owner after D1 | D2, D3 |

All other open questions have a recommended default and do not block starting.

## Definition of done

1. Every gate in the task tables passes, or is recorded in the checkpoint as unrun with its
   blocker.
2. The real-Universe stage ([08 §13](../../../implementation-spec/docsite/08-acceptance-tests.md))
   ran against a rebuilt Universe artifact.
3. The specification under `docs/implementation-spec/docsite/` matches what was built:
   open questions closed or carried, deviations noted.
4. `docs/implementation/INDEX.md`, this program's STATUS files, and the ARTF004 pointer are
   updated in the same pass.
5. The checkpoint ledger shows P1 `COMPLETE` with a verification level that names the
   commands actually run.
