# IASR-E014 — product destructuring

## Question

Can an exact product producer feed destructuring bindings directly without constructing then immediately decomposing a whole aggregate?

## Cases

- static Tuple literal -> Tuple destructuring;
- exact nominal Data -> certified product declaration pattern;
- exact product call result -> destructuring;
- existing virtual root -> structural declaration;
- Record without rest;
- dynamic/refutable controls that must retain canonical checks.

## Structural target

Avoid:

    BuildTuple / ConstructData
    -> subject scratch
    -> class/arity/component reads
    -> bindings

when semantic authority proves the declaration product shape.

Prefer:

    evaluate producer leaves in canonical order
    -> stage destination bindings
    -> publish bindings after successful complete pattern

## Ecom discriminator

The query package contains exact Tuple destructuring of projected `OrderSelection` results. Once the producer is exact-inlined, this experiment can show whether an anonymous product boundary remains solely because declaration patterns require a Value.

## Status

DESIGNED / NOT RUN.
