# Identity and dense enum collection feasibility

Audit of const-data at d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8;
working tree has concurrent dispatch edits. This is a proposal gate, not a
normative change.

## IdentityMap / IdentitySet

The authoritative class-tower spec places identityHash on Object and === on
Any as a final intrinsic. The current packages/universe/src/object.telos
instead declares primitive hash -> Int and no identityHash. A search of the
current Universe and telos-core source for identityHash yielded no occurrence.
Therefore an available, final, relocation-stable source-level identity hash
cannot be inferred from the spec's ownership table.

Object is the identity-bearing stratum; === is semantic exactness and is not
universally pointer equality (values.md). Restrict K to Object, not Any.
Confirm identityHash admission, collision behavior, stability under GC,
dispatch publication and materialization, and final/non-mediated semantics.
Then use an internal identity-key wrapper whose Hash/KeyEq evidence is
provably stable, or a reusable internal key-evidence lane. Ordinary Hash on
Object keys remains unchanged. Identity hash need not be unique; collision
resolution uses ===. No raw addresses or unchecked casts. Strong retention
is default; weak identity keys are a different feature.

Initial candidates: persistent IdentityMap/IdentitySet and mutable peers
only after the witness is defined. Test colliding identity hashes,
distinct objects with equal state, mutable user hash/equality, moving GC,
and no user callbacks. Gate on R006 unless the lane can independently prove
the same evidence lifetime law.

## EnumMap / EnumSet

docs/spec/lang/traits/enumeration.md defines Enum as a discrete value domain
with contiguous ordinals and roundtrip laws. It is orthogonal to structural
Sum, Product, Ord and Bounded, and deriving Enum remains a migration item.
Universe traits.telos also allows zero- or one-based ordinal domains.
Thus Enum alone implies neither finite cardinality, dense zero-based case
indices nor behavior-independent case indexing. Payload-bearing sum cases
do not necessarily identify individual values.

Require a separately specified finite exact domain descriptor: canonical case
identities, finite count, bijection from admitted values to indices [0,count),
index-to-value inverse, stable metadata/artifact identity and publication
compatibility. Limit the case-indexed first variant to finite nullary cases
or another explicitly ratified finite domain. Do not use display order or
runtime discriminants. A future Enum+Bounded solution would still need lawful
retained ordinal evidence, safe bound/cardinality derivation, and resource
limits; do not conflate it with static case indexing.

With such a descriptor, source EnumSet over BitSet and EnumMap over
Option slots are viable. Define deterministic canonical-domain iteration
rather than encounter order, reject alien descriptors, and distinguish
missing from Some(None). Mutable variants need R003. Until the descriptor
exists, use Map/Set and defer source implementation.
