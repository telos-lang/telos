# G2a6 — Callable-owned applications and bidirectional local execution

## Disposition

Focused-tested source-local callable-to-value-domain-definition execution and alternating definition/callable reachability at HEAD c444b3e76 on feat/const-data. This tranche supports value arguments and value results; kinded arguments/results in ordinary callable application lowering and portable application authority remain open. Full G2a6 is not closed.

## Architecture and changes

- checker/context.rs, checker/analysis.rs, static_definition.rs: a checked application in an ordinary callable retains a CallableAnalysis-owned map keyed by ExpressionId, carrying exact target, signature, source range and checked argument identities. No fabricated StaticBodyId or declaration-owner collision. Value-result application evidence is separate from denotation; definition-owned application identities remain unchanged.
- db/fingerprint.rs: hash nonempty callable application evidence, exact target/signature, checked argument mappings and relative source coordinates. Empty maps preserve existing fingerprint behavior. checker/provenance.rs rejects relocation of nonempty source-only application inventories pending relocation support. All direct CallableAnalysis literals (including core and test fixtures) initialize the new field.
- static_callable.rs: owner-local StaticCallableApplicationSite table and lowering of value-domain applications with checked ready value arguments. Exact syntax/argument ranges, order and domain validated; bare-name binding bridge honored. OperationalNode::StaticApplication indexes the active callable program's own table. Kinded-argument lowering remains explicitly blocked.
- static_eval/machine.rs: borrowed operational application-site view shared between callable and definition programs. Exact active-frame row and target signature validated before application; ordinary caller frame saved/restored through existing evaluator machinery. AST application completion retains pending-argument check and two trace pops; operational completion has no AST pending row and pops only its own definition trace. No alternate evaluator.
- static_constant_demand.rs, static_callable.rs, session.rs: replace separately directed local definition/callable traversal with typed StaticExecutionOwner graph. Shared successor extraction for source definitions, canonical definition application rows and callable programs; deterministic visited worklist, early cancellation and shared per-walk query-step budget. Both acquisition and bulk publication derive definition/callable/read edges from this graph. Imported local-body roots remain prohibited; early assumed dispatch remains blocked.
- artifact/export.rs, artifact/import.rs: existing schema cannot encode callable-owned checked or executable application rows. Export explicitly rejects nonempty new application inventories; imported old-schema callable analyses/programs have empty tables. This is an intentional compatibility limitation, not a portable execution implementation. Do not silently omit the evidence or bypass validation.
- tests/semantic/foundations/static_constants.rs: new checker evidence test with two distinct callable owners and warm target edit; new alternating definition -> callable -> definition -> callable -> constant regression, including a local value argument, five revisions in each of early and bulk modes, independent cold counterparts, exact graph edge sets, source-only definition edits, obsolete read removal and exact Tuple labels.

## Verification

- RUSTFLAGS='' cargo test -p telos-semantic --test semantic ordinary_callable_retains_checked_value_static_application_authority -j 2: passed (3.79s).
- RUSTFLAGS='' cargo check -p telos-semantic --lib -j 2: passed after operational lowering and unified frontier changes.
- RUSTFLAGS='' cargo test -p telos-semantic --test semantic bidirectional_static_execution_frontier_tracks_replacement -j 2: passed (37.98s; 10 warm revision scenarios + 10 independent cold counterparts).
- Final combined integration test binary semantic-4d370bac0a56ce40 with RUST_MIN_STACK=16777216, six test threads, filters semantic::foundations::static_constants semantic::integration::static_callable_execution semantic::integration::static_definition_bodies: 120 passed, 0 failed (44 + 47 + 29), 134.14s concurrent with core/semantic compile check. Focused tests included in total.
- RUSTFLAGS='' cargo check -p telos-semantic -p telos-core --tests -j 2: passed, 2m15s. Compile/type-check only; not execution of full core or semantic unit suites.
- git diff --check passed. No full workspace/release/source-denied qualification. Larger host test stack remains a workaround.

## Remaining work / caveats

- Portable checked application table, executable callable application table, stable owner and argument relocation, wire validation, authority fingerprint and source-denied execution are required before export of affected bodies can succeed. Current rejection is an explicit shipping blocker. Ordinary runtime lowering of application-bearing callable bodies was not qualified.
- General kinded/nested kinded-expression application arguments and kinded results from ordinary callable frames, generic/assumed dispatch and family activation closure remain open.
- Broader cross-module early acquisition and mixed-owner cycle diagnostic publication require dedicated tests. The prior mixed constant/callable cycle regression passes; new alternating execution cycles were not separately qualified.
- Source relocation is conservative recomputation; dedicated executable-product fingerprints and exact source-only invalidation authority remain open.
- General deferred static-definition/header/body scheduling, annotation-key execution and G2a7 construction authority remain open.

No staging, commits, pushes, resets or cleanup; unrelated preexisting changes preserved.
