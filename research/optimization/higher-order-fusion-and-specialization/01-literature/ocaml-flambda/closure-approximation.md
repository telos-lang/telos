# Closure approximation

[Simple_value_approx](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/simple_value_approx.mli#L117-L199) describes abstract values in a private record containing descr, optional variable and optional symbol/offset. Description variants include known blocks with component facts, constants, closure groups, closure values, unknown with reason, bottom, exported identity, symbol and unresolved values. A Value_closure contains the group's approximation and exact Closure_id. The group fact carries function declarations, bound_vars approximations indexed by Var_within_closure, free_vars, specialised_args, lazy invariant parameter/recursive/size facts, freshening and direct-call surrogate map. Function bodies can be unavailable in classic mode; known code identity and body visibility are separate properties.

This domain is richer than a singleton callable ID. It couples an exact member with environment provenance and scope. Freshening tracks copied identities; projection must use the right copy. Unknown is conservative, not a claim that a closure cannot be optimized at a later stage. The source notes explicitly identify missing result-approximation support as future work; do not assume arbitrary returned higher-order functions can be analyzed by this release.

Candidate Telos analysis axes (derived, not actual types):
```text
target: unknown | exact | bounded set
capture source: unknown | constant | local value | shared cell | virtual leaves
body availability: opaque | verified inline body
activation: canonical entry | verified specialized entry
```
Keep these distinct, including partial application/saturation. Preserve canonical semantic proof authority; use existing facts as inputs instead of rebuilding type/dispatch resolution. The actual approximation import/export and branch-join implementation remains open. Bounded target-set analysis is a MLton study, not established Flambda behavior.
