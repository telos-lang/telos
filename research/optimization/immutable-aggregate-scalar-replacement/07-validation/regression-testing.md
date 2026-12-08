# Regression testing

## Minimum focused regression set after containment

Add compiler/runtime tests for:

- E011 virtual-let shadowing;
- E003 nested nonzero offset;
- E009 represented initialize/read effects;
- E013 type-binding-only generic variant case;
- E010 forced GuardBlock fallback.

These should be small and mechanism-specific.

## Existing suites to retain

Run relevant:

- compiler product_optimization tests;
- algebraic Data/variant execution tests;
- attribute representation tests;
- case trait / checked case-call tests;
- closure/upvalue and fiber/GC tests;
- static executable/artifact tests.

## Test naming rule

A test name must not claim scalar replacement unless it asserts structural evidence that virtualization occurred.

Semantic parity tests should say parity/behavior, not optimization, unless they inspect plan/bytecode/counters.

## No brittle opcode overfitting

Assert only load-bearing structural properties:

- absence/presence of canonical build where required;
- projection uses expected leaf/canonical lane;
- materialization site count;
- correct fallback/capture bridge.

Do not freeze unrelated instruction ordering.
