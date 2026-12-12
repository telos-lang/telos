# G4 / W2a continuation — module-static key acquisition and replay

**Checkout:** `feat/const-data` @ `c444b3e76`.
**Disposition:** Module-static Int key acquisition integrated and focused-tested for the ordinary non-generic exact `Tuple.at(Int)` arm. This is a partial W2a milestone, not refined result publication or G4 completion. Existing dirty and staged changes preserved.

## Changes

- `telos-semantic/src/checker/static_key_read.rs`: shared checked binding-to-static-owner adapter. Requires the selected lexical binding's static storage phase and canonical module-value origin. Projects only an authoritative reduced leaf in its paired value store; records its exact StaticConstant dependency. Missing/non-authoritative leaves demand the existing owner and return Awaiting. Wrong-domain/unavailable reduced value is distinct from a runtime key. The session-owned demand driver remains responsible for terminal/cycle/cancellation/budget classification. No new evaluator, source-name lookup, or static-owner graph.
- `checker/expression.rs`: computed Tuple Symbol label classification consumes the shared adapter, retaining its exact-versus-runtime and unavailable behavior.
- `core_surface/tuple_calls.rs`: factor exact canonical primary-arm identity candidate filter from complete source-signature recognition, to avoid acquiring an unrelated callable signature solely for this key path.
- `checker/call.rs`: in non-generic application, after the already-analyzed argument's proven formal admission, require one bound key formal, ready clean receiver and key, no current owning cause, exact dispatch with receiver specialization, exact canonical arm identity, and matching source signature. Acquire a module-static Int through the shared adapter, record dependencies, suspend the call on required owner acquisition, and block invalid reduced leaves. No second argument traversal. Continue to derive the existing broad result; the exact acquired scalar is not yet retained as a checked application product.
- `tests/semantic/foundations/static_constants.rs`: `stable_tuple_g4_at_static_key_demand_replays_only_selected_body` exercises a callable-backed module constant, changing its value from 0 to 1 without changing source widths. Asserts successful owner convergence, transitive producer-body dependency, exact consumer-body dependency, no constant dependency for a shadowing parameter, immutable runtime local, unrelated callable or user-defined same-selector at(Int), unchanged broad Option of union result, selected body replay and unaffected shadow/unrelated body reuse. An initial 0 to -1 edit changed source widths and failed pointer identity for a shifted shadow body; the corrected equal-width edit isolates semantic replay rather than provenance relocation. No implementation defect was hidden by that correction.

## Qualification

Initial and final expanded focused demand/replay fixture passed. Adjacent G2 callable static Tuple key demand suite (5), exact Symbol label fixture (1), Tuple registry (2) and G3 calculus/incremental suite (8) passed before the final candidate-filter refactor; final rerun results are appended below. Test command profile: `RUST_MIN_STACK=16777216 RUSTFLAGS='' cargo test -p telos-semantic --test semantic <filter> -j 2`. Existing warnings remain. No core runtime changes or new executable qualification in this tranche.

## Remaining integration

1. Extend checked key classification to ordinary Int/Symbol literals, authenticated signed Int unary expressions, dependent ConstInt terms, static applications, local/imported static owner cases and Range values. Do not treat a required unsupported static expression as runtime merely because its value is absent. Preserve pre-analyzed operand identity and avoid duplicate evaluation; use existing bounded evaluation and scheduler authority. The current helper intentionally shares only the existing G2 module-storage path.
2. Connect the acquired exact/dependent key to G3 result formation using checked receiver bound and the existing budget/cancellation/inhabitance dependencies. Carry terminal/uninhabited/symbolic observations distinctly, with generic result constraints and union route semantics where required.
3. Establish owner-local checked application evidence, causal revocation, fingerprints, relocation, portable roots and import validation. The current exact scalar is acquired but not retained and does not refine the expression result.
4. Connect the semantic product to the prepared native result recipe path (G4a/W3) and certify the executable site's operand/key/receiver/result authority. Only then publish precise Option<At<I>> and exercise full source-to-runtime and source-denied cases.

No spec or wire schema allocation, commits, staging, resets, cleanup or pushes in this tranche.

### Final rerun

All final source changes qualified: expanded at-demand fixture 1/1, callable_static_tuple_key_demand 5/5, stable_tuple_static_symbol_constant_keys 1/1, tuple_callable_registry 2/2, stable_tuple_g3 8/8. Total 17 distinct focused tests passed. Final tracked-source diff --check passed. All initiated processes completed. No new staging; the two staged scratch reports were present in the existing worktree.
