# Modular planning workspaces

`docs/plans/` is an experimental workspace for repository-grounded architectural planning, probes, evidence, and implementation decomposition before or alongside promotion into the canonical implementation-record hierarchy.

## Authority boundary

- `docs/spec/` remains normative language authority.
- `docs/implementation/` remains the canonical home for numbered implementation programs, checkpoints, plans, and lifecycle metadata.
- `docs/plans/` is a planning/research workspace. It may contain richer modular investigation artifacts, executable probes, scripts, raw evidence, and evolving architecture notes.

When implementation is authorized, promote or link the accepted execution plan into `docs/implementation/` using its required program/checkpoint identifiers. Do not make `docs/plans/` a competing lifecycle authority.

## Recommended workspace shape

Each substantial plan gets one dedicated directory:

    docs/plans/<topic>/
      README.md
      STATUS.md
      DECISIONS.md
      QUESTIONS.md
      analysis/
      architecture/
      checkpoints/
      verification/
      probes/
      scripts/
      evidence/
      journal/

Optional topic-specific directories such as `collections/` are encouraged when they improve navigation.

## File roles

- `README.md` — mission, scope, reading order, architecture summary.
- `STATUS.md` — current phase, blockers, completed planning work, next boundary.
- `DECISIONS.md` — settled planning decisions, ratification-needed decisions, experimental hypotheses.
- `QUESTIONS.md` — unresolved issues ordered by leverage.
- `analysis/` — repository facts and requirements; distinguish observed facts from recommendations.
- `architecture/` — durable design contracts and cross-layer ownership.
- `checkpoints/` — bounded semantic/evidence milestones, not arbitrary task lists.
- `verification/` — correctness/performance matrices and evidence requirements.
- `probes/` — narrow research programs; not permanent product tests.
- `scripts/` — reproducible evidence/model tooling.
- `evidence/` — raw/derived outputs. Preserve blocked and negative results.
- `journal/` — dated planning logs, discarded hypotheses, and handoff notes.

## Planning rules

1. Record branch, exact HEAD, and dirty-tree context.
2. Read current source/specification before making architecture claims.
3. Keep language semantics, repository reality, implementation architecture, and current execution state distinct.
4. Put collection/domain policy in source when feasible; lower layers should expose reusable mechanisms.
5. Make semantic blockers explicit rather than hiding them inside implementation tasks.
6. Define verification before implementation decomposition.
7. Keep failed probes and negative performance results.
8. Re-run evidence scripts before implementation on an active branch.

The first workspace using this scheme is `universe-collections/`.

Active performance workspaces include [`optimization/`](optimization/README.md) for the broad optimization program and [`runtime-opt/`](runtime-opt/README.md) for the Ecom-driven guest-runtime execution decomposition.

## Current compiler performance execution program (2026-12-05)

[Semantic compilation next wave](semantic-compilation-next-wave/README.md) coordinates the residual semantic and compilation implementation slices across OPT, SCO, SBUD and ARTF003; it does not supersede canonical implementation lifecycle records.


## Data optimization evaluation workspace (2026-12-06)

[Evaluate Data optimization](evaluate-data-opt/README.md) decomposes the next transparent-product optimization wave into namespaced planned tickets under `docs/workflow/tasks/planned/evaluate-data-opt/`. It treats existing LANG005 scalar replacement as the substrate, prioritizes call-boundary/materialization evidence, and requires a re-profile after the first compiler wave before residual representation work is authorized.
