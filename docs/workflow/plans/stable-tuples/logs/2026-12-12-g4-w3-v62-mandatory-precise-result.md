# G4 / W3 — V62 mandatory precise result, V40 executable completeness

Status: **partial G4; first heterogeneous literal-tail result operational**.
The previous broad-equivalent V40 profile is retained. This tranche does
not generalize precise lookup publication to arbitrary expressions.

## Authority

- The checker admits the initial mandatory profile only for a primary,
  nongeneric, ordinary class-side callable with one immutable annotated
  positional parameter and a direct tail `t.at(nonnegative-i64-literal)`.
  Receiver types are closed scalar Tuples or Unit; key and receiver
  observations must agree with the checked source and current binding.
  The final gate requires the exact native declaration and required
  shape/ABI-erased catalog row. Broad-equivalent results need no obligation.
- Semantic schema V62 adds result tag 4, RequiredResolved, retaining payload,
  result, presence and slot. The narrowed expression and obligation are
  published together. Import, export and fingerprint preserve the
  distinction. V61 cannot carry tag 4; nonmandatory candidate rows retain
  their previous representation.
- Prefix admission verifies the mandatory profile, native declaration
  revision, checked operands and shared lookup replay. An independent
  restricted-profile check rejects erased observations when the canonical
  precise expression type still disagrees with the broad payload.
- Lowering requires the matching V40 descriptor for each mandatory site.
  Compiler emission rejects missing/wrong attachments and validates the
  direct four-instruction tail body after fusion. Direct source lowering
  uses explicit project identity context, not ambient artifact scope.
- Portable validation independently builds a mandatory owner/ordinal
  census, including when there are zero V40 descriptors or the image has
  an older executable schema. Actual installation provenance must agree
  with the certified callable, not merely the prototype label.
- Descriptor-bearing VM sends require a direct canonical native binding
  in the captured world; there is no ordinary route/rest/DNU/attributed
  replacement fallback. The existing defensive checked-result kernel
  independently validates receiver membership, integer key, lookup,
  presence, payload and Option result carrier.

## Fixtures and qualification

- `stable_tuple_g4_mandatory_precise_result_source_execution`: exact
  Option<Int>, Option<Never> and widened Option<String> carrier inspection.
- `stable_tuple_g4_mandatory_precise_result_survives_portable_package`:
  two mandatory rows and descriptors; source removed; exact runtime
  carriers, not merely printed values. Reject removal of one/all sites,
  executable downgrade, semantic schema relabel, semantic marker erasure,
  entire observation erasure and swapped method-body installations.
  Semantic mutations rebuild provenance digests to reach actual validation.
- `/tmp/telos-g4-v62-final.log`: 8/8 source-denied G4 core tests passed,
  including previous broad, open and bound-route regressions. This run
  preceded the final additional source native-catalog gate.
- `/tmp/telos-g4-v62-semantic.log`: 6/6 focused semantic tests passed,
  including the final source native-catalog gate.
- `/tmp/telos-g4-v62-roundtrip.log`: 1/1 candidate round-trip test
  passed with V62 current encoding, V61-compatible candidate decoding,
  legacy downgrade and hostile-row rejection.
- `/tmp/telos-g4-v62-final-native-gate.log`: both precise-result core
  fixtures passed again after the final source native-catalog gate.
- `/tmp/telos-g4-v62-codec.log`: 55/55 executable codec tests passed.
- Total: 70 distinct passing focused/adjacent tests (8 + 6 + 1 + 55);
  the final two-fixture rerun overlaps the eight-test core suite.
- Initial qualification failures (source identity-context panic and
  semantic-erasure fixture stale digest) were corrected; both fixtures
  passed in the 8/8 rerun.

## Remaining

General producer/control-flow authentication, arbitrary expression and
instance/module callable sites, signed/constant/dependent keys, open/union
receivers, general non-scalar types, and the remaining G4 public APIs are
not qualified for mandatory result publication. The independent semantic
obligation check is limited to the initial profile; it is not a proof of
arbitrary coherently forged semantic source. Runtime adversarial dispatch
mutation and full allocation/performance, GC stress, release and full
workspace qualification remain open. No staged or unrelated changes were
reverted, cleaned, committed, or pushed.
