# Transformed-stack boundary correspondence

**Status:** finite static model authored; tests **AUTHORED_NOT_RUN / UNCHECKED**.
**Scope:** result-only P3 stack composition across a fixed type/generic universe.
**Implementation:** `probes/model/interception_transformed_stack.py`.

## Why source and mapped result contracts must remain distinct

For a frame with selected source Arm `A` and result mapping `F`:

```text
source Proceed target result  <: A.Result
mapped handler return         <: F(A.Result)
mapped caller Result          : safely contains F(A.Result)
```

A handler's mapped return cannot automatically be used to resume the *same*
handler's Proceed. A nested proxy has its own result transformation `G`; its
caller-visible output must fit the outer Proceed's **source Arm** result.

For a link `outer -> inner`, the finite check therefore requires:

```text
inner.source.Site = outer.selected.source.Arm
inner.source_world = outer.target_world
every bound in inner.semantic_caller_results <: outer.selected.source.Arm.Result
inner.HandlerBound <: outer.selected.source.Arm.Result
```

The latter condition is intentionally explicit: no computation of
`F(outer.Site.Result)`, no use of outer transformed `HandlerBound` as the
Proceed result, and no assumption that a broad concrete caller representation
grants handler authority. The inner *semantic* bounds are used, not the
possibly broader concrete Telos caller Result type.

For a depth-N stack, check every adjacent link. This establishes boundary
compatibility for any return admitted by an inner caller contract, assuming
each frame's local result preservation. An outer handler still has to execute
and return an object within **its own** mapped handler bound; its inner
Proceed result is not automatically exported unchanged.

## Negative control

Let an outer source Arm return `ExprId`, with mapped outer handler result
`BoxExprId`. An ordinary inner proxy returning `ExprId` can resume its
outer Proceed. An inner proxy that itself maps `ExprId -> BoxExprId` cannot,
because `BoxExprId` does not refine `ExprId`.

This failure occurs even though the outer handler's mapped result is also
`BoxExprId`. Accepting it solely because the mapped handler bounds match
would conflate **target-return authority** with **handler-return authority**.

## Not yet established

The checker does not enact nested control steps, prove exact argument or
receiver equality at a specific dynamically executed Proceed, establish
a result-map composition law such as `F(G(R))`, check error/effect unwind,
or assert no allocation. It does not establish concrete Telos caller Result
representation safety or compiler/VM frame construction. These require
separate evidence, and the existing ordinary stack machine remains deliberately
unchanged. In particular, no claim of fully operational transformed-stack
support or formal proof certification follows from these authored controls.

## Certification gates

1. Execute the Python controls and resolve any failures without weakening the
   source-Arm versus transformed-handler distinction.
2. Define the transformed stack's small-step suspension/resumption relation,
   recording the exact Proceed-selected target Arm at every link.
3. Formalize the per-link semantic-output containment premise and inductive
   arbitrary-depth boundary preservation in Rocq/Coq.
4. Compare production VM child-return-to-parent traces with the per-link
   source-Arm obligations.
5. Independently verify safe containment of every transformed semantic caller
   result in the compiler's concrete Result representation.
