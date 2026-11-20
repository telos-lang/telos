# Compile-time and diagnostic testing

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Source/toolchain category

Compile-fail tests are not runtime artifact tests.

A test whose expected outcome is compilation failure cannot require the failed
compilation to emit a runtime `RuntimeTestCatalog`.

Archon discovers these cases from source/fixture metadata before invoking the
compiler.

## 2. Descriptor

Conceptually:

```telos
data ExpectedDiagnostic(
  code: Symbol,
  primary: ExpectedSourceSpan,
  related: List<ExpectedRelatedDiagnostic>,
)

data CompileTestDescriptor(
  id: TestId,
  source: SourceLocation,
  fixture: SourceFixture,
  expected: List<ExpectedDiagnostic>,
)
```

The actual descriptor will normally be an Archon/compiler data structure, not a
runtime Telos value.

## 3. Structured matching

Primary matching uses:

```text
diagnostic code
primary span/anchor
optional related diagnostics
optional structured evidence categories
```

Exact human wording is secondary.

## 4. Compile-pass tests

The same source-test infrastructure may express expected successful checking,
artifact production, or selected semantic metadata.

## 5. Common reporting

Compile/source tests still participate in:

```text
TestId
common filtering
common structured outcome
test history
JSON/JUnit/terminal reporting
```

They simply execute through the compiler/toolchain lane rather than the runtime
entry table.

## 6. Priority cases

This lane is especially important for testing:

- attribute applicability;
- invalid test/property signatures;
- registration conflicts;
- associated/generic constraints;
- typed dispatch ambiguity;
- proxy surface violations;
- reflection authority boundaries;
- `Arbitrary` derivation errors;
- invalid property-generation metadata.
