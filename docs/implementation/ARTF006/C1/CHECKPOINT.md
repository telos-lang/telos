---
id: ARTF006.C1
program: ARTF006
kind: checkpoint
status: COMPLETE
completion: FULL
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
| [ARTF006.C1.P1](../ARTF006.C1.P1-luna-patch-grade-implementation-plan.md) | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | P1.1–P1.12 implemented; focused behavior gates and real-Universe acceptance pass. The subsequent AST full-range failure is resolved and the AST package passes; broader workspace tests remain incomplete with baseline failures. Formatting, build, and strict all-target Clippy pass; release certification remains unrun. |
| [ARTF006.C1.P2](ARTF006.C1.P2-stabilization-closure.md) | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | Exact runtime metadata binding and artifact type environments resolve `Complex<Int>`/`Complex<Float>`. Semantic import achieves exact ledger equality (delta 0 across all sub-stages) and N-1 fails closed. Enum variant source order is rooted under EnumContract, yielding byte-for-byte warm/cold artifact parity across Reassembled, Relowered, and Incremental modes. `committed_universe_artifact_is_current` passes. |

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
- Synthetic interpolation getters retain the full outer-string range required
  by TDR-0073. A parser-local `InterpolationSiteId` distinguishes sibling
  getters for backend attachment; semantic identity remains `ExpressionId`.
- Frontend routes consume the typed schema. Heavy graph layout stays behind
  the measured lazy worker path.
- Detached conformance methods bind exact `StableCallableRef` metadata idempotently
  and conflict-safely at VM materialization.
- Artifact template type recipes structurally encode parameter owners, preventing
  structural digest collisions across open parameters in runtime type environments.
- Enum variants and exact case templates are rooted in source declaration order
  under `CanonicalRootFamilyTag::EnumContract`, ensuring deterministic export
  and warm/cold byte identity across reassembled, relowered, and incremental builds.
- Semantic import uses uncached fingerprinting for derived conformance rules and
  evidence identity, preventing memo-table allocation leaks during artifact import.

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
| AST package regression | `phalcom-ast`, including all parser/integration tests | PASS | `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-ast` — 70 unit, 5 binary, 326 integration (1 ignored), and 14 trait-syntax tests passed after restoring full outer-string ranges and adding distinct parser-local getter sites. |
| AST recipe collision regression | Two generic interpolation getters sharing one outer range | PASS | `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-core --test core language::compiler_lowering::interpolated_generic_getters_keep_distinct_recipes_at_the_shared_outer_range -- --exact` — 1 passed; each emitted getter retained a distinct closed type recipe. |
| Workspace tests | Entire workspace, all targets | BASELINE_BLOCKED / INCOMPLETE | The initial AST failure is resolved. A later serialized `cargo test --workspace --all-targets --no-fail-fast` run was interrupted while the core integration target was running. Clean-predecessor checks reproduced unrelated allocation-census, S4 incremental-artifact, random-generator typing, contextual-realization, CLI diagnostic, and method-selector failures. No workspace pass is claimed. |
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
| P2 Gate G1: generic realization | Artifact-backed and source-bootstrap contextual realization | PASS | `RUSTFLAGS='' cargo test -p phalcom-core --test core generic_assumed_receiver_realizes_exact_complex_types` — 2 passed; verifies exact `Complex<Int>` and `Complex<Float>` realization without debug probes. |
| P2 Gate G2: semantic import allocation exactness | Full Universe semantic import ledger equality and N-1 rejection | PASS | `RUSTFLAGS='' cargo test -p phalcom-core --features allocation-diagnostics --test artifact-allocation full_universe_telosc_load_allocation_equality_and_n_minus_one` — semantic import exact check: ledger=327662748, observed=327662748, delta=0 across all sub-stages; N-1 section limit fails closed with 0 committed child debit. |
| P2 Gate G3: warm/cold presentation determinism | S4 incremental regressions across build dispositions | PASS | `RUSTFLAGS='' cargo test -p phalcom-core --lib s4_universe_warm_modes_match_cold` — 1 passed (275.81s); all artifact sections byte-for-byte identical across Reassembled, Relowered, and Incremental modes. |
| P2 Universe artifact sync | Fresh cold artifact freshness check | PASS | `RUSTFLAGS='' cargo test -p phalcom-core --test core committed_universe_artifact_is_current` — 1 passed; committed `artifacts/universe.telosc` matches the cold source build. |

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
- The full workspace test command remains incomplete. The former AST failure
  now passes both the full `phalcom-ast` package and the focused core recipe
  regression. The serialized workspace attempt was interrupted during core
  integration tests; clean-predecessor comparisons confirmed separate
  baseline failures in allocation accounting, S4 incremental artifact
  determinism, Universe random-generator typing, contextual realization, CLI
  diagnostics, and method-selector parsing. An earlier Archon docsite test
  failed only when its temporary local server could not be reached; its exact
  isolated rerun passed. Workspace build, formatting, and strict all-target
  Clippy passed.
- Release certification was not run. No release-complete claim is made.

## User-directed plan amendment

The user selected the test-scope amendment for the metaclass mismatch. Keep
the projection module-scoped and compare only `Base` and `Derived` in the
parity fixture. Assert the root `Object → Object class → Class` chain in the
full-Universe gate. Do not add hidden builtin symbols to a module-scoped
projection, which would risk duplicate package identities. The active plan's
P1.6 and P1.11 sections record this scope.

The user also selected preserving full-string interpolation ranges per
TDR-0073. Keep those public ranges and disambiguate generated getter recipes by
their parser-local `InterpolationSiteId`. The ID is attachment metadata only;
it does not replace `ExpressionId` or become a cross-file identity.

For P2 stabilization, the user ratified:
1. Preserving enum variant source order across presentation and metadata projections;
2. Preserving type-alias lambda binder spelling per use;
3. Extending artifact-only runtime diagnosis into artifact type environments.

## Active plan and next action

`ARTF006.C1.P1` and `ARTF006.C1.P2` are both complete as `IMPLEMENTED` / `FOCUSED_TESTED`.
Checkpoint `ARTF006.C1` is complete. All three stabilization objectives (generic
realization, semantic import allocation equality with N-1 rejection, and warm/cold
presentation determinism) are verified. Unrelated baseline failures in the full
loader stages and CLI/typing probes remain documented. Checkpoint is ready for
handoff or next program continuation.
