# ARTF001.C1.P2.R5 — Parse artifact blocked by artifact-base iteration conformance

status: RESOLVED for the Parse discriminator (see addendum); the original "Decision required" section below is superseded
completion: PARTIAL (P2 not promoted; P2 error path, P3 backtracking, Parse hostile matrix and determinism gate not run)
evidence scope: `feat/artifact-universe-consolidation`, start HEAD `c125f1989`, then
`60bc1e8fb` (workspace example fix) and `8cef74486` (Parse discriminator, red)

## Identity

- toolchain: `nightly-2026-07-10`, `rustc 1.99.0-nightly (af3d95584 2026-07-09)`
- Universe artifact used for every artifact-backed run:
  `/tmp/artf001-acceptance-current-universe.telosc`, 26,359,911 bytes,
  sha256 `b4631c2b8c46d374a5f3a99219cae5e40b9411aa4d1600a8ccfbd7ffad6a8b5d`,
  built fresh this run (`BUILT_THIS_RUN=yes`) by the existing fixture path.
  The older `/tmp/artf001-closure-current-universe.telosc` (sha256
  `6bf670411f4bc41f006939f104ef395560c20e5cce14cd8198cab0a0bae2b43d`) gives the
  same failure, so the defect is not a stale-artifact effect.

## Observed failure

Parse package artifact build, `build_full_package_telosc` over
`packages/parse` copied to scratch:

```
Executable("semantic update blocked: SuppressedDependency")
```

Stage: package executable compilation over the artifact base (after source
analysis, which succeeds). Source-backed Parse analysis and execution succeed
and print `[49, 50, 51, 52]` / `21`.

## Minimal reproducers (artifact base; all run through the runner in `parse-build` / `sha1` mode)

| Probe | Result |
|---|---|
| top-level `for item in numbers` over `List<Int>` | PASS |
| top-level `let copy: Array<Int> = <Int>[*numbers]` | PASS |
| `@class` method, `while` loop + `numbers.at(i)` | PASS |
| `@class` method, `return numbers.size` | PASS |
| `@class` method, `for item in numbers` | **FAIL** SuppressedDependency |
| instance method, `for item in numbers` | **FAIL** SuppressedDependency |
| `@class` method, `<Int>[*numbers]` spread | **FAIL** SuppressedDependency |
| `@class` method, `<Int>[*items]` with `items: Array<Int>` param | **FAIL** SuppressedDependency |
| `for` over `Slice<Int>` in method | **FAIL** SuppressedDependency |
| `for` over `DenseSlotMap` (SlotMap package type) in top level | PASS (SlotMap gate passes) |
| `ListSource` ctor `<T>[*items]` only (`parse/src/source/list-source.telos`) | **FAIL** — isolates Parse to this line |
| `ListSource` `size`/`at` only | PASS |

Parse bisect (artifact base): `core` alone PASS; `core` + `run` PASS; `core` +
`source` FAIL; `core` + `text-source.telos` PASS; `core` + `list-source.telos` FAIL.
`text.telos` needs `source` to resolve, so it was not run alone. Parse `main.telos` content is irrelevant: even a
`System.print("hello")` main fails when `list-source.telos` is in the package,
because package-owned modules are all compiled.

## Exact dependency identified

Debug probe (temporary, reverted; not in any commit) on the failing method
probe logged these dependency keys as not current in the artifact-backed
database:

```
ConformanceDispatch(ImplId { module: Universe collections.list, local: ImplLocalId(2) })   <- the List iteration impl (list.telos `impl<T> CanonicalIterable for List<T>`), expected, not independently confirmed
LinkedName(main, "Int")                                                                    <- likely benign, unverified
CallableSignature(Probe.run, Method, side Class)                                           <- self signature, present in the passing probe too; likely benign
```

The first is the one that matches the failing set. Source-backed analysis
passes, so the canonical image does produce this impl's dependency.

## Producer / consumer

- Producer: Universe artifact export of the conformance view
  (`witness_plans`, `derived_conformance_rules`, exported via
  `telos-semantic/src/artifact/export.rs` and imported in
  `telos-semantic/src/artifact/import.rs`).
