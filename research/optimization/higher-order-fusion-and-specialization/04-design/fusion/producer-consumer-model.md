# Candidate producer-consumer model for lazy Iter

State: provisional M4 design.

## Goal

Compile a proven canonical lazy Iter chain and terminal as one consumer-driven traversal while preserving the existing lazy contract.

Example:

```text
VectorIter
 -> map(f)
 -> filter(p)
 -> fold(z,g)
```

should be able to lower conceptually to:

```text
state = source state
acc = z
while source has next:
    x = source element
    y = f(x)
    if p(y):
        acc = g(acc,y)
return acc
```

only when each callback/source/adapter identity and control contract is proven.

## Preferred first architecture: consumer-passing lowering

Rust shows that adapter-specific fold/try_fold composition can push the terminal consumer inward. Telos can use the same semantic idea without exposing a new public protocol.

Each canonical adapter contributes a compiler-known transformation:

```text
map(f):      consume(x) -> consume(f(x))
filter(p):   consume(x) -> if p(x) then consume(x) else continue
inspect(f):  consume(x) -> f(x); consume(x)
take(n):     source budget/termination guard
```

Terminal folds/searches own the loop and short-circuit branch.

This form should be attempted before introducing an explicit stream IR.

## Internal Step fallback candidate

For adapters whose nested pull implementation hides useful control flow, lower to:

```text
Yield(value,state)
Skip(state)
Done
```

and make the terminal own the loop.

Filter's rejected element becomes Skip rather than recursively pulling again. This follows stream-fusion evidence and may help zip, flatMap and nested/resumable adapters.

The Step form is compiler-only and must disappear when ordinary simplification succeeds. It is not a new public Telos API.

## Admission facts

At minimum:
- exact canonical source iterator/Iter implementation;
- exact canonical adapter identities;
- exact or conservatively callable callback targets;
- terminal identity;
- preserved evaluation order;
- effect/error/non-local-return/suspension legality;
- source mutation/live-view semantics;
- code-growth budget.

Dynamic callback target does not necessarily forbid traversal fusion: Rust demonstrates single traversal with indirect callbacks. Telos may retain normal callback activation inside a fused consumer if that is the only missing proof.

## Source kernel

HOF should request a source traversal abstraction from existing/T0047 mechanisms rather than implement collection-specific cursor code.

Initial Vector source can lower through its canonical indexed semantics. Later Map/Set should consume T0047 native cursor authority.

## Representation cleanup

Adapter state and fold state are ordinary optimization inputs:
- HOF exposes them;
- IASR/scalar optimization removes materialization where legal;
- T0047 removes source products where public observation is absent.

## Failure behavior

If any identity/semantic proof is missing, keep the ordinary Iter objects and next calls. Fusion admission failure is never a compile error.
