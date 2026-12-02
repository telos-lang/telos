# Example registry design

Status: proposed schema; no machine-readable registry or runner implemented.

Each example record should eventually contain:

```yaml
id: CAP05-pipeline-compatible
chapter: patterns/capabilities/typed-pipelines.md
source:
  path: examples/ecom/src/capability_workflow.telos
  selection: associatedTypesComposeAValidatedPricingPipeline
intent: runnable
status: unverified
spec:
  - docs/spec/lang/typing/associated-types.md
  - docs/spec/lang/typing/generic-constraints.md
checks:
  - check
  - test
receipt: null
blockers: []
```

The chapter path is prospective and intentionally not linked as a present file. A concrete receipt must record exact invocation, exit code, toolchain version/build, dependency and source identities, expected/observed outcome, timestamp and diagnostic details when relevant.

Allowed states: unverified, spec-level, design-sketch, check-only, verified, expected-rejection, blocked. Expected-rejection means the actual intended negative check has passed; it does not mean a source is merely intended to fail.

A change in source, relevant spec, compiler or dependency generation can invalidate evidence. Publication policy should require freshness for the selected release, not necessarily re-test every example on every editorial change.

## Initial source inventory

[examples.json](examples.json) records nine concrete source targets and their observed SHA-256 digests. Each referenced source and selection marker was checked for existence at registration. The working-tree digests identify inspected bytes; the recorded HEAD alone does not imply the sources were clean. All execution states remain unverified and receipts are null. No runner has been implemented.