- Consumer: artifact-backed `SemanticDb`. Callable analyses record
  `SemanticDependency::ConformanceDispatch(impl)` and revalidate dependencies with
  `db.is_dependency_current(&QueryKey::ConformanceDispatch(impl))`
  (`telos-semantic/src/db/mod.rs`, `db/query.rs` call sites around 1499, 1577,
  1594, 1824, 1856). `is_dependency_current` consults only materialized database
  products, so an imported impl that exists only as a conformance-view fingerprint
  reads as not current. The check the view does have (`fingerprint_for`) is used
  for static bodies (`db/query.rs` ~1365), not in this revalidation path. The
  exact caller that turns the miss into `Blocked(SuppressedDependency)` for the
  callable was not isolated to one line.

## Existing invariants

- Artifact-backed execution must not rebuild Universe source authority
  (`canonical_universe_formal_image_build_count() == 0`).
- No source fallback; no name-based authority; no weakened validators.
- Source-backed and artifact-backed analysis must agree on semantics.

## Candidate interpretations

A. Materialize an imported `ConformanceDispatch` database product (current
   fingerprint from the composed view) when the artifact base is admitted, so
   dependency currency is a database fact in artifact sessions. Changes artifact
   import / query persistence.
B. Make `is_dependency_current(ConformanceDispatch)` consult the composed
   conformance view when the product is absent. Changes query persistence rules
   directly.
C. Canonical Universe itself marks the List impl as suppressed. Rejected by
   evidence: source-backed analysis of the same code passes.
D. Rewrite Parse (and probes) to avoid `for`/spread in callable bodies. Rejected:
   it hides the defect and the acceptance target forbids workload edits to get
   green.

Per the handoff stop boundaries (query persistence rules, artifact identity,
semantic ownership), this does not get a local fix here. Pick A or B.

## Decision required

Choose candidate A or B for artifact-base `ConformanceDispatch` currency. Then
the discriminator `modules_package_acceptance::parse_full_package_executes_after_source_removal`
(committed red in `8cef74486`) can be rerun exactly.

## Gate ledger at this revision

```
A1 compiler-artifact check: PASS
A2 semantic check:          PASS
A3 core check:              PASS (warnings only)
G3 Universe census:         NOT RUN (no existing census entry point; static evidence
                            `native metadata -> Map` / `native __metadata__ -> Map`
                            at telos-core/core/universe/src/reflection/module.telos:21,28
                            suggests the retained bare-Map diagnostics remain)
slotmap full package gate:  PASS (3:05, fresh-process source-denied child, output parity)
parse source compile:       PASS (parse_project_compiles_from_declared_entry)
parse list-source snapshot: PASS (fixture and owner-survives-GC)
parse artifact build:       FAIL (SuppressedDependency; this record)
parse artifact run/parity:  NOT REACHED
workspace --no-run:         PASS after moving perf_workloads.rs out of auto-discovery (60bc1e8fb)
determinism gate:           NOT RUN (producer code not changed)
hostile matrix:             covered by the existing SlotMap gate only; no new Parse hostile run
allocation / rollback:      NOT RUN in this session
unresolved core selectors:  NOT RUN in this session (predecessor comparison not done)
CI at final revision:       NOT RUN
```

## Notes

- Parse smoke output is `[49, 50, 51, 52]`, i.e. `Text.asciiDigit.many1` over
  `"1234"` yields character codes, not digit values. Source-backed and matching
  artifact output agree, so this is recorded as-is; semantic correctness of the
  Parse library is not judged here.
- Each source-backed Parse run costs about 160 s in debug builds (canonical
  Universe source authority). Artifact-only child runs take about 5 s.

## Addendum — dependency-evidence fix applied (same day)

Decision received: keep `ConformanceDispatch` `OpenWorld`; repair dependency
currency only. Implemented as follows (no query-root, persistence-policy or
wire-schema change).

Root cause refined. Two dependency consumers read different authorities:

