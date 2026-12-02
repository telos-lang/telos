# TASK-0456 event log

- 2026-11-30 — Created as needs-triage.

2026-11-30 — Reproduced at d7cde8d1c, dirty feat/const-data.
Command: RUSTFLAGS='' cargo test -p telos-cli --test universe_edits dense_storage_checked_generic_retention -- --ignored --nocapture
Result: exit 101; one selected, one failed after 88.84s. Fixture is isolated
in a copied Universe and temporary project. 31 compact semantic errors
match P5's observation; no storage guest checks executed. Error categories:
kind mismatches, unresolved P, unsaturated constructor, generic constraints,
Type alias inherent impl, and bodyless inherent members. Need attributed
diagnostics and control baseline before assigning causality.
Evidence: docs/implementation/COLL007-universe-collections/COLL007.C1-foundations/p6-storage-source.log.

2026-12-01 — P7: ran the P6 CLI against an unmodified copied live Universe
and trivial source (let x = 1), JSON diagnostics enabled. 30 diagnostics
reproduce independently of storage: callable.dispatch 4, tuple 4,
type.shape 2, type.type 20. One prior probe unsaturated-constructor
diagnostic remains unattributed. Live baseline still not clean.
Evidence: COLL007 C1 P7 p7-source-baseline.jsonl.

2026-12-01 — Resolved the full checked-storage blocker. The 30 attributed baseline diagnostics were cleared at their owners: `callable.dispatch` generic static/member projection, `tuple` lexical generic-bound evidence, `type.shape` duplicate alias-target inherent surface, and `type.type` classless intrinsic bodyless-native facade admission/publication. The previously unattributed 31st diagnostic was traced with `TELOS_DEBUG_MATCH=1` to `universe:callable.legacy_family` (`MethodFamily.methodFor` returning the now-generic unsaturated `Method`); the legacy compatibility API is now explicitly erased as `Dynamic` instead of pretending to recover a typed `Method<H, Sel, F>` from selector identity alone.

The first live-source rerun then exposed a later bootstrap-only callable-metadata ordering bug: checked sends can execute while Universe initializers are running, before the final `bind_universe_metadata_callables` sweep. Source bootstrap loaded Pool 0 but had not published the ordinary module/declaration identities, primordial nominal bindings, pending Pool-0 bundle, or route lowering used by on-demand metadata binding. Source bootstrap now prepares the same semantic runtime state before initializer execution, and `bind_metadata_for_class` no longer refuses Universe declarations. Strict metadata validation remains enabled.

Verification:
- `RUSTFLAGS='' cargo test -q -p telos-semantic --test semantic dense_storage_checked_probe_has_no_unsaturated_generic_constructor -- --nocapture` — 1 passed.
- `RUSTFLAGS='' cargo test -q -p telos-core --lib universe_callable_metadata_can_be_rebound_on_demand_before_bulk_sweep -- --test-threads=1` — 1 passed.
- `RUSTFLAGS='' cargo test -p telos-core --test core enum_singletons_and_independent_payload_cases_are_exact -- --nocapture` — 1 passed.
- `RUSTFLAGS='' cargo test -p telos-cli --test universe_edits dense_storage_checked_generic_retention -- --ignored --nocapture` — 1 passed in 80.36s. The guest probe verifies exact generic identity across `BoundedStorage<Int>` construction, freeze, frozen slice, copy, thaw, mutation, widening to `Any`, erased `is` checks, and element/size reads without disabling semantic checks.

Acceptance is satisfied; ticket marked done with focused verification.
