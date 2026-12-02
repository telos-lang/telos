# Developer resource roadmap

Status: proposed; no implementation milestone claimed complete.

## Objectives

Build a coherent resource that takes a programmer from a first Telos program to substantial applications. Explain why a mechanism exists, when to use it, what it guarantees, and which alternatives are simpler. Use realistic domain examples and provide runnable sources where feasible.

| Milestone | Priority | Deliverables | Exit gate |
|---|---|---|---|
| DEV-0 Foundation | P0 | Navigation, chapter contracts, inventory, verification policy | Links resolve; owners and boundaries clear |
| DEV-1 Getting productive | P0 | Installation/toolchain, modules, first package, values, expressions, tests | Fresh checkout tutorial reproducible |
| DEV-2 Idiomatic core | P0 | Products, sums, matching, object model, errors, collections, basic traits | Positive and negative examples verified |
| DEV-3 Capability-oriented design | P0 | Traits/protocols, associated types, evidence, iteration, composition | Pipeline and collection case studies pass |
| DEV-4 Domain and structural design | P1 | Type-state, GADTs, rows, packs, const, measure | Source-backed integrated examples and rejected programs |
| DEV-5 Behavioral programming | P1 | Callable values, selectors, Families, route sets, forwarding | Direct/reference/artifact parity where required |
| DEV-6 Advanced mediation | P2 | Typed proxies, reflection, attenuation, transformers | Authority and typed-boundary negative tests pass |
| DEV-7 Integrated applications | P1 | Commerce, parser/compiler, HTTP, numerics, tooling | Pinned package recipes, explicit known limitations |
| DEV-8 Publication | P1 | Searchable navigation, cross-links, tested excerpts, version policy | No unlabeled unverified code in released guide |

## Execution order

Write DEV-1 and DEV-2 first while drafting DEV-3. Develop the capability catalogue in parallel with ordinary idioms, not as a prerequisite for learning basic syntax. Advanced chapters can be drafted against ratified semantics but remain visibly blocked from runnable publication until their feature combinations pass.

## Work-item contract

Each chapter has a stable ID, target audience, prerequisites, scope, authoritative references, source examples, negative examples where relevant, verification state and known blockers. Prefer one chapter per cohesive problem, not one giant omnibus file.

Use the existing implementation task workspace for compiler defects. Record the failing program, diagnostic, toolchain identity, and relevant task link in the example receipt. Do not create duplicate implementation backlogs here.

## Non-goals

No normative redesign, package API invention presented as fact, blanket migration of existing docs, or claim that Telos is a complete effect/ownership/security system. Do not require advanced abstractions in simple tutorials.

## Immediate next work

- Draft the first-program and package workflow from current Archon/Telos specs and actual CLI help.
- Write the capability foundations chapter with trait/protocol contrast and a verified associated-type pipeline.
- Select an ordinary collection/iteration example and a nominal-domain negative example.
- Audit historical pattern material against current callable, proxy, collection and reflection owners.
- Establish executable-example registry and runner design before promising doctest automation.

## Authoring increment — 2026-12-01

First drafts for PHI-01, PHI-02, PHI-05, D01, D03, CAP01–12 (grouped), CAP18–23 (introductory), IDM-06 and CASE-01 first slice now exist. DEV-2, DEV-3 and DEV-7 are editorially advanced, not verified or complete. DEV-1 remains outstanding. See the section indexes for chapter links and the verification inventory for source targets.

## Granular pattern authoring refinement

See [pattern-book plan](pattern-book.md) for the named family and recipe authoring waves. The existing milestone gates remain in force. The new family READMEs are head-chapter plans, not finished instructional chapters.
