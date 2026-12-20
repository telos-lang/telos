# TelosDoc Expectations - implementation delivery index

**Status:** partial implementation landed in `8495855d8` (`telos-doc` `@expect*` parsing for all 12 namespaces, `telos-semantic/src/expectations.rs`, `telos-core/src/vm/expectation_observer.rs`, and `telos-core/tests/language_corpus/stable_tuples.rs` 38-fixture dual-mode runner). Archon module-test integration (A1–B2 vertical slice, B3–F3 full engine and corpus migration) remains open. Prior planning snapshot inspected 2026-12-11 (`feat/const-data`, `c444b3e76`).

Existing spec/00-09 remain normative; impl-spec/00-09 remain architectural baseline. The continuation documents refine delivery, not the approved syntax.

- [10 - Operational policy and module discovery](impl-spec/10-operational-policy-and-module-discovery.md)
- [11 - Diagnostic and semantic expectation pipeline](impl-spec/11-diagnostic-and-semantic-expectation-pipeline.md)
- [12 - Runtime observation and unified delivery](impl-spec/12-runtime-observation-and-unified-delivery.md)
- [13 - Delivery checklist and qualification](impl-spec/13-delivery-checklist-and-qualification.md)

First operational gate: real Archon module test, authenticated @!test and @!phase.check, attached /// @expect.diagnostic "class.not_base", actual class MyNone is None {} rejection. Follow with parse-negative, release behavior, checked types/static products, exactly-once runtime observation, output/error, suite execution and corpus migration.

Existing request decoder has no production caller found; DocDirectiveSyntax lacks expectation variant; earlier audit found hardcoded Debug in Archon. class.not_base is a confirmed semantic code. Getter/duration tests exist but were not rerun. Coordinate shared compiler and canonical artifacts with Stable Tuples. No anchors, @fixture, second compiler, guest assertion rewrite, source-spelling authority or premature corpus retirement.

## Detailed continuation audit (2026-12-11)

Documents 10-13 were verified present and expanded in place. Read the appended source-grounded sections for concrete admission transactions, existing compiler graph/check API limitations, directive scanning and byte-range ownership, diagnostic matching, snapshot-local identity, observer lowering/GC, output attribution and reviewable tranche gates. These sections refine the implementation plan; they do not change the normative specification or claim passing tests. The exact next source tranche is A1.0/A1.1 (after R0 qualification), then A1.2/A3.0/A4.0 and B1/B2. See document 13 for unresolved implementation choices and evidence requirements.

## First vertical slice: compiler integration decisions

- [14 - First vertical slice: compiler integration decisions](impl-spec/14-first-vertical-slice-compiler-integration.md): exact existing discovery closure, configuration hardcodes, semantic-stage factoring, verification product demand, canonical phase getter source sketch, parser origin correction and frozen source requirements. Read before implementing A1-A4/B2. This refines 10-13, with no normative syntax changes or new qualification claim.
