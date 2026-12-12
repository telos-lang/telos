# G5 — Conditional projection results

The source-free package now executes both branches of an immutable Bool guard. One branch reads a chained positional coordinate and the other reads a label from a different parameter.

`telos-core/src/chunk/tuple_sequence.rs` locates the branch, forward jump and return for both the G4 local-read verifier and G5. `telos-core/src/artifact/validate.rs` admits a conditional projection only when each arm loads one authenticated parameter and performs one or more checked projections. It checks source order, branch spans, guard type, exact lane and receiver evidence and a common checked result. No incoming stack value crosses from one arm to the other. The installation proof remains mandatory. No schema change.

`telos-core/tests/core/modules/package_chain.rs` exercises nine slot instructions and nine hostile executable mutations. Three new mutations replace the receiver, redirect the false edge and replace the guard. The initial jump mutation failed earlier at the stack-height check. The final mutation preserves stack height, so the projection verifier itself must reject it.

Both `TELOS_TEST_G4_ARTIFACT` and `TELOS_TEST_FULL_TELOSC_PATH` pointed to `$PWD/artifacts/universe.telosc`. The filter `cargo test -p telos-core --test core stable_tuple_g5_package_checks_slot_authority_without_source -- --nocapture` passed normally and with `TELOS_GC_STRESS=1`. The combined debug filter passed 13/13.

G5 remains partial. This proof covers a terminal conditional with matching result types. General joins, module initializers, captured producers and conditional getter dependencies still need work.
