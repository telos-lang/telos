# Candidate HOF callable-target fact model

State: research candidate only. Not ratified; E001/E002 baseline execution and implementation feasibility are still required.

## Reuse the existing advisory shape lattice

Do not introduce a parallel target-set lattice by default.

Existing ValueShape already supports:

```text
Callable(CallableId)
Union([...])          // canonical, bounded to MAX_SHAPE_UNION = 8
Unknown
```

The advisory join is deterministic, flattens/deduplicates alternatives, and widens to Unknown when the union exceeds eight members.

The advisory solver is independently bounded to 100,000 worklist steps by default and returns BudgetExceeded rather than failing formal checking.

These are strong compiler-scalability properties and closely match the bounded finite-target behavior sought from the MLton study.

## Shape is not optimization authority

AdvisoryFact is explicitly non-formal. Confidence is Exact, Flow, Interprocedural or Heuristic, and joins retain the weakest confidence.

Therefore HOF admission needs a separate proof-bearing classification.

Conceptually:

```text
TargetShape
  = existing ValueShape projection

TargetAuthority
  = NotExecutableProof
  | ExactStable
  | ExactSelected(...)
  | FiniteClosedSet(...)
  | GuardedCurrentWorld(...)
```

Exact names/types are intentionally unresolved.

An advisory Callable/Union fact may nominate candidates and drive profitability. It may authorize a transformation only when an existing semantic/executable product independently establishes that the target set is closed for the relevant execution edge, or when a new formal HOF optimization product is explicitly defined.

## Block literals

Arbitrary block literals do not currently have CallableId. Same-package analysis should use a snapshot-local block-site identity separate from CallableId, then map that site to a compiler-generated worker/template during lowering.

Do not encode block sites as fake dispatch selectors or CallableLocalId values.

## Fallback

Any of these conditions must conservatively retain ordinary block/dynamic invocation:

- target shape Unknown;
- union overflow;
- advisory budget exceeded/partial/blocked;
- missing formal target authority;
- environment/context proof unavailable;
- code-size/specialization budget exhausted.

Optimization must never turn a research/advisory miss into a compile error.
