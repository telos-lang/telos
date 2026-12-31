# Collection design resolutions

The [API](collections/api.md) fixes the source contract. This table preserves
the identifiers from the initial review. Each remaining experiment has a
baseline and a decision criterion.

| Question | Decision | Evidence required before changing course |
| --- | --- | --- |
| Q1, ordering | Capture the canonical bilateral plan and immutable dispatch world once per lineage. Keep the capability internal. Unordered violates Ord. | C01 must prove retained worlds, GC, readmission, callback order and artifact validation. |
| Q1A, hashing | Keep key domain, hash, key equality and numeric rules together through conversion. | R006 must prove publication compatibility before digest caching, specialization or prehash. |
| Q2, storage | Use the existing nominal `dense_storage` module and initialized-prefix copy-freeze. | C02 exact applied storage type, hidden slots, GC and source-free admission. |
| Q3, topology | Ordinary B-tree with shared immutable children. | Compare range performance and retained versions before considering B+ links. |
| Q4, node search | Binary search at 31 keys per node. | Compare linear and hybrid search on the same workload and retained comparator. |
| Q5, comparators | Expose Ord-based sorted families only. | Any alternate order needs a stable total-order capability. |
| Q6, ownership | Freeze preserves mutable aliases. Shared roots require path-copy writes. | A consuming operation needs enforceable ownership transfer or revocation. |
| Q7, small maps | One tree layout. | Measure crossover including transitions and memory. |
| Q8, rank | Omit subtree cardinalities. | Require a rank/select workload covering the extra node cost. |
| Q9, ranges | Use `entries(in:)`, `values(in:)`, lowerBound and upperBound with retained comparisons. | Exercise included, excluded, unbounded, reversed and equal endpoints. |
| Q10, degree | Keep fanout private and independent of public type identity. | Retune from measured comparisons, copies and memory. |
| Q11, products | Use typed records and explicit cursor state. | Inspect surviving allocations before scalar replacement. |
| Q12, baselines | Compare Telos reference and optimized paths first. Label host ceilings separately. | Retain operation counts, payload distribution and cost boundaries. |
| Q13, text | Keep Rope chunked with explicit flattening. Keep the accepted Text and Substring contract. | A streaming text protocol belongs to a separate compatibility decision. |
| Q14, indexing | For new indexed families `at` is strict, `get` normalizes negative offsets once. Keep existing SequentialSource for traversal. | No new universal trait until generic algorithms need one. |
| Q17, positions | Repair numeric slots incrementally. | Stable handles require a measured positional-edit bottleneck. |
| Q18, leaves | Preserve UTF-8 boundaries and explicit joins. | Compare leaf sizes and retention before choosing coalescing. |
| Q19, names | PersistentVector and MutPersistentVector are runtime-sized. Vector retains static extent. | Literal changes require a language decision. |
| Q20, size | Keep reservation hints compiler-private. | Exact length must hold through callbacks and mutations. |

[Decision ledger](DECISIONS.md) records ownership and the distinction
between selecting a contract and implementing its runtime support.
