# STDL001.C9.P1 handoff

## Current state

`STDL001.C9.P1` is `COMPLETE / IMPLEMENTED / UNVERIFIED`. The code and package
boundary edits are present. Rust compilation and native surface generation
passed, but source-language package/API behavior remains unverified.

## Stable takeover map

- Optional project: `packages/numerics/project.toml` and root source, exposing
  sibling modules under `src/{special,statistics,probability}`.
- Universe base math: `telos-core/core/universe/src/math/{package,reduction}.telos`.
- Float source/native API: `telos-core/core/universe/src/scalar/number.telos` and
  `telos-core/src/primitive/math.rs`.
- Complex Float helper consumers: `telos-core/core/universe/src/numbers/float_complex.telos`.
- Probability module and special-function consumers:
  `packages/numerics/src/probability/`.
- Statistics module:
  `packages/numerics/src/statistics/`.
- Migrated special-function test clients:
  `telos-core/tests/core/audit_probes/math.rs`.

## Next focused work

1. Compile and run a client that depends on `numerics` and imports
   `numerics.special`, `numerics.statistics`, and `numerics.probability`;
   exercise representative special, statistical, and probability operations.
2. Exercise `Float.fma`, `Float.copySign`, and `Float.scalePow2` at signed-zero,
   subnormal, overflow, and large-`Int` exponent boundaries.
3. Exercise `logAddExp`, `log1mexp`, `logSumExp` with an iterator, and the
   statistics `mean` delegation, including the documented NaN/infinity/domain
   cases.
4. Run the migrated special-function and probability source-client tests if
   the focused package checks pass.

The numerical behavior must be measured before promoting the checkpoint to
`FOCUSED_TESTED`. `log1pExp` and P3 integer additions remain deferred.
