# IASR experiments

## Evidence contract

Each experiment separates three evidence classes.

### Static/compiler evidence

Examples:
- ProductFunctionPlan decision;
- emitted bytecode;
- materialization frontier site;
- leaf/join/capture layout.

Static evidence proves that a site or transformation exists. It does not prove the site executed.

### Dynamic structural evidence

Examples:
- ConstructData execution count;
- Data/Tuple/Record allocation count;
- represented adapter attempts/completions;
- per-site runtime execution count;
- scratch/frame/GC counters.

Dynamic counters prove execution frequency for the measured run. Runtime-counters builds are not wall-clock timing authorities.

### Timing evidence

Use a separate provenance-matched timing build with diagnostic/high-cardinality instrumentation disabled.

Timing establishes performance distributions. It does not identify which mechanism caused a delta unless paired with structural evidence.

## Execution order

Before any optimized-vs-canonical performance conclusion:

1. C0-C4 correctness containment must be present in the measured compiler, or the workload must be proven not to enter the affected paths.
2. Record binary revision/hash/features and Universe authority.
3. Run semantic differential fixtures.
4. Capture static attribution/bytecode.
5. Capture dynamic counters.
6. Run timing samples separately.
7. Correlate the results.

## Experiment map

- E001 — minimum local Data projection positive control.
- E002 — dead aggregate storage versus required construction effects.
- E003 — nested flattened coordinate correctness.
- E004 — branch/match leaf joins.
- E005 — branch-local conditional materialization.
- E006 — mutable/loop-carried product staging and versioning.
- E007 — callable and ABI boundaries.
- E008 — Ecom real-workload validation.
- E009 — represented Data adapter effects.
- E010 — semantic-while deopt virtual capture.
- E011 — virtual-let shadowing/publication.
- E012 — Tuple/Record optimization reachability.
- E013 — generic virtual variant constructor environment.
- E014 — exact product producer/destructuring boundary.
- E015 — Ecom-style virtual exact live Family capability boundary.

## Runtime status

No current Telos runtime results are claimed for E001-E015 in this checkpoint.

E003 had one aborted/inconclusive runtime probe because the candidate runtime attempted to refresh shared Universe authority. The artifact was preserved and the isolated multi-gigabyte target was removed.

The safe future source-built lane leaves TELOS_UNIVERSE_ARTIFACT unset/empty, but a compatible reusable target is currently absent.

## Reporting rule

Every experiment result must state one of:

- SOURCE-CONFIRMED;
- NORMATIVE;
- DERIVED;
- MEASURED;
- INCONCLUSIVE.

Do not promote a source prediction to MEASURED merely because the bytecode path appears deterministic.
