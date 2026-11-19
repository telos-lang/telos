# Typed-interception future multi-phase experiments

These files preregister **multi-step production experiments** that cannot be represented faithfully as one schema-3 invocation lifecycle. They are expectations only, not observations.

Current plans:

- `live-proceed-world.json` — retain an escaped Proceed in W0, publish compatible W1, observe fresh specialization, reject an incompatible world while retained, release the capability, then verify publication succeeds after release.
- `live-handler-override.json` — distinguish live semantic requirement resolution from a creation-time frozen handler body.
- `explicit-forward-authority.json` — verify that hidden-target creator authority is not usable by explicit `forward(to:)`; only explicit-target authority may authorize it.
- `artifact-roundtrip.json` — compile, serialize, load and invoke a proxy while preserving semantic surface/handler evidence without process-local identities.
- `structural-surface-selection.json` — prove initial proxy selection is bounded by structural promised surface `S`, not by hidden target extras.

Validate one plan with:

```bash
python3 research/paper/probes/evidence/validate_typed_interception_experiment_plan.py \
  research/paper/probes/evidence/future-experiments/live-proceed-world.json
```

Validation checks preregistration completeness only. Production promotion still requires raw artifacts and a complete run record at a named revision.
