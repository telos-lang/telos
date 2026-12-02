# Three-package migration and stabilization continuation — 2026-12-02

Worktree: const-data / feat/const-data. Preserve unrelated dirty files; use isolated Universe/toolchain under /tmp/telos-stabilization.QfPE0Y.

## Implemented
- Targeted constructor-domain decomposition and bounded incremental plain-enum coverage residual; no global increase in semantic budget. Wide 128-variant exhaustive-match and artifact-root regression passed.
- EnumContract secondary root ordinal starts after all primary roots (minimum 100), checked arithmetic; fixes TokenKind artifact collision.
- Refresh field lifecycle from all current complete initializer bodies before checking ordinary bodies and after deferred replay. Invalidate affected instance bodies on lifecycle changes. Do not infer complete lifecycle from a provisional subset.
- Recognize exact generated const variant payload getters in artifact static callable validation.
- Resolve imported bare superclasses via finalized binding identity, not caller-module leaf name.
- Avoid constructing whole RuntimeTypes adapter merely to identify method callable in method_requires_runtime_environment.
- Record runtime import evidence for primary class initializer calls that return before class-object expression synthesis. Targets the observed ParserState/SyntaxArena() guest failure; regression verification pending.
- Add replay-trace diagnostics for budget, blocked coverage, missing field initialization and generic inference.
- HTTP: independent generic zipExtractors helper, local Router constructor copy; test import selector/modifier and multiline condition migrations. Existing behavior/assertions retained.
- Parser: 102 existing suite registrations preserved; test bodies extracted into separate named functions to bound analysis of each function.
- Hypothesis: isolate shrinker verification match from surrounding work to bound analysis.
- Ecom: multiline boolean syntax, !== migrated to not (===), mixed product/sum bodies migrated to explicit common getters. Closed record alias flattened and PaymentTerms implicit component defaults replaced with explicit const factories; these are compatibility migrations, not proof of the original specified composition/default syntax. Original syntax remains a language implementation gap.

## Observed verification
- cargo test -p telos-semantic --lib wide_enum_match_and_artifact_roots_do_not_exhaust_or_collide: 1 passed (wide-enum-test.log).
- cargo build -p archon: successful following imported superclass, field lifecycle, and constructor import changes (three-build11.log).
- HTTP lib target built and installed; 0 registered tests, not a functional runtime pass (http-runtime10.log).
- Parser complete test target compiled and entered runtime (parser-runtime7.log, parser-runtime8.log); slow execution in whole-world runtime environment specialization. Superseded runs terminated; no completed 102-case result.
- Standalone parser probe (Pratt precedence, typed arena) reached guest execution, failed at imported SyntaxArena() dispatch before latest runtime import-evidence fix (parser-probe.log). Probe source: /tmp/telos-stabilization.QfPE0Y/parser-probe/src/main.telos.
- Ecom dependency chain advanced past Hypothesis; remaining source migrations exposed by actual parser errors. Isolated copy preserves .telos marker files, excludes artifact cache directories.
- Final run logs: http-runtime14.log, ecom-runtime14.log, parser-probe2.log. Do not interpret an incomplete log as execution success.

## Remaining gates
- Full runtime proof of all three packages, fresh post-fix tests, source-denied acceptance, resource and lifecycle regression matrices.
- Optimize repeated RuntimeTypes::from_snapshot and build_hierarchy inside specialize_callable_ref_environment; sample parser-sample8.txt identifies hot path. Avoid unsafe caching without authority/lifetime invalidation.
- Restore coverage of source-level closed record composition and data component default semantics once implemented; migrated Ecom cases are not equivalent language feature tests.

## Follow-up evidence
- Latest Archon build completed successfully.
- Parser standalone probe rerun after import-evidence correction: `PARSER_PROBE_PASS`, exit 0, observed command result. This proves execution of real parser package and typed AST precedence across package boundary. Full suite remains unverified.
- HTTP runtime target compiled and started after migrating function-selector imports and explicit error result typing, but exited with no registered cases. Converted entry to six named Testkit cases and added dev dependency. All smoke function bodies preserved.
- Ecom now parses and advances to linking. Current missing API: `StructuralObservation` and `TypeDescriptor.structural(viewedFrom:)` in schema.telos. Both are specified in docs/spec/lang/reflection/structural.md and runtime-typing.md, but absent from actual Universe. Do not claim this is merely an obsolete API or remove reflection assertions to obtain green output.

## Final observed results for this batch
- HTTP runtime suite (http-runtime18.log): 3 passed, 3 failed, 0 skipped, 0 crashes. URL, routing and endpoint all fail with receiver-side dispatch of `Split(_, _)`. Model, application and testing pass. Inspect `packages/universe/src/string.telos` and `text/substring.telos`. The isolated Universe predates the primary-initializer import-evidence fix; rebuild an isolated Universe and retest before altering string semantics. Do not publish the shared Universe without the gates.
- Parser consumer (parser-probe2.log): PASS, process exit 0. Full suite remains incomplete; runtime specialization cost needs work.
- Ecom (ecom-runtime14.log): link blocked by missing `StructuralObservation`. The specification explicitly requires authority-scoped structural observation, including root structural requirements distinct from payload components. Implement the actual semantic/source/native capability rather than replacing it with unrelated metadata or weakening the test.
- No package reported a full green runtime suite in this batch. The parser consumer and three HTTP cases establish actual guest execution.
