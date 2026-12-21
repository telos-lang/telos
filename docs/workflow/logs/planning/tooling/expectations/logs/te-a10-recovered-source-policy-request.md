# A1.0 - recovered source policy request

2026-12-11; HEAD c444b3e76; dirty shared feat/const-data worktree. Disposition: implemented, focused-tested, full telos-modules library unit tests passed. Not authenticated policy admission, not complete TE-01, not release qualification.

## Change

Only compiler source changed: telos-modules/src/testing_header.rs. New RecoveredModuleTestPolicyRequest owns immutable Arc<str>, ModuleHeaderParse, normalized request, source identity (ModuleId, SourceId, SourceRevision, full content digest), lexical prefix digest, and original application spellings' domain-separated digests. Private fields and read-only accessors prevent mutation after recovery. Application iterator exposes ordinal, original AST/range and digest, including inert metadata; repeated tags are not lost even though normalized request deduplicates. matches_source checks exact bytes, module, provider source and revision; no claim of provider/world/framework authentication. Recovery uses existing parser at offset zero, checks header/application range containment, rejects invalid headers/requests atomically, allows malformed body. Existing decoder and metadata guard unchanged. No operational caller added.

Tests exercise UTF-8 source spans, retained inner docs, inert metadata, duplicate tag occurrences, original hexadecimal factory syntax, equal normalized requests with unequal source/header/application digests, body-only edit retaining header digest, different revision/module/provider rejection, malformed header and valid header with malformed body. Three new tests, four existing decoder tests unchanged.

## Verification

Commands from worktree root (isolated existing target, -j 2):

~~~sh
CARGO_TARGET_DIR=/tmp/telos-te-header.l7kTY1 cargo test -p telos-modules --lib testing_header -j 2 -- --nocapture
CARGO_TARGET_DIR=/tmp/telos-te-header.l7kTY1 cargo test -p telos-modules --lib -j 2
~~~

First command exit 0: 7 passed, 0 failed, 38 filtered. Second exit 0: 45 passed, 0 failed, 0 filtered (includes first seven). Full core/semantic/AST/Archon and getter/duration integration tests not run. R0 cross-crate qualification remains open. Raw command logs copied adjacent. Source SHA256 5261448c69fda8505448be6dd52244ebc62a02bd9a38951c89213428e224e714. Universe artifact SHA256 unchanged fd5ea9ee0a0f4ec5cf4d42d6544d6c42ba75d9c0d27a6e74244de608c7b; not proof of producer freshness. No artifact rebuild. git diff --check clean for tracked diffs; testing_header.rs is untracked from earlier tranches.

Baseline targeted file copy, tracked/staged binary-capable patches and untracked-path inventory in /tmp/telos-te-a10.gqe5rL. This is not a full untracked-source snapshot. No staging, commit, reset, cleanup, or changes to unrelated sources. No active competing build observed at initial inspection; no ownership lock established. Both initiated Cargo commands completed. Shared Stable Tuples work had advanced to G4; no Tuple changes made.

## Next

A1.1 canonical framework admission for test and phase.check; identify existing admitted static application provider, establish actual canonical phase getter declaration/exports and verify return identity/contract. R0 core qualified_attribute_ integration outstanding, coordinate coherent canonical artifacts before rebuilding. Recovered product is not permission to bypass ModuleMetadata::from_ast; A1.2 adds trusted metadata projection only after authority validation. No diagnostic end-to-end test yet. Follow impl-spec/14 and 13.
