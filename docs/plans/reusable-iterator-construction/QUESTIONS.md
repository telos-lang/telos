# Design and implementation gates

| ID | Question / resolution |
|---|---|
| Q01 | Can module-qualified and selector-imported generic functions re-export across barrels and execute with correct hidden receiver? Probe; no factory class fallback by default. |
| Q02 | Can abstract generic bases initialize inherited storage, dispatch protected hooks, enforce finality and specialize projected superclass arguments? Probe. |
| Q03 | Does Iter evidence propagate coherently to descendants? Baseline explicit leaf impl, no abstract-base impl; adopt inherited evidence only as one coherent strategy. |
| Q04 | Can refinement supply parent associated bindings without unsupported defaults or overlap? Separate ratification; preserve direct optimized Iterate. |
| Q05 | Typed callable capability for bound Family, exact Method and call object? Coordinate dispatch plan. |
| Q06 | sequentialCursor default and mutual module reference resolve? Probe; direct constructor fallback. |
| Q07 | Existing nominal cursor/adapter declaration identity and module imports survive migration? Audit. |
| Q08 | Versioned cursor public or internal? Measure and preserve error timing. |
| Q09 | StatefulCursor benefit versus transition allocation/dispatch? C1 review, direct Unfold state fallback. |
| Q10 | Reentrant next and index overflow: follow existing arithmetic, document non-guarantees; no silent wrap. |
| Q11 | Perf thresholds and evidence before migration; no asymptotic regression. |
| Q12 | Bound-reader overload with same selector as source capability: prove typed route coherence before publishing. |
| Q13 | successors first-yield laziness and exact representation; separate extension. |

No general trait-associated factory dispatch prerequisite remains.
