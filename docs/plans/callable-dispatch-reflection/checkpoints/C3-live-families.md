# C3-live-families: Source callable and live capabilities

Status: planned; dependency: C2.

## Implementation
Implement Family, UnboundFamily, AssociatedFamily, DynamicFamily, AnyFamily and Function/Closure typing; canonical spec and viewer, static bound identity and materialization, typed getters/setters, module/constructor/variant paths, contextual single-selector conversion. Migrate old Dynamic API callers. Parser/semantic/VM/artifact vertical slice for each reference form; implement ratified bound Family restriction per typed-callables.md §3.

## Exit gate
Positive exact types and negative selector/visibility/variance tests; live replacement, once-evaluation, associated/module distinction, closures, const evaluator and static artifact parity, checked erased wrapper narrowing. Restriction additionally requires non-expansion tests across exact/rest scopes, optional absence and incompatible required contracts, closed subtype invariance, static materialization, reflection, Function erasure and subsequent narrowing.

## Receipt template
- HEAD / dirty state / affected crates and Universe files:
- Normative rules and type IDs covered:
- Implementation and migration commits:
- Commands, exit codes, evidence paths:
- Remaining blockers / docs/tasks tickets:
- Review decision: not started / blocked / passed.
