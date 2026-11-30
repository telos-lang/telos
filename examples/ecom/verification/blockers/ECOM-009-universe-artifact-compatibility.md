# ECOM-009 — Pre-existing Universe artifact had native catalog fingerprint mismatch

- Priority: P0
- Status: Previously observed; retest required
- Owner area: Toolchain / artifact
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

Previous baseline build rejected the repository artifact; a separately built Universe matching the compiler permitted the nine-module baseline to compile. Current compiler commit and artifact have not been compared by execution.
Evidence: ecom README verification boundary; `telos-core/src/artifact/capture.rs` and `validate.rs` derive native anchor identities from catalog fingerprint plus ABI.
Affected: all compile, runtime and negative suites.

## Minimal probe or reproduction target

```text
archon check --toolchain /path/to/matched-toolchain --manifest-path examples/ecom/Archon.toml
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Build/select a mutually compatible compiler, Archon, and Universe artifact in isolation after authorization. Record commit, artifact fingerprint and commands; establish positive baseline before interpreting language failures. Do not overwrite shared artifacts or call a fingerprint mismatch a source defect.
