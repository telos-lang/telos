# Developer example verification

Status: policy and runner design; not an implemented harness.

## Evidence model

Each example has a stable ID, chapter, source path or bounded excerpt, intent, authoritative references, toolchain identity, source revision/digest, required checks, expected diagnostic/output, status and last receipt. Separate editorial readiness from verification state.

| Intent | Required checks |
|---|---|
| Runnable | Parse/check/build/run or test; expected result |
| Check-only | Parse and check; explain why not run |
| Rejected | Check fails with intended diagnostic code or stable category, not an unrelated parse failure |
| Static/runtime parity | Compare eligible static and runtime results |
| Callable/dispatch parity | Direct and capability activation agree under equivalent conditions |
| Authority | Positive retained operations and negative omitted/forged/dynamic/reflection paths as relevant |
| Design sketch | No executable claim; review against spec |

The precise command sequence must be determined from current toolchain documentation and actual CLI behavior. Prefer package workflows for package examples. Do not depend on unpinned local caches. For artifact-boundary claims verify source-free execution where relevant.

## Proposed automation

1. Discover registered examples and verify source/excerpt identities.
2. Resolve a pinned toolchain and package dependency generation.
3. Execute intent-specific checks; capture status, stdout/stderr and diagnostic identity.
4. Emit machine-readable receipts plus a reader-facing status index.
5. Fail release gate for verified claims lacking current evidence or expected-negative cases rejected for unrelated reasons.

Telosdoc example recognition exists as a specification, but automatic execution is deferred in v1; this plan does not claim doctests already work.

## Registry and receipt fields

See [registry schema sketch](registry.md). Store compact evidence here; large compiler logs and implementation tickets stay with their owning verification/task workspaces. Do not duplicate ecom's negative harness: reuse it where suitable and link results.

## Initial coverage targets

- Nominal ID mismatch and invalid constructor access.
- Sum matching and common structural requirements.
- Associated pipeline success and incompatible stage rejection.
- Iterator exhaustion and independent fresh cursor behavior.
- Direct/bound/unbound dispatch and invalid selector.
- Static measure and bilateral operator parity.
- Attenuated surface positive and omitted operation negative checks.

## Registered targets

See [examples.json](examples.json) for the initial positive and negative source inventory. Reuse the commerce package's existing negative-test harness; the registry is documentation metadata, not a replacement test harness.

## First named recipes: syntax evidence

The [parse receipt](receipts/first-recipes-parse.json) records eight successful loose-source parses, including three intentionally semantically invalid examples. Parsing does not prove the intended rejection or runtime output. The [run attempt](receipts/first-recipes-run-attempt.json) was cancelled after prolonged silent execution; no semantic or runtime result was established. The existing debug binary was used without rebuilding the toolchain.

## Website migration

The original verification receipts retain their historical docs/dev source paths and commands. The example registry uses current paths under apps/telos-homepage/content/book. The source digests match the moved Telos files; the move is not a new compiler test.

## Pattern expansion syntax receipt

The [pattern expansion parse receipt](receipts/pattern-expansion-parse.json) records 57 successful parses out of 59 dedicated sources against the existing debug binary. Failed parses remain explicit blockers; no successful semantic rejection or runtime behavior is inferred. The [bounded check attempt](receipts/pattern-expansion-check-attempt.json) timed out after 25 seconds with no diagnostic or output; the semantic gate remains inconclusive.