- Artifact session: `CanonicalUniverseFormalImage::dependency_fingerprint` falls
  back to `aggregate_structural_fingerprint(snapshot, key)`, which had no
  `ConformanceDispatch` arm, so the loaded List impl read as not current.
- Package build over the Universe base: `ExternalSemanticQueryCatalogue` only
  consults its merged census (`dependency_fingerprints`), not the aggregate
  fallback, so the same impl was also absent there.

Change:

1. `trait_dispatch::conformance_dispatch_fingerprint` is the single rule
   (witness plan first, then guarded derived rule). `ConformanceSemanticView::fingerprint_for`
   delegates to it.
2. `aggregate_structural_fingerprint` gains a `ConformanceDispatch` arm using
   that rule over the final snapshot. The existing load-time check
   (`loaded dependency fingerprint disagrees with relocated aggregate`) now also
   covers any serialized `ConformanceDispatch` row.
3. `ExternalSemanticQueryGeneration::conformance_dispatch_facts` contributes the
   same facts to the external catalogue, with budgeted capacity and the existing
   conflict check.

Persistence ruling (applied, not a deviation): no independent OpenWorld
`ConformanceDispatch` fingerprint row is serialized on the wire. The manifest
disposition stays `OmittedOpenWorld / IntentionallyOmitted`, and the evidence
validator in `telos-semantic/src/query.rs` (the `dependency evidence is outside
the current persistence policy` check, ~line 1015) stays strict. The exact
fingerprint is re-derived from the validated final semantic aggregate after
artifact load. The earlier serialized-mismatch proof (proof 3) is replaced by
the proofs below.

Focused proofs:

| Proof | Result |
|---|---|
| 1. dependency present, query root absent, session current (`canonical_image::negative_fact_tests::conformance_dispatch_dependency_authority_is_not_a_query_root`) | PASS (98.6 s) |
| 2. loaded artifact exposes the dependency without a root, session agrees (`modules_package_acceptance::loaded_universe_artifact_exposes_conformance_dispatch_dependency_without_root`) | PASS (7.1 s) |
| 3. serialized mismatch rejected | NOT APPLICABLE (see deviation) |
| 4. imported-List callable bodies (`for` in `@class` method, instance method, `<Int>[*items]`, while-loop control) | PASS (sha1 runner child) |
| 5. package-local positive control (SlotMap `DenseSlotMap` top-level for-in, full SlotMap gate) | PASS |

Gates after the fix:

```
parse_full_package_executes_after_source_removal (exact, source-free child, parity, zero bootstrap): PASS (182 s)
slotmap_full_package_executes_after_source_removal_and_rejects_hostile_dependencies: PASS
slotmap_full_package_bytes_are_stable_across_processes_and_checkout_paths: PASS
workspace --no-run: PASS (before this change; this change is confined to telos-semantic internals)
```

Parse discriminator scope: one source-backed workload (`parse.main` smoke entries:
digit `many1` over a text source, and a `ListSource.satisfy` over a list source),
compared byte-for-byte with the artifact-backed output. It does not yet cover a
Parse error path (P2), a backtracking/nested-combinator path (P3), a Parse hostile
matrix, or a Parse determinism gate. Those remain not run.

## Addendum 2 — witness-plan identity made portable (ruling A)

Decision received: option A, full scope. Witness and associated-type plan
fingerprints are computed from a portable digest of the structure their arena
ids denote, so a source-generation value and a loaded-generation value for the
same impl agree. The digest lives in `telos-semantic/src/conformance_identity.rs`
(crate-private). Scope is limited to witness and associated-type plan
fingerprints.

Root cause, confirmed in code. `conformance_witness_plan_fingerprint` hashed raw
`TypeId` and `TypeParameterId` values, and the `Debug` output of `requirements`,
`completeness`, and `generic_signature`. Artifact import rebuilds the plan in a
store with different arena numbering and different map representations, then
recomputes the fingerprint over those values. Requirement views hashed callable
signatures through `callable_signature_product_fingerprint`, which hashes raw
declared types. Associated binding values hashed raw `TypeId`s.

Change:

