# Telos research papers

This tree separates paper-specific manuscripts and evidence plans from the shared executable research substrate.

## Layout

- [behavior-world-refinement/](behavior-world-refinement/) — the first paper: behavior-world refinement for live typed open dispatch. Its manuscript, literature ledger, proof plan, verification plan, historical paper-specific probe packets, and recorded paper-specific status documents live here.
- [typed-interception/](typed-interception/) — the second paper: arm- and site-indexed typed interception. This directory owns the manuscript, theorem contract, implementation-correspondence requirements, and P3-specific probe plan.
- [probes/](probes/) — shared research infrastructure. It owns the finite dispatch model, common proof kernel, runtime/evidence oracles, shared schemas, and the cross-paper theorem/probe architecture.

The split is intentional: a paper directory may state what evidence it needs, but reusable semantic machinery belongs under `probes/`. Paper-specific result claims must not be inferred from the existence of shared source.

## Research discipline

1. **Shared semantic facts are named once.** Route admission, unique-least selection, result monotonicity, exact call domains, and static-result bounds are common premises. P1 and P3 may depend on them but should not define incompatible copies.
2. **Paper theorems remain scoped.** Behavior-world refinement proves compatibility across published worlds. Typed interception proves safety of dual-index invocation evidence and transformed results. Neither paper should silently absorb the other's theorem.
3. **Model, mechanization, and implementation evidence are distinct.** A Python oracle is not a Telos runtime result. A Coq source file is not a checked theorem until the proof gate has run. A production implementation path is not covered by a model theorem without an explicit correspondence argument.
4. **No result is upgraded by documentation alone.** Every claim ledger row carries an evidence kind and status. Source-only work remains `AUTHORED_NOT_RUN` or `UNCHECKED`.
5. **Cross-paper reuse is explicit.** When P3 relies on P1's live-world theorem for escaped `Proceed`, that dependency is named as a theorem edge rather than reproduced as a new assumption.

This reorganization is documentation and research-groundwork only. It does not certify any unrun probe, proof, benchmark, or production correspondence path.
