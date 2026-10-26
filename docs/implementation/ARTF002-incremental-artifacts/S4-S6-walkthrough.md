---
id: ARTF002.S4-S6
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# S4 and S6 implementation walkthrough

Date: 2026-10-26. Shared lifecycle state is [STATUS.md](STATUS.md).
Source delivery: `69df3ee46` on `main`, continuing S3 at `db5959de8`.
It does not close the program.

## Implemented behavior

The incremental engine accepts a compatible prior generation and selects
Incremental, Relowered, or Reassembled. Hard frontend, semantic, and shared
producer changes still force cold compilation. State identity checks cover the
package, namespace, version, profile, build key, and raw object checksum.
Source-change counts compare committed manifests, so failed scans do not consume
changes. Corrupt objects can be repaired at the same content address. Identical
output bytes preserve the projection file.

Universe resumption seeds persisted query rows, dependencies, and products in a
mutable revision-zero database. Current inputs drive normal analysis; deleted
module roots are purged. Unsupported scheduling and whole-world passes rebuild.
Publication still uses ordinary completeness and artifact validation.

The focused equivalence work corrected several boundaries:

- Frozen callable families participate in visible arena counts.
- Reachable binders retain their effective current selections across import;
  stale arena inventory is not an export root.
- Mutable binder and variance selections override frozen selections without
  changing retained historical meanings.
- Substitution rows, union members, and generic conjunctions use portable
  coordinates for deterministic publication.
- Runtime metadata constraint order and runtime binding-root keys are independent
  of native parameter numbering. Parameter source spans follow metadata profile.
- Universe capture uses the supplied canonical program, rather than silently
  selecting the process-global source-built program.
- Re-lowering reuses semantic wire sections and regenerates metadata/bytecode.
  Anonymous products, trait defaults, and delegation projection receive current
  parsed ASTs explicitly.
- Cold executable publication reconstructs its validated compiler sections
  before lowering, matching the warm path's canonical type coordinates.
- Declaration-surface, trait-header, and module-binding fingerprints now hash
  type meaning through `PortableIdentity`. Their APIs receive the owning store;
  equality-constraint direction no longer affects its semantic digest. Trait
  associated-type domains also use portable kind/type meaning.

Package builds now share one analyzed image between compiler-section export and
executable capture. `telos compile` accepts state/fresh/explain options; Archon
uses each package's `.telos` state and `.telos/build/debug` outputs. Target and
realized entry inputs contribute to cache identity. Dependencies are authenticated
before cache decisions, using full artifact digests until interface-only reads
are proven. `archon clean` removes selected package-local state without requiring
an installed toolchain or deleting published outputs outside `.telos`.

Package no-op reuse and container reassembly validate the normal full artifact,
including executable capability, before projecting it. A failure injected after
cache rejection preserves the previous output. Changed source/dependency or
lowering inputs still compile packages cold with a stated rejection reason.

## Focused verification

Commands clear local compiler flags and retain the pinned toolchain. Cargo
validation ran serially. No broad crate/workspace suite, clippy, or release lane ran.

Established focused passes during this implementation:

| Surface | Selection | Result |
|---|---|---|
| Build compatibility | `cargo check -p phalcom-core -p telos-cli -p archon` | Passed after final source changes |
| State protocol | core incremental target, `ic_` filter | 10 selected passed, including matching UIC cases |
| Stage selection/object recovery | `engine_stage_selection_and_corrupt_object_recovery` | 1 passed |
| Frozen type boundaries | semantic lib `artifact_owner_catalog_regressions::frozen_` | 2 passed |
| Portable ordering | `portable_unions_and_generic_constraints_ignore_native_allocation_order` | 1 passed |
| Runtime metadata | semantic lib `canonical_runtime_metadata_` | 2 passed |
| Persisted fingerprints | semantic `module-static-binding-fingerprint` target | 2 passed, covering allocation permutation, equality direction, changed types, and explanation refresh |
| Surface contract compatibility | semantic integration `declaration_surface_product_` filter | 3 passed; provenance, generic contracts, and callable kind remain discriminated |
| Package state CLI | driver `compile_state_reuses_generation_and_preserves_output_on_failure` | 1 passed against the new cold fixture; no-op, invalid-edit preservation, valid edit, and forced-cold equality |
| Package authority/state/parity | core `modules_plan_parity::` | 5 passed against the new cold fixture; invalid authority/capability rejection, failure preservation, realized entry, and byte parity |
| Archon dependency output/run | vertical `a_path_dependency_is_built_first_and_imported_as_an_artifact` | 1 passed against the new cold fixture |
| Package cleanup | vertical `clean_removes_only_selected_package_state_without_a_toolchain` | 1 passed |
| Source-free SlotMap runtime | core `modules_canonical_artifact::artifact_executable_bootstraps_and_runs_slotmap_without_universe_compilation` | 1 passed against the new cold fixture, including a source-denied fresh child |
| Universe warm byte equivalence | core lib `s4_universe_warm_modes_match_cold` | 1 passed; Reassembled, Relowered, and Incremental each match every section and whole cold bytes; reuse counters checked |

The realized-entry regression initially asserted different artifact bytes for
different discovery entries. Package freezing can canonicalize both into the
same package artifact. The corrected assertion checks distinct input generations
and actual recompilation, without requiring a byte difference.

