# Static reachability and short-circuit authorization

Status: implemented / focused-tested. C1 and TASK-0458 remain open.

## Implementation

- CheckedStaticBody publishes the difference between skipped-unreachable
  and reached statement ranges, as an explicit checker product.
- Checked-body semantic fingerprints include the new reachability set.
  Canonical lowering skips certified unreachable statements and does not
  select an unreachable tail as the block result. Missing expression
  authority remains an error. Static iteration paths conservatively retain
  existing lowering because reachability is not yet per-iteration scoped.
- Canonical short-circuit lowering accepts absent dispatch (existing
  structural path) or the primary instance-side canonical Bool.and/Bool.or
  callable with the exact selector and no conditional/trait dispatch.
- Restored combined proof/membership condition and guaranteed-return
  unreachable tail in the source-denied descriptor package fixture.
  Both definitions are published and their specialized results verified.

## Evidence

- Expanded source-denied descriptor integration: 1 PASS
  (/tmp/telos-c1-reachability-short-circuit.log).
- Checked static-body fingerprint regressions: 3 PASS, including new
  reachability authority mutation test
  (/tmp/telos-c1-reachability-fingerprint.log).
- Static-definition body suite: 15 PASS
  (/tmp/telos-c1-reachability-regressions.log).
- git diff --check PASS; 17 pre-existing staged entries preserved.

## Remaining

Implicit kinded branch joins still lack a kind-aware checked result
product. Scoped static-iteration reachability and unreachable expression
branches require additional coverage. General computed static application
arguments, kinded-to-descriptor result adaptation, portable definition
matching and structural runtime reification remain open. No schema change
or fresh full-Universe build in this continuation.
