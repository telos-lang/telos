# The SCC iteration budget was spent body-wide, silently dropping call specializations

**Status:** fixed by `CheckerControl::begin_scc_round`.

`QueryBudget::max_scc_iterations` (100) was charged by every `propagate_with_control` round and never reset, so one body drew from a single pool. A body with about eight generic calls exhausted it. Later calls got `InferenceOutcome::BudgetExceeded`, published no call specialization, and failed at run time with `no active conformance target`. The `packages/parse` `toml` suite hit this; removing any one of its assertions made it pass, which is how the count dependence showed.

`propagate_with_control` now starts a new round, so the cap bounds a single fixed point. The inhabitation worklist keeps its own charge.

Still open: budget exhaustion in generic call inference produces no diagnostic.
