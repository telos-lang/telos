# Telosdoc implementation packages

This directory translates the reviewed Telosdoc WIP into production-grade
implementation work. It does not modify production source.

## Packages

| Package | Purpose | Production dependency |
| --- | --- | --- |
| [`wave-a-prerequisites.md`](wave-a-prerequisites.md) | Canonical `Any`, `Object.identityHash`, and `Behavior.superclass` corrections required before foundational docs are truthful. | Required before Wave A promotion. |
| [`wave-b-prerequisites.md`](wave-b-prerequisites.md) | Typed Bool conditional signatures and sacred/ordinary dispatch parity. Broad Hash cleanup explicitly separated. | Required before Wave B promotion. |
| [`wave-c-prerequisites.md`](wave-c-prerequisites.md) | `intrinsic trait`, Family reflection typing, interception precision, and canonical SelectorPattern surface. | Required before Wave C promotion. |
| [`lifecycle-metadata.md`](lifecycle-metadata.md) | `@since` documentation provenance and declaration-level `@deprecated` lifecycle metadata. | Independent of first-wave content promotion. |
| [`promotion-validation.md`](promotion-validation.md) | A→E production sequencing, exact repository gates, scratch artifact policy, patch audits, and final certification. | Governs every production promotion pass. |
| [`change-register.md`](change-register.md) | Compact A1–E1/M1–M7 implementation inventory with scope holds and ownership. | Day-to-day execution tracker. |
| [`HANDOFF.md`](HANDOFF.md) | Exact next production slice: A1 canonical `Any` ownership, proof obligations, stop conditions, and gate commands. | Start here when production implementation is authorized. |

## Execution dependency graph

```text
Wave A prerequisites
  A1 canonical Any
  A2 identityHash split
  A3 superclass typing
        |
        v
  Wave A documentation

Wave B prerequisite
  typed Bool branch surface
        |
        v
  Wave B documentation

Wave C prerequisites
  intrinsic traits
  Family optional reflection
  interception/provenance precision
  SelectorPattern canonical API
        |
        v
  Wave C documentation

Wave D documentation
  documentation-only

Wave E documentation
  documentation-only

Lifecycle metadata
  independent stream; no fabricated first-wave provenance
```

## Non-negotiable scope boundaries

- Do not apply `work/shadow-universe/all-waves.patch` blindly.
- Refresh each shadow immediately before its production wave.
- Implement semantic prerequisites before copying comments that depend on them.
- Waves D and E remain documentation-only unless a separately reviewed defect is discovered.
- The broad conditional/inherent `Hash` cleanup is not part of the Bool/Telosdoc patch.
- List mutation visibility remains unspecified until separately ratified.
- Future settlement/subscription ownership remains conservative until separately ratified.
- Lifecycle metadata implementation does not justify inventing release provenance.

## Primary handoff artifacts

Source-shaped proposed files and patches:

`../work/shadow-universe/`

Promotion-readiness/blocker analysis:

- `../work/reviews/blocker-audit.md`
- `../work/reviews/first-wave.md`

Contributor-facing writing rules:

`../../../../../dev/telosdoc/README.md`

## Production start procedure

Before touching production source:

1. read `promotion-validation.md`;
2. capture dirty-worktree baseline;
3. select one wave/prerequisite slice only;
4. re-read current production files because parallel work may have changed them;
5. refresh/reconcile the corresponding source shadow;
6. implement the prerequisite slice;
7. run its focused semantic/native/artifact gates;
8. promote the documentation-only portion;
9. run Telosdoc and real-Universe documentation gates;
10. record exact evidence before moving to the next wave.

## Completion definition

The planning phase is implementation-ready when:

- every semantic blocker has a production owner and test gate;
- source-shaped A–E migration patches exist;
- documentation-only waves are mechanically proven comment-only;
- lifecycle metadata has a bounded v1 syntax/artifact/diagnostic design;
- the production runbook prevents generated-artifact/worktree contamination;
- unresolved policy questions are explicit rather than hidden in prose.

Those conditions are now satisfied by this directory and the referenced WIP.