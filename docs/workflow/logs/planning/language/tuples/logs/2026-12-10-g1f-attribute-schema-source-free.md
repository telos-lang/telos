# G1f — ATTRIBUTES V2 and source-free qualification

Worktree: feat/const-data, HEAD c444b3e76. Continuing G1e; concurrent
changes and existing staged work preserved.

## Implemented

- ATTRIBUTES V2 admits the append-only OpenTuple recipe introduced by
  executable V39. It retains the independent pre-acquisition pool layout.
  V1 remains the emitted schema when no new recipe is present, and rejects
  any OpenTuple recipe on decode. Both ordinary encoding and project
  inventory encoding select the same schema. Existing unrelated unsupported
  products, including declared structural rest domains, remain rejected.
- All four canonical/package artifact directory publication sites now
  take their ATTRIBUTES schema from the encoded payload. Container admission
  checks agreement of the directory and payload schema. Existing
  unsupported-schema tests now use V3, not the newly supported V2.
- Shared validate_tuple_type_recipes validates both executable and attribute
  pools, including ordered fixed labels, uniqueness, checked child refs,
  independent remainder states, closed OpenTuple and literal Never tail
  rejection. Decode scratch uses the caller's allocation budget and sorts
  only scratch references, never the declared order. Core attribute
  admission uses the same validator instead of an independent prohibition.
- Added source-level static type application regression with generic
  Identity and Bottom, fixed positional/labeled entries, both typed tails,
  generic call, and Unit. Existing G1b normalization handles this case;
  no production checker change required.
- Added provider/consumer source-denied package chain for ordered open
  Tuple admission, widening, reordered labels, wrong tail, missing prefix,
  and bottom-tail Unit normalization. Provider source removed before consumer
  compilation; consumer source removed before fresh-VM installation.
- Added ATTRIBUTES V2 reflected data-component logical type regression:
  original VM projects open Tuple recipe, attribute root participates in
  deterministic ID remapping, bytes encoded/decoded, fresh VM relocates
  attribute reflection, fixed order and typed Any versus unconstrained
  remainder verified. This tests the attribute-specific relocation path,
  not just direct executable recipe materialization.

## Verification

| Command/filter | Result |
| --- | --- |
| cargo test -p telos-compiler-artifact --test attribute_section_test --test executable_image_codec_test -j 2 | 1 + 55 passed |
| cargo test -p telos-semantic --test semantic stable_tuple_static_application_normalizes -j 2 | 1 passed |
| cargo test -p telos-core --lib executable_attribute_section_validator_rejects_hostile_mutations -j 2 | 1 passed |
| TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc" cargo test -p telos-core --test core stable_tuple_ordered_membership_executes_from_source_denied -j 2 | 1 passed |
| cargo test -p telos-core --lib stable_tuple -j 2 | 9 passed |
| git diff --check | passed |

68 distinct passing tests in this batch; repeated runs excluded. The last
runtime suite includes 3,856 production runtime differential decisions.
The package chain reused the existing live-worktree Universe artifact
(read-only; no rebuild or replacement). Expected output:
true, true, false, false, false, true, true.

## Corrections and residual concerns

- Initial codec run exposed only an existing diagnostic substring
  expectation for declared-rest rejection. Kept the diagnostic contract
  while noting both ATTRIBUTES schemas; final codec suites pass.
- Initial normalization fixture used collapse<Int>(...) which parsed as
  unresolved type collapse in the current expression syntax. Changed to
  inferred generic call; no production semantic change or assertion weakening.
- Initial source-denied package fixture used exported top-level fn admit,
  keep, empty. Provider build passed; consumer import failed with Link
  MissingRoute selector "admit" before Tuple execution. Replaced with
  established exported Kernel class-side methods to isolate the targeted
  Tuple contract. This is not evidence that top-level-function artifact
  routing is correct; cause not independently classified against predecessor.
  Preserve this follow-up; do not claim that route is fixed.
- V2 reflected component probe exercises the real attribute projector and
  relocator, but is not a complete source-level attributed declaration
  package test.
- Source-free package qualification passes for the selected G1 contract;
  not a claim for future projections, slicing, rest capture or all fixture
  domains. Broader recursive normalization paths, GC stress and release
  qualification remain open. G1e residual raw trusted interning and general
  application classifier concerns remain recorded.
- No full workspace/release test, performance claims, commit, push, stage
  or unrelated cleanup.

## Next action

Proceed to G2a: exact shared Symbol encoding and checked computed-key
classification; follow with G2b contribution/lane solver. Keep G1 release
qualification separate from focused implementation status. Investigate
top-level function export routing as an independently scoped artifact issue
before the final cross-package qualification matrix.
