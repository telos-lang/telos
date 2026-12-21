# Exact primitive pack producer matrix

Baseline 1e4c712607ef90d7ffccf798835edf0f49ac9a82. The independent executable
witness now checks source-derived obligations for true, false, Float 1.25,
Unicode Char é, String alpha, Symbol alpha, and an unsigned 2^64 integer.
The existing small integer witness remains. Each of the seven added cases
accepts the exact producer and rejects its same-type changed payload, a
same-typed substitute receiver and a wrong lane getter. Bool uses the real
True/False opcodes; BigInteger uses its little-endian magnitude.

Debug cargo test -p telos-core --lib stable_tuple_checked_pack -- --nocapture
passed 6/6 (the new matrix exercises seven source fixtures and 21 rejection
controls internally). Existing sccache and shared target retained.
CARGO_INCREMENTAL=0 RUST_MIN_STACK=33554432. No new production behavior or
schema introduced. Signed/unary expressions, selector patterns and
arbitrary computed literal values are outside this profile. The test uses
independently assembled portable instructions; it is not source-denied
package execution.
