# Source and compiler testing architecture

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

## 1. Why source tests are separate

A compile-fail test cannot require successful runtime artifact production.
Therefore source tests are discovered and described before the runtime artifact
pipeline.

This is a semantic necessity, not merely an optimization.

## 2. Current source path

The current Archon source lane performs approximately:

~~~text
tests/source/**/fixture.toml
        |
discover + validate fixture
        |
materialize source/package
        |
invoke compiler/checker
        |
extract structured diagnostics
        |
match expected diagnostic structure
        |
SourceFixtureResult
~~~

The fixture itself provides stable package-relative identity inputs.

## 3. Catalog composition

Source descriptors join runtime descriptors at WorkspaceTestCatalog:

~~~text
SourceTestDescriptor ----+
                         +--> WorkspaceTestCatalog --> TestPlan
RuntimeTestCatalog ------+
~~~

After planning they are scheduled to different execution engines.

## 4. Structured diagnostics

Matching is based primarily on diagnostic code/identity and structural
source-span evidence. Human-readable wording may participate as optional
presentation expectation but should not be the sole semantic oracle.

## 5. Tool failure separation

Compiler invocation failure, fixture-invalid state, expected compile failure,
and diagnostic mismatch are distinct source-lane outcomes. Infrastructure
failure should not be silently reclassified as a passing compile-fail case.

## 6. Future source kinds

The same lane may support compile-pass checks, emitted semantic metadata,
artifact-shape checks, formatter/linter checks, or other toolchain-owned tests
so long as each source kind has a structured descriptor and outcome model.
