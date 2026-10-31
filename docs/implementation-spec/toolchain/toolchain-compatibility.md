# Toolchain Compatibility Implementation Specification

**Status:** Proposed

**Product contract:** [`docs/specs/toolchain/toolchain-compatibility.md`](../../specs/toolchain/toolchain-compatibility.md)

**Current-source delta:** `telos-toolchain-info::compatibility_digest` hashes header fields and ABI constants. It includes `PORTABLE_BYTECODE_ABI_V1`, while `ExecutableCompatibilityV1::current` emits V2, and it omits the executable record's `native_executable_abi_digest` and `compilation_profile`. The current generation-manifest validator therefore does not yet implement the product compatibility vector below.

This document defines concrete identities for exact toolchain generations and durable Telos artifact compatibility.

---

## Identity separation

The implementation requires three distinct types.

```rust
pub struct ToolchainVersion(/* validated semantic-version-like representation */);

pub struct ToolchainGenerationDigest(pub [u8; 32]);

pub struct ToolchainCompatibilityDigest(pub [u8; 32]);
```

The version is user-facing.

The generation digest identifies exact installed toolchain contents.

The compatibility digest identifies a versioned compatibility vector.

---

## Compatibility identity V1

Conceptual structure:

```rust
pub struct ToolchainCompatibilityIdentityV1 {
    pub schema: u32,

    pub container_schema: u32,
    pub minimum_reader_schema: u32,

    pub semantic_model_version: u32,
    pub stable_identity_schema: u32,
    pub module_semantic_abi: u32,
    pub semantic_artifact_abi: u32,
    pub query_fingerprint_abi: u32,

    pub native_surface_schema_version: u32,
    pub native_catalog_fingerprint: [u8; 16],
    pub type_metadata_schema_version: u32,

    pub executable: ExecutableCompatibilityIdentityV1,
}
```

`ExecutableCompatibilityIdentityV1` projects the canonical
`telos_compiler_artifact::executable::ExecutableCompatibilityV1` record:

```rust
pub struct ExecutableCompatibilityIdentityV1 {
    pub executable_schema: u32,
    pub portable_bytecode_abi: u32,
    pub emitter_abi: u32,
    pub native_runtime_abi: u32,
    pub native_executable_abi_digest: [u8; 32],
    pub compilation_profile: CompilationProfileV1,
    pub vm_operand_frame_abi: u32,
}
```

Read these values from validated executable authority or derive the canonical
record through its owning artifact API. Do not invent a parallel ABI or
substitute the container header's fields.

---

## Source of truth

The identity is derived from compiler constants and validated Universe/artifact authority.

Current artifact header fields are defined in:

```text
telos-compiler-artifact/src/header.rs
```

including:

```text
TELOSC_CONTAINER_SCHEMA_V2
TELOSC_MIN_READER_SCHEMA_V2
STABLE_IDENTITY_SCHEMA_V1
MODULE_SEMANTIC_ABI_*
SEMANTIC_ARTIFACT_ABI_*
QUERY_FINGERPRINT_ABI_CURRENT
```

and `TeloscHeaderV2` carries:

```text
semantic_model_version
native_surface_schema_version
native_catalog_fingerprint
type_metadata_schema_version
```

The implementation should provide one canonical constructor such as:

```rust
pub fn derive_toolchain_compatibility(
    compiler: &CompilerCompatibilityAuthority,
    universe: &ValidatedUniverseArtifact,
) -> Result<ToolchainCompatibilityIdentityV1, ToolchainCompatibilityError>;
```

Do not allow arbitrary callers to assemble a supposedly authoritative identity from unverified integers.

---

## Canonical encoding

V1 encoding should be explicit binary data.

Example conceptual byte sequence:

```text
"ARCHON-TCOMP\0"
u32 schema
u32 container_schema
u32 minimum_reader_schema
u32 semantic_model_version
u32 stable_identity_schema
u32 module_semantic_abi
u32 semantic_artifact_abi
u32 query_fingerprint_abi
u32 native_surface_schema_version
[16] native_catalog_fingerprint
u32 type_metadata_schema_version
u32 executable_schema
u32 portable_bytecode_abi
u32 emitter_abi
u32 native_runtime_abi
[32] native_executable_abi_digest
u32 compilation_profile
u32 vm_operand_frame_abi
```

Integer encoding:

```text
little-endian u32
```

The compatibility digest uses BLAKE3 with a versioned domain tag and the
canonical V1 field order above. Keep the full vector in the generation
manifest so a mismatch can be explained without reverse-decoding a digest.

Do not reuse `DefaultHasher`.

---

## Compatibility equality

Two compatibility identities are equal only if every V1 field is equal.

A compatibility digest match may be treated as equality only after:

- digest algorithm/schema are known;
- bytes were derived canonically;
- collision handling follows normal cryptographic-digest assumptions.

Where full vectors are available, diagnostics should retain them for mismatch explanation.

