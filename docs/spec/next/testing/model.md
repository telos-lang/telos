# Testing semantic model

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Static declaration pipeline

A source test follows this semantic pipeline:

```text
source callable
    |
    v
canonical declaration
    |
    +-- ordinary type checking
    |
    +-- typed registration attributes
    |
    v
frozen TestRegistration
    |
    +----------------------------+
    |                            |
    v                            v
public TestDescriptor       private TestEntry
(observational)             (execution authority)
    |                            |
    +-------------+--------------+
                  |
                  v
               artifact
```

The descriptor is safe to enumerate. The private entry is compiler/runtime
authority and is not generally reflected.

## 2. Static topology, dynamic execution

Registration fixes:

- test identity;
- callable target identity;
- test kind/engine;
- source identity;
- static policy contributions;
- tags;
- execution entry association.

The body remains ordinary runtime Telos code and may allocate, throw, use
fixtures, perform I/O, invoke proxies, or call other code subject to normal
language rules.

**TEST-FROZEN-TOPOLOGY.** A published artifact's static test topology does not
change during execution.

## 3. Test categories

The common model distinguishes at least:

```text
runtime tests
    ordinary/unit
    property
    snapshot or other library-owned runtime kinds

toolchain/source tests
    compile-pass
    compile-fail
    diagnostic/conformance fixtures
```

Runtime tests require a successfully built executable artifact. A compile-fail
test, by definition, cannot depend on such an artifact being emitted.

This distinction is important to Archon catalog composition.

## 4. Outcome model

The common runtime outcome family includes:

```telos
data TestOutcome {
  Passed(_ PassedTest),
  Failed(_ TestFailure),
  Skipped(_ SkippedTest),
  TimedOut(_ TimedOutTest),
  Crashed(_ CrashedTest),
  Cancelled(_ CancelledTest),
}
```

A specialized engine may retain richer internal states. Hypothesis, for
example, distinguishes `Falsified`, `Flaky`, `GaveUp`, and `Errored`.

**TEST-RESULT-STRUCTURED.** A canonical outcome exists as structured data
before terminal/JSON/JUnit rendering.

## 5. Runtime registration versus runtime suites

Source-declared static tests are preferred because they are catalogable before
execution.

Explicit dynamic suites remain useful for generated/integration scenarios.
They:

- do not mutate the static artifact catalog;
- receive runtime identities beneath an explicit dynamic parent namespace;
- may not be individually selectable before their parent begins;
- still emit the common event model.

## 6. Configuration precedence

Effective runtime policy resolves in this order:

```text
library/test-kind defaults
    <
project/profile defaults
    <
declaration policy contributions
    <
CLI/TestPlan overrides
```

A layer may reject an override that violates a semantic invariant.

## 7. Separation of powers

The following are deliberately separate:

```text
registration authority
    compiler-created attribute context

descriptive identity
    TestDescriptor / reflection

execution authority
    private artifact TestEntry

runtime context
    TestContext capability

dynamic interception authority
    Invocation / Proceed / Proxy capabilities
```

Possessing one does not imply the others.
