---
id: ARTF006.C1.P1
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# ARTF006.C1.P1 walkthrough

## Objective and outcome

The plan reclosed the compiler-to-docsite semantic presentation path. The
compiler publishes typed facts about declarations, members, signatures,
references, and relationships. The site bundle derives navigation, reference,
search, and graph views. The frontend consumes those products and keeps large
graph layout behind a worker.

The plan is `IMPLEMENTED`. Focused behavior, frontend, and real-Universe gates
passed. Workspace formatting, all-target build, and strict all-target Clippy
also pass. A later focused follow-up resolved the AST parser failure while
preserving the accepted full-string range contract. The broader workspace test
command remains incomplete and baseline-blocked, so verification remains
`FOCUSED_TESTED`; release certification was not run.

## Architecture and files

- `phalcom-compiler-artifact/src/presentation.rs` defines PRESENTATION schema
  v2, canonical entity identities, semantic declaration/member kinds,
  structured signatures, references, declaration shapes, relationship kinds,
  and validation rules. The container validates the v2 section version.
- `phalcom-semantic/src/api_surface.rs` and its `api_surface/` modules project
  references, provenance, declarations, members, semantic signatures, and
  relationships from compiler-owned products.
- `phalcom-core/src/modules/` and the package documentation tests carry the
  rich presentation through artifact loading and validation. The object-model
  parity regression compares runtime and typed presentation identities.
- `telos-doc-site/src/bundle.rs` derives indexes once, resolves canonical
  references, emits search documents, builds graph data, and materializes
  metaclass pages using class-side member identities.
- `apps/telos-docs/src/` validates schema v2, renders semantic token roles and
  typed relationships, preserves variant-field ownership and anchors, adds
  component-level DOM coverage, classifies cross-package references from the
  resolved collection, and isolates ELK graph layout in its lazy worker path.
- `apps/telos-docs/scripts/verify-universe-bundle.ts` checks real Universe
  bundle invariants, including Object's metaclass chain.

## Invariants established

- `PortableApiEntityRefV1` remains the sole portable entity identity; the
  discarded `PortableApiTargetV1` model is not restored.
- The presentation type graph remains canonical. Bundle indexes are derived
  views, and relationships are graph authority.
- Declaration and member kinds, dispatch side, mutability, type provenance,
  references, and graph facts come from semantic products rather than string
  parsing in the bundle or React renderer.
- Product and sum declarations use Data shapes. Variant fields retain their
  typed Variant parent and stable page anchors.
- Metaclass symbols have no owned members. Class-side members remain on their
  Class symbol and are reused on the metaclass page without identity cloning.
- Module-scoped projections do not gain hidden builtin symbols.

## User-directed scope amendment

The initial parity attempt exposed that a module-scoped `build_api_surface`
does not contain the canonical Object source symbol. Adding an Object-root
relationship there violated projection validation because its source was
outside the selected API symbols. The user chose to preserve projection
ownership: the fixture compares Base and Derived, while the full-Universe
gate checks `Object → Object class → Class`, including `InstanceOf` Metaclass.
No hidden builtins are added to package projections.

## Focused verification

| Gate | Command or evidence | Result |
|---|---|---|
| Presentation wire | `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test presentation_test` | 13 passed |
| Artifact container | `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test container_test` | 19 passed |
| Semantic documentation | `RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic documentation` | 12 passed |
| API surface | `RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic api_surface` | 5 passed after final cleanup |
| Runtime/presentation parity | `RUSTFLAGS='' cargo test -p phalcom-core --test core presentation_metaclass_edges_equal_the_runtime_metaclass_chain` | 1 passed |
| Site bundle | `RUSTFLAGS='' cargo test -p telos-doc-site` | 45 unit, 39 acceptance, and 7 hostile-input tests passed; 1 ignored |
| Diagnostics rendering regression | `RUSTFLAGS='' cargo test -p phalcom-diagnostics --test primitives` | 7 passed after the renderer refactor |
| Telos inspect regression | `RUSTFLAGS='' cargo test -p telos-cli --test inspect_cli` | 12 passed after sorting and lifetime lint fixes |
| Telosdoc parser regression | `RUSTFLAGS='' cargo test -p telos-doc --test parse` | 7 passed after directive range cleanup |
| Frontend DOM and schema tests | `corepack pnpm@10.30.1 test` in `apps/telos-docs` | 68 passed, including cross-package collection references |
| Frontend typecheck | `corepack pnpm@10.30.1 typecheck` in `apps/telos-docs` | Passed after the final verifier-script change |
| Frontend production build | `TELOS_DOCS_BUNDLE=/tmp/artf006-universe-bundle/api-docs.json corepack pnpm@10.30.1 build` | Build and Universe prerender passed |
| Rust lint | `RUSTFLAGS='' cargo clippy -p phalcom-compiler-artifact -p phalcom-semantic -p telos-doc-site -p telos-doc --all-targets` | Exit 0 with existing warnings; new projection warnings were corrected |
| Rust documentation | `RUSTDOCFLAGS="-D warnings" cargo doc -p telos-doc-site --no-deps` | Passed |
| Fresh Universe artifact | `RUSTFLAGS='' cargo run -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc --fresh --plain` | Passed |
| Universe bundle | `RUSTFLAGS='' cargo run -p telos-cli --bin telos -- doc artifact artifacts/universe.telosc --format bundle --output /tmp/artf006-universe-bundle/final-api-docs.json --plain` | Passed |
| Real-Universe assertions | `corepack pnpm@10.30.1 verify:universe /tmp/artf006-universe-bundle/final-api-docs.json` | Passed, including Object metaclass assertions |
| Bundle determinism | Generate the bundle twice from the same artifact and compare with `cmp` | Byte-identical |

