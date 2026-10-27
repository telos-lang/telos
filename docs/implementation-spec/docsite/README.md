# Telosdoc Docsite Implementation Specification

**Status:** Proposed implementation specification
**Owning program:** [ARTF005](../../implementation/ARTF005-telosdoc-semantic-docsite/PROGRAM.md)
**Baseline:** `main` at `23a38e316` (descendant of `e17c4624f`, the commit the originating audit inspected)
**Predecessors:** [ARTF004](../../implementation/ARTF004-telosdoc-website/PROGRAM.md) (static site and `apps/telos-docs`), [Telosdoc implementation spec](../telosdoc/README.md)

This directory specifies the redesign of the Telosdoc documentation website around one
proposition:

> **Telosdoc is an interactive semantic projection of a Telos program.** The compiler
> publishes a lossless presentation graph; the website renders Telos semantics and never
> reconstructs them.

The motivating audit found that the architecture is already right. The compiler owns a
symbol, signature, and relationship graph, and the bundle projection and React renderer sit
on top of it. What fails is **projection fidelity**: several semantic distinctions are
flattened before they reach the frontend, so the page can only display approximations such
as `let _done`, `@class new`, a fully qualified `object.object.Object` in an `Extends:`
line, whole-type spans coloured as errors, and `<I as Iterator>::0`. This specification
removes the flattening at its source and then builds the new surface on the restored data.

## 1. Authority map

| Concern | Owner | Document |
|---|---|---|
| Normative documentation language (syntax, directives, links, retention) | `docs/specs/telosdoc/` | unchanged by this program |
| `PRESENTATION` record half (documentation records, owners, directives) | Telosdoc program | unchanged by this program |
| `PRESENTATION` API-surface half (symbols, signatures, relationships, references) | **this program** | [02](02-semantic-presentation-model.md) |
| Compiler-side type and signature presenter | **this program** | [03](03-signature-presentation.md) |
| `ApiDocBundle` schema and reference index | **this program** | [04](04-bundle-and-reference-index.md) |
| Declaration pages and interaction design | **this program** | [05](05-declaration-pages.md) |
| Hierarchy and Type System explorer | **this program** | [06](06-hierarchy-and-type-system-explorer.md) |
| React application structure | **this program** | [07](07-frontend-architecture.md) |
| Static HTML site (`telos doc --format site`) | ARTF004 | not changed; see §4 |
| Archon `doc build/serve/clean` | ARTF004.C2 | not changed |

The split inside `PRESENTATION` matters. ARTF004 declared the wire schema out of its scope
and routed any change through a Telosdoc consultation. This program changes only the
API-surface half (`symbols`, `signatures`, `relationships`, and the new `references`
table). Documentation `records` keep their layout, owners, and digest behavior. The
consultation is recorded as OQ-1 in [10](10-open-questions.md).

## 2. Document map

| File | Contents |
|---|---|
| [01-current-state-baseline.md](01-current-state-baseline.md) | Verified defects, each tied to a greppable symbol, and the facts the design can rely on. |
| [02-semantic-presentation-model.md](02-semantic-presentation-model.md) | Typed targets, references, declaration shapes, member taxonomy, metaclasses, provenance, relationship authority, wire changes. |
| [03-signature-presentation.md](03-signature-presentation.md) | The shared `SemanticTypePresenter`, token taxonomy, layout groups, class-side rendering contexts, associated-member naming. |
| [04-bundle-and-reference-index.md](04-bundle-and-reference-index.md) | `ApiDocBundle` schema 2, `referenceIndex`, external references, graph section, collections. |
| [05-declaration-pages.md](05-declaration-pages.md) | Declaration shell, class/data shapes, hover cards, information architecture, navigation, density rules. |
| [06-hierarchy-and-type-system-explorer.md](06-hierarchy-and-type-system-explorer.md) | Local hierarchy, metaclass lanes, the `/type-system` explorer, ELK and React Flow, performance. |
| [07-frontend-architecture.md](07-frontend-architecture.md) | Component tree, route consolidation, syntax CSS tokens, search, bundle splitting. |
| [08-acceptance-tests.md](08-acceptance-tests.md) | The mechanical acceptance gates and their test locations. |
| [09-implementation-plan.md](09-implementation-plan.md) | Slices A–E, task decomposition, dependencies, risks, sequencing against concurrent work. |
| [10-open-questions.md](10-open-questions.md) | Decisions the owner must make, with the recommended default for each. |

