# ARTF004.C1.P3 audit execution log

Updated 2026-10-27 while continuing work on `main` at `23a38e316`.

The full audit and its requirements are recorded in
[`ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md`](ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md).
For current continuation priorities and exact next steps, see
[`ARTF004.C1.P3-continuation-handoff.md`](ARTF004.C1.P3-continuation-handoff.md).
This log tracks implementation and focused verification without replacing the
checkpoint or the audit.

## Scope and priority

The accepted task is to preserve the audit in the repository, address its
requirements, and make the toolchain Universe build and publish its own
Telosdoc site. Manifest authority remains tied to the compiler's canonical
Universe root. Ordinary packages named `universe` are accepted when they use a
distinct namespace. Archon now routes the trusted source root through canonical
Universe check/build. The checked-in artifact and Rust-rendered site have been
regenerated and verified after the stable API identity payload changes.

The audit's contract is V1-only: no compatibility obligation exists for an
older `PRESENTATION` representation. Implementation should therefore make the
rich representation canonical rather than retain records-only and rich paths.

## Verification ledger

| Check | State | Result |
|---|---|---|
| `universe` package name behavior | PASS | `ordinary_package_name_may_be_universe` passes in `phalcom-modules`; Archon graph loading accepts the ordinary manifest; `target/debug/archon check --toolchain . --manifest-path target/universe-ordinary-name-check/Archon.toml` reports no errors. |
| Archon documentation identity | PASS | A focused unit test confirms ordinary `universe@0.2.0` roots still include toolchain `universe@0.1.0`, duplicate name/version route keys do not add a second bundle, compiler-builtin roots are recognized by manifest authority, and `--no-universe` suppresses addition. |
| Archon formatting and focused regressions | PASS | `cargo fmt -p archon -- --check`; vertical graph test: 1 passed; documentation identity unit test: 1 passed. `RUSTFLAGS='' cargo build -p archon --bin archon` passed. |
| Stable API identity | IMPLEMENTED / UI END-TO-END OPEN | `PortableApiEntityRefV1` accompanies symbols, members, relationship endpoints, and signature-token targets. The bundle emits `targetEntityKey`; the frontend resolves those keys across loaded package bundles and constructs package-qualified API routes. External project closure includes token targets. |
| Stable API identity verification | IMPLEMENTED / UI END-TO-END OPEN | `RUSTFLAGS='' cargo check -p phalcom-compiler-artifact -p phalcom-semantic -p telos-doc-site` passed. The fresh Universe bundle has 2,031 stable signature targets; 1,682 resolve to retained pages in the bundle. Its three semantic body references also resolve to stable entity keys. React runtime routing remains unverified; TypeScript checking passes. |
| Semantic type signature projection | IMPLEMENTED / FOCUSED COMPILE PASS | Common applied, union, tuple, and callable types are recursively emitted as signature spans with per-nominal stable targets. Callable signatures preserve local/external parameter spellings and rest mode; generic superclass applications and non-lambda alias RHS forms are included. `RUSTFLAGS='' cargo check -p phalcom-semantic` passed. A dedicated portable type-expression tree, generic-lambda alias bodies, full source-owned declared/inferred facts, and regression tests remain open. |
| API documentation composition | IMPLEMENTED / BUNDLE GENERATED | The API bundle joins documentation records to modules, symbols, and members by stable owner identity. It emits parameter/type-parameter docs, returns, raises, examples, `@see`, and stable-key semantic Markdown links. `cargo check -p telos-doc-site` passed; the fresh Universe bundle generated with 2,046 symbol/member/module identity keys and three resolved semantic body links. The Universe source has no retained directive/example rows to exercise those fields; React runtime rendering remains unverified. |
| Member documentation rendering | IMPLEMENTED / STATIC PRERENDER OPEN | Shared React components display member examples with language/checking-mode labels and render member `@see` links through stable entity keys. `pnpm typecheck` and client/server production compilation pass; static prerender failed when its crawler could not connect to the local server. No browser review or test suite ran. |
| Focused variadic alias semantic test | PASS | `cargo test -p phalcom-semantic --test semantic ordinary_variadic_data_rejects_remainder_syntax_with_user_diagnostic -- --nocapture`; expected `AnnotationUnsupported` diagnostic, with no publication failure. |
| Public member visibility regression | PASS | Nine focused documentation tests pass after filtering fields and callables by semantic visibility under Public retention. |
| Overloaded selector anchor regression | PASS | The same nine focused tests pass; callable anchors now include complete selectors. |
| Telosdoc focused semantic module | PASS | `cargo test -p phalcom-semantic --test semantic semantic::documentation:: -- --nocapture`: 9 passed, 0 failed. |
| Universe artifact presentation regression | INTERRUPTED | The test-profile build took 12m32s; the single canonical bootstrap case then ran for 11 minutes without output. It was stopped near the 8.59 GB cgroup limit while another Universe build was active. Artifact-level checks below independently pass. |
| Universe `PRESENTATION` projection | PASS | `cargo check -p phalcom-core` passed with public Universe API/docs projection and preservation through full artifact lowering. |
| `artifacts/universe.telosc` | PASS | Fresh build through `RUSTFLAGS='' cargo run -p telos-cli --bin telos -- universe build --state packages/universe/.telos --output artifacts/universe.telosc --fresh`; `target/debug/telos verify artifacts/universe.telosc` reports a valid six-section artifact with `PRESENTATION` schema 1. |
| Universe static site | PASS WITH WARNINGS | `target/debug/telos doc artifact artifacts/universe.telosc --format site --output target/artf004-c1-p3-universe-site` wrote 382 files; `target/debug/telos doc check-site target/artf004-c1-p3-universe-site` passed. The record-based static renderer still reports many authored prose references as unresolved. |
| Universe source check | PASS | After rebuilding Archon, `target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml` reported `checked universe 0.1.0: no errors` through the canonical Universe route. |
| React renderer build | PARTIAL | Existing local dependencies support `pnpm typecheck` and client/server production compilation. `pnpm build` then failed during prerender because its crawler could not connect to the local server. The earlier frozen install had rejected locked `unplugin@3.5.0` under the active minimum-release-age policy; no new installation was attempted. |