---

## Generation identity V1

Exact generation identity should bind concrete components.

Conceptually:

```rust
pub struct ToolchainGenerationIdentityV1 {
    pub schema: u32,
    pub version: ToolchainVersion,
    pub host: HostTriple,

    pub archon_digest: ContentDigest,
    pub telos_digest: ContentDigest,
    pub universe_artifact_digest: ArtifactDigest,

    pub compatibility_digest: ToolchainCompatibilityDigest,
}
```

Canonical encoding must include version length/data and canonical host string.

Digest:

```text
ToolchainGenerationDigest = digest(canonical generation identity)
```

The generated manifest's own non-semantic formatting does not need to enter generation identity if all authoritative fields already do. If manifest bytes contain additional authority, normalize or include the appropriate semantic manifest digest rather than making whitespace part of generation identity accidentally.

---

## Dirty/source provenance

Source revision and dirty-source fingerprint are provenance, not necessarily compatibility.

They may be recorded in the manifest and publication receipt.

If they affect exact component bytes, the component/generation digests already change.

Do not put Git repository paths into generation identity.

---

## BuildKey relationship

Future `PackageBuildKeyV1` should include:

```text
ToolchainGenerationDigest
Universe ArtifactDigest
```

not only `ToolchainCompatibilityDigest`.

Why both generation and Universe?

- generation digest proves the exact compiler/toolchain generation;
- Universe digest is a first-class semantic input worth retaining explicitly for diagnostics, key decomposition, and future toolchain layouts.

The generation identity already binds the Universe, so the second field is redundant cryptographically but valuable semantically. The BuildKey spec may preserve both with a documented rationale.

---

## Artifact import relationship

A current toolchain may import an artifact built by a different generation if Telos validates it as compatible.

Therefore:

```text
generation mismatch != automatic artifact incompatibility
```

but:

```text
generation mismatch => no ordinary exact BuildKey cache hit
```

This distinction is critical.

---

## Manifest verification

Toolchain load:

```text
parse manifest
    ↓
validate schema
    ↓
resolve component paths under generation root
    ↓
hash components
    ↓
parse/validate Universe
    ↓
derive compatibility identity
    ↓
derive generation identity
    ↓
compare recorded digests
    ↓
ValidatedInstalledToolchain
```

Do not trust recorded generation/compatibility digests before recomputation.

`telos-toolchain-info` currently implements a generation-manifest validator,
but its compatibility projection must be updated to the fields above. The
existing manifest schema is V1; changing the compatibility projection
requires a compatibility schema/version transition and a clear rejection or
republishing path for manifests created with the older projection. The
manifest helper also needs to be integrated into Archon's selected-toolchain
loader before a published directory becomes selected authority.

An implementation may later cache verification evidence with robust file identity, but initial correctness should perform direct validation.

---

## Path confinement

Manifest component paths are relative to the generation root.

Reject:

```text
absolute paths
.. traversal escaping root
empty required paths
```

Symlink policy should be deliberate. For initial user-local toolchains, the safest rule is to reject component resolution escaping the generation root.

---

## Mismatch diagnostics

Compatibility comparison should return structured differences:

```rust
pub struct CompatibilityDifference {
    pub dimension: CompatibilityDimension,
    pub expected: CompatibilityValue,
    pub observed: CompatibilityValue,
}
```

Possible dimensions:

```text
ContainerSchema
MinimumReaderSchema
SemanticModel
StableIdentitySchema
ModuleSemanticAbi
SemanticArtifactAbi
QueryFingerprintAbi
NativeSurfaceSchema
NativeCatalogFingerprint
TypeMetadataSchema
ExecutableAbi
```

Human diagnostics can then say exactly what failed.

---

## Tests

Required:

### Canonical determinism

Same identity -> same bytes/digest across processes.

### Field sensitivity

Changing every field independently changes compatibility digest.

### Generation sensitivity

Changing Archon/Telos/Universe component digest changes generation digest.

### Path independence

Moving the installed generation directory does not change either identity.

### Manifest formatting independence

If manifest semantic authority is unchanged, harmless TOML/JSON formatting changes do not change generation identity.

### Universe mismatch

Manifest's recorded Universe digest differs from actual bytes -> load fails.

### Compatibility claim mismatch

Recorded compatibility digest differs from derived identity -> load fails.

### Native fingerprint width

Preserve exact `[u8; 16]` native catalog fingerprint semantics from `TeloscHeaderV2`.

### Cross-generation compatible artifact

Prove that generation identity mismatch does not bypass or replace Telos's actual artifact compatibility validator.

---

## Current-tree anchors

Read first:

```text
telos-compiler-artifact/src/header.rs
telos-core/src/modules/telosc_staging.rs
telos-core/src/modules/canonical_artifact.rs
archon/src/toolchain.rs
```

The implementation should reuse existing artifact/version constants rather than copy numeric literals into Archon.
