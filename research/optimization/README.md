# Telos optimization research

Permanent source-oriented research workspace for compiler and runtime optimization. Each initiative investigates a particular mechanism across reference language implementations, establishes exactly how it works, and translates the evidence into an implementable Telos architecture with comparable performance under equivalent semantics and workloads.

This is a research library and laboratory, not the production implementation workflow. Retain primary-source evidence, implementation anatomy, algorithms, data layouts, interfaces, invariants, cost models, experiments, alternatives and negative results. Prefer depth over breadth: a planner should be able to reconstruct the relevant mechanism without rereading an entire upstream repository.

## Navigation

- [AGENTS.md](AGENTS.md): research and evidence contract.
- [ROADMAP.md](ROADMAP.md): research directions; [INDEX.md](INDEX.md): initiative registry.
- [methodology/](methodology/): reusable protocols.
- [architecture/](architecture/): source-confirmed Telos architecture, shared across initiatives.
- [references/](references/): revision-pinned external sources and reusable language dossiers.
- [benchmarks/](benchmarks/), [baselines/](baselines/), [tooling/](tooling/): reproducible performance evidence.
- [templates/](templates/): uniform research document formats.
- [decisions/](decisions/) and [synthesis/](synthesis/): cross-initiative decisions and knowledge.
- [immutable-aggregate-scalar-replacement/](immutable-aggregate-scalar-replacement/README.md): first initiative.

- [higher-order-fusion-and-specialization/](higher-order-fusion-and-specialization/README.md): second parallel initiative.

Ratified production designs and implementation tickets belong in `docs/workflow/` according to repository policy. Research does not authorize production changes. The target is performance parity for comparable operations, not a claim of parity before measurement.
