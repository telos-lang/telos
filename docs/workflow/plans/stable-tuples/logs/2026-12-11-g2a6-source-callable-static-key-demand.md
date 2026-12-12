# G2a6 — Source-callable static-key demand

## Disposition

Partial G2a6 implementation, focused-tested at HEAD c444b3e76 on feat/const-data. Existing dirty and staged changes preserved; no commit or stage operations. This tranche extends early demand to exact source-backed callable bodies, not general static-definition scheduling or source-denied executable callable programs.

## Implementation

- static_constant_demand.rs: prepare exact current checked source callable programs, following transitive exact call sites and collecting reachable constant reads. Use existing static callable lowerer and evaluator with callable definitions and package/declared-const/native authority. Force reachable constant reads and retain their semantic dependencies. Propagate cancellation, budgets and unresolved prerequisites. Do not overwrite a current recursive result; constant-only cycle membership starts at the repeated owner, not the entire forcing stack.
- db/query.rs: add query_static_constant_with_execution_dependencies; check that required local execution edges exist before reuse and record current CallableBody dependency observations. Existing wrapper remains for ordinary publication. No wire/schema or imported StaticConstant root change.
- session.rs: revision-local constant-to-callable prerequisites; select runnable constant demands deterministically; enqueue missing exact callable bodies through existing convergence queues. Detect alternating constant/body wait cycles and return RecursiveFixpoint without a ready constant. Report exact unavailable owner on stalls. Invalidate retained constant roots reached from source-changed callable bodies, because a body semantic fingerprint need not change when its executable literal changes.
- static_constants.rs: new direct producer edit, transitive producer edit/cold parity/unrelated reuse, and mixed cycle regressions. Register a stable synthetic project in the static-constant test module (not the shared incremental helper), and correct the canonical static-data fixture to use const data instead of runtime-only data. Production identity and data capability checks remain unchanged.

## Verification (serial)

- RUSTFLAGS='' cargo test -p telos-semantic --test semantic semantic::foundations::static_constants -j 2 -- --test-threads=1: initial 36-test run had 33 missing stable-project identity failures. With the fixture project registration, 35 passed, 1 failed (ordinary data is runtime-only). Corrected the remaining fixture and verified it individually.
- RUSTFLAGS='' cargo test -p telos-semantic --test semantic callable_static_tuple_key_demand -j 2 -- --test-threads=1: final 4 passed; direct and transitive source-callable producer edits, existing G2a5 replay, and mixed cycle. A preliminary cycle test had a fixture parse error, corrected before final run.
- RUSTFLAGS='' cargo test -p telos-semantic --test semantic product_constant_reduces_to_canonical_data_value -j 2 -- --test-threads=1: 1 passed.
- RUSTFLAGS='' cargo test -p telos-semantic --lib static_callable_demand_graph_distinguishes_chain_and_cycle -j 2: 1 passed.
- 38 distinct integration tests and 1 unit test passed across runs, with overlap removed. No single final full 38-test module run, workspace or release gate executed. Existing warnings remain.

## Remaining gates

- General StaticDefinition prerequisite service, generic/assumed witness dispatch, authenticated source-denied static callable execution, and nested static expression/key origin cases are not qualified by this source-only path.
- Mixed-owner cycles block the update with RecursiveFixpoint; complete diagnostic/cycle product parity remains open. Add multi-owner and cancellation/budget probes.
- Unify early-demand and late bulk constant execution frontier acquisition; late publication still uses the existing wrapper, and exact frontier replacement/portable execution dependency closure, cross-module edits and source-denied tests need qualification. The current source-change invalidation uses conservative reverse closure filtered to constants rather than a dedicated executable-body fingerprint product.
- Checked Tuple construction evidence (G2a7), static value/residual portability and G2b remain open. Do not promote this partial G2a6 disposition to full G2 qualification.
