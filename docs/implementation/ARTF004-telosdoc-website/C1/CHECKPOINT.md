---
id: ARTF004.C1
program: ARTF004
kind: checkpoint
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF004.C1 — Telosdoc static site checkpoint

## Objective

Deliver `telos doc --format site`: a deterministic, inert, offline static
documentation site generated from `PRESENTATION` data, first as a correct
core (P1), then as a usable documentation site with navigation, search,
dependency documentation, and incremental regeneration (P2), and upgraded
to a full compiler-backed semantic API documentation system (P3).

## Plan ledger

| Plan | Status | Completion | Verification | Objective |
|---|---|---|---|---|
| [`ARTF004.C1.P1`](ARTF004.C1.P1-site-generator-core.md) | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | `telos-doc-site` crate, placement and routing, inert Markdown, pages, link resolution, CLI format, safe writer, acceptance. |
| [`ARTF004.C1.P2`](ARTF004.C1.P2-navigation-search-composition.md) | SUPERSEDED | PARTIAL | FOCUSED_TESTED | Navigation, search, dependency subtrees and cross-package links. T1–T2 completed; remaining unstarted tasks superseded by P3. |
| [`ARTF004.C1.P3`](ARTF004.C1.P3-telosdoc-2.0-in-place-upgrade.md) | IN_PROGRESS | PARTIAL | FOCUSED_TESTED | In-place upgrade to compiler-backed semantic API documentation. Slices 1–5 partially landed; Slice 6 not started. See "P3 status" below. |

## P3 status (2026-10-27)

P3 is not complete. The Telosdoc 2.0 proposal has six slices. Each is listed
below with what is verified and what is missing. Gate commands and results are
recorded in [ARTF004.C1.P3-walkthrough.md](ARTF004.C1.P3-walkthrough.md).
The later implementation audit and its ongoing work ledger are recorded in
[ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md](ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md)
and [ARTF004.C1.P3-audit-execution-log.md](ARTF004.C1.P3-audit-execution-log.md).

| Slice | State | Verified | Missing |
|---|---|---|---|
| 1. Universe authority and manifest repair | FOCUSED PASS | `manifest_authority_for` is the single authority policy for Archon and the project loader. Copies of the Universe manifest elsewhere stay `Ordinary`. An ordinary package named `universe` with a distinct namespace passes parsing, graph loading, and focused check. The authorized source root now routes through canonical Universe check/build at the Archon boundary; `archon check packages/universe` reports no errors. |
| 2. Complete semantic API surface | PARTIAL | Eligible declarations are enumerated independently of doc comments. Common applied, union, tuple, and callable type shapes emit stable linked spans. Callable parameters preserve local/external labels and rest mode; superclass applications and non-lambda alias RHS forms are projected. | A dedicated `ApiTypeExpr` tree, source-owned declared/inferred return distinction, full generic constraints, generic-lambda alias RHS, and `--private` policy remain open. |
| 3. Relationships and artifact schema | PARTIAL | `Inherits` and `ConformsTo` edges and stable entity refs are exported. Member ordering is stable; API tables are bounded before allocation; local duplicate and signature-reference checks run during decode. | Full endpoint/owner validation, overrides, witnesses, member origins, and complete API entity families remain open. |
| 4. Bundle and semantic renderer | PARTIAL | Bundle projection joins documentation directives, examples, and semantic body references to API entities by stable owner identity. Signature and prose references carry stable entity keys; React routes display symbol and member directives, examples, and references, and resolve symbol, member, and module targets across loaded package bundles. TypeScript checking and client/server production compilation pass. | Static prerender failed while fetching its local server; browser verification, Shiki Telos highlighting, signature wrapping, and responsive/accessibility review remain open. |
| 5. Universe and multi-package site | PARTIAL | A fresh `artifacts/universe.telosc` contains `PRESENTATION` v1 and passes `telos verify`. Its Rust-rendered site writes 382 files and passes `telos doc check-site`. The bundle has 2,031 stable signature targets (1,682 resolve to retained pages) and three resolved semantic body references. | The record-based static renderer still reports authored-reference warnings; targets without retained public pages remain unlinked. A full multi-package React site and source parity are not verified. |
| 6. Completeness, performance, regression | NOT STARTED | — | Search, coverage from the semantic inventory, diagnostics (`doc.api.*`), determinism proof, incremental invalidation, perf baselines. |

