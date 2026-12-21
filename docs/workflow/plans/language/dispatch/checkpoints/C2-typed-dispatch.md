# C2-typed-dispatch: Typed sites, Message and checked boundaries

Status: partial implementation; dependency: C1.

## Implementation
Separate caller Site A/R from declared/selected arm, preserve exact Sel and fixed G; implement typed Any send, Message and compiler understands; capture correct world, prove compatible publication; centralize checked boundary catalogue including native/erased/dNU/bilateral results. Audit ProvenCallSiteSpec and checked site codec.

## Exit gate
Direct versus reflective send equivalence; cold/warm result checks, no fallback, forged site and corrupt artifact fail closed, world flow guards; no typed dNU.

## Receipt template
- HEAD / dirty state / affected crates and Universe files:
- Normative rules and type IDs covered:
- Implementation and migration commits:
- Commands, exit codes, evidence paths:
- Remaining blockers / docs/tasks tickets:
- Review decision: not started / blocked / passed.

### Pack descriptor and fixed-G Message receipt

See [2026-11-30 Pack and Message implementation](../../../../logs/planning/language/dispatch/journal/2026-11-30-pack-message-g.md). Inherited effective table regression is now green, and both Message tests passed. Full checkpoint remains open; no artifact or conformance certification claimed.
