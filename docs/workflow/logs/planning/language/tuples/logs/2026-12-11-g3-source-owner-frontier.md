# G3 continuation — early data-owner frontier and retained provider authority

**Checkout:** feat/const-data, c444b3e76. Existing dirty worktree preserved.
**Disposition:** source-signature regression recovered for independent product shapes; exact transitive cross-module replay focused-tested; retained-provider static getter regression recovered. G3 remains open.

## Implementation

- `session.rs`: schedule changed data/enum declaration roots in the exact reverse dependency worklist before formal work is frozen. Direct source product shape changes can therefore reach unchanged signature consumers.
- Introduce an early frontier after declaration headers/aliases/type members have settled and before trait/callable/field signature formation. Admit ordinary non-facade product definitions with independent reference/Unit payloads and uncomplicated generic headers. Exclude aliases, static definitions, projection-dependent annotations, expansions, explicit constraints and incomplete products. Construct through the existing canonical data builder; expose the whole admitted frontier together so ordinary recursive references need only declaration shells.
- Query publication validates the canonical product. Retain fresh checked source provenance in the aggregate table rather than selecting an old range-bearing cache row. The late data phase consumes the same checked shape rather than re-forming it. Cancellation checked between early modules.
- Preserve effective algebraic dispatch surfaces and retained generated data getter signatures/definitions when the provider module is not scheduled for structural admission. A dependent body's prerequisite read does not authorize deleting an unchanged effective surface. True structural edits still rebuild and retire obsolete generated members.

## Qualification

- Re-enabled `stable_tuple_g3_nominal_inhabitance_edit_matches_cold_signature`: actual published callable contract produces Payload, Never and Never for initial/warm/cold cases. No post-publication rewrite.
- New `stable_tuple_g3_cross_module_transitive_inhabitance_replays_exact_owners`: reverse-ordered Outer/Inner products in provider; unchanged consumer; leaf payload Int -> Never -> Int; cold/warm result equality and exact current observed fingerprints for BOTH DataDeclaration owners in the CallableDeclarationContract dependency graph; initial snapshot immutability verified.
- `editing_consumer_preserves_unchanged_provider_data_capability` passes isolated and broad type-member run. Constructor and getter authority now survive consumer-only edits.
- `cargo test -p telos-semantic --test semantic type_member -j2 -- --nocapture`: 85 passed, zero failed/ignored on first implementation, before adding transitive regression and final provenance/retirement refinements. /tmp/telos-g3-owner-members.log.
- Final code `cargo test -p telos-semantic --test semantic stable_tuple_g3 -j2 -- --nocapture`: 8 passed, 0 failed/ignored. /tmp/telos-g3-owner-final.log.
- Final code `cargo test -p telos-semantic --test semantic semantic::incremental::adts -j2`: 16 passed, 0 failed, 2 previously gated tests ignored. /tmp/telos-g3-owner-adts.log.
- Final code `cargo test -p telos-semantic --test semantic generated_ -j2`: 9 passed, 0 failed/ignored. /tmp/telos-g3-owner-getters.log.
- All commands used RUST_MIN_STACK=16777216. git diff --check passed. Prior 13,464 production calculus decisions, 5 unit and 14 coverage passes are earlier evidence, not repeated in this tranche.

## Limits and closure order

This is a deliberately restricted early frontier, not general query-driven algebraic owner acquisition. It enumerates eligible products in semantic work modules and builds shape candidates; the DB can reuse a fingerprinted product, but no new claim of provider avoidance or measured performance is made. Independent payload references are eligible; general applied/structural/projection/alias-dependent payloads and constraints still follow the late path. Type aliases and type-member signatures formed before the frontier cannot yet depend on these nominal inhabitance facts. General enum/data mixed owner scheduling, symbolic-to-resolved transitions, explicit unavailable-owner demands, transitive dependencies for projection-dependent data definitions, and immutable package authority qualification remain open. Do not treat a retained or missing product as a witness. The existing signature graph needs the corresponding algebraic owner nodes and cycle classification to close that contract. Verify no stale cache reuse when a product moves between eligible and deferred domains, including source-free imported products.

Complete G2b binder/rest specialization, remaining strict proof domains and consumers (including dependent GADT and intersections), source fixtures and release acceptance. No new wire schema change; no release/core/Universe rerun. Do not mark G3 complete.

No staging, commit, push, reset or cleanup.
