# Module test topology and independent compilation roots

**Implements:** ../spec/01-module-registration-and-discovery.md. **Owns:** package/graph admission and multi-module execution.

## Existing topology

telos-modules/src/testing.rs Manifest::test_topology constructs PackageTestTopology { tests_world, unit_variants, integration_targets, source_test_root }. It derives tests world only if explicit tests or conventional root candidate, respects package.autotests, discovers top-level foo.telos and directory foo/.telos, normalizes physical names and checks collisions. effective_tests_world() checks namespace/path collisions. Existing source_test_root is hardcoded tests/source. docs/spec/next/testing/targets-and-discovery.md expressly prohibits recursive file-to-integration-target inference. Existing grouped target has ordinary module graph.

Archon Builder::overlay_plan in archon/src/build.rs realizes tests development world as source overlay; package under test is normal external artifact dependency, with dev dependencies. unit_test_plan reuses production graph with internal visibility. source_test/materialize.rs instead creates temporary standalone synthetic manifest and copies sources; no ordinary package dependency integration. telos-modules resolver/interface/session already own canonical ModuleId/source identity and graph linking.

## Decision

Extend topology, do not replace it with a second filesystem graph. Header-scan eligible nested source candidates only to find explicit @!test roots; existing conventional root rules discover suite targets; implicit suites are logical modules inside admitted target closure, not recursive executable targets. A nested explicit module test becomes an independent root with canonical ModuleIdentity and separate target-role/entry form. For an existing top-level root marked @!test, reclassify it instead of creating duplicate entries. Include nested-only @!test roots when deciding whether to derive tests world. Preserve autotests=false, explicit target configuration, exclusions, symlink/root policy and canonical physical-name collision checks. Never include legacy tests/source fixture directories in new scanning while their format is still selected; migration has explicit format disposition.

Use regular overlay plan and canonical dependency preamble resolution to select test-owned support graph. Helpers imported/exposed according to existing Telos rules do not register separate module tests. No modules: [...] argument, directory glob membership or temporary synthesized package for every new package-owned test. For isolated Rust corpus fixtures with only Universe imports use the existing standalone session; its compile_fixture_with_mode explicitly rejects non-Universe imports/expose, so multi-module cases use ordinary package-aware backend. Keep package-graph tests in real manifest topology.

A target admitted for independent test compilation may have support sources in the same test world, but another @!test cannot be a supporting module. Detect graph conflict early through canonical source/module graph admission; reject rather than filter required imports. A suite graph must not import an independently registered negative module. Merely sharing a directory is not reachability. Shared helper module may be used by multiple independent roots with distinct per-case execution/authority. Do not mutate canonical module identity by copying into an unrelated package when package visibility is part of the contract.

## Library-only topology

A parse/check/compile-only module test does not require guest entry execution. Prefer a new independent test-root execution form on existing selected target, where root ModuleId is explicit and required phase controls product. Do not force main.telos or invent implicit exported main. For directory package root .telos and library artifact tests, reuse canonical library graph/target selection; no runnable expectation on nonexecutable root. Existing target and validation assumptions must be audited before adding support. Initial phase.parse/check can work on ordinary root; full library compile/artifact qualification is a separate acceptance gate. Real external package/manifest failure tests remain host tests where no valid test world can exist.

## Concrete expected layouts

tests/arithmetic.telos (implicit suite) and tests/tuples/projection.telos (@!test) register distinct logical cases; tests/dispatch/.telos (grouped root) + client.telos (suite module) and helper.telos (no registered declarations) use one suite target, with separate logical suite grouping. tests/diagnostics/bad.telos (@!test, malformed body) never enters suite executable.

Catalog source test identity includes owning package, normalized world, canonical root module and test role; source digest belongs to execution revision. Reuse derive_source legacy ID only where explicit migration mapping is proved; otherwise preserve ledger mapping, not accidental identity reuse. Preserve unit/library and integration external visibility distinction.

Qualify nested-only world, conventional+explicit collisions, grouped target, helper imports, shared helpers, negative root isolation, noncanonical symlink paths, explicit test roots, disabled autotests, legacy coexistence, multi-module and library checks, and real package dependency visibility.
