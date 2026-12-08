# Closure unboxing and environment elimination

Two different mechanisms in pinned Flambda:

1. [Unbox_closures](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/unbox_closures.ml#L25-L87) attempts to pass captured variables as specialized parameters. Requires the option enabled, non-top-level group and nonempty free variables. For each non-stub function, estimates benefit of saved closure construction/access; requests a direct-call surrogate if duplication is small enough. Registers existing inner free variables as additional specialized arguments, grouped by their identity.
2. [Unbox_free_vars_of_closures](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/unbox_free_vars_of_closures.ml#L62-L153) extracts projections from captured values. Deduplicates projection expressions across the entire group, not just each function. Introduces fresh inner/outer variables, records the projection relation, lifts projection definitions around group creation, and rejects growth beyond twice original free-variable count. This can improve field access while a closure still exists; later unused capture removal is needed to eliminate the original captured aggregate.

## Shared augmentation machinery

[Augment_specialised_args](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/augment_specialised_args.ml#L323-L359) tries each definition group transactionally; if any function exceeds Backend.max_sensible_number_of_arguments, discard the entire group. [create_wrapper](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/augment_specialised_args.ml#L420-L509) renames parameters, binds new capture or projection values in canonical argument order and invokes the new worker directly. [rewrite_function_decl](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/augment_specialised_args.ml#L545-L669) skips stubs, empty plans and existing surrogates; appends new parameters to the worker, retains the original body, and publishes specialized argument metadata.

Without surrogate: original identity becomes wrapper, new identity holds transformed body. With surrogate: original body remains up to renaming, a separate wrapper identity acts as direct-call surrogate, and a specialized worker is created. Indirect callers can use original entry instead of always bouncing through wrapper. Direct callers redirect then inline the stub. This is a deliberate code-size/indirect-call tradeoff.

[Inline_and_simplify](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inline_and_simplify.ml#L934-L978) first removes free vars equal to specialized arguments (substitution prevents repeating same unbox transformation), tries capture-to-argument conversion, then projection capture unboxing, then specialized argument unboxing, then unused argument separation. Successful rewrites re-enter simplification. Later dead closure cleanup determines whether an environment disappears.

Illustrative (not upstream emitted IR):
```text
before: let c = closure(worker, rate); map(c, xs)
known callback: map.specialized(xs, rate)
worker: convert(rate, element)
```
Allocation disappears only if original closure is no longer observable and all obligations are preserved.

## Telos correspondence

A captured immutable product's projected leaves may be cheaper than the full object (IASR), but lifting a projection earlier must preserve checks, exceptions, and capture timing. A captured mutable binding cannot be replaced with a snapshot of its value if later writes are visible. Block home token, nonlocal return, lexical member/super context, runtime conformance, GC roots and fiber ownership are independent obligations. Determine whether direct block invocation can retain context without allocating both heap wrappers. No ARC assumption: Telos uses its own managed heap/cells.
