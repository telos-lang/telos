# Implementation execution map

This directory is for execution guidance after planning approval. It is not a duplicate source tree.

## Batch discipline

Every implementation batch should record:

- checkpoint/task ID;
- exact files modified;
- semantic invariant being established;
- concurrent dirty-tree files explicitly left untouched;
- focused tests;
- blocked tests and causes;
- generated artifacts changed, if any.

## Proposed execution batches

### B0.1 — LocalType compile closure

Patch the five confirmed non-exhaustive consumers with operation-correct intersection handling.

### B0.2 — LocalType consumer audit

Classify every `LocalType::Union` site and close justified intersection behavior. Add proof-local round-trip tests.

### B0.3 — TypeData/TypeNode consumer audit

Classify union-only semantic/runtime consumers. Add only required intersection behavior.

### B1.1 — Static result-domain architecture

Implement the chosen general value↔kinded operational transition and portable encoding.

### B1.2 — Static algebra composition

Remove TypeIntersection-specific lane coupling and add nested/application/local/branch tests.

### B2.1 — Algebra/property verification

Expand intersection laws and TypeForm equality/hash property coverage.

### B2.2 — Dispatch authority regressions

Add non-interception tests for union/intersection/hash/trait/conditional routes.

### B3.1 — Semantic/proof artifact closure

Version/validate/round-trip/relocate all intersection representations.

### B3.2 — Reflection closure

Descriptor materialize/project round trips, authority, closedness and resource limits.

### B4.1 — Testability matrix

Document and test each runtime membership representation.

### B4.2 — Membership surface agreement

Cross-check is/pattern/handler/TestOf/reflection/static semantics.

### B5.1 — Executable compatibility

V24–V27 schema/ABI/stack/codec matrix.

### B5.2 — Source-denied certification

Fresh V26/V27 execution after final relevant schema/source changes.

### B6.1 — Performance/resource audit

Instrument budgets, relation calls, allocation, cache behavior.

### B6.2 — Integration packages

Run http/parser/ecom; attribute failures.

### B6.3 — Final generation/cleanup

Regenerate native surface/Universe, remove diagnostics, rerun all completion gates.

## Patch rule

Do not bundle unrelated collection/callable/matching fixes into a type-system patch unless they are proven blocking dependencies and explicitly recorded as such.
