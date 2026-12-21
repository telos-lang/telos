# Matching gap ledger

Priority reflects semantic correctness risk.

## P0 — Required before broad implementation

| ID | Gap | Risk | Owner/checkpoint |
|---|---|---|---|
| G00 | Sequence admitted domain unresolved | semantic/runtime mismatch already exists | C0/C2 |
| G01 | Record exact/rest semantics unresolved | AST/live surface cannot be verified coherently | C0/C2 |
| G02 | Map exact/subset semantics unresolved | static/runtime parity lacks target contract | C0/C2 |
| G03 | Product source spelling ratified 2026-12-01 | syntax gate closed; parser/semantic implementation remains | C3 |
| G04 | Type pattern missing | normative language feature absent | C1 |
| G05 | Record rest lost from PatternResolution | binding/execution persistence defect | C2 |
| G06 | Static Map always NoMatch | semantic mismatch | C2 |
| G07 | Static List rest child unsupported | static/runtime mismatch | C2 |
| G08 | List semantic domain broader than runtime class test | checker can accept runtime-failing form | C2 |
| G09 | Static Data matched through Variant path | product/variant identity conflation | C3 |

## P1 — Semantic closure

| ID | Gap | Target |
|---|---|---|
| G10 | TypeTest coverage absent | canonical type-space coverage |
| G11 | TypeTest runtime executable form absent | certified membership execution |
| G12 | recursive proof aggregation narrow | generic recursive proof composition |
| G13 | Product PatternResolution absent | DataComponentId + projection authority |
| G14 | Product visibility diagnostics absent | authority-safe diagnostics |
| G15 | Product static/runtime executable form absent | representation-independent projection |
| G16 | Record/Map coverage coarse | keep conservative or increase only with proof |
| G17 | artifact consumers need new variants | full persistence closure |
| G18 | tooling formatter ad hoc | canonical source round-trip |

## P2 — Robustness/incremental/tooling

| ID | Gap | Target |
|---|---|---|
| G20 | incremental edit corpus incomplete for richer patterns | cold/incremental equivalence |
| G21 | source-denied coverage for new forms absent | artifact-only lowering |
| G22 | witness authority filtering needed for Product | no hidden shape leak |
| G23 | tooling GADT/applicable-case round-trip | semantic Generate Match |
| G24 | diagnostic deduplication TypeTest vs match | one root fact, coherent diagnostics |
| G25 | specialized virtual Variant matcher duplicates generic behavior | audit/unify in C5 |

## P3 — Performance after correctness

- decision DAG sharing;
- variant switch specialization;
- TypeTest reuse;
- Product projection fusion;
- List rest allocation elimination;
- Record/Map lookup batching;
- scratch-frame liveness;
- virtual/materialized matcher unification.

## Gated / not implementation backlog

These are not “missing implementation” until ratified:

- match guards;
- range patterns;
- arbitrary exact literal patterns;
- extractors/active patterns;
- alias patterns;
- filtering `for`;
- general object/getter destructuring.

## Closure rule

A gap is closed only when:

1. semantic contract is documented;
2. semantic resolution is correct;
3. coverage/refinement behavior is correct or explicitly conservative;
4. static/runtime behavior agrees where both apply;
5. artifacts/incremental consumers are updated if semantic products changed;
6. diagnostics/tooling do not contradict the contract;
7. tests exercise the failure mode that originally exposed the gap.
