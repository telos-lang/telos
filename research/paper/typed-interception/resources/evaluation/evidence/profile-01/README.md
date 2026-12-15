# Native interception steady-state profile — 2026-12-15

## Inputs and method

Branch feat/interception-isolated. The profiler compiles the actual modular
Aegis workload using the preserved debug compiler and compatible Universe.
A marker is emitted after setup and 20 warmup operations. macOS sample(1)
samples the running process at 1 ms intervals for 3 seconds; capture excludes
other threads. Work counts differ so both modes remain alive throughout the
sample window; the sampled runs are NOT matched timing benchmarks.

Typed decorator: 24,000 operations, 24,000 calls per worker, checksum 408000.
Native transforming proxy: 500 operations, 500 calls per worker, checksum 8500.
Both completed with no errors or source/toolchain fingerprint drift.
Raw sample files, generated source, check/compile/run logs and input hashes
are retained. The earlier mediated B05 matched pilot remains separate.

## Findings

Main thread: 2,211 weighted native samples and 1,508 typed samples.
Native exclusive phases: capture 1642; handler setup 180; continuation
resume 32; handler result 4; other 353. Capture contains 1634 samples in
semantic subtype checking, including 1157 in adapter construction.
The parameter-interning inclusive category is 1145 samples. Counts from
inclusive categories must never be added together. The typed profile
contains no interception capture; generic conformance is observed on
356 stacks. Both call trees reconcile exactly to their main-thread totals.
See attribution.json.

The preserved driver rebuilds RuntimeTypes and the metadata hierarchy
for the exposed selected-result/proven-site refinement. Parameter
pre-interning is a dominant observed cost. Source counterpart:
telos-core/src/vm/interception.rs capture_intercepted_call_inner;
telos-core/src/typing/relation.rs subtype and
RuntimeTypes::new_with_recipes_and_snapshot_mode.

## Implemented candidate

mapped_capture_result_refines performs exact runtime type identity
comparison for the grounded mapped result and proven caller-site result.
A positive identity proof establishes reflexivity; all nonidentical
forms continue through the prior semantic subtype/inspection decision.
No dispatch-world cache, negative-proof cache, value-membership bypass,
or continuation authority change. This is a scoped optimization, not a
general relation-engine rewrite. The kernel test proves counter partition
and baseline fallback parity for the tested equal and unequal contracts.
The expanded artifact-independent regression suite passed 10/10.

Runtime-counters feature instruments proxy-stub, capture, route,
target-surface, value-contract, handler/continuation entry, return-check,
and mapped-refinement exact/fallback counts. These are attempted phase
entries; some are nested and they are not additive timings. Counter
collection is VM-local and compiled out in normal builds. Package-run
diagnostics can reset the interception counters after Universe bootstrap
and emit one JSON report with completion status on stderr.

The fresh Universe in this isolated snapshot remains blocked by the
previously recorded UnknownType(InferenceBlocked) failure. This slice
does not claim a post-optimization speedup, a measured application-level
identity-hit rate, or end-to-end execution of the new typed lowering
helper. The preserved profile is a pre-change baseline; a fresh matched
debug driver/artifact pair is required for comparison. Do not compare
counter-enabled wall-clock timing to uninstrumented timings.

## Reproduce baseline attribution

From resources/evaluation:

```sh
../python/aegis/.venv/bin/python profile_native.py --output evidence/profile-02
../python/aegis/.venv/bin/python attribute_samples.py evidence/profile-02
```

## Follow-up gate

After reconciling the upstream Universe fix, build and qualify normal
debug artifacts in the isolated tree. Profile and benchmark the resulting
driver with the same workloads, input counts and toolchain fingerprints.
For independent counter diagnostics, use a separately preserved
runtime-counters debug driver and compatible artifacts:
```sh
cargo build -p telos-cli --bin telos --features runtime-counters -j 2
TELOS_INTERCEPTION_COUNTERS=1 target/debug/telos run --universe PATH/TO/universe.telosc PATH/TO/aegis.telosc
```
Record mapped_refinement_identity_hits + mapped_refinement_relation_fallbacks
against mapped_refinement_checks. Verify the exact expected effects and
selected-arm rejection controls before interpreting counters.
If unequal results dominate, investigate query-local parameter interning
and immutable metadata hierarchy reuse with explicit authority boundaries.
Do not change that general path based solely on this preserved debug profile.

Validation: counter-enabled CLI type checking passed (22.94 seconds; counter-cli-check.log). Attribution parser controls passed 3/3 (attribution-tests.log).
