# Toolchain Verification Matrix

**Status:** Proposed final acceptance specification

This is the cross-subsystem verification contract for the local-first toolchain program.

Subsystem-local tests remain required. This document defines the integration proofs that close the architecture as a whole.

---

## Verification principles

### VERIFY-I1 — authority deletion boundaries are tested

Tests explicitly delete cache/workspace state and prove durable authority remains.

### VERIFY-I2 — incremental equals cold

Performance mechanisms never define new semantics.

### VERIFY-I3 — artifact-backed equals source-backed where authority is valid

Portable compiler artifacts reproduce the required compiler semantic model.

### VERIFY-I4 — failures preserve prior known-good authority

Publication, cache, and incremental operations are transactional.

### VERIFY-I5 — tests use structured facts

Do not prove architecture solely by matching human log strings.

---

## Matrix A — host paths

Prove:

```text
default path derivation
XDG overrides
ARCHON_* overrides
ARCHON_HOME hermetic derivation
workspace .archon separation
no eager side-effect creation for paths report
```

Deletion boundary:

```text
delete cache -> toolchain/registry intact
delete workspace .archon -> source/lock/toolchain/registry intact
```

---

## Matrix B — toolchain publication

Cases:

```text
publish clean exact dev generation
publish nightly
publish stable candidate
identical republish
different same-version republish
crash before final rename
crash after final rename
promotion failure after exact publication
```

Expected invariants:

```text
exact generation immutable
partial generation invisible
same bytes -> AlreadyPresent
different bytes -> conflict
promotion never mutates generation
```

---

## Matrix C — toolchain selectors

Precedence:

```text
CLI > environment > project > user default > stable fallback
```

Reference behavior:

```text
default -> stable follows movement
default -> exact remains fixed
nightly moves without deleting old exact generation
```

Parity:

```text
archon and telos select same generation
```

Missing exact generation:

```text
fails, no implicit network
```

---

## Matrix D — toolchain integrity

Corrupt:

```text
manifest schema
component path
Archon binary bytes
Telos binary bytes
Universe bytes
compatibility digest
generation digest
channel record
```

Each yields typed failure.

No corrupted installed authority becomes cache miss.

---

## Matrix E — local package publication

Publish:

```text
package with no deps
package with registry deps
aliased dep
tests/examples source
```

Reject:

```text
normal path dependency
dev path dependency under V1 policy
symlink
special file
source mutation during snapshot
```

Immutability:

```text
identical republish -> AlreadyPresent
different same version -> conflict
```

---

## Matrix F — local registry

Verify:

```text
first initialization
version enumeration
exact release read
source materialization
index consistency
full source digest
manifest digest
metadata digest
```

Crash:

```text
release published but index not updated
```

must be recoverable/diagnosable.

Cache deletion must not affect registry.

---

## Matrix G — lockfile/resolution

Given:

```text
A -> B ^1
B 1.0.0 and 1.1.0 published
```

Prove:

```text
initial deterministic selection
lock pins exact release
new B 1.2.0 does not change locked build
explicit update may change lock
--locked rejects required change
```

Registry identity is preserved.

Same name/version in another registry is not substituted.

---

## Matrix H — `ResolvedBuildPlan`

Prove validation rejects:

```text
empty toolchain authority
toolchain/Universe compatibility mismatch
unresolved version requirement
duplicate/conflicting package authority
zero/missing registry source digest
artifact authorization mismatch
cycle
unreachable node
dev dependency in production
dev dependency of dependency
wrong target owner
action/target/output mismatch
```

Prove normalized graph equality across plan-local reordering.

---

## Matrix I — package artifact cache

Cold build:

```text
compile + freeze + validate + cache publish
```

Second identical build:

```text
no package source compilation
validated artifact reuse
```

Invalidation independently:

```text
source
semantic manifest
toolchain generation
Universe
dependency authority
compile configuration
```

Non-invalidation where specified:

```text
output destination
default-run-only setting
terminal color
```

---

## Matrix J — cache corruption

Corrupt:

```text
object bytes
object filename/digest relationship
BuildKey record
missing indexed object
source materialization
```

