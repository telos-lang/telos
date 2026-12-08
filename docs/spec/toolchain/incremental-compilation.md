# Incremental Compilation and Package-Local Build State

Status: **Proposed** (ARTF002). Normative once ratified.

This document specifies how every `.telosc` producer reuses work across
builds, where that state lives, how a new generation is published, and how
the Universe artifact is refreshed while the language itself is being
developed. It refines [builds-artifacts-and-caches.md](builds-artifacts-and-caches.md)
and [host-storage-and-installation.md](host-storage-and-installation.md);
artifact encoding is owned by [telosc.md](../compiler/telosc.md).
Implementation detail lives in
[docs/implementation-spec/incremental-artifacts/](../../implementation-spec/incremental-artifacts/README.md).

---

## Terms

| Term | Meaning |
|---|---|
| **package state directory** | `<package>/.telos/` (HOST-I1). |
| **generation** | One immutable, validated build result of a package for one `BuildKey`: a manifest naming the content-addressed `.telosc` it produced. |
| **current pointer** | A small file naming the generation that is current for one profile. The only mutable file in the protocol. |
| **output projection** | A copy of the current generation's `.telosc` at a conventional path outside `.telos/` (for example `artifacts/universe.telosc`). |
| **producer family** | A partition of the compiler implementation whose changes invalidate a known subset of products (frontend, semantic, lowering, container, shared). |
| **producer fingerprint** | Per-family digest identifying the compiler implementation that produced a generation. |
| **warm start** | Seeding a compiler session with the previous generation's reusable products before applying the current inputs. |
| **disposition** | The reported outcome class of one build. |

---

## Invariants

### INC-I1 — One engine

Every `.telosc` producer (Universe, library package, executable package) goes
through the same incremental build engine. The Universe differs only in its
source provider and its output projection. There is no Universe-specific
incremental algorithm.

### INC-I2 — Cold/incremental equivalence

For every source state `S`, compiler implementation `C`, configuration `K`
and dependency set `D`:

```text
bytes(BuildIncremental(S, C, K, D)) == bytes(BuildCold(S, C, K, D))
```

Byte equality is the contract, not merely equal behavior. It implies equal
semantic products, diagnostics, metadata, linkage, and execution. A
divergence is a compiler defect, never acceptable cache churn.

### INC-I3 — Artifacts never depend on build state

A published `.telosc` is complete and independently valid. Deleting any
`.telos/` changes build time, never meaning. A consumer of an artifact never
reads the producer's `.telos/`.

### INC-I4 — Build state is untrusted

Everything under `.telos/` is recoverable performance state. Every read is
validated (schema, digest, structural validation through the normal artifact
reader). A missing, corrupt, or incompatible entry is a cache miss that
degrades the build toward cold, never an error that blocks a build whose
sources are available, and never a product that is trusted without
validation.

### INC-I5 — Persistent identities are portable

Any key or fingerprint that outlives one process is independent of arena
numbering, addresses, allocation order, hash-map iteration, thread
scheduling, absolute paths, and timestamps. Only query kinds whose
fingerprints satisfy this (`canonical_query_persistence` classifies them
`EligibleStructural` or `OpenWorld`) may be reused across processes.
`Unsupported` kinds are recomputed every build until they are audited and
reclassified.

### INC-I6 — One semantic product encoding

Semantic products are reused from the previous generation's `.telosc` query
image and semantic world. `.telos/` MUST NOT hold a second serialization of
semantic products. `.telos/objects/` holds only products the artifact does not
encode.

### INC-I7 — Transactional publication

A failed, cancelled, or crashed build leaves the previous current generation
and its output projection intact and usable.

### INC-I8 — Consumers do not build

