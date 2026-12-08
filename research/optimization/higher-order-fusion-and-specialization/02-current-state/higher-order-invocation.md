# Telos higher-order/block invocation path

Source-confirmed against `feat/const-data` HEAD `89fa9338f45d` on 2026-12-08.

## Function-value classification

`vm/send.rs` recognizes several callable heap representations, including `Block`, `Closure`, `BoundMethod`, `Family`, `AssociatedFamily` and bound family forms.

A `Block` invokes its underlying closure with block-specific home-frame and runtime environment state. A bare `Closure` invokes with no home-frame token and empty type/conformance environments.

## Closure activation

`activate_closure_call` currently performs:

1. parameter-shape and label validation;
2. rest/labeled argument reshaping where needed;
3. creation of an instance call context whose receiver is the function representation;
4. call-frame creation;
5. restoration of block home-frame token;
6. restoration of foreign-receiver guard;
7. restoration of runtime type environment;
8. restoration of runtime conformance environment;
9. frame push.

Direct invocation cannot remove these operations merely because code identity is known. Each one requires either preservation or an independent redundancy proof.

## Non-local return

`Bytecode::ReturnNonLocal` obtains the executing block frame's `home_frame_token`, validates that the exact frame generation is still live, and unwinds to that activation. A dead home frame raises `DeadFrameError`.

Therefore a block whose body may execute non-local return cannot simply be converted to an ordinary closure/function call without preserving the home-frame control contract.

## Initial eligible lane

The safest first optimization experiment is an exact, nonescaping callback that:

- does not perform non-local return;
- requires no mutable/shared upvalue;
- requires no lexical `super` or intrinsic context;
- has empty or reusable type/conformance evidence;
- does not expose block identity through other semantics.

This is an experiment candidate, not a proven complete legality rule.
