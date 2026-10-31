# Toolchain Documentation and Implementation Work Slices

**Status:** Active planning specification

**Live-tree reconciliation:** [`current-tree-baseline.md`](current-tree-baseline.md), refreshed against `323ca97ac` on 2026-10-31. The plan remains active: the current tree contains important registry, inspection, diagnostic, and package-local incremental foundations, but does not complete the local-first toolchain program.

| Slice | Current status in source |
|---|---|
| Toolchain foundation/control plane | Partial: explicit directory/environment loading, a generation-manifest validator, and local `xtask publish-local` exist; its compatibility projection is stale against the current executable ABI, Archon does not integrate it, and manager, proxies, selectors, channels/defaults, and selection/admin commands are absent. |
| Registry/package publication | Partial: read-side local registry, resolution, lockfile, and source cache exist; write-side package/registry publication and admin commands are absent. |
| Inspection/diagnostics | Partial: modular inspection and V1 inspection envelope exist; legacy `Debug` output remains, and diagnostics have no shared versioned document. |
| Build identity/global CAS | Partial: package-local generation identity and artifact objects exist; cross-project key/CAS/index and Archon cache/explain commands are absent. |
| Fine-grained incrementality | Partial: package-local previous-generation artifact/query evidence reuse exists; a retained workspace-session workflow and full acceptance evidence are outstanding. |
| Integration/release hardening | Incomplete: planned control-plane observability, concurrency/recovery, clean-install, cache-deletion, and end-to-end gates remain. |

These classifications describe source presence only. They do not record completed plan gates or test results.

This document divides the toolchain specification and implementation program into independent work slices. Filenames elsewhere in the program are intentionally unordered; dependency order is represented here rather than by numeric filename prefixes.

---

# Slice: toolchain foundation and control plane

**Documentation status:** first specification set.

Purpose:

> Establish the authority, storage, exact-generation, compatibility, selection, proxy, and local toolchain-publication model that every later subsystem depends on.

Product specifications:

```text
docs/specs/toolchain/host-storage-and-installation.md
docs/specs/toolchain/toolchain-selection-and-channels.md
docs/specs/toolchain/toolchain-compatibility.md
docs/specs/toolchain/toolchain-publication.md
```

Implementation specifications:

```text
docs/implementation-spec/toolchain/architecture.md
docs/implementation-spec/toolchain/host-paths.md
docs/implementation-spec/toolchain/proxy-and-selection.md
docs/implementation-spec/toolchain/toolchain-compatibility.md
docs/implementation-spec/toolchain/toolchain-publication.md
```

Primary deliverables:

- no global default `~/.telos`;
- user-scoped host roots;
- stable `archon`/`telos` proxies;
- exact immutable toolchain generations;
- `stable` and `nightly` mutable references;
- user default as a selector rather than a channel;
- project toolchain selection;
- exact generation identity;
- artifact compatibility identity;
- repository-local `xtask` publication;
- atomic local installation;
- optional channel promotion.

Implementation gate:

```text
new exact toolchain can be built from repository source,
published locally,
selected through both proxies,
and switched via stable/nightly/default
without mutating PATH or overwriting another exact generation.
```

---

# Slice: local registry and package publication

Purpose:

> Complete the first package ecosystem using only local immutable release authority.

Product work:

```text
package-publication.md
local-registry.md
registry.md amendments
archon-cli.md publication/registry command amendments
```

Implementation work:

```text
local-registry.md
package-publication.md
```

Requirements:

- local registry under durable data;
- canonical source snapshot;
- immutable package coordinate `(registry, name, version)`;
- `archon publish`;
- `archon publish --dry-run`;
- real `PackageRegistry` backend abstraction;
- path-dependency publication policy;
- transaction locks;
- release/index atomicity;
- package inspection/list/show;
- registry verification;
- current-toolchain `.telosc` cache prepopulation without turning artifact into release authority.

Acceptance:

```text
publish package A locally;
consume A from package B;
delete global cache;
rebuild A from immutable local registry source;
changed republish of A@same-version fails.
```

---

# Slice: artifact inspection and unified diagnostics

Purpose:

> Make compiler/tooling authority inspectable and make every new control-plane failure understandable before build-cache complexity arrives.

Product work:

```text
artifact-inspection.md
diagnostics-and-output.md
telos-cli.md amendments
archon-cli.md artifact/diagnostic amendments
```

Implementation work:

```text
artifact-inspection.md
diagnostics-and-rendering.md
observability.md initial portions
```

Artifact inspection topics:

```text
summary
header
sections
compatibility
modules
semantic
queries
metadata
executable
```

Required qualities:

