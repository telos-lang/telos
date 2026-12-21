# C5-reflection: Runtime typing, structural and metadata reflection

Status: partial implementation; dependency: C4.

## Implementation
Complete all U6/U7 declarations, canonical type descriptor variants, binder identities, generated/module holders, type value operations and viewer-scoped structural/metadata projections; align MethodTable/DynamicRoute observational signatures, root methodFor; canonical fingerprint, reification and cache authority; reconcile metadata handles and unsupported provisional APIs.

## Exit gate
Every descriptor variant and metadata handle round trip where allowed, viewer negative tests, no raw class fallback, alpha normalization, singleton admission, structural requirements and variants; source/native parity.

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
