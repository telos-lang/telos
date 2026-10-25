# Incremental artifact compilation — implementation specification

Program: [ARTF002](../../implementation/ARTF002-incremental-artifacts/PROGRAM.md).
Normative spec: [incremental-compilation.md](../../specs/toolchain/incremental-compilation.md).
Status: **Proposed**. No code in this family is implemented.

## Goal

Make every `.telosc` build — above all `universe.telosc` while the language
itself is being developed — reuse prior work, with output bytes identical to
a cold build, and with all build state in the package's own `.telos/`.

## Reading order

1. [01-current-state.md](01-current-state.md) — census of what exists, with provenance tags.
2. [02-decisions.md](02-decisions.md) — D1–D10, including where this program departs from the 2026-10-25 audit and why.
3. [03-design.md](03-design.md) — components, types, placement.
4. [04-verification.md](04-verification.md) — test matrix; the recomputation frontier is part of the contract.
5. [05-implementation-plan.md](05-implementation-plan.md) — slices S0–S7 with gates.
6. [06-open-questions.md](06-open-questions.md).

## The five things to know

1. **Universe edits currently force a multi-crate Rust rebuild** because
   Universe source is `include_str!`-embedded. A run-time `live` source mode
   (S1) removes that independently of everything else.
2. **The in-process semantic engine is already incremental** (red-green with
   early cutoff in `SemanticDb`); the cold Universe build already runs through
   `SemanticWorkspaceSession::update`. What is missing is resuming it in a new
   process.
3. **The previous `.telosc` already stores what resumption needs**: persisted
   query roots, fingerprints and dependency evidence. It is the product store;
   no second semantic cache format is introduced (D2).
4. **Compiler changes are fingerprinted by family** from Rust sources (D3), so
   backend edits reuse the semantic world and nothing silently runs against a
   stale Universe.
5. **Cold is incremental with an empty prior** — one code path, so byte
   equivalence holds by construction outside seeding and retirement, which the
   verification matrix targets.

## Related specifications

- [builds-artifacts-and-caches.md](../../specs/toolchain/builds-artifacts-and-caches.md) — amended: package-local `.telos/`, development refresh, persistence via the artifact.
- [host-storage-and-installation.md](../../specs/toolchain/host-storage-and-installation.md) — amended HOST-I1.
- [telosc.md](../../specs/compiler-artifacts/telosc.md) — artifact encoding (unchanged).
- [artifact-compilation/](../artifact-compilation/README.md), [executable-products/](../executable-products/README.md) — existing producers this program wraps.
