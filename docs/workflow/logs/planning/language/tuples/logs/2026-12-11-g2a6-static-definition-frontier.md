# G2a6 — Source static-definition acquisition and frontier reconciliation

## Disposition

Partial G2a6, focused-tested at HEAD c444b3e76 on feat/const-data. Covers the preceding early-definition acquisition tranche and the subsequent shared local definition frontier. No full G2 qualification is implied.

## Implementation

- static_constant_demand.rs: establish the constant initializer's exact static-body owner in both checking passes; lazily compose the checked source static-definition closure through the existing CheckedStaticBody provider with module binding authority and kinded parameter scope. Traverse nested applications, honor cancellation/query-step budgets, merge exact declaration dependencies and transitive constant reads. Imported definitions and ordinary callable execution within early acquired definitions remain rejected rather than guessed.
- static_definition.rs: shared conservative StaticDefinitionExecutionFrontier, visiting checked application targets once, collecting module constant reads; canonical program application rows are available to the bulk traversal when a checked body is absent. Shared merge into checked initializer semantic dependencies.
- session.rs: bulk graph discovery and final checked initializer publication use the same definition closure. Retained constant graph is reused only when the query validates, not on initializer input fingerprint alone. This avoids using stale reads from a replaced definition target.
- static_eval/machine.rs: source value-lane evaluation of a neutral bare-name type form with an ordinary checked binding read and no denotation now uses read_binding_value. Previously it incorrectly required a type denotation. Canonical lowering already preserved binding reads. Kinded and projected evaluation paths were not changed.
- tests/semantic/foundations/static_constants.rs: early/bulk nested definition regression verifies eight warm revision cases and independent cold counterparts, exact definition edge replacement, exact Tuple label and unrelated callable reuse. Separate bulk transitive constant-read regression verifies four revisions and cold counterparts, including removal of an obsolete module constant read. Both reproduced failures before correction.

## Verification

- Previous tranche: initial nested static-definition demand test passed, then complete 40-test static-constant module passed; expanded parity test failed in bulk with only Outer observed, not Inner.
- RUSTFLAGS='' cargo test -p telos-semantic --test semantic callable_static_tuple_key_demand_through_static_definition -j 2: 1 passed (8 warm cases and 8 cold counterparts), 26.34s test execution.
- RUSTFLAGS='' cargo test -p telos-semantic --test semantic bulk_static_definition_frontier_tracks_transitive_constant_reads -j 2: baseline failed UnsupportedExpression; confirmed checked binding_read and constant already reduced in snapshot. After evaluator correction, 1 passed (4 warm cases and 4 cold counterparts), 14.23s.
- Final current test binary semantic-4d370bac0a56ce40, RUST_MIN_STACK=16777216, --test-threads=4, concurrent suite runs:
  - semantic::foundations::static_constants: 41 passed, 0 failed, 82.93s.
  - semantic::integration::static_callable_execution: 47 passed, 0 failed, 67.58s.
  - semantic::integration::static_definition_bodies: 19 passed, 10 failed, 50.42s. All 10 failed with missing stable-project identity before their intended semantic assertions. Fixture authority recovery and rerun required; do not classify the full module as passed or claim independent baseline equivalence.
- 107 distinct integration tests passed, 10 failed across 117 total. Focused tests included in totals. git diff --check passed. No full workspace, release, new unit or portable source-denied run.

## Remaining gates

- Early acquisition currently uses a temporary composed definition table and preliminary module-binding inputs. General missing definition/header or checked-body prerequisite scheduling, early transitive module-constant reads and mixed definition/constant cycle product parity need qualification. The bulk constant-read path is verified; do not infer early parity for that case.
- The shared definition frontier covers checked application targets and reads; it does not yet unify ordinary callable execution inside definitions or mixed callable/definition/family activation closure.
- Source-denied canonical definition acquisition, imported portable authority and dedicated executable-product fingerprints remain open. Bulk canonical row traversal is not a source-denied qualification.
- Source evaluator correction is restricted to value-lane binding reads with no denotation; broader kinded binding and canonical/source parity remain separate gates.
- Recover stable fixture project authority for the 10 adjacent tests without weakening production validation, then qualify. Host stack expansion is retained from prior tranche; root cause not fixed.
- G2a7 checked Tuple construction evidence, value/residual portability and G2b remain open.

No staging, commit, push, reset or cleanup. Existing unrelated changes preserved.
