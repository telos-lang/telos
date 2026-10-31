# Current Tree Baseline — Toolchain Program

**Status:** Source-audited baseline; verification not performed for this update
**Repository:** `aureat/telos-lang`
**Revision inspected:** `323ca97ac`
**Date:** 2026-10-31

This document records the toolchain implementation visible at the inspected
revision. It is descriptive, not normative. It distinguishes implementation
foundations from missing control-plane work and does not claim acceptance
tests passed.

## Summary

The current tree has mature compiler-artifact and package-local build-state
foundations. Archon also has project/package commands, registry dependency
reading, lockfile handling, and source materialization. The complete local
toolchain control plane described by `docs/specs/toolchain/` is not yet
implemented.

| Area | Present in source | Still missing from the proposed program |
|---|---|---|
| Toolchain selection/publication | Explicit toolchain directory and `ARCHON_TOOLCHAIN`; `toolchain.toml` loading and Universe validation; `cargo xtask toolchain publish-local` builds and publishes a version/host generation; `telos-toolchain-info` validates generation manifests. | The current manifest compatibility projection uses bytecode ABI V1 and omits executable ABI digest/profile; installed-generation manager, manifest validation in Archon's selected-toolchain loader, shared selectors/channels/default, project selector discovery, stable proxies, Archon install/selection administration, canonical version/dirty-source policy, and channel promotion. |
| Archon package control | `new`, `init`, `add`, `remove`, `fetch`, `update`, `tree`, `info`, `metadata`, `check`, `build`, `run`, `test`, `bench`, `doc`, `clean`, and `workspace` commands. | `publish`, toolchain, registry administration, global cache, paths, doctor, and explain command families. |
| Registry | Typed registry coordinates and release metadata; local registry read/query/materialization; registry dependency resolution and lockfile support. | Registry initialization/publication writer, package publication pipeline, registry verification/admin commands, and the planned atomic release/index transaction. |
| Source cache | Authenticated cache for exact registry source releases, with source digest/marker checks. | Global package-artifact CAS; source materialization cache is not an artifact cache. |
| Inspection | Modular typed `telos inspect` subsystem with summary, header, sections/size, compatibility, module/semantic/query/metadata/executable and other views; JSON envelope `telos.artifact-inspection/v1`. | Complete contract reconciliation, protocol-wide audit of all legacy paths, and acceptance evidence for all topics and hostile-input limits. |
| Diagnostics | Shared text presentation primitives; compiler/toolchain adapters; Archon diagnostics; text/JSON options. | One versioned diagnostic document and uniform V1 serialization across frontends; full registry/cache/toolchain control-plane integration. |
| Package-local incrementality | `.telos` generations, manifest, object store, source stat index, transactional current pointer, previous `.telosc` warm start, and persisted semantic query evidence. | A live retained workspace-session workflow; acceptance evidence for the entire cold/incremental parity matrix. |
| Cross-project artifact reuse | Per-package content-addressed artifact objects under package-local state. | Archon-owned `PackageBuildKeyV1`, global artifact object store/index, global cache maintenance and reuse explanation. |
| Observability | Build version/provenance reporting and some typed failure context. | `archon paths`, `doctor`, `toolchain which --explain`, `explain build`, cache stats/verify/clean, and versioned administrative success reports. |

The implementation program is therefore incomplete. The current foundations
are useful inputs to the plan, not evidence that the remaining control plane
has shipped.

## Archon command and selection state

`archon/src/cli.rs` defines these production command families:

```text
new init add remove fetch update tree info metadata
check build run test bench doc clean workspace
```

The enum has no `publish`, `toolchain`, `registry`, `package`, `cache`,
`paths`, `doctor`, or `explain` command. Archon supports registry dependency
flows and lockfile updates, so the old description of the CLI as only
`check/build/run/test/bench` is stale.

`archon/src/toolchain.rs` still selects only:

```text
--toolchain <DIR>
ARCHON_TOOLCHAIN=<DIR>
```

`Toolchain::select` gives the explicit path precedence over the environment.
`Toolchain::load` reads `toolchain.toml`, validates its required identity
fields, resolves the Universe path, and loads/authenticates the Universe
artifact. It does not use user-scoped installed generations, project
selectors, channels, or defaults. There is no normal-PATH proxy dispatch to
an exact installed toolchain.

The selected-toolchain loader does not call
`telos_toolchain_info::load_generation`; it does not verify the published
Archon/Telos component digests or bind `toolchain.toml` to `manifest.json`.
The manifest-validation helper exists, but it is not yet the authority path
used by Archon selection. In addition, `telos-toolchain-info` currently hashes
`PORTABLE_BYTECODE_ABI_V1`, while the current executable record emits V2; its
compatibility digest also omits `native_executable_abi_digest` and
`compilation_profile`. The implementation spec owns that projection repair.

Repository release work is further along than this Archon selection path:
`tools/xtask/src/main.rs` implements `cargo xtask toolchain publish-local`.
It builds Archon and Telos in release mode, stages their binaries and the
Universe, validates the Universe, writes `toolchain.toml` and a versioned
`manifest.json` with component/compatibility/generation digests, then renames
the staged directory into `<toolchains-dir>/<version>/<host>`. The default
root follows `XDG_DATA_HOME` or `~/.local/share/archon/toolchains`.
`telos-toolchain-info` validates that manifest and can report generation
provenance for binaries in the expected `bin/` layout.

This is local generation construction/publication, not the full store or
selection system. `xtask` accepts a SemVer string but does not enforce the
proposed stable/dev/nightly grammar, detect dirty source state, fingerprint a
dirty source tree, promote channels, or resolve the published generation
through either command proxy. The Archon `Toolchain::select` path remains
explicit-directory/environment only.

