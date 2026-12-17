# Implementer B: checked pack producer identity (follow-up)

## Baseline and scope

Published checkpoint: d1847940ef6056b82d522c88a0416d505fd29cc5
(feat(tuples): qualify checked pack obligations and rest capture authority).
The following work is uncommitted; semantic-world V74 is a proposed allocation
for integration-owner review, not an independently ratified schema number.
No executable schema change is required by this follow-up.

The V73 obligation census is extended with optional exact literal evidence and
a bounded (16 edges) lexical-root projection chain. Bare lexical reads retain
their V73 representation. Exact literal evidence is mandatory for admission of
literal producers, rather than accepting the old broad literal type alone.
Primitive payload forms implemented: Boolean, unsigned integer syntax
(canonical decimal), Float bits, Char scalar, String and exact Symbol spelling.
Signed/unary literal producers remain outside this proof profile.

Lane getter admission authenticates the selected canonical native Tuple
declaration, actual opcode/selector, physical receiver producer, and closed
input/output lane shape. The RangeSlice path additionally requires the existing
mandatory Tuple slice descriptor and independently checked key producer; this
composed path is implemented but not yet qualified by a composed positive test.
Root provenance remains restricted to immutable entry parameters. Module-local
bindings and arbitrary computed values are not qualified.

Mixed scalar and expansion calls now consider the existing local rest-extension
route resolver when the scalar-slot exact selector misses, restricted to the
checked complete-rest profile and successful static argument binding.

## Qualification

Debug compilation, configured sccache, CARGO_INCREMENTAL=0.
- library-check.log: initial V74 core library check passed; subsequent test
  builds include the mixed scalar/expansion route correction.
- semantic-tests.log: two focused tests passed. V73 compatibility, V74
  source-derived exact literal/projection rows, encode/decode, V73 write
  rejection for new evidence, three malformed controls and direct relocation
  of contribution rows with body-local IDs.
- executable-tests.log: two focused tests passed. Original ten attachment and
  producer controls, plus literal 7 -> 8, same-typed parameter substitution,
  positionals -> labeled getter substitution.

The initial failed receipts are retained. The isolated fixture first omitted
the canonical Tuple owner from export scope; adding it exposed the missing
formal owner catalog in full-world import. Direct checked contribution-row
relocation is tested instead of pretending this standalone fixture establishes
full package import. A separate missing zero-prefix mixed-scalar route was
corrected. The final focused tests pass.

## Remaining gates

- Independently qualify the composed positionals + RangeSlice producer and
  additional literal payload variants, and extend roots to authenticated
  local bindings. The existing executable witness constructs portable
  instructions against a checked snapshot; it is not full compiler lowering.
- Exercise actual nested caller-frame substitution of a Template pack binding
  with a complete-pack-kind metadata parameter and both nonempty and empty
  instantiations. The committed kernel witness uses closed manually supplied
  recipes, not this nested substitution case.
- Imported/qualified forwarding: discover provider-owned rest signatures,
  carry provider receiver authority through lowering and executable validation,
  and authenticate runtime module receiver against the selected canonical
  callable; do not just relax the local-module equality check.
- Full source-denied package and corpus remain unqualified. Previous pinned
  Universe admission failed NativeCatalogFingerprintMismatch, and the fresh
  canonical Universe attempt failed UnknownType(InferenceBlocked). No retry
  was made during this follow-up.
