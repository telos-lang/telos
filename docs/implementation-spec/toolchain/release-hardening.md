# Local Toolchain Release Hardening

**Status:** Proposed implementation specification

This document defines the final hardening required before the local-first Archon/Telos toolchain architecture is considered stable enough to become the basis of remote distribution.

It does not require a remote registry or GitHub download service.

---

## Release-ready meaning

"Release-ready" for this program means:

> A fresh user-scoped installation can deterministically select an exact toolchain, resolve/publish local packages, build from source or validated artifacts, recover from deleted cache, inspect artifacts, and explain failures without relying on the source repository's development layout.

---

## Clean-install proof

Create an isolated user environment with no pre-existing Archon state.

Install:

```text
archon proxy
telos proxy
one exact toolchain generation
stable channel
default -> stable
```

Prove:

```bash
archon --version
telos --version
archon paths
archon doctor
archon toolchain which --explain
```

work without repository-relative assumptions.

No command may require:

```text
current phalcom source checkout
target/debug artifacts
developer's cargo target directory
hard-coded /Users/... paths
```

---

## Multiple generations

Install:

```text
0.4.0
nightly-generation-N
nightly-generation-N+1
```

Prove:

```text
exact selection works
stable/nightly selection works
default following stable works
default exact pin remains pinned
old exact generations remain runnable after channel movement
```

Uninstall checks must prevent silently breaking strong managed references.

---

## Publication hardening

Toolchain and registry publication require failpoint certification.

Required invariant:

```text
crash before commit -> old/absent authority remains
crash after commit  -> complete new authority remains
```

Never:

```text
partial final generation
partial final release
index -> incomplete authority
```

Publication retries must converge to:

```text
Published
AlreadyPresent
VersionConflict
```

rather than inventing new partial states.

---

## Cross-process locking

Test on supported host platforms.

Lock scopes must not cause:

```text
global serialization of unrelated builds
deadlock between channel/publication locks
stale lock after normal process crash
unsafe simultaneous registry index writes
```

Document platform lock implementation.

---

## Filesystem failure behavior

Test:

```text
permission denied
disk full / short write where injectable
destination removed
rename failure
read-only registry
read-only cache
corrupt manifest
corrupt index
```

Errors preserve prior authority.

A cache write failure may degrade performance but must not corrupt successful compilation output/registry release.

---

## Cache deletion certification

Start with:

```text
installed toolchains
local registry releases
workspace + Archon.lock
populated global cache
```

Delete entire cache root.

Then prove:

```text
toolchain selection still works
registry verify still works
dependency source rematerializes
package artifacts rebuild
program behavior matches prior build
```

This is a mandatory architectural gate.

---

## Workspace-state deletion certification

Delete:

```text
<workspace>/.archon
```

Then rebuild.

Result must equal cold build from authoritative inputs.

No package/toolchain/registry authority may be lost.

---

## Corruption classification

Corrupt one component at a time.

### Toolchain authority corruption

```text
Telos binary digest
Universe bytes
toolchain manifest
channel target
```

Fail toolchain load/selection.

Do not treat as cache miss.

### Registry authority corruption

```text
release metadata
source archive
source digest
index
```

Fail/verify as registry corruption.

Do not silently use mutable checkout.

### Cache corruption

```text
object bytes
BuildKey record
source materialization
```

Evict/reconstruct when authoritative inputs exist.

### Workspace incremental corruption

Discard/rebuild from cold authoritative inputs.

These distinctions must be reflected in diagnostics.

---

## Reproducibility

For identical canonical inputs and exact toolchain generation:

```text
package .telosc
```

should be byte-identical where artifact determinism is specified.

Run repeated builds:

```text
fresh processes
different temporary dirs
different checkout absolute paths where source identity permits
different filesystem enumeration creation order
```

No PID/timestamp/path/hash-order leakage.

If executable products are not yet fully deterministic, document exact remaining nondeterministic fields rather than claiming reproducibility.

---

## Source/artifact parity

For a package dependency:

```text
compile dependency from immutable registry source
```

and:

```text
import compatible dependency .telosc
```

must yield equivalent compiler semantics for consumer compilation.

Required parity dimensions:

```text
diagnostics
name resolution
types
conformances/witnesses
lowering-relevant semantics
metadata
runtime behavior
```

This is especially important after artifact architecture work.

---

## Incremental/cold parity

Retained-session and artifact-seeded incremental paths must equal cold results.

Adversarial edits:

```text
body
signature
generic constraint
alias
conformance
field/layout
static
module add/remove/rename
dependency change
toolchain change
Universe change
configuration change
```

Cancellation/failure leaves previous generation authoritative.

---

## Diagnostic parity

Compiler errors should remain semantically equivalent across:

```text
cold source compile
retained incremental compile
artifact-backed dependency compile
source-backed dependency compile
```

Artifact/import-specific failures are allowed when the artifact itself is invalid.

Do not let cached/incremental paths suppress required diagnostics.

---

## Artifact inspection certification

Run inspection against:

```text
Universe artifact
ordinary package compiler artifact
artifact with executable
artifact with/without optional metadata/presentation/source maps
corrupt artifact
unsupported schema fixture
```

Prove bounded behavior and machine-readable output.

---

## CLI compatibility

Before declaring stable CLI:

- document all stable command/flag semantics;
- remove/mark experimental aliases;
- make `--help` match specs;
- ensure exit/output routing is deliberate;
- ensure proxies consume `+selector` without corrupting child args;
- prove `--` program args survive dispatch.

---

## Performance guardrails

Correctness gates precede performance goals.

Still record baseline metrics for:

```text
toolchain proxy startup
Archon resolution overhead
artifact cache hit
cold package build
warm retained check
registry source materialization
artifact inspection summary
```

Use these to catch accidental control-plane regressions.

No performance threshold may justify bypassing validation.

---

## Upgrade/migration policy

Persistent schemas require version handling:

```text
toolchain manifest
channel/default records
local registry schema
release metadata
source digest schema
BuildKey/index schema
workspace incremental schema
inspection JSON schema
```

Rules:

```text
new reader rejects unsupported future authority schemas before mutation
cache/workspace schemas may be discarded/rebuilt
durable toolchain/registry schemas require migration or explicit incompatibility
```

Do not "best effort" mutate an unknown newer durable schema.

---

## Remote-distribution readiness

Only after local release-hardening passes should remote delivery be added.

Remote toolchain install should do:

```text
download
authenticate/verify transport
extract to local staging
run same local candidate verifier
publish via same ToolchainStore transaction
```

Remote package registry should produce the same `ExactPackageRelease` semantics.

Remote transport must not introduce a second installed/release representation.

---

## Final local canary

A release candidate should pass one end-to-end canary:

```text
clean isolated Archon home
    ↓
install candidate toolchain
    ↓
default/stable select candidate
    ↓
publish dependency package to local registry
    ↓
publish dependent package
    ↓
create fresh consumer
    ↓
resolve/write lockfile
    ↓
build/run/test
    ↓
inspect dependency/root artifacts
    ↓
delete global cache
    ↓
build/run/test again
    ↓
move nightly/default selectors
    ↓
re-run exact pinned toolchain
```

All expected results must remain semantically identical.
