# Checkpoint C — runtime reification and membership verification

Status: advanced / focused-tested for the R07 and R09 runtime regressions.
C1, TASK-0457 and TASK-0458 remain open. G3/G4 are not certified.

## Changes in this continuation

- Fixed compilation of the R09 transitive superclass and R08/R10/R11
  mixed-wildcard/structural recipe fixtures in core typing membership.
- The first complete membership run compiled and returned 16 pass, 2 fail.
  Both negatives returned Unavailable because the synthetic Builtin
  namespace was not resolvable by RuntimeTypes::module. The semantic
  stable identity importer admits only the canonical Universe identity
  outside a bound owner catalog. Corrected the fixture identities,
  supplied declaration-owned invariant parameter records and signatures,
  and used kernel-only VM initialization. No oracle was weakened.
- Restricted runtime type-form root collection to the intended reifiable
  forms; excluded arbitrary static-domain terms, retained proper nominal
  application StaticTerm handling, and avoided fallback projection with
  absent executable recipes. TypeParameter retains exact descriptor
  reification in value position; class-side receiver remains class-only.
- Corrected stale opcode manifest expected count 152 to 153. The macro
  already generates every variant, including RuntimeTypeUnion.
- Audited both static carrier relocation paths: public standalone graph
  import rejects TestCarrier; semantic-world reconstruction validates
  both paired and ordinary carrier rows with StaticTestability::for_import
  before publication. The crate-private imported interning path is still
  dependent on that admission gate; do not expose it to callers.
- Confirmed no remaining reference to deleted has_applied_subject_evidence.

## Verification receipts

- Core r0 filter: 3 pass, 0 fail.
- Core runtime_type_: 4 pass, 0 fail.
- Core relation: 6 pass, 0 fail.
- Core membership rerun: 18 pass, 0 fail.
- Compiler artifact opcode manifest: 1 pass, 0 fail.
- Semantic static_definition_bodies: 21 pass, 0 fail.
- Semantic checked_static_body_product: 3 pass, 0 fail.
- Semantic incremental::db: 14 pass, 0 fail.
- Initial and repeated index hash:
  af1a24fd2505b005dff30f78f1fc156f19e3f0e65106195ab9dddf3afc4cb4ee
  (17 pre-existing staged entries). No commits.
- Full semantic lib, type metadata, portable static integration and
  workspace all-targets check launched in a serial regression sweep.
  Only completed receipts qualify as evidence.

## Unresolved contracts

1. The inherited TypeNode::ExactCase metadata extension has no schema
   gate or header version increment. Type metadata is still V21; this
   is independent of semantic-world V39 and executable V24/ABI V14.
   Current validator checks topological order, but exact-case owner and
   variant authority, format compatibility, and round-trip coverage
   must be established before certifying portable reification. Decide
   whether to ratify a V22 metadata extension with corresponding
   compatibility and negative tests or amend the representation.
   This continuation does not authorize a format change.
2. T16: the normative type.intersection registry defines a greatest
   lower bound, including irreducible intersections. The live TypeData
   graph has Union but no general intersection node or canonical
   intersection constructor. Existing route slot meet keeps a list
   of atoms precisely because intersection is absent. A conservative
   comparable-type reduction alone would not implement the full
   required operator, and a runtime-only overlay would duplicate
   semantic authority. Require a plan amendment for canonical
   representation, normalization, relation, reification and both wire
   layers before implementing general intersection. Existing proposed
   V25/ABI V15 executable opcode decision remains distinct.
3. The R08 representation matrix and R11/R12 static/runtime alignment
   and budget tests are not complete. A recipe instantiation test for
   ExactCase is not evidence of variant membership or TestOf admission.
   No concrete generic target admission expansion was authorized.

## Next work

Finish regression sweep; classify failures without altering expectations.
Add source-denied runtime generic structural/exact-case fixture and full
representation/alignment matrix, then implement unblocked T16 operations
through canonical checked callable identities. Do not certify fresh Universe
or substantial guest packages until contract decisions and G3 are resolved.

## Completed serial regression sweep

- Semantic lib: 708 pass, 1 fail. `canonical_image::tests::required_query_profile_roots_are_canonical_immutable_leaves` reports a declaration-contract fingerprint mismatch for `LabeledPackView.Entry(_,_,_).rest`: 362a2258b4dc5ea0a327ecba413d9cb0 vs fb23ed22ebaea7ddad68552215c7bc40. Origin not established; do not classify as baseline without reproduction.
- Type metadata: 41 pass, 0 fail.
- Portable static: 6 pass, 0 fail, using the existing cached universe (not fresh-universe evidence).
- Workspace all-target check initially failed on the non-exhaustive LSP completion traversal. Added TypeTest binding collection and QualifiedProduct shape recursion. Workspace retry is blocked earlier by 15 E0599 errors in generated native surface bindings (11 BoundedStorage, 4 FrozenStorage); collection/native-meta work is outside this slice. LSP correction remains awaiting successful compilation after that blocker is resolved.
- `git diff --check` passed; 17 pre-existing staged entries retain the recorded index hash. No commit made.
- Logs: `/tmp/telos-c1-{semantic-lib,type-meta,portable-static,workspace-check,workspace-check-rerun}-20261202.log`.
- G3/G4 remain open; T16–T18 not certified.
