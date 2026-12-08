# IASR-E007 — callable boundaries

## Question

Which product allocations remain because the value crosses a call boundary, and which optimization owner should remove each boundary?

## Cases

1. direct exact product method call;
2. product-valued exact return immediately projected;
3. generic identity/round-trip;
4. first-class bound callable;
5. source closure capture control;
6. compiler-synthesized while fallback control (E010 owns correctness).

## Current expected behavior

The physical source-call ABI is universal Value. Exact target authority alone does not transport leaf tuples.

A product used as call receiver/argument is a whole-value boundary unless the call is inlined and T0026 propagates leaf representation through the body.

A product-valued non-inlined result arrives as one Value and is not currently reconstructed as a virtual product at the caller.

First-class family/bound callable paths add a target/devirtualization boundary before product propagation can even be considered.

## Attribution goal

Classify residual dynamic materialization by:
- CallReceiver;
- CallArgument;
- ReturnValue;
- BoundCallable/Family;
- source Capture;
- synthetic DeoptCapture.

Do not infer T0031 need from aggregate call-boundary counts until exact inline/devirtualization opportunities have been removed.

## Status

DESIGNED / NOT RUN.
