# Transformed-stack boundary correspondence

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** finite static + operational models and arbitrary-depth staged formal source authored; tests/proofs **AUTHORED_NOT_RUN / UNCHECKED**.
**Scope:** result-only P3 stack composition across a fixed type/generic universe.
**Implementation:** `probes/model/interception_transformed_stack.py`, `probes/model/interception_transformed_stack_machine.py`, and `probes/formal/TypedInterceptionTransformedStack.v`.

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

## Arbitrary-depth staged return relation

The transformed stack driver now enacts nested suspension/resumption. The formal source mirrors the same staging with `FiniteTransformedStackReturns`, recording one caller-visible result per frame rather than pretending one value propagates unchanged through every transform.

For every frame, the authored source proves its own result is accepted by its mapped caller contract. For every adjacent child/parent pair, it proves the child's result refines the parent's retained source Arm and can therefore resume that parent's `Proceed`. This is the correct arbitrary-depth theorem shape because the parent may transform the child result before returning its own, distinct value.

No theorem states `outer_result = F(child_result)` or a blanket `F(G(R))` law.

## Not yet established

The operational/formal sources remain unexecuted. Effects/exceptions, abnormal-exit exactly-once restoration, concrete Telos caller Result safe representation, production VM continuation identity, and compiler/runtime mapped-key construction remain separate evidence obligations. No formal proof certification or production transformed-stack support is claimed from authored source alone.

## Certification gates

1. Execute the Python controls and resolve any failures without weakening the
   source-Arm versus transformed-handler distinction.
2. Certify the transformed small-step controls and `TypedInterceptionTransformedStack.v` without weakening the staged source-Arm/handler-bound distinction.
3. Compare production VM child-return-to-parent traces with the per-link source-Arm obligations and retained continuation identity.
4. Implement/verify concrete runtime Rekey construction before promoting mapped handler correspondence.
5. Independently verify safe containment of every transformed semantic caller result in the compiler's concrete Result representation.
