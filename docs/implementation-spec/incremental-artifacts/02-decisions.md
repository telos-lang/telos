# 02 — Decisions

Each decision states what it replaces, why, and what would reopen it. "Audit"
means the 2026-10-25 architecture audit (findings INC-01…INC-08).

## D1 — Package-local `.telos/` state

**Decision.** Build state lives in `<package>/.telos/`; workspace-wide state
in `<workspace>/.telos/`. Replaces the specs' workspace-level `.archon/` and
the audit's `target/telos/`.

**Why.** Directed by the user and sound on its own: invalidation, locking and
cleanup scope to the package that changed; concurrent package builds do not
contend on one lock; a path dependency shared across workspaces keeps one set
of generations. `target/` belongs to Cargo and is wiped by `cargo clean`,
which should not discard Telos generations.

**Reopen if** a package directory is routinely read-only in development.

## D2 — Previous `.telosc` is the semantic product store (no semantic CAS)

**Decision.** Warm start reconstructs semantic products from the previous
generation's own `.telosc` (query image + semantic world). `.telos/objects/`
holds only products absent from the artifact. Replaces the audit's
content-addressed object store of serialized semantic products (§5) and its
Option B (cold build before any reuse, §15.1).

**Why.**

- The query image already persists roots, fingerprints and dependency
  evidence (01, §"The artifact already stores a dependency graph").
- One encoding: no second serializer to keep portable (the fingerprint ledger
  shows how expensive portability audits are), no cache/artifact divergence,
  spec rule "a cache MUST NOT become a second semantic database model" holds
  by construction.
- Memory: no duplicate retained representation; reconstruction is already
  allocation-budgeted.
- Disk: one artifact per generation instead of thousands of object files.

**Cost.** Warm start pays one full artifact import even for a one-line edit.
Bounded by the import cost every artifact-backed process already pays; S0
measures it. If import dominates a small-edit rebuild, lazy per-module
reconstruction of the query image is the next step — still the same encoding.

**Reopen if** S0 shows reconstruction exceeds ~30% of a cold build.

## D3 — Coarse producer families from Rust source digests

**Decision.** The compiler implementation fingerprint is a set of per-family
digests (`frontend`, `semantic`, `lowering`, `container`, `shared`) computed by
a build script over the implementation sources of the producing crates,
`Cargo.lock`, and `rust-toolchain.toml`, excluding test-only files. Unassigned
crates are `shared`. A test checks the assignment against the producer's
dependency closure.

**Why.** Closes audit INC-04 cheaply and safely: hand-bumped ABI constants are
forgotten; a source digest is conservative and automatic. Family split buys
real reuse for the common case of editing the backend or VM: a
`lowering`-only change reuses the whole semantic world (`Relowered`).

**Not chosen.** Hashing the binary (each test binary differs); git revision
(dirty trees, unrelated commits invalidate everything).

**Reopen** per family once a stage has an explicit, tested output contract.

## D4 — Producer fingerprints stay out of the artifact

**Decision.** Producer fingerprints live in the generation manifest, not the
`.telosc` header.

**Why.** Putting them in the header would change the committed 27.5 MB
artifact on every compiler commit even when its semantic bytes are identical,
inflating history and breaking INC-I2's useful property that equal inputs give
equal bytes across compiler refactors. Artifact compatibility is already
carried by versioned schema/ABI fields.

## D5 — Live Universe source mode for development

**Decision.** Build-time `PHALCOM_UNIVERSE_SOURCE = live | embedded`.
`.cargo/config.toml` sets `live` for local builds; CI and toolchain
publication set `embedded` (environment overrides Cargo `[env]` unless
`force`). In `live` mode `phalcom-modules/build.rs` bakes only the
package-relative root, and `UniverseSourceProvider` discovers modules and reads
text at run time.

**Why.** Audit Mode B, made concrete. The `include_str!` embedding forces a
multi-crate Rust rebuild on every Universe edit; no amount of `.telosc`
incrementality removes that. This is the largest single improvement to the
language-development loop and is independent of every other slice.

**Guard rails.** Binary reports its mode; publication refuses `live`; CI runs
`embedded` + strict so the embedded path stays tested.

## D6 — Explicit refresh; consumers fall back only outside strict mode

**Decision.** `scripts/test.sh` and `scripts/verify.sh` run
`telos universe ensure` before tests. Test processes keep a lock-serialized
fallback that calls the same engine when not strict. CI is strict.

**Why.** Audit INC-05 wants tests never to build. Removing the fallback
entirely would make plain `cargo test` fail after every Universe edit, which
developers would work around. With the fallback going through the incremental
engine and the preflight covering normal runs, the fallback is rare and cheap.

## D7 — Executable reuse at module granularity

**Decision.** The reusable executable unit is a **module's prototype subtree**
(module initializer plus nested callables) in a relocatable form: prototype
indices local to the module, cross-module references symbolic. Final assembly
renumbers in canonical order. Replaces the audit's per-callable prototype
cache (§10).

**Why.** The emitter already compiles per module and the executable section
already uses stable identities for cross-module references (01, §Executable
image). Module granularity needs no new relocation kinds inside a module and
keeps object count ~177 for the Universe instead of tens of thousands.

**Reopen** for per-callable reuse only if S0 shows lowering of a single
large module is a measurable share of an incremental rebuild.

## D8 — Equivalence is byte equality, enforced by a dedicated lane

**Decision.** INC-I2 is tested by scripted edits against small fixtures on
every run and against the Universe in a bounded lane. The full reproducibility
rebuild leaves the ordinary test lane.

## D9 — Adoption of an existing artifact without a manifest

**Decision.** A committed artifact with matching source digest but no
manifest is accepted by consumers; `ensure` establishes the first generation
with one cold build and byte-compares it to the committed file (adopting the
committed file on equality, reporting divergence otherwise).

**Why.** Without a manifest the producer cannot be proven; warm start would
risk reusing products from a different compiler. One cold build per fresh
checkout or `clean` is acceptable; it also performs a local reproducibility
check for free.

## D10 — Universe is a package build, not a special path

**Decision.** `regenerate_universe_artifact` and `phalcom artifact universe`
become thin callers of the engine with a Universe source provider and an
output projection. INC-I1.

## Audit findings: disposition

| ID | Disposition |
|---|---|
| INC-01 | Confirmed. Addressed by S2–S4. |
| INC-02 | Confirmed. Per-module fingerprints in manifest; query fingerprints from artifact (S2, S4). |
| INC-03 | Amended: in-process engine is complete; missing piece is cross-process resumption (S4). |
| INC-04 | Confirmed; also hides stale artifacts during local development. D3/D4. |
| INC-05 | Accepted with amendment D6. |
| INC-06 | Partly met (ledger). INC-I5 restricts reuse to persisted kinds. |
| INC-07 | Accepted; manifest schema in 03. Semantic product schema already exists (query image). |
| INC-08 | Accepted. 04. |
| (new) | Universe `include_str!` embedding dominates the edit-test loop. D5, S1. |
