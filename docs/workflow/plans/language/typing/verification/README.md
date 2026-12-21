# Verification

Verification is part of the implementation contract, not a final cleanup step.

## Evidence hierarchy

1. **Compile/build gate** — representation closure and exhaustiveness.
2. **Focused semantic unit/integration tests** — one invariant at a time.
3. **Artifact round trips** — semantic and executable portability.
4. **Source-denied execution** — no hidden source/in-memory dependency.
5. **Full relevant crate suites** — regression coverage.
6. **Substantial package integration** — composition across language features.
7. **Performance/resource evidence** — bounded behavior.

A passing higher-level test does not erase a missing lower-level invariant.

## Freshness

Record the exact branch/HEAD and relevant dirty-tree state for significant evidence. Concurrent schema or Universe changes invalidate earlier "green" evidence until rerun.

## Failure policy

Preserve negative evidence. A blocked test is not a pass and should be recorded with the blocker, not silently omitted.
