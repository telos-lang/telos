# TASK-0455 event log

- 2026-11-30 — Created as needs-triage.

2026-11-30 — Reproduced at d7cde8d1c, dirty feat/const-data.
Command: RUSTFLAGS='' cargo test -p telos-core --lib nested_options_keep_distinct_inner_exact_types_when_outer_type_is_widened -- --ignored --test-threads=1
Result: exit 101; one selected, one failed on outer widening must not erase
inner exactness. Wrapping an Option<Int> and an Option<Any> containing the
same Int in outer Option<Any> overwrites the only Some specialization field.
Both resulting representations become identical; unwrap also cannot recover
the prior application. A comparison-only repair cannot restore discarded
evidence. The ignored test is a retained failing regression, not a pass.
Evidence: docs/implementation/COLL007-universe-collections/COLL007.C1-foundations/p6-option-blocker.log.

2026-12-01 — Focused repair verification passed in the current dirty `feat/const-data` worktree.
Implementation now uses heap-boxed `Object::OptionSome` wrappers whenever a nested `Some` layer would otherwise overwrite retained specialization bits; immediate compression remains for unspecialized/non-nested cases. VM option classification, one-layer unwrap, sum-specialization lookup, equality/rendering/class identity, GC tracing, and exactness recognize the boxed representation.
Command: `RUSTFLAGS='' cargo test -q -p telos-core --lib nested_options_keep_distinct_inner_exact_types_when_outer_type_is_widened -- --test-threads=1`
Result: 1 passed, 0 failed. Ticket remains in-progress because the full acceptance also requires broader GC/reflection/artifact-boundary certification beyond this focused exactness regression.
