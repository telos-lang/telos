# Graal PEA regression reference audit — IASR-R006

Classification: EXTERNAL-CONFIRMED checked-in test assertions, not newly executed tests. Pinned Graal 8644eaea776711e02bc319e81a9c4416495f2e80, acquired 2026-12-08. Local Homebrew OpenJDK 24.0.1 (arm64), two Java 17 installs. JVMCI flags accepted for java -version only; no Graal provider or optimized graph execution established. No compiler build/install.

[PartialEscapeAnalysisTest](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisTest.java#L371-L405) structural harness checks elimination of NewInstanceNode and NewArrayNode, total virtual objects in CommitAllocationNode, and sum of block-relative frequency multiplied by materialized object count. After clearing state-after metadata for structural testing, it runs DCE and canonicalization. The frequency is CFG-derived, not observed runtime probability.

| Case | Expected static materialized objects | Expected weighted frequency |
|---|---:|---:|
| test1Snippet | 1 | 0.25 |
| test2Snippet | 3 | 1.5 |
| test3Snippet | 1 | 0.5 |

testDeoptWithVirtualObjects checks explicit deoptimization execution; PartialEscapeWithExceptionTest has arraycopy/blackhole loop with peeling disabled. testCache is ignored at this revision. These are not passing-run claims.

To qualify later, build the pinned Graal compiler with its matching JDK/mx harness, execute the relevant suite, capture version/graph/flags and separately measure dynamic allocation. No exact build command validated yet. Source cache .artifacts/graal-source/. See [dossier](../01-literature/graal-partial-escape-analysis.md).
