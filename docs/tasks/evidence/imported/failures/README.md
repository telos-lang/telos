# Test failure ledger

This folder records failing tests in the Telos workspace: what failed, where, what it was traced to, what has been ruled out, and what is still open. Read it before re-running a suite, and update it whenever a failure's state changes.

## Layout

| Path | Contents |
|---|---|
| `README.md` | This index, status legend, conventions. |
| `YYYY-MM-DD-<suite>-<slug>.md` | One run of one suite. Lists every failing test, groups them, and records baseline status. |
| `YYYY-MM-DD-<suite>-<slug>-panics.md` | Appendix to a run file. Full panic text for each failure. |
| `YYYY-MM-DD-<suite>-baseline-partial.md` | A baseline comparison run (at an older commit). Records attempts, results, and how to finish. |
| `issues/F-NNN-<slug>.md` | One issue, with symptom, cause, evidence, next step. |

An issue (`F-NNN`) can span several runs. A run file links to every issue it touches.

## Status legend

| Status | Meaning |
|---|---|
| open | Known and not fixed. Cause not confirmed. |
| investigating | Cause partly traced. Evidence recorded in the issue file. |
| pre-existing | Also fails at a baseline commit before the change under test. The baseline is named. |
| unreached | Listed as failing in the current tree, but the baseline run stopped before reaching it. Status unknown. |
| decision | Blocked on a design choice, not on investigation. The options are in the issue file. |
| resolved | Fixed by a named commit, with a passing regression test. |

Mark a failure **resolved** only with the fixing commit and a passing test. Mark it **pre-existing** only after the same command fails at the baseline commit, and name that commit.

## Environment

- Host: macOS (Darwin 25.5.0), arm64, 8 logical cores.
- Toolchain: `nightly-2026-07-10` (as used by the logged cargo runs).
- Profile: debug (`cargo test` default).
- CPU: run with `-j 4` and `--test-threads=4` (requested by the user during this session). Default parallelism pegged the CPU and made runs very slow.

## Index

| ID | Issue | Status | Detail |
|---|---|---|---|
| F-001 | `archon check packages/universe` fails with about 150 errors | decision (Option A chosen) | [issues/F-001-universe-root-check.md](issues/F-001-universe-root-check.md) |
| F-002 | Stack overflow aborts the semantic test binary | open | [issues/F-002-algebraic-stack-overflow.md](issues/F-002-algebraic-stack-overflow.md) |
| F-003 | 50 semantic test failures in the full run | open; 34 pre-existing, 16 unreached | [2026-10-26-semantic-full-run.md](2026-10-26-semantic-full-run.md) |
| F-004 | `archon doc --dependencies` fails: telos-docs prerender 404 | resolved (`91e775b3e`, `7e8c6b02b`) | [issues/F-004-archon-doc-prerender-404.md](issues/F-004-archon-doc-prerender-404.md) |
| F-005 | Ordinary `***:` misuse reports an internal failure, not a diagnostic | resolved (`e99a1d89c`) | [issues/F-005-ordinary-remainder-diagnostic.md](issues/F-005-ordinary-remainder-diagnostic.md) |
| F-006 | Duplicate `AnnotationUnsupported` and a cascade `TypeMismatch` | open, minor | [issues/F-006-duplicate-annotation-diagnostic.md](issues/F-006-duplicate-annotation-diagnostic.md) |
| F-007 | telos-core tests rewrite the committed `artifacts/universe.telosc` | resolved (`352e7e8dd`, option A) | [issues/F-007-universe-artifact-rebuilt.md](issues/F-007-universe-artifact-rebuilt.md) |
| F-008 | Dispatch tests write to bare `_val` fields the checker treats as immutable | investigating | [issues/F-008-stale-field-mutation-tests.md](issues/F-008-stale-field-mutation-tests.md) |
| F-009 | Two AST parser snapshots lack the `"module"` expected token | open; likely pre-existing | [issues/F-009-ast-snapshot-module-token.md](issues/F-009-ast-snapshot-module-token.md) |
| G-1 | 6 `telos-compiler-artifact` test failures (metadata, semantic-world rows) | open, unattributed | [2026-11-20-gate-partial-run.md](2026-11-20-gate-partial-run.md) |
| G-2 | 82 `telos-semantic` failures seen before the run was stopped (F-003 set has grown or drifted) | open, unattributed | [2026-11-20-gate-partial-run.md](2026-11-20-gate-partial-run.md) |
| G-3 | `archon` lockfile unit test, three doc-build tests (no `node_modules`), toolchain-selection vertical test | open, unattributed | [2026-11-20-gate-partial-run.md](2026-11-20-gate-partial-run.md) |
| G-4 | `floor_census_matches_installed_bindings` drift | open, unattributed | [2026-11-20-gate-partial-run.md](2026-11-20-gate-partial-run.md) |
| G-5 | `cargo doc -D warnings` fails for `archon` and `telos-core` | open | [2026-11-20-gate-partial-run.md](2026-11-20-gate-partial-run.md) |
| G-6 | weave stress case times out in debug | open | [2026-11-20-gate-partial-run.md](2026-11-20-gate-partial-run.md) |

