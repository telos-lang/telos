# IASR acceptance criteria

## Correctness gates

No architecture/ticket is accepted while any enabled transformation has a known semantic divergence.

C0-C4 containment must be qualified before broad performance claims.

## Local architecture acceptance

The provisional M4 architecture is accepted only if:

- E001-E007 semantic differentials pass;
- E003/E009/E010/E011/E013 correctness controls pass;
- structured T0145/T0147 prototypes do not require general SSA for target workloads;
- Value-leaf GC/capture invariants hold;
- compiler overhead remains bounded.

## Performance acceptance

For each optimization claim require:

- structural evidence that the intended allocation/materialization actually changed;
- timing distribution from an instrumentation-free matched build;
- provenance manifest;
- no regression outside an agreed tolerance on representative controls.

No fixed percentage threshold is ratified by this research yet.

## Architecture escalation

Introduce larger machinery only with measured residual evidence:

- general T0152 source virtual capture only if captures remain material;
- T0031 unboxed ABI only if hot exact non-inline product boundaries remain;
- T0151 typed scalar locals only if Value traffic/frame width remains material after product elimination/inlining;
- general SSA/CFG IR only if structured destination lowering cannot cover valuable residual joins.

## Final M8/M9 gate

Do not populate the final selected-architecture/implementation handoff as ratified until M3 measurements and M7 qualification exist.
