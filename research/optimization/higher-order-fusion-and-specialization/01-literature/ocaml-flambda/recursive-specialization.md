# Recursive invariant parameter analysis

[invariant_params.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/invariant_params.ml#L145-L265) constructs a relation among pairs of function and parameter identity. It builds parameter position arrays, resolves known function-variable aliases, walks function bodies, tracks escaping group members and used variables. For calls within the group, parameter argument -> callee parameter edges record direct forwarding. A nonparameter input to a tracked position becomes unknown (Top for invariance); missing args of partial calls also become unknown. Overapplied parameters beyond callee arity are excluded from that relation. Function values used outside recognized call positions may escape; escaped members receive unknown inputs. Transitive closure propagates parameter relationships.

[invariant_params_in_recursion](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/invariant_params.ml#L296-L355) marks a parameter noninvariant if its source relation is Top or if it can be supplied by a different parameter of the same function. It computes remaining invariant params and alias sets among them. This is an underapproximation of values unchanged from a group's external call, not a general higher-order points-to analysis.

Original pseudocode:
```text
for each group call:
    for callee parameter:
        if corresponding argument is tracked caller parameter: add source edge
        else: mark source unknown
for each escaped member: mark all inputs unknown
propagate relation transitively
reject params with unknown source or different same-function parameter source
publish invariant params and compatible aliases
```

Example: f(callback, xs) recursively passes callback unchanged, so specialization to known callback can survive. f(callback, xs) calling itself with another callback cannot assume same identity. Mutual recursion requires propagating parameter flow across group members.

Cost (derived): body traversal plus relation closure over tracked parameter pairs; potentially many relation edges and transitive implications, not guaranteed linear. Caching and bounding by SCC/group and facts is important for Telos incremental compile time. Audit actual transitive_closure worklist and alias detection further before proposing an algorithm. Telos needs canonical callable/parameter IDs and stable dependency fingerprints; a stale summary must not authorize a direct call.