## Runs

| File | Suite | Result | Baseline |
|---|---|---|---|
| [2026-10-26-semantic-full-run.md](2026-10-26-semantic-full-run.md) | `telos-semantic --test semantic`, `--skip` the F-002 test | 2278 passed, 50 failed, 23 ignored | partial: 34 pre-existing, 16 unreached |
| [2026-10-26-semantic-full-run-panics.md](2026-10-26-semantic-full-run-panics.md) | Appendix: full panic text for the 50 | | |
| [2026-10-26-semantic-baseline-partial.md](2026-10-26-semantic-baseline-partial.md) | Baseline at `cb6f3bf6b`, same command | stopped early at 1985 of 2351 tests | |
| [2026-10-31-telos-partial-run-s01-member-const.md](2026-10-31-telos-partial-run-s01-member-const.md) | `telos-ast`, `telos-semantic module_functions`, `telos-core` lib / `canonical_bootstrap_stack` / `cli_smoke` / `core`, on `d70b637c8` plus the S01 change | telos-ast 350 pass, 2 fail; semantic module_functions 6 pass; telos-core lib 315 pass, 3 fail; `core` stopped at 318 pass, 93 fail | none run; all unreached |

## Groups for F-003

The 50 failures of the full run fall into seven groups by symptom (see the run file). The groups are a triage aid. They are not root-cause claims, and every hypothesis in them is unverified.

| Group | Theme | Count |
|---|---|---|
| G1 | Canonical Universe baseline | 7 |
| G2 | Evidence status and causal invalidity | 12 |
| G3 | Diagnostics missing or unexpected | 10 |
| G4 | Loop and flow binding state | 4 |
| G5 | Static Pack, sequence and pattern values | 5 |
| G6 | Trait defaults, conformance and invalidation | 4 |
| G7 | Import identity and workspace indexing | 8 |

## Adding an entry

1. Decide whether the failure belongs to an existing issue. If so, add evidence to that issue file.
2. Otherwise, create `issues/F-NNN-<slug>.md` with the next number. Use the template at the bottom of this file.
3. Add a row to the index above.
4. For a run, create `YYYY-MM-DD-<suite>-<slug>.md` and link it from the Runs table.
5. Record every command with its full test path. Short names match nothing under `--exact`.

## Template for a new issue

````markdown
# F-NNN: one-line title

**Status:** open | investigating | pre-existing | decision | resolved.
**Index:** README (historical path: `../README.md`; unavailable in this checkout).

## Symptom
The first panic or error line, verbatim, in a code block.

## Reproduction
The exact command, with the full test path.

## Known
Facts, each with the log or command that shows it.

## Ruled out
What was checked and found not to be the cause.

## Next steps
The next action, then the one after it.
````
