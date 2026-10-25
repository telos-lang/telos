# 06 — Open questions

| ID | Question | Owner slice | Default until answered |
|---|---|---|---|
| Q1 | Does reconstructing the Universe semantic world + query image cost enough to make D2 lose to a dedicated product store? | S0 | D2 stands; next step would be lazy per-module reconstruction, same encoding |
| Q2 | Is current export reachability-rooted in every section? | S0 | S4 must make it so before enabling deletions |
| Q3 | Does `ProgramCompiler` accept a reconstructed semantic snapshot for re-lowering, or does it need source-built-only state? | S0, S4 | `Relowered` falls back to `Cold(producer:lowering-unsupported)` |
| Q4 | Does lowering of one module read other modules' bodies (inlining, foreign static folding)? | S0 | Executable reuse key includes all foreign body fingerprints |
| Q5 | Should `Unsupported` query kinds (SemanticComponent, effects, control, termination, …) be audited for persistence? | after S4 | Recomputed every build |
| Q6 | Is `canonical_universe_semantic_baseline()` cheap? | S0 | Rebuilt every build |
| Q7 | Keep committing the 27.5 MB `artifacts/universe.telosc`? Alternatives: Git LFS; or build it in CI and download by source+producer key. | repository policy, not this program | Keep committing; D4 avoids extra churn |
| Q8 | How do diagnostics of reused products replay for packages that compile with warnings? | S6 | Package warm start disabled for packages with diagnostics until answered |
| Q9 | Finer producer contracts per stage (replacing source digests)? | after S7 | Coarse families |
| Q10 | Workspace `.telos/` contents once Archon gains multi-package workspaces | toolchain program | Resolution and publish state only |
