# Prototype specification — higher-order worker/body specialization

State: research design only.

## Purpose

Determine how an exact block target can expose callback body computation without changing Telos block semantics.

Target propagation alone is unlikely to yield the main performance win because Function#call(***) is already a shape-native gateway that reuses the existing stack window and immediately delegates to VM::activate_function.

The real win requires eliminating repeated callback activation/frame work and eventually closure/environment materialization.

## Sacred inliner comparison

The existing sacred-selector inliner proves Telos can compile a literal block body directly into its enclosing function with:

- zero ClosureObject allocation on the fast path;
- zero BlockObject allocation on the fast path;
- zero callback frame;
- correct lexical local behavior;
- non-local return transparency;
- explicit fallback.

But it is not a general HOF inliner:

- recognition is syntax-local;
- sacred blocks are effectively zero-argument control arms;
- block parameters are not mapped to higher-order call arguments;
- captures are resolved in the original enclosing compiler scope;
- non-local return remains correct because inline code executes in the original home activation.

## Critical Telos difference from Rust

A Telos block `return` is non-local: it targets the block's home activation.

If a block created in caller A is passed to helper B, copying its body into a specialized B would make an ordinary inline `Return` target B, which is wrong.

Therefore worker specialization requires one of:

1. reject blocks containing non-local return;
2. preserve non-local return explicitly through a control result/home-frame mechanism;
3. inline B into A first, then inline the block in its original home activation.

The first is the correct initial lane.

## Initial eligible worker

Start with:

```text
exact block target
AND no non-local return
AND zero captures
AND fixed ordinary parameters
AND body available
AND bounded worker/code-size budget
```

Then generate/reuse a worker where callback invocation is replaced by the block body with arguments bound exactly once.

This directly models the E001 case.

## Next lane: immutable captures

E002 adds one immutable capture.

The compiler currently models captures as upvalue cells even for immutable locals. A specialized worker should eventually receive proven immutable capture values explicitly, analogous to Flambda closure unboxing / MLton environment fields.

That requires a capture projection:

```text
BlockSite -> [CaptureRequirement]
```

with binding identity, mutability/shared-cell requirement and representation facts.

The checker currently retains captured LocalType only transiently for escape checks; the compiler later derives UpvalueDescriptor topology. No durable semantic capture projection exists yet.

## Body availability dependency

General CallableBody is not portable across package artifacts. T0022 already identifies the need for an inlining-ready checked body representation and source-free policy.

HOF should not invent another general checked-body IR.

Preferred dependency:
- reuse T0022 body projection when/if it lands;
- add only block-specific parameter/capture/home-frame metadata required by HOF.

For canonical Universe Iter methods, a compiler-known standard-library traversal contract may provide an alternate lowering that does not require arbitrary imported body persistence.

## Profitability

Do not create one worker per runtime capture value.

Specialization key should be structural:

```text
higher-order callee identity
+ callback target site/set
+ capture layout/representation class
+ relevant generic/representation authority
```

Runtime integer/string capture values are ordinary worker parameters.

## Fallback

Generic higher-order callable remains available. Budget, missing body, dynamic target, non-local return, shared mutable capture or source-free absence all fall back without compile failure.
