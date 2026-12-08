# HOF-R001 — OCaml Flambda (first checkpoint)

Pinned OCaml 5.4.0, peeled release commit [907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16](https://github.com/ocaml/ocaml/tree/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16), accessed 2026-12-08. Original Flambda, not Flambda2. Source cached under .artifacts/upstream-source/ocaml/; 13 implementation/interface files, 7,531 lines excluding license. [License](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/LICENSE): LGPL-2.1 with OCaml linking exception; retain copyright/attribution on reused source. All pseudocode here is original explanatory reconstruction except marked verbatim excerpt. Local OCaml 5.2.1 reports flambda:false; no Flambda IR experiment, regression test execution or timing performed.

## Source map and reading order

| Source | Role |
|---|---|
| [flambda.mli](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda.mli) | IR and closure-group contract |
| [closure_conversion.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/closure_conversion.ml) | Lambda to Flambda closure groups |
| [simple_value_approx.mli](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/simple_value_approx.mli) | Abstract value and closure knowledge |
| [inline_and_simplify.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inline_and_simplify.ml) | Application/closure simplification |
| [inlining_decision.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inlining_decision.ml) | Inlining/specialization decisions |
| [inlining_transforms.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inlining_transforms.ml) | Copy and specialize recursive declarations |
| [invariant_params.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/invariant_params.ml) | Recursive argument flow relation |
| [unbox_closures.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/unbox_closures.ml) | Capture-to-argument transformation |
| [unbox_free_vars_of_closures.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/unbox_free_vars_of_closures.ml) | Lift captured projections |
| [augment_specialised_args.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/augment_specialised_args.ml) | Shared wrapper/worker rewrite machinery |
| [closure_offsets.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/closure_offsets.ml) | Runtime closure layout offsets |
| [flambda_to_clambda.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda_to_clambda.ml) | Direct/generic call lowering |
| [flambda_middle_end.ml](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda_middle_end.ml) | Pass order, repeated simplification and dead closure cleanup |

Dossiers: [representation](closure-representation.md), [approximation](closure-approximation.md), [direct application](direct-application.md), [unboxing](closure-unboxing.md), [specialization](higher-order-specialization.md), [recursive invariants](recursive-specialization.md), [profitability](profitability.md).

## Synthesis

Known target does not imply absent environment. Flambda first propagates closure approximation, rewrites a known full application to a direct call, then may specialize a recursive higher-order body, pass captures explicitly, eliminate unused captures and lift closed values. Direct calls to closed functions omit the environment argument at Clambda lowering. Each transformation has distinct legality and cost gates. In Telos the equivalent research should reuse canonical target authority and existing executable pools, while distinguishing closure instance, capture cells and block invocation context from code identity.

Outstanding: deeper closure conversion and freshening, imported export approximations, inlining transform rewrite branches, effect analysis, backend codegen, pinned tests and enabled compiler probes. No claim of exhaustive audit. Next: Rust iterator specialization and MLton target-set analysis; use this study to inform a generalized callback specialization design, not a name-based collection optimizer.