## Findings carried forward

- API symbols, members, relationship endpoints, and signature-token targets
  carry stable typed refs in PRESENTATION. The bundle exports them as opaque
  entity keys; the renderer resolves those keys against the loaded package
  collection and leaves missing targets unlinked.
- Public retention filters member visibility from semantic visibility tables.
- Callable member anchors use complete selectors; focused semantic regressions
  pass for overloaded selectors.
- The API bundle now joins retained directive/example/reference records to
  stable API owners, including stable entity targets in semantic Markdown.
  Coverage is compile-checked and the Universe bundle regenerated, but the
  Universe records do not exercise directives/examples. TypeScript checking
  and client/server compilation pass; static prerender and browser verification
  remain open.
- A dedicated `ApiTypeExpr`, source-faithful declared/inferred signature model,
  generic-lambda alias RHS, complete API entity coverage, conformance
  witness/origin edges, full endpoint/owner validation, static prerender, and
  browser review remain open as described in the audit handoff. The previous
  dependency install was blocked by the configured release-age policy, though
  existing local dependencies now support typechecking and bundle compilation.
- The static Universe site passes local path and anchor checks, but authored
  prose links remain unresolved and no full multi-package React site has been
  verified.

Update this ledger as each focused test is run and each finding is fixed,
verified, or explicitly deferred.

The checked-in `artifacts/universe.telosc` now contains current typed API refs,
recursive signature spans, and API relationships and passed container
verification. Its bundle and 382-file Rust-rendered site were regenerated; the
site passed `check-site`.

## Package stabilization matrix (continuation)

The user also requested build/run verification for the following Telos
packages. Each command must stay targeted to one package and its runtime test
target; update results as they finish.

| Package | State | Result |
|---|---|---|
| `slotmap` | RUNTIME PASS | Fresh Archon build followed by the runtime target: 3 passed, including the imported generic assertion identity regression. |
| `nanoid` | RUNTIME PASS | Fixed inaccessible test members and typed-ID fixture, returned `Option<String>` from `Bytes.utf8`, and replaced overflowing `Bytes` distribution counters with `List<Int>`; runtime target: 6 passed. |
| `uuid` | RUNTIME PASS | Corrected data-field accesses, imported `ArgumentError`, supplied `List<Int>` context for byte literals, and migrated the harness; runtime target: 9 passed. |
| `parse` | RUNTIME PASS | Runtime target: 13 passed. |
| `snowflake` | RUNTIME PASS | Corrected data-field accesses and imports, supplied `List<Int>` context, migrated the harness, and clarified equality use; runtime target: 3 passed. |
| `telogue` (`prolog` manifest name) | CHECK FAIL / DEFERRED | Mutable constructor diagnostics are gone. Remaining diagnostics: `sequence.ph` unresolved `nodes` and underconstrained `self.empty`/`count` plus `DynamicMessageSend` match coverage; `term-order.ph:114` returns `LogicList::Nil` where `Unit` is required. Not runtime-tested. |
| `toml` | RUNTIME PASS | Runtime target: 9 passed. |
| `numerics` | CHECK PASS / RUNTIME NOT AVAILABLE | Replaced true division with integer floor division for the heap start index; `target/debug/archon check --toolchain . --manifest-path packages/numerics/Archon.toml` reports no errors. Its manifest declares no test target. |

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

