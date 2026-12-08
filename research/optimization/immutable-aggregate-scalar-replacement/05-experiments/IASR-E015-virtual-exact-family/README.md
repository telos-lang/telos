# IASR-E015 — virtual exact Family pricing boundary

## Question

Can the exact live Family `&policy.apply(_)` remain a compiler/runtime capability without allocating Object::Family or materializing the transparent DiscountPolicy receiver, while preserving acquisition-time checks and invocation-time live dispatch?

## Source-confirmed baseline

The concrete Ecom source denotes one acquisition before the loop and one invocation per iteration.

The exact Family contract authenticates selector/access at acquisition but resolves the live method in the invocation dispatch world.

## Required controls

- acquisition missing/inaccessible selector fails at acquisition point;
- receiver evaluated once;
- live method replacement after acquisition is observed;
- exact selector authority does not widen to later overloads;
- pristine semantic-while fast path;
- forced while deopt fallback;
- fallback block retained past parent frame;
- source-backed inline body;
- source-free body-unavailable selected fallback;
- forced GC between acquisition/invocation.

## Structural Ecom expectation

For `priceBatch(N)` after the integrated wave:

    FamilyObject allocations for apply = 0
    guarded inline apply hits          ~= N
    DiscountPolicy DataObject          = 0 on hit path
    loop-time apply Money materializations = 0 on hit path

These are acceptance targets, not current measurements.

## Status

SOURCE TRACE PARTIALLY QUALIFIED / RUNTIME COUNTERS NOT RUN.
