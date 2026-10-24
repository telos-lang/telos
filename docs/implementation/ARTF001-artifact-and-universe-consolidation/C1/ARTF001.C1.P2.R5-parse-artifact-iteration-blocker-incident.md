# ARTF001.C1.P2.R5 — Parse artifact blocked by artifact-base iteration conformance

status: OPEN — architecture decision required
completion: PARTIAL (P2 not promoted)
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
| `ListSource` ctor `<T>[*items]` only (`parse/src/source/list-source.ph`) | **FAIL** — isolates Parse to this line |
| `ListSource` `size`/`at` only | PASS |

Parse bisect (artifact base): `core` alone PASS; `core` + `run` PASS; `core` +
`source` FAIL; `core` + `text-source.ph` PASS; `core` + `list-source.ph` FAIL.
`text.ph` needs `source` to resolve, so it was not run alone. Parse `main.ph` content is irrelevant: even a
`System.print("hello")` main fails when `list-source.ph` is in the package,
because package-owned modules are all compiled.

## Exact dependency identified

Debug probe (temporary, reverted; not in any commit) on the failing method
probe logged these dependency keys as not current in the artifact-backed
database:

```
ConformanceDispatch(ImplId { module: Universe collections.list, local: ImplLocalId(2) })   <- the List iteration impl (list.ph `impl<T> CanonicalIterable for List<T>`), expected, not independently confirmed
LinkedName(main, "Int")                                                                    <- likely benign, unverified
CallableSignature(Probe.run, Method, side Class)                                           <- self signature, present in the passing probe too; likely benign
```

The first is the one that matches the failing set. Source-backed analysis
passes, so the canonical image does produce this impl's dependency.

## Producer / consumer

- Producer: Universe artifact export of the conformance view
  (`witness_plans`, `derived_conformance_rules`, exported via
  `phalcom-semantic/src/artifact/export.rs` and imported in
  `phalcom-semantic/src/artifact/import.rs`).
- Consumer: artifact-backed `SemanticDb`. Callable analyses record
  `SemanticDependency::ConformanceDispatch(impl)` and revalidate dependencies with
  `db.is_dependency_current(&QueryKey::ConformanceDispatch(impl))`
  (`phalcom-semantic/src/db/mod.rs`, `db/query.rs` call sites around 1499, 1577,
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
                            at phalcom-core/core/universe/src/reflection/module.ph:21,28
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
