# G3 — shared Tuple shape calculus and proper type members

**Date:** 2026-12-11  
**Worktree:** `const-data`, branch `feat/const-data`, HEAD `c444b3e76`.  
**Disposition:** Concrete-domain G3a and G3b calculus/type-member slices implemented and focused-tested; full G3 acceptance remains open. Existing dirty changes retained; no commit, stage, reset, or cleanup.

## Production changes

- `telos-semantic/src/types/tuple_calculus.rs`: shared integer and canonical Symbol lookup; separate payload, presence, lane-relative required slot, symbolic, uninhabited and terminal outcomes. Checked BigInt key classification; open-repeat candidate scan; independent union alternatives with common-coordinate proof. Canonical element and labeled-element joins. Validated integral Range kernel uses raw piecewise-affine bounds, breakpoint neighbors and unbounded final slope, followed by whole/empty/exact prefix/suffix/prefix removal/envelope policy. Dynamic Range envelope preserves both lanes. No enumeration proportional to numeric key magnitude.
- `types/projection.rs`, `type_member.rs`, `annotation.rs`: public Positionals and Labeled return proper Tuple/Unit; transitional Entries is proper identity; At normalizes absence and proven uninhabited receiver to Never and preserves unresolved static parameters. Element uses shared observations. Map maps required bottom components and unconstrained tail bounds through Any, retains declared topology, and uses canonical formation. Recognized Tuple union alternatives keep independent shapes. Internal kinded lane operations remain distinct.
- `types/store.rs`: canonicalize legacy direct ConstInt and ConstTerm Int projection arguments to exact static value terms.
- `packages/universe/src/tuple.telos`: migrate intrinsic member kinds and raw/public lane method result signatures to proper projections.
- `telos-compiler-artifact/src/header.rs`: semantic artifact ABI V5, retaining V60 semantic-world wire encoding. V4 packaged products require rebuild because their public lane result kinds are incompatible. Actual Universe refresh demonstrated rejection/rebuild.
- Production fixture snapshots copied verbatim from scripts/cases into `telos-semantic/tests/fixtures/stable_tuple_g3/`, so unit tests do not depend on planning-directory availability. The independent Python model remains separate. Added independent concrete sequence enumeration, exact static value metadata test migration, open-tail/key substitution, union-member projection, bottom/Any Map, and core source execution.

## Verification

| Test | Outcome |
| --- | --- |
| Python `scripts/verify_tuple_shape_calculus.py --json` | 13,659 reference decisions passed |
| `cargo test -p telos-semantic --lib stable_tuple_calculus -j2 -- --nocapture` | 4 passed; 76 named production fixture cases plus 1,152 generated integer lookup cases; terminal-state regression |
| `cargo test -p telos-semantic --test semantic stable_tuple_g3 -j2 -- --nocapture` | 3 passed (open tail/static key substitution, declared bottom and unconstrained Map, union member projections) |
| `cargo test -p telos-semantic --test semantic exact_static_int -j2 -- --nocapture` | 8 passed including huge absence and exact metadata scalar round trip |
| `cargo test -p telos-core --test core stable_tuple_ -j2 -- --nocapture --test-threads=1 -Z unstable-options --fail-fast` | 9 passed, including 3 source-denied package chains; V4 artifact rejected and Universe rebuilt (before final Map refactor and new source test) |
| `cargo test -p telos-core --test core stable_tuple_g3_proper_member_source_execution -j2 -- --nocapture --test-threads=1` | 1 passed after final production changes; Universe refreshed; proper lane and At source contracts executed |
| `cargo test -p telos-semantic --lib v58_v59_world_import -j2 -- --nocapture` | 1 passed |
| `cargo test -p telos-semantic --lib v60_callable_tuple_construction_rows_round_trip_and_reject_mutations -j2 -- --nocapture` | 1 passed |

Final broader `cargo test -p telos-semantic --test semantic type_member -j2 -- --nocapture`: 80 passed, 2 failed (82 selected). The failures are `changing_data_capability_rechecks_unchanged_construction` (symbolic static constant has no stable project identity) and `editing_consumer_preserves_unchanged_provider_data_capability` (ConstBodyNotStatic: static expression form not supported by this evaluator slice). They were not isolated against an unchanged baseline; do not classify them as pre-existing or claim complete qualification. Earlier legacy exact Int metadata failure was corrected using project-universe export authority and passes in the final run. Tuple At/Map cold/warm edit parity passes.

Semantic tests used RUST_MIN_STACK=16777216; core used 33554432. Counts overlap broader filters; do not sum as distinct regression counts. The core suite regenerated the existing Universe artifact; no staging or commit performed.

## Open gates and handoff

- Inhabitance authority currently handles representation-exact primitives, exact values, Unit, Any, Never, recursive fixed Tuple/union components, and canonical Option/List empty constructors. Other nominal, GADT, intersection, and abstract domains retain symbolic status. Full integration with existing relation/coverage proof authority and precise dependency tracking remains open; neither refutation of bottom nor a nominal name proves inhabitation. No fixed-slot claim may be based on unresolved evidence.
- The shared slice kernel accepts an already validated integral Range. Source static-key acquisition, canonical Range normalization adapter, call result refinement and executable checked authority belong to G4 and later gates. The pure kernel does not by itself qualify source slicing or native result recipes.
- Generic open-tail and static-key substitution is focused-tested. Complete kinded-binder/rest specialization and full G2b acceptance are still open. Scoped union projection import/export and comprehensive source-free G3 semantic products require further qualification.
- Entries remains transitional identity, not deleted. The public migration deliberately retains private kinded lane extraction. Whole-query closed lookup still scans/validates the canonical shape and inhabitance; do not claim end-to-end O(1) despite direct indexed selection after proof.
- All source expectation fixtures, optimization-on/off equality, full workspace qualification, and G1/G2 certification remain open. No new executable structural projection authority has been published.
