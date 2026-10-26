# F-002: stack overflow aborts the semantic test binary

**Status:** open.
**Index:** [README](../README.md).

## Symptom

Thread `ordinary-expression-stack-regression` overflows its 2 MiB stack:

```
thread 'ordinary-expression-stack-regression' (26510358) has overflowed its stack
fatal runtime error: stack overflow, aborting
```

The process exits with SIGABRT (`TEST_EXIT=101`). Because the whole test binary aborts, every test scheduled after it never runs. The first full run of this session stopped this way after about 470 passes.

## Test

`semantic::capabilities::algebraic_realization::ordinary_float_horner_expression_is_stack_safe_without_realization`

File: `phalcom-semantic/tests/semantic/capabilities/algebraic_realization.rs`, lines around 340–380.

What it does:
- Builds a right-nested Horner expression with 63 levels: `expression = format!("{coefficient}.0 + x * ({expression})")` for coefficients 63 down to 1.
- Parses the source on an 8 MiB thread (`ordinary-expression-parse-regression`).
- Runs `analyze_single_module` on a 2 MiB thread (`ordinary-expression-stack-regression`). It asserts there are no diagnostics and that the Horner expression publishes a `Float`-typed product.

The test is a stack-budget regression guard. The overflow means the guard is currently failing on this machine.

## Reproduction

```bash
cargo test -j 4 -p phalcom-semantic --test semantic -- --exact semantic::capabilities::algebraic_realization::ordinary_float_horner_expression_is_stack_safe_without_realization --test-threads=1
```

Debug profile. The overflow happens in the analysis thread, not the parse thread.

## Evidence

| Tree state | Result | Log (scratchpad) |
|---|---|---|
| Current tree (`4c04be9d5` and later) | overflow, `TEST_EXIT=101` | `stack_mine.log` |
| Current tree with `session.rs` reverted to HEAD (`cb6f3bf6b` version) | overflow, `TEST_EXIT=101` | `stack_head.log` |

Interpretation: the overflow does not come from the F-005 change to `session.rs`. It also occurs with the HEAD version of that file.

## Known

- The overflow is deterministic (two runs, same thread name and exit code).
- It happens in a debug build.
- The thread budget is 2 MiB. The parse thread has 8 MiB and does not overflow.

## Ruled out

- The F-005 `session.rs` change. Reproduces with it reverted.

## Not yet established

- Pure baseline at `cb6f3bf6b` (with no other changes from this session). The baseline semantic run used `--skip` for this test, so it did not check it. The two runs above differ only in `session.rs`. Every other commit from this session is present in both. A pure-baseline run is cheap: build the worktree at `cb6f3bf6b` and run only this test.
- Which frame grows. Candidate call chain: the analysis entry point in `phalcom-semantic/src/workspace.rs` and the expression checker (`phalcom-semantic/src/checker/expression.rs`). Not measured.

## Next steps

1. Run the pure baseline for this single test (worktree at `cb6f3bf6b`, own `target/`, `-j 4`).
2. If it overflows at baseline: record F-002 as pre-existing and decide between (a) reducing stack use on the analysis path and (b) a larger budget for this one test. Option (b) hides the regression; prefer (a) unless a decision says otherwise.
3. If it passes at baseline: bisect the four commits of this session (`e99a1d89c`, `91e775b3e`, `7e8c6b02b`, `4c04be9d5`) for the frame increase.
4. Until resolved, run the semantic target with `-- --skip ordinary_float_horner_expression_is_stack_safe_without_realization`.
