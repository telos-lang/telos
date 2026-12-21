# G4 / W2 — V61 checked Tuple.at semantic evidence

## Disposition

Partial G4, focused-tested. Semantic-world V61 retains checked ordinary
integer lookup candidates. No native invocation/result authority is published,
no executable schema is changed, and the public at(Int) result remains broad.

## Implemented

- Added owner-local CallableTupleAtV1 rows and a V61-gated wire family, with
  legacy decoding defaulting to no rows. V60 fixture encoder rejects nonempty
  V61 rows. Scoped V3 semantic export rejects loss of this evidence.
- Retained exact and dependent key terms, key origin, selected callable,
  declaration revision, receiver and operand expression identities, concrete
  lookup facts or symbolic At projection, and exact Option application.
  Runtime/unavailable keys remain explicitly non-precise.
- Registered all new type roots; included observations in semantic product
  fingerprints using portable type identity and owner-local expression
  coordinates. Absence preserves the previous hash stream.
- Relocated rows are candidates, not source or executable certificates.
  Wire validation checks sorted owner-local references, expression readiness
  and causality, receiver/key types, selected arm, exact key term/provenance,
  local constant evidence, Option result and symbolic projection shape.
  Semantic import additionally compares declaration revisions when the
  admitted signature exists and rejects contradictory intrinsic lookup replay.
  Replay has a shared bounded step budget. Unknown declaration-backed
  inhabitance is not converted into proof. Full prefix authentication
  (including external static constants and nominal inhabitance), exact literal
  provenance from executable evidence and allocation qualification remain open.
- Scoped source publication to callable-owned, checked Int operands without
  contextual realization or solver dependencies. Clear observations on
  sequence rejection.

## Verification

All final focused tests passed:
- v61_tuple_at_semantic_candidates_round_trip_and_reject_mutations (1):
  eight rows rehydrated without source, two symbolic cases, exact negative
  and arbitrary-precision keys, module constant, runtime key, ten malformed
  wire mutations and a shape-valid wrong result rejected by semantic replay.
- v60_callable_tuple_construction_rows_round_trip_and_reject_mutations (1).
- v58_v59_world_import_upgrades_mandatory_tuple_types (1): initial fixture
  failure caused by relabeling V61 bytes as V59; fixed to encode V60 first.
- stable_tuple_g4_ semantic integration filter (4): includes changed
  observation dependency fingerprint and unrelated-body reuse.
- stable_tuple_g4_legacy_public_at_checked_execution (1): passed after
  automatic Universe artifact refresh. This tests existing broad wrapper,
  not the pending precise native result ABI.
- Tracked source git diff --check passed.

Adjacent artifact round_trip_test: 23 passed / 2 failed. Remaining tests:
legacy_world_decodes_class_instantiation_as_unavailable_not_concrete
(V17 fixture rewrites a modern payload, decode item-budget failure);
type_form_identity_operations_require_v41_and_round_trip
(asserts current writer emits V41, actual V61). These assumptions are older
than the current schema migration; no isolated pre-change rerun was performed.
No full release or allocation/performance certification is implied.

## Next steps

Authenticate the exact executable/native at arm and result recipe, including
checked key provenance, receiver binding and declaration/member revision
dependencies across the artifact prefix. Integrate semantic lowering and
runtime recipe relocation/instantiation, then gate precise ordinary-call
publication on that authority. General static expressions, union aggregation,
generic result constraints, and the remaining Tuple public API remain open.
Do not use RelocatedCandidate alone as an execution certificate.

Existing dirty and staged work preserved; no staging or commit performed.
Universe artifact refresh modified the already-dirty artifacts/universe.telosc.
