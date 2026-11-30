# Packed product layouts and storage

Sources: `telos-core/src/product/{layout,storage,registry}.rs` and
`telos-core/src/heap/trace.rs`.

`ProductLayout` maps dense logical indices to physical word offsets and
slot representations. Construction sorts by logical index, rejects missing
indices, overlapping intervals and offset overflow, and records the word
length and offsets of Value slots. `ProductLayoutSpec::build_layout` assigns
dense physical offsets before validation. `ProductLayoutRegistry` interns
layouts; its IDs are local to the runtime.

| Representation | Words | Trace as Value |
|---|---:|---|
| Int64 | 1 | No |
| Float64 | 1 | No |
| Bool | 1 | No |
| Symbol | 1 | No |
| Value | 2 | Yes |

`ProductStorage` retains the layout ID and boxed u64 words.
`from_values` validates full arity and encodes the supplied values by logical
index; load/store validate layout length and physical representation.
An Int64 slot accepts an immediate Int, not arbitrary big integers.

Positive-arity data, general sum cases and anonymous products share this
storage mechanism. Anonymous typed construction may choose specialized
representations; untyped finalizers currently use Value slots. Packed
storage is not the semantic shape or nominal identity.

GC traces the Value offsets in the layout for Data, AdtCase, Tuple, Record
and root Pack. Pack slices trace the root handle. Represented physical
components use their physical layout, not the logical component type, for
GC tracing. See [attribute architecture](../attributes/README.md).
