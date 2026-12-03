# SBUD ticket register

These tickets form one implementation program for correct semantic-analysis budget usage. They are intentionally narrower than the general optimization tickets under **docs/plans/optimization/tickets**.

## Order

1. **SBUD-001** — preserve operational outcomes and exact reports.
2. **SBUD-002** — establish ownership/scope; stop accidental fresh resource authority.
3. **SBUD-003** — make work attributable before algorithm tuning.
4. **SBUD-004 / SBUD-005** — remove fixed-point replay amplification.
5. **SBUD-006 / SBUD-007 / SBUD-008** — optimize measured hot subproblems and account for currently unmetered work.
6. **SBUD-009** — formalize finite grants and static-query boundary before any policy recalibration.
7. **SBUD-010** — certify scaling, cold/warm parity and resource behavior.

## Common invariants

- BudgetExceeded and Cancelled are operational terminal states, never semantic refutations.
- No partial result becomes authoritative after resource exhaustion.
- A nested semantic operation cannot silently obtain fresh hard resource authority.
- Resetting an algorithm-local cap never resets the parent hard ceiling.
- Memoization may reduce work but may not change semantic answers.
- Probe-only work may not publish final diagnostics, expression identities or resolution products.
- StaticEvalBudget remains the guest-static-execution resource authority.
- Threshold increases are not accepted as optimizations without structural work-removal evidence.
