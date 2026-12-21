# G3 continuation — strict inhabitance authority and production matrices

**Checkout:** `feat/const-data`, `c444b3e76`, existing dirty worktree preserved.
**Disposition:** implemented and focused-tested sub-slices; G3 remains open.

## Implementation

- `checker/coverage/inhabitation.rs`: share the existing constructor productivity worklist with a strict exact-observation mode. Unlike conservative coverage fallback, unknown domains do not produce inhabitance witnesses. Preserve recursive constructor productivity, explicitly separate union alternatives, inspect required record fields, and avoid branch-local GADT refinements as unconditional evidence. Unknown or unsupported proofs remain unresolved. Budget and cancellation propagate back into the original calculus query.
- `types/tuple_calculus.rs`: optional declaration-backed authority, owner observation callback, immutable snapshot and tracking resolver adapters, close proven-empty remainders for fixed-prefix removal. No executable fixed-slot authority added.
- `types/projection.rs`, `types/annotation.rs`, `checker/context.rs`, `checker/iteration.rs`, `checker/call.rs`, `checker/expression.rs`, `snapshot.rs`: connect available semantic tables and owner observations to projection normalization; retain terminal outcomes rather than replacing exhaustion with symbolic results. The attachment is not a general source owner acquisition scheduler.
- `types/type_member.rs`: recognize a scoped union as Tuple only if all alternatives are recognized Tuple subjects. Portable compiler TypeGraph round trip and specialization pass.
- `scripts/export_g3_production_cases.py`: regenerate independent Python-derived Symbol and slice fixture matrices; exact expected results exercised by Rust production tests. No semantic or executable schema bump in this tranche.
- Fix missing stable-project registration in `changing_data_capability_rechecks_unchanged_construction` fixture; unchanged test assertions now pass. Do not relax production identity checks.

## Verification

- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib stable_tuple_calculus -j2 -- --nocapture`: 5/5 passed, 13,464 production cases (76 named + 1,152 generated integer + 180 generated Symbol + 12,056 generated range), plus terminal regression. See `/tmp/telos-g3-generated.log`.
- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --test semantic stable_tuple_g3 -j2 -- --nocapture`: 6 passed, 0 failed, 1 explicitly ignored source signature gate. See `/tmp/telos-g3-continuation-final.log`. Includes direct nominal/recursive/generic data and enum proofs, owner observation, open-tail absence, scoped union artifact import and specialization, published-snapshot warm/cold nominal payload edit, and prior G3 focused tests.
- Broad type-member run before final two qualification probes: 81/82 pass, one remaining warm provider static data getter failure (`/tmp/telos-g3-authority-members.log`). Isolated reproduction in `/tmp/telos-g3-provider.log`: constructor has checked `DataConstructor` authority but root `GetProperty` is `Unknown(DynamicMessageSend)`, no callable or associated component resolution; evaluator correctly rejects unsupported expression. Temporary diagnostic instrumentation removed.
- Source signature target executed separately, failed (`/tmp/telos-g3-incremental-nominal.log`): expected Payload, actual `(Int, *: Payload)::[]<exact(1)>`. Retained as `#[ignore]` with a specific reason, not counted as passed. The separate snapshot test exercises late normalization, not early source contract publication.
- `RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib coverage -j2 -- --nocapture`: 14/14 passed. Fixture generator `--check` and `git diff --check` passed.
- Previous tranche's core and Universe qualification not rerun as part of this record. No new release acceptance claim.

## Required closure

1. Source owner acquisition: `session.rs` formal signature stage precedes ordinary `DataDeclaration` product publication (6b). The resolver sees unavailable data authority during source contract formation. Add dependency-ordered current data/enum product acquisition to the signature/alias/member owner graph; do not mutate already-published canonical signature types or read previous revision data to fabricate proof. Record exact data/enum dependencies, replay the owners before reusing contracts, handle mutual type-member/data cycles explicitly, and make the retained `stable_tuple_g3_nominal_inhabitance_edit_matches_cold_signature` test pass without ignoring it. Validate source order, cross-module changes, cold/warm equivalence and unavailable-owner terminal states.
2. Extend strict proof authority where justified (intersection, dependent GADT and other unsupported nominal forms); ensure authority is passed through remaining generic/static specialization consumers. Do not infer bottom from unknown. Qualify depth/step/budget bounds and cold/warm dependency replay across all paths.
3. Resolve G2b open kinded binder/rest specialization prerequisite and warm retained-provider getter failure. The latter is a reproduced defect, not proven baseline-only; diagnose retained dispatch/component surface publication, not evaluator fallback.
4. Complete G3 source fixture and optimization-invariance gates in coordination with G4 checked calls/range adapter and G5 checked projection products. Pure calculus coverage and graph-level round trips are not complete source or source-denied package qualification. Confirm release performance including closed lookup inhabitance/shape acquisition cost.

No staged changes, commit, reset, cleanup, or push.