Archon version output includes build metadata and can discover generation
provenance for a binary already inside a generation. That reporting is not an
installed toolchain manager or selector implementation.

## Registry, resolution, and package publication

`archon/src/registry.rs` defines logical registry IDs, release coordinates,
source digests, dependency metadata, a backend trait, and a local read backend.
The local backend queries index/release data and materializes a selected
release. `archon/src/resolve.rs` and CLI flows use registry releases, while
`archon/src/lockfile.rs` implements lockfile parsing, graph verification, and
transactional writes through Archon's transaction support.

`archon/src/cache.rs` verifies and materializes exact registry source
releases. It is a source cache rooted under the supplied project/workspace
state. It is not the proposed global `.telosc` artifact CAS.

The local registry implementation is read-oriented: there is no production
`archon publish`, registry release writer, atomic release/index publication
pipeline, package publication candidate planner, or registry-admin/verify CLI.
Registry dependency resolution and package publication must be tracked as
separate capabilities.

## Artifact inspection

`telos-cli/src/inspect/` contains a modular inspector with a typed loader,
topic reports, terminal renderers, and JSON DTOs. `protocol.rs` defines the
`telos.artifact-inspection/v1` envelope. The current topic enum includes
container, size, compatibility/composition, module, semantic, query,
metadata/presentation, source-map, executable/disassembly/call-graph,
diff,
impact, and explanation views.

`telos-cli/src/inspect/mod.rs` also retains a legacy `InspectReport` route. It
formats package identity, capabilities, and section kind using Rust `Debug`
and manually constructs JSON without the V1 envelope. That route is the
documented stability risk: it must not define the stable V1 contract.

Inspection already has substantially more capability than the prior baseline
claimed. Remaining work is to bind every command route to the stated protocol
and safety contract and verify all sections, bounds, and compatibility cases.

## Diagnostics

`telos-diagnostics` provides report sections/notes, labels, source snippets,
role-based styles, color and glyph policies, tables, and related presentation
primitives. `telos-core/src/diagnostics/toolchain.rs` adapts compiler,
artifact, and plan-execution failures to text or JSON. Archon uses an
`ArchonDiagnostic` model and shared text presentation.

The frontend JSON paths are not yet one versioned diagnostic protocol. Archon
constructs its own JSON shape and core adapters serialize domain-specific
objects. There is no shared `telos.diagnostic/v1` document type. The shared
presentation substrate exists; full data-model and protocol convergence does
not.

## Package-local build and incremental state

`telos-core/src/incremental/` owns package-local `.telos` generations,
content-addressed artifact objects, generation manifests, source indexing,
locking, staging, and atomic current-pointer publication. Build requests
compare source, producer, and dependency identities before deciding whether
to reuse or rebuild.

The compiler path can be offered a validated previous artifact and persisted
query-evidence graph. `telos-semantic/src/incremental/` defines stable query
keys, dependency fingerprints, producer identity, eligibility policy, and
revalidation machinery. The evidence is compiler-private and advisory. This
is a previous-generation package-local warm start, not a global cache.

The normal CLI flow does not establish a long-lived `SemanticWorkspaceSession`
across repeated edits. Do not describe package-local previous-generation
reuse as a retained workspace-session service. A fresh request may still
benefit from persisted prior-generation evidence.

## Build identity and cache distinction

There are two similarly named layers in the current source:

- the core incremental engine computes a generation/build key within
  package-local `.telos` state;
- Archon's registry source cache authenticates materialized source releases.

Neither implements the proposed Archon `PackageBuildKeyV1` spanning exact
installed toolchain generation, Universe, targets/options, source and
dependency artifact authorities, nor a global cross-project package-artifact
index/CAS. Global cache stats, verification, cleaning, and build hit/miss
explanations are also absent from the Archon command enum.

## Remaining implementation from the toolchain program

These items remain incomplete in the live tree and should remain visible in
the plan until implementation and its named gates are completed:

1. **Toolchain manager/control plane:** user-scoped host-path resolution,
   installed-generation management around the existing `xtask` publication
   path, dirty-source/version policy, channels/default/project selection,
   shared Archon/Telos proxies, and selection/install/admin CLI commands.
2. **Publication and registry administration:** package snapshot planning,
   `archon publish`, write-side local registry transactions, integrity
   verification, and admin/report commands.
3. **Unified diagnostics:** shared `telos.diagnostic/v1` document, stable
   adapters for Archon and Telos, and consistent stream/JSON behavior across
   new control-plane failures.
4. **Global package-artifact cache:** canonical `PackageBuildKeyV1`, global
   immutable CAS/index, concurrent atomic publication, corruption recovery,
   cache maintenance commands, and cross-project hit/miss behavior.
5. **Incremental integration:** retained workspace-session workflow if still
   required by the accepted product contract; complete artifact-seeded
   invalidation, deletion/rename, corruption, and cold-parity acceptance.
6. **Observability/release hardening:** paths/doctor/selection and build
   explanations, versioned administrative reports, cross-subsystem race and
   crash-recovery gates, clean-install/cache-deletion and end-to-end package
   workflow evidence.

The rich artifact-inspection implementation is already in the tree, but its
legacy output path needs scope containment and the complete topic contract
still needs verification.

## Evidence boundary

This baseline was prepared by reading current source and documentation at
`323ca97ac`. No implementation edits or tests were performed for it. Current
source existence does not establish that the planned verification gates
passed; use the subsystem verification documents and recorded test evidence
for that conclusion.
