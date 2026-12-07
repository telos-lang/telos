# Semantic inference — linear constructor-position selection

Date: 2026-12-05

Subplan/task: [opt.semantic.constructor-position-uniqueness](../../tasks/closed/opt.semantic.constructor-position-uniqueness.md)

Status: STRUCTURAL_VERIFIED

Source: `feat/const-data`, base `ee2353800356419d94cbba071c1b23b6056637da`, with the uncommitted `inference.rs` fingerprint recorded below. Debug test binaries are fingerprinted in the [verification record](../evidence/opt.semantic.constructor-position-uniqueness/verification.md).

## Problem and baseline

`InferenceSession::select_constructor_positions` generated every increasing `k`-subset of `n` actual argument positions, cloned each position vector, and filtered the candidates afterward. Its work and candidate storage grew with `C(n,k)`. It also recomputed known formal types for each candidate.

## Implemented change

The method computes each formal's known type once. If every formal is unknown, it returns the established trailing positions directly. Otherwise, forward and backward greedy scans find the earliest and latest viable ordered embeddings. The method returns a selection only if the two embeddings are equal. No production candidate set or enumeration helper remains.

Unknown formals remain wildcards. Known formals still require exact `TypeId` equality. Constructor synthesis, inference identities, diagnostics and solver convergence are unchanged.

With `perf-observability`, the matcher records formal/actual width distributions and counts no-evidence, unique, ambiguous and no-match outcomes. Those calls are removed from builds without the feature.

## Verification

The default-feature debug run passed two focused unit tests, four constructor-alignment semantic integration tests, and one value-specialized data-constructor test. The feature-enabled debug run passed the recorder test for width distributions and outcome counts. The test-only exhaustive oracle covers all binary actual sequences and ternary formal patterns through width 5. The 64-actual/32-formal regression exercises the all-unknown and ambiguous cases without combination generation. Formatting and whitespace checks passed.

| Metric | Before | After | Evidence |
|---|---|---|---|
| Candidate generation | `C(n,k)` vectors | None in production | Source search and adversarial regression |
| Matcher work, fixed lookup cost | `Θ(C(n,k) * k)` | `O(n + k)` | Two linear scans |
| Position storage | `O(C(n,k) * k)` | `O(k)` | One known-type vector and two embeddings |

The source and test-binary hashes, commands and raw output are in the [verification record](../evidence/opt.semantic.constructor-position-uniqueness/verification.md). No release timing, package allocation profile or workload frequency was measured.

## Remaining risks and follow-up

The semantic result is differentially checked for small inputs, and the former combinatorial case is bounded structurally. Package arities and total package impact remain unmeasured. opt.runtime.observability-and-performance-qualification owns that qualification. The next solver optimization, opt.semantic.inference-worklist-solver, still needs opt.runtime.allocation-and-memory-observability work counters and a budget rule that preserves the current non-convergence bound.
