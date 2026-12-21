# S0 baseline and remaining checks

The [December 21 checkpoint](../../../../integration/checkpoints/2026-12-21-consolidation-closure.md)
records an in-tree runtime run of 133 passing tests and a passing facade
check. The earlier reserved namespace, query budget, alias and relation
blockers describe the prior checkout. Reproduce any recurrence against the
current binary before changing the compiler.

The optional S0b query cost investigation remains unqualified: measure query
counts and identify repeated work before proposing a performance change.
Use the [current handoff](HANDOFF.md) for remaining slice gates and the
[original triage](../../../../logs/planning/packages/telos-semantic/implementation/triage-before-consolidation.md)
for historical diagnostics.
