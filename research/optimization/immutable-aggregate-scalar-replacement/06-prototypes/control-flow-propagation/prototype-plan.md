# Prototype D — structured mutable/join propagation

## Question

Can T0145/T0147 achieve the first Ecom and branch/match targets with stable destinations, staging and edge copies over the existing bytecode compiler?

## Prerequisite

Prototype A analysis model, Prototype B containment and structural attribution.

## D1 — one-leaf mutable Money

Target reporting.summarize first.

Representation:

    gross -> one persistent Value leaf
    refunded -> one persistent Value leaf

Rebind:

    evaluate RHS to one staging leaf
    commit one SetLocal
    release staging

No parallel-copy scheduler.

Semantic while uses conservative containment at first; if this blocks the target, add the qualified synthetic leaf-upvalue bridge specifically for one-leaf Value capture.

## D2 — multi-leaf local correctness

Run E006 swap/snapshot fixtures.

Use full staging then sequential SetLocal commit for noncaptured locals.

Do not generalize sequential SetUpvalue commit to escaping multi-leaf captures; resource termination can persist torn versions.

## D3 — if/match joins

Reserve private destination leaves before branch emission.

Each reaching predecessor writes all leaves, releases predecessor-local scratch, jumps to the common continuation.

Publish the source binding only at the join.

Reuse existing match-result / pattern-publication mechanics.

## D4 — inline result composition

Once T0070/T0022 source-backed exact inline exists, let Money.plus return into the same mutable/join destination through T0026.

Caller receiver/parameters map by BindingId to VirtualProductRef.

## Success

- E006 zero/one/many iterations and alias snapshot pass;
- E004 if/match joins avoid intermediate product construction;
- reporting.summarize shows loop-carried Money result flow structurally without Money construction for accumulator updates;
- compiler max-slot growth matches bounded staging plan.

## Falsification

General SSA becomes a candidate only if valuable residual control flow cannot be expressed as:
- stable mutable destination;
- private join destination;
- bounded predecessor transfers;
- structured inline return destination.

Do not infer that need from synthetic capture/deopt boundaries; those are representation-transport problems.
