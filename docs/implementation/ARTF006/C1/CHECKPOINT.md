---
id: ARTF006.C1
program: ARTF006
kind: checkpoint
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
requires:
  - ARTF005.C1
---

# ARTF006.C1 — Semantic presentation reclosure

## Objective and ownership boundary

Reclose the compiler → `PRESENTATION` → doc bundle → React documentation path
on the consolidated `main` architecture. A semantic property flows from its
canonical compiler product into typed wire data, then into derived bundle
views and the UI without reparsing Telos text.

This checkpoint owns the rich portable presentation model, compiler-side
declaration/member/relationship projection, deterministic bundle indexes,
frontend schema and rendering convergence, targeted DOM verification, and
real-Universe acceptance. It does not change language semantics, runtime
metaclass behavior, or the compiler's canonical type graph.

## Post-consolidation reconciliation

The semantic-docsite branch previously implemented richer presentation types
(`PortableApiTargetV1`, a member-kind split, declaration shapes, and related
features). The merge retained the canonical presentation type graph but
consolidated identity into `PortableApiEntityRefV1`. ARTF006.C1.P1 extends that
model rather than restoring a parallel identity system. ARTF005.C1 remains the
record of predecessor work; this checkpoint owns the reclosure.

## Plan ledger

| Plan | Status | Completion | Verification | Outcome |
|---|---|---|---|---|
| [ARTF006.C1.P1](../ARTF006.C1.P1-luna-patch-grade-implementation-plan.md) | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | P1.1–P1.12 implemented; focused behavior gates and real-Universe acceptance pass. Workspace formatting, build, and strict all-target Clippy pass. The workspace test run reaches an unrelated AST parser failure; release certification remains unrun. |

## Delivery state

The user-directed `feat/telos-inspect` branch was fast-forwarded onto local
`main`, then deleted locally and from `origin` after confirming its commits
were contained in `main`. Consolidation commit `78b62d13d` is pushed to
`origin/main`; the user-directed all-changes commit included the staged Mosaic
manifest and three empty source/test placeholders. Follow-up stabilization was
also committed and pushed separately to `origin/main`.

## Established invariants

- `PortableApiEntityRefV1` is the sole portable identity for documentable,
  linkable, and graphable API entities. The removed `PortableApiTargetV1`
  model is not restored.
- `PresentationSectionV1` carries the canonical presentation type graph;
  documentation facts do not create a second semantic type store.
- Typed relationships are graph authority. Bundle reverse indexes and UI page
  views are derived from them.
- Semantic facts flow outward from compiler products. The bundle and renderer
  do not infer mutability, dispatch, declaration kind, or graph truth from
  rendered strings.
- A module-scoped projection contains only the requested module symbols.
  The parity fixture compares its selected `Base` and `Derived` symbols. The
  root `Object → Object class → Class` chain is checked by the fresh full-
  Universe gate.
- Every Class has its matching Metaclass presentation entity; Trait and Data
  do not. Metaclass symbols have no owned members. Class-side members keep one
  canonical identity on the Class and are reused by the metaclass page view.
- Universe artifact, bundle, references, search documents, and graph ordering
  are deterministic.
- Collection parsing upgrades references to symbols and members published by
  another included package from `external` to `collection`, preserving the
  defining package name. Duplicate stable identities across packages remain
  invalid.
- Frontend routes consume the typed schema. Heavy graph layout stays behind
  the measured lazy worker path.

## Stable interface and takeover map

| Surface | Owner |
|---|---|
| Portable identities, rich signatures, shapes, relationships, validation | `phalcom-compiler-artifact/src/presentation.rs` |
| Semantic references, provenance, signatures, declaration/member/relationship projection | `phalcom-semantic/src/api_surface.rs` and `phalcom-semantic/src/api_surface/` |
| Derived bundle indexes, references, search, and graph | `telos-doc-site/src/bundle.rs` |
| Bundle schema, semantic rendering, page anchors, search, and graph loading | `apps/telos-docs/src/schema/` and `apps/telos-docs/src/` |
| Runtime parity | `phalcom-core/tests/core/object_model/invariants.rs`; VM behavior remains owned by `VM::create_class` |

