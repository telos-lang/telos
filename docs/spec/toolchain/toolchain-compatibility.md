# Toolchain Compatibility

**Status:** Proposed specification

This specification defines the distinction between human toolchain versions, exact toolchain generations, and compiler/artifact compatibility.

The governing rule is:

> **Version chooses a toolchain generation. Compatibility determines whether compiler artifacts and persistent compiler products may be interpreted together. Exact generation identity determines whether a cached build result was produced by the same compiler generation.**

These identities MUST NOT be conflated.

---

## Three identities

### Toolchain version

Human-facing selector:

```text
0.4.0
0.5.0-nightly.20261025.ra563731a
```

Versions are immutable after publication.

### Toolchain generation identity

An exact identity for installed compiler/toolchain contents.

It binds, at minimum:

```text
version
host target
Archon driver component
Telos component
Universe artifact
toolchain manifest
```

A generation digest SHOULD identify the concrete immutable installed generation.

### Toolchain compatibility identity

A normalized compiler/artifact compatibility vector.

It answers:

> Which durable Telos compiler/artifact contracts does this toolchain understand and produce?

Compatibility does not prove byte identity with another toolchain generation.

---

## Why compatibility is separate from version

Two toolchain versions may remain artifact-compatible:

```text
0.4.0
0.4.1
```

while containing bug fixes or performance changes.

Conversely, a development build may introduce an artifact ABI change even before a public version is assigned.

Therefore:

```text
version equality
```

is neither necessary nor sufficient as the complete artifact compatibility test.

---

## Compatibility dimensions

The initial compatibility identity is derived from versioned compiler/artifact contracts.

At minimum it includes:

```text
.telosc container schema produced
minimum supported reader relationship
semantic model version
stable identity schema
module semantic ABI
semantic artifact ABI
query fingerprint ABI
native surface schema version
native catalog fingerprint
type metadata schema version
portable executable/runtime ABI or schema
```

Current `.telosc` headers already carry:

```text
container_schema
minimum_reader_schema
semantic_model_version
stable_identity_schema
module_semantic_abi
semantic_artifact_abi
query_fingerprint_abi
native_surface_schema_version
native_catalog_fingerprint
type_metadata_schema_version
capabilities
```

For portable executable compatibility, the compatibility vector includes the
versioned executable compatibility record carried by the executable image:

```text
executable_schema
portable_bytecode_abi
emitter_abi
native_runtime_abi
native_executable_abi_digest
compilation_profile
vm_operand_frame_abi
```

This is executable-image authority, distinct from the container header's
compiler-image compatibility fields. A toolchain compatibility identity that
supports portable execution MUST derive and validate these values from the
executable schema rather than introducing a free-form duplicate ABI number.

Toolchain compatibility should be derived from actual compiler/Universe authority, not from a free-form administrator-authored string.

---

## Compatibility digest

A normalized compatibility vector SHOULD have a stable digest:

```text
ToolchainCompatibilityDigest
```

The digest is useful for:

- early cache partitioning;
- BuildKey construction;
- diagnostics;
- toolchain manifests;
- quick incompatibility detection.

The digest MUST be based on a versioned canonical encoding.

It MUST NOT use:

```text
Rust Debug output
DefaultHasher
memory addresses
hash-map iteration order
host paths
process-local IDs
```

---

## Generation digest

A separate:

```text
ToolchainGenerationDigest
```

binds the concrete toolchain generation.

It SHOULD incorporate authenticated component identities such as:

```text
toolchain manifest schema
exact version
host target
Archon component digest
Telos component digest
Universe artifact digest
compatibility digest
other required installed component digests
```

### TCOMP-I1 — build reuse uses exact generation identity

Whole-package build cache identity SHOULD include exact compiler/toolchain generation identity, not merely compatibility identity.

This avoids unsound reuse when:

```text
compiler version A
compiler version B
```

share the same durable artifact ABI but differ in compilation semantics, bug fixes, optimization, or emitted output.

Compatibility may permit importing an artifact. It does not imply that two compiler generations produce interchangeable cached build results.

---

## Universe authority

The Universe is part of an installed toolchain generation.

The toolchain manifest records its exact artifact digest.

Loading the toolchain MUST verify that the selected Universe bytes have the expected digest and are structurally valid.

The toolchain compatibility identity is derived/checked against the actual Universe/compiler contracts.

A manifest's claimed compatibility digest is an assertion to verify, not a substitute for validating the underlying artifact.

---

## Artifact compatibility

Telos remains the final authority for artifact compatibility.

Archon may use:

```text
ToolchainCompatibilityDigest
```

to avoid obviously invalid cache candidates, but a matching digest MUST NOT authorize skipping `.telosc` validation.

Artifact loading still validates:

```text
container schema
reader requirements
semantic model
stable identities
module ABI
semantic ABI
query ABI
native schema/fingerprint
metadata schema
required capabilities
section schemas
cross-section integrity
composition authority where applicable
```

---

## Capabilities

Artifact capabilities are not all toolchain compatibility fields.

For example, an artifact may or may not contain:

```text
portable executable
source maps
presentation data
runtime metadata
```

The toolchain must understand the capability semantics it consumes, but the mere absence of an optional capability does not necessarily make the whole artifact incompatible.

Compatibility rules therefore distinguish:

```text
schema/ABI compatibility
required capability compatibility
optional artifact capability presence
```

---

## Diagnostics

A compatibility failure SHOULD identify the exact mismatching dimension.

Poor:

```text
incompatible artifact
```

Required direction:

```text
error[toolchain.compatibility.query_abi]: artifact query fingerprint ABI is incompatible

  artifact: foo@1.2.0
  artifact ABI: 3
  toolchain ABI: 4

  help: rebuild `foo` with the selected toolchain or use a compatible toolchain
```

Where multiple dimensions mismatch, tooling may show a concise summary with an expandable/full list.

---

## Cache implications

Cache selection has two phases.

### Build-result identity

A package BuildKey binds the exact generation that produced the result.

### Artifact import compatibility

A candidate artifact is still checked against current toolchain/artifact compatibility rules.

This permits future optimization without weakening correctness.

For example, a future explicit artifact migration/reuse policy could determine that an older artifact is import-compatible even though its original BuildKey belongs to another toolchain generation.

That is a deliberate compatibility/import decision, not accidental build-cache aliasing.

---

## Toolchain manifest requirements

The installed toolchain manifest SHOULD record:

```text
compatibility schema version
compatibility digest
generation digest
Universe artifact digest
component digests
```

Load MUST verify the digest claims.

The human-readable compatibility vector may also be included for diagnostics and inspection.

---

## Schema evolution

A compatibility-identity schema itself must be versioned.

For example:

```text
compatibility_identity_schema = 1
```

Adding a new semantic dimension requires either:

- a backwards-compatible canonical extension explicitly defined by the schema; or
- a schema version bump.

Implementations MUST NOT silently reinterpret old digest bytes under a new field set.

---

## Relationship to package versions

Package version identity and toolchain compatibility are independent.

A registry release:

```text
slotmap@0.1.1
```

is immutable source authority.

It may be compiled under multiple toolchain generations:

```text
toolchain A -> artifact digest X
toolchain B -> artifact digest Y
```

provided its source semantics are supported.

This is why registry authority cannot be reduced to one `.telosc` file.

---

## Non-goals

This specification does not define:

- semantic version compatibility promises for the Telos language;
- remote release support windows;
- automated artifact migration;
- package source compatibility across language versions.

It defines the durable compiler/artifact identity layer required for correct local toolchain management and caching.