## Structured graph prerequisites (2026-10-27)

An architectural consultation selected a separate PRESENTATION-owned
`TypeGraphV1` with explicit structured signature roots. The plan amendment
records the identity, retention, validation, and source-free requirements.
`RUSTFLAGS='' cargo test -p phalcom-semantic --lib independently_selected_type_graphs_do_not_include_other_roots`
passed one test. `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --lib graph_decode_charges_the_callers_shared_budget`
passed one test after adding a caller-budgeted graph decoder and an encoder
that inventories graph project references. The test covers one nominal project;
it does not prove complete external-project admission. The decoder still does
not validate graph references, cycles, or binders. Signature roots, projection,
closure, and source-free rendering remain unimplemented.

The type graph now provides a separate index-validation pass covering its
graph-local reference families. Standalone graph decoding now invokes that
pass and checks lambda kind/mode counts. The focused compiler-artifact test
passed for valid references, malformed indices, shared budget accounting, and
failed-decode rollback. The selected-root semantic test also passed after
round-tripping its projected graph through the decoder. PRESENTATION does not
yet carry the graph. Standalone decoding also validates binder references in
closed lambda roots with bounded traversal; focused tests cover valid nested
binders, out-of-scope references, and a scoped lambda cycle. Cycle validation
outside scoped lambda bodies remains open.

Scoped binder validation now memoizes completed node and binder-context pairs;
a focused shared-subgraph case passes under a small work limit. A preliminary
owner audit found that inherited surface members can carry their declaring
owner rather than the displayed page owner. Do not enforce direct owner
equality without accounting for member origin.

Standalone decoding rejects cycles in arrow-kind references using an iterative
bounded traversal. The focused graph test covers a shared valid kind and a
self-cycle. A later cross-family cycle pass now uses the same indexed reference
visitor as bounds validation; a type-to-row-to-type cycle is rejected. The
selected-root semantic graph round-trip and focused codec test passed. Full
graph-validation acceptance and PRESENTATION integration remain open.

Record types and record-row arguments now render from semantic row fields and
tails, retaining nominal link targets instead of exposing a process-local row
ID. The focused row-signature regression passed, as did the nine semantic
documentation tests. This remains a token projection, not the required
structured signature graph.

The source-free package loader test passed with an unlisted target and an admitted dependency target. The loader checks PRESENTATION identities against local module projects and the module world's external-project inventory while the `Ignore` policy returns before decoding either section. The seven presentation codec tests passed, including rejection of session and source-artifact project identities when the admission predicate accepts them.

The package builder includes presentation-discovered projects in identity inputs and module-world projection. The current retention comparison does not establish isolation when presentation is the only projection to discover a project. This case needs a discriminating test and a resolution consistent with presentation-only authority before graph closure is considered complete.

The portable graph binder validator now accepts explicit closed lambda roots in addition to lambdas reached through type nodes. It validates root indices and keeps nested lambdas in their enclosing binder context. The focused `graph_decode_charges_the_callers_shared_budget` test passed with a direct root, an invalid independently rooted nested lambda, and an out-of-range root. PRESENTATION does not yet call this API or carry root mappings.

PRESENTATION now encodes the separate type graph and stable-owner/role/ordinal root mappings. Decoder tests cover round-trip, root ownership, index and graph-family mismatch, duplicate slots, direct lambda binder validation, graph project admission, and allocation rollback. The eight presentation codec tests passed. The semantic inheritance and generic-signature fixture passed after trait requirements were sourced from the trait surface, including declared parameter and return roots. Package and canonical Universe producers use the graph projection. The package source-free test passed with callable and field projection; it asserts that a callable parameter root survives loading after source removal. The existing Universe artifact is stale after the in-place wire change.

Unresolved declaration and callable parameter types now render as `_`; explicitly dynamic types render as `Dynamic`. This avoids publishing an unresolved fact as the concrete type `Any`. The focused distinction test passed, and the semantic documentation suite passed all nine tests.
