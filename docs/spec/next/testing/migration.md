# Testing implementation and migration plan

Status: **candidate implementation plan accompanying the Telos NEXT testing specification**, revised 2026-11-21.

The migration preserves existing Suite/Harness and explicit test-target behavior
until static topology, direct-entry execution, and reporting reach parity.

## 1. Existing foundation

The implementation already contains substantial pieces of the target model:
common testkit identities/outcomes/events, structured VM-to-host events with a
sentinel fallback, Archon runtime/source lanes, source-fixture discovery,
target-level timeout/crash supervision, a TEST_CATALOG V1 artifact prototype,
and a pre-run TestPlan prototype.

These pieces are architecture evidence, not normative exceptions. See
../../arch/testing/implementation-map.md.

## 2. Completed/active earlier slices

Earlier T0-T8 work established the common runtime model, @test prototype,
artifact catalog prototype, pre-run deselection prototype, structured event
transport, source fixtures, Hypothesis integration, and typed test-double
direction.

Prototype limitations that conflict with the target design are migration
bridges: class/method string targets, runtime reflection discovery, manual
Suite/Harness registration, package-digest-based TestId, and name-based
deselection.

## 3. T9 — architecture baseline

Document current implementation ownership and invariants under
docs/spec/arch/testing before changing target discovery.

Acceptance:

- current runtime and source paths are documented;
- compatibility bridges are explicitly identified;
- architecture rules do not redefine the normative testing specification.

## 4. T10 — effective test topology

Introduce an effective package test topology product that distinguishes unit
variants, inferred integration targets, explicit targets, and source roots.

Acceptance:

- modules are not represented as targets;
- explicit/inferred collisions are deterministic errors;
- Archon consumes effective topology rather than treating manifest [[test]] as
  the entire universe.

## 5. T11 — integration target discovery

Implement conventional integration-root discovery.

Acceptance:

- tests/foo.telos creates target foo without manifest enumeration;
- nested helper modules do not create extra targets;
- explicit targets remain supported;
- automatic discovery can be disabled through a package/toolchain-owned switch.

## 6. T12 — default test world

Make ordinary tests-world configuration derivable when convention is used,
while preserving explicit configuration for nonstandard layouts.

The exact manifest spelling and defaults must be ratified by the package
specification rather than invented by Archon.

## 7. T13 — library unit-test variant

Add synthesized library unit-test compilation using the production target's
canonical module graph plus development dependencies and testing metadata.

Acceptance:

- no authored test runner is required;
- unit tests see the intended target-internal surface;
- integration targets remain external consumers.

Binary unit-test variants follow after the library path is stable.

## 8. T14 — identity and catalog V2

Separate stable logical TestId from ArtifactIdentity and artifact-local
TestEntryId. Add target/module/declaration/source/kind/policy provenance.

Acceptance:

- stable TestId survives unrelated rebuilds;
- TestEntryId fails closed against the wrong artifact;
- display names are not execution keys.

## 9. T15 — direct selected-entry execution

Generate private adapters/entry table and invoke selected TestEntryId values
directly.

Acceptance:

- static runner performs no reflection scan;
- filtered-out entries are never invoked;
- instance-method receiver creation is adapter policy;
- module functions can become ordinary @test targets when attribute
  applicability supports them.

## 10. T16 — WorkspaceTestCatalog authority

Make Archon planning catalog-first across all selected runtime target catalogs
and source descriptors.

Static --list becomes body-free catalog/index inspection.

## 11. T17 — package migration

Migrate standard packages away from boilerplate test-root modules whose only
purpose is constructing Harness, registering Suite, and calling run.

Retain dynamic Suite/Harness where runtime-generated children are intentional.

## 12. T18 — retire static reflection discovery

Remove Behavior.methods/@test scanning from the canonical static runner after
direct-entry parity and compatibility migration are complete.

## 13. T19 — richer orchestration

Complete tags/kinds, failure history, changed-test selection, separate build/test
parallelism, sharding, reporters, watch mode, and stronger per-test isolation.

## 14. Legacy removal gate

A legacy runner/protocol is removed only after selected-case, failure/skip,
timeout/crash, CI reporter, package-migration, and compatibility-test parity.
