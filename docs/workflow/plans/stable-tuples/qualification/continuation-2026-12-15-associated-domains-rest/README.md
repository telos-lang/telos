# Associated static-domain admission, contextual lookup erasure, module rest dispatch

Worktree: `const-data`, branch `feat/stable-tuples-closure`. Debug-only qualification; configured Rust flags and sccache preserved, CARGO_INCREMENTAL=0. Concurrent commits and uncommitted edits retained.

## P3 — qualified metadata admission

- `telos-type-meta/src/validate.rs::validate_static_domain_instance` now passes the value-type bounds to the associated owner-environment validator and checks generic value arguments with the same admission rules as other value-bearing type positions. Kind-only environments have no containing type index; StaticData instances retain their containing type-node ordering constraint.
- The TM29 compatibility witness checks an admitted ordinary scalar and rejects direct Range, nested Range and out-of-bounds value references in associated owner environments.
- `cargo test -p telos-type-meta --test schema_compat`: 32/32 passed. No schema increment.

## P4 — qualified source semantics; core lowering compiled

- `telos-semantic/src/checker/expression.rs::contextual_tuple_bound_callable_type` admits contextual callable conversion only for exact singleton ordinary canonical safe Tuple lookup members (at/get), with complete signature authentication, projection normalization and proven callable subtyping.
- Acquisition still retains the Family denotation; uncontextual acquisition retains its nominal family type. No blanket subtype relation or literal-key refinement through erased calls.
- `telos-core/src/modules/semantic_lowering.rs::retained_bound_family_type` uses the checked contextual callable for runtime root collection and source lowering, rechecking the canonical member restriction.
- Focused source semantic witness 1/1 passed. Core debug library check passed. Source-free runtime membership/application and negative artifact substitutions remain unqualified.

## P5 — qualified scalar source resolution; local scalar lowering

- `telos-semantic/src/checker/expression.rs::resolve_local_module_rest_extension` probes independent positional and labeled minima of an absent exact local selector. It records selector-scoped route dependencies, charges steps, honors cancellation, propagates unavailable candidate authority and refuses ambiguity. Exact local and existing exact imported capability lookup retain precedence.
- Scalar generic positional/labeled/complete capture, canonical empty Unit, and fixed-over-rest precedence witness passed. Expression-composition regression: 45/45 with the repository's configured RUST_MIN_STACK=33554432; the first direct binary invocation lacked that setting and overflowed.
- `telos-core/src/compiler/lib/expr.rs` local unqualified scalar module-rest lowering uses the canonical current module receiver and actual scalar selector/physical arity through Invoke/InvokeSpecialized. It does not reinterpret a declaration minimum as the invocation window. Core library check passed.
- Corrected two contradictory fixture expectations for empty labeled/complete capture to Unit (spec 24). Expectation migration checker: 38 fixtures, 527 directives, zero drift.
- The kernel witness for mixed physical lanes and empty rest is in `compiler/lib/expr.rs::local_module_rest_send_preserves_physical_argument_lanes`; 1/1 passed (actual Invoke arities 3 and 0, exact mixed values and label, Unit empty); adjacent module-function kernel regression 5/5 passed, including the new witness. Initial missing test imports fixed; retained log.

## Remaining

- Existing Universe native-catalog mismatch and scratch-bootstrap inference blocker prevent canonical runtime/package corpus qualification. No refreshed corpus score.
- Dynamic expansion and generic pack replay (`complete(*p.positionals[0..2], **l)`, `complete(***value)`) still need exact source/physical shape mapping, authenticated call-environment transport into the pack dispatch path, and runtime qualification. Imported/qualified module rest invocation coverage and incremental insertion/removal of candidate minima remain to be qualified.
- Family regression suite: duplicate data-component backing-name diagnostic count mismatch (3 vs expected 2), baseline not established. No unrelated source changes attempted.
- The initial broad core test filter unexpectedly selected 129 tests; stopped our own run, preserved its partial log (three failures outside the five selected module-function tests; baseline unknown), then reran exactly the five module-function tests. All five passed.
- Preserve full logs, including initial test configuration and compilation failures. No commit, release build, or shared Universe artifact modification by this continuation.
