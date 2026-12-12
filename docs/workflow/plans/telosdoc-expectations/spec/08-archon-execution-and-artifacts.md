# Archon execution, artifacts and shared observation engine

**Depends on:** 01–07. **Owns:** execution orchestration, boundaries and result model.

## Responsibility separation

Archon owns discovery, stable identities, target planning, selection, scheduling, isolation and reporting. TelosDoc owns directive parsing; AST/source infrastructure owns attachment; semantic analysis owns checked facts; compiler/VM own runtime sites and observation hooks. A shared host verifier consumes these products. The Rust language corpus and Archon use the same observation and comparison engine; no separate compiler, shell-per-fixture runner, guest assertion rewrite, or duplicate semantic model. Locate the shared engine after dependency-cycle analysis; telos-test-support may own domain-neutral schemas, but must not depend on telos-core if that creates a cycle. Reuse existing production compiler session APIs and VM setup.

Pipeline: discover header/catalog -> resolve effective policies -> freeze selection -> establish ordinary source/checked products -> validate/resolve expectations independently -> collect semantic evidence -> optional observer-aware lowering -> execute in required isolation -> compare/report. A parse-negative header is collected before body parser; check-only cases do not bootstrap a runtime unnecessarily. Negative compile outcomes are observed from the production typed diagnostic channel. Existing source lane checks through Builder/BuildAction::Check; extend it to module test products rather than create a third permanent CLI lane. Existing runtime V2 catalog remains compiler-issued.

## Catalog and execution plan

A suite is a logical module container; a case is one registered callable or independent module test. Keep stable logical identity independent of source revision and display text; plan binds revision, effective policy, observation profile and artifact generation. Callable entries retain canonical declaration IDs and artifact-bound execution authority. Module test entries use a distinct execution form with canonical source/target identity; do not fabricate callable selectors. Extend/version catalog schema if necessary, maintaining old readers' explicit compatibility rules. Source-discovered module entries and compiler-issued callable entries merge for listing/filtering, not for authority validation.

Expose existing archon test positional/--filter, --id, --tag, --kind, --failed, --shard, --list, --catalog, --no-run, --changed with appropriate semantics for module tests. A module test is ordinary kind test with distinct execution form, not a property or benchmark. Tags use effective inherited contributions. Shard after selection in deterministic order. A skipped selected test is reported skipped and never acquires runtime fixtures; distinguish deselected and not run. Existing --lane is a migration/advanced execution selector; do not require users to choose it. Old runtime-only options must not silently exclude module tests once their semantics are supported; explicitly reject incompatible selectors or report their scope. Catalog must not claim source-only module entries have been semantically verified.

## Isolation and deadlines

Reuse production compilation sessions where source/module graph, options and authority are compatible. Each independently executed module test has fresh logical state and output sink, default fresh VM; no contamination from earlier test globals. InProcess, VirtualMachine and Subprocess are existing policy variants whose actual enforcement must be verified. A mode that cannot provide required isolation is a configuration error or blocked capability, never a silent downgrade. Runtime timeout uses typed Duration and records effective host override. A separate compile/setup budget and cancellation protocol is mandatory; do not apply guest timeout to parser/checker by accident. Teardown and failure reporting remain deterministic. Preserve property seed/replay, bench and example behavior.

## Cache and artifacts

Observation profile is explicit and distinct from normal artifacts wherever emitted code or metadata differs. It binds selected sites and source generation to compatible lowering and runtime evidence. Never publish observer-specific executable products as ordinary production artifacts. Expected payload changes conceptually alter verification only; existing raw source hashing may invalidate semantic products, and no comment-only reuse claim is made. Any reuse requires authenticated source/checked-site/relocation identity and observer-profile compatibility. Separate observation plan identity from persistent case ID. Source-denied checked observations use validated imported products and exact identity; missing facts block.

Normal builds do not retain observation-only runtime code or values. Do not make expected type resolution a production semantic query dependency. Benchmark and optimizer qualification use uninstrumented artifacts; expectation-run timings are not ordinary performance evidence.

## Results

Case outcomes: pass, fail, skipped, blocked, timeout, crash, cancelled, not-run/deselected (not a pass). Use existing host case status where possible; extend schema for blocked/observation status without mapping it to success. Each observation has Pass/Fail/Blocked/NotRun, namespace, source range, owner/site identity, expected payload/canonical identity, actual evidence or reason, phase and counts. Report custom @msg and issue metadata without replacing actual expected/actual data. Use bounded first mismatch, deterministic ordering, source navigation and optional machine-readable reports.

A passing case requires every applicable declared phase/outcome and required observation to pass; skipped or unexecuted sites are not successful. For a negative case, expected language rejection counts as its required outcome, not as successful compile. Reports include compiler/Universe/source/artifact identities and effective policies. Ordinary test reports may be lightweight; Stable Tuples gate aggregation still uses its separate evidence manifest and physical/source-free requirements.
