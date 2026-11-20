# Classification, collection, coverage, and targeting

Status: **candidate library specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Events/classification

Properties may record semantic labels:

```telos
event(#unicode)

classify(value.isEmpty, as: #empty)
classify(value.size > 100, as: #large)
```

These update property statistics and do not themselves fail the property.

## 2. Collection

A `collect(value)`-style facility groups observed values/keys for distribution
reporting.

Implementations must enforce cardinality/memory limits so arbitrary generated
values cannot create unbounded reporting state.

## 3. Required coverage

A property may require a minimum valid-example frequency:

```text
requireCoverage(#negative, atLeast: 0.10)
```

Coverage excludes discarded attempts.

A required coverage condition that is not met produces a structured property
health failure, not a silent pass.

## 4. Targeting

A `target(score)` facility may guide search toward interesting objective
values.

Targeting:

- affects search preference;
- does not replace assertions;
- is deterministic under an engine/version/seed;
- records summary data in the property result.

## 5. Reporting

Classification/coverage/target summaries are structured Hypothesis result data
emitted through common test events.

Archon renders them rather than reconstructing them from stdout.
