# 04 — Verification

The recomputation frontier is part of the contract. Every incremental test
asserts (a) byte equality with a cold build of the same tree and (b) exact
counts or key sets from `BuildReport`. No test asserts wall-clock time.

## Fixtures

Small packages, not the Universe, carry most cases:

```text
telos-core/tests/fixtures/incremental/
├── lib_a/      types, a trait, a class with fields, two callables
├── lib_b/      imports lib_a types only
└── app/        imports lib_b; calls into lib_a through lib_b
```

Harness (`incremental_case(edit)`):

1. cold-build all into temp state dirs; keep reports;
2. apply `edit` (a scripted text transformation);
3. incremental build; keep report;
4. cold-build the edited tree into fresh state dirs;
5. assert artifact bytes equal; assert the report's recomputed key set equals
   the expected set; run `app` and compare output.

Fixture tests run in the ordinary lane; each case is seconds, not minutes.

## Engine cases

| ID | Edit / condition | Expected |
|---|---|---|
| IC-01 | none | `Unchanged`; zero recomputed; no write (mtime and inode of projection unchanged) |
| History restore | A → B → A with retained exact generation | `Restored`; original generation and artifact; no provider work; independent admission; atomic pointer/projection |
| History fallback | A → B → A with missing, corrupt, evicted, incompatible or rejected A | Current warm prior still available; successful ordinary rebuild or safe cold fallback |
| History crash recovery | Inject before/after restore commit point | Previous current/projection before commit; current restored and projection recoverable after commit |
| History-independent parity | Evict exact A manifest before A → B → A reconstruction | Recomputed output equals independent cold bytes; historical hit must not conceal incremental serialization divergence |
| IC-02 | comment-only in `lib_a` | `Incremental`; ParsedModule recomputed; every downstream product revalidated, none recomputed |
| IC-03 | body-only edit of one `lib_a` callable | its CallableBody + its executable module rebuilt; `lib_b`/`app` semantic products reused |
| IC-04 | public signature edit in `lib_a` | signature and consumers in `lib_b`/`app` recomputed |
| IC-05 | delete a declaration / delete a module | retired keys absent from artifact; bytes equal cold |
| IC-06 | trait requirement edit | conformance, witness, dispatch products rebuilt |
| IC-07 | field added to class | layout consumers' executable modules rebuilt, incl. foreign modules reading the layout |
| IC-08 | edit unrelated module | other modules' products reused |
| IC-09 | dependency rebuilt, interface unchanged | consumer semantic products reused (S6) |
| IC-10 | dependency interface changed | affected consumer products rebuilt (S6) |
| IC-11 | `semantic` producer fingerprint changed (test override) | `Cold(producer:semantic)` |
| IC-12 | `lowering` fingerprint changed | `Relowered`; zero semantic recomputation |
| IC-13 | `container` fingerprint changed | `Reassembled` |
| IC-14 | corrupt `objects/` entry | miss counted; product rebuilt; bytes equal cold |
| IC-15 | corrupt previous `.telosc` in generation | `Cold(warm-start-rejected:…)`; build succeeds |
| IC-16 | crash injected before commit point (each step 6–10) | previous generation current; projection unchanged; staging cleaned on next open |
| IC-17 | crash after commit point, before projection | next run re-projects; no compile |
| IC-18 | two builders race on one package | one compiles, other observes `Unchanged`; one generation |
| IC-19 | `SCHEMA` bumped | `Cold(schema)`; old state discarded |
| IC-20 | rename a source file without content change | stat index rehashes; `Incremental` with module identity change handled per module-path rules |

Crash injection uses a test-only failpoint enum in `engine.rs`, compiled only
under `cfg(test)`.

## Universe cases (bounded lane)

These touch the real Universe and run in a dedicated lane
(`scripts/test.sh incremental-universe`), not on every `cargo test`.

| ID | Case | Expected |
|---|---|---|
| UIC-01 | `ensure` twice, no edit | second is `Unchanged` |
| UIC-02 | one body edit in one Universe module | `Incremental`; recomputed keys ⊆ that module's dependents; bytes equal `build --fresh` |
| UIC-03 | public interface edit | downstream modules' products recomputed; bytes equal cold |
| UIC-04 | lowering-only producer change | `Relowered`; bytes equal cold |
| UIC-05 | source-denied load of the result | `TELOS_DENY_SOURCE_BOOTSTRAP=1` VM bootstrap succeeds |
| UIC-06 | 16 concurrent consumer processes on a stale artifact, non-strict | exactly one build; all load one generation |
| UIC-07 | failed update (introduce a type error) | no publication; previous artifact loads |
| UIC-08 | strict consumer on stale artifact | fails with the `ensure` command in the message |

## Live source mode (S1)

| ID | Case | Expected |
|---|---|---|
| LS-01 | edit a Universe `.telos` body, `cargo build -v` | every workspace crate `Fresh` |
| LS-02 | add a Universe module | discovered at run time; artifact refreshed by `ensure` |
| LS-03 | `embedded` vs `live` binaries, same tree | identical `universe_source_digest`; identical `ensure` bytes |
| LS-04 | toolchain publication with a `live` binary | refused |

## Producer fingerprint (S2)

| ID | Case | Expected |
|---|---|---|
| PF-01 | closure check | every workspace crate in the producer closure is assigned |
| PF-02 | edit a test-only file in `telos-semantic` | no family changes |
| PF-03 | edit `telos-core/src/compiler/*` | only `lowering` changes |
| PF-04 | build twice from clean | identical `PRODUCER` constants (determinism, no paths) |

## Reproducibility and CI

- Reproducibility lane (CI, bounded): `build --fresh` from an empty state into
  a temp path; bytes equal the committed `artifacts/universe.telosc`. Replaces
  `committed_universe_artifact_is_current` in the ordinary lane.
- Ordinary CI lane: `TELOS_UNIVERSE_SOURCE=embedded`, strict.
- Equivalence lane: fixture cases above plus UIC-02/03/04.

## What these tests do not cover

- Equivalence for edits outside the scripted set. Mitigation: a randomized
  edit job (pick a module, apply a body-preserving or body-changing mutation
  from a small grammar, compare to cold) may be added later as a fuzz target.
- Performance. S0 and S7 measure on an idle machine; numbers go to
  `docs/perf/history/vm-optimization/SCOREBOARD.md`, never into assertions.
