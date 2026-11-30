# Runtime data representation

Status: **implemented runtime representation**, source inspection at
`9c848a004`, 2026-11-30. These pages describe current implementation
mechanisms, not future product syntax or complete compiler conformance.

| Document | Responsibility |
|---|---|
| [Value representation](01-value-representation.md) | Uniform runtime word and tags |
| [Product layout and storage](02-product-layout-and-storage.md) | Physical packing, interning and tracing |
| [Nominal data](03-data-classes-and-records.md) | Declaration and specialization descriptors |
| [Sum variants](04-adt-enum-variants.md) | Root, variant and specialization identities |
| [Anonymous products](05-tuples-and-positional-shapes.md) | Distinct Tuple, Record and Pack |
| [Pipeline](06-code-walkthrough-and-pipeline.md) | Semantic projection through VM materialization |

Accepted source semantics are owned by [product specifications](../../lang/product/README.md).
VM-local registry IDs and storage offsets are implementation coordinates, not
portable semantic identities. Historical source maps are in Git history;
current evidence is the named source and regression code, not a fresh test run.
