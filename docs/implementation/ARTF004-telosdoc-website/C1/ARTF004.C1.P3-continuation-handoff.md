# Continuation handoff: Telosdoc audit and package stabilization

Updated 2026-10-27 on `main`, starting from `23a38e316`. The checkout has
intentional uncommitted package, compiler, artifact, and audit-record changes.
Preserve them and review the current diff before editing.

## Status

Continue `ARTF004.C1.P3` and its full audit in
[`ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md`](ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md).
P3 remains `IN_PROGRESS` / `PARTIAL` / `FOCUSED_TESTED`. Package runtime checks,
ordinary `universe` package-name acceptance, and artifact-backed Universe site
generation have advanced, but the Telosdoc 2.0 acceptance criteria are not
complete.

## Completed in this continuation

- Rebuilt Archon and ran focused package runtime targets: `slotmap` 3 passed,
  `nanoid` 6 passed, `uuid` 9 passed, `parse` 13 passed, `snowflake` 3 passed,
  and `toml` 9 passed. Causes and package fixes are recorded in the execution
  log.
- `numerics` now passes `archon check`; its heap start index uses exact integer
  floor division. Its manifest declares no test target.
- Captured the remaining `telogue` check failures: unresolved sequence typing
  and match coverage, plus a return-type mismatch. Its runtime target did not
  run.
- Confirmed an ordinary package named `universe` with namespace
  `example_universe` passes manifest parsing, Archon graph loading, and a
  focused `archon check`. Archon documentation now identifies the compiler
  Universe by manifest authority and avoids duplicate name/version route keys.
- Routed the trusted `packages/universe` manifest through canonical Universe
  check/build at the Archon boundary. A fresh Archon build succeeded, and
  `archon check --toolchain . --manifest-path packages/universe/Archon.toml`
  reports no errors. Ordinary `universe` packages remain on normal planning.
- Added stable entity refs to signature-token targets as well as API symbols,
  members, and relationship endpoints. The site bundle emits
  `targetEntityKey`, and the frontend resolves it across the package collection
  to package-qualified API routes. External project closure includes signature
  targets.
- Improved semantic signature projection: applied, union, tuple, and callable
  types preserve their visible shape as token spans with stable links for
  nominal components. Callable parameters retain local/external names and rest
  modes; generic superclass applications and non-lambda alias RHS forms are
  included. Member arrays and conformance display lists are sorted
  deterministically.
- Joined retained documentation records into the API bundle by stable owner
  identity. Parameters, type-parameter descriptions, returns, raises,
  examples, `@see`, and semantic Markdown references now survive the rich API
  path. The frontend schema and routes accept those fields; directives render
  with stable entity navigation.
- Added shared React rendering for example language/checking modes and
  references on symbol and member pages. Member examples and `@see` rows were
  in the bundle but had not appeared in the member list.
- `pnpm typecheck` passes. `pnpm build` compiled client and server bundles,
  then failed during prerender when the crawler could not connect to its local
  server. No browser check or test suite ran.
- Bounded PRESENTATION API table counts before allocation and added local
  validation for empty/duplicate identities, duplicate anchors, signature
  references, and relationship source identity. Full cross-family endpoint
  validation is still open.
- Rebuilt `artifacts/universe.telosc` from canonical source. `telos verify`
  reports a valid six-section artifact with `PRESENTATION` v1.
- Regenerated the Universe API bundle: 2,046 module/symbol/member identities,
  2,031 signature target keys (1,682 resolve to retained pages), and three
  semantic body links resolved to stable identities.
- Regenerated the Rust-rendered Universe site from that artifact: 382 files
  written and `telos doc check-site` passed. The generated Universe bundle
  still produces authored-prose unresolved warnings in the record-based static
  renderer.
- `RUSTFLAGS='' cargo check -p phalcom-semantic -p telos-doc-site` passed after
  these changes. Existing React dependencies support typechecking and
  client/server compilation, but the static prerender does not complete because
  its crawler cannot connect to the local server.

## Open acceptance work

1. Complete the remaining semantic API slice: define the portable type
   expression tree; preserve source-owned declared/inferred return facts and
   generic bounds; render generic-lambda alias RHS; and audit missing entity
   families, conformance witnesses, and member origins.
2. Finish PRESENTATION validation and prove it with focused round-trip and
   malformed-input coverage. Current decoding bounds API arrays and validates
   local duplicates/signature refs, but relationship targets, member-owner
   consistency, and canonical sequence ordering need completion.
