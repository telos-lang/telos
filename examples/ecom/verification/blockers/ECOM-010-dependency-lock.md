# ECOM-010 — Dependency lock does not describe current manifest

- Priority: P0
- Status: Source-confirmed
- Owner area: Package / Archon
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

Archon.toml declares testkit, measure and hypothesis path dependencies, while generated Archon.lock currently contains only testkit. This is a visible mismatch, not evidence of a specific Archon error.
Evidence: `examples/ecom/Archon.toml`, `examples/ecom/Archon.lock`.
Affected: reproducible package resolution, artifact parity and negative-test consumers.

## Minimal probe or reproduction target

```text
Compare [dependencies] with the generated [[package]] entries.
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Regenerate through Archon with the matched toolchain after authorization; record all resolved dependencies and digests. Do not hand-edit generated digests. Confirm reproducible resolution for source-backed and artifact-backed consumers.