## Verification ledger

| Gate | Scope | Result | Evidence |
|---|---|---|---|
| Starting state | `feat/telos-inspect@90dca5b4e`, based on `main@38291f4d3` | PASS | Branch ancestry and worktree state inspected before implementation; the branch also contains the committed Telos inspect change `5678f3b8e`. |
| P1.1 compile closure | Core metaclass test and declaration-edge projection | PASS | `RUSTFLAGS='' cargo test -p phalcom-core --test core presentation_metaclass_edges_equal_the_runtime_metaclass_chain` — 1 passed. |
| Stage 1a: presentation wire | Rich presentation encoding and validation | PASS | `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test presentation_test` — 13 passed. |
| Stage 1b: artifact container | Required sections, schema versions, and container determinism | PASS | `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test container_test` — 19 passed. |
| Stage 2a: semantic documentation | Declaration/member/signature projection | PASS | `RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic documentation` — 12 passed. |
| Stage 2b: API surface | Focused API-surface invariants | PASS | `RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic api_surface` — 5 passed after final cleanup. |
| Stage 3: runtime parity | Selected `Base`/`Derived` module fixture | PASS | `RUSTFLAGS='' cargo test -p phalcom-core --test core presentation_metaclass_edges_equal_the_runtime_metaclass_chain` — 1 passed. Root Object edges are asserted separately by Stage 7. |
| Stage 4: bundle | Rust doc-site unit, acceptance, and hostile-input suites | PASS | `RUSTFLAGS='' cargo test -p telos-doc-site` — 45 unit, 39 acceptance, and 7 hostile-input tests passed; 1 ignored. |
| Stage 5a: formatting | Entire workspace | PASS | `cargo fmt --all -- --check` exits 0 after applying the workspace formatter. |
| Consolidated diagnostics regression | Formatting-only change to Telos inspect's diagnostics support | PASS | `RUSTFLAGS='' cargo test -p phalcom-diagnostics --test primitives` — 7 passed. |
| Consolidated Telos inspect regression | Formatting-only change to inspect implementation | PASS | `RUSTFLAGS='' cargo test -p telos-cli --test inspect_cli` — 12 passed. |
| Stage 5b: Clippy | Entire workspace, all targets, warnings denied | PASS | `RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings` exits 0 after the workspace lint fixes. |
| Stage 5c: Rust documentation | `telos-doc-site` rustdoc with warnings denied | PASS | `RUSTDOCFLAGS="-D warnings" cargo doc -p telos-doc-site --no-deps` exits 0. |
| Workspace build | Entire workspace, all targets | PASS | `RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets` exits 0. |
| Workspace tests | Entire workspace, all targets | BASELINE_BLOCKED | Archon diagnostics passed (3) and the serialized vertical suite passed (14). The run then stopped in `phalcom-ast` at `parser::interpolated_string_synthetic_getters_use_outer_range` (325 passed, 1 failed, 1 ignored); its test and implementation files were untouched by this consolidation. |
| Archon docsite test isolation | Shared `apps/telos-docs/dist/client` output | PASS | Concurrent docsite integration builds shared one Vite output directory. The tests now share a private mutex around builds; all 14 vertical tests passed. |
| UUID diagnostics regression | Archon package build behavior | PASS | `RUSTFLAGS='' cargo test -p archon --test diagnostics uuid_build_accepts_private_component_accessors -- --exact` — 1 passed; the prior test expected a compiler error for already-correct private accessors. |
| Stage 6a: frontend tests | Schema, graph, routes, semantic rendering, and DOM behavior | PASS | `corepack pnpm@10.30.1 test` — 68 passed, including collection reference availability, keyboard access, hover/focus cards, storage facts, and variant-field anchors. |
| Stage 6b: frontend typecheck | Application and verification-script types | PASS | `corepack pnpm@10.30.1 typecheck` — `tsc --noEmit` passed. |
| Stage 6c: frontend production build | Static production build and Universe prerender | PASS | `TELOS_DOCS_BUNDLE=/tmp/artf006-universe-bundle/api-docs.json corepack pnpm@10.30.1 build` completed and prerendered the Universe pages. |
| Stage 7a: Universe artifact | Fresh canonical Universe artifact generation | PASS | `RUSTFLAGS='' cargo run -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc --fresh --plain` exited 0. |
| Stage 7b: Universe bundle | Convert the fresh artifact to the doc bundle | PASS | `RUSTFLAGS='' cargo run -p telos-cli --bin telos -- doc artifact artifacts/universe.telosc --format bundle --output /tmp/artf006-universe-bundle/final-api-docs.json --plain` exited 0. |
| Stage 7c: real-data assertions | Schema and ARTF006 Universe assertions | PASS | `corepack pnpm@10.30.1 verify:universe /tmp/artf006-universe-bundle/final-api-docs.json` passed, including Object class inheritance from Class, Object class `InstanceOf` Metaclass, and `Object → Object class`. Metrics: 24,062,532 bytes, 401 symbols, 2,785 references, 2,533 search documents, 406 graph nodes, and 1,637 edges. |
| Stage 7d: bundle determinism | Two bundle generations from the same artifact | PASS | The final JSON and the second JSON compared byte-identically with `cmp`. |
| P1.12: performance and chunk measurements | Universe graph, worker, bundle, and JS chunks | PASS | Measurements are recorded below and in the walkthrough. Heavy graph layout is absent from ordinary API page chunks. |

