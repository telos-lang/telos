# G1e — Canonical authority and qualification

Worktree: feat/const-data, HEAD c444b3e76. Preserve concurrent edits and
staged work. Scope: G1c reconciliation audit findings, not G2–G8.

## Implemented corrections

- Runtime overlay and its transactional interner enforce local topology,
  checked IDs, Unit normalization and literal overlay Never tail closure.
  Registry-aware checked Tuple formation verifies base references and
  kinds, normalizes base Never tails, and checks application result kinds.
  Recipe instantiation, descriptor projection, primitive tupleOf and
  executable closed Tuple recipe materialization use that boundary.
- Runtime membership refuses malformed ordered labels rather than filtering
  them into a different admissible shape; optional base Tuple slots rejected.
- Runtime metadata validation traverses reachable lambda bodies using real
  lexical binder contexts, validates Bound kinds/index and Free kinds,
  and does not use topological discovery order as the binder environment.
- Scoped metadata exporter interning now keys by node and actual kind;
  out-of-scope binders no longer default to Type.
- Direct static metadata importer validates once before resolving any type
  or value, not only in import_all.
- Portable type graph binder checking distinguishes lexical environments
  and proper result kinds for scoped Tuple prefixes and tails (including
  saturated/residual applications). Direct graph and world validation paths
  use this check. Full general application argument classifier validation
  remains the semantic formation responsibility.
- Closed executable labeled Tuple recipes validate topology before
  materialization. The subsequent V39 recipe extension below closes the
  executable image overlay portability seam.

## Initial verification

- Metadata schema compatibility: 31/31.
- Semantic stable_tuple: 13/13 (including direct forged graph and importer).
- Artifact type-store tests: 3/3; semantic world V56 focused round trip: 1/1.
- Runtime typing suite: 122/122 (includes six stable_tuple tests).
- Production differential adapter rerun through the above suites.
- Source-free metadata load/instantiation and executable portability were
  subsequently tested, as recorded below. No full package execution claim.
- No changes to public Tuple API, projection authority, G2 lane solver,
  source construction/effects or later optimization contracts.

## Executable recipe portability (V39)

- Added append-only OpenTuple type recipe tag 21, with independent Closed,
  Unconstrained and Typed child references for each lane. No new instruction;
  portable bytecode ABI remains 19. The image capture path selects V39
  only when the new recipe appears. V1–V38 reject this new form.
- Preserved ordered labels and both tail states across base-template and
  overlay projection, deterministic recipe-key construction, child ID
  remapping, item accounting, reference validation and checked VM
  materialization. Executable image validation rejects duplicate/reordered
  labels, closed OpenTuple, literal Special(Never) tail and dangling children.
  Older empty closed Tuple recipes normalize to Unit at materialization.
- ATTRIBUTES schema 1 is independent of executable image schema; its
  existing layout cannot silently acquire the V39 recipe. Explicitly reject
  OpenTuple there until a separately versioned attributes migration.

## Completed verification

| Suite | Passed |
| --- | ---: |
| Metadata schema compatibility | 31 |
| Semantic stable_tuple (after direct wire binder validation) | 13 |
| Artifact semantic type-store tests | 3 |
| V56 semantic-world focused round trip | 1 |
| Core typing tests before V39 | 122 |
| Executable image codec suite after V39 | 54 |
| Core stable_tuple after V39 | 8 |

226 distinct passing tests (six final core stable_tuple tests overlap the
122-test typing suite; repeated runs are not counted). The 4,181 production
oracle decisions are covered by the semantic and runtime stable_tuple tests.
The metadata source-free test exports a generic ordered open Tuple into
serialized bytes, discards the source store, validates and registers in a
fresh runtime context, substitutes Any/Never, checks exact shape identity
and rejects nonproper/dangling child refs without publishing a Tuple.
The executable source-free recipe test projects an open overlay, canonicalizes
recipe IDs, discards the original VM, materializes in a fresh VM, and checks
the preserved order and Typed(Any)/Unconstrained tail states.
The V39 codec test separately round-trips bytes and rejects six malformed
recipes plus a V38 downgrade. Final git diff --check passed.

## Remaining qualification / limits

G1e targeted implementation is focused-tested. This does not close the
entire G1 release gate: complete package capture/install/execute without
source, independently versioned ATTRIBUTES open-recipe support, all deep
static-application paths, GC stress, and full workspace/release qualification
are not established. Runtime metadata binder traversal validates reachable
lexical contexts; unreferenced scoped fragments are not treated as standalone
closed roots. General application classifier checking remains separate from
wire result-kind checking. Trusted raw interners remain for internal producers;
registry-aware checked formation is used at the migrated external boundaries.
Runtime-only nominal compatibility without metadata is retained. Allocation
and runtime cost of the new validation have not been performance-qualified.
Legacy Pack/public API, exact Symbol key authority, variadic solver, projection
and slicing are later gates. Earlier unrelated semantic lib-test and structural
Universe identity baseline blockers were not repaired here.

No commit, push, staging, or unrelated cleanup. Source changes remain in
the existing worktree.
