# Runtime conformance — borrow evidence slot slices

Date: 2026-12-02  
Subplan: [T20.4](../01-initial-typing-performance/TASKS.md)  
Status: STRUCTURAL_VERIFIED (focused runtime coverage; complete suite blocked)

## Problem

`resolve_runtime_conformance_environment` copied the complete caller and constructor witness-slot arrays into temporary vectors before resolving individual required witnesses. Each populated slot clone could also retain shared route and selection payloads, even when the slot was not used.

## Change

`telos-core/src/typing/runtime_conformance.rs`: borrow immutable slot slices from the environment registry during slot-node preparation. Preserve empty/missing-environment behavior and clone only those selected slots that become owned slot nodes. Borrows end before materialization mutates the VM. No change to proof selection, dispatch capture, environment identity, or snapshot authority. This is not executable witness caching or proof memoization.

| Structural operation per resolver invocation | Before | After |
|---|---:|---:|
| Full evidence vector copies (nonempty caller + constructor environments) | Up to 2 | 0 |
| Owned clones of selected forwarded slots | As needed | As needed |

No measured latency, allocation-byte, or RSS improvement is claimed.

## Verification

Head `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`, dirty worktree, debug instrumented core test build. Runtime conformance source SHA-256 `831edee697459bbce8e601f969707d496e511d1b20a0fc40e67420624dce7ace`. Isolated Universe SHA-256 `f8dce9c873370929128c313824d6366173531dfeebeb559334bbda915627ee03`.

Command: `RUST_MIN_STACK=33554432 TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-ecom-continuation.ZOvp5e/universe.telosc TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-continuation.ZOvp5e/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-continuation.ZOvp5e/universe-state cargo test -p telos-core --features perf-observability --test core language::generic_conformance:: -- --test-threads=2`.

[Raw result](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/conformance-borrow.txt): build succeeded; 7/12 passed, including bounded caller forwarding, owner receiver specialization, cross-module evidence, exact trait-header prerequisite, exact enum case and distinct witnesses. Five fixtures failed at guest compilation (four static-body errors, one missing method parameter type annotation); none reached runtime conformance. Exit status 101. No before/after baseline rerun for those five failures. Full conformance suite is not green. `git diff --check` passed.

## Remaining

Resolve guest fixture compilation failures, verify constructor witness forwarding and captured dispatch worlds, then implement authority-correct proof reuse and measure cold/warm costs. Do not extrapolate this local removal of copies into a package speedup.
