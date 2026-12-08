# IASR literature/source studies

Eight implementation-level studies anchor this research:

- LLVM SROA;
- GHC constructed-product-result analysis;
- GHC worker/wrapper;
- Swift SIL aggregate promotion;
- OCaml/Flambda2 unboxing;
- Graal partial escape analysis;
- MLton representation analysis;
- Lean/Koka reuse mechanisms.

The individual dossiers record pinned source anchors and implementation mechanisms. `comparative-synthesis.md` maps those mechanisms onto Telos.

## Transfer discipline

The studies are not treated as feature checklists.

A mechanism transfers only when:
- Telos has equivalent semantic authority;
- its runtime/lifetime model can preserve the same invariants;
- the mechanism solves a measured or source-confirmed Telos problem.

Rejected as unconditional prerequisites:
- full SSA;
- JIT/deoptimization infrastructure;
- whole-program compilation;
- global monomorphization;
- reference-counting migration;
- heap object reuse;
- native-code generation.

The updated synthesis maps every retained mechanism to existing Telos tickets/design owners and identifies Telos-specific constraints that upstream implementations do not solve directly.

No cross-language timing claim is made from these studies.
