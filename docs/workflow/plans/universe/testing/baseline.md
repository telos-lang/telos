# What the checkout supports

Snapshot of `candidate/foundational-consolidation-20261216` at
`201284b75064508405a0c8715d63218a615f0d39` **plus local changes**. The
manifest, framework, Archon and corpus are changing together. The package
tests were untracked during inspection. The numbers below describe files
present on disk. Refresh them at the start of implementation and before
each retirement. A fresh checkout of the commit alone will differ.

## Existing package

[Archon.toml](../../../../../packages/universe/Archon.toml) declares
`[lib]` and a `[tests]` world named `universe_tests` at `tests/testing`.
[The root](../../../../../packages/universe/src/.telos) exposes
[`universe.testing`](../../../../../packages/universe/src/testing/.telos).
The public assertion functions are in
[`universe.testing.assertions`](../../../../../packages/universe/src/testing/assertions.telos).
The package has no declared Hypothesis dependency.

[The inventory](existing.csv) counts declarations across 21 test files.
The last column counts explicit `throw Error(` occurrences in the tests
themselves. Some are deliberate inputs to the harness. The assertion helper
has one further throw.

| Target | Outer `@test` | Skipped sample methods | `Check.require` |
|---|---:|---:|---:|
| assertions | 12 | 0 | 26 |
| collections | 30 | 0 | 266 |
| context | 4 | 0 | 24 |
| events | 13 | 0 | 42 |
| harness | 10 | 0 | 39 |
| origin | 9 | 0 | 13 |
| outcome | 1 | 0 | 6 |
| registration | 4 | 2 | 11 |
| **Total** | **83** | **2** | **427** |

The following three checks are needed to establish discovery.

* [assertions/.telos](../../../../../packages/universe/tests/testing/assertions/.telos)
  imports only `.user_assertions_test`. Add `import .extended_assertions_test`
  to bring the other five tests into the graph. Compare names as well as totals.
* [registration/class-discovery-test.telos](../../../../../packages/universe/tests/testing/registration/class-discovery-test.telos)
  has two intentionally skipped methods. Count them separately from the four
  outer cases. Its mutable `ran` list makes isolation and order worth checking.
* The world marker exposes `.support`. Its only helper is
  [check.telos](../../../../../packages/universe/tests/testing/support/check.telos).
  Since [discover_roots](../../../../../telos-modules/src/testing.rs) considers
  each direct child with a `.telos` marker a target, this helper directory
  also qualifies. Remove it after migrating its callers. A marker alone earns
  no case credit.

The [collections checkpoint](../../../../implementation/COLL007-universe-collections/COLL007.C3-persistent-sequence-and-utilities/CHECKPOINT.md)
records 23 passes through a separate consumer. The
[installed check](../collections/scripts/check-installed.sh) rewrites the
manifest in a temporary project, copies `support` and `collections`, and
uses a separately built builtin image. The live tree also has seven ordered
tests. Neither that earlier count nor the new source files prove the
canonical manifest path. Coordinate with [COLL007](../../../../implementation/COLL007-universe-collections/STATUS.md)
and [T0234](../../../tasks/open/universe.collection-modernization.md).

## Direct execution needs qualification

* [Manifest admission](../../../../../telos-modules/src/manifest.rs) restricts
  the reserved namespace to the canonical source root. [Archon](../../../../../archon/src/cli.rs)
  has special handling for canonical check and build. The test command
  instead reaches `WorkspaceTestCatalog::collect_package` and the general
  builder. `--tests` skips library unit selection. It still builds overlays.
* [Builder::run_overlay and overlay_plan](../../../../../archon/src/build.rs)
  build a library root and insert a normal dependency edge under its package
  namespace when `[lib]` exists. The plan also carries the toolchain's
  `UniverseAuthority::Artifact`. This is the precise place to check for a
  second Universe. [The scheduler](../../../../../archon/src/scheduler.rs)
  already excludes the member root from its own development closure. Changing
  only the workspace selection would leave the overlay problem intact.
* [TestingPackageAuthority](../../../../../telos-semantic/src/testing_attribute.rs)
  authenticates the builtin declarations and separately recognizes Hypothesis.
  Preserve [compiler receipts or trusted pins](../../../../implementation-spec/testing/framework-artifact-authority.md).
  A package name, a suite label and an old testkit receipt confer no authority.
* [Artifact projection](../../../../../telos-core/src/modules/package_artifact.rs)
  filters checked registrations to owned modules and records an optional
  suite name. The [live catalog](../../../../../telos-compiler-artifact/src/test_catalog_v2.rs)
  writes schema V5. The architecture index describes an earlier V4 slice.
  [Private entries](../../../../../telos-compiler-artifact/src/test_entries_v1.rs)
  authorize invocation. Keep the current stable ID derivation and validation.
* The CLI displays `entry.suite` when present, but
  [TestPlanV2::build_with_options](../../../../../archon/src/test_plan.rs)
  builds the text match from the target, module, owner and selector. A
  custom suite name absent from those fields can appear in a report and
  still select nothing. Test the label independently of the physical path.

## Two paths to TelosDoc

The [corpus](../../../../../telos-core/tests/support/mod.rs) discovers by
longest matching group. The [Cargo adapters](../../../../../telos-core/tests/core/language/corpus.rs)
and [tuple driver](../../../../../telos-core/tests/language_corpus/tuples.rs)
select cases, modes and extra checks. The 980 Telos sources comprise one
helper and 979 drivers, two of which are pending concurrency cases. The declared
phases are 56 parse, 190 check and 733 run, including pending cases.
The corpus authenticates a header, extracts raw directives, attaches checked
facts and registers VM sites. It also has path-specific tuple checks and some
display/debug substring comparisons. Preserve the stronger assertions while
moving reusable comparison logic out of the test target.

[Archon source discovery](../../../../../archon/src/source_test/fixture.rs)
walks `tests/source` for `fixture.toml`. It will not find independent
`@!test` files just because they appear in the test world.
[verify_parse_expectations, verify_module_expectations and verify_runtime_expectations](../../../../../archon/src/source_test/mod.rs)
have [direct Rust callers](../../../../../archon/tests/source_tests.rs).
The helper calls do not establish CLI admission. In this snapshot the
parse helper permits code prefixes, the runtime helper checks semantic
results only for `Fail`, converts output lossily, ignores the exact flag
in its stdout comparison, rejects any stderr expectation and searches
debug text for guest errors. These limits matter for migration.

The [header decoder](../../../../../telos-modules/src/testing_header.rs)
accepts more policy syntax than the [authentication step](../../../../../telos-core/src/modules/testing_policy_authority.rs)
admits. That step rejects timeout, isolation and skip at module level.
The callable policy path is separate. Treat unsupported policies as explicit
errors until the common runner enforces them.

The [older roadmap](../../tooling/expectations/README.md) predates several of
these source changes. Reuse its discovery and observation requirements.
Refresh its implementation pointers against this checkout before patching.
No compiler, VM, package or CI result was obtained for this planning pass.
