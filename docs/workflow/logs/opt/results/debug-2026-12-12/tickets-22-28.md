# Prioritized optimization sequence — 03, 28, 25, 24, 23, 22, 27, 26

Worktree: compiler-optimization, branch perf/compiler-optimization, baseline HEAD 2419e4ca6.
Prior dirty optimizations (03/08/09/06/13/14/04) preserved. Debug only; no release certification.
Pinned Universe: artifacts/universe.telosc, SHA-256 3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e.
Target directory: ~/telos-perf-targets/archon-perf-observability-debug.

## Scope and results, in requested implementation order

03: existing scoped native dispatch implementation retained. Store-fork regression reran
successfully (opt03-recheck.log). Prior session discriminator 65 -> 3 registrations, exact
local signature products (README.md). No second implementation or new end-to-end claim.

28: skip present formal attachments with no bindings in semantic_lowering.rs, before
any declaration or occurrence writes. Missing attachments remain skipped.
25: entry-based root registration in types/artifact.rs. Lineage before closure, equal
occupied entries unchanged, conflicting key cloned only on error. Structural Eq/Ord
of the owner/key supports identical error identity. Graph closure unchanged.
24: one resolve_universe_declaration_class per site in materialize.rs and context.rs
(third identical call site found beyond original ticket). Reject hidden None class
by exact current VM ClassId, preserving immediate absence and miss behavior.
Static global class handle/key index deliberately not added; measure surviving costs.
23: lazy module-local reverse occurrence index in semantic_lowering.rs. Borrow complete
target SourceSiteId; gather only callable-local matches, sort by unique occurrence ordinal,
preserve declaration writes and original per-callable last-writer order. No lexical re-resolution.
22: lazily construct index for immutable loaded Pool 0 in typing/loader.rs. Full stable
callable and declaration owner keys -> original row ordinals. Sort and deduplicate only
ordinals, not identities; reapply instance/class/inherent precedence and existing
selector/interner/side-table logic. Match exact bundle authority; scan pending/other pools.
Both on-demand and completeness binding passes remain. No global VM handles.
27: stable borrowed tuple comparisons in occurrence.rs and source_index/mod.rs. Same
complete owner-qualified keys and priority order, no key identity clones.
26: collect three source type target products together in source_index/builder.rs.
Reuse only within one module of build_source_semantic_index and concrete linked resolver;
retain standalone public projections as independent walks. Preserve first contained trait
range and rebuild guard; publish/release collected maps per module. No cache across revisions.

## Debug evidence

- 25: exact error precedence, map equality after each input, and encoded graph-byte
  equality passed (opt25-entry.log, opt25-26-recheck.log). 100,000 ascending roots,
  five alternating pairs, medians 509.395 -> 265.314 ms; 1.92x, 47.9% lower.
  Input cloning excluded; graph closure not timed (opt25-scale.log).
- 28+23: 4096 synthetic occurrences, 64 attachments (16 empty). Complete ordered
  selected rows match reference including repeated ranges, missing/unresolved targets.
  Initial 172.496 -> 17.718 ms including index construction.
  Recheck 174.293 ms scan, of which 40.538 empty and 133.755 nonempty; indexed
  including empty guard and construction 18.396 ms. 28 savings overlap with
  the joint total; do not double-count. Synthetic timings only.
  Logs opt28-23-join.log and opt28-23-recheck.log.
- 22: pinned Universe all declaration candidates: 1,255,025 scanned rows, 2,436
  selected rows; exact ordinal equality. 243.097 ms reference, 7.803 ms index
  construction + 3.393 ms indexed selection; repeat 261.127 vs 7.961 + 4.202 ms.
  These compare candidate selection, not complete VM binding or initialization.
  Logs opt22-pool.log and opt22-recheck.log.
- 27: 8,192 synthetic occurrences including ties with different payloads,
  distinct owner namespaces, repeated local IDs, zero-length ranges.
  Exact stable sequence equality. Owned-key sort only 62.179 ms vs borrowed sort
  plus interval construction 19.339 ms; unequal timing boundaries, directional only.
  Expression sorting covered by existing source-index tests, no separate timing.
- 26: 128-class synthetic collector, exact three-map equality, lookup count
  768 -> 256. One sample 2.861 -> 0.182 ms (first-arm cold effects possible);
  deterministic lookup count is stronger evidence than timing. Existing
  source-index integration tests include associated type/member/source ownership cases.
- 24/22 runtime: pinned source-free Option-presence and subclass-override cases
  both passed (opt22-24-source-free-runtime.log, 9.65 s).
  Planned canonical linkage fixture failed in setup because universe:numbers
  is not part of the Universe graph (opt24-runtime.log); no assertion on
  the changed materialization path reached. Static identity index not implemented.
- Ticket 04 combined regression passed (opt04-combined-recheck.log). Full product
  1025.651 ms vs compiler-only 299.437 ms; retained compiler sections, identity,
  full/cache isolation remain correct. VM creation 693.261 ms. Do not compare this
  one sample against earlier VM timings as a controlled bootstrap speedup.

## Baseline and remaining qualifications

The same two pre-existing missing data_semantics arguments in
checked_body_roundtrip.rs prevented clean compilation. Temporarily supply None
at those exact probe call sites solely for debug test execution, restore exact
original bytes; no Stable Tuples fix implied.
Broader source-index filter: 49 passed, 2 failed. Temporarily remove only 26/27
production changes (retain all other optimizations and test fixtures) and rebuild:
49 passed, the same two failed, same assertions. Control logs prove these are
not introduced by 26/27, not necessarily that they predate every prior optimization:
- projected_data_component_use_targets_the_declaration_component_identity
- source_index_retains_explicit_annotation_truth
Logs opt26-27-source-integration.log, opt26-27-source-control.log.
All temporarily reverted source files restored.
Need matched actual Testkit/Hypothesis/Measure and Ecom workload measurements,
observer-off whole-command timings, allocation/peak memory and budget gates,
source-index edit/revert parity, metadata malformed/duplicate/alias matrix,
two-VM/GC/None binding oracle, and complete release certification. Ticket 04
remains gated; do not sum overlapping work or extrapolate component ratios.
