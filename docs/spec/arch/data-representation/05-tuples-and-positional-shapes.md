# Anonymous Tuple, Record and Pack representation

Sources: `telos-core/src/product/{mod,shape,anonymous,view}.rs` and
`heap/{tuple,record,pack}.rs`.

The anonymous descriptor registry interns kind, shape, layout and optional
exact retained runtime type. Exact type is provided by semantic metadata;
it is not fabricated from the runtime payload. The shape registry is
separate from the physical layout registry.

Tuple and Pack shape store a positional length and distinct labels.
Record shape stores canonically ordered FieldKeys and a checked
presentation-to-logical permutation. Record construction moves values
from presentation coordinates to canonical storage coordinates. The
accepted record key kinds at the runtime boundary are Symbol, String,
Int (including large integer) and Bool; keys are content-owned.

The untyped `finish_tuple`, `finish_record`, and `finish_pack`
finalizers validate labels/keys, intern shape/layout/descriptor and
construct packed storage. Their empty cases are distinct immediate
values: Unit, EmptyRecord and EmptyPack. Positive-arity TupleObject and
RecordObject hold a descriptor and immutable ProductStorage. Pack roots
hold storage; slices retain a root reference. Typed `finish_*_from_spec`
variants consume semantic lowering evidence instead of fabricating exact
types.

The presence of mixed positional/labeled shape support in VM storage is
not a claim that every such combination is admitted by source Tuple
syntax. See [recognized products](../../lang/product/recognized-products.md).
