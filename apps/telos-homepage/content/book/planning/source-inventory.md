# Source inventory and migration plan

Status: initial audit, 2026-12-01.

## Historical design-pattern material

At planning time docs/spec/design-patterns/i.md, multimethod.md, and typed-aspect-oriented-programming.md were already staged for deletion. Their HEAD versions remain available through git show. Preserve the existing index and do not restore, stage, delete, or relocate those paths as part of DEV-0.

Historical recovery: inspect git show HEAD:docs/spec/design-patterns/i.md (and sibling files) before authoring migrated chapters. If HEAD advances, use the recorded baseline revision in the verification log or history. The long catalogue has been indexed by headings, not fully audited for current syntax.

| Historical patterns | Destination group | Migration focus |
|---|---|---|
| 1–9 decorator, aspects, resilience, contracts, memoization, rewriting, protection, revocation, architecture | mediation / capabilities | Site versus Arm, failure contracts, confinement |
| 10–18 composite, broadcast, failover, command/event buses, multimethod, strategy, invocation, plugin registry | behavioral / dispatch | Family semantics, selector identity, coherence, checked boundaries |
| 19–24 mirrors, snapshots, compatibility, spies, stubs, replay | reflection / verification | Authority and current weave APIs |
| 25–26 adapters and lazy transforms | mediation | Uniform type maps, current transformer model, no obsolete Rekey |
| 27–36 membranes, policies, authorization, transactions, single-flight, DI, segregation, forwarding, delegation, dynamic configuration | capabilities / architecture | Authority flow, resource lifetime, failure and concurrency laws |
| 37–39 secure services, commands, migration harness | case-studies / architecture | Integrated positive and negative evidence |
| multimethod.md | dispatch | Verify module-function and exact-value route syntax |
| typed-aspect-oriented-programming.md | mediation | Reconcile with current invocation, proxy and persistent collection APIs |

Treat examples as historical inputs; do not transplant verbatim without semantic and API review. Where two documents explain one pattern, consolidate into one primary chapter.

## Current source-backed material

| Location | Planned reuse |
|---|---|
| examples/ecom/src | Domain IDs, GADTs, permissions, workflow pipelines, dispatch, packs, measure, persistent repositories |
| examples/ecom/verification | Negative cases and known implementation blockers |
| packages/telos-parser | Parser/AST and capability-based compilation stages; audit actual current source |
| packages/http | Request/response, middleware, transport, boundaries; audit actual current source |
| packages/measure and packages/numerics | Dimensional algebra, static quantities, bilateral operators |
| packages/weave | Mediation, reflection, behavioral tooling; reconcile transitional APIs |
| packages/universe | Canonical collections, operators, core capabilities |
| packages/testkit and packages/hypothesis | Test and invariant-oriented idioms; verify current exports |
| docs/wiki | Implementation background only; not primary language authority |

## Migration procedure

Inventory headings and examples; map each to one chapter ID; identify normative owner and current package API; adapt source; verify positive and negative behavior; link back to case studies; record provenance and unresolved blockers. Preserve original Git history rather than introducing a duplicate archive of stale instructional material.

Historical baseline revision: `d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8`.

## Granular destinations

The [chapter catalogue](../patterns/chapter-catalogue.json) records precise primary destinations for each historical numbered heading. The inspected baseline contains headings 1 and 3–39; heading 2 was not found. The earlier group-level inventory remains provenance, not the final publication tree.