- report data first;
- versioned JSON;
- no stable `Debug` strings;
- bounded hostile-input decoding;
- no code execution during inspection;
- rich semantic counts/identities;
- explicit provenance/compatibility;
- optional composition-aware verification.

Diagnostics requirements:

- reuse `telos-diagnostics`;
- stable diagnostic codes;
- semantic roles aligned with current traceback/diagnostic design;
- source snippets where applicable;
- context/explanation/guidance sections;
- stdout/stderr discipline;
- JSON with no ANSI;
- no ad hoc rendering stack.

Acceptance:

```text
corrupt/incompatible artifacts and toolchain/registry failures
produce structured, readable diagnostics;
all durable .telosc sections can be inspected safely in human and JSON forms.
```

---

# Slice: build identity, global CAS, and package-level reuse

Purpose:

> Deliver the first cross-invocation incremental build win without serializing mutable compiler internals.

Product work:

```text
builds-artifacts-and-caches.md amendments
incremental-compilation.md
archon-cli.md cache/explain amendments
```

Implementation work:

```text
build-identity-and-cache.md
incremental-compilation.md package-reuse sections
observability.md build sections
```

Requirements:

- semantic manifest fingerprint;
- `PackageBuildKeyV1`;
- exact `ToolchainGenerationDigest` in BuildKey;
- explicit Universe artifact digest;
- dependency artifact authority;
- global immutable CAS;
- project-local build index;
- global portable index where justified;
- transactional cache object publication;
- corruption recovery;
- typed hit/miss reasons;
- `archon explain build`;
- cache stats/verify/clean.

Acceptance:

```text
second identical build performs no Telos source compilation for cached packages;
deleting cache never deletes registry/toolchain authority;
all invalidating input classes have focused tests.
```

---

# Slice: retained and artifact-seeded incremental compilation

Purpose:

> Exploit existing semantic incremental infrastructure after package-level reuse is correct and observable.

Product work:

```text
incremental-compilation.md expansion
builds-artifacts-and-caches.md fine-grained amendments
```

Implementation work:

```text
incremental-compilation.md
```

Stage one:

```text
retained SemanticWorkspaceSession
ProgramCompilationSession lifecycle
workspace session key
source mutation/invalidation
recomputation metrics
```

Stage two:

```text
PreviousGenerationBaseline
per-module source receipts
stable module identities
retirement/tombstone semantics
persisted eligible query products
dependency-fingerprint validation
artifact-seeded generation N -> N+1
```

Critical gate:

```text
incremental result == cold result
```

for diagnostics, semantic authority, metadata, query products, artifact identity where deterministic, and runtime behavior.

Deletion/rename/move tests are mandatory.

---

# Slice: integration, CLI reconciliation, release hardening, and full verification

Purpose:

> Turn the individual subsystems into one coherent developer toolchain and prepare the local architecture for future remote distribution.

Documentation work:

```text
README.md reconciliation
archon-cli.md final reconciliation
telos-cli.md final reconciliation
resolved-build-plan.md amendments
verification.md
observability.md completion
open-questions.md closure/deferral
current-tree-baseline.md update
```

Implementation concerns:

- `archon doctor`;
- `archon paths --json`;
- complete `toolchain which --explain`;
- stable administrative JSON schemas;
- concurrency/race tests;
- crash/failpoint recovery;
- channel/default/toolchain uninstall safety;
- clean-checkout install test;
- clean-cache rebuild test;
- deterministic publication tests;
- end-to-end package publication/build/test/run;
- complete artifact inspection;
- final cold/incremental parity matrix.

Remote follow-on, not required for this slice:

```text
GitHub toolchain release upload/download
remote package registry
remote/global build cache
cryptographic release signing
self-update
```

These future transports must terminate in the same local immutable authorities defined by earlier slices.

---

# Cross-slice dependency rules

The slices are implementation-ordered but documentation files remain independent.

The following dependencies are normative:

```text
host paths
    before toolchain publication, registry, cache

exact generation + compatibility
    before BuildKey

proxy/selection
    before project-wide default toolchain workflow

diagnostic substrate integration
    before large new failure surfaces

local registry
    before resolver/lockfile behavior can be fully exercised locally

package-level cache
    before persisted fine-grained compiler cache

observability
    before fine-grained incremental optimization is promoted
```

Do not implement fine-grained persistent query caching as a shortcut around missing package-level build identity.

---

# Documentation quality gate per slice

A slice is not documentation-complete until every new product behavior has:

1. a product-level semantic statement;
2. a corresponding implementation ownership statement;
3. explicit invariants;
4. failure semantics;
5. observability requirements;
6. verification requirements;
7. current-tree implementation anchors where applicable;
8. clearly declared deferred questions.

No document should claim implementation completion merely because the specification exists.
