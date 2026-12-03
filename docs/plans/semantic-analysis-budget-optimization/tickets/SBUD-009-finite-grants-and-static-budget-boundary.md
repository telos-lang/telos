# SBUD-009 — Formalize finite work grants and preserve the static-evaluation budget boundary

Priority: **P0-P1 policy**  
State: OPEN  
Depends on: SBUD-002  
Coordinates: SEMA010, SBUD-003

## Problem

QueryBudget::grant_steps currently increases max_steps using saturating addition. The main production use is finite exact static iteration in **checker/statement.rs**, which grants a fixed number of semantic steps per known item before unrolling.

The concept is valid: a known finite table should not consume the entire baseline callable allowance simply because its exact cardinality is large. However, a grant that increases the only hard cap can defeat resource safety.

Separately, static execution already has a dedicated StaticEvalBudget established by SEMA010. Some checker/type-formation paths create fresh QueryBudget/CancellationToken values while invoking static evaluation. The ownership boundary must be explicit.

## Required policy

### Parent hard ceiling versus local allowance

Replace “grant increases the only cap” with:

~~~text
hard parent ceiling: never increased by nested work
local query allowance: may be extended for proven finite extent
algorithm-local limits: remain independent
~~~

A grant may increase the local allowance up to the remaining hard authority. It cannot mint hard capacity.

### Grant provenance

Record:

- grant reason;
- source site;
- finite extent;
- per-item formula;
- amount requested;
- amount available/accepted.

Avoid silent saturating promotion to effectively unlimited work.

### Static exact iteration

Audit **checker/statement.rs::Statement::For** finite-exact path.

Requirements:

- prove extent before granting;
- use checked arithmetic for cost derivation;
- do not grant again redundantly on every fixed-point probe if the policy is intended per semantic instance;
- charge actual item work consistently;
- retain cancellation checkpoints.

### StaticEvalBudget boundary

SEMA010 owns guest execution:

- fuel;
- semantic bytes;
- residuals;
- call depth;
- cache-independent resource semantics.

QueryBudget continues to own type/semantic reasoning performed around static execution. The two budgets may share a root cancellation/resource authority but must remain separately reported.

Do not reclassify guest loops as QueryBudget.steps.

## Source anchors

- **types/outcome.rs:153-162** — grant_steps.
- **checker/context.rs:142-145** — control grant wrapper.
- **checker/statement.rs** finite exact iteration, STATIC_ITERATION_STEPS_PER_ITEM and grant call.
- **checker/context.rs:3379-3394** — internal static evaluation with fresh query budget/cancel.
- **telos-semantic/src/static_eval/budget.rs** — established guest budget.
- **docs/implementation/SEMA010-static-evaluation-budget/** — normative completed architecture.

## Tests

- Large finite exact iteration cannot exceed root hard authority through grant_steps.
- Grant arithmetic overflow fails closed instead of saturating to unlimited.
- Repeated loop probes do not multiply grants incorrectly.
- Cancellation propagates through static semantic and guest execution.
- Static guest fuel exhaustion and semantic query-step exhaustion remain distinct reports.
- Memoized and cold static execution retain SEMA010 parity.

## Acceptance

- No nested semantic operation can enlarge the root hard ceiling.
- Finite grants remain available as a fairness mechanism under explicit, bounded policy.
- StaticEvalBudget remains the sole guest-computation authority.
- Grant behavior is visible in SBUD-003 diagnostics and metrics.
