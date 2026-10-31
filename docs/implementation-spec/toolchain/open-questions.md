# Toolchain Decisions and Deferred Questions

**Status:** Decision register for the proposed toolchain specification

This register separates product choices already stated in proposed specs from
implementation details and genuinely deferred questions. Product contracts
remain **Proposed** until ratified; a listed decision is not an implementation
claim.

## Selected in the proposed product contracts

| Topic | Proposed contract | Owner |
|---|---|---|
| macOS storage convention | Use the same Unix-style user paths on supported macOS and Linux by default; honor XDG and Archon overrides. A package manager may choose another prefix while preserving lifecycle separation. | [`host-storage-and-installation.md`](../../specs/toolchain/host-storage-and-installation.md) |
| Project selector filename | Use `Archon.toolchain.toml`, separate from package publication metadata. | [`toolchain-selection-and-channels.md`](../../specs/toolchain/toolchain-selection-and-channels.md) |
| Version forms and dirty-source rules | Stable `MAJOR.MINOR.PATCH`; clean dev and nightly versions include UTC date and source revision; dirty local builds use a dev version with source-snapshot fingerprint; stable and nightly require clean trees. | [`toolchain-publication.md`](../../specs/toolchain/toolchain-publication.md) |
| Executable compatibility identity | Derive portable executable compatibility from the versioned executable compatibility record, including bytecode/emitter/runtime/native-anchor/profile/operand-frame dimensions. | [`toolchain-compatibility.md`](../../specs/toolchain/toolchain-compatibility.md) |
| BuildKey dependency granularity | Bind the exact dependency artifact digest and interface digest; do not substitute a package name or compatibility class. | [`builds-artifacts-and-caches.md`](../../specs/toolchain/builds-artifacts-and-caches.md) |
| Package publication policy | V1 rejects path dependencies in both normal and development dependency declarations. | [`package-publication.md`](../../specs/toolchain/package-publication.md) |
| Inspection protocol | Use `telos.artifact-inspection/v1` with a stable outer envelope and typed topic data. | [`artifact-inspection.md`](../../specs/toolchain/artifact-inspection.md) |
| Diagnostic protocol | Use `telos.diagnostic/v1` NDJSON for structured diagnostics. | [`diagnostics-and-output.md`](../../specs/toolchain/diagnostics-and-output.md) |

These choices close the product-level questions for planning, subject to
ratification. Their implementation and acceptance evidence remain open in the
plan and current-tree baseline.

## Deferred implementation choices

### Global cache index format

The product contract requires a portable BuildKey-to-artifact mapping,
transactional updates, and reconstructability. The physical format remains an
implementation choice:

```text
versioned database
sharded files
embedded key/value store
SQLite
```

Select it during implementation using measured concurrency, recovery, and
maintenance needs. It does not block the product contract.

### Workspace-session persistence

Do not serialize a mutable `SemanticDb` wholesale. The implementation may
retain a session in a process or daemon, but the restart boundary and stable
receipts needed by that service remain an implementation design question.
This does not change the separate package-local previous-generation contract.

### Query-product eligibility

Reuse remains family-specific. Before enabling a query family, record its
portable key, product fingerprint, dependency evidence, producer identity,
wire authority, and invalidation behavior. Unsupported families recompute.
The exact expansion of the allowlist follows proof and measurement; there is
no generic “reuse any matching fingerprint” path.

### Module source receipts

Current package-local manifests record per-module source fingerprints and the
incremental evidence graph is persisted beside `.telosc`. It remains open
whether future portable artifact-seeded workflows need an additional receipt
section inside `.telosc` or can continue using the external generation
manifest. Decide from ownership and compatibility needs, not convenience.

## Deferred remote transports

The initial architecture is local-first. These remain follow-on work and do
not block local implementation:

```text
remote toolchain distribution
remote package registry
remote/global build cache
cryptographic release signing
self-update
```

Every future transport must terminate in the same local immutable authority
formats and validation paths.
