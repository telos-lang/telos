# Testing semantic model

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

Detailed identity semantics live in
[identity-and-selection.md](identity-and-selection.md).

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

TestInstance
    one run + TestId + ordinal execution

DynamicTest
    runtime-created child below a selected runtime parent
~~~

A package may own several targets. A target may own several modules. A module
may contribute several static tests. One static TestId may have several
TestInstances in a run. None of those relationships is identity equivalence.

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

Registration fixes stable TestId, owning target/module provenance, callable
identity, test kind/engine, source identity, static policy contributions, tags,
and execution-entry association.

The body remains ordinary runtime Telos code.

**TEST-FROZEN-TOPOLOGY.** A published artifact's static test topology does not
change during execution.

## 4. Test categories

The common model distinguishes:

~~~text
runtime target relationship
    unit
    integration

runtime test kind
    ordinary
    property
    snapshot or other library-owned kind

source/toolchain
    compile-pass
    compile-fail
    diagnostic/conformance fixture
~~~

Unit/integration and property/snapshot are independent axes.

Runtime tests require a successfully built executable artifact. A compile-fail
test cannot depend on such an artifact.

## 5. TestInstance and dynamic children

A TestInstance is one planned execution of a stable TestId under one run and
ordinal. Events/failures use instance identity.

Explicit dynamic suites remain useful for generated scenarios. Dynamic children:

- do not mutate the static artifact catalog;
- receive runtime identities beneath a selected parent;
- may not be independently selected before their parent begins;
- emit the common event model.

Dynamic execution is not a replacement for static registration.

## 6. Outcome model

The common outcome family includes Passed, Failed, Skipped, TimedOut, Crashed,
and Cancelled structured variants.

**TEST-RESULT-STRUCTURED.** A canonical outcome exists as structured data before
terminal, JSON, JUnit, or IDE rendering.

## 7. Configuration precedence

Effective runtime policy resolves:

~~~text
library/test-kind defaults
    <
project/profile defaults
    <
declaration policy contributions
    <
CLI/TestPlan overrides
~~~

A layer may reject an override violating a semantic invariant.

## 8. Separation of powers

~~~text
topology authority
    package/module toolchain

registration authority
    compiler-created attribute context

descriptive identity
    TestDescriptor / reflection

execution authority
    private artifact TestEntry

runtime authority
    TestContext for one TestInstance

dynamic interception authority
    Invocation / Proceed / Proxy capabilities
~~~

Possessing one does not imply the others.
