# Matched debug qualification — Tickets 22, 23, 25, 28

Worktree: compiler-optimization; branch perf/compiler-optimization; HEAD 2419e4ca6.
Earlier dirty optimization slices retained. Pinned Universe SHA256
3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e.
Matched executable SHA256 f4cf36435c61f4236dd9031dbd9eb267b7787598a19207893605d832143c2243.
No release builds or source changes in const-data.

## Implementation changes

Perf-observability-only reference switches TELOS_PERF_SCAN_METADATA_CALLABLES=1,
TELOS_PERF_SCAN_TYPE_ROOTS=1, TELOS_PERF_SCAN_BINDING_OCCURRENCES=1.
All off by default, unrelated optimizations fixed. Counters for Pool 0 candidate
visits, index build rows, bind requests, lowering lookups and occurrence writes.
Separate spans for metadata index construction and root registration.
Binding projection skips empty attachments; direct scan for exactly one nonempty
attachment; otherwise one lazy reverse index and original-ordinal replay.

## Matched workload

matched.py copies the original Ecom dependency closure with original Testkit,
Hypothesis and Measure sources, replacing only the copied Ecom root with a minimal
executable-free control. Each cold arm resets generated state and restores locks
in the same temporary path, uses the same binary and pinned Universe, defaults to
full dependency products (Ticket 04 experiment disabled). Source file hashes,
stdout/stderr, detailed reports, artifact hashes and peak RSS retained. The
second invocation additionally records individual container section hashes.
The two invocations use distinct temporary paths; within each pair paths match.

Detailed initial pair (reference/all optimized):
- wall 25257.934 / 22952.477 ms;
- VM creation 4285.915 / 2385.300 ms;
- compiler projection 4215.098 / 3271.289 ms;
- type-root registration 760.827 / 439.761 ms;
- Pool 0 bind requests 3294 / 3294;
- Pool 0 candidate visits 9727182 / 22014 (99.77% eliminated);
- index build rows 0 / 8859, construction 22.866 ms for three VMs;
- occurrence target lookups 541502 / 23878 (95.59% eliminated);
- occurrence writes 4447 / 4447.

Isolated reference arms: VM scan only VM creation 4780.349 ms vs 2385.300
(all optimized); projection scan only compiler projection 4240.785 vs 3271.289,
root registration 756.801 vs 439.761. Root registration is part of projection;
do not add savings twice. No individual isolated timing for Ticket 28 vs 23.

Recorder-disabled samples, two alternating-order pairs:
- pair 1 scan 26233.810 ms / indexed 22427.439 ms;
- pair 2 indexed 22792.214 ms / scan 27711.248 ms.
Medians 26972.529 / 22609.826 ms, 16.17% lower, 1.19x.
Peak RSS reference 1240694784, 1065385984 bytes; candidate 1268285440,
1148420096 bytes. Whole process, not isolated allocation measurement.
Detailed pair 1233567744 / 1267941376 bytes. No stable peak-allocation claim.

## Parity

All eight checks returned success. Measure full artifact hashes match in each
invocation. Section comparison in second recorder-off pair: all three packages'
MODULE_WORLD, SEMANTIC_WORLD, QUERY_IMAGE, EXECUTABLE, ATTRIBUTES exact bytes.
Measure METADATA also exact. Testkit and Hypothesis METADATA differ; earlier
reference-arm container hashes also varied across recorder modes. Not proven
to be introduced by optimization, but exact full-container determinism is open.
The harness section reader is diagnostic only, not an independent validator.
Full Ecom root not qualified; prior lowering blocker is outside this control.
No release or statistical quiet-host certification; no full workspace test suite.

## Reproduction

From a buildable reconciled checkout, build debug archon with perf-observability,
then from repo root:
```sh
python3 docs/workflow/plans/optimization/compiler/incremental/evidence/debug-2026-12-12/qualification/matched.py \
  --binary "$HOME/telos-perf-targets/archon-perf-observability-debug/debug/archon" \
  --output /tmp/telos-qualified-run --workload dependency-control --pairs 1
```
Use --off-only for recorder-disabled repetition. The two missing data_semantics
arguments in checked_body_roundtrip.rs remain a baseline compile blocker; the
qualification build temporarily supplied None at both probe call sites,
then restored exact original bytes. Not a Stable Tuples repair.

## Final focused runtime regressions

Both ignored pinned-Universe tests passed (6.97 s total):
- optimization_pool_callable_index_matches_universe_scan: all 2,436 selected
  ordinals identical over 1,255,025 reference visits; synthetic repeated record
  identities, overlapping membership, mismatched/replaced authority and nonzero
  pool fallback also pass.
- optimization_universe_binding_identity_is_vm_local_and_gc_safe: every static
  binding checked in two independent VMs before/after GC, including hidden None,
  wrong module and foreign project.
- optimization_binding_join_preserves_order_and_empty_inputs: passed (0.20 s);
  172.985 ms scan vs 18.630 ms indexed including construction.
Logs runtime-identity.log and binding-recheck.log. These additional tests do not
alter production paths measured above.
