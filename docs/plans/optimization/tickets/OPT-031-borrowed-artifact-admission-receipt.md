# OPT-031: Borrow artifact bytes and reuse validated admission

Priority: P0–P1 | State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending OPT-010) | Parent: [OPT-017](OPT-017-artifact-io-and-validation-reuse.md)

Dependencies: OPT-010 for copy/decode counters; coordinate OPT-008.

## Problem and source evidence

Immutable dependency and target bytes are copied before admission, then the target is parsed again.

`telos-core/src/modules/package_executable.rs`: `load_package_telosc_from_bytes` copies blobs for package-set admission and constructs target loading state afterward.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Accept borrowed or shared immutable inputs at the admission boundary and return a target receipt carrying validated project/digest, producer/schema/profile, capabilities and dependency-prefix/policy identity.

## Invariants

Bind receipts to the in-process admitted generation and exact immutable bytes. Preserve validation budgets, identity checks and rollback.

## Acceptance criteria

Count payload copies and parses, compare admitted target behavior, and reject altered bytes, wrong policy/prefix, malformed wire and failed admission with no published receipt.

## Non-goals

No globally trusted serialized receipt, validation bypass or mutable artifact sharing.
