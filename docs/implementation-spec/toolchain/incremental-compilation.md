# Incremental Compilation Implementation Specification

**Status:** Proposed implementation specification
**Product contract:** [`docs/specs/toolchain/incremental-compilation.md`](../../specs/toolchain/incremental-compilation.md)

This document separates cross-invocation package artifact reuse, retained
workspace-session incrementality, and previous-generation artifact-seeded
compiler reuse.

## Live implementation

The current `telos-core/src/incremental/` engine provides package-local build
generations. It locks the package state directory, hashes sources and
dependencies, computes a generation key, validates the prior artifact,
offers an eligible prior generation to the compiler, stages and validates a
candidate, publishes content-addressed objects and a manifest, then atomically
updates the current pointer and output projection.

`GenerationManifest` schema V2 can reference a separate incremental query
evidence graph. `telos-semantic/src/incremental/` defines portable stable
query keys, evidence graphs, producer identity, family eligibility, and
incremental revision revalidation. Package and Universe compiler paths
capture or consume this evidence. Invalid or unavailable evidence falls back
to recomputation.

This is meaningful previous-generation reuse from package-local `.telos`
state. It does not provide the Archon global `PackageBuildKeyV1` cache. The
live CLI also does not establish a long-lived daemon/workspace session across
source edits. Those are separate implementation slices.

## Package-local generation path

The current owner is `telos-core/src/incremental/engine.rs`, with persistent
layout and locking in `state.rs`, deterministic metadata in `manifest.rs`,
and the package compiler integration in `telos-core/src/toolchain/execute.rs`.
Treat the live functions/types as authoritative for mechanical API details;
the lifecycle contract remains:

```text
lock package state
load prior manifest/artifact/evidence
scan source and compute identities
reuse if exact generation is current
otherwise compile cold or offer a compatible warm start
validate candidate
publish immutable objects and generation manifest
atomically switch current pointer
refresh output projection
```

The source stat index is only a hashing accelerator. Content digests and
validated artifact/evidence authority decide freshness.

## Persistent evidence boundary

Incremental query evidence is advisory. It records stable query identity,
input/product fingerprints, dependency edges, and producer identity; it is not
a second semantic database. The `.telosc` remains the portable compiler
authority. State directory records are disposable reconstruction aids.

Reuse requires an audited query-family policy and valid dependency evidence.
Unsupported families are recomputed. Decode, schema, producer, or budget
failure discards the evidence and continues with a safe cold or less-incremental
path. No advisory graph may strengthen formal semantic proofs.

Module retirement, source deletion, rename/move, changed dependencies, and
producer-family changes must invalidate or retire all affected products.
Published snapshots and diagnostics must match a cold analysis.

## Retained workspace-session path

A future `SemanticWorkspaceSession`/`ProgramCompilationSession` owns live
mutable session state for repeated edits without process restart. It needs a
workspace key, explicit mutation/invalidation APIs, stable module identity,
and observable recomputation metrics. It must not share mutable session state
through the global package artifact cache.

The CLI's current package-local warm start must not be reported as a retained
workspace session unless a session object actually survives across the edits
being measured. Any future LSP or daemon integration must consume canonical
semantic products rather than reconstructing its own cache.

## Artifact-seeded generation path

The current implementation already has a previous-generation path: it offers
the prior `.telosc` plus optional query evidence to compiler construction.
The compiler may reuse only products that its stable identities, fingerprints,
producer compatibility, and family policy validate. It must not treat an
artifact-open event alone as a reuse hit.

Keep executable lowering and container encoding independently invalidatable
from semantic analysis. A producer change causes the invalidation defined by
its family. The built artifact and diagnostics must preserve cold-build
parity.

## Verification contracts

The active spec requires targeted evidence for:

- identical warm and cold artifact bytes where deterministic output is
  specified;
- equal semantic snapshots, diagnostics, metadata, query products, and
  runtime behavior;
- source edits, additions, deletions, renames, and moves;
- dependency artifact/interface changes;
- each producer family invalidation;
- missing, malformed, stale, or corrupted manifests, objects, and graphs;
- interrupted publication preserving the prior current generation;
- forced-cold builds and output projection repair.

No broad test result is implied by this implementation-spec update. See the
current baseline for the evidence boundary and remaining integration work.
