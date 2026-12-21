# Verification strategy

A successful compile is necessary but insufficient.

## Test layers

1. **Source/syntax audit** - parse every staged and production `.telos` file independently where possible.
2. **Unit semantic tests** - IDs, stores, scopes, type formation, normalization, relations and solver operations.
3. **Law/generated workloads** - equivalence laws, normalization idempotence, union/intersection laws where specified, subtype laws on supported forms, equality/hash coherence, substitution and insertion-order determinism.
4. **Negative/malformed inputs** - unknown names, duplicates, arity errors, cycles, impossible constraints, inaccessible members and unsupported forms must not panic or fabricate facts.
5. **Differential tests** - compare normalized summaries against Rust authority; classify equal, intentional policy difference, unsupported, blocked and disagreement.
6. **Package corpus** - parser, HTTP, ecom and semantic self-source.
7. **Incremental mutations** - controlled edits with asserted invalidation/recomputation bounds.
8. **Performance/resources** - cold/no-change/one-edit time, semantic allocations, canonical type count, relation queries/hits, solve iterations and maximum budget use.

## Failure policy

Timeout, cancellation or budget exhaustion is a blocked analysis outcome. It must not become success, non-subtyping, non-conformance or an empty diagnostic set.
