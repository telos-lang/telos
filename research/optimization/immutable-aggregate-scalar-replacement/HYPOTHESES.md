# Candidate hypotheses (unverified)

| ID | Hypothesis |
| --- | --- |
| IASR-H001 | Eligible projection-only local aggregates need no physical aggregate. |
| IASR-H002 | Unused aggregate storage can disappear without dropping observable field evaluation. |
| IASR-H003 | Eligible nested aggregates can be recursively scalarized. |
| IASR-H004 | Eligible joins can merge constituent values rather than aggregate references. |
| IASR-H005 | Some paths can materialize only when necessary. |
| IASR-H006 | Eligible loop-carried aggregates can become separate loop-carried values. |
| IASR-H007 | Compatible callable boundaries can avoid unnecessary materialization. |
| IASR-H008 | Real workloads benefit from reduced allocation and memory-management traffic. |
| IASR-H009 | Local analysis can be bounded with acceptable compilation cost. |
| IASR-H010 | Managed-reference constituents can be scalarized while preserving ownership/lifetime semantics. |

These are proposals; record counterexamples, tests and evidence before accepting them.

| IASR-H011 | Semantic virtual value identity can be separated from physical leaf storage so immutable aliases share values while mutable rebindings create new versions. |
| IASR-H012 | Existing structured branch/loop lowering can implement the first mutable-product and same-shape join slices with stable leaf destinations and staged/parallel transfers, without a new SSA IR. |
| IASR-H013 | Leaf availability and canonical materialization-cache validity can remain independent for transparent immutable products. |
| IASR-H014 | T0019-class dynamic attribution will show whether alias, mutable-loop, join, call-boundary or residual Value traffic is the dominant next runtime optimization after current LANG005. |

| IASR-H015 | priceBatch(100_000) denotes 300,002 Money constructions per invocation on its written positive-input path; runtime attribution will show how many currently become ConstructData/Data allocations. |
| IASR-H016 | After mutable-local scalarization and exact inline propagation, the dominant residual Money boundary in priceBatch may be the first-class bound apply family rather than ordinary out-of-line Value ABI; devirtualization should be tested before elevating T0031. |
