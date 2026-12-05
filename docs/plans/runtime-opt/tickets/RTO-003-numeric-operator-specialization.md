# RTO-003 — Guard and quicken common immediate numeric operators

Priority: **P0–P1**  
State: **OPEN**  
Primary discriminator: `signedFiscalRoundingBatch`  
Existing owner: OPT-019 / PERF004 numeric runtime.

## Problem

Telos already implements immediate integer fast lanes inside native numeric primitives. The remaining overhead is higher in the stack: source arithmetic can still enter generic bilateral/operator selection before reaching those primitives.

The fiscal benchmark performs many operations per `Rate.apply`:

- multiply;
- less-than/equality comparisons;
- unary negation;
- floor division;
- remainder;
- repeated multiply by two;
- additions.

If each source operator requires general bilateral candidate setup, method lookup/activation or native boundary work, the VM spends much more than the actual integer arithmetic.

## Required first evidence

RTO-001 must count, per fiscal application:

- bilateral probes;
- exact-left and reflected-right candidates;
- ordinary sends caused by operators;
- native `Number` primitive entries;
- immediate-integer fast-lane hits;
- overflow promotions;
- Unsupported/decline fallbacks.

If these counts are low because the compiler already inlines/specializes the operators, re-scope this ticket.

## Design

Introduce adaptive or compile-authorized specialized operator execution.

Candidate forms:

```text
GuardedIntAdd
GuardedIntSub
GuardedIntMul
GuardedIntFloorDiv
GuardedIntRem
GuardedIntLt
GuardedIntLe
GuardedIntGt
GuardedIntEq
GuardedIntNeg
```

Do not necessarily add one permanent bytecode variant per operation. An inline quickening side table can be preferable if artifact wire stability or opcode footprint would otherwise suffer.

### Quickening model

A generic operator site begins with full Telos semantics.

After observing/proving an eligible built-in Int×Int case, record specialization:

```text
site state = IntMul { authority/version }
```

Subsequent execution:

1. check both operands use the immediate Int representation expected by the fast lane;
2. check the behavior/world authority that makes direct built-in semantics valid;
3. perform checked machine operation;
4. if result fits immediate representation, push it;
5. if overflow promotes, call the shared exact integer kernel / normalize BigInt;
6. if any guard fails, execute generic bilateral semantics.

## Authority question

The hardest part is not integer arithmetic; it is proving when bypassing bilateral dispatch is semantically valid.

The implementation must explicitly identify whether the language permits runtime replacement/override/interception of these core operators and what existing sacred-selector or dispatch-world authority applies.

Potential guard authorities:

- sealed/pristine core numeric behavior;
- current dispatch-world generation;
- per-class behavior epoch if/when such an epoch exists;
- compiler-emitted sacred-selector guard infrastructure.

Do not use "receiver is Int" alone if an observable method/world change can alter operator resolution.

## Preserve bilateral semantics

Fast execution must not alter:

- left/right reflected candidate preference;
- subclass preference;
- `Unsupported` fallback;
- user overrides where legal;
- interception;
- error/decline behavior;
- exact integer overflow promotion;
- integer bit limits;
- floor-division and remainder laws;
- mixed Int/Float exact comparison semantics.

A guard miss is not an error; it is a deoptimization to the generic path.

## Compiler interaction

Static analysis may prove a site more strongly than runtime observation. If existing executable semantics can prove the exact core operator and no dynamic override boundary is allowed, lowering may initialize the site specialized.

Otherwise quicken only after runtime observation.

Keep static evaluator arithmetic and runtime arithmetic on the shared exact integer kernel for overflow/fallback. Do not fork numeric laws.

## Suggested implementation stages

### Stage A — counters only

Confirm operator mix in fiscal.

### Stage B — one operation

Implement guarded immediate `Int * Int` or `Int + Int` using existing authority. Choose the operation with the highest fiscal count and simplest exact semantics.

### Stage C — comparison/remainder/division family

Add only operations whose measured frequency justifies complexity.

### Stage D — quickening policy

If several sites specialize, centralize site state and invalidation rather than encoding ad hoc flags in each opcode handler.

## Verification

Correctness matrix:

- immediate positive/negative integers;
- `i64::MAX + 1` promotion;
- `i64::MIN / -1`;
- negative floor division/remainder;
- divide by zero;
- configured bit limit;
- reflected/subclass operator;
- user override if legal;
- Unsupported;
- interception;
- mixed Int/Float comparison;
- static-eval/runtime parity.

Structural gate:

- repeated fiscal immediate sites record specialized hits;
- generic bilateral resolution count drops accordingly;
- fallback count is exact and explainable.

Performance gate:

- dedicated arithmetic microbench;
- `signedFiscalRoundingBatch`;
- pricing, to detect regressions from extra guards;
- normal release and instrumentation-disabled release.

## Reject conditions

Drop or defer a specialization if:

- guard cost erases the benefit;
- the site is not hot in Ecom/VM benchmarks;
- invalidation complexity is disproportionate;
- the operation already reaches an equivalent sacred fast path.