3. Verify package-qualified signature, prose, directive, and example rendering
   in a React multi-package build. Shared symbol/member renderers now display
   examples and `@see` references. Typechecking and client/server compilation
   pass; static prerender and browser review remain open. The static renderer's
   authored-prose warnings remain open.
4. Finish the presentation and distribution gates after the data contract is
   stable: semantic code highlighting and wrapping, accessibility/responsive
   review, and removing Node/pnpm from the Archon documentation runtime.
5. Decide whether to repair the remaining `telogue` check failures as part of
   this checkpoint or defer them as package blockers; baseline attribution has
   not been established.
6. Update the checkpoint and execution log after each coherent gate. Do not
   mark P3 complete until the required acceptance tests in the audit pass.

## Verification boundaries

- The focused Archon regression passed:
  `RUSTFLAGS='' cargo test -p archon --test vertical ordinary_package_named_universe_loads_in_archon -- --nocapture`.
- The focused Archon documentation identity test passed:
  `RUSTFLAGS='' cargo test -p archon --lib universe_documentation_composition_uses_authority_and_renderer_key -- --nocapture`.
- `target/debug/archon check --toolchain . --manifest-path target/universe-ordinary-name-check/Archon.toml` reported no errors for the ordinary `universe` package probe.
- `cargo fmt -p archon -- --check` passed.
- `RUSTFLAGS='' cargo test -p phalcom-modules --test manifest_authority ordinary_package_name_may_be_universe -- --nocapture` passed.
- `RUSTFLAGS='' cargo check -p phalcom-compiler-artifact -p phalcom-semantic -p telos-doc-site` passed after adding stable signature targets.
- `RUSTFLAGS='' cargo build -p archon --bin archon` passed. The canonical Universe Archon check reported no errors.
- `target/debug/telos universe build --state packages/universe/.telos --output artifacts/universe.telosc --fresh` completed; `target/debug/telos verify artifacts/universe.telosc` passed.
- The Universe artifact bundle serialized stable signature target keys; the Rust-rendered site wrote 382 files and `target/debug/telos doc check-site target/artf004-c1-p3-universe-site` passed.
- No workspace-wide test or release gate was run.
- A previous dependency installation was blocked by the configured release-age
  policy. Existing local dependencies now support typechecking and bundle
  compilation; static prerender still fails at its local crawler connection.
- Do not overlap heavyweight Universe builds; previous attempts approached the
  8.59 GB cgroup memory limit.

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


## Project-admission continuation (2026-10-27)

`RUSTFLAGS='' cargo test -p phalcom-core --test core modules_package_documentation::retained_documentation_loads_source_free_and_never_affects_other_sections` passed one test with source-free unlisted and admitted external signature targets and the `Ignore` policy. `RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test presentation_test` passed seven tests, including rejection of session and source-artifact identities.

Package projection adds presentation-discovered external projects to package identity inputs and the module world. If presentation alone discovers a project, retention could change non-presentation sections. The existing fixture does not exercise that condition. Establish the behavior with a discriminating test and resolve it before claiming retention isolation or completing graph closure. Structured signatures and the remaining P3 acceptance work are still open.

The graph binder validator exposes `validate_scoped_binders_with_lambda_roots` for explicit closed lambda roots. A focused test covers direct and nested roots and invalid root indices. Wire it into PRESENTATION root validation when that representation is implemented; standalone graph decode cannot identify extra roots on its own.

## Presentation graph wire and projection (2026-10-27)

`PresentationSectionV1` now holds `type_graph` and `type_roots`; the existing schema is updated in place. Graph references are section-local and roots are keyed by stable API owner, role, and ordinal. Decoding checks root ownership, slot uniqueness, graph family and index, and directly rooted lambda binders. Graph project admission streams the graph, and its project references enter package closure. The semantic projector and package/Universe producers retain declaration superclass, alias, generic parameter and kind roots, known callable parameter and return roots, known inferred return roots, and known field and data-component roots. Trait requirements are read from their surface.

The focused semantic inheritance/generic test and eight presentation codec tests passed. The source-free loader test passed with callable and field roots and asserts that a callable parameter root survives loading after source removal. The checked-in Universe artifact must be regenerated after the contract stabilizes. Declared state and basis, evidence origin, parameter modes, constraints, additional entity families, site projection, and the presentation-only dependency retention-isolation case remain open. The binary writer's project-check path has changed; include it in the scoped diff and focused verification.

Unresolved declared and callable parameter types render as `_`, while explicit dynamic facts render as `Dynamic`. The focused distinction test and nine semantic documentation tests passed. The structured fact records still need to preserve the actual state, basis, and origin; these tokens do not replace that work.
