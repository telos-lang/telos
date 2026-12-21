# Typing optimization follow-up — 2026-12-02

Current focused evidence was produced by instrumented debug builds:
```sh
cargo test -p telos-core --lib --features perf-observability type_transaction_preserves_ids_and_commits_only_new_nodes
cargo test -p telos-core --lib --features perf-observability 'typing::'
# The exact registry, environment and transaction tests were then run directly
# from the newly compiled telos-core unit-test executable with --exact.
```
Environment used the existing isolated /tmp/telos-stabilization.QfPE0Y/universe-fixed.telosc and state directory, with RUST_MIN_STACK=33554432. The canonical Universe was not regenerated. See provenance.txt for source and artifact hashes at recording time; worktree is shared and dirty.

The parser/HTTP/Ecom and wide-enum files are copied historical stabilization outputs, not fresh results from the current patch. Parser proof5 reports 102/102, HTTP final 6/6; Ecom proof9 fails static constant validation on commercial_units::referenceCharge. Wide enum test previously passed 128-case regression. These results establish prior feasibility, not matched before/after timing or fresh source-denied certification. The parser rc file has two fields; no phase timing semantics are inferred without the original invocation.

## Fresh verification before the counter-only follow-up

- Instrumented debug typing matrix: 84 passed, 0 failed (unavailable in this checkout, `opt-typing-matrix.log`), 131.78 s including test bootstrap (not a performance benchmark).
- Default-feature Archon build (unavailable in this checkout, `opt-archon-build.log`) succeeded.
- Parser (unavailable in this checkout, `opt-followup-parser.log`): 102/102, 125.53 s elapsed, maximum RSS 1,192,083,456 bytes (1.11 GiB).
- HTTP (unavailable in this checkout, `opt-followup-http.log`): 6/6, 49.90 s elapsed, maximum RSS 955,482,112 bytes (0.89 GiB).

These are one-off debug CLI invocations with fresh package target directories, including package compilation/installation/runtime, not isolated guest timings or matched before/after comparisons. The exact invocations and macOS time -l output are in the logs. See [package provenance](package-provenance.txt). Package tests used the isolated Universe; the isolated Ecom sources/dependencies were compared with the current worktree (no differences reported outside ignored build directories).

Counter-only follow-up is separately tested; do not imply the package binary contains counters added after its build.

Counter follow-up: 101-request deterministic regression (unavailable in this checkout, `opt-counter-regression.log`) passed (100 hits, 1 miss, 1 intern, 1 new environment, zero adapters/hierarchies). See [counter provenance](counter-provenance.txt). The fixture is receiverless; cold generic owner, trait and dynamic dispatch scaling remain unqualified.

Fresh Ecom (unavailable in this checkout, `opt-followup-ecom.log`) failed at artifact validation after 106.90 s, peak RSS 1,065,959,424 bytes (~0.99 GiB), exit 65. The reported failing constant is now fiscal::staticQuote, Invalid(InvalidOperationOperands). This differs from historical commercial_units::referenceCharge; do not infer the latter is fully corrected from diagnostic ordering. No runtime execution or package performance qualification is claimed. No test or const declaration was disabled.
