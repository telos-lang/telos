---
id: ARTF002
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF002 status

**Updated 2026-10-26.** Specification and plan were written against `main`
at `54ab11eb5`. This flat legacy family keeps shared execution state here;
the current delivery extends S4 and S6 without reorganizing the record hierarchy.
Source revision: `69df3ee46` on `main`.

Recorded in this pass:

- New normative spec `docs/specs/toolchain/incremental-compilation.md`.
- Implementation-spec family `docs/implementation-spec/incremental-artifacts/`.
- Toolchain specs amended: generated state is `.telos/` (was `.archon/`),
  package-local per HOST-I1; `builds-artifacts-and-caches.md` sections on
  package-local state, `archon clean`, Universe development refresh,
  incremental persistence, and implementation priorities.
- Stream S1 landed in `b1ed9993d`: live Universe source provider, module discovery,
  toolchain publication mode guards, and tests LS-01..LS-04.
- Stream S2 landed in `647f90493`: workspace crate `telos-producer-fingerprint` with tests PF-01..PF-04;
  package-local `.telos/` state layout, `GenerationManifest` binary codec, `SourceStatIndex`
  racy-mtime protocol, incremental build engine skeleton with 14-step protocol and failpoint
  crash injection, and tests IC-01, IC-11, IC-16..IC-19.
- Stream S3 landed: Universe development loop on the incremental engine with `telos universe ensure`
  and `telos universe build`, `phalcom-core` artifact store engine integration, preflight runner hooks
  in `test.sh` and `verify.sh`, and tests UIC-01, UIC-06, UIC-07, UIC-08.

## Checkpoint ledger

| Slice | State | Evidence |
|---|---|---|
| S0 | SKIPPED | Explicitly skipped per user instruction |
| S1 | COMPLETE | Commit `b1ed9993d`; tests LS-01..LS-04 passed |
| S2 | COMPLETE | Commit `647f90493`; tests PF-01..PF-04, IC-01, IC-11, IC-16..IC-19 passed |
| S3 | COMPLETE | `098aada2e`, records `db5959de8`; focused UIC evidence retained |
| S4 | IN_PROGRESS / PARTIAL | Mutable prior-query seeding, retirement-aware export, Universe stage selection, reconstructed-image re-lowering, and the edit-matrix byte-equivalence test implemented; query recomputation is not yet scoped to dependents |
| S5 | DEFERRED | Optional under S5's measured-cost clause; no per-module executable cache implemented |
| S6 | IN_PROGRESS / PARTIAL | Package state, no-op reuse, container reassembly, output placement, and clean implemented; source edits still compile packages cold |
| S7 | NOT_STARTED | — |

## Established interfaces and decisions

- `PriorGeneration` and `SemanticWorkspaceSession::resume` restore validated
  Universe query products into the mutable database at revision zero. They do
  not install previous owned products as immutable external authority.
- `build_with_validated_incremental_compiler` validates prior bytes under the
  package lock before reuse or output projection. Rejected cache state cannot
  overwrite a good output before a replacement successfully publishes.
- Universe `Reassembled` preserves sections; `Relowered` preserves validated
  semantic sections and regenerates metadata and bytecode. Loaded formal images
  lack the source-only attachments needed for ordinary semantic re-export.
- Lowering receives the compilation's current parsed ASTs. It must not assume
  `snapshot.sources` exists after artifact loading.
- Architect decision (2026-10-26): Universe executable publication lowers the
  validated serialized compiler generation on both cold and warm paths. The
  focused comparison found generic evidence slots ordered by transient native
  type IDs; reconstructing the same canonical graph before capture gives both
  paths the same coordinates. This adds relocation/projection work to cold
  publication, not another semantic analysis or identity authority. Broader
  allocation-independent generic evidence layout remains a separate concern.
- Rooted type export retains current selections for reachable binder slots,
  including imported bindings, and drops unreachable parameter/variance state.
  Frozen meanings remain immutable; mutable selections override frozen ones.
- Portable union members and generic constraints are normalized after coordinate
  conversion. Runtime binding-root keys use stable parameter identities.
- Declaration surfaces, trait headers, and module static bindings fingerprint
  their type meaning through the existing `PortableIdentity` implementation.
  Their query/fingerprint APIs now require the owning `TypeStore`. Equality
  constraints hash independently of operand direction. Trait associated-type
  domains likewise hash kind/type meaning. A focused allocation permutation
  regression covers these products and still distinguishes changed binding
  types and owner-local explanation changes.
- Runtime metadata omits parameter source spans in RuntimeMinimal/RuntimePublic;
  ToolingDebug and Proof retain them, consistent with source-use capabilities.
- Package compiler sections and executable lowering use one analyzed generation.
  Changed package inputs report an explicit cold fallback while owned query
  rebasing remains unimplemented. Exact dependency artifact digests are used.
- Architectural consultation identified whole-image layout installation as
  unsuitable for S5 mixed cache hits/misses. Any future module replay must occur
  at each module's compile point and preserve compilation side effects and
  foreign-body reads. The user subsequently assigned architectural decisions
  to the primary agent.
- S5 deferral is supported by focused measurements: cold semantic/projection
  took roughly 99–112 seconds; all encoding plus executable capture took about
  5–7.3 seconds, including the new cold relocation/projection boundary. This is
  an upper bound on the potential executable-cache saving,
  not a general performance benchmark or a claim that S4 is faster than cold.

## Verification and limits

Focused results and exact commands belong to
[S4-S6-walkthrough.md](S4-S6-walkthrough.md). The completed Universe comparison
passed for Reassembled, Relowered, and Incremental: all sections and whole bytes
match the cold artifact, and reuse counters are checked. Earlier failed runs
identified the owning-layer corrections recorded above. The observed mutable
rebuild was 124.71 seconds versus 118.94 seconds for cold analysis and capture;
no incremental performance improvement is claimed.

Still open:

- Universe edit matrix (body, interface, module add/rename/delete, revert)
  passes byte equivalence with cold builds. Recomputation is not scoped: a
  one-line body edit still recomputes 9189 queries (9570 before a fixed
  diagnostics-fingerprint mismatch), so the `UIC-02` subset bound is unmet and
  no speedup exists. Most remaining recompute is unpersisted query kinds by
  design; see the walkthrough diagnosis.
- Package-owned semantic identity rebasing and warning/diagnostic replay remain
  unimplemented. A changed package rebuilds cold; it is not reported as semantic
  incremental reuse.
- S5 module products, read recording, per-module object storage, and mixed replay
  are deferred. S7 CI lanes, state subcommands, and detailed explain rendering
  remain future work.
- The focused source-free Universe/SlotMap runtime regression passed, including
  a fresh child with source bootstrap denied. Full package SlotMap/Parse
  acceptance and broad crate/workspace/release gates remain outside this delivery.
  The user authorized targeted verification only.
  Committed Universe artifact freshness was not certified.

Next action: consume [S4-S6-handoff.md](S4-S6-handoff.md); find why seeded
queries are recomputed rather than revalidated after a one-module edit, then
address package-owned query resumption. Preserve the
established loader authority and full artifact validation boundaries.
