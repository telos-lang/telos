> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 27 · Borrow source identities during stable index sorting

Canonical owner [T0205](../../../../../../tasks/open/opt.semantic.source-target-collection-and-ordering.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

Definite avoidable copies. The sort needs the order of each complete site identity. It never needs ownership of a temporary copy. The size of the latency win depends on the cost of comparisons and element moves that remain.

Planning only, 2026-12-12. [Debug controls and limits](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md).

## Measured work

[OccurrenceIndex::new](../../../../../../../../telos-semantic/src/source_index/occurrence.rs#L75) clones `occurrence.site` each time the sort requests a key. [expression_products](../../../../../../../../telos-semantic/src/source_index/mod.rs#L787) similarly clones `site.id`. Each [SourceSiteId](../../../../../../../../telos-semantic/src/identity.rs#L851) includes the owner and local ID. Stable key sorting computes both keys for each comparison, even when the offsets alone distinguish two elements.

| Cold `extra`, three dependencies | Sorts | Input rows across passes | Key evaluations with clones | Sort ms |
|---|---:|---:|---:|---:|
| Occurrences | 291 | 41,819 | 413,908 | 143.19 |
| Expressions | 97 | 13,013 | 208,788 | 71.38 |

These counters represent 622,696 key constructions across 97 modules. An independent timer run `deeper` measured 151.95 ms for occurrences and 75.13 ms for expressions. 214.57 ms in `extra` and 227.09 ms in `deeper` bound the respective serial sort costs. Neither run isolates allocation time. Retain the element moves, interval building and all necessary comparisons in the estimate.

## Smallest exact change

1. Use stable `sort_by` at both sites. Compare tuples of start, length, kind priority, role priority and a reference to the full site ID for occurrences. For expressions compare start, length and a reference to the full ID. Rust's borrowed comparison delegates to the same value ordering as the cloned key. Equal keys must retain input order.
2. Keep all three occurrence construction stages. [Declarations](../../../../../../../../telos-semantic/src/source_index/occurrence.rs#L146), [program occurrences](../../../../../../../../telos-semantic/src/source_index/occurrence.rs#L240) and [formal attachments](../../../../../../../../telos-semantic/src/source_index/mod.rs#L563) can expose different sets or tie order. This evidence does not justify removing a stage, omitting the owner or changing interval priorities.
3. Retain the cloning comparator in a differential test. Compare the entire ordered sequences and exact target maps, interval winners at every boundary, expression sites, references, diagnostic spans and both fingerprints. Cover identical keys with distinct payloads, nested and zero-length ranges, different owners with equal local IDs, unresolved hints and incremental range shifts.

Start with [nested sites and advisory hints](../../../../../../../../telos-semantic/tests/semantic/integration/source_index.rs#L1330) and [large interval queries](../../../../../../../../telos-semantic/tests/semantic/integration/source_index.rs#L1371). Require zero sort-key identity clones with identical output, including budget failures. Compare source-index CPU, peak memory and whole-command time with counters disabled. Recheck after [26](../../../../../../plans/optimization/compiler/incremental/26-collect-source-type-targets-once.md), using the same selected modules.