A process whose purpose is to consume an artifact (a test, the VM, an
importing compilation) never runs a build as a side effect when strict mode
is set. Outside strict mode it may trigger the engine as a fallback, under the
package lock, and only for the Universe development loop
([below](#universe-development-loop)).

---

## Package state directory

Layout (non-normative names, normative roles):

```text
<package>/.telos/
├── SCHEMA                   state schema version
├── lock                     exclusive build lock (OS advisory file lock)
├── sources.idx              source stat index
├── index/<profile>          BuildKey -> generation id
├── generations/<build-key>/manifest
├── current/<profile>        current pointer (names a build key)
├── objects/<ab>/<digest>    content-addressed artifacts and non-artifact products
├── staging/<txn>/           in-flight candidates
└── build/<profile>/         target products
```

A `SCHEMA` mismatch means the whole directory is discarded and rebuilt; there
is no in-place migration of disposable state.

A generation is named by its `BuildKey` (input identity); the artifact it
produced is stored once under its artifact digest (output identity) in
`objects/`. Two generations that produce the same bytes share one artifact
object, and a compiler refactor that leaves output unchanged yields a new
generation pointing at the existing artifact.

### Generation manifest

A manifest records, at minimum:

- state schema version;
- package identity and profile;
- the `BuildKey` it satisfies;
- the artifact digest of its `.telosc` object;
- the whole-package source digest (equals the artifact header's);
- per-module source fingerprints (module id → content digest);
- the producer fingerprint of every family;
- dependency artifact identities (exact digest plus interface digest);
- digests of every `objects/` entry the generation references.

It MUST NOT contain absolute paths. Host stat data lives only in
`sources.idx`.

### Source stat index

`sources.idx` maps a package-relative source path to
`(size, mtime_ns, inode, content digest)`. A source whose stat tuple is
unchanged reuses the recorded digest; any difference rehashes the file. A
file whose `mtime` is not strictly older than the index's own write time is
always rehashed (racy-timestamp rule). The index is an accelerator only: it
never decides freshness on its own; the content digests do.

---

## Freshness authorities

Each identity answers one question. None substitutes for another.

| Identity | Question | Where |
|---|---|---|
| whole-package source digest | Is this the source collection the artifact claims? | artifact header |
| producer fingerprint (per family) | Was it produced by this compiler implementation? | generation manifest |
| per-module source fingerprint | Which modules changed since the previous generation? | generation manifest |
| query input/product fingerprints, dependency evidence | Which semantic products remain valid? | artifact query image |
| interface digest | Did a dependency's importable contract change? | artifact / manifest |
| artifact digest | Which exact bytes? | content address |

A generation is **fresh** for a request when its `BuildKey` matches, every
source fingerprint matches, and every producer fingerprint matches the running
compiler. Fresh means disposition `Unchanged`: no compilation, no write.

---

## Producer families

The compiler implementation is partitioned into families. A family
fingerprint digests the implementation sources of the family's crates and
modules, the workspace `Cargo.lock`, and the pinned Rust toolchain, excluding
test-only code.

| Family | Changes invalidate |
|---|---|
| `frontend` | everything |
| `semantic` | semantic products, and everything downstream |
| `lowering` | executable products only; semantic products are reused |
| `container` | encoding only; all products reused, artifact reassembled |
| `shared` | everything (any compiler crate not explicitly assigned) |

Assignment is conservative: a crate or module not explicitly assigned is
`shared`. The assignment list is checked against the actual dependency closure
of the artifact producer by a test, so a new crate cannot silently escape
fingerprinting.

The family fingerprint is a coarse, safe approximation of "the compiler
changed". Finer producer contracts (explicit per-stage ABI versions) MAY
replace a family's source digest later, only for a stage whose output is
proven to depend on nothing but its declared contract.

---

## Build dispositions

Every build reports exactly one disposition and its cause:

| Disposition | Meaning |
|---|---|
| `Unchanged` | Current generation is fresh. Nothing compiled, nothing written. |
| `Restored` | A retained exact-input generation was independently admitted and made current; no compilation or new object. |
| `Reassembled` | Only `container` changed. Products reused; container re-encoded. |
| `Relowered` | Only `lowering` (and possibly `container`) changed. Semantic world reused; executable products rebuilt. |
| `Incremental` | Some sources or dependencies changed. Warm start; only invalidated products recomputed. |
| `Cold` | No usable previous generation. Cause is one of: `no-state`, `schema`, `producer:frontend`, `producer:semantic`, `producer:shared`, `warm-start-rejected:<reason>`, `forced`. |

`Cold` is a correct outcome for its causes. It MUST NOT be the response to an
ordinary source edit when a usable previous generation exists.

---

## Build protocol

```text
1. acquire <package>/.telos/lock
2. read current pointer -> previous generation (absent, invalid -> none)
3. compute inputs: source fingerprints (via sources.idx), producer
   fingerprints, BuildKey
4. current fresh?                      -> Unchanged; release; done
   retained exact BuildKey candidate?  -> compare complete manifest inputs,
                                          verify object digest, ordinary admission;
                                          if admitted, perform steps 11–13,
                                          report Restored; release; done
   missing/rejected candidate          -> continue normal stage selection
5. choose disposition from the differences
6. create staging/<txn>/
7. build (warm start from previous generation where allowed)
8. encode candidate .telosc into staging
9. validate candidate with the ordinary artifact reader
10. publish the artifact to objects/<ab>/<artifact-digest> by rename
    (if that object exists, verify its bytes and discard the candidate),
    then rename staging/<txn>/manifest -> generations/<build-key>/manifest
11. write current/<profile>.tmp, fsync, rename over current/<profile>
12. update index/<profile>
13. refresh output projection: write sibling temp, fsync, rename
14. release lock
```

A historical generation is not trusted because its directory name matches.
The same full input identity and ordinary artifact validation used for a current
hit apply before promotion. Force-cold bypasses history. Missing or rejected
history is advisory and must not prevent the current generation's warm start.
The exact lookup does not enumerate history, change retention policy, or require
an incremental evidence graph. An independently admitted, fully written
candidate left before a previous commit can be promoted only by a new explicit
matching build request; it does not become current merely by existing on disk.

Step 11 is the commit point. Before it, the previous generation is current;
after it, the new one is, even if step 13 has not happened.

### Recovery

| Observed state | Response |
|---|---|
| leftover `staging/*` | delete (no lock holder means no live writer) |
| current pointer names a missing or invalid generation, or its artifact object is missing | treat as no previous generation |
| output projection digest ≠ current generation | re-project (step 13) |
| object referenced by manifest missing or corrupt | recompute that product |
| manifest unreadable or schema mismatch | `Cold(schema)` |
| warm-start reconstruction rejects the previous artifact | `Cold(warm-start-rejected:<reason>)` |
| semantic analysis fails | no publication; previous generation stays current |

### Garbage collection

A generation is retained while it is current for any profile, referenced by
the index, or among the most recent `N` generations (implementation default
`N = 2`). Unreferenced generations and objects are removed under the lock. GC
never runs inside a consumer process.

---

## Warm start

A warm start reconstructs the previous generation's semantic world and query
products into a fresh mutable compiler session, begins a new revision, and
applies the current inputs. Revalidation then reuses every product whose input
fingerprint and recorded dependency fingerprints still match, recomputes the
rest, and cuts off propagation when a recomputed product's fingerprint is
unchanged.

Rules:

- Warm start is permitted only when `frontend`, `semantic` and `shared`
  producer fingerprints match the previous generation.
- Only persisted query kinds are seeded. Other kinds are recomputed.
- Deleted modules are purged before the revision begins; their products and
  contributions MUST NOT appear in the candidate.
- Whole-world passes that are not query-backed run in full until they are
  made query-backed.
- Final encoding assigns every dense artifact ID from stable identities in
  canonical order. Nothing in the output may depend on which products were
  reused.
- Any reconstruction failure downgrades to `Cold` with the reason; it never
  fails the build.

---

## Universe development loop

The repository's language developers rebuild the Universe constantly. The
loop has three requirements: no Rust rebuild for a Universe-only edit, no
Universe build inside test processes, and incremental refresh.

### Universe source modes

A compiler binary is built in one of two source modes, selected at Rust build
time by `TELOS_UNIVERSE_SOURCE`:

| Mode | Source of Universe text | Use |
|---|---|---|
| `embedded` | text compiled into the binary | release, CI, toolchain publication |
| `live` | read at run time from the checkout's `packages/universe/src` | local development |

In `live` mode a Universe source edit does not invalidate any Rust crate.
Module discovery happens at run time. The binary reports its mode in
`--version` and in diagnostics that mention the Universe source digest.
Toolchain publication MUST refuse a `live` binary.

In both modes the Universe source digest a consumer compares against is the
digest of the text that mode actually reads.

### Refresh

```text
telos universe ensure --state packages/universe/.telos --output artifacts/universe.telosc [--explain]
telos universe build  --state packages/universe/.telos --output artifacts/universe.telosc --fresh
```

Telos never discovers these paths; the caller passes them (Archon, or the
repository scripts). `ensure` runs the build protocol for the Universe package
and projects the current generation to `--output`. `build --fresh` forces a
cold build into a new generation. Repository test entry points
(`scripts/test.sh`, `scripts/verify.sh`) run `ensure` before starting test
processes.

### Consumers

A process that loads the configured Universe artifact checks, once:

1. the artifact validates under the running reader;
2. its header source digest equals the mode's source digest;
3. if `TELOS_UNIVERSE_STATE` names a state directory whose current
   generation's artifact digest equals the loaded artifact's (the digest the
   reader already computes while validating), that generation's producer
   fingerprints equal the running compiler's.

The repository's `.cargo/config.toml` sets `TELOS_UNIVERSE_STATE` to
`packages/universe/.telos` next to `TELOS_UNIVERSE_ARTIFACT`. Consumers only
read the state directory; they write it only through the fallback below.

If all hold, it loads. Otherwise:

- strict mode (`TELOS_UNIVERSE_ARTIFACT_STRICT`, set in CI): fail with the
  `ensure` command in the message;
- otherwise: acquire the Universe package lock, re-check, and run the engine
  (`ensure` semantics), so concurrently starting processes build at most once.

A missing manifest with a matching source digest is accepted (a fresh
checkout's committed artifact is CI-proven for its commit); the next `ensure`
establishes a generation, with a cold build if it cannot prove the producer.

A process keeps the artifact generation it loaded for its lifetime. A new
generation never mutates authority already pinned by a running session.

---

## Diagnostics and statistics

Every build reports its disposition and stable counts:

```text
source modules changed / added / deleted
query products reused / revalidated / recomputed / retired   (per kind)
executable products reused / rebuilt
objects hit / missed / corrupt
artifact written: yes/no
```

`--explain` additionally reports, for each recomputed product, the input or
dependency whose fingerprint changed, and for a `Cold` build the cause. Tests
assert counts and causes; wall-clock time is reported but never asserted.

---

## CI policy

| Lane | Rule |
|---|---|
| ordinary tests | `embedded`, strict; committed Universe artifact must be fresh |
| reproducibility | cold build from a clean state; bytes equal the committed artifact |
| equivalence | incremental build after scripted edits; bytes equal a cold build of the edited tree |

The full byte-comparison rebuild belongs to the reproducibility lane, not to
the ordinary test lane.