The Universe bundle measured 24,062,532 bytes, with 401 symbols, 2,785
references, 2,533 search documents, 406 graph nodes, and 1,637 graph edges.
Graph layout measured 2.38 ms median for the Universe graph, 34.97 ms for a
4,536-node synthetic graph, and 67.96 ms for a 6,048-node / 25,360-edge
synthetic graph. The worker threshold is 6,048 nodes. Browser worker startup
had a 46.9 ms median across reload samples; the first cold startup measured
126.6 ms. Chunk sizes and the remaining performance details are in
[CHECKPOINT.md](CHECKPOINT.md).

## Workspace quality follow-up

The workspace format check and strict Clippy gate pass:
`cargo fmt --all -- --check` and
`RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings`.

The Clippy cleanup replaces index-based table iteration with column/width
iteration, carries tree-render state in a private renderer, passes directive
source spans as a range, scopes decoder borrows before allocation-budget
commit, uses a named documentation projection result, moves semantic tests
after production items, uses descending sort keys, removes an unused lifetime,
and removes a needless borrow. Focused regressions for the affected packages
passed.

The later all-target workspace build passed:
`RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets`. The
full workspace test run passed all 14 Archon
vertical tests after a test-only mutex serialized builds that share the Vite
app's `dist/client` output. Archon's three diagnostics tests also passed after
replacing a stale UUID compiler-error expectation with the current successful
build behavior. The workspace test command then stopped at
`phalcom-ast`'s `parser::interpolated_string_synthetic_getters_use_outer_range`
(325 passed, 1 failed, 1 ignored). The follow-up below resolved that failure.
Release certification remains unrun.

## AST full-range follow-up

The test failure exposed a real contract mismatch. TDR-0073 requires
interpolation-generated `toString` getters to retain the full outer-string
range. Narrowing each getter to its interpolation hole avoided collisions in
range-keyed recipe lookup, but violated that accepted range contract.

The parser now gives each synthetic getter a nonzero, parser-local
`InterpolationSiteId` while retaining the outer-string range. Semantic
`ExpressionId` remains the semantic identity. The compiler uses the extra ID
only to attach call-environment and invocation-lowering products to the right
synthetic getter. Ordinary source expressions continue to use their exact
source ranges.

The parser regression checks both the shared outer range and distinct sibling
site IDs. The core generic-getter regression compiles `Box<Int>` and
`Box<String>` in sibling interpolation holes and confirms that both emitted
calls keep separate closed type recipes.

| Gate | Command | Result |
|---|---|---|
| AST package | `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-ast` | 70 unit, 5 binary, 326 integration (1 ignored), and 14 trait-syntax tests passed |
| Parser range/site regression | `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-ast --test integration parser::interpolated_string_synthetic_getters_use_outer_range -- --exact` | Passed |
| Generic recipe regression | `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-core --test core language::compiler_lowering::interpolated_generic_getters_keep_distinct_recipes_at_the_shared_outer_range -- --exact` | 1 passed |
| Workspace test continuation | `RUST_TEST_THREADS=1 RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets --no-fail-fast` | Interrupted during core integration tests; clean-predecessor checks confirmed unrelated baseline failures. |

## Follow-up

The requested branch consolidation is complete. The local and remote
`feat/telos-inspect` refs were deleted after confirming they had no commits
missing from `main`. Consolidation commit `78b62d13d` and the follow-up
stabilization commit are pushed to `origin/main`. The user-directed
all-changes commit included the staged Mosaic manifest and three empty
source/test placeholders. No successor plan is defined. The next stabilization
work should start from one of the clean-baseline failure clusters recorded in
[CHECKPOINT.md](CHECKPOINT.md).

## Final review

The author performed a read-only self-review of the source, schema, bundle,
frontend, and test changes because the user prohibited delegation. No
Critical or Important implementation findings remained after the collection
reference-state gap was fixed and covered by the new failing-then-passing
regression. Workspace format, build, and strict Clippy gates pass. The
workspace test gate remains incomplete for the baseline failures above; the
AST failure named in the original closeout is resolved. Release certification
remains outside this closeout.
