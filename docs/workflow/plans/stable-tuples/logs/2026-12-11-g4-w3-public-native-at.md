# G4 / W3 — public native Tuple.at and broad result ABI

## Disposition

Retained public native migration. Focused source-backed and explicit
artifact-loaded broad-result execution passes. G4 is open: exact/dependent
call-site result publication, executable evidence, open/union receivers,
dynamic/family routes, source-denied qualification and full performance
certification are outstanding.

## Implementation

- Universe tuple.telos now declares native at(_ i: Int) ->
  Option<Tuple<***Es>::Element>. Generated native surface has 565 rows.
  Host ABI is erased Object -> Object, shape entry; the source declaration
  remains the typed semantic contract.
- impls.rs: exact canonical Tuple at anchor must pass tuple_callable_contract
  in addition to existing erased ABI checks. The prior non-enum admission
  recovery allows this source signature to survive. Registry regression
  verifies exact native ID, implementation, source provenance, dispatch and
  return signature. Bodyless native uses NotApplicable return validation
  rather than an asserted source-body proof.
- primitive/tuple.rs: public tuple_at_shape requires exact registered primary
  native method provenance and the actual selected method metadata. It
  consumes a reified declared Option<Element> payload/result recipe from
  the active native environment. The existing strict integer kernel reads
  once; no returned-value-based type inference. The recipe helper validates
  canonical applied Option, equivalent payload, and defensive membership
  before constructing the hit/miss. It now retains the actual validated
  result application rather than rebuilding it through a reverse class alias.
- vm/send.rs: selected canonical native at requires runtime owner environment
  acquisition. Existing projected caller bindings and specialization machinery
  remain authoritative; no selector-only bypass of checked argument authority.
- typing/identity.rs: canonical overlay special Never, Any, Unit project to
  their corresponding metadata nodes. Other names remain opaque. Added
  symmetric cross-pool identity, union bottom and intersection top tests.
- data_e2e.rs: heterogeneous hit/miss, enormous negative key, Unit miss and
  widened receiver broad carrier identity. Explicit Option::None control
  constructor retains ExactCase; compare its enclosing application to the
  actual native applied result. The initial contextual None fixture failed
  underconstrained inference; explicit type arguments repaired the fixture.

## Qualification

15 distinct focused passing tests:
- semantic tuple_callable_registry: 2/2; stable_tuple_g4_: 4/4.
- core stable_tuple_g4_ integration: 2/2 (original Int-only execution and
  heterogeneous carrier identity). Extended widened receiver test passed.
- core stable_tuple_g4_ lib: 3/3 (strict integer and exact Option/recipe).
- core canonical_special_identity_crosses_metadata_and_overlay: 1/1.
- core tuple_at_ lib: 2/2 (ordinary/scoped projection recipes).
- semantic V61 tuple-at portable candidate round trip/mutation test: 1/1.
- Explicit full artifact load, package compile, artifact VM and broad
  native execution passed using TELOS_TEST_G4_ARTIFACT; repeated test,
  not counted again. Source bootstrap permitted for that probe.
- git diff --check passed. All initiated test processes completed.

## Source-denied blocker

TELOS_DENY_SOURCE_BOOTSTRAP=1 still fails before lookup. First default inline
harness, then explicit loaded artifact inline and package harnesses fail.
Backtrace for explicit package path locates source acquisition:
project_runtime_intrinsics -> RuntimeIntrinsicRegistry::canonical ->
build_canonical -> canonical_universe_semantic_baseline ->
bootstrap_universe_declarations -> UniverseSourceProvider::source_text.
Existing verified registry source/catalog receipt is stale after the native
catalog change (old catalog fingerprint 23,205,...; current 103,10,...);
live source-denied provider cannot supply source digest for the verified
projection. This is not proof of a Tuple native result failure. No receipt
was forged, no source denial disabled for a passing source-denied claim.
Resolve with explicit authenticated snapshot/prefix registry authority
across lowering, executable validation/materialization and execution, or
a separately requalified exact source/catalog receipt with valid artifact
source identity. Do not simply accept arbitrary imported native IDs or
global cross-artifact identity assumptions. No isolated previous baseline
source-denied run was performed in this tranche.

## Next implementation

- Recover source-denied artifact execution; verify registry authority under
  current catalog and exact typed-arm identities.
- Qualify generic/open/union and dynamic/first-class paths; retain widened
  semantic receiver on exact checked paths.
- Integrate V61 exact/dependent candidate with executable site/key/receiver
  proof, exact native arm and checked result recipes; only then publish
  precise Option<At<I>> during ordinary call checking. No broad-return
  overwrite after publication. V61 relocated candidate alone is not proof.
- Extend remaining Tuple public lookup/projection APIs per G4 plan.

Logs: /tmp/telos-g4-w3-native-qual.log,
 /tmp/telos-g4-w3-native-broad4.log,
 /tmp/telos-g4-w3-native-widened.log,
 /tmp/telos-g4-w3-native-final-qual.log,
 /tmp/telos-g4-w3-native-source-denied-backtrace.log,
 /tmp/telos-g4-w3-native-artifact-package.log.
Existing worktree edits/staging preserved. Universe artifact refreshed;
no commit, staging, reset, or cleanup.