1. `conformance_identity.rs` digests types, kinds, type parameters, record rows,
   families, lambdas, scoped types, static domains and constructors, variants,
   callable and requirement signatures, selections, completeness, and associated
   bindings by structure. Every match names its fields, so a new field or variant
   fails to compile until it is handled. Unions, constraints, and environment
   maps are combined as multisets because their storage order follows arena ids.
2. `conformance_witness_plan_fingerprint` and `associated_type_plan_fingerprint`
   take `&TypeStore`, as do `ConformanceWitnessPlan::from_parts` and the
   `ConformanceAssociatedTypePlan` constructors. Call sites updated in `impls.rs`,
   `session.rs`, `derived_conformance.rs` (test helpers use an empty store),
   `roots.rs` (test), `import.rs` (witness and associated import paths), and
   `export.rs` (two staleness checks).

Judgment calls:

- `conformance_provenance` on an inherent specialization contributes its callee
  keys and source kinds only. Evidence payloads are not re-digested; they are
  covered by their own dependency keys.
- Source spans, provenance text, and diagnostics are excluded from identity.
- Not changed: the derived-rule fingerprint and `conformance_evidence_fingerprint`
  still hash raw ids. They are outside the approved scope and must be revisited
  before any cross-generation comparison depends on them.
- Fingerprint values change for every witness and associated plan. No exact-value
  witness test failed.

Focused proofs (working tree on `2340f1dc6` plus the changes above; the artifact
was built fresh by this code, path `scratchpad/universe-new.telosc`, sha256
`bbd8253f37a0d4c42df5361a22d61427e3fdcae5dc1abbc407d6c62b7adadb81`):

| Proof | Result |
|---|---|
| 1. Reconstruction equivalence: `loaded_universe_artifact_reconstructs_conformance_dispatch_dependency_without_root` | PASS (105 s) |
| 2. Census conflict: `conformance_dispatch_census_must_agree_with_final_aggregate` | PASS |
| 3. Parse discriminator: `parse_full_package_executes_after_source_removal` | PASS (180 s) |
| 4. SlotMap full package (2 tests) | PASS (188 s) |
| 5. `modules_canonical_artifact` filter | 23/23 PASS (553 s) |

Semantic lib (`cargo test -p telos-semantic --lib`): 383 pass, 7 fail.

- `canonical_image::negative_fact_tests::list_get_returns_inferred_anonymous_variant_union_contract` and
  `canonical_image::tests::loaded_formal_image_final_arc_failure_does_not_commit_and_retry_succeeds`
  fail at base `c125f1989` with the same values (ARTF001 handoff).
- Five tests (`callable_proof_source_publication_round_trips_gadt_authority_and_budget_rollback`,
  `callable_proof_alpha_renaming_preserves_wire_projection_and_body_fingerprint`,
  `callable_proof_fingerprint_preserves_local_branch_authority`,
  `tracking_resolver_demands_the_exact_unready_type_member_owner`,
  `callable_proof_publication_preserves_nested_constructor_visibility`) fail on a
  clean worktree of `2340f1dc6` with identical panics and identical fingerprint
  values. They predate this change.

Artifact note: `/tmp/artf001-acceptance-current-universe.telosc` was produced
before this change and is stale. Every gate above used the fresh artifact.

Gate ledger at this revision:

```
cargo check --workspace --tests:           PASS
reconstruction equivalence:                PASS
census conflict:                           PASS
parse discriminator:                       PASS
slotmap full package (2):                  PASS
modules_canonical_artifact:                PASS (23/23)
semantic lib:                              383 pass / 7 pre-existing failures (listed above)
```

Still NOT RUN (unchanged from the handoff): P2 malformed/error input; P3
backtracking and nested combinators; Parse hostile matrix; Parse determinism gate;
G3 Universe semantic diagnostic census; the three pre-existing failing core
selectors; allocation exact-N / N-1 / rollback / retry; lower-crate skipped
targets; CI at final revision. `CHECKPOINT.md` stays IN_PROGRESS / PARTIAL.

The renamed reconstruction test in `telos-core/tests/core/modules/package_acceptance.rs`
now passes. Both it and this addendum remain uncommitted.
