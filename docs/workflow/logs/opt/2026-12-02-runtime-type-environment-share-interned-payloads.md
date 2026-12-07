# Runtime type environments — share arena and interner payload

Date: 2026-12-02
Subplan: [OPT-T30](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED

## Problem

The environment registry held full copies of the immutable RuntimeTypeEnvironment in its indexed vector and hash-map key. Nonempty boxed binding arrays and stable parameter identities therefore had duplicate owned storage.

## Implemented change

`telos-core/src/typing/environment.rs::RuntimeTypeEnvironmentRegistry` now stores Arc<RuntimeTypeEnvironment> in both the vector and the interner key. The hash/equality contract remains structural; lookups borrow the underlying environment, and IDs and the public get/intern behavior are unchanged. New ID allocation uses a checked conversion rather than silent u32 truncation.

## Verification

[Source/build provenance](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/provenance.txt). Exact `typing::environment::tests::test_type_environment_interning_and_lookup` on the instrumented debug test executable: [1 passed, exit 0](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/opt-environment-test.log). The test checks identical interning, parameter lookup, expected arena cardinality and pointer equality of the indexed and hash-key payload.

| Property | Before | After |
|---|---|---|
| Independently owned payload per canonical nonempty entry | 2 | 1 |
| Canonical environment ID per identical binding | 1 | 1 |

This is a storage-ownership improvement, not a measured net byte reduction; Arc headers and refcount operations have costs. Registry remains append-only and no general reclamation or dynamic-type resource policy is established. Guest/host RSS measurements and long-running novel-type tests remain pending.
