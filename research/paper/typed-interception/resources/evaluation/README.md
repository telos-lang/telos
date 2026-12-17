# Matched evaluation pilot

This is infrastructure, not publication-quality performance evidence.
B05 compares two receiver calls plus Pair construction directly with exactly
the same work through the typed replication decorator. Both modes reuse two
alternating requests, create identical worker identities and count calls.
Checksum = 16*n + 2*floor(n/2). Every sample validates both call counts and
checksum after timing. Construction and validation are outside the loop.
The timed loop includes branching, result observation and worker effects.

`benchmark.py` records raw per-process, per-round samples, build time,
process wall time (not the runtime metric), tool versions, input hashes,
failure logs and median/min/max. The harness rejects input drift, invalid
sample count and invalid results; failed language lanes are excluded from
summaries and cause a nonzero exit. The mode order alternates in-process
and language order alternates across processes. Three warmup rounds run
per process. No overhead estimate should compare different work counts.

Run from resources/evaluation with the isolated Python environment:

```sh
export JAVA_HOME=$(/usr/libexec/java_home -v 17)
../python/aegis/.venv/bin/python benchmark.py --languages java python \
  --output evidence/pilot-jp
```

Use `--languages java python telos` only with a compatible compiler/artifact
pair (explicit `--compiler` and `--universe`). A fresh output directory is
required. The Telos lane uses the real modular Aegis worker and decorator,
not a Python simulation. If semantic checking or artifact admission fails,
the harness retains the failure instead of fabricating timing data.

Pilot limitations: no dedicated host isolation, allocation instrumentation,
JIT stabilization study, CPU pinning, energy measurement, confidence interval,
or optimized Telos build. Java may optimize allocations differently from
Python or Telos; cross-language wall-clock results are descriptive only.
For future qualification, extend the same contract to B01–B15, keep native
and manually typed paths separate, and use independent process-level
summaries and randomized/block-balanced order on an idle host.

## Completed isolated pilot

See evidence/pilot-04/results.json for the successful run: 36 samples,
three languages, two modes, two processes, three measurement rounds per
process, 2,000 operations per round. Zero failed lanes or changed inputs.
Earlier pilot attempts are retained separately. Native typed lowering and
nominal mapping are not represented by this pilot; the Telos mode is the
explicit typed decorator. See methodology.md and implementation-audit.md.

## Mediated B05 pilot

Run the extended pilot with:

```sh
export JAVA_HOME=$(/usr/libexec/java_home -v 17)
../python/aegis/.venv/bin/python benchmark.py --variant mediated \
  --languages java python telos --iterations 100 --warmup 30 \
  --rounds 3 --processes 2 --output evidence/mediated-pilot-02
```

The third mode is deliberately named separately in each language:
checked-reflective, checked-dynamic, and native-transform. It measures
validated reflective mediation, validated dynamic mediation, and actual
VM-generated Telos result transformation respectively, not identical
mechanisms. All modes observe identical outputs and worker effects.
The preserved-toolchain pilot has 54 validated samples with no input drift.
See evidence/mediated-pilot-01/results.json. The debug Telos native median
is about 55 times its direct-pair median; do not extrapolate this to release
or claim an implementation bottleneck without instrumentation. Setup is
excluded; every mode constructs the same three candidate services before
timing. The shared-host, short-loop pilot is not a publication result.

## Steady-state native profiling

See `evidence/profile-01/README.md` for the preserved-driver sampling methodology, exact attribution, scoped mapped-result refinement optimization, runtime-counter diagnostic and qualification boundary. Run `profile_native.py` and `attribute_samples.py` to reproduce. The counter-enabled kernel regression passed 10/10, parser controls passed 3/3, and `cargo check -p telos-cli --features runtime-counters -j 2` passed. The updated driver/artifact benchmark is pending canonical Universe admission.

## P2 immutable relation parameter prefix

See `evidence/parameter-prefix-01/README.md` and `results.json`. The normal-debug scaling pilot and 18 focused regressions passed. The prefix is used only by the nonidentical mapped-capture refinement path; live hierarchy construction remains unchanged.

## P3 ordered hierarchy prefix

See `evidence/hierarchy-prefix-01/README.md` and `results.json`. The ordered metadata hierarchy retains original first-available parent and first-convertible-template semantics, reads live edges on demand, and passes 20 normal and 3 counter-enabled regressions. The P2 versus P3 synthetic warm-query pilot is qualified; integrated Aegis measurements remain outstanding.
