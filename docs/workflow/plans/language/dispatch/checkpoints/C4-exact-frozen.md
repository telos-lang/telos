# C4-exact-frozen: Exact arm capabilities and immutable snapshots

Status: partial implementation; dependency: C3.

## Implementation
Land descriptor-only tables with acquisition separation atomically; implement Method/BoundMethod/DynamicMethod, Instantiated, frozen/unbound/erased types, Behavior.acquire and frozenFamily refinement; owner/holder, exact scope, whole-pack least selection and immutable inventory; migrate legacy method families and Behavior >>. Validate authorized composition; builder names gated.

## Exit gate
No descriptor execution, correct exact rest scope, frozen vs live publication, receiver subclass cannot rediscover arms, checked erasure, GC roots, source-free captured identity where admitted.

## Receipt template
- HEAD / dirty state / affected crates and Universe files:
- Normative rules and type IDs covered:
- Implementation and migration commits:
- Commands, exit codes, evidence paths:
- Remaining blockers / docs/tasks tickets:
- Review decision: not started / blocked / passed.

## Partial implementation receipt

See [root observational reflection slice](../../../../logs/planning/language/dispatch/journal/2026-11-30-root-reflection.md). The relevant declaration/native gateway tests pass; this checkpoint remains open.

See also [descriptive reflection and exact acquisition](../../../../logs/planning/language/dispatch/journal/2026-11-30-descriptive-reflection-acquisition.md): descriptor-only table/route APIs and initial selector-scoped acquisition landed; initial focused tests pass. Additional effectiveMethods regression fails on Pack signature reification; GC gate is not green. Exit gate remains open.

### Pack descriptor and fixed-G Message receipt

See [2026-11-30 Pack and Message implementation](../../../../logs/planning/language/dispatch/journal/2026-11-30-pack-message-g.md). Inherited effective table regression is now green, and both Message tests passed. Full checkpoint remains open; no artifact or conformance certification claimed.
