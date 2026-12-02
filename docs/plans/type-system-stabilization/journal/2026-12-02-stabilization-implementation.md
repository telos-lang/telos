# 2026-12-02 — stabilization implementation checkpoint

Worktree: `const-data`, branch `feat/const-data`. Existing dirty changes preserved. The shared `artifacts/universe.telosc` was not rewritten by this batch. Isolated Universe and test logs: `/tmp/telos-stabilization.QfPE0Y`.

## Implemented

- Restored exhaustive test walkers for V45 `DenoteTypeValue` in `telos-core/tests/core/modules/static_callable_artifact.rs`.
- Extended source-denied static artifact coverage for union, intersection, mutable TypeForm denotation and hash consistency; extended runtime intersection coverage with a genuine intersection of unions, `TestOf`, `is`, `is not` and `admits`.
- In `telos-semantic/src/types/type_form_identity.rs`, metered nonproper identity preflight traversal and propagated cancellation; charged repeated edges even when nodes are deduplicated; reused portable structural identities during antichain sorting.
- In `telos-core/src/modules/semantic_lowering.rs`, canonicalized callable-analysis traversal before assigning portable data-construction root ordinals. This addresses the insertion-order failure in the SlotMap acceptance regression.
- Migrated HTTP source sites to explicit Result constructor type arguments, explicit receiver for generic flatMap, String conversions, and explicit Option annotations. Changed `TestClient.send(request: ...)` to a labeled selector to avoid the incompatible inherited dynamic `send(_)` contract; updated package callers.
- Marked hypothesis `Settings` as const data to match its existing const constructors; dependency recheck removed all six associated const-construction diagnostics.

## Observed results

- Focused C0-C5 checks passed: 11 semantic/artifact checks, core base-intersection TestOf and malformed descriptor checks.
- Compiler-artifact unit tests: 56 passed.
- TypeForm identity unit tests after the resource patch: 4 passed, including the new bounded repeated-edge/cancellation regression.
- Core test binaries and Archon/Telos CLI compiled.
- Six source-denied TypeForm/carrier integration tests passed again after both semantic and runtime-root patches (37.93 s).
- SlotMap real package entry passed the core integration test and `archon run` (exit 0, 13.29 s), including generation invalidation and sparse/dense usage.
- Parse-kernel real package runtime suite: 11 passed, 0 failed, exit 0. Its source-denied static consumer test also passed.
- HTTP recheck reduced the original 12 errors to three.
- Full SlotMap acceptance initially failed its insertion-order assertion; after the fix, the complete test passed in 223.45 s, including source removal, fresh-process artifact execution, output parity and hostile-dependency rejection. The separate SlotMap runtime-project integration test references a nonexistent `tests/runtime` development world; the tests are now at `tests/*.telos` and require harness migration.

## Remaining gates

- Telos-parser: callable analysis budget exhaustion during lowering, reported Steps 10000/10000. Identify offending callable and true work demand before changing limits.
- HTTP: generic inference conflict at endpoint/extractor.telos:54 and blocked match coverage at routing/router.telos:143 and :183.
- Ecom: hypothesis dependency now reports only three remaining match/binding errors at engine/shrinker.telos:131, :162 and :165; the six const-construction diagnostics disappeared after Settings became const data.
- Broader crate suite, complete union/intersection consumer audit, adversarial depth/resource audit, all package gates, and final shared Universe/native-surface regeneration are not yet certified.
