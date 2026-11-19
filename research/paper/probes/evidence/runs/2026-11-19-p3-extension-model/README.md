# 2026-11-19 P3 extension model run: post-ratification standalone controls

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | semantic/model, bounded standalone extension controls |
| source revision | `5a92a86a00a9b817183185adb49b934b604568df` on branch `next` |
| execution environment | Python 3.13.5, stdlib `unittest`, sequential |
| acquired | 2026-11-19T08:59:09Z to 2026-11-19T09:02:13Z |
| status | **CHECKED_MODEL (bounded extension subset)** |
| tests | 37 |
| failures | 0 |
| errors | 0 |
| skipped | 0 |

## Scope

This run checked five post-ratification standalone model families:

- symbolic generic-family mapping/instantiation coherence;
- explicit-forward confused-deputy authority separation;
- typed `LowerArguments` pack topology/type preservation;
- evidence-role separation between CallSite, proven Call, ArmOf, Intercepted and mapped provenance;
- portable proxy semantic-recipe round-trip, including transformation maps, mapped provenance, exact rest selectors/fixed `G`, and rejection of process-local runtime identities.

The source and test files were reconstructed into the isolated Python sandbox from their exact `next` contents. Before execution, every local file's Git blob SHA-1 was recomputed and compared with the GitHub blob SHA. All ten executed files matched byte-for-byte. SHA-256 identities are in `source-manifest.txt`.

## Observed result

```text
.....................................
----------------------------------------------------------------------
Ran 37 tests in 0.053s

OK

tests=37 failures=0 errors=0 skipped=0
```

The controls include deliberate mutants for mapped-side generic re-inference, target-only forwarding authority, rest-lane reordering, label erasure, evidence-role collapse, and persistence of process-local artifact identity. The ratified model rejects or distinguishes each mutant as intended.

## Execution limitation

The sandbox could not resolve `github.com`, so a full checkout could not be cloned and the repository-wide quick-check driver was not executed. This run is therefore intentionally narrower than `quick_typed_interception_checks.py` and much narrower than the historical full Python model suite.

No Cargo, Coq, benchmark or GitHub Actions command was executed.

## Promotion boundary

This run promotes only the listed standalone Python model controls to `CHECKED_MODEL`. It does **not** promote:

- dispatch-dependent transformed-route/model controls not executed here;
- the newly authored Coq extension libraries;
- any production compiler/VM claim;
- artifact portability in the production compiler/loader;
- any future manifest or production experiment from expectation to observation.
