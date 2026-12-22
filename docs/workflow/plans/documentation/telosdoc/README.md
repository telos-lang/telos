# Telosdoc documentation system

> [T0237 — Qualify and promote TelosDoc source documentation](../../../tasks/open/docs.telosdoc-source-promotion.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Planning workspace — const-data / feat/const-data / d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8 (dirty checkout).

## Mission

Make Telosdoc a coherent developer-facing documentation system: self-contained API contracts in source, structured documentation metadata where appropriate, checked examples, reliable generated documentation, and compiler/tooling integration for machine-actionable API state.

The contributor-facing content and style standard lives in [`docs/dev/telosdoc`](../../../../dev/telosdoc/README.md). This planning workspace owns implementation requirements for the documentation pipeline and metadata model; it does not replace the style guide.

## Current baseline

The current Telosdoc parser recognizes `@param`, `@typeparam`, `@return`/`@returns`, `@raises`/`@throws`, and `@see`, together with example modes `run`, `no_run`, `compile_fail`, and `ignore`.

The accepted extension direction is:

```text
Telosdoc:
  @since <version>

Declaration attributes:
  @deprecated(...)

Not added:
  @experimental
  Telosdoc @deprecated
```

`@since` records publication provenance and belongs to documentation metadata. Deprecation must be a declaration attribute because it affects diagnostics, completion, navigation, generated documentation, and potentially compatibility tooling.

## Reading order

1. [Decisions](DECISIONS.md)
2. [Priority declarations](analysis/priority-declarations.md)
3. [Planned source comments](source/README.md)
4. [Active WIP staging](work/README.md)
5. [Editorial review](analysis/editorial-review.md)
6. [Completion review](analysis/completion-review.md)
7. [Production migration map](analysis/migration-map.md)
8. [Metadata architecture](architecture/metadata.md)
9. [Implementation packages](implementation/README.md)
10. [Checkpoints](checkpoints/README.md)
11. [Verification](verification/README.md)
12. [Open questions](QUESTIONS.md)
13. [Status](STATUS.md)

## Authority

`docs/spec` remains normative language authority. `docs/dev/telosdoc` defines contributor documentation style. This workspace is implementation planning only. Any declaration-attribute semantics that require language ratification must be promoted through the appropriate specification/decision process before production implementation.