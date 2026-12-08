# Immutable aggregate scalar replacement (IASR)

Status: proposed. This initiative studies how established compilers eliminate the physical materialization of immutable products, tuples and records, replacing them with independent constituent values or materializing only at necessary boundaries.

Research begins with source-level implementation studies of LLVM SROA, GHC CPR/worker-wrapper and Swift SIL; then OCaml Flambda, Graal and MLton where relevant. Lean/Koka reuse is adjacent, not the same transformation. The objective is a source-grounded Telos implementation plan capable of comparable performance on equivalent workloads, without sacrificing correctness or compilation speed.

Read [CHARTER.md](CHARTER.md), [AGENTS.md](AGENTS.md), [STATUS.md](STATUS.md), [ROADMAP.md](ROADMAP.md), [QUESTIONS.md](QUESTIONS.md) and [FINDINGS.md](FINDINGS.md). Numbered folders follow the research progression: literature, current state, measurements, design, experiments, prototypes, validation, results, decisions and final handoff. Empty files are intentional research destinations, not completed findings.
