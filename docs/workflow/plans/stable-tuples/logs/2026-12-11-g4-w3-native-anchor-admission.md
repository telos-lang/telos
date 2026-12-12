# G4 / W3 — non-enum inherent native anchor admission recovery

## Disposition

A concrete producer defect from the previous native migration has been
corrected and tested with a private canonical Universe provider. The
actual Tuple.at native migration is not reinstated in this tranche.
The public source wrapper and 564-row native catalog are preserved.

## Root cause and correction

In `telos-semantic/src/impls.rs`, the non-enum bodyless-member branch
rejected a matching ABI-erased `native_anchor_record` before forming
its source signature, unlike the enum-root branch. That explains a
missing-signature path, rather than a detached VM metadata binding.

The new `InherentBodylessMemberPolicy` distinguishes source signature,
catalog-owned native, and unsupported declarations. Source-owned ABI-erased
anchors reach existing covering-impl signature formation and
`abi_erased_native_anchor_error` checks. Untyped exact catalog anchors,
catalog-owned natives and existing classless facades retain their
authority paths; unregistered and unsupported bodyless members remain
rejected. No runtime fallback or relaxed ABI check is added.

## Regression coverage

`telos-semantic/tests/semantic/integration/canonical_image.rs`:
`inherent_abi_erased_native_anchor_survives_canonical_publication` moves
the existing MethodFamily.methodFor native from its primary class to an
inherent impl in a private source provider. It verifies exact selected
native ID, source provenance, implementation kind, absence of a source
body, declaration-contract fingerprint parity, and exported metadata
with declared parameter/result and generic signature. This verifies the
non-enum admission correction through actual canonical publication and
runtime metadata export without changing the production catalog. It does
not establish Tuple-specific covering-pack reification, artifact-loaded
native activation, or full dependency-prefix authentication.

Added direct policy matrix unit regression
`inherent_native_anchor_reaches_source_signature_validation`.

## Confirmed qualification

- Ordinary/scoped Tuple At/Element runtime recipes: 2/2.
- Restored public Tuple.at execution: 1/1.
- Private-provider inherent ABI-erased native canonical publication: 1/1.
- Existing stable_tuple_g4_ semantic tests: 4/4.
- Tuple callable registry: 2/2.
- Direct inherent native anchor admission policy: 1/1.
- Total: 11 distinct focused tests passed. All initiated test processes completed.
- Tracked diff --check passed. Previously interrupted test processes no
  longer existed; recovered by rerunning the two targets.

Raw logs: /tmp/telos-g4-w3-recovery.log,
 /tmp/telos-g4-w3-anchor-publication.log,
 /tmp/telos-g4-w3-admission-qual.log.

## Next

Reinstate the exact Tuple.at native declaration and catalog row in a
controlled qualification tranche. Assert canonical snapshot and metadata
record first, then installed primitive metadata, checked receiver-bound
environment, broad Option<Element> hit/miss and mixed/empty shapes.
Only after baseline execution works integrate the V61 exact-key evidence
with authenticated executable recipes. Do not infer the payload type from
the physical returned value, or use a relocated candidate alone as native
authority.

No staging, commit, reset, or cleanup. Existing dirty/staged work preserved.
Universe artifact remains modified from qualification. The initial
connection failure did not leave a working native migration to resume.
