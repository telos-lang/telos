# Compiler optimization handoff

Continue on `perf/compiler-optimization` at `2419e4ca65` with local changes.
Read the [checkpoint](CHECKPOINT.md) for all 28 acceptance gates. Use plans
18, 01 and 02 in the sibling const-data checkout as read-only inputs.
The [walkthrough](compiler-optimization-walkthrough.md) describes earlier
failures, their causes and the limits of the evidence.

The [second release](release-2026-12-12/README.md) predates the Archon
continuation. Its preserved local copy is
`/tmp/telos-opt-fd508521.JN9gaN/archon`. Check its digest against
`final-binary.sha256` before comparing. Keep new runs in fresh directories.

The [current release matrix](release-2026-12-12/retained-13/review.txt)
covers binary `47bec8feb55e` at
`~/telos-perf-targets/compiler-optimization-release/release/archon`.
The [comparison](release-2026-12-12/retained-13/compare.txt) verified
all 82 command outcomes and output inventories. The three workloads with
reference failures still fail. See the [release record](release-2026-12-12/README.md)
for the test boundaries and the seven Ecom and Measure timings.
The earlier third executable is at
`/tmp/telos-opt-fd508521.JN9gaN/archon-8eb8`. The [fourth build inputs](release-2026-12-12/retained-13/inputs.txt)
predate two rustfmt changes shown in the [reverse diff](release-2026-12-12/retained-13/cli-source.patch).

## Active work

Start at `archon/src/build/retained.rs` and
`telos-core/src/toolchain/execute/retained.rs`. The first binds a
`StandaloneCheck` to a borrowed `ResidentToolchain` and explicit project.
The second pairs each validated dependency plan with the manifest and
bytes of the admitted closure. Plans, state and module revisions live only
in the owner. Builder::build_libraries_recording also drives ordinary builds.

Keep the CLI on its ordinary path. The current owner pins the full Universe
input and reopens it twice per request. Root discovery still parses on both
stability passes. Measure those reads before replacing them. The
transitive test exercises both successful and failed revisions, recovery
in another module, output repair, alias changes, a corrupt object,
symlink fallback, owner restart and the build-backed path.

The [latest stability test](debug-2026-12-12/continuation/standalone-stability.txt)
also races a publisher after the leaf scan, cancels the first scan and
reverts an invalid edit during the second scan. A same-size overwrite
preserving the file timestamp and inode changed the selected generation.
The receipt test uses a private directory and changes receipt presence
without changing the admitted artifact.

## Next discriminator

Reproduce the [retained Ecom experiment](debug-2026-12-12/continuation/README.md)
with the debug target and pinned artifact. The real fixture is opt-in.

```sh
cargo test --offline -p archon --test vertical --features perf-observability -- \
  standalone_check_ --include-ignored --nocapture --test-threads=1
```

Start with the [provider breakdown](debug-2026-12-12/continuation/retained-providers.txt).
Inspect the first stale dependency and the producer version for the
250 distinct edit keys. Compare with the 22 distinct revert keys before
changing scheduling. A call in another module can have a real dependency.
Keep the test for the independent sibling as a separate gate. The session
now validates retained local EnumRequirements before publishing their
bodyless callable rows. Leave generated getters with their structural
owner and dependency edges intact.

Measure both source scans and the full mutable Universe comparisons.
Exercise cancellation inside admission, discovery and semantic work,
then compare full cold products, denied reads and diagnostics for more
edits. The current token polls between dependency scans and during
retained semantic work. Ordinary freezes and lock waits can still finish.
Defer worker IPC and standalone parallel publication.

## Release timing boundary

The [release example](release-2026-12-12/README.md) uses
`archon/examples/retained_check.rs` and two independent sessions with
reversed route order. See the [paired differences](release-2026-12-12/retained-13/in-process/review.txt)
and the [isolated file comparison](release-2026-12-12/retained-13/in-process/read-floor.txt).
The Ecom owner paid more on the first request. Separate first edit from
later edits on both packages. The median later edits still took 695 ms
and 624 ms. Keep these results separate from CLI wall times and any
future worker measurements. The CLI and example have distinct digests.
