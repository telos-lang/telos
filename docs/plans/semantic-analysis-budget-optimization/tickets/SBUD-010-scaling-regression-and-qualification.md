# SBUD-010 — Build scaling, cold/warm parity and large-function qualification gates

Priority: **P0 qualification**  
State: OPEN  
Depends on: instrumentation first; closes after implementation tickets  
Coordinates: OPT-010

## Goal

Turn semantic-budget behavior into a continuously tested compiler property rather than an incident-driven threshold.

## Real-program regressions

### Primary: monolithic CLI scanner

Preserve the original scanner shape from **packages/cli/src/scanner.telos** as a dedicated semantic stress fixture even if production source remains split locally.

The fixture must include:

- outer argument loop;
- grouped-short-option loop;
- rest-positional loop;
- Option/Result/enum matches;
- mutable indices/state;
- representative calls.

Acceptance: it checks under the normal default policy with no per-test budget override.

### Repository complexity cohort

Add a tool/test helper that reports the highest-complexity callables by:

- executable AST nodes;
- CFG nodes/edges;
- loop count/nesting;
- match arms;
- call sites;
- live flow bindings where measurable.

Pin a representative cohort as non-regression fixtures.

## Synthetic scaling families

Run sizes such as 16, 32, 64, 128, 256, 512 where practical.

| Family | Variable | What it detects |
|---|---|---|
| straight-line calls | statement/call count | general per-callable scaling |
| one loop | body size | whole-body replay |
| sibling loops | loop count | additive loop overhead |
| nested loops | depth | multiplicative replay |
| match | arm count | coverage scaling |
| nested/payload match | depth/shape | structural coverage/GADT cost |
| generic calls | constraints/variables | inference scaling |
| projection chain | associated depth | normalization/proof work |
| live-flow loop | binding count | join/widen/key CPU/memory |
| row inference | fields/row vars | row solver scaling |
| finite static for | exact item count | grant policy |

## Metrics

Structural metrics are the primary regression signal:

- total semantic hard-work units;
- units by SemanticWorkKind;
- loop probes/block transfers;
- relation steps;
- inference constraints visited/solve rounds;
- projection/proof work;
- coverage/GADT/row search work;
- flow joins/widens/fixpoint-key builds;
- query recompute/reuse where incremental;
- temporary/peak memory where available.

Record wall time separately in controlled release/instrumented-release runs.

## Scaling expectations

No exact asymptotic promise is imposed on every advanced type-system feature, but the following are required:

- ordinary straight-line code should be approximately linear in source semantic work;
- increasing a loop body should not multiply the whole body by an arbitrary fixed-point pass count once SBUD-004 is complete;
- adding nested loops should not produce P^depth replay of flow-invariant semantic work;
- plain finite enum matching should retain the existing incremental residual behavior;
- pathological type/proof searches may terminate with BudgetExceeded, but normal stress-envelope cases must complete.

## Initial supported-envelope targets

Use these as qualification targets, not language limits:

- up to roughly 2,000 executable AST nodes in one ordinary callable;
- up to roughly 512 CFG nodes;
- up to roughly 1,000 ordinary call sites;
- up to roughly 256 match arms in a non-pathological match;
- up to four nested runtime loop levels;
- up to roughly 250 live flow bindings.

Adjust only from measured evidence after algorithmic fixes.

## Cold versus incremental parity

For every optimization/memoization, compare a fresh cold analysis to retained-session analysis after:

- no-op update;
- comment/span-only edit;
- local body edit;
- loop-condition edit;
- expected/signature edit;
- generic bound edit;
- enum variant edit;
- conformance edit.

Assert equality of authoritative:

- callable status;
- expression knowledge;
- call resolution;
- pattern resolution;
- diagnostics;
- flow/return facts;
- semantic dependencies;
- proof/conformance dependencies;
- lowering-relevant products.

## Pathological-case gates

Under deliberately tiny limits:

- cancellation remains prompt;
- BudgetExceeded remains operational and attributable;
- no partial result publishes;
- last-known-good snapshot remains intact;
- repeated runs are deterministic;
- a cache/memo cannot turn blocked/exhausted work into an unsound proof.

## Final acceptance

The program is verified only when:

1. the monolithic scanner regression passes normal policy;
2. structural scaling series show the intended work-removal;
3. no ticket relies on a blanket global budget increase;
4. peak memory and flow-state work are bounded/measured;
5. cold and incremental semantic authority agree;
6. diagnostics identify the function, phase and dominant work when pathological cases still exhaust resources.
