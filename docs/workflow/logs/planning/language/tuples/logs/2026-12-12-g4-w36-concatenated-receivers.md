# G4 W3.6 — Concatenated Tuple receivers

On `feat/const-data` at `2419e4ca6`, the focused baseline passed 68 inference, 23 semantic and 13 artifact-backed core tests. The worktree includes prior unstaged changes.

In `telos-core/src/typing/environment.rs`, Tuple lane reconstruction now substitutes concatenated segments in order and preserves each independent remainder. An open lane followed by a nonempty contribution cannot be represented by a required prefix and one tail. Grounding rejects it. Final Tuple formation checks duplicate labels. The regression failed at `representable open lanes` before this change.

In `telos-semantic/src/core_surface/tuple_calls.rs`, publication and the independent obligation check now recognize fixed lanes, kinded pack parameters and canonical complete-pack projections in flattened compositions. The solver still requires evidence for each binding. No partition or suffix subtraction rule was added. The store and wire versions remain unchanged.

## Focused evidence

- `cargo test -p telos-semantic --test semantic foundations::inference:: -- --test-threads=2` passed 69 tests including explicit empty and nonempty substitution in both orders in `foundations/inference.rs`.
- `cargo test -p telos-core --lib stable_tuple_g4_concat_recipe` passed one test including typed and unconstrained tails, generic fixed entries, duplicate labels and an unsupported open middle.
- `cargo test -p telos-semantic --test semantic stable_tuple_g4_concat_publication` passed one test in `foundations/expression_composition.rs` covering three declared dependent returns.
- `cargo test -p telos-core --test core stable_tuple_g4_mandatory_precise_result_source_execution -- --nocapture` passed and refreshed Universe.
- With both `TELOS_TEST_FULL_TELOSC_PATH` and `TELOS_TEST_G4_ARTIFACT` set to `$PWD/artifacts/universe.telosc`, `cargo test -p telos-core --test core stable_tuple_g4_variadic_package -- --nocapture` passed. The package_chain.rs test deletes source before loading and checks seven mandatory symbolic rows and 25 exact carriers. Explicit method application accepts one trailing expansion. The mixed example supplies the positional pack and infers the labeled lane from the argument.

This qualifies the tested Tuple recipes. Standalone open pack materialization, nested concatenated forwarding and open concatenation through a package remain unqualified. G4 and G5 remain partial. W3.7 addresses value-classified Int key producers.
