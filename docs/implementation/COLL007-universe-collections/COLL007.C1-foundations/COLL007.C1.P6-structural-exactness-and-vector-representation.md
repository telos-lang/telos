---
id: COLL007.C1.P6
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_PASS
---

# P6 — Structural exactness and vector representation

Worktree const-data, branch feat/const-data, HEAD d7cde8d1c, dirty concurrent
callable/dispatch/artifact/semantic work. No commits, no intentional edits
to the executable schema or dispatch publication infrastructure.

## Production VM changes

Move semantic_same into vm/exactness.rs. One explicit worklist traverses
recursive sums, Option payloads, frozen storage, Tuple, Record, Pack and
product data. Sum exactness checks runtime case identity, retained exact
application identity across metadata pools, then logical slots. Nullary
constructors are allocation-identity-free. Object-stratum components
stop at handle identity. Existing same-bits and unequal immediate fast
paths remain; a single-payload sum chain does not need to grow the pending
worklist. Equal specialization IDs avoid repeated type graph comparison.

Root original operands and temporarily root represented component
results before counterpart reads, restoring roots on success/error.
Representation-read failures now propagate rather than silently
reporting unequal. No public dispatch is introduced by comparing sum
payloads. Ordinary equality/hash behavior was not migrated here.

Legacy unspecialized sums compare only with equally unspecialized
same-case values, not with typed specializations. This compatibility
path does not prove missing generic evidence. Compressed Option compares
depth and the retained outer application without iterating depth;
underlying payload exactness is recursive. Intermediate nested
specialization evidence remains an independently reproduced representation
defect (TASK-0455); exactness is not fully certified for such values.

## Tests

- Native exactness: four pass (20,000-deep independent sum chains,
  phantom type distinction, mixed frozen-storage/sum/Option after GC,
  compressed maximum wrapper depth).
- Native dense storage: four pass after final production edits.
- ADT execution: 12 selected, 9 passed, 3 failed at generated variant
  getter admission with missing semantic callable metadata. Updated
  obsolete allocation-identity expectations for payload and nullary
  variants, plus scenario expectation. No blanket getter metadata bypass.
- Expanded generic source exactness fixture: one selected, one passed
  after production worklist optimization. Includes direct vs generic
  constructors, phantom argument distinction, recursion, Option and GC.
- Explicit ignored TASK-0455 regression: one selected, one failed
  because outer Option<Any> wrapping erases distinct inner Option<Int>
  vs Option<Any> evidence. The ignored failure remains visible when
  explicitly selected.
- Actual CLI checked storage fixture: one selected, one failed after
  88.84s. Same 31 semantic diagnostics as P5; fixture did not execute.
  No semantics relaxed. The live-source CLI built successfully.

## PersistentVector source draft

Adapt the planning source in place without removing earlier draft
algorithm improvements. Replace ordinary class under Value with private
product data using four slot-only components; public empty factory and
private normalized-state factory; import dense_storage. Document why
canonical trie/tail geometry is uniquely determined by logical length
and ordered elements. Add exactness fixtures for independent construction,
append/pop, update/revert, radix boundaries, empty phantom applications,
and shared vs distinct mutable payloads.

The draft is not installed in Universe. No source execution of these
new PersistentVector fixtures is claimed. Promotion requires slot-only
component privacy end-to-end, verified exact native storage application
retention, and proof of logical exactness. R001/R006/R003 and artifact
portability remain open. No release/full workspace certification.

## Atomic blockers

- TASK-0453 generated variant getter callable metadata.
- TASK-0454 slot-only data component projection privacy.
- TASK-0455 nested compressed Option exact specialization evidence.
- TASK-0456 attribute live Universe source diagnostics blocking storage.
Task registry validate/index check passed (456 tickets).

## Final focused verification

Product data exactness and the migrated nullary constructor scenario both
passed (one selected in each invocation). Total 20 positive selected test
invocations (19 distinct passing tests, one generic test rerun), 5 negative
observations (3 getter tests, 1 storage CLI test, 1 explicitly ignored
nested Option repro). Rustfmt check on new exactness module and changed
Rust test files passed; scoped git diff --check passed. Test execution
may refresh the tracked Universe artifact through the existing artifact
store; it is dirty, and was not manually reverted or staged.
