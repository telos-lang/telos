# Compile-time and diagnostic testing

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Source/toolchain category

Compile-fail tests are not runtime artifact tests. A case whose expected outcome
is compilation failure cannot require that failed compilation to emit a runtime
catalog.

Archon discovers source cases before the compiler invocation.

**TEST-SOURCE-PRE-ARTIFACT.** Source-test discovery and identity do not depend on
successful runtime artifact production.

## 2. Conventional source fixtures

The current conventional source-test tree is:

~~~text
tests/source/**/fixture.toml
~~~

A fixture descriptor defines its source inputs and expected compile/check
outcome. If this physical convention is changed, the package/toolchain owner
must define the replacement deterministically.

## 3. Descriptor

Conceptually a source-test descriptor carries TestId, SourceLocation, fixture
inputs, compile-test kind, tags/policy where applicable, and structured expected
diagnostics.

The actual representation normally lives in Archon/compiler data rather than a
runtime Telos value.

## 4. Structured matching

Primary diagnostic matching uses diagnostic identity/code, primary source
span/anchor, optional related diagnostics, and optional structured evidence.
Human wording is secondary.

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
