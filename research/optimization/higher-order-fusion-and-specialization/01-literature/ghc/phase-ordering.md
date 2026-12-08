# GHC fusion phase ordering

GHC's map note documents a deliberate sequence:

1. early phases rewrite map to fold/build;
2. fusion/composition rules get a chance to fire;
3. later phases disable producer expansion;
4. build inlines;
5. fallback mapList reconstructs ordinary map where fusion did not occur.

Producer expansion and fallback cannot be active together without risking rewrite loops.

Current GHC also bounds simplification with a tick budget; specialization has independent code-growth limits.

## Telos requirement

HOF/fusion must have analogous monotonicity and budgets:
- one-way admission into an optimization form;
- no transform/fallback oscillation;
- bounded reanalysis and worker creation;
- conservative dynamic fallback when a budget is exhausted;
- deterministic output independent of worklist order.
