# IASR baseline protocol

## Preconditions

Do not measure until:
- the compiler/runtime binary is provenance-verified and contains the intended instrumentation;
- Universe artifact/state is compatible with that binary without an implicit refresh;
- the worktree revision and relevant dirty diff are recorded;
- E003's nested-offset defect is either repaired under authorization or nested-direct-constructor cases are excluded/identified as known-bad;
- runtime-counters and timing builds are treated separately.

The aborted E003 probe demonstrated why the Universe check is mandatory: a newly built runtime attempted to refresh shared artifacts/universe.telosc because producer fingerprints differed.

## Build lanes

Use at least two builds:
- attribution build: runtime-counters (and any IASR diagnostic reporting), no wall-clock performance claim;
- timing build: production-equivalent release configuration with counters/reporting disabled.

If perf-observability is enabled for compiler timing, record that feature explicitly and compare only like-for-like runs.

For every binary record path, SHA-256, profile, features and build revision. Verify source inclusion rather than assuming a filename denotes the latest build.

## Runtime procedure

For each microbenchmark:
1. verify semantic output against ProductOptimizationMode::Disabled or a canonical equivalent;
2. warm up according to the direct benchmark harness or a fixed documented protocol;
3. reset attribution counters after warmup;
4. execute a fixed iteration count or stable benchmark window;
5. retain raw counter output;
6. separately run timing samples with counters disabled;
7. report median and distribution, not one sample.

For allocation-sensitive tests, record Data allocations, total estimated heap bytes, GC collections and descriptor counts. Force-GC correctness probes are separate from throughput timing.

## Optimization comparison

Prefer same-source A/B where only ProductOptimizationMode changes. If a later optimization requires different code generation or binary, hash both binaries and record the exact diff/commit.

Structural acceptance comes before speed:
- expected allocations removed;
- projections/materializations removed;
- semantics identical;
- no new root/lifetime failure.

Then measure speed and compiler cost. A structural failure cannot be rescued by a noisy timing win.

## Compiler cost

Measure planner/lowering duration and memory against the same package set with IASR reporting disabled/enabled and optimization disabled/enabled as relevant. Ensure diagnostic instrumentation itself can be compiled out or disabled at negligible cost.

## Evidence record

Every result must include:
- date/time and host;
- git revision + dirty status;
- binary SHA-256;
- Universe fingerprint/artifact hash;
- feature flags;
- source/workload revision and parameters;
- optimization mode;
- warmup and measured iterations;
- raw output location;
- semantic result;
- limitations.

No cross-language comparison until Telos's own structural baseline is stable.

## Provenance-safe source-built Universe lane

For isolated research probes that compile inline source and do not need a persisted Universe artifact, leave TELOS_UNIVERSE_ARTIFACT unset/empty.

The live universe_artifact_store contract states that unset/empty means no disk artifact authority: bootstrap/compilation use the in-process source-built canonical Universe. This avoids stale-artifact refresh and cannot overwrite the shared artifacts/universe.telosc through configured-artifact resolution.

Use this lane only when:
- a compatible prebuilt runtime/test executable already exists, or the cost/storage of building one is explicitly accepted;
- the probe records that source-built Universe mode was used;
- no claim depends on persisted-artifact/source-free behavior.

For artifact-backed qualification, use a provenance-compatible immutable Universe artifact and strict mode so stale authority fails instead of regenerating.

E003/E009 currently remain unrun because no reusable compatible target is present; do not recreate a multi-gigabyte isolated target solely to close these source-confirmed discriminators without an explicit measurement need.