## Performance and determinism baseline

- Universe bundle: 24,062,532 bytes; 401 symbols; 2,785 references; 2,533
  search documents; 406 graph nodes; 1,637 graph edges.
- Bundle generation from the same fresh artifact produced byte-identical
  outputs.
- Local graph layout: Universe graph median 2.38 ms. A 4,536-node synthetic
  graph took 34.97 ms; a 6,048-node, 25,360-edge synthetic graph took 67.96 ms.
  The worker threshold is 6,048 nodes, selected around the measured 50 ms
  main-thread budget.
- Browser worker probe: first cold startup 126.6 ms and first two-node layout
  29.1 ms. Reload startup samples were 63.4, 46.9, and 45.1 ms; median 46.9
  ms.
- JavaScript chunks: entry 386,308 bytes (122,560 gzip); ordinary API route
  579 bytes; package API route 660 bytes; type-system route chunks 1,252 and
  1,078 bytes; lazy explorer component 11,905 bytes; graph layout chunk 6,005
  bytes; separate ELK worker 1,595,334 bytes.
- These are local measurements, not production telemetry or release
  certification.

## Deferred verification
- The workspace test command did not complete successfully because of the
  unrelated AST parser failure recorded above. A predecessor comparison was
  not run. Workspace build, formatting, and strict all-target Clippy passed.
- Release certification was not run. No release-complete claim is made.

## User-directed plan amendment

The user selected the test-scope amendment for the metaclass mismatch. Keep
the projection module-scoped and compare only `Base` and `Derived` in the
parity fixture. Assert the root `Object → Object class → Class` chain in the
full-Universe gate. Do not add hidden builtin symbols to a module-scoped
projection, which would risk duplicate package identities. The active plan's
P1.6 and P1.11 sections record this scope.

## Active plan and next action

`ARTF006.C1.P1` is complete as `IMPLEMENTED` / `FOCUSED_TESTED`. All named
focused behavior gates, real-Universe checks, workspace formatting/build, and
strict workspace Clippy pass. Workspace tests are baseline-blocked by the AST
parser failure above; release certification remains unrun. The local and
remote consolidation is complete; no successor plan is defined.
