# Reproducible verification and evidence protocol

## Pin and isolate

Record date, OS/CPU/RAM, branch/HEAD, dirty patch and untracked source manifest hashes, Cargo.lock, Rust version, build profile/features, compiler producer/schema fingerprints, Universe artifact hash, package manifest/dependency closure, cache state and exact test registrations. HEAD alone is not enough for this shared worktree. Use isolated target directory and Toolchain.toml/Universe; never overwrite the shared artifact for a measurement. Do not stash or reset concurrent work. Preserve source-denied fixtures separately.

Existing scratch path from stabilization can aid diagnosis but is not a permanent baseline. Create fresh isolated workspace and verify toolchain points at current release executable and compatible Universe. Confirm actual CLI options via --help. Historical toolchain paths are not assumed valid.

## Commands (adapt to validated isolated paths)

```sh
# From worktree root; release toolchain built/configured in scratch.
cargo build --release -p archon
# Feature wiring: inspect Cargo manifests before enabling observability.
# Verify bin/toolchain schema and artifact fingerprints.
"$ARCHON" check --toolchain "$TOOLCHAIN" --manifest-path packages/telos-parser/Archon.toml --target-dir "$RUN/parser" --offline
"$ARCHON" test --toolchain "$TOOLCHAIN" --manifest-path packages/telos-parser/Archon.toml --target-dir "$RUN/parser" --test runtime --lane runtime --offline
"$ARCHON" test --toolchain "$TOOLCHAIN" --manifest-path packages/http/Archon.toml --target-dir "$RUN/http" --test runtime --lane runtime --offline
"$ARCHON" check --toolchain "$TOOLCHAIN" --manifest-path examples/ecom/Archon.toml --target-dir "$RUN/ecom" --offline
"$ARCHON" test --toolchain "$TOOLCHAIN" --manifest-path examples/ecom/Archon.toml --target-dir "$RUN/ecom" --lib --lane runtime --offline
```

Ecom lib test invocation is a candidate; confirm actual registration and exit/report counts. Use a real consumer with assertions if no suite is registered. Record exact consumer source. Run comparable package builds using prebuilt compatible Universe; measure its creation separately. For cold builds use new package target directory; warm use same artifact cache; retained-session incremental tests need in-process semantic harness, not merely launching CLI twice.

## Controlled workloads

| Fixture | Primary counters |
|---|---|
| Non-generic direct call, List<Int>.append, generic method, inherited generic method | calls, scans, hierarchy builds, recipe/specialization misses and environment nodes |
| Trait/conditional/default/callable-ref invocation | proof/candidate/route counts, witness cache hit/miss, world identity |
| Repeated subtype, TypeForm algebra, TestOf, explicit reflection | adapter imports, relation work, membership plans, descriptor allocations |
| 32/128/512 finite enum and nested GADT/guard cases | analysis steps, decomposition, proof, query count |
| Unrelated metadata install and source-denied consumer | cold install phase, warm call work, relocation correctness |
| Novel type construction, repeated failed transaction, discarded descriptors | live/allocated nodes/bytes, cache cardinality, rollback, GC |
| Repeated no-change compile/private edit/public edit | query invalidation/reuse, store forks, convergence, retained generations |

Fixtures must verify actual guest computations (e.g. checksum/output or assertion), ensure work is not optimized away, and hold guest input fixed for metadata scaling. For timing, no diagnostic trace in normal release measurement; run instrumented release separately. Warm up; at least 5 independent successful trials for timing gates, report median and range; for exceptionally long cold trials at least 3, with disclosure. Control parallel build/profiling, system load, CPU/thermal conditions. Record failed/censored runs with elapsed bound and reason, not as samples of completion.

## Resource accounting

Report wall/user/system time, peak RSS (macOS /usr/bin/time -l or verified equivalent), allocation count/bytes, current/peak live guest heap, base metadata, overlay, environment/witness storage, cache occupancy, snapshots, native scratch, retained bytes after GC or explicit teardown. Sampling shows attribution, not exact allocation totals. Instrument counters behind existing observability feature and measure observer overhead. Distinguish gauge, cumulative counter, distribution and duration. Include metadata scans and hierarchy builds per phase, pre/post warmup.

Use existing telos-core/examples/perf_observability_profile.rs, perf_universe_characterization.rs, perf_audit_p7.rs and telos-observability where appropriate; inspect current harness contracts before use. Preserve raw samples and reports with source fingerprints; no fabricated baseline numbers.

## Evidence and log workflow

Store command, stdout/stderr, exit status, test count, timing data, configuration and profile path together under evidence. Note modifications and independent concurrent changes. Compare same source fixture/artifact policy before and after, explain necessary differences. Run targeted correctness, source-denied and relevant resource tests before marking structural/measured improvement. Write separate descriptive achievement log using umbrella template and link task/status. Failed probes stay in evidence; do not hide them.
