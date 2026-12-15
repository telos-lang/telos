# IDE inference optimization continuation

Date: 2026-12-13

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/compiler-optimization`

Branch: `perf/compiler-optimization`

Starting revision: `74d2755d5`

## Completed work

The three remaining per-entry baseline-signature reductions are implemented.

- Owned contracts and effective signatures use one borrowed view for portable
  declaration input and product hashing. The bootstrap path creates an owned
  contract only when it must publish one.
- The immutable Universe baseline stores contract input, contract product and
  effective-signature input fingerprints. A session uses this proof only for
  baseline-owned signatures outside active source modules and callable work.
  Image-backed and external seed sessions carry no proof.
- Effective-signature input fingerprints use the baseline proof only when the
  current contract state matches it. A retained product fingerprint is reused
  only when the query input, dependency edge, signature, diagnostics and
  last-known-good product all match.

Normal current-revision dependency validation and transaction rollback remain in
place. No release or LSP latency claim follows from these work-count results.

## Work census

The detailed debug census covered initial open, arithmetic edit, comparison
edit and revert, with zero and 64 sibling methods.

| Warm operation | Before continuation | Current result |
| --- | ---: | ---: |
| Baseline visits and provider calls | 2194 | 2194 |
| Owned declaration-contract projections | 2194 | 0 |
| Contract input hashes | 2194 | 1–3 borrowed hashes |
| Effective-signature constructions | 2194 | 0 |
| Effective-signature input hashes | 2194 | 1–3 hashes |
| Effective-signature product hashes | 2194 | 0; 2194 retained fingerprints |
| Effective-signature publications | 0 | 0 |

Across warm revisions, 2191–2193 baseline contracts use the stored proof. The
remaining 1–3 are source-active and take the borrowed hashing path. All 2194
effective signatures reuse their product fingerprints after exact current-state
checks. Initial publication still forms signatures and hashes products normally.

Warm baseline traversal measured 174–193 ms, with 160–178 ms inside nested
bootstrap-provider spans. These are instrumented debug timings. They include
observer overhead and are not a paired release or edit-to-hint comparison.

## Body admission trace

The same census now correlates body request spans with checker spans. On each of
the six warm edits, the single changed `Leaf.sample` callable was the only body
request and the only checker entry. The 64 unchanged siblings did not enter the
checker.

In the 64-sibling case, session dependency replay still ran 64 spans over 1024
edges per edit. It took 2.85–3.18 ms in this build. No scheduling change was
made: this result is small beside the remaining full baseline traversal, and a
larger workload needs an admission trace before narrowing body work.

## Verification

Passed:

- Default and `perf-observability` checks for `telos-semantic`.
- The baseline-signature census with all eight revisions across both fixtures.
- The 11 `db::fingerprint::tests` unit tests.
- Signature identity and invalidation regressions: body-only edits, changed
  return evidence, return-annotation/member changes and unrelated class edits.
- Callable source relocation, two high-fanout reader tests, and
  cold/incremental presentation parity across 15 mutations.
- Cancellation at the commit boundary and failed-publication retry to a
  cold-equivalent result.
- `git diff --check` at the final source review.

The `impls::queries` module run had 66 passes and four failures. All four also
failed on an archive of clean HEAD `74d2755d5`, so they are baseline failures:

- `conformance_witness_plan_selects_data_component_without_fabricating_getter`
- `exact_case_conditional_precedence_shadows_root_requirement`
- `exact_data_component_witness_specializes_target_and_trait_parameters`
- `test_rejected_duplicate_inherent_impl_keeps_accepted_computed_key_owner`

The last test reports `symbolic static constant has no stable project identity`.
The first three fail in existing data-component or exact-case witness
selection. They do not change the focused result for this implementation.

## Status and next step

The baseline-signature continuation is `IMPLEMENTED + FOCUSED_TESTED`. The
broader IDE roadmap remains open. Next, trace initial body admissions, exact
dependency replay, body reuse failures and checker entries on a larger workload.
Do not narrow the body worklist without recording every admitted reader and
confirming cold-analysis parity.

Release builds, paired LSP timing, VS Code render timing, Universe publication
decisions and hint-publication changes remain outstanding.
