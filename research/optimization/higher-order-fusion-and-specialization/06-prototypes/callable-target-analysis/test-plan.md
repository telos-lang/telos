# Same-package callable-target prototype test plan

State: implementation handoff for a future isolated prototype. No production source edits performed by this research pass.

## Existing test substrates

### Advisory lattice/solver unit tests

`telos-semantic/tests/semantic/incremental/advisory.rs` already verifies:
- deterministic recursive convergence;
- bounded/budgeted non-ready outcomes;
- contribution replacement/removal without stale facts.

Extend this file only for lattice-level behavior such as block-target union canonicalization if the target representation lives in the advisory lattice.

### Full semantic-session tests

Target-flow behavior must be tested through a real SemanticSnapshot/session, because the important path includes:
- source-index expression-site allocation;
- advisory block producer;
- call-argument contribution recording;
- parameter seeding/reanalysis;
- higher-order invocation observation.

Prefer a focused new incremental semantic test module rather than unit-testing source ranges manually.

## Minimum red tests before implementation

### T1 — literal block gets exact local target

Source shape:

```telos
fn use(_ f: (Int) -> Int) -> Int { f.call(1) }
fn run() -> Int { use(|x| { x + 1 }) }
```

Assert:
- block expression advisory fact is not Unknown;
- target is tied to the block's unique source site;
- formal type/check products are unchanged.

### T2 — local binding preserves target

```telos
let f = |x| { x + 1 }
use(f)
```

Assert the same block-site target reaches the `use` parameter.

### T3 — one helper hop

Caller -> helper parameter -> `f.call`.

Assert interprocedural parameter contributions converge to the block target without a new solver mechanism.

### T4 — bounded two-target branch

Two literal blocks flow into the same callback parameter.

Assert the parameter/invocation target is the canonical two-target union, independent of source contribution order.

### T5 — union overflow

Nine distinct block targets flow into one callback position.

Assert conservative Unknown, matching MAX_SHAPE_UNION = 8.

### T6 — ambiguous source range

Construct or unit-test a site lookup with multiple expression candidates for one exact range.

Assert block producer returns Unknown/no target rather than choosing one.

### T7 — solver budget

Force insufficient advisory budget.

Assert formal checking succeeds while HOF target is unavailable.

### T8 — dynamic/unknown callback

Callback originates from a source with no closed local target.

Assert ordinary Function.call remains the only execution plan.

## Higher-order invocation observation

For T1–T4, also assert a compiler-owned research observation at the `f.call(...)` site carries the target shape.

Do not yet rewrite bytecode.

This separates:
1. analysis correctness;
2. lowering correctness;
3. performance.

## First lowering tests after analysis succeeds

Only after target-flow tests pass:

- exact zero-capture/no-nonlocal-return callback may be nominated for specialized worker;
- callback with non-local return must decline specialization;
- callback with mutable shared capture must decline closure elimination;
- ordinary Function.call fallback remains byte-for-byte/semantically available.

## Incremental invalidation tests

Same-snapshot block identity is source-site based. Add tests for:
- unrelated edit preserving the enclosing callable snapshot where supported;
- block body edit causing target/body product recomputation;
- source replacement never reusing a stale SourceSiteId without snapshot authority.

Portable cross-package block identity is explicitly out of scope for the first prototype.
