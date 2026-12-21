# Ticket 13 — Slice T2.1: retain compiler-domain digests, transfer compiled ownership

Baseline 2419e4ca6, perf/compiler-optimization with tickets 03/08/09/06 in the dirty worktree. Only package_artifact.rs changed in this slice. No release build.

## Implementation

Extract project_converged_package from the bounded two-pass identity loop. The final identity and owned PackageProjection are returned together. Each projection pass computes CompilerSectionDigests once from the four encoded buffers; the same values feed ArtifactIdentity::derive_compiler and the compiler header. The values do not cross identity retries. Container assembly consumes its projection and returns the CompiledProgram by move rather than cloning the program at convergence. Header schema labels, directory and artifact digest domains, canonical order, limits, builder, final parse, executable attachment and independent admission are unchanged.

This slice deliberately does not remove the intermediate compiler container, executable attachment copies or final admission. Those require separate parity and first-failure proof. No claims about eliminating retries or whole package assembly.

## Component-level debug result

The independent probe was extracted verbatim from the writer's CompilerSectionDigests helper and ignored compiler_section_digest_debug_scale test, linked against the existing debug artifact crate. This isolates hashing from the concurrent tuple baseline and does not test package capture or admission.

Universe artifact SHA-256: 3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e. Four section payloads total 30,668,743 bytes. Seven alternating pairs: median 34.599125 ms (two computations) vs 17.198917 ms (one computation), 2.01x; 8 -> 4 domain hash calls, 61,337,486 -> 30,668,743 bytes submitted to these hash functions. Identical digest tuples in all pairs. Does not include other hashing, clone cost, serialization, or any package-level latency. Debug timing with other local builds active.

Reproduce extracted probe from worktree using the matching debug artifact rlib (replace hash suffix if regenerated):

    DEPS="$HOME/telos-perf-targets/archon-perf-observability-debug/debug/deps"
    CARGO_MANIFEST_DIR="$PWD/telos-core" rustc --edition=2024 --test -C opt-level=0 -L "dependency=$DEPS" --extern "telos_compiler_artifact=$DEPS/libtelos_compiler_artifact-f7e69c6d28b6ab9f.rlib" docs/workflow/plans/optimization/compiler/incremental/evidence/debug-2026-12-12/opt13-digest-probe.rs -o /tmp/telos-opt13-digest-probe
    /tmp/telos-opt13-digest-probe --ignored --nocapture

Core test added: converged_package_projection_preserves_bytes_and_moves_compiled_program. Recompute four digests independently; reassemble the candidate container using those digests, compare full bytes; verify original entry module map node address survives transfer; compare public writer bytes/summary/identity with documentation None/All. This is a narrow comparator, not an independent reimplementation of the entire writer.

Remaining: production package parity/first-error tests including test catalogs/attributes/dependencies, full build and actual node-level timings, T1 attribution, T2.2 onward. Compile-only shim for the two baseline missing data_semantics arguments is not part of optimization.

## Core verification outcome

Core debug test binary compiled in 87 seconds; in-crate digest benchmark passed (median 34.733291 vs 17.300167 ms). The initial exported module-function fixture reached projection but failed API symbol declaration-shape validation for values.fn:value(), before the new assembly path. No unrelated presentation fix included. The exact failure is preserved in opt13-module-function-parity.log; its pre-existing status has not been established by compiling an unchanged baseline. Changed the qualification fixture to an exported class with documented class-side callable, preserving both None and All retention modes.

Recompiled in 21.88 seconds. converged_package_projection_preserves_bytes_and_moves_compiled_program passed (4.08s), validating compiler-only package bytes using a pinned real Universe, exact digest/header byte parity, move identity, public writer bytes/summary/identity for both documentation modes. This does not certify the full executable attachment path, test catalogs, identity retry, first-rejection matrix or release performance.

Reproduce on a buildable baseline:

    export CARGO_TARGET_DIR="$HOME/telos-perf-targets/archon-perf-observability-debug"
    cargo test -p telos-core --lib --features perf-observability converged_package_projection_preserves_bytes -- --nocapture
    cargo test -p telos-core --lib --features perf-observability compiler_section_digest_debug_scale -- --ignored --nocapture

