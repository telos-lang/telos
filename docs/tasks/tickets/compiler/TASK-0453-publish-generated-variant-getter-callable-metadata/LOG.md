# TASK-0453 event log

- 2026-11-30 — Created as needs-triage.

2026-11-30 — Observed at d7cde8d1c, dirty feat/const-data.
Command: RUSTFLAGS='' cargo test -p telos-core --test core algebraic_data_execution -- --test-threads=1
Result: exit 101; 12 selected, 9 passed, 3 failed.
Affected: enum_case_methods_dispatch_through_nested_payloads,
enum_case_payloads_are_readable_by_declared_field,
enum_product_storage_keeps_case_identity_and_traces_mixed_payloads.
The VM fails with argument contract requires semantic callable metadata at
generated payload getters. vm/adt.rs register_enum_from_spec creates closure
Methods without an explicit semantic binding. ensure_method_semantics only
searches ordinary class bindings. Investigate exact variant-owner callable
publication (not an unrestricted metadata bypass). Baseline not isolated.
Evidence: docs/implementation/COLL007-universe-collections/COLL007.C1-foundations/p6-sum-source.log.

2026-12-01 — P7: generated final payload getter records now retain exact
variant ownership and bind to live Methods. Initial ADT suite 11/12;
after adding exact-case runtime receiver evidence the nested case method
regression passed. Same-named getters on distinct cases passed a dedicated
metadata regression. Public reflection/portable exact-case verification
remain open. Evidence: COLL007 C1 P7 receipt and p7-*.log.

P7 final suite: 12/12 ADT execution passed; all three original regressions recovered. Metadata regression passed separately. Ticket remains open for reflection agreement.

2026-12-01 — C3 V34 verification: both new runtime fixtures and existing enum_singletons_and_independent_payload_cases_are_exact fail before executing the source fixture in VM bootstrap, with argument contract requires semantic callable metadata. Same diagnostic as historical getter issue, but current missing method has not been identified and this is not evidence that the getter regression itself recurred. Canonical Universe artifact rebuild and compile-only projection pass; retain metadata checks. Evidence c3-v34-runtime.log, c3-v34-baseline.log and c3-v34-projection.log in P10 receipt directory.

2026-12-01 — The later bootstrap metadata failure was isolated to a different ordering bug, not a recurrence of generated variant-getter publication. During canonical Universe source execution a checked send selected an `Option` source closure for `===(_)` before the final `bind_universe_metadata_callables` sweep. `ensure_method_semantics` already attempted an on-demand class bind, but `bind_metadata_for_class` explicitly returned early for Universe classes even though canonical Pool-0 metadata was already loaded. Removed that early return so Universe declarations bind exact callable metadata on demand; the final bulk sweep remains the idempotent completeness pass. Added `universe_callable_metadata_can_be_rebound_on_demand_before_bulk_sweep`, which removes a bound `Option.isSome` method record and proves exact Pool-0 rebinding restores the same callable identity. Focused results: on-demand rebind 1/1; `enum_singletons_and_independent_payload_cases_are_exact` 1/1. Strict checked-call metadata validation remains fail-closed. Ticket stays in-progress for the remaining public reflection/portable exact-case acceptance noted above.

2026-12-02 — Canonical-image fingerprint divergence reproduced and fixed.
Generated enum payload getter signature/contract publication tracks the
EnumDeclaration owner; stale baseline replay no longer overwrites source
authority. Cold/warm six-revision regression and canonical-image immutable
leaf regression pass; generated-callable suite 9/9. Public reflection/portable
exact-case acceptance remains open. See matching-completion journal
2026-12-02-checkpoint-c-generated-variant-getter-authority.md.
