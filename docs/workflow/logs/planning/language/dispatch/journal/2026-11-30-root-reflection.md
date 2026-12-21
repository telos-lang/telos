# Root observational reflection slice — 2026-11-30

Worktree `const-data`, branch `feat/const-data`, HEAD `2a52ffec1`. Existing concurrent edits retained. This is a partial implementation receipt, not a C2/C4/C5 exit certification.

## Implementation

- MTH-ROOT-DESCRIPTOR and MTH-ROOT-MULTIARM: `Any.methodFor` now takes an actual `Selector` and returns `Option<MethodDescriptor>`, with the source member marked final. Native signature/catalog regenerated. The runtime reuses exact-then-rest Family lookup in the captured dispatch world, tests lexical caller authority, rejects selector-only multi-arm routes, returns `None` for misses, and builds the ordinary immutable descriptor rather than returning executable objects.
- METHODACQ-STRUCTURED: added and exported the six-variant `MethodAcquisitionError` data declaration; exact acquisition callers are not yet wired to it.
- Migrated legacy guest examples to observational metadata and separately acquired live families; host-only method ABI tests use explicit host lookup, not guest reflection. Focused reflection tests use real project compilation and actual Selector values.

## Evidence

All test commands used the repository Cargo configuration and a disposable Universe artifact `/tmp/telos-callable-root-methodfor.telosc`; shared committed artifact was not deliberately rebuilt or promoted by this slice.

- `cargo check -p telos-core --lib` baseline passed; log `evidence/run-2026-11-30/baseline-core-check.log`.
- `cargo check -p telos-core --all-targets` passed after initial patch; `cargo test -p telos-core --test core --no-run` passed after selector lookup reuse (`core-test-build.log`).
- `cargo run -p telos-cli --bin telos -- universe build --state packages/universe/.telos --output /tmp/telos-callable-root-methodfor.telosc --fresh` passed (`universe-build.log`). Subsequent producer fingerprint refresh used this isolated path.
- `cargo test -p telos-core --test core reflection_conformance:: -- --nocapture`: **5 passed, 0 failed** (`reflection-conformance-final.log`). Earlier attempts retained: inline mode cannot import Universe modules, legacy interpreter rejects multi-arm declaration, native/source fixture selection corrected. Final negative verifies refusal at runtime or compile time; current checker accepted invalid `bind`, runtime refused it.

- Full functions corpus stopped at `functions_block_type.telos`: unresolved `Closure` (`functions-corpus.log`); no complete corpus pass.

- Focused migrated corpus initially failed at `functions_callable_surface_classes.telos` (unresolved Closure/UnboundFamily/Family). Added explicit imports, removed a redundant always-true type test, and aligned selector display sidecars with canonical `Selector.encode`. These subsequent fixture changes have not been rerun. Decorator migration likewise not certified.

## Unclosed obligations

- C1: `#selector` literal currently elaborates to `Symbol` in relevant expressions, not the required `Selector`; tests use explicit `Selector.parse(...).unwrap` pending canonical literal elaboration.
- C5: typed `MethodDescriptor.bind` is not statically rejected in the production project test. Runtime DNU proves the descriptor is not executable, not that typed send obligations are satisfied. Add a semantic-negative test and fix checker fallback rather than weaken the contract.
- C5: conditional arms are conservatively not returned by the new gateway until receiver-specific applicability can be established. Proxy logical arm and viewer-sensitive cache/conditional behavior not certified.
- C4/C5: MethodTable and DynamicRoute still contain executable handles; migrate observation and acquisition together. Frozen/exact/dynamic public capabilities incomplete.
- C2: `reify_message_parts` still ignores fixed type arguments; Message source declaration and call-site lowering require coordinated migration.
- Full workspace test gate, package migration, artifact reproducibility, and root sealing across inherited declarations remain open. No commits made. Generated native catalog may also include concurrent source changes.
