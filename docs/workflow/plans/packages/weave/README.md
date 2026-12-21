# Weave: composable behavioral API

Planning workspace: `const-data` / `feat/const-data` / `d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8` (dirty checkout, 2026-12-01).

## Mission

Make Weave the idiomatic Telos library for typed behavioral composition, not a builder framework. Functions apply behavior; direct constructors create meaningful stateful instruments or configuration values; lower snake_case attributes modify declarations. Keep the full power of the current library and its language-verification role, while removing avoidable ceremony and strengthening correctness.

Target experience (design sketches, not certified executable syntax):

```telos
let tracer = Tracer()
let catalog = weave(
  Catalog(),
  tracing(into: tracer),
  circuitBreaking(threshold: 5, cooldown: 10s),
  retrying(attempts: 3, matching: #find(_)),
  memoizing(capacity: 128, matching: #find(_), ttl: 30s),
)
let safe = catching(catalog)
let lazy = deferring(catalog)
let spy = Spy(on: catalog)
```

The direct functional forms are primary, composition is optional, and no mandatory Weave/Weaver/Pipeline object or .with/.build lifecycle survives in the canonical API.

## Scope and reading order

1. [Decisions](DECISIONS.md), [status](STATUS.md), [questions](QUESTIONS.md).
2. [Repository audit and risks](analysis/current-state.md).
3. [General Telos library style](architecture/style.md).
4. [Canonical interfaces](architecture/interfaces.md), [typed composition](architecture/composition.md), [realization ladder](architecture/composition-realization.md).
5. [Policies, attributes, ownership](architecture/policies.md), [runtime contracts](architecture/policy-contracts.md).
6. [Testing, contracts, dispatch and reflection](architecture/capabilities.md).
7. [Organization](architecture/organization.md), [symbol migration](architecture/migration-matrix.md).
8. [Verification requirements](verification/README.md), [case matrix](verification/case-matrix.md).
9. [Execution checkpoints](checkpoints/README.md), [task register](checkpoints/tasks.md).
10. [Probe backlog](probes/README.md), [baseline evidence](../../../logs/planning/packages/weave/evidence/baseline.md), [journal](../../../logs/planning/packages/weave/journal/2026-12-01.md).

## Authority

docs/spec is language authority; docs/implementation owns canonical implementation lifecycle. This plan is not a competing specification, nor a claim of implementation. Its first execution slice is tracked by [WEAV001.C1.P1](../../../../implementation/WEAV001-composable-behavior-api/C1-direct-transformations/WEAV001.C1.P1-direct-result-transformations.md). ATTR001 candidate-specific requirements remain subordinate to accepted owners. Do not invent syntax, language-specific Weave hooks or permissive type erasure to make examples compile. Coordinate with callable-dispatch-reflection, matching-completion, reusable-iterator-construction and universe-collections. Direct library fixes need not wait for unrelated compiler milestones.

Non-goals: rewrite Universe wholesale, add a compiler-recognized AOP framework, silently change dispatch semantics, certify concurrency, or publish new language constructs. Preserve unrelated work.

## Second-pass design closure

Read [gap analysis](analysis/gap-closure.md) and [source drafts](source/README.md). Detailed contracts in interfaces.md, composition-realization.md and policy-contracts.md refine earlier sketches; they take precedence within this plan where an earlier sketch differs.
