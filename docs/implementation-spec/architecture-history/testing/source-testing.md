# Source and compiler testing architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, revised 2026-11-21.

## 1. Why source tests are separate

A compile-fail test cannot require successful runtime artifact production.
Therefore source tests are discovered/described before the runtime artifact
pipeline.

This is semantic necessity, not merely optimization.

## 2. Current source path

The current Archon source lane performs:

~~~text
<package>/tests/source/**/fixture.toml
        |
discover + validate fixture
        |
materialize source/package
        |
invoke compiler/checker
        |
extract structured diagnostics
        |
match expected structure
        |
SourceFixtureResult
~~~

The convention is package-relative and independent from [tests].path.

## 3. Catalog composition

~~~text
SourceTestDescriptor ----+
                         +--> WorkspaceTestCatalog --> TestPlan
RuntimeTestCatalog ------+
~~~

After planning, source/runtime tests are scheduled to different engines.

## 4. Stable identity

Source TestId derives from stable package identity + source-test kind +
canonical fixture-relative path/case identity.

Scratch materialization directory and absolute checkout path are excluded.

## 5. Structured diagnostics

Matching is based primarily on diagnostic code/identity and structural
source-span evidence. Human wording may be optional presentation expectation but
must not be the sole semantic oracle.

## 6. Tool failure separation

Compiler invocation failure, fixture-invalid state, expected compile failure,
and diagnostic mismatch are distinct outcomes. Infrastructure failure is never
silently reclassified as a passing compile-fail case.

## 7. Runtime-path interaction

If the runtime integration path is default tests, topology discovery excludes
the tests/source child directory from directory integration-root inference.

If [tests].path is custom, source fixtures remain in package tests/source and do
not move with that runtime path.

## 8. Future source kinds

The same lane may support compile-pass checks, emitted semantic metadata,
artifact-shape checks, formatter/linter checks, or other toolchain tests when
each kind has a structured descriptor and outcome model.
