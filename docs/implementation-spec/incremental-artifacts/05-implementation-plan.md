# 05 — Implementation plan

Eight slices. Order is by value per unit of risk for the language-development
loop; dependencies are explicit. Each slice ends at a green, committable gate.
S1 and S2 are independent and can run in parallel.

```text
S0 census ──┬──> S1 live source ─────────────────────────────┐
            └──> S2 state + producer fp ──> S3 universe loop ─┼──> S4 semantic warm start ──> S5 executable reuse ──> S6 packages ──> S7 CI + hardening
```

## S0 — Census and baseline (read-only plus measurement)

Deliverable: `docs/implementation/ARTF002-incremental-artifacts/S0-census.md`.

1. Per-phase cost of a cold Universe build: native index + contracts,
   interfaces/imports, link, `canonical_universe_semantic_baseline`,
   `session.update`, `validate_publication`, `freeze`, lowering, export,
   encode, validate. Wall time and peak allocation via existing
   `image_span` / `telos-observability`. Idle machine only (`uptime` check
   first).
2. Cost of the edit-test loop today: Rust rebuild after a one-line Universe
   edit (`cargo build -p phalcom-core --tests` timing) versus Universe
   regeneration.
3. Cost of reconstructing the Universe query image and semantic world from
   `artifacts/universe.telosc` (`QueryReconstructionCensus`).
4. Query counts per `QueryKind` in the Universe, split persisted vs
   `Unsupported`.
5. Export rootedness: does any section enumerate the whole type store or
   product table rather than walking from roots?
6. Lowering read set: what `ProgramCompiler` reads from modules other than
   the one it lowers (layouts, selectors, statics, inlining).
7. Producer closure: workspace crates linked by the artifact producer.

Gate: every [O] item in 01 answered with numbers or a cited symbol; D2, D7
reopen conditions evaluated.

## S1 — Live Universe source

Depends on: S0 item 2 (to confirm value; implementation can start in
parallel).

- `phalcom-modules/build.rs` live mode; `UniverseSourceProvider` `Live`
  source; run-time discovery.
- `universe_source_digest` (rename with alias).
- `.cargo/config.toml`: `PHALCOM_UNIVERSE_SOURCE = "live"`; CI scripts export
  `embedded`.
- Version string reports mode; toolchain publication check refuses `live`.

Gate: LS-01…LS-04; full `scripts/test.sh workspace` green in both modes.

## S2 — Package state directory and producer fingerprints

Depends on: S0 item 7.

- `telos-producer-fingerprint` crate; closure test (PF-01…PF-04).
- `phalcom-core/src/incremental/{state,manifest}.rs`: layout, `SCHEMA`,
  lock, staging cleanup, generation publish, current pointer, projection,
  GC (N = 2), `SourceStatIndex`.
- Engine skeleton with dispositions `Unchanged` and `Cold` only (everything
  that is not fresh builds cold through the existing path).
- `.gitignore`: `.telos/`.

Gate: IC-01, IC-11, IC-16…IC-19 green on fixtures.

## S3 — Universe development loop on the engine

Depends on: S2.

- `regenerate_universe_artifact` delegates to the engine (D10); lock moves to
  `packages/universe/.telos/lock`; consumer freshness adds the producer check.
- `telos universe ensure|build --fresh|--explain`; `phalcom artifact universe`
  becomes an alias.
- `scripts/test.sh` / `scripts/verify.sh` preflight `ensure`.
- First-generation adoption (D9).

Gate: UIC-01, UIC-06, UIC-07, UIC-08. After this slice, compiler edits no
longer leave tests running against a stale Universe, and unchanged reruns
never compile.

## S4 — Semantic warm start

Depends on: S0 items 3–5, S3.

- `SemanticWorkspaceSession::resume(PriorGeneration)`; seeding of the
  mutable lane; `purge_module` for deletions.
- Export made reachability-rooted where S0 found it is not.
- Dispositions `Incremental`, `Relowered`, `Reassembled`.
- Re-lowering from a reconstructed semantic world (for `Relowered`): confirm
  `ProgramCompiler` accepts the reconstructed snapshot plus re-parsed sources;
  bridge if it requires source-built-only state.

Gate: IC-02…IC-06, IC-08, IC-12, IC-13, IC-15; UIC-02…UIC-05.

## S5 — Executable module products

Depends on: S0 item 6, S4. Skip or defer if S0 shows lowering is a small share
of an incremental rebuild after S4 (then `Incremental` re-lowers everything,
which is correct).

- Cold path restructured: lower per module into `ModuleExecutableProduct`,
  then assemble (governing rule).
- `LoweringReadRecorder`; reuse key; `objects/` storage.

Gate: IC-03 (only one executable module rebuilt), IC-07, IC-14; UIC-02 with
executable counts.

## S6 — Package artifacts through Archon

Depends on: S4 (S5 optional).

- `telos compile --state`; Archon passes `<package>/.telos`; outputs move from
  `target/archon` to `<package>/.telos/build/<profile>/`.
- Dependency edges by interface digest where proven, artifact digest
  otherwise.
- `archon clean` per the amended spec.

Gate: IC-09, IC-10; existing package acceptance (`slotmap`, `parse`) green.

## S7 — CI lanes and hardening

- Reproducibility lane replaces `committed_universe_artifact_is_current` in
  the ordinary lane.
- Equivalence lane.
- `--explain` rendering; `telos state stats|clean` (package-local).
- Measurements recorded in `SCOREBOARD.md`.

Gate: CI policy table of the spec in force.

## Expected effect on the language-development loop

Qualitative until S0 measures; recorded here so S0 can confirm or refute it.

| Developer action | Today | After S1–S3 | After S4–S5 |
|---|---|---|---|
| edit Universe body, run tests | Rust rebuild of many crates + full Universe build | no Rust rebuild; full Universe build once (preflight) | no Rust rebuild; incremental Universe build |
| edit compiler backend / VM, run tests | Rust rebuild; tests silently use stale Universe | Rust rebuild; full Universe build (correct) | Rust rebuild; `Relowered` |
| edit semantic crate, run tests | Rust rebuild; stale Universe | Rust rebuild; full Universe build (correct) | same (semantic family is coarse) |
| rerun tests, no edit | load only | load only | load only |
