# Integrated case studies

Status: proposed, source packages confirmed present; no build certification.

| ID | Package | Narrative | Core coverage |
|---|---|---|---|
| CASE-01 | examples/ecom | Order lifecycle from catalog to payment and reporting | Domain data, GADTs, permissions, pipeline, packs, measure, persistence |
| CASE-02 | packages/telos-parser | Source to syntax to diagnostics | Sum structure, source spans, parser state, stages, typed AST |
| CASE-03 | packages/http | Request routing and service composition | Protocols, streaming, callable dispatch, validation, middleware |
| CASE-04 | packages/measure + packages/numerics | Exact logistics and scientific calculations | Units, literal suffixes, const, bilateral outputs, rounding |
| CASE-05 | packages/weave | Behavioral observation and tooling | Typed interception, reflection, replay, transformed surfaces |

For each case study choose a small complete slice before presenting package-wide architecture. Explain dependencies, package layout, entry point, domain invariants, design alternatives and test commands. Use current package sources and verify their public exports.

Commerce is the first candidate due to existing rich positive/negative fixtures. Parser and HTTP are not assumed green: inspect their verification status and document observed blockers. The weave case study requires reconciliation with current authoritative transformer and callable rules.

Case-study source remains in the owning package unless a dedicated example package is justified. Avoid maintaining divergent tutorial copies.

## Draft chapters

- [Commerce: from domain values to a typed workflow](commerce-workflow.md) — CASE-01 first slice
