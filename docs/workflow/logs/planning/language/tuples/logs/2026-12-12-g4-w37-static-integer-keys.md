# G4 W3.7 — Static Int key parameters

On `feat/const-data` at `2419e4ca6`, a direct read of an Int-classified callable parameter now participates in mandatory refinement. The source body can return an immutable result local explicitly.

- `checker/body.rs` and `core_surface/tuple_calls.rs` require the checked parameter denotation, canonical Int classifier and matching callable owner. Admission also checks the signature index. The observation retains the symbolic At projection.
- `semantic/world.rs` admits an existing Dependent key with RequiredSymbolic. `chunk.rs`, `chunk/tuple_sequence.rs`, `compiler/lib/scope.rs` and `modules/semantic_lowering.rs` distinguish a parameter load from a literal. The load must use the stable caller and index.
- `artifact/semantic.rs`, `artifact/validate.rs` and `artifact/materialize.rs` preserve the key template through relocation. V64, executable V41 and ABI 20 retain their encodings. The existing key root distinguishes Closed and Template. Template requires zero unused literal bits. The VM still compares the grounded arbitrary-precision integer with the evaluated operand.
- The first source run failed at `t.at(key)` because the compiler can fold a module constant to a matching integer. Both load forms are accepted again for checked module constants. A static parameter always requires its parameter load.

## Evidence

`cargo test -p telos-semantic --test semantic stable_tuple_g4_static_int_parameter_publication` passed the new expression_composition.rs test. `cargo test -p telos-core --test core stable_tuple_g4_mandatory_precise_result_source_execution -- --nocapture` passed, including data_e2e.rs assertions for forwarded -1 and both signs of 10^36. These are generic arguments. The direct literal profile still converts to i64.

With `TELOS_TEST_G4_ARTIFACT` and `TELOS_TEST_FULL_TELOSC_PATH` set to `$PWD/artifacts/universe.telosc`, `cargo test -p telos-core --test core stable_tuple_g -- --test-threads=2` passed 13 tests. The source-free package_chain.rs reified test verified exact Int, String, Bool and Never carriers at 0, 1, -1 and 100. It rejected changed key mode, nonzero unused bits, a replaced load and a changed parameter index. The same artifact environment with `TELOS_GC_STRESS=1 cargo test -p telos-core --test core stable_tuple_g4_reified_and_conditional_package -- --nocapture` passed.

G4 remains partial. External static key owners, direct large literals, arbitrary expression producers, Symbol, raising lookup and Range still need qualification. The next receiver boundary is the hidden instance receiver.
