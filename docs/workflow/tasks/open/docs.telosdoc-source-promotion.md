---
ticket_code: T0237
---

# docs.telosdoc-source-promotion — Qualify and promote TelosDoc source documentation

State: **OPEN**

## Scope and evidence

The TelosDoc planning status records parser and expectation work and staged first-wave source documentation. Promotion has its own resolver and rendering gates.

## Remaining work

- Reconcile the production handoff with current Universe sources and run the documented resolver and rendering gates before promotion.
- Promote reviewed source comments in the recorded waves and preserve links, examples, visibility and rendering behavior. Record blockers and evidence by wave.

## Planning and implementation records

- [Plan workspace](../../plans/documentation/telosdoc/README.md)
- [Recorded status](../../plans/documentation/telosdoc/STATUS.md)
- [Local work sequence](../../plans/documentation/telosdoc/work/README.md)

## Source and program anchors

- [telos-doc/src/parser.rs](../../../../telos-doc/src/parser.rs)
- [telos-doc-site/src/lib.rs](../../../../telos-doc-site/src/lib.rs)

The linked records retain their original verification scope. This registration did not run builds or tests. Local checkpoint IDs continue to identify steps within the plan.
