# F-004: `archon doc --dependencies` fails: telos-docs prerender 404

**Status:** resolved.
**Fix commits:** `91e775b3e` (package-local signature links), `7e8c6b02b` (unpublished targets unlinked).
**Index:** [README](../README.md).

## Symptom

Test `doc_dependencies_emits_a_bundle_for_every_resolved_package` (`archon/tests/vertical.rs`, around lines 151–163) failed:

```
archon: documentation failed: the telos-docs build failed (exit status: 1)
...
[prerender] Crawling: /packages/util/0.2.0/api/key.Key ...
Error: Failed to fetch /api/key.Key: Not Found
```

`archon doc` runs `pnpm --dir apps/telos-docs build` with the generated bundle in `TELOS_DOCS_BUNDLE`. The Vite prerender step crawled `/api/key.Key` from the `util` package page. That route does not exist for that symbol, so the build exited 1.

The test's exit-code assertion saw `left: 1, right: 0`.

## Cause

Two link problems, both in the generated signature links.

1. `apps/telos-docs/src/components/docs/api-signature.tsx` linked every resolved type token to the root route `/api/$symbol`. That route only serves the default package. A symbol of another package, or of the same package when rendered under `/packages/<name>/<version>/…`, 404s. The package route renders the same component, so it inherited the bad link.
2. The bundle could contain type-token targets the bundle does not publish: symbols of another package, or Universe declarations the toolchain carries without documentation. Those became dangling links.

## Fix

- `91e775b3e`: `ApiSignature` reads `ApiBasePathContext` (new, in `api-signature.tsx`). The package route provides its base path (`view.basePath`), so tokens link to `<basePath>/api/<symbol>`. Root routes keep the router `Link` to `/api/$symbol`.
- `7e8c6b02b`: `telos-doc-site/src/bundle.rs` (`format_api_tokens`, `generate_bundle_from_api_surface`) emits a `target` only when the bundle publishes that symbol. Module symbols are never link targets. Unpublished targets become plain text.

## Evidence

- Failing run: `dep_doc_test.log` (scratchpad). Vite prerender output and the `Failed to fetch` error.
- Passing run after the fix: `dep_doc_test2.log` (scratchpad). `test result: ok. 1 passed; 0 failed; ... finished in 118.26s`.
- `telos-doc-site` tests after the bundle change: 45 passed, 38 passed (1 ignored), 7 passed.
- `apps/telos-docs` `typecheck` and `test`: pass (6 of 6 node tests).

## Residual

The api-docs bundle is still per-package. A cross-package link is dropped to text, not resolved. Package-qualified ids (handoff item 7 in the session notes) would allow real cross-package links. Not started.

## Reproduction

```bash
cargo test -j 4 -p archon --test vertical -- --exact doc_dependencies_emits_a_bundle_for_every_resolved_package --nocapture --test-threads=1
```
