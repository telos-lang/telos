# Test plan to runtime execution protocol

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative implementation architecture for Telos NEXT**, established 2026-11-21.

This document specifies the semantic content of the host-to-runtime boundary.
The physical encoding may be an in-process API, VM launch structure, framed
binary payload, or other versioned transport.

## 1. Why a request protocol exists

A frozen TestPlan may span several artifacts and the source lane. The runtime
for one artifact receives only the selected entries assigned to that target.

The final protocol sends selection positively. The guest does not reconstruct
the plan from names, environment filters, or reflection.

## 2. Conceptual request

Equivalent content:

~~~text
TestExecutionRequestV1 {
    protocol_version
    run_identity
    artifact_identity
    target_identity
    root_seed
    selected: [
        {
            stable_test_id
            test_entry_id
            ordinal
            effective_runtime_policy
        }
    ]
}
~~~

Host-only policies such as external subprocess timeout enforcement may be
retained by Archon rather than serialized to guest code. The request carries
only runtime-visible policy required by the target.

## 3. Validation order

Before test initialization:

1. validate protocol version/capability;
2. validate loaded ArtifactIdentity;
3. resolve every stable TestId to the artifact descriptor;
4. verify the associated TestEntryId;
5. reject duplicates or malformed ordinals;
6. freeze guest-visible request state;
7. only then enter target/test initialization.

A failure in steps 1–5 is an infrastructure/protocol failure and no test body
starts.

## 4. Selected entries only

- **ARCH-TEST-PROTOCOL-POSITIVE-SELECTION.** The direct-entry protocol carries
  selected entries, not a list of names to exclude.

This removes the current need for ARCHON_TEST_DESELECT and prevents the guest
from accidentally running catalog entries absent from the plan.

After a restart, Archon constructs a new request containing only still-pending
planned instances.

## 5. Target initialization

Static listing never uses this execution request and therefore never runs target
initialization.

For execution, target/module initialization may occur before the first
TestStarted if the runtime architecture requires it.

Failure before any TestStarted is target initialization/infrastructure failure.
It is not attributed to an arbitrary planned test.

## 6. Event correlation

Every TestStarted and terminal event carries enough identity to correlate with:

~~~text
run identity
stable TestId
ordinal
target/artifact provenance where useful
~~~

The runtime need not expose TestEntryId in ordinary user-facing events, but the
host may retain it for protocol diagnostics.

## 7. Run and target events

The request may produce RunStarted/RunFinished or target-level lifecycle events
depending on transport granularity. Such events do not replace per-test terminal
accounting.

RunFinished includes or allows the host to verify planned/started/terminal
counts.

## 8. Capability/version negotiation

Artifacts or runtime launch metadata declare supported testing execution
capabilities, for example:

~~~text
LegacyHarnessV1
CatalogPlanningV1
DirectEntriesV2
~~~

Archon chooses the strongest mutually supported path. Unknown required protocol
versions fail closed.

Capability detection is explicit metadata, not heuristic inspection of stdout.

## 9. Compatibility environment adapter

During migration these existing host variables remain adapters:

~~~text
ARCHON_TEST_RUN
ARCHON_TEST_SEED
ARCHON_TEST_LIST
ARCHON_TEST_FILTER
ARCHON_TEST_DESELECT
ARCHON_TEST_EXCLUDE
~~~

They are not part of DirectEntriesV2 semantics.

ARCHON_TEST_EXCLUDE in particular is replaced by host-side reconstruction of
the remaining selected-entry request after abnormal termination.

## 10. Security/authority boundary

The guest cannot request arbitrary entry IDs not supplied by the host plan, and
a public RuntimeTestDescriptor cannot directly invoke its entry.

The private runtime entry resolver accepts only validated IDs against the
loaded artifact and request. Current artifacts realize that boundary with
`TEST_ENTRIES` schema V1: the public V2 catalog identifies `TestEntryId`,
while the private section carries the authenticated stable callable reference.

Direct-entry common lifecycle events are host-authoritative. Guest stdout is
ordinary output, including text that happens to use the legacy sentinel
spelling. Malformed or identity-mismatched structured lifecycle events fail the
protocol.

Subprocess direct entries transport lifecycle events and benchmark measurements
on separate Archon-owned control prefixes. Benchmark measurements are validated
against the selected StableTestId and kind before they are accepted.

## 11. Benchmark result transport

The execution adapter may return a typed benchmark measurement in addition to
ordinary completion. In-process/VM execution carries this directly in the host
API. Subprocess execution uses a dedicated versioned-control boundary separate
from guest stdout and from common lifecycle events.

A successful `Bench` entry must yield exactly one measurement; a non-benchmark
entry must yield none. Duplicate, malformed, wrong-TestId, missing-on-success,
or measurement-on-failure payloads are protocol errors.
