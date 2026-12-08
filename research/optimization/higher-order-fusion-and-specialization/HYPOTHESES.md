# Unverified hypotheses

| ID | Hypothesis |
|---|---|
| HOF-H001 | Singleton proven targets can avoid generic indirect invocation. |
| HOF-H002 | Eligible nonescaping closures need no heap environment. |
| HOF-H003 | Immutable captures can become explicit arguments. |
| HOF-H004 | Known repeated callbacks benefit from specialized workers. |
| HOF-H005 | Bounded target sets can help without whole-program analysis. |
| HOF-H006 | Legal linear pipelines can eliminate intermediate collections. |
| HOF-H007 | Eligible fused traversals need no intermediate adapter/step allocation. |
| HOF-H008 | IASR can scalarize state and accumulators within fused traversals. |
| HOF-H009 | Versioned summaries can expose cross-package opportunities. |
| HOF-H010 | Analysis and code growth can be explicitly bounded. |
| HOF-H011 | Eligible higher-order pipelines can approach equivalent manual-loop speed. |
| HOF-H012 | Dynamic fallback need not pay mandatory specialization overhead. |

Proposed gates (unratified): zero avoidable closures, indirect callbacks and intermediates for canonical eligible cases; one traversal where legal; 5–10% residual overhead vs equivalent Telos loop; preferably <2% compilation overhead, subject to baseline variance and actual pass profile.
