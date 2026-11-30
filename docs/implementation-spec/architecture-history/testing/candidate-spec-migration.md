# Testing implementation and migration plan

> Historical candidate-spec planning or audit evidence; not current implementation architecture.

Status: **candidate implementation plan accompanying the Telos NEXT testing specification**, revised 2026-11-21.

The migration preserves existing Suite/Harness and explicit test-target behavior
until static topology, direct-entry execution, and reporting reach parity.

Cross-spec owner amendments required for ratification are tracked in
[cross-spec-reconciliation.md](candidate-cross-spec-reconciliation.md).

## 1. Existing foundation

The implementation already contains:

~~~text
testkit Suite/Harness and common identity/outcome/event types
structured System.hostEmit event channel
legacy sentinel fallback
Archon runtime/source lanes
tests/source fixture discovery and structured matching
target-level timeout/crash supervision and restart
TEST_CATALOG V1 artifact prototype
pre-run TestPlan / name deselection prototype
runtime TestCatalog reflection bridge
~~~

See ../../../implementation-spec/architecture-history/testing/implementation-map.md.

## 2. Compatibility levels

Migration recognizes:

~~~text
LegacyHarnessV1
CatalogPlanningV1
DirectEntriesV2
~~~

No target may execute one static @test through both direct entries and the
reflection/Harness bridge.

## 3. T9 — architecture baseline

**Status: documentation landed.**

Architecture owners, current-state map, topology, artifacts, planning,
orchestration, protocol, concurrency/isolation, compatibility, and verification
requirements live under docs/spec/arch/testing.

## 4. T10 — effective tests-world and topology authority

Implement one package/module-owned effective tests-world projection and
PackageTestTopology.

Required:

- preserve authored Manifest.tests as authored explicit targets;
- derive default namespace/path when [tests] is absent;
- validate defaults against normal world collision rules;
- surface inferred/explicit target provenance separately from identity;
- make compiler/LSP/Archon consume the same result.

Cross-spec package-model amendment is required.

## 5. T11 — integration-root discovery

Implement baseline roots:

~~~text
<tests path>/foo.telos
<tests path>/foo/.telos
~~~

Required:

- normalized target names;
- physical-name collision diagnostics;
- no recursive module-as-target behavior;
- package tests/source reservation when runtime path is default tests;
- narrow autotests=false behavior;
- deterministic explicit/inferred collision errors.

## 6. T12 — unit-test variants

Add library and binary test build-purpose variants over production module
graphs.

Required:

- production module identity/visibility retained;
- development dependencies available to test build;
- no [tests]/[[test]] requirement;
- integration visibility remains external;
- package artifact purity preserved.

Cross-spec package/module amendment is required.

## 7. T13 — registration closure

Complete static @test/@property registration over supported callable shapes.

Required:

- module-function attribute applicability when ratified;
- compile-time shape validation;
- policy aggregation/orphan diagnostics;
- target/module/declaration provenance;
- no runtime reflection scan needed to enumerate static tests.

A narrow compiler-known bridge is acceptable only while generalized attribute
registration reaches parity.

## 8. T14 — stable identity and catalog V2

Separate:

~~~text
stable TestId
ArtifactIdentity
TestEntryId
TestInstanceIdentity
~~~

Add structured target/module/declaration/source/kind/policy fields.

Acceptance:

- package content digest excluded from stable TestId;
- unrelated rebuild does not renumber logical tests;
- entry IDs fail closed against wrong artifact;
- history/replay use stable TestId;
- display name is not execution key.

Artifact-format owner amendment is required.

## 9. T15 — direct selected-entry protocol

Generate private execution adapters and implement DirectEntriesV2 request.

Acceptance:

- host sends positive selected entries;
- runtime validates all identities before initialization;
- filtered tests receive no setup/receiver/property generation;
- restart request contains pending entries only;
- target init failure before TestStarted is infrastructure failure;
- no static reflection discovery.

## 10. T16 — unified selection authority

Build WorkspaceTestCatalog across all runtime target catalogs plus source
fixtures and use one structured selection engine.

Acceptance:

- target selector and text filter remain distinct;
- explicit TestId is stable/logical;
- --list is body-free for static/source tests;
- --failed/--changed/shards compose as catalog set operations;
- unknown explicit IDs fail before launch.

## 11. T17 — context, deterministic seed, concurrency and isolation

Complete TestContext and scheduler semantics.

Acceptance:

- seed = domain(run seed, stable TestId, ordinal), schedule independent;
- output/attachments remain instance-attributed under parallelism;
- filtered/skipped tests acquire no test-scoped fixtures;
- cleanup is LIFO and non-masking;
- VM/subprocess isolation changes no TestId;
- restart preserves ordinal and seed.

## 12. T18 — repository package migration

Migrate standard packages away from boilerplate entry modules whose only purpose
is Harness.register + Harness.run.

Remove matching explicit [[test]] entries only after default world and inferred
root identity are stable.

Retain programmatic Suite/Harness where dynamic children are intentional.

## 13. T19 — compatibility retirement and richer tooling

Retire static Behavior.methods/@test discovery and name/env static selection
bridges after DirectEntriesV2 parity.

Complete tags/kinds, history, changed tests, separate build/test job controls,
sharding, JSON/JUnit/IDE reporters, watch mode, fail-fast accounting, and stronger
per-test isolation.

## 14. Legacy removal gate

A bridge is removable only after:

- selected-case parity;
- failure/skip/setup/cleanup parity;
- timeout/crash/restart parity;
- static listing parity;
- machine reporter parity;
- package migrations;
- mixed-capability compatibility tests;
- no duplicate static execution.

Implementation status was recorded in candidate-spec-verification.md rather than copied
into normative documents.
