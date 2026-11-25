# Transitional generic binder classification

This is an implementation transition towards TDR-0095, not an amendment to the
accepted long-term domain model. Compatibility kind spellings are retained
until the domain-model cutover. The eventual default for kinded labeled
capture is LabeledTypePack; the existing RecordFields default remains active
until canonical bootstrap, static definitions, constructor application and
source migration are ready.

- Expansion syntax selects the captured argument lane.
- A variadic inline classifier classifies each captured element.
- A where kind fact on a variadic binder selects its aggregate kind.
- Single binders retain inline/where classifier agreement.
- The aggregate kind must be compatible with the capture lane before binder
  identity is interned. Equivalent facts may repeat; conflicting facts and
  unknown binder subjects are errors.
- RecordFields is a distinct structural row domain, not a conversion from
  ordered labeled packs. Use explicit `where Rs: RecordFields` for row capture.
- Kind facts are header classification, not implementation applicability
  predicates.
- Do not infer aggregate kinds from bodies or owner grammar.
- Selector-row variadic capture and the full TDR-0095 value-pack redesign
  are out of scope. Existing trait record-row restrictions remain.
- Static value-pack and runtime rest semantics are separate from kinded
  binder defaults. Value-classified row legality requires a separate audit.

Cutover gates: bootstrap/final binder identity agreement, static parameter
domain consistency, constructor application verification, explicit source
migration (including phantom rows), producer/canonical-image compatibility,
incremental kind-only edits and historical identity restoration, and
source-oriented signature rendering.
