# Profitability, convergence and scheduling

Source-confirmed guards:
- [inlining_decision](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/inlining_decision.ml#L301-L475): default recursive specialization requires closed group, useful invariant facts, threshold and not self-call. Try candidate, evaluate estimated benefit, optionally simplify subfunctions and evaluate again; discard if unprofitable.
- [unbox_closures](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/unbox_closures.ml#L25-L87): estimate removed calls/primitives from closed environments; weigh scaled body size using unbox_closures_factor for surrogate duplication.
- [unbox_free_vars_of_closures](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/unbox_free_vars_of_closures.ml#L124-L153): reject >2x captured-variable growth.
- [augment_specialised_args](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/augment_specialised_args.ml#L323-L359): group rollback at backend sensible argument count.
- [flambda.mli](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda.mli#L282-L299): original group identity helps prevent copies of same functions from specializing/inlining within one another.
- [flambda_middle_end](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/middle_end/flambda/flambda_middle_end.ml#L82-L160): repeats inline/simplify, unused closure removal, lifting and noninlining cleanup in rounds. Rewrites may expose further opportunities.

Transfer principles: do not adopt numeric thresholds without Telos evidence; bound number of workers, capture/leaf count, bytecode growth, analysis rounds, recursive origin depth and artifact metadata. Record candidate rejection reasons; distinguish mandatory generic path from speculative clone. Measure specialization compile cost and dynamic direct call/closure savings, including callers that would be slower due to adapters or extra arguments. A useful cost model includes avoided closures, captures, indirect invocation and allocation traffic minus argument transfers, frame size, adapter overhead, extra instructions and code/cache costs.

No timings or enabled compiler probe. Follow-up: inspect inlining_cost.ml and environment budgets, cross-unit imported approximations, actual tests and machine code. Separate closure improvement from collection fusion attribution.