The Universe test compares every section and complete bytes against a cold
artifact, checks reuse counters, and rejects silent cold fallback. Earlier runs
found frozen-family counting, binder selection, unordered publication, lost
metadata provenance, unstable runtime keys, and missing syntax during re-lowering.
Those failures are the reasons for the owning-layer changes above; they do not
constitute passing verification. Debug comparisons are emitted only on mismatch.

The final completed comparison took 255.83 seconds: cold semantic/projection
111.83 seconds, encoding/capture 7.11 seconds, Reassembled 2.39 seconds,
Relowered 7.09 seconds, and Incremental 124.71 seconds. These are observations
from a single debug run. Mutable resumption is not presently a demonstrated
speedup. The cold fixture was written outside the repository for focused
consumer tests; the committed Universe artifact was not regenerated.

## Universe edit matrix

`telos-cli/tests/universe_edits.rs` (ignored; about 26 minutes) copies the
Universe tree, injects it through `PHALCOM_UNIVERSE_LIVE_ROOT` (live-source
binaries only), and at every step builds the tree incrementally against one
persistent state and cold (`--fresh`) against another. One run passed: 1 test,
1582 s, debug binary. Every step's incremental artifact is byte-identical to
the cold artifact of the same tree: base, body-only edit (`math/reduction.ph`),
new public method on `FloatReduction`, module add, module rename, module
delete, then revert of both remaining edits, which reproduced the base bytes.
All warm steps reported `Incremental`; the delete step retired 6 query roots
and the body edit retired none.

Correctness is established for this matrix. Scoping is not. `--explain` for the
one-line body edit reported 9570 recomputed and 2856 revalidated queries, with
`ParsedModule=177` (every module) and `CallableBody=1591` recomputed versus 3
revalidated. Warm builds took 113–117 s against 109–114 s cold. The other
steps recompute the same families (9573–9589 queries). So `UIC-02` (recomputed
keys limited to the edited module's dependents) is **not met**: seeded
resumption currently reruns essentially all analysis. Diagnosis (temporary reuse tracing, reverted):

- **Fixed bug.** `CallableSignature` was published with two input-fingerprint
  formulas: bootstrap used the plain digest, source formation wrapped it with
  the diagnostics count even when empty. After a resume each path rejected the
  other's rows (1914 of 2140 source-path visits). `input_fingerprint_with_diagnostics`
  now returns its input for an empty list. One-line-edit effect: recomputed
  9570 to 9189, revalidated 2856 to 3657. The matrix was re-run and passed
  again (1 test, 1530 s) with the fix.
- **Design limit.** About 8,300 rejections were `no-state`: the key was never
  persisted. `CallableBody`, `ConformanceDispatch`, `TraitDispatchBucket`,
  `GenericConformance` and `CheckedStaticBody` are `OpenWorld`; `SourceStructure`,
  `SourceFormalAttachment` and `ConstructorInitialization` are `Unsupported`.
  Resumption cannot skip them, so it cannot be faster than cold unless body
  checking is not the dominant cost (unprofiled) or those kinds gain persistence.
- **Open.** Some persisted-eligible kinds are partly absent (`CallableSignature`
  1806, `HierarchyEdge` 328); a closure rule dropping rows with non-persisted
  dependencies is the unverified hypothesis. Remaining `input-fp` mismatches
  (`CallableBody` 1344, `CallableDefinition` 578, `DeclarationSurface` 289,
  `HierarchyEdge` 215, `DeclarationShell` 181) occur in unrelated modules; raw
  `KindId`/`TypeId` in the declaration-shell hash are the suspects, unverified.
  Counts predate the fix.

## Architectural amendment

The final re-lowering comparison isolated generic evidence slot numbering:
`GenericEvidenceLayout::build` orders keys containing native `TypeId` values.
Import relocates those values, shifting requirement and forwarded-slot indices
even when all formal and metadata sections agree. The user assigned architectural
consultation to the primary agent. The decision is to capture published Universe
executables from the validated serialized compiler generation on both paths.
Cold publication now runs the ordinary reader, then projects the reconstructed
formal image with current parsed ASTs. It performs no second semantic analysis.
This preserves the existing artifact identity and evidence contracts while making
publication use one canonical coordinate space. It does not establish a generally
allocation-independent layout for arbitrary in-process semantic stores.

The next comparison matched semantic rows but isolated query fingerprint drift
in declaration surfaces, trait headers, and module static bindings. These paths
still hashed native type slots. They now use the existing semantic portable
identity implementation with the owning store. This changes the required query
and fingerprint API arguments, while keeping authority in the semantic layer.
Artifact reconstruction recomputes the same local fingerprints. No wire ABI or
normal-reader validation rule was weakened.

The following comparison reduced the query difference to four structural trait
surfaces (`Product`, `OrderedProduct`, `UnorderedProduct`, and `Sum`). Their
associated-type domains were still hashed directly, including native type IDs.
That remaining field now uses portable kind/type meaning and is included in the
same allocation-permutation regression.

## Deferred acceptance

S4 recomputation scoping (`UIC-02`/`UIC-03` subset bounds) and S6 real-package
acceptance are still open. Package-owned query rebasing is not implemented. S5 is deferred under the
plan's optional measured-cost rule, based on the focused timings in STATUS.md.
S7 is untouched. No release-complete claim is made.
