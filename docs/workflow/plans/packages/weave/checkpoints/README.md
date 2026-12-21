# Execution checkpoints

See tasks.md for atomic deliverables. Ordered by dependency; library work may run in parallel where independent. All checkpoints initially PLANNED.

| Checkpoint | Scope | Exit gate |
|---|---|---|
| W-C0 | Inventory, specs, baseline | Actual source/test state and export/consumer map; blockers recorded |
| W-C1 | Correctness and state authority | W-R01..R07 regression coverage; state isolation, bounds, structured errors, explicit contract applicability |
| W-C2 | Direct functional API and style | Direct wrappers, constructors, defaults, naming and mutation semantics; canonical examples no builder |
| W-C3 | Typed reusable composition | Polymorphic representation and binary compose proven; variadic fold gated; outer-first laws |
| W-C4 | Attributes and shared policy config | snake_case migration, const durations if proven, policy parity and negative diagnostics |
| W-C5 | Testing/contract/dispatch typed registration | instruments, exact/family evidence, command/event bus, variadic multimethod when supported |
| W-C6 | Reflection, delegation, organization | viewer safety, active inspection, export reduction, domain layout, consumer migration |
| W-C7 | Release closure | full verification, artifact matrix, performance/resource comparison, docs/compatibility decision |

C1 must precede broad migration; C2 direct functions may proceed without C3. C4 spelling migration can proceed without const duration gate if compatibility behavior proven. C5 typed registration and variadic pack gates are independent; land safe dynamic improvements without claiming full typed completion. C6 file moves after symbol stabilization to reduce conflict. C7 blocked if external artifact closure unresolved; record exact failure and retain scoped status.

Each checkpoint records task IDs, owners, touched files, tests and exact proof status. Promote/link into canonical docs/implementation before execution as required by docs/workflow/plans/README; do not invent program numbers.
