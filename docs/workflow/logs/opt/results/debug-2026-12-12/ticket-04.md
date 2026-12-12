# Ticket 04 — compiler-only dependency artifact experiment

Baseline HEAD: 2419e4ca6, perf/compiler-optimization, existing dirty Tickets 03/08/09/06/13/14 retained.
Pinned Universe: artifacts/universe.telosc, SHA256 3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e.
Target directory: ~/telos-perf-targets/archon-perf-observability-debug. Debug only.

## Implementation boundary

Explicit FreezeCompilerPackageArtifact output for ordinary library build plans.
Shared package compiler preparation, certified wrappers and scoped verified artifact intrinsic authority.
Retain compiler sections and compiler-side lowering; omit VM creation, prefix installation,
actual executable compilation/capture/validation and executable attachment. Independently admit
candidate bytes before publication. Separate incremental profile suffix -compiler-only and
configuration domain marker. Exact authenticated reuse; changed inputs cold-build.
Framework, attribute and test publication obligations conservatively excluded.
Typed CompilerOnlyUnsupported is the only eligibility failure eligible for full fallback.

Experimental standalone check routing uses TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS=1.
Entire dependency closure must consist of leaves; development/unit tests, workspace scheduling,
transitive closures and ordinary build/run stay full. Candidate projections live beneath
build/debug/compiler-only; full projections and generation profiles are independent.
The consuming builder cannot retain compiler-only records for a later executable request.

Important: executable emission errors and prefix initializer effects have not been proven
equivalent. In the core discriminator full freeze prints "keys loaded" and compiler-only does not.
Default check routing must remain unchanged. Compiler-side lowering is not the same as
actual bytecode emission, and eligibility does not prove diagnostic equivalence.

## Core discriminator (one instrumented pair)

Command: cargo test -p telos-core --test core --features perf-observability compiler_only_library_product_parity_and_cache_isolation -- --nocapture
TELOS_TEST_FULL_TELOSC_PATH points at pinned Universe.

Full cold package build 1813.260 ms; compiler-only 297.238 ms (6.10x; 83.6% less elapsed).
VM create 1465.046 ms vs zero; prefix install 3.290 vs zero; executable capture 3.872 vs zero;
executable validation 8.694 vs zero; attachment 0.138 vs zero.
Compiler projection 15.014 vs 15.514; independent admission 51.065 vs 49.741 ms.
Full container 18788 bytes; compiler-only 16552 bytes.
Retained sections exact bytes/digests, identity/module scope parity, independent admission,
distinct profiles and generation pointers, exact reuse and preserved full bytes proven.
One test passed in 6.97 s. No release or statistical throughput qualification.

## Baseline blocker

Unmodified baseline compilation fails E0061 at checked_body_roundtrip.rs:893 and :934
(missing data_semantics argument). For these unrelated focused fixtures only, both
calls were temporarily supplied None, with exact backup/restore and no changes to const-data.
This is not a semantic fix; no stable-tuple or general executable diagnostic qualification
is implied. Raw logs: opt04-core-baseline-failure.log, opt04-core-discriminator.log.
The core discriminator precedes typed fallback and narrower exact-cache admission changes.

## Standalone CLI discriminator

Command: cargo test -p archon --test vertical --features perf-observability experimental_compiler_only_check_preserves_full_dependency_generations -- --nocapture

Two initial CLI tests failed because ordinary class declaration reflection was classified as
an executable attribute obligation; fallback correctly performed full freeze. Reflection is
runtime-only metadata even for unannotated declarations; the revised eligibility predicate
still excludes actual attribute publications, configurations, plans, recipes, aliases,
test entries and canonical frameworks. Default path unchanged.
Logs: opt04-archon-first.log, opt04-archon-reflection-fallback.log.

Final CLI regression passed (27.26 s). Isolated temporary package states, identical debug
binary and pinned Universe, one pair, report-enabled:
| command | process wall ms | report ms | package VM create spans |
|---|---:|---:|---:|
| full-cold-check | 6569.610 | 6526.642 | 1 |
| compiler-cold-check | 3590.806 | 3565.385 | 0 |
| compiler-warm-check | 2342.608 | 2328.742 | 0 |
| check-then-run | 8515.811 | 8498.861 | 2 |
| run-then-check | 2364.077 | 2347.781 | 0 |
| run-after-check | 3854.875 | 3840.296 | 0 |

Cold check wall reduction 45.3%, 1.83x. Warm full control not measured.
Check-first creates compiler projection only; subsequent run creates full artifact and
prints app 3. Recheck and second run preserve both current pointers and full bytes.
Executable VM creation spans count freeze, not runtime execution. No check-then-build
total comparison with full-check baseline. Log: opt04-archon-final.log.
Qualification uses temporary baseline shim documented above.

## Remaining gates

Actual bytecode emission diagnostic parity, changed-input and corrupt-prior regressions,
source-denied/hostile admission, failed-publication and concurrent build/check regressions,
full-to-compiler reuse, transitive/diamond and workspace demand propagation, static and
generic witness parity, real workloads and observer-off release comparisons.
Do not enable by default or mark Ticket 04 complete based on these isolated tests.

Final core recheck after CLI/eligibility changes: passed (8.04 s).
Full 1927.916 ms vs compiler 308.500 ms (6.25x); all zero-stage and parity assertions
still pass. Log: opt04-core-recheck.log. Both final focused tests exit 0.
