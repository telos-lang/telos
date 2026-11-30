# Testing specification verification record

> Historical candidate-spec planning or audit evidence; not current implementation architecture.

Status: **informative conformance and implementation-status record**, revised 2026-11-23.

## 1. Scope and baseline

This record separates normative behavior from implementation progress.

The documentation audit was updated against `feat-attributes` after inferred
integration topology, typed testing policy contributions (`@tag`, `@timeout`,
`@isolate`, `@skip`), V2 catalog identity separation, and direct module-function
execution landed. Exact branch head may advance independently; implementation
claims below are source-shape claims, not a statement that the full target
architecture is complete.

Normative owners are the other documents in this subtree; implementation
architecture is under ../../arch/testing/.

## 2. Required conceptual separations

The documentation now consistently requires:

~~~text
package != target
module != target
inference provenance != target identity
target discovery != module discovery != test registration
stable TestId != ArtifactIdentity != TestEntryId
TestId != TestInstanceIdentity
descriptor != execution authority
catalog != execution request
runtime lane != source lane
static test != dynamic child
event semantics != wire encoding
reporter != test truth
~~~

## 3. Current implementation mapping

Current feat-attributes implementation evidence includes:

| Capability | State |
|---|---|
| explicit [[test]] targets and authored [tests] development worlds | implemented |
| target identity includes package/kind/name locally in Archon | implemented |
| development worlds receive dependencies + dev-dependencies + package library | implemented |
| testkit Suite/Harness | implemented |
| reflection TestCatalog.discover over class methods | implemented migration bridge |
| structured System.hostEmit event channel | implemented |
| sentinel compatibility records | implemented |
| target timeout/crash supervision + restart | implemented |
| package-relative tests/source fixture discovery | implemented |
| lane-neutral Archon runtime/source identity | implemented interim model |
| TEST_CATALOG V1 readable without loading program | implemented compatibility artifact |
| V1 package-digest-derived 128-bit TestId | implemented compatibility prototype, superseded by V2 |
| TEST_CATALOG V2 with StableTestId / ArtifactIdentity / TestEntryId split | implemented (`TEST_CATALOG_V2_SCHEMA_V3`) |
| pre-run catalog text, StableTestId, and tag selection | implemented (`TestPlanV2`) |
| ARCHON_TEST_DESELECT/FILTER/EXCLUDE compatibility transport | implemented |
| automatic integration-root discovery | implemented (`PackageTestTopology`) |
| default effective [tests] world | implemented (`EffectiveTestsWorld`) |
| module-function static test and property registration | implemented (`RegistrationDerive`) |
| common policy attributes (`@tag`, `@timeout`, `@isolate`, `@skip`) | implemented (semantic fold, V2 catalog, Archon execution) |
| direct selected-entry execution for module-function `@test` | implemented (`run_v2_direct_target`, `DirectEntriesV2`) |
| generated private execution adapters (declaration receivers, `@property`, `@bench`) | implemented (`PrivateTestAdapter`, Hypothesis `@property` generation/shrinking/replay, `@bench` direct runner) |
| synthesized production unit-test variants | implemented (`--lib`, `--bin`, `--tests`, internal visibility, `[dev-dependencies]`) |
| unified structured selection engine (`--kind`, `--failed`, `--changed`, sharding) | implemented (`TestPlanV2` with `--id`, `--tag`, `--kind`, `--failed`, `--changed`, `--shard`, `--filter`) |
| host-seeded direct execution context (`TestContext.current`) | implemented (seeded from `ARCHON_TEST_RUN`, `ARCHON_TEST_ID`, `ARCHON_TEST_ORDINAL`, `ARCHON_TEST_INSTANCE_SEED`, `ARCHON_TEST_SEED`) |
| body-free static list across every target category | incomplete (implemented for V2 cataloged runtime targets including unit-test variants and source fixtures; legacy-only dynamic Harness suites use compatibility listing) |
| static reflection-discovery retirement | not implemented |

The historical source map and compatibility boundaries are preserved in
../../../implementation-spec/architecture-history/testing/implementation-map.md.
For current inspected architecture, see ../../arch/testing/README.md.

## 4. Cross-specification status

The older package-model specification still declares explicit integration tests
only, authored [tests] worlds, and no production unit-test declarations.

Default `[tests]` worlds, inferred integration roots, and synthesized production
unit-test variants (`--lib`, `--bin`, `--tests`) are now implemented across
`telos-modules`, `telos-core`, and `archon`; cross-spec owner amendments remain
required for full ratification.

`TEST_CATALOG` V2 (`TEST_CATALOG_V2_SCHEMA_V3`) now implements the
`StableTestId` / `ArtifactIdentity` / `TestEntryId` split and
`TestExecutionRequestV1` private-adapter protocol in `telos-compiler-artifact`
and `telos-core`, along with Hypothesis property registration/execution and `@bench`
adapters.

See [cross-spec-reconciliation.md](candidate-cross-spec-reconciliation.md).

## 5. Required certification matrix

The authoritative architecture checklist is
../../../implementation-spec/architecture-history/testing/verification.md. At minimum certification must cover:

- default/effective tests-world validation and collision handling;
- file and directory integration-root discovery;
- no module-per-target recursion;
- unit internal versus integration external visibility;
- stable TestId across unrelated rebuilds;
- entry/artifact stale-plan rejection;
- target selector versus text-filter behavior;
- body-free static listing;
- positive selected-entry runtime requests;
- no filtered fixture/setup/property work;
- exact terminal accounting and pre-start infrastructure failure;
- schedule-independent seed/ordinal semantics;
- LIFO/non-masking cleanup;
- source/runtime plan composition;
- no duplicate direct + reflection execution;
- reporter/protocol compatibility.

## 6. Documentation validation

The documentation set must keep:

- non-empty Markdown files with status lines;
- balanced code fences;
- resolvable internal links;
- unique normative invariant definitions;
- synchronized MANIFEST.json hashes/counts;
- no claim that temporary prototype limits are normative semantics.

The manifest should record the revision actually hashed rather than an older
audit SHA after subsequent documentation changes.
