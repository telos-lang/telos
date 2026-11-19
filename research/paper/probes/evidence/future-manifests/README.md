# Typed-interception future production manifests

These schema-3 manifests are **independently authored expectations**, not observations and not production evidence.

They exist before the corresponding Telos traces so that implementation work cannot redefine the expected Site/Arm/provenance relation after execution.

Current cases:

- `site-arm-pack-separation.json` — caller Site pack differs from the selected Arm pack while selector and fixed `G` agree.
- `transform-nonidentity-fa.json` — mapped caller arguments inhabit only the exposed domain; source preselection would fail.
- `mapped-provenance-collision.json` — equal exposed signatures retain distinct source derivation identities.
- `rest-exact-selectors.json` — one symbolic rest declaration must yield distinct exact selectors/call identities.
- `checked-boundary.json` — checked Site does not imply `Arm.Result <: Site.Result`; the final outer boundary decides accept/reject.
- `proceed-more-specific.json` — retained source Arm is broad while fresh target reselection is expected to choose a more-specific target arm.
- `generic-transformed-family.json` — one fixed generic environment grounds both source and exposed arms of the same transformed symbolic family; mapped-side re-inference is forbidden.
- `transformed-stack.json` — child Site equals the parent retained SourceArm exactly; child completion occurs before the parent produces its own mapped exposed result.

Validate an individual manifest with:

```bash
python3 research/paper/probes/evidence/validate_typed_interception_manifest.py \
  research/paper/probes/evidence/future-manifests/transform-nonidentity-fa.json
```

Validation establishes only schema and semantic self-consistency. A manifest gains production evidentiary value only when paired with a raw trace and a complete run record at a named revision.