## 3. Locked invariants

These bind every document and every task under ARTF005. `DS-` invariants are new;
`TLD-I1`, `TLD-I3`, and `TLD-I8` from the Telosdoc specification continue to apply
(presentation authority only, no semantic query kind, source-free artifacts).

| ID | Invariant |
|---|---|
| DS-I1 | **The frontend never parses Telos.** No React or bundle code rediscovers a name, type, binder, or relationship by inspecting text. Every interactive atom arrives as a typed reference. |
| DS-I2 | **Identity is separate from spelling.** A reference carries a stable target, a display name, and a qualified name. Display code never shortens a dotted string. |
| DS-I3 | **Relationships are the single graph authority.** `superclass`, `conformances`, `subclasses`, `implementedBy`, and `metaclass` on the wire or in the bundle are derived indexes, not independent truth. |
| DS-I4 | **Semantic facts are never encoded into strings.** Mutability, dispatch side, superclass origin, member kind, and type provenance are explicit fields. |
| DS-I5 | **Class-side dispatch is a fact, not a decorator.** `@class` is a source decorator; it never appears in an API signature. The rendering context decides whether `Self.` qualifies a class-side callable. |
| DS-I6 | **Internal coordinates never leak.** Numeric ordinals such as `AssociatedTypeRequirementId::index` stay in compiler identity; the presentation always carries the source-level name. |
| DS-I7 | **Unresolvable references survive.** A reference to a declaration outside the loaded bundle keeps its identity and names and resolves to a labelled external state; it is never silently degraded to plain text. |
| DS-I8 | **The object hierarchy, the type lattice, and trait structure are distinct relations.** No view conflates them, and `Dynamic` is never placed at the top of the proper-type lattice. |
| DS-I9 | **The compiler decides which relationships exist; React decides how they look.** The graph view is a filter and layout over published edges and never infers an edge from a name. |
| DS-I10 | **Output is deterministic.** Bundle JSON, reference tables, and graph edges are sorted canonically so identical inputs produce identical bytes. Layout is client-side and derived only from the published graph. |
| DS-I11 | **No fake syntax.** The primary declaration is valid Telos spelling. UI chrome (`STORAGE`, kind badges) sits outside the syntax token flow. |
| DS-I12 | **Heavy visualization is lazy.** The ordinary API page loads no graph library; React Flow and ELK load only on the Type System route or an explicit hierarchy expansion. |

## 4. Relationship to the Rust static site

`telos-doc-site` produces two things today: the static multi-page HTML site and the
`ApiDocBundle` JSON that `apps/telos-docs` consumes. This program changes the **bundle
producer** (`telos-doc-site/src/bundle.rs`) and the **React renderer**. The static HTML
generator is not a redesign target. It reads the same `PRESENTATION` section, so it must
continue to build after the wire changes; the plan includes a keep-green task for it
([09](09-implementation-plan.md), task A7) but no feature work. Whether the static HTML
site eventually adopts the new declaration shell is deferred (OQ-9).

## 5. Provenance of claims

Claims about the current tree carry a warrant tag, following the repository's provenance
discipline:

- `[V]` read in the repository during authoring of this specification, cited by greppable
  symbol rather than line number.
- `[R]` taken from the originating audit brief and not independently re-derived here.
- `[O]` open: a question this specification does not settle.

Line numbers are deliberately absent. They rot; symbols do not.