### Resolved: trusted Universe root uses canonical planning

Archon now routes only a root manifest with `ManifestAuthority::CompilerBuiltin`
through `canonical_universe_program()` for checks and the canonical Universe
artifact builder for builds and documentation. Ordinary packages named
`universe` retain ordinary project identity and planning. A fresh Archon build
and `archon check --toolchain . --manifest-path packages/universe/Archon.toml`
completed with no errors on 2026-10-27.

The earlier `Pack2<***: T>` reproducer is invalid under the normative rule in
[`structural-products.md`](../../../specs/structural-products.md#21-pack-types-and-remainders):
typed remainder applications are reserved for canonical intrinsic `Pack`.
The earlier ordinary-project lowering failure is avoided by the selected
canonical boundary route; it does not justify semantic path checks or identity
remapping.

### Prior Universe artifact presentation (needs refresh)

The canonical artifact path projects public Universe API presentation and
preserves it through lowering. On 2026-10-27, a fresh artifact was emitted with
stable API entity refs, passed `telos verify`, and generated a 382-file Rust
site that passed `telos doc check-site`. Signature targets serialize canonical
entity keys into bundles. The React package-collection renderer and authored
semantic prose links still need end-to-end verification.

## P2 progress

- **T1 navigation: done, focused-tested** (2026-10-26). `assets/nav.js` data plus `assets/site.js` loader, bounded no-script fallback, on-this-page, pager, kind badges, coverage meter; contract §9.1 and `SITE-I11`. Outcome, measurements, and deviations are in the P2 plan under "T1 outcome".
- **T2 search index: done, focused-tested** (2026-10-26). One file `assets/search-index.js` (`window.TELOSDOC_INDEX`, schema 1) instead of `search-index.json` (same file:// rationale as `nav.js`); contract §9.2; `max_search_entries`, `max_search_summary_bytes`. Index adds about 0.8 MB at 5,500 records (5.47 MB total at fallback cap 10). Not referenced by pages yet (T3).
- **Web app + bundle** (2026-10-26): `apps/telos-docs` (React/TanStack Start/Tailwind) renders `ApiDocBundle` schema 1; `telos-doc-site::generate_bundle` projects it from PRESENTATION; `telos doc --format bundle|web`. Verified on `packages/parse` (16 symbols, schema-valid, built and viewed). Schema 1 limits: kind `declaration`, name-only signatures, implementations omitted. Pagefind, artifact-equivalence gate, incremental builds not done.
- T3–T8 not started.

## Run boundary

The authoring run that created this checkpoint was instructed to write the
program and both plans and to **stop at the end of P1**. P1 is done; P2 is
planned in detail and unstarted.

## Owner decisions (2026-10-26)

- **Scope: confirmed.** "Telosdoc website" is the generated static documentation site per package (`telos doc --format site`). Not a hosted service, not a marketing site.
- **`pulldown-cmark`: approved** as a workspace dependency (requirement `0.13.4`, locked at 0.13.5, no default features).
- **P2 plan amended** with the five P1 findings below; see "Amendments from P1" in the P2 plan. No P2 code existed when the amendment was recorded.

## Consultation and amendment (2026-10-27)

- **Structured signatures:** Use an independently rooted `TypeGraphV1` in
  PRESENTATION, with signature-owned mappings from stable API owners and
  role/ordinal to section-local graph IDs. Preserve declared facts and their
  basis separately from resolved or inferred facts and origins. Graph IDs are
  not semantic identities. Before source-free use, validate graph references,
  cycles, binders, roots, project admission, and cumulative allocation
  limits. The compiler's semantic graph and digests must remain independent of
  documentation retention. The selected-root isolation test passes; it does
  not prove the remaining validation or retention requirements. A focused
  compiler-artifact test also passes for graph decoding with a caller-owned
  allocation budget. Standalone graph decoding now checks graph-local indices
  and lambda kind/mode counts. It also checks binder references in closed
  lambda roots with bounded traversal and checks structural cycles across graph
  reference families. Focused malformed-graph and selected-root tests pass;
  PRESENTATION integration and full graph-validation acceptance remain open.
- **Stable API identity:** Use a distinct `PortableApiEntityRefV1` for API
  entities, signature targets, and relationship endpoints, composed only from
  existing stable artifact identity types. Keep documentation ownership
  separate; join both models through their shared canonical refs. Display names
  and route slugs are presentation fields, never identity. The artifact and
  semantic projection carry these refs for modules, declarations,
  callable/field/data members, variants, relationship endpoints, and signature
  targets. The bundle and frontend now route from stable keys across loaded
  package collections.
- **Trusted Universe source route:** The user chose to route the authorized
  `packages/universe` source root through the existing canonical Universe
  build/check path at the Archon boundary. Do not make semantic rules infer
  built-in authority from paths or make ordinary `ResolvedProjectId` packages
  masquerade as canonical Universe modules. Ordinary packages named
  `universe` keep the normal package route.

## Open items for the owner

1. **Cross-reference quality.** API and signature refs now reach the bundle and the React renderer resolves them through stable entity keys. Verify package-qualified routes after the static prerender connection issue is resolved. Authored Telosdoc prose links still follow a separate display-reference path and generate unresolved warnings in the Universe site.
2. **Current worktree.** Continuation is on local `main` at `23a38e316` with preserved uncommitted audit, package, semantic, artifact, and compiler changes. No new commit or push was requested.

## P1 findings that amend P2

- **Real-corpus links.** The one real package that compiles today with docs (`parse`, 16 declarations, 101/123 symbols documented) contains no `` [`…`] `` links, so presentation-level resolution is exercised only by synthetic and counter fixtures. P2 T4 cross-package resolution has no real corpus to validate against yet.
- **Page weight.** A synthetic 5,500-record section produced 528 files and 3.5 MB (about 6.6 KB per page before navigation). Applied to P2: `nav.json` plus loader is the primary design with a bounded static fallback (Amendments 1).
- **Generation speed.** 5,500 records generate in about 52 ms (release) / 157 ms (debug) on a loaded shared machine; generation is not the bottleneck, so P2 incremental regeneration is about avoiding writes and churn, not CPU.
- **`file://` in the built-in browser.** The pane renders `file://` pages as static snapshots without their stylesheet or navigation. P2 T3's `file://` search verification needs an HTTP server or a real browser; the JSON-in-JS index decision stands for real `file://` use but cannot be checked in the pane.
- **Compiler state.** `telogue` (prolog) and `measure` fail to compile at `d28420746` (call-shape and impl-member errors); `toml` needs `parse`. P2's two-dependency fixture must be built from `parse` plus a small purpose-written package, not from these.

## Baseline (recorded 2026-10-26)

```text
cargo test -p telos-doc -p telos-cli   (worktree, main d28420746)
  telos-cli tests/driver.rs   5 passed, 0 failed (148 s, loaded shared box)
  telos-cli tests/universe_edits.rs   1 ignored
  telos-doc tests/parse.rs    6 passed, 0 failed
```

No pre-existing failure in the two crates this program touches.

## Verification statement

The current P3 continuation state and next-agent handoff are recorded in
[ARTF004.C1.P3-continuation-handoff.md](ARTF004.C1.P3-continuation-handoff.md).

P1 is implemented and focused-tested; see
[ARTF004.C1.P1-walkthrough.md](ARTF004.C1.P1-walkthrough.md) for commands,
results, and limits. P2 navigation and search are implemented; its remaining
work was superseded by P3. Nothing here is
release-certified; the full workspace test suite was not run.

## Continuation verification (2026-10-27)

- `pnpm typecheck` passed. `pnpm build` completed client and server builds and prerendered 11 fixture pages. The earlier local connection failure did not recur; its cause remains unclassified. Multi-package rendering and browser review remain unverified.
- `RUSTFLAGS='' cargo check -p phalcom-compiler-artifact -p phalcom-semantic -p phalcom-core -p phalcom-modules -p archon -p telos-doc-site` passed.
- `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test presentation_test` passed all 7 tests after adding the missing member signature to the round-trip fixture.
- `RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic documentation::` ran 9 tests: 7 passed and 2 failed. The enum fixture expects declaration order, while `build_api_surface` sorts members by kind, side, anchor, and entity. The inheritance fixture checks the legacy `target` field; the superclass token now carries `target_entity`. Determine the intended ordering and update the tests or implementation against the plan without weakening the assertions.
- The existing semantic artifact type graph in `phalcom-compiler-artifact/src/semantic/type_store.rs` covers canonical types, rows, packs, projections, and lambdas. Assess whether it can support source-free PRESENTATION signatures and presentation isolation before choosing the portable type-expression representation. No representation change was made.

P3 remains `IN_PROGRESS` / `PARTIAL` / `FOCUSED_TESTED`; these results do not close its acceptance gates. The next work is to resolve the two semantic regressions, then complete the structured signature model and remaining handoff steps.

## Focused semantic stabilization (2026-10-27)

The API projection now preserves enum variant declaration order while sorting other members by stable keys. The inheritance test checks stable declaration identities, and the callable signature expectation includes the authored local parameter name. `RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic documentation::` passed all 9 tests. `pnpm test` passed all 7 frontend tests. These results supersede the two semantic failures recorded above.

The portable type-expression model, complete relationships and integrity validation, multi-package browser review, artifact regeneration, and Telogue baseline attribution remain open. The existing semantic type graph provides a possible reusable projection; its roots and dependencies must be assessed against presentation isolation and source-free publication before adoption. P3 remains `IN_PROGRESS` / `PARTIAL` / `FOCUSED_TESTED`.

## PRESENTATION integrity slice (2026-10-27)

Encoding now sorts top-level API symbols, signatures, relationships, and records independently of their input order. Signature token order and declaration-ordered enum variants are preserved. The decoder checks that a relationship target with a retained local identity uses that symbol's route; external identities may be absent locally or share a readable route. A permutation regression and local/external target cases pass in `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test presentation_test` (7 tests).

`RUSTFLAGS='' cargo test -p telos-doc-site --test acceptance` passed 38 tests; one measurement probe was ignored. The test fixture's duplicate target field was removed, and its stable-identity assertion was moved to the rich API fixture that publishes that identity.

These checks do not establish full owner and endpoint validation or the portable structured type model. The Universe artifact has not been regenerated after this slice. P3 remains `IN_PROGRESS` / `PARTIAL` / `FOCUSED_TESTED`.

## Project admission continuation (2026-10-27)

PRESENTATION project references are checked against local module projects and the module world's external-project inventory; session and source-artifact identities are rejected. The source-free package loader test passed with an unlisted signature target, the `Ignore` policy, and an admitted external target exercised through the loader. The presentation codec suite passed seven tests, including rejection of session and source-artifact identities even when the admission predicate accepts them.

Package projection currently adds presentation-discovered external projects to the identity inputs and module world. If presentation discovers a project absent from the other projections, that retry can change package identity and non-presentation sections across retention modes. The existing source-free fixture passes its retention comparison but does not exercise that case. Resolve and test this boundary before claiming general retention isolation or completing the structured graph.

P3 remains `IN_PROGRESS` / `PARTIAL` / `FOCUSED_TESTED`. Structured signatures, graph integration and closure, relationships, browser review, artifact regeneration, and the remaining acceptance gates are open.

The graph validator can now check explicit closed lambda roots while preserving nested binder context. The focused graph codec test passed. PRESENTATION root mappings and integration remain open.

## Presentation type graph integration (2026-10-27)

PRESENTATION now carries an optional, separately projected `TypeGraphV1` and explicit stable-owner/role/ordinal mappings. Its decoder validates graph structure, mapped root indices, retained owners, duplicate slots, graph-family compatibility, and directly rooted lambda binders under the shared allocation budget. Graph project admission streams the graph without retaining a second encoded copy. Package and Universe publication project declaration superclass, alias, generic-parameter, and generic-kind roots; known callable parameters and returns, known inferred returns, and known field and data-component types also enter the graph. Trait requirement roots come from the trait surface.

The focused semantic inheritance/generic fixture and all eight presentation codec tests pass. The source-free loader test passed with the expanded projection and verified that a callable parameter root survives loading without package source. The graph root model does not yet preserve all declared states, bases, evidence origins, parameter contracts, constraints, or complete entity families. Bundle rendering, retention isolation for presentation-only project discovery, and the remaining P3 gates remain open. The checked-in Universe artifact predates this wire change and requires regeneration.

Unresolved signature types no longer render as `Any`; they render as `_`, while explicit dynamic facts render as `Dynamic`. The focused distinction test and all nine semantic documentation tests passed. Structured fact states and origins remain open.
