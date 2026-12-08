# IASR-E001 — local projection baseline

## Question

Does current LANG005 eliminate canonical Data construction when a small immutable local is used only through proven component projections?

## Purpose

E001 is the minimum positive control for IASR. Every later experiment depends on this mechanism remaining correct after containment repairs.

## Cases

1. one-leaf Data, one projection;
2. two-leaf Data, multiple projections;
3. ephemeral constructor-to-projection;
4. generic/phantom exact Data;
5. one projection plus one whole-value boundary to verify rematerialization.

Represented Data is excluded from this positive control; E009 owns that boundary.

## Structural expectations

Enabled, projection-only local:
- planner outcome Virtualize;
- no ConstructData for the local construction;
- component reads become GetLocal;
- virtual leaf scratch is reserved/released through ordinary frame lifetime.

Disabled:
- canonical ConstructData emits/executes;
- component reads use canonical Data projection.

Projection + one whole-value boundary:
- local may remain virtual before the boundary;
- one canonical materialization is emitted at the whole-value consumer;
- earlier projections remain leaf reads.

## Qualification

Compare enabled/disabled semantic result and bytecode/counter structure. Timing is not part of E001 acceptance.

## Status

DESIGNED / NOT RUN against the current checkpoint.
