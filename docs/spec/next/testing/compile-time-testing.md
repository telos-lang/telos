# Compile-time and diagnostic testing

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Source/toolchain category

Compile-fail tests are not runtime artifact tests. A case whose expected outcome
is compilation failure cannot require that failed compilation to emit a runtime
catalog.

Archon discovers source cases before compiler invocation.

**TEST-SOURCE-PRE-ARTIFACT.** Source-test discovery and identity do not depend on
successful runtime artifact production.

## 2. Conventional source fixtures

The source-test convention is package-relative and independent from [tests].path:

~~~text
<package>/tests/source/**/fixture.toml
~~~

A fixture descriptor defines source inputs and expected compile/check outcome.

When the runtime integration world also uses default path tests, the source
subdirectory is excluded from directory integration-root inference.

## 3. Descriptor

Conceptually a source descriptor carries stable TestId, SourceLocation, fixture
inputs, compile-test kind, tags/policy where applicable, and structured expected
diagnostics.

The actual representation normally lives in Archon/compiler data rather than a
runtime Telos value.

## 4. Structured matching

Primary matching uses diagnostic identity/code, primary span/anchor, optional
related diagnostics, and optional structured evidence. Human wording is
secondary.

## 5. Compile-pass tests

The same source-test infrastructure may express expected successful checking,
artifact production, or selected semantic metadata.

## 6. Workspace catalog composition

Source descriptors join runtime descriptors at WorkspaceTestCatalog:

~~~text
runtime catalogs -------+
                        +--> WorkspaceTestCatalog --> TestPlan
source descriptor index-+
~~~

They remain separate execution mechanisms after planning.

## 7. Common behavior

Source tests participate in stable TestId, filtering, structured outcomes,
history, and terminal/JSON/JUnit/IDE reporting.

This lane is especially important for attribute applicability, invalid test
signatures, registration conflicts, generic constraints, typed dispatch,
reflection authority, and property-generation metadata.