Archon:

```text
rejects/evicts cache object
rebuilds from authority
does not damage registry/toolchain
```

Explicit user-supplied corrupt artifact is not silently treated as cache.

---

## Matrix K — development overlays

Prove:

```text
test/example/bench dev dependencies do not enter production generation
overlay cache key distinct
running test does not alter canonical production artifact identity
dependency package dev dependencies are ignored
```

---

## Matrix L — retained-session incremental

For each edit:

```text
body
signature
alias
generic
conformance
field
static
module add
module delete
module rename
import edge
```

Compare:

```text
incremental diagnostics/semantic outputs
vs
fresh cold compile
```

Every mismatch is correctness failure.

---

## Matrix M — previous-generation artifact-seeded incremental

Generation N artifact + source N+1.

Partition:

```text
unchanged
changed
added
removed
```

Prove stable products only reused when all eligibility/dependency fingerprints match.

Deletion retires prior authority.

Cancellation retains N as last known-good generation.

---

## Matrix N — artifact inspection

Topics:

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

Fixtures:

```text
Universe
ordinary package
executable package
optional section absence
corrupt section
truncated container
unsupported schema
hostile counts/lengths
```

JSON:

```text
parses
schema present
no ANSI
stable enum names
```

Inspection never executes code.

---

## Matrix O — diagnostics

Render:

```text
toolchain not installed
dangling channel
registry version conflict
path dependency publish error
cache digest mismatch
BuildKey miss/reject
artifact ABI mismatch
source compiler diagnostic
runtime traceback
```

Modes:

```text
TTY auto color
always color
never color
NO_COLOR
plain ASCII
JSON
```

Assert structured diagnostic codes and fields.

---

## Matrix P — CLI output routing

For structured commands:

```text
data -> stdout
diagnostics -> stderr
```

JSON stdout contains no human decoration.

Program args after `--` survive proxy and command dispatch.

Selected process exit status is preserved where required.

---

## Matrix Q — doctor

Healthy isolated installation:

```text
all required checks OK
```

Inject each broken subsystem independently and prove doctor identifies the right layer without destructive repair.

Examples:

```text
proxy shadowed in PATH
channel dangling
Universe corrupt
registry corrupt
cache unwritable
lock stale
```

---

## Matrix R — end-to-end local ecosystem

Scenario:

```text
publish toolchain T1
stable -> T1
default -> stable

publish keys@0.1.0
publish slotmap@0.1.0 -> keys ^0.1

fresh app -> slotmap ^0.1
resolve Archon.lock
build
run
test

inspect produced artifacts

rebuild -> artifact reuse

edit app -> incremental compile

delete cache
build/run/test again from registry source

publish T2
nightly -> T2
run app +nightly
run app +T1

move stable -> T2
default follows stable
exact T1 remains selectable
```

This is the principal release canary.

---

## Matrix S — deterministic behavior

Repeat exact builds across:

```text
new processes
different temporary build dirs
different checkout absolute paths where package identity permits
different source file creation order
```

Compare:

```text
BuildKey
package artifact digest
inspection semantic report
runtime behavior
```

Any expected path-sensitive workspace state must be excluded from portable identity.

---

## Matrix T — cancellation/failure

Inject cancellation/failure during:

```text
semantic update
artifact freeze
cache publication
registry publication
toolchain publication
channel update
lockfile update
```

Prior valid authority remains usable.

---

## Required evidence format

For each integration gate record:

```text
test/command
exact toolchain
fixture
expected invariant
result
```

Implementation checkpoint documents may carry transient logs.

Normative specs should cite stable test names/rule IDs, not ephemeral line numbers.

---

## Final acceptance

The local toolchain program is accepted only when:

1. all durable authority is independently verifiable;
2. cache/workspace deletion reconstruction passes;
3. artifact/source parity passes;
4. incremental/cold parity passes;
5. publication crash tests pass;
6. proxy/selector parity passes;
7. rich inspection is bounded and complete for supported sections;
8. diagnostics are structured and consistent;
9. the end-to-end local ecosystem canary passes.
