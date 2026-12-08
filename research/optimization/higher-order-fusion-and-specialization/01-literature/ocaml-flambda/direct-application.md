# Direct application and devirtualization

## Transformation path

[Inline_and_simplify.simplify_apply](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inline_and_simplify.ml#L674-L775) simplifies the callee variable and each argument, obtains approximations, and calls check_approx_for_closure. On a successful exact closure approximation, obtains the group and member declaration. It follows direct_call_surrogates transitively; if redirected, introduces a fresh variable via Move_within_set_of_closures and records the corresponding approximation in the environment. Missing declaration for a proven member is an internal error. When upgrading Indirect it credits direct-call benefit.

Dispatch by arity: exact saturation -> simplify_full_application -> Inlining_decision.for_call_site; overapplication -> split the full invocation and apply remaining args indirectly to its result; partial application -> separate wrapper construction path. See [partial/over application](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inline_and_simplify.ml#L775-L874). Failed approximation retains indirect invocation and unknown result.

[for_call_site](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inlining_decision.ml#L500-L514) constructs a Direct application as the original candidate before deciding on specialization or inlining. This means a rejected specialization can still preserve direct application. Later lowering emits Udirect_apply with code label; only closed constant functions omit environment. Indirect uses Ugeneric_apply ([lowering](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda_to_clambda.ml#L247-L258), [direct](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda_to_clambda.ml#L430-L445)).

Original explanatory algorithm:
```text
resolve value approximation(callee)
if not exact: retain generic call
if surrogate: follow mapping, preserve environment identity
if full arity:
    direct = canonical selected label + arguments + environment if needed
    try profitable specialization/inlining
    otherwise keep direct
elif underapplied: preserve partial application contract
else: full call then remaining application
```

## Telos implications

T0070 already targets reuse of a single executable-target pool for compiler-selected direct calls; T0022 is a general exact inlining proposal. Do not introduce a parallel resolver. Higher-order identity must additionally establish closure instance, lexical context, receiver, type/conformance environment and block home semantics. The initial safe experiment is a statically known nonescaping block with no nonlocal control or context requirements, then immutable captures, then shared cell captures. Dynamic fallback must preserve canonical behavior. Verify actual call path and bytecode verifier before designing a new instruction.
