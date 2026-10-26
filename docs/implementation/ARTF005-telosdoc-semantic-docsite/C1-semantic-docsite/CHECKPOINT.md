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
| [`ARTF005.C1.P1`](ARTF005.C1.P1-semantic-docsite-implementation.md) | PROPOSED | NOT_STARTED | UNVERIFIED | Slices A–E: semantic fidelity, declaration renderer, page information architecture, hierarchy and metaclasses, Type System explorer. |

## Established invariants

- The compiler decides which semantic facts and relationships exist; the renderer decides
  how they look (DS-I1, DS-I9).
- Identity (typed target), spelling (display name), and qualified name are separate fields
  (DS-I2).
- `superclass`, `subclasses`, `conformances`, `implementedBy`, and `metaclass` are derived
  from `relationships` and are never independently authored (DS-I3).
- The old wire and bundle layouts are replaced, not adapted; no dual decoder exists.
- Pure presentation: nothing here changes semantic results, query kinds, or fingerprints.

## Cross-program coordination

| With | Question | Needed by |
|---|---|---|
| ARTF004.C1.P3 | Which program projects `PRESENTATION` into the canonical Universe build path, and which owns the variadic type-form lowering fix? ARTF005 consumes both. | before task A10 |
| ARTF004.C1.P3 | Both edit `api_surface.rs`, `bundle.rs`, and the artifact store. Land order and rebase point must be agreed before A7/A8. | before task A7 |
| Telosdoc program | Consultation on changing the API-surface half of the `PRESENTATION` wire schema in place (OQ-1). | before task A1 merges |
| ARTF004.C2 | `archon doc` renderer packaging and the collection schema move to schema 2 with B1; `COLLECTION_SCHEMA` bumps in step. | with task B1 |

## Active plan and next action

`ARTF005.C1.P1` is not started. The first actions are read-only or specification-closing
and can proceed before any code is written:

1. OQ-1 is decided (in place, conditional on A1 proving stale artifacts are rejected,
   otherwise bump; owner, 2026-10-27); obtain the OQ-8 owner decision and run the Telosdoc
   consultation before A1 merges;
2. start **D1** (state the metaclass rule from `VM::create_class` and the runtime invariant
   tests; the tower is runtime-owned and the semantic snapshot carries no metaclass data)
   because it shapes the wire in A1 and may narrow Slice D;
3. start **B3** (`wrap.ts` pure layout and golden tests) and **B2** (syntax CSS tokens),
   which need neither the new wire nor the blocked dependencies;
4. then begin **A1**, the wire foundations.
