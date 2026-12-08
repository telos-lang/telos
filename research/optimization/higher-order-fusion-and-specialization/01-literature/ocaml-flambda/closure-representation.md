# Closure representation

## IR and identities

[flambda.mli](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda.mli#L22-L47) defines application kind (verbatim OCaml source; Pierre Chambart/OCamlPro, Mark Shinwell and Leo White/Jane Street, copyright 2013–2016 OCamlPro SAS and 2014–2016 Jane Street Group LLC; LGPL-2.1 with linking exception):

```ocaml
type call_kind =
  | Indirect
  | Direct of Closure_id.t
```

The apply record also retains func, args, dbg, inline and specialise attributes. The func variable remains meaningful for a direct call because it may carry the environment. A closure group can contain mutually recursive function declarations; Project_closure selects a member, Move_within_set_of_closures moves between members and Project_var accesses environment data. See [closure conversion](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/closure_conversion.ml#L535-L615); the conversion establishes explicit group declarations and free-variable mappings.

[set_of_closures](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda.mli#L201-L280) comprises function_decls, free_vars, specialised_args and direct_call_surrogates. free_vars maps inner captured variable identities to outer values at group creation. specialised_args maps parameters to outer values they are proven to alias at every call, including recursive calls. Both carry optional projection relationships through specialised_to. These are different namespaces: specialization is not simply adding every free variable to a runtime closure. The stable set_of_closures_origin groups copies of the same original to constrain recursive inlining/specialization; unique group ID identifies an actual IR group. Function declaration includes parameters, body, precomputed free variable and symbol sets, stub flag and optimization annotations.

## Physical runtime layout

[closure_offsets.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/closure_offsets.ml#L20-L89) computes two maps: Closure_id -> word offset, Var_within_closure -> word offset. Starting at -1, a function's offset is current position + 1; the position advances by header, full-application code pointer, arity word, plus a further application code pointer for arity >1. All captures follow code entries. Subsequent function entries have infix headers; this permits a pointer to a member of the group rather than allocating each mutually recursive closure independently. Free variables get consecutive word offsets in map order. This describes offset calculation, not a complete heap header/GC scanning ABI; native allocation and runtime representation require follow-up.

The lowerer [flambda_to_clambda.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda_to_clambda.ml#L430-L445) omits the callee environment argument only for functions it classifies constant/closed. Otherwise the exact direct label is invoked with the closure as a trailing argument. Thus direct call alone does not imply allocation elimination.

## Telos transfer

Separate semantic callable identity, exact executable identity, instance environment, capture mode and lifetime, home-frame context and representation. Telos closure groups/objects need not mimic OCaml infix layout. Audit the actual VM block contract before converting captures to plain values; mutable/late-init captures may require shared cells. See ../../02-current-state/closure-lifecycle.md. IASR virtual captures could transport logical leaves only under sound lifetime and identity rules.
