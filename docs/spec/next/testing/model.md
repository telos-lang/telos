# Testing semantic model

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Structural ontology

The common testing model keeps these identities distinct:

~~~text
Package
    ownership and CLI/workspace selection scope

TestTarget
    compilation/execution boundary

Module
    namespace/source-graph node belonging to a target

StaticTest
    compiler-known registration over a canonical declaration

DynamicTest
    runtime-created child below a selected runtime parent
~~~

A package may own several test targets. A target may own several modules. A
module may contribute several static tests. None of those relationships is an
identity equivalence.

## 2. Static declaration pipeline

A source test follows:

~~~text
testable target
    |
canonical module graph
    |
source callable
    |
canonical declaration
    |
typed registration attributes
    |
frozen TestRegistration
    |
    +---------------------------+
    |                           |
public TestDescriptor      private TestEntry
(observational)            (execution authority)
    |                           |
    +-------------+-------------+
                  |
               artifact
~~~

The descriptor is safe to enumerate. The private entry is compiler/runtime
authority and is not generally reflected.

## 3. Static topology, dynamic execution

Registration fixes test identity, owning target and module provenance, callable
target identity, test kind/engine, source identity, static policy
contributions, tags, and execution-entry association.

The body remains ordinary runtime Telos code.

**TEST-FROZEN-TOPOLOGY.** A published artifact's static test topology does not
change during execution.

## 4. Test categories

The common model distinguishes:

~~~text
runtime
    unit
    integration
    property and other library-owned runtime kinds

source/toolchain
    compile-pass
    compile-fail
    diagnostic/conformance fixtures
~~~

Unit and integration describe target relationship. Property, snapshot, and
similar names describe test kind. These axes are independent.

Runtime tests require a successfully built executable artifact. A compile-fail
test cannot depend on such an artifact.

## 5. Dynamic tests

Explicit dynamic suites remain useful for generated scenarios. Dynamic children:

- do not mutate the static artifact catalog;
- receive runtime identities beneath a selected parent;
- may not be independently selected before their parent begins;
- emit the common event model.

Dynamic execution is not a replacement for static registration.

## 6. Outcome model

The common runtime outcome family includes:

~~~telos
data TestOutcome {
  Passed(_ PassedTest),
  Failed(_ TestFailure),
  Skipped(_ SkippedTest),
  TimedOut(_ TimedOutTest),
  Crashed(_ CrashedTest),
  Cancelled(_ CancelledTest),
}
~~~

**TEST-RESULT-STRUCTURED.** A canonical outcome exists as structured data before
terminal, JSON, JUnit, or IDE rendering.

## 7. Configuration precedence

Effective runtime policy resolves in this order:

~~~text
library/test-kind defaults
    <
project/profile defaults
    <
declaration policy contributions
    <
CLI/TestPlan overrides
~~~

A layer may reject an override that violates a semantic invariant.

## 8. Separation of powers

These remain separate:

~~~text
topology authority
    package/module toolchain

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
~~~

Possessing one does not imply the others.
