# Existing optimization facts relevant to HOF

Checkpoint 2026-12-08.

| Product | HOF use | Qualification |
|---|---|---|
| CallableId / stable callable refs | exact code identity | does not imply environment elimination |
| ExecutableTraitSelectionTarget::Callable | exact selected trait callable | activation may still require evidence |
| ExecutableInvocationTarget::Behavioral | exact associated callable | preserves lookup/operation semantics |
| call-environment recipe | generic/conformance evidence | may be invocation-dependent |
| UpvalueDescriptor | capture topology | not proof of immutability/nonescape |
| Block home_frame_token | non-local-return authority | cannot be omitted when observable |
| Advisory ValueShape::Callable | exact callable shape representation | Expr::Block currently does not produce it |
| Advisory ValueShape::Union | bounded alternatives | MAX_SHAPE_UNION = 8; overflow becomes Unknown |
| Advisory solver/status | bounded interprocedural propagation | supports BudgetExceeded/Partial/Unknown fallback |
| T0047 iterator/cursor facts | source traversal optimization | HOF must reuse |
| IASR facts | scalarize captures/state/accumulators | only when representation identity permits |

## Key correction

Telos already has a plausible representation for exact/finite/unknown callable knowledge:

```text
Callable(id)
Union([Callable(a), Callable(b), ...])  // cap 8
Unknown
```

Do not invent a new target-set lattice by default.

Missing work:
- inject deterministic identity for block literals/first-class callables;
- preserve callable alternatives through relevant data/control flow;
- define which advisory confidence/status may authorize fail-closed optimization;
- persist/reconstruct only the projection needed across packages.
