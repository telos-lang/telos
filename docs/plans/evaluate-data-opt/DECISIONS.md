# Evaluate Data optimization decisions

## D1 — Namespaces encode ownership
Accepted: use `opt.data.*`, `opt.call.*`, `opt.bytecode.*`, `opt.runtime.*`, and `opt.proof.*`.

## D2 — LANG005 is the scalar-replacement substrate
Accepted: extend `ProductPlanner`, `ProductFunctionPlan`, virtual leaves, allocation sinking, and `MaterializationReason`; do not create a replacement local scalarizer.

## D3 — Call boundaries are first-class
Accepted: exact inlining and callable-capability virtualization are `opt.call.*`; scalarization through the exposed region is `opt.data.*`.

## D4 — Materialization is delayed, not forbidden
Accepted: remain virtual until a semantic boundary requires a universal `Value`; dynamic/opaque calls, reflection, escaping storage, and unsupported representation contracts remain valid boundaries.

## D5 — Residual representation work is evidence-gated
Accepted: compact Data and prepared projection are secondary to removing the materialization boundary itself.

## D6 — Live Family is not frozen BoundMethod
Accepted: virtualizing capability representation must preserve live-world versus frozen-binding semantics.

## D7 — Optimizers consume authority
Accepted: `opt.proof.optimization-facts` projects existing authority. Portable artifacts never serialize VM-local runtime identities/caches.

## D8 — Semantic Int is not a physical range proof
Accepted: immediate/range guard elimination requires explicit physical authority.

## D9 — Rank 10 is a hard evidence checkpoint
Accepted: ranks 12–17 are reordered, narrowed, or closed using fresh post-rank-10 evidence.
