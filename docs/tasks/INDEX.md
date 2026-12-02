# Ticket index

Generated from ticket.json by tools/tasks.py index; do not edit.

Total: **458**. needs-triage: 351 · in-progress: 2 · deferred: 61 · done: 38 · rejected: 4 · superseded: 2

Imported needs-triage records are historical observations, not confirmed current failures.

| Area | Active/parked | Closed | Total |
|---|---:|---:|---:|
| artifact | 12 | 8 | 20 |
| compiler | 26 | 0 | 26 |
| concurrency | 2 | 12 | 14 |
| docs | 8 | 0 | 8 |
| editor | 3 | 1 | 4 |
| perf | 21 | 0 | 21 |
| runtime | 131 | 4 | 135 |
| semantic | 154 | 15 | 169 |
| static-eval | 25 | 0 | 25 |
| stdlib | 20 | 2 | 22 |
| syntax | 3 | 0 | 3 |
| toolchain | 7 | 1 | 8 |
| verification | 2 | 1 | 3 |

## artifact

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0112](tickets/artifact/TASK-0112-hash-project-universe-semantics-hashes-resolvedprojectid-graph-slots-gua/README.md) | `hash_project_universe_semantics` hashes `ResolvedProjectId` graph slots (guarded at the durable boundary; namespaces typed per ruling Y) | deferred | unranked | FP-L6 |
| [TASK-0113](tickets/artifact/TASK-0113-module-static-binding-index-hashes-raw-slots-on-purpose-documented/README.md) | module static binding index hashes raw slots on purpose (documented) | deferred | unranked | FP-L7 |
| [TASK-0114](tickets/artifact/TASK-0114-declaration-surface-hashes-raw-slots-on-purpose-documented/README.md) | declaration surface hashes raw slots on purpose (documented) | deferred | unranked | FP-L8 |
| [TASK-0116](tickets/artifact/TASK-0116-check-semantic-dependencies-fingerprint-coverage/README.md) | Check semantic_dependencies fingerprint coverage | needs-triage | unranked |  |
| [TASK-0117](tickets/artifact/TASK-0117-check-case-instantiation-proof-environment-fingerprint-coverage/README.md) | Check case instantiation proof environment fingerprint coverage | needs-triage | unranked |  |
| [TASK-0359](tickets/artifact/TASK-0359-triage-metadata-wire-decode-rejects-invalid-envelope-before-materializat/README.md) | Triage metadata_wire_decode_rejects_invalid_envelope_before_materialization | needs-triage | unranked |  |
| [TASK-0360](tickets/artifact/TASK-0360-triage-associated-denotation-rejects-member-without-primary-owner-author/README.md) | Triage associated_denotation_rejects_member_without_primary_owner_authority | needs-triage | unranked |  |
| [TASK-0361](tickets/artifact/TASK-0361-triage-behavioral-family-capture-requires-conditional-member-authority/README.md) | Triage behavioral_family_capture_requires_conditional_member_authority | needs-triage | unranked |  |
| [TASK-0362](tickets/artifact/TASK-0362-triage-static-budget-kinds-round-trip-in-schema-v9-and-v8-keeps-its-old/README.md) | Triage static_budget_kinds_round_trip_in_schema_v9_and_v8_keeps_its_old_tag_set | needs-triage | unranked |  |
| [TASK-0363](tickets/artifact/TASK-0363-triage-proof-predicate-op-round-trips-in-schema-v10-and-validates-goal-c/README.md) | Triage proof_predicate_op_round_trips_in_schema_v10_and_validates_goal_closure | needs-triage | unranked |  |
| [TASK-0364](tickets/artifact/TASK-0364-triage-enum-requirement-rows-round-trip-all-statuses-and-source-order/README.md) | Triage enum_requirement_rows_round_trip_all_statuses_and_source_order | needs-triage | unranked |  |
| [TASK-0373](tickets/artifact/TASK-0373-reproduce-class-executable-validation-missing-object-inheritance-policy/README.md) | Reproduce class executable validation missing Object inheritance policy | needs-triage | unranked |  |
| [TASK-0106](tickets/artifact/TASK-0106-callablesignature-fieldsignature-product-fingerprints-hash-raw-typeid-fi/README.md) | `CallableSignature` / `FieldSignature` product fingerprints hash raw `TypeId` (FIXED) | done | unranked | FP-L1 |
| [TASK-0107](tickets/artifact/TASK-0107-trait-surface-iteration-requirement-and-realization-selection-hashed-sto/README.md) | trait surface, iteration requirement and realization selection hashed store-relative signatures (FIXED) | done | unranked | FP-L1b |
| [TASK-0108](tickets/artifact/TASK-0108-static-definition-program-fingerprint-hashed-debug-of-typeid-staticvalue/README.md) | static-definition program fingerprint hashed `Debug` of `TypeId` / `StaticValueRef` (FIXED) | done | unranked | FP-L2 |
| [TASK-0109](tickets/artifact/TASK-0109-checked-static-body-product-fingerprint-hashed-debug-of-the-whole-body-f/README.md) | `checked_static_body_product_fingerprint` hashed `Debug` of the whole body (FIXED) | done | unranked | FP-L3 |
| [TASK-0110](tickets/artifact/TASK-0110-signature-projection-input-fingerprint-hashed-debug-of-checked-roots-fix/README.md) | `signature_projection_input_fingerprint` hashed `Debug` of checked roots (FIXED) | done | unranked | FP-L4 |
| [TASK-0111](tickets/artifact/TASK-0111-static-constant-input-fingerprint-hashed-expected-type-option-typeid-fix/README.md) | `static_constant_input_fingerprint` hashed `expected_type: Option<TypeId>` (FIXED) | done | unranked | FP-L5 |
| [TASK-0115](tickets/artifact/TASK-0115-diagnostic-and-proof-debug-text-in-persisted-fingerprints-fixed/README.md) | diagnostic and proof `Debug` text in persisted fingerprints (FIXED) | done | unranked | FP-L9 |
| [TASK-0140](tickets/artifact/TASK-0140-telos-core-tests-rewrite-the-committed-artifacts-universe-telosc/README.md) | telos-core tests rewrite the committed `artifacts/universe.telosc` | done | unranked | F-007 |

## compiler

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0001](tickets/compiler/TASK-0001-unchecked-operand-narrowing-silently-changes-executable-meaning/README.md) | Unchecked operand narrowing silently changes executable meaning | needs-triage | unranked | AUD-RUNTIME-001 |
| [TASK-0130](tickets/compiler/TASK-0130-reproduce-universe-unsupported-bootstrap-const-field-write/README.md) | Reproduce Universe unsupported bootstrap const field write | needs-triage | unranked | E011 |
| [TASK-0131](tickets/compiler/TASK-0131-reproduce-universe-unimplemented-bootstrap-unknown-final-attribute/README.md) | Reproduce Universe unimplemented bootstrap unknown final attribute | needs-triage | unranked | E011 |
| [TASK-0132](tickets/compiler/TASK-0132-reproduce-universe-unimplemented-bootstrap-eof-diagnostic/README.md) | Reproduce Universe unimplemented bootstrap EOF diagnostic | needs-triage | unranked | E011 |
| [TASK-0221](tickets/compiler/TASK-0221-triage-debug-mode-retains-contract-metadata/README.md) | Triage debug_mode_retains_contract_metadata | needs-triage | unranked |  |
| [TASK-0222](tickets/compiler/TASK-0222-triage-release-mode-retains-contract-metadata-by-default/README.md) | Triage release_mode_retains_contract_metadata_by_default | needs-triage | unranked |  |
| [TASK-0223](tickets/compiler/TASK-0223-triage-release-mode-strips-contract-metadata-when-flagged/README.md) | Triage release_mode_strips_contract_metadata_when_flagged | needs-triage | unranked |  |
| [TASK-0224](tickets/compiler/TASK-0224-triage-unchecked-mode-strips-contract-metadata-by-default/README.md) | Triage unchecked_mode_strips_contract_metadata_by_default | needs-triage | unranked |  |
| [TASK-0225](tickets/compiler/TASK-0225-triage-primitive-and-intrinsic-metadata-are-universe-only/README.md) | Triage primitive_and_intrinsic_metadata_are_universe_only | needs-triage | unranked |  |
| [TASK-0226](tickets/compiler/TASK-0226-triage-test-dispatch-setter-name-put-value/README.md) | Triage test_dispatch_setter_name_put_value | needs-triage | unranked |  |
| [TASK-0227](tickets/compiler/TASK-0227-triage-test-dispatch-subscript-getter-and-setter/README.md) | Triage test_dispatch_subscript_getter_and_setter | needs-triage | unranked |  |
| [TASK-0228](tickets/compiler/TASK-0228-triage-test-subscript-getter-and-setter-do-not-trigger-duplicate-selecto/README.md) | Triage test_subscript_getter_and_setter_do_not_trigger_duplicate_selector | needs-triage | unranked |  |
| [TASK-0229](tickets/compiler/TASK-0229-triage-escaped-block-preserves-runtime-type-environment-for-product-mate/README.md) | Triage escaped_block_preserves_runtime_type_environment_for_product_materialization | needs-triage | unranked |  |
| [TASK-0230](tickets/compiler/TASK-0230-triage-generic-anonymous-products-materialize-distinct-exact-runtime-typ/README.md) | Triage generic_anonymous_products_materialize_distinct_exact_runtime_types | needs-triage | unranked |  |
| [TASK-0231](tickets/compiler/TASK-0231-triage-nested-generic-product-recipe-instantiates-recursively/README.md) | Triage nested_generic_product_recipe_instantiates_recursively | needs-triage | unranked |  |
| [TASK-0232](tickets/compiler/TASK-0232-triage-private-data-factory-has-representation-independent-optimization/README.md) | Triage private_data_factory_has_representation_independent_optimization | needs-triage | unranked |  |
| [TASK-0233](tickets/compiler/TASK-0233-triage-specialized-generic-call-carries-environment-into-exact-product-c/README.md) | Triage specialized_generic_call_carries_environment_into_exact_product_construction | needs-triage | unranked |  |
| [TASK-0235](tickets/compiler/TASK-0235-triage-tuple-and-record-exactness-ignores-representation-and-record-pres/README.md) | Triage tuple_and_record_exactness_ignores_representation_and_record_presentation_order | needs-triage | unranked |  |
| [TASK-0236](tickets/compiler/TASK-0236-triage-unprovable-anonymous-product-uses-dynamic-pack-route/README.md) | Triage unprovable_anonymous_product_uses_dynamic_pack_route | needs-triage | unranked |  |
| [TASK-0260](tickets/compiler/TASK-0260-triage-generated-constructor-marks-only-allocator-as-compiler-internal/README.md) | Triage generated_constructor_marks_only_allocator_as_compiler_internal | needs-triage | unranked |  |
| [TASK-0406](tickets/compiler/TASK-0406-the-new-field-syntax-and-the-set-on-const-hole/README.md) | The new field syntax, and the `@set`-on-`const` hole | deferred | unranked |  |
| [TASK-0407](tickets/compiler/TASK-0407-mixed-declared-inferred-fields-in-one-class-dec-annot-h/README.md) | Mixed declared / inferred fields in one class (DEC-ANNOT-H) | deferred | unranked |  |
| [TASK-0408](tickets/compiler/TASK-0408-derive-construct-emits-keyword-labeled-parameters-only/README.md) | `derive_construct` emits keyword-labeled parameters only | deferred | unranked |  |
| [TASK-0435](tickets/compiler/TASK-0435-reclaim-destructuring-scratch-slots-safely/README.md) | Reclaim destructuring scratch slots safely | deferred | unranked |  |
| [TASK-0453](tickets/compiler/TASK-0453-publish-generated-variant-getter-callable-metadata/README.md) | Publish generated variant getter callable metadata | in-progress | unranked |  |
| [TASK-0454](tickets/compiler/TASK-0454-implement-slot-only-data-component-projection-privacy/README.md) | Implement slot-only data component projection privacy | needs-triage | unranked |  |

## concurrency

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0122](tickets/concurrency/TASK-0122-system-schedule-pump-resumes-an-arity-1-entry-with-zero-args-failing-the/README.md) | `System.schedule` pump resumes an arity-1 entry with zero args, failing the run | needs-triage | unranked | E003 |
| [TASK-0128](tickets/concurrency/TASK-0128-explicit-return-in-a-fiber-entry-block-always-raises-deadframeerror/README.md) | Explicit `return` in a fiber entry block always raises `DeadFrameError` | needs-triage | unranked | E009 |
| [TASK-0050](tickets/concurrency/TASK-0050-async-settles-on-suspension/README.md) | Async settles on suspension | done | unranked | AUD-CONCURRENCY-001 |
| [TASK-0051](tickets/concurrency/TASK-0051-pending-continuations-settle-on-suspension/README.md) | Pending continuations settle on suspension | done | unranked | AUD-CONCURRENCY-002 |
| [TASK-0052](tickets/concurrency/TASK-0052-no-exclusive-wake-authority-or-wait-validation/README.md) | No exclusive wake authority or wait validation | done | unranked | AUD-CONCURRENCY-003 |
| [TASK-0053](tickets/concurrency/TASK-0053-stale-ready-entries-abort-the-pump/README.md) | Stale ready entries abort the pump | done | unranked | AUD-CONCURRENCY-004 |
| [TASK-0054](tickets/concurrency/TASK-0054-running-conflates-executing-and-waiting-for-a-child/README.md) | Running conflates executing and waiting for a child | done | unranked | AUD-CONCURRENCY-005 |
| [TASK-0055](tickets/concurrency/TASK-0055-isroot-misidentifies-unstarted-fibers/README.md) | IsRoot misidentifies unstarted Fibers | done | unranked | AUD-CONCURRENCY-006 |
| [TASK-0121](tickets/concurrency/TASK-0121-fiber-floor-failure-capture-drops-the-live-stack-without-closing-open-up/README.md) | Fiber-floor failure capture drops the live stack without closing open upvalues | done | unranked | E002 |
| [TASK-0123](tickets/concurrency/TASK-0123-future-await-can-never-suspend-a-fiber-its-own-wrapper-trips-the-restric/README.md) | `Future#await` can never suspend a fiber; its own wrapper trips the restricted-yield guard | done | unranked | E004 |
| [TASK-0126](tickets/concurrency/TASK-0126-future-async-settles-prematurely-when-its-action-await-s-wrong-value-sil/README.md) | `Future.async` settles prematurely when its action `await`s — wrong value, silently | superseded | unranked | E007 |
| [TASK-0127](tickets/concurrency/TASK-0127-scheduling-the-same-fiber-twice-fails-the-whole-run-the-pre-flight-refus/README.md) | Scheduling the same fiber twice fails the whole run — the pre-flight refusal rides the failure channel | superseded | unranked | E008 |
| [TASK-0129](tickets/concurrency/TASK-0129-scheduler-pumps-swallow-captured-task-errors-await-s-quiescence-diagnost/README.md) | Scheduler pumps swallow captured task errors; `await`'s quiescence diagnostic masks the real cause | done | unranked | E010 |
| [TASK-0134](tickets/concurrency/TASK-0134-reflective-perform-corrupts-fiber-floor-disproved/README.md) | Reflective perform corrupts fiber floor (disproved) | rejected | unranked | R001 |

## docs

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0099](tickets/docs/TASK-0099-reconcile-runtime-iteration-documentation/README.md) | Reconcile runtime iteration documentation | needs-triage | unranked | P5-AUD-008 |
| [TASK-0100](tickets/docs/TASK-0100-reconcile-spread-documentation-and-production-comments/README.md) | Reconcile spread documentation and production comments | needs-triage | unranked | P5-AUD-008 |
| [TASK-0104](tickets/docs/TASK-0104-completion-records-are-materially-insufficient/README.md) | Completion records are materially insufficient | needs-triage | unranked | P5-AUD-012 |
| [TASK-0105](tickets/docs/TASK-0105-final-commit-scope-and-ci-posture-reduce-auditability/README.md) | Final commit scope and CI posture reduce auditability | needs-triage | unranked | P5-AUD-013 |
| [TASK-0369](tickets/docs/TASK-0369-resolve-archon-rustdoc-warnings/README.md) | Resolve archon rustdoc warnings | needs-triage | unranked |  |
| [TASK-0370](tickets/docs/TASK-0370-resolve-telos-core-rustdoc-warnings/README.md) | Resolve telos-core rustdoc warnings | needs-triage | unranked |  |
| [TASK-0400](tickets/docs/TASK-0400-file-line-citations-rot-silently-and-no-check-exists/README.md) | `file:line` citations rot silently, and no check exists | deferred | unranked |  |
| [TASK-0401](tickets/docs/TASK-0401-trackers-go-wrong-about-whether-things-exist-faster-than-about-where-the/README.md) | Trackers go wrong about *whether things exist* faster than about *where they are* | deferred | unranked |  |

## editor

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0399](tickets/editor/TASK-0399-hover-may-still-answer-with-the-wrong-file-s-class-unaudited/README.md) | `hover` may still answer with the wrong file's class — unaudited | deferred | unranked |  |
| [TASK-0433](tickets/editor/TASK-0433-preserve-inherited-members-in-generated-completion-table/README.md) | Preserve inherited members in generated completion table | deferred | unranked |  |
| [TASK-0434](tickets/editor/TASK-0434-add-generated-core-table-drift-gate/README.md) | Add generated core table drift gate | deferred | unranked |  |
| [TASK-0398](tickets/editor/TASK-0398-u-classns-shipped-only-its-vm-half-the-lsp-still-merges-same-named-class/README.md) | U-CLASSNS shipped only its VM half — the LSP still merges same-named classes — **CLOSED 2026-07-20** | done | unranked |  |

## perf

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0007](tickets/perf/TASK-0007-per-instruction-metadata-is-wider-than-the-instruction-stream/README.md) | Per-instruction metadata is wider than the instruction stream | needs-triage | unranked | AUD-RUNTIME-005 |
| [TASK-0010](tickets/perf/TASK-0010-measure-redundant-rest-label-shape-decoding/README.md) | Measure redundant rest label/shape decoding | needs-triage | unranked | AUD-RUNTIME-005 |
| [TASK-0011](tickets/perf/TASK-0011-measure-native-diagnostic-name-reconstruction/README.md) | Measure native diagnostic name reconstruction | needs-triage | unranked | AUD-RUNTIME-005 |
| [TASK-0012](tickets/perf/TASK-0012-measure-temporary-rest-argument-copies/README.md) | Measure temporary rest argument copies | needs-triage | unranked | AUD-RUNTIME-005 |
| [TASK-0039](tickets/perf/TASK-0039-bilateral-operator-sends-lack-the-ordinary-inline-cache/README.md) | Bilateral operator sends lack the ordinary inline cache | needs-triage | unranked | RUNTIME-L17 |
| [TASK-0040](tickets/perf/TASK-0040-profile-capture-close-allocation/README.md) | Profile capture-close allocation | needs-triage | unranked | RUNTIME-L18 |
| [TASK-0041](tickets/perf/TASK-0041-profile-closure-creation-allocation/README.md) | Profile closure creation allocation | needs-triage | unranked | RUNTIME-L18 |
| [TASK-0042](tickets/perf/TASK-0042-profile-field-category-lookup/README.md) | Profile field category lookup | needs-triage | unranked | RUNTIME-L18 |
| [TASK-0043](tickets/perf/TASK-0043-profile-frame-metadata-and-dispatch-locality/README.md) | Profile frame metadata and dispatch locality | needs-triage | unranked | RUNTIME-L18 |
| [TASK-0045](tickets/perf/TASK-0045-immediate-arithmetic-goes-through-bigint-temporaries/README.md) | Immediate arithmetic goes through BigInt temporaries | needs-triage | unranked | RUNTIME-L22 |
| [TASK-0371](tickets/perf/TASK-0371-investigate-weave-memo-store-key-churn-timeout/README.md) | Investigate weave memo-store key churn timeout | needs-triage | unranked |  |
| [TASK-0391](tickets/perf/TASK-0391-supersend-does-a-runtime-name-lookup-whose-justification-is-now-dead/README.md) | `SuperSend` does a runtime name lookup whose justification is now dead | deferred | unranked |  |
| [TASK-0392](tickets/perf/TASK-0392-post-bootstrap-freeze-the-actual-h17-unlock/README.md) | Post-bootstrap freeze — the actual H17 unlock | deferred | unranked |  |
| [TASK-0412](tickets/perf/TASK-0412-map-lookup-re-enters-the-vm-per-probe-the-actual-map-numeric-lever/README.md) | `Map` lookup re-enters the VM per probe — the actual `map_numeric` lever | deferred | unranked |  |
| [TASK-0428](tickets/perf/TASK-0428-measure-variant-jump-tables/README.md) | Measure Variant jump tables | deferred | unranked |  |
| [TASK-0429](tickets/perf/TASK-0429-measure-decision-dag-factoring/README.md) | Measure Decision DAG factoring | deferred | unranked |  |
| [TASK-0430](tickets/perf/TASK-0430-measure-shared-prefix-factoring/README.md) | Measure Shared-prefix factoring | deferred | unranked |  |
| [TASK-0431](tickets/perf/TASK-0431-measure-payload-extraction-reuse/README.md) | Measure Payload extraction reuse | deferred | unranked |  |
| [TASK-0432](tickets/perf/TASK-0432-measure-candidate-set-optimization/README.md) | Measure Candidate-set optimization | deferred | unranked |  |
| [TASK-0442](tickets/perf/TASK-0442-measure-traceback-frame-vector-cloning/README.md) | Measure traceback frame vector cloning | deferred | unranked |  |
| [TASK-0451](tickets/perf/TASK-0451-design-compact-source-span-table/README.md) | Design compact source span table | deferred | unranked |  |

## runtime

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0458](tickets/runtime/TASK-0458-implement-canonical-runtime-testof-carrier-admission-and-membership-oper/README.md) | Implement canonical runtime TestOf carrier admission and membership operations | needs-triage | p0 |  |
| [TASK-0002](tickets/runtime/TASK-0002-super-dispatch-follows-a-replacement-class-instead-of-its-lexical-owner/README.md) | Super dispatch follows a replacement class instead of its lexical owner | needs-triage | unranked | AUD-RUNTIME-002 |
| [TASK-0003](tickets/runtime/TASK-0003-gc-tracing-omits-retained-lexical-and-layout-authority/README.md) | GC tracing omits retained lexical and layout authority | needs-triage | unranked | AUD-RUNTIME-003 |
| [TASK-0004](tickets/runtime/TASK-0004-validate-host-send-argument-shape-before-native-activation/README.md) | Validate host send argument shape before native activation | needs-triage | unranked | AUD-RUNTIME-004 |
| [TASK-0005](tickets/runtime/TASK-0005-bound-recursive-native-only-activation-depth/README.md) | Bound recursive native-only activation depth | needs-triage | unranked | AUD-RUNTIME-004 |
| [TASK-0006](tickets/runtime/TASK-0006-executable-chunks-remain-a-trusted-mutable-internal-representation/README.md) | Executable chunks remain a trusted, mutable internal representation | needs-triage | unranked | AUD-RUNTIME-005 |
| [TASK-0008](tickets/runtime/TASK-0008-public-fresh-run-reset-bypasses-close-before-truncate-discipline/README.md) | Public fresh-run reset bypasses close-before-truncate discipline | needs-triage | unranked | AUD-RUNTIME-005 |
| [TASK-0009](tickets/runtime/TASK-0009-nested-native-calls-lose-or-misattribute-diagnostic-context/README.md) | Nested native calls lose or misattribute diagnostic context | needs-triage | unranked | AUD-RUNTIME-005 |
| [TASK-0021](tickets/runtime/TASK-0021-raw-module-rerun-can-retain-stale-open-captures/README.md) | Raw module rerun can retain stale open captures | needs-triage | unranked | AUD-RUNTIME-013, RUNTIME-L05 |
| [TASK-0024](tickets/runtime/TASK-0024-strong-versus-weak-ownership-in-runtime-side-tables/README.md) | Strong versus weak ownership in runtime side tables | needs-triage | unranked | RUNTIME-L01 |
| [TASK-0025](tickets/runtime/TASK-0025-verify-nested-native-authority-gc-and-suspension-lifecycle/README.md) | Verify nested native authority, GC and suspension lifecycle | needs-triage | unranked | RUNTIME-L02 |
| [TASK-0027](tickets/runtime/TASK-0027-multiple-arity-and-capture-metadata-representations/README.md) | Multiple arity and capture metadata representations | needs-triage | unranked | RUNTIME-L04 |
| [TASK-0028](tickets/runtime/TASK-0028-scratch-slot-movement-and-open-captures/README.md) | Scratch-slot movement and open captures | needs-triage | unranked | RUNTIME-L06 |
| [TASK-0029](tickets/runtime/TASK-0029-map-set-re-entrant-hash-and-equality-bookkeeping/README.md) | Map/Set re-entrant hash and equality bookkeeping | needs-triage | unranked | RUNTIME-L07 |
| [TASK-0030](tickets/runtime/TASK-0030-out-of-range-field-reads-silently-become-none/README.md) | Out-of-range field reads silently become None | needs-triage | unranked | RUNTIME-L08 |
| [TASK-0031](tickets/runtime/TASK-0031-method-mutation-and-cache-base-name-invalidation-have-several-producers/README.md) | Method mutation and cache/base-name invalidation have several producers | needs-triage | unranked | RUNTIME-L09 |
| [TASK-0032](tickets/runtime/TASK-0032-runtime-typing-identity-after-class-replacement/README.md) | Runtime typing identity after class replacement | needs-triage | unranked | RUNTIME-L10 |
| [TASK-0033](tickets/runtime/TASK-0033-partially-initialized-object-escape-and-constructor-failure/README.md) | Partially initialized object escape and constructor failure | needs-triage | unranked | RUNTIME-L11 |
| [TASK-0034](tickets/runtime/TASK-0034-unwired-classes-and-mutable-hierarchy-assumptions/README.md) | Unwired classes and mutable hierarchy assumptions | needs-triage | unranked | RUNTIME-L12 |
| [TASK-0035](tickets/runtime/TASK-0035-invalid-runtime-variant-ids-degrade-to-object-behavior/README.md) | Invalid runtime variant IDs degrade to Object behavior | needs-triage | unranked | RUNTIME-L13 |
| [TASK-0036](tickets/runtime/TASK-0036-rust-eq-versus-language-numeric-equality/README.md) | Rust Eq versus language numeric equality | needs-triage | unranked | RUNTIME-L14 |
| [TASK-0037](tickets/runtime/TASK-0037-transformation-control-flow-inventory-can-drift/README.md) | Transformation control-flow inventory can drift | needs-triage | unranked | RUNTIME-L15 |
| [TASK-0038](tickets/runtime/TASK-0038-module-export-sends-bypass-parts-of-ordinary-dispatch/README.md) | Module-export sends bypass parts of ordinary dispatch | needs-triage | unranked | RUNTIME-L16 |
| [TASK-0044](tickets/runtime/TASK-0044-fixed-width-floor-division-and-remainder-edge/README.md) | Fixed-width floor division and remainder edge | needs-triage | unranked | RUNTIME-L19 |
| [TASK-0046](tickets/runtime/TASK-0046-string-sequence-views-lack-the-compiler-s-iteration-protocol/README.md) | String sequence views lack the compiler's iteration protocol | needs-triage | unranked | RUNTIME-L23 |
| [TASK-0047](tickets/runtime/TASK-0047-zero-capacity-reads-blur-eof-and-no-op/README.md) | Zero-capacity reads blur EOF and no-op | needs-triage | unranked | RUNTIME-L27 |
| [TASK-0048](tickets/runtime/TASK-0048-outstanding-buffered-operations-share-mutable-state/README.md) | Outstanding buffered operations share mutable state | needs-triage | unranked | RUNTIME-L28 |
| [TASK-0124](tickets/runtime/TASK-0124-a-non-local-return-through-bool-if-true-bool-if-false-comes-back-some-wr/README.md) | A non-local `return` through `bool_if_true`/`bool_if_false` comes back `Some`-wrapped | needs-triage | unranked | E005 |
| [TASK-0125](tickets/runtime/TASK-0125-reading-an-inherited-field-reports-read-before-write-and-following-the-m/README.md) | Reading an inherited field reports "Read-before-write", and following the message's advice silently creates a second slot | needs-triage | unranked | E006 |
| [TASK-0194](tickets/runtime/TASK-0194-triage-contextual-realization-preserves-side-effect-order/README.md) | Triage contextual_realization_preserves_side_effect_order | needs-triage | unranked |  |
| [TASK-0195](tickets/runtime/TASK-0195-triage-contextual-realization-survives-collection-pressure/README.md) | Triage contextual_realization_survives_collection_pressure | needs-triage | unranked |  |
| [TASK-0196](tickets/runtime/TASK-0196-triage-native-imaginary-literals-and-basis-products-are-runtime-values/README.md) | Triage native_imaginary_literals_and_basis_products_are_runtime_values | needs-triage | unranked |  |
| [TASK-0197](tickets/runtime/TASK-0197-triage-open-world-real-embedding-keeps-exact-user-target-type/README.md) | Triage open_world_real_embedding_keeps_exact_user_target_type | needs-triage | unranked |  |
| [TASK-0198](tickets/runtime/TASK-0198-triage-scalar-basis-operand-orders-have-the-same-exact-value/README.md) | Triage scalar_basis_operand_orders_have_the_same_exact_value | needs-triage | unranked |  |
| [TASK-0199](tickets/runtime/TASK-0199-triage-complex-elementary-families-match-independent-finite-references/README.md) | Triage complex_elementary_families_match_independent_finite_references | needs-triage | unranked |  |
| [TASK-0200](tickets/runtime/TASK-0200-triage-complex-elementary-finite-matrix-matches-independent-cut-and-smal/README.md) | Triage complex_elementary_finite_matrix_matches_independent_cut_and_small_references | needs-triage | unranked |  |
| [TASK-0201](tickets/runtime/TASK-0201-triage-complex-elementary-scaled-and-branch-edge-discriminators/README.md) | Triage complex_elementary_scaled_and_branch_edge_discriminators | needs-triage | unranked |  |
| [TASK-0202](tickets/runtime/TASK-0202-triage-complex-integer-and-principal-powers-preserve-exactness-and-zero/README.md) | Triage complex_integer_and_principal_powers_preserve_exactness_and_zero_endpoints | needs-triage | unranked |  |
| [TASK-0203](tickets/runtime/TASK-0203-triage-complex-nonfinite-and-signed-cut-cases-follow-the-backend-contrac/README.md) | Triage complex_nonfinite_and_signed_cut_cases_follow_the_backend_contract | needs-triage | unranked |  |
| [TASK-0204](tickets/runtime/TASK-0204-triage-complex-scaled-elementary-functions-match-high-precision-referenc/README.md) | Triage complex_scaled_elementary_functions_match_high_precision_references | needs-triage | unranked |  |
| [TASK-0205](tickets/runtime/TASK-0205-triage-fiber-state-inspection-during-yield/README.md) | Triage fiber_state_inspection_during_yield | needs-triage | unranked |  |
| [TASK-0206](tickets/runtime/TASK-0206-triage-exact-combinatorics-handles-boundaries-and-arbitrary-precision/README.md) | Triage exact_combinatorics_handles_boundaries_and_arbitrary_precision | needs-triage | unranked |  |
| [TASK-0207](tickets/runtime/TASK-0207-triage-exact-combinatorics-rejects-invalid-domains-and-honors-resource-l/README.md) | Triage exact_combinatorics_rejects_invalid_domains_and_honors_resource_limits | needs-triage | unranked |  |
| [TASK-0208](tickets/runtime/TASK-0208-triage-float-representation-methods-and-stable-reductions-cover-boundari/README.md) | Triage float_representation_methods_and_stable_reductions_cover_boundaries | needs-triage | unranked |  |
| [TASK-0209](tickets/runtime/TASK-0209-triage-integer-math-covers-isqrt-boundaries-and-large-perfect-squares/README.md) | Triage integer_math_covers_isqrt_boundaries_and_large_perfect_squares | needs-triage | unranked |  |
| [TASK-0210](tickets/runtime/TASK-0210-triage-integer-math-keeps-existing-limits-and-divides-before-multiplying/README.md) | Triage integer_math_keeps_existing_limits_and_divides_before_multiplying | needs-triage | unranked |  |
| [TASK-0211](tickets/runtime/TASK-0211-triage-integer-math-respects-numeric-limits-in-intermediate-results/README.md) | Triage integer_math_respects_numeric_limits_in_intermediate_results | needs-triage | unranked |  |
| [TASK-0212](tickets/runtime/TASK-0212-triage-integer-math-satisfies-gcd-lcm-and-isqrt-laws-for-large-values/README.md) | Triage integer_math_satisfies_gcd_lcm_and_isqrt_laws_for_large_values | needs-triage | unranked |  |
| [TASK-0213](tickets/runtime/TASK-0213-triage-isqrt-rejects-negative-exact-inputs-with-argument-error/README.md) | Triage isqrt_rejects_negative_exact_inputs_with_argument_error | needs-triage | unranked |  |
| [TASK-0214](tickets/runtime/TASK-0214-triage-log-sum-exp-preserves-extreme-values-and-small-corrections/README.md) | Triage log_sum_exp_preserves_extreme_values_and_small_corrections | needs-triage | unranked |  |
| [TASK-0215](tickets/runtime/TASK-0215-triage-numerics-modules-compile-and-run-as-one-public-client/README.md) | Triage numerics_modules_compile_and_run_as_one_public_client | needs-triage | unranked |  |
| [TASK-0216](tickets/runtime/TASK-0216-triage-probability-helpers-normalize-extremes-without-replaying-or-mutat/README.md) | Triage probability_helpers_normalize_extremes_without_replaying_or_mutating_inputs | needs-triage | unranked |  |
| [TASK-0217](tickets/runtime/TASK-0217-triage-probability-helpers-preserve-distinct-error-categories/README.md) | Triage probability_helpers_preserve_distinct_error_categories | needs-triage | unranked |  |
| [TASK-0218](tickets/runtime/TASK-0218-triage-public-statistics-family-applies-its-recipe-after-live-member-sel/README.md) | Triage public_statistics_family_applies_its_recipe_after_live_member_selection | needs-triage | unranked |  |
| [TASK-0219](tickets/runtime/TASK-0219-triage-special-functions-reject-invalid-domains-and-unrepresentable-log/README.md) | Triage special_functions_reject_invalid_domains_and_unrepresentable_log_results | needs-triage | unranked |  |
| [TASK-0220](tickets/runtime/TASK-0220-triage-statistics-mean-preserves-empty-input-error/README.md) | Triage statistics_mean_preserves_empty_input_error | needs-triage | unranked |  |
| [TASK-0237](tickets/runtime/TASK-0237-triage-canonical-range-result-lowering-keeps-variant-identity/README.md) | Triage canonical_range_result_lowering_keeps_variant_identity | needs-triage | unranked |  |
| [TASK-0238](tickets/runtime/TASK-0238-triage-p6-mutable-hash-families-preserve-callback-snapshot-and-gc-contra/README.md) | Triage p6_mutable_hash_families_preserve_callback_snapshot_and_gc_contracts | needs-triage | unranked |  |
| [TASK-0239](tickets/runtime/TASK-0239-triage-indexed-dict-duplicate-result-preserves-state/README.md) | Triage indexed_dict_duplicate_result_preserves_state | needs-triage | unranked |  |
| [TASK-0240](tickets/runtime/TASK-0240-triage-indexed-dict-invalid-index-result-preserves-state/README.md) | Triage indexed_dict_invalid_index_result_preserves_state | needs-triage | unranked |  |
| [TASK-0241](tickets/runtime/TASK-0241-triage-ordered-set-duplicate-replace-is-atomic/README.md) | Triage ordered_set_duplicate_replace_is_atomic | needs-triage | unranked |  |
| [TASK-0242](tickets/runtime/TASK-0242-triage-dynamic-subscripts-respect-put-and-assignment-result/README.md) | Triage dynamic_subscripts_respect_put_and_assignment_result | needs-triage | unranked |  |
| [TASK-0243](tickets/runtime/TASK-0243-triage-generic-spread-accepts-range-user-iterable-and-bounded-pipeline/README.md) | Triage generic_spread_accepts_range_user_iterable_and_bounded_pipeline | needs-triage | unranked |  |
| [TASK-0244](tickets/runtime/TASK-0244-triage-positional-spread-captures-pack-for-tuple-unit-and-iterable-lanes/README.md) | Triage positional_spread_captures_pack_for_tuple_unit_and_iterable_lanes | needs-triage | unranked |  |
| [TASK-0245](tickets/runtime/TASK-0245-triage-computed-label-validation-precedes-its-value-expression/README.md) | Triage computed_label_validation_precedes_its_value_expression | needs-triage | unranked |  |
| [TASK-0246](tickets/runtime/TASK-0246-triage-duplicate-from-earlier-expansion-prevents-later-explicit-value/README.md) | Triage duplicate_from_earlier_expansion_prevents_later_explicit_value | needs-triage | unranked |  |
| [TASK-0247](tickets/runtime/TASK-0247-triage-labeled-and-complete-expansion-edge-errors-are-structured/README.md) | Triage labeled_and_complete_expansion_edge_errors_are_structured | needs-triage | unranked |  |
| [TASK-0248](tickets/runtime/TASK-0248-triage-p3-pack-spreading-preserves-lanes-and-fuses-builders/README.md) | Triage p3_pack_spreading_preserves_lanes_and_fuses_builders | needs-triage | unranked |  |
| [TASK-0249](tickets/runtime/TASK-0249-triage-positional-spread-reuses-e3-at-the-actual-pack-site/README.md) | Triage positional_spread_reuses_e3_at_the_actual_pack_site | needs-triage | unranked |  |
| [TASK-0250](tickets/runtime/TASK-0250-triage-put-is-an-ordinary-subscript-label-and-rhs-stays-separate/README.md) | Triage put_is_an_ordinary_subscript_label_and_rhs_stays_separate | needs-triage | unranked |  |
| [TASK-0251](tickets/runtime/TASK-0251-triage-receiver-runs-first-spread-operand-runs-once-and-generic-spread-f/README.md) | Triage receiver_runs_first_spread_operand_runs_once_and_generic_spread_finishes_before_later_item | needs-triage | unranked |  |
| [TASK-0252](tickets/runtime/TASK-0252-triage-persistent-hash-cv05-06-07-full-hash-collisions/README.md) | Triage persistent_hash_cv05_06_07_full_hash_collisions | needs-triage | unranked |  |
| [TASK-0253](tickets/runtime/TASK-0253-triage-persistent-hash-cv14-15-callback-error-recovery/README.md) | Triage persistent_hash_cv14_15_callback_error_recovery | needs-triage | unranked |  |
| [TASK-0254](tickets/runtime/TASK-0254-triage-persistent-hash-cv16-17-reentrant-read-and-forced-gc/README.md) | Triage persistent_hash_cv16_17_reentrant_read_and_forced_gc | needs-triage | unranked |  |
| [TASK-0255](tickets/runtime/TASK-0255-triage-slice-buffer-cross-family-views-mutation-gc-and-representation-in/README.md) | Triage slice_buffer_cross_family_views_mutation_gc_and_representation_invariants | needs-triage | unranked |  |
| [TASK-0256](tickets/runtime/TASK-0256-triage-explicit-vector-evaluates-elements-once-in-source-order-and-suppo/README.md) | Triage explicit_vector_evaluates_elements_once_in_source_order_and_supports_zero_extent | needs-triage | unranked |  |
| [TASK-0257](tickets/runtime/TASK-0257-triage-vector-fixed-and-exact-spread-construction-preserve-native-identi/README.md) | Triage vector_fixed_and_exact_spread_construction_preserve_native_identity_and_order | needs-triage | unranked |  |
| [TASK-0258](tickets/runtime/TASK-0258-triage-vector-read-iteration-equality-hash-and-conversion-surfaces-work/README.md) | Triage vector_read_iteration_equality_hash_and_conversion_surfaces_work | needs-triage | unranked |  |
| [TASK-0259](tickets/runtime/TASK-0259-triage-checked-global-traps/README.md) | Triage checked_global_traps | needs-triage | unranked |  |
| [TASK-0261](tickets/runtime/TASK-0261-triage-depth-error-is-an-ordinary-catchable-raise/README.md) | Triage depth_error_is_an_ordinary_catchable_raise | needs-triage | unranked |  |
| [TASK-0262](tickets/runtime/TASK-0262-triage-dnu-chain-trips-the-ph-counter-not-the-native-one/README.md) | Triage dnu_chain_trips_the_ph_counter_not_the_native_one | needs-triage | unranked |  |
| [TASK-0263](tickets/runtime/TASK-0263-triage-native-reentry-is-bounded/README.md) | Triage native_reentry_is_bounded | needs-triage | unranked |  |
| [TASK-0264](tickets/runtime/TASK-0264-triage-ph-call-depth-is-bounded/README.md) | Triage ph_call_depth_is_bounded | needs-triage | unranked |  |
| [TASK-0265](tickets/runtime/TASK-0265-triage-traceback-survives-a-frame-that-executed-nothing/README.md) | Triage traceback_survives_a_frame_that_executed_nothing | needs-triage | unranked |  |
| [TASK-0266](tickets/runtime/TASK-0266-triage-captured-method-allows-subclass-layout-and-lexical-super/README.md) | Triage captured_method_allows_subclass_layout_and_lexical_super | needs-triage | unranked |  |
| [TASK-0267](tickets/runtime/TASK-0267-triage-captured-method-nested-native-block-preserves-foreign-layout-guar/README.md) | Triage captured_method_nested_native_block_preserves_foreign_layout_guard | needs-triage | unranked |  |
| [TASK-0268](tickets/runtime/TASK-0268-triage-family-labeled-subscript-setter-keeps-tuple-and-rhs-lanes-separat/README.md) | Triage family_labeled_subscript_setter_keeps_tuple_and_rhs_lanes_separate | needs-triage | unranked |  |
| [TASK-0269](tickets/runtime/TASK-0269-triage-make-family-compiles-pattern-object-without-punctuation-heuristic/README.md) | Triage make_family_compiles_pattern_object_without_punctuation_heuristic | needs-triage | unranked |  |
| [TASK-0270](tickets/runtime/TASK-0270-triage-make-family-uses-explicit-exact-discriminator/README.md) | Triage make_family_uses_explicit_exact_discriminator | needs-triage | unranked |  |
| [TASK-0271](tickets/runtime/TASK-0271-triage-pattern-subscript-family-labeled-setter-preserves-tuple-and-rhs-l/README.md) | Triage pattern_subscript_family_labeled_setter_preserves_tuple_and_rhs_lanes | needs-triage | unranked |  |
| [TASK-0272](tickets/runtime/TASK-0272-triage-shape-aware-subscript-setter-reads-structural-and-rhs-lanes/README.md) | Triage shape_aware_subscript_setter_reads_structural_and_rhs_lanes | needs-triage | unranked |  |
| [TASK-0273](tickets/runtime/TASK-0273-triage-cli-reports-oversized-send-as-a-single-compile-diagnostic/README.md) | Triage cli_reports_oversized_send_as_a_single_compile_diagnostic | needs-triage | unranked |  |
| [TASK-0274](tickets/runtime/TASK-0274-triage-generated-constructor-with-256-fields-is-a-compile-error/README.md) | Triage generated_constructor_with_256_fields_is_a_compile_error | needs-triage | unranked |  |
| [TASK-0275](tickets/runtime/TASK-0275-triage-ordinary-send-with-255-arguments-compiles-and-executes/README.md) | Triage ordinary_send_with_255_arguments_compiles_and_executes | needs-triage | unranked |  |
| [TASK-0279](tickets/runtime/TASK-0279-triage-abstract-class-construction-is-rejected/README.md) | Triage abstract_class_construction_is_rejected | needs-triage | unranked |  |
| [TASK-0280](tickets/runtime/TASK-0280-triage-subclass-with-unresolved-abstract-member-remains-abstract/README.md) | Triage subclass_with_unresolved_abstract_member_remains_abstract | needs-triage | unranked |  |
| [TASK-0281](tickets/runtime/TASK-0281-triage-enum-root-direct-instantiation-remains-rejected/README.md) | Triage enum_root_direct_instantiation_remains_rejected | needs-triage | unranked |  |
| [TASK-0282](tickets/runtime/TASK-0282-triage-enum-root-instantiation-is-rejected/README.md) | Triage enum_root_instantiation_is_rejected | needs-triage | unranked |  |
| [TASK-0283](tickets/runtime/TASK-0283-triage-pat-ctx-07-for-pattern-binds-each-item/README.md) | Triage pat_ctx_07_for_pattern_binds_each_item | needs-triage | unranked |  |
| [TASK-0284](tickets/runtime/TASK-0284-triage-concrete-associated-iterator-preserves-state-freshness-identity-a/README.md) | Triage concrete_associated_iterator_preserves_state_freshness_identity_and_exhaustion | needs-triage | unranked |  |
| [TASK-0285](tickets/runtime/TASK-0285-triage-direct-field-delegation-executes-as-ordinary-accessors/README.md) | Triage direct_field_delegation_executes_as_ordinary_accessors | needs-triage | unranked |  |
| [TASK-0286](tickets/runtime/TASK-0286-triage-high-density-trait-conformance-stress-program-preserves-exact-evi/README.md) | Triage high_density_trait_conformance_stress_program_preserves_exact_evidence_and_runtime_results | needs-triage | unranked |  |
| [TASK-0287](tickets/runtime/TASK-0287-triage-temporary-current-loaded-publication-allocation-census/README.md) | Triage temporary_current_loaded_publication_allocation_census | needs-triage | unranked |  |
| [TASK-0288](tickets/runtime/TASK-0288-triage-retained-random-fixture-replacement-publishes-current-source/README.md) | Triage retained_random_fixture_replacement_publishes_current_source | needs-triage | unranked |  |
| [TASK-0289](tickets/runtime/TASK-0289-triage-repeated-full-vms-reuse-global-compiler-work/README.md) | Triage repeated_full_vms_reuse_global_compiler_work | needs-triage | unranked |  |
| [TASK-0368](tickets/runtime/TASK-0368-reconcile-floor-census-with-installed-runtime-bindings/README.md) | Reconcile floor census with installed runtime bindings | needs-triage | unranked |  |
| [TASK-0393](tickets/runtime/TASK-0393-review-none-source-stub-completion/README.md) | Review None source stub completion | deferred | unranked |  |
| [TASK-0394](tickets/runtime/TASK-0394-unify-sealing-representation-if-still-duplicated/README.md) | Unify sealing representation if still duplicated | deferred | unranked |  |
| [TASK-0395](tickets/runtime/TASK-0395-sealed-classes-s-value-is-now-redundant-with-its-key-and-nothing-pins-th/README.md) | `sealed_classes`'s value is now redundant with its key — and nothing pins that | deferred | unranked |  |
| [TASK-0396](tickets/runtime/TASK-0396-the-nested-class-ban-is-a-syntax-rule-not-an-invariant/README.md) | The nested-class ban is a syntax rule, not an invariant | deferred | unranked |  |
| [TASK-0397](tickets/runtime/TASK-0397-kernel-override-coverage-no-longer-exercises-the-telos-path-by-design-an/README.md) | Kernel override coverage no longer exercises the `.telos` path — by design, and it is a real hole | deferred | unranked |  |
| [TASK-0402](tickets/runtime/TASK-0402-blocker-map-set-reentrant-hash-invalidates-a-live-slot-index/README.md) | BLOCKER — `Map`/`Set` reentrant `hash`/`==` invalidates a live slot index | deferred | unranked |  |
| [TASK-0403](tickets/runtime/TASK-0403-error-handling-md-6-documents-three-examples-that-cannot-work-today/README.md) | `error-handling.md` §6 documents three examples that cannot work today | deferred | unranked |  |
| [TASK-0404](tickets/runtime/TASK-0404-block-on-rustdoc-contradicts-block-on-s-behavior/README.md) | `block_on` rustdoc contradicts `block_on`'s behavior | deferred | unranked |  |
| [TASK-0405](tickets/runtime/TASK-0405-no-compile-error-renderer-exists-every-compile-error-span-is-carried-and/README.md) | No compile-error renderer exists — every compile-error span is carried and dropped | deferred | unranked |  |
| [TASK-0413](tickets/runtime/TASK-0413-review-owed-block-on-now-unwinds-before-probing-changing-core-unwind-ord/README.md) | REVIEW OWED — `Block#on` now unwinds before probing, changing core unwind order | deferred | unranked |  |
| [TASK-0414](tickets/runtime/TASK-0414-design-cpu-instruction-execution-budget/README.md) | Design CPU/instruction execution budget | deferred | unranked |  |
| [TASK-0415](tickets/runtime/TASK-0415-design-runtime-allocation-budget/README.md) | Design runtime allocation budget | deferred | unranked |  |
| [TASK-0416](tickets/runtime/TASK-0416-max-native-reentry-is-a-proxy-and-the-resource-it-proxies-varies-by-thre/README.md) | `MAX_NATIVE_REENTRY` is a proxy, and the resource it proxies varies by thread | deferred | unranked |  |
| [TASK-0417](tickets/runtime/TASK-0417-compile-error-diagnostics-carry-no-span/README.md) | Compile-error diagnostics carry no span | deferred | unranked |  |
| [TASK-0418](tickets/runtime/TASK-0418-two-independent-run-paths-must-be-kept-in-reporting-sync/README.md) | Two independent run paths must be kept in reporting-sync | deferred | unranked |  |
| [TASK-0419](tickets/runtime/TASK-0419-replsession-writes-to-stdout-stderr-and-cannot-be-embedded-silently/README.md) | `ReplSession` writes to stdout/stderr and cannot be embedded silently | deferred | unranked |  |
| [TASK-0420](tickets/runtime/TASK-0420-tdr-0059-s-per-mode-obligation-has-no-enforcement/README.md) | TDR-0059's per-mode obligation has no enforcement | deferred | unranked |  |
| [TASK-0441](tickets/runtime/TASK-0441-review-traceback-frame-ordering/README.md) | Review traceback frame ordering | deferred | unranked |  |
| [TASK-0443](tickets/runtime/TASK-0443-verify-frame-header-rendering/README.md) | Verify frame header rendering | deferred | unranked |  |
| [TASK-0445](tickets/runtime/TASK-0445-review-dead-runtimeerror-variants/README.md) | Review dead RuntimeError variants | deferred | unranked |  |
| [TASK-0446](tickets/runtime/TASK-0446-avoid-rust-debug-leaks-in-guest-errors/README.md) | Avoid Rust Debug leaks in guest errors | deferred | unranked |  |
| [TASK-0447](tickets/runtime/TASK-0447-design-near-miss-selector-suggestions/README.md) | Design near-miss selector suggestions | deferred | unranked |  |
| [TASK-0448](tickets/runtime/TASK-0448-audit-typed-catch-reification/README.md) | Audit typed catch reification | deferred | unranked |  |
| [TASK-0452](tickets/runtime/TASK-0452-expose-error-stacktrace-reflection/README.md) | Expose Error stackTrace reflection | deferred | unranked |  |
| [TASK-0455](tickets/runtime/TASK-0455-retain-exact-specializations-of-nested-compressed-option-values/README.md) | Retain exact specializations of nested compressed Option values | in-progress | unranked |  |
| [TASK-0026](tickets/runtime/TASK-0026-rest-parameter-shape-acceptance-checks-count-but-may-not-check-fixed-lab/README.md) | Rest-parameter shape acceptance checks count but may not check fixed labels | rejected | unranked | RUNTIME-L03 |
| [TASK-0120](tickets/runtime/TASK-0120-block-ensure-frees-the-protected-block-s-pending-result-if-the-cleanup-c/README.md) | `block_ensure` frees the protected block's pending result if the cleanup collects | done | unranked | E001 |
| [TASK-0439](tickets/runtime/TASK-0439-traceback-source-unwrap-panic/README.md) | Traceback source unwrap panic | done | unranked |  |
| [TASK-0440](tickets/runtime/TASK-0440-traceback-instruction-pointer-underflow/README.md) | Traceback instruction pointer underflow | done | unranked |  |

## semantic

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0457](tickets/semantic/TASK-0457-support-value-domain-static-applications-in-type-annotations/README.md) | Support value-domain static applications in type annotations | needs-triage | p1 |  |
| [TASK-0064](tickets/semantic/TASK-0064-tuple-subtype-checking-ignores-labeled-entry-order/README.md) | Tuple subtype checking ignores labeled-entry order | needs-triage | unranked | INC-002 |
| [TASK-0065](tickets/semantic/TASK-0065-union-target-subtype-checking-short-circuits-on-blocked-candidates/README.md) | Union-target subtype checking short-circuits on blocked candidates | needs-triage | unranked | INC-003 |
| [TASK-0070](tickets/semantic/TASK-0070-semantic-update-failure-can-be-published-as-an-apparently-complete-snaps/README.md) | Semantic update failure can be published as an apparently complete snapshot | needs-triage | unranked | INC-007 |
| [TASK-0071](tickets/semantic/TASK-0071-infallible-module-update-loses-an-uncommitted-semantic-delta-after-a-fai/README.md) | Infallible module update loses an uncommitted semantic delta after a failed publication | needs-triage | unranked | INC-011 |
| [TASK-0086](tickets/semantic/TASK-0086-determine-typeview-materialize-checked-self-binding-contract/README.md) | Determine TypeView materialize_checked Self binding contract | needs-triage | unranked |  |
| [TASK-0087](tickets/semantic/TASK-0087-determine-nested-dynamic-materialization-contract/README.md) | Determine nested Dynamic materialization contract | needs-triage | unranked |  |
| [TASK-0088](tickets/semantic/TASK-0088-positional-expansion-still-establishes-iterability-structurally/README.md) | Positional expansion still establishes iterability structurally | needs-triage | unranked | P5-AUD-001 |
| [TASK-0089](tickets/semantic/TASK-0089-positional-expansion-runtime-trait-environments-are-not-rooted/README.md) | Positional expansion runtime trait environments are not rooted | needs-triage | unranked | P5-AUD-002 |
| [TASK-0090](tickets/semantic/TASK-0090-type-iterator-defaults-without-dynamic-erasure/README.md) | Type iterator defaults without Dynamic erasure | needs-triage | unranked | P5-AUD-003 |
| [TASK-0091](tickets/semantic/TASK-0091-preserve-item-in-flatmap-and-flatten/README.md) | Preserve Item in flatMap and flatten | needs-triage | unranked | P5-AUD-003 |
| [TASK-0092](tickets/semantic/TASK-0092-preserve-item-in-zip-and-indexing/README.md) | Preserve Item in zip and indexing | needs-triage | unranked | P5-AUD-003 |
| [TASK-0093](tickets/semantic/TASK-0093-verify-chainiterator-published-item-contract/README.md) | Verify ChainIterator published Item contract | needs-triage | unranked | P5-AUD-003 |
| [TASK-0094](tickets/semantic/TASK-0094-restore-eager-collection-transform-api/README.md) | Restore eager collection transform API | needs-triage | unranked | P5-AUD-004 |
| [TASK-0095](tickets/semantic/TASK-0095-restore-collection-isempty-api/README.md) | Restore collection isEmpty API | needs-triage | unranked | P5-AUD-004 |
| [TASK-0096](tickets/semantic/TASK-0096-tuple-refrange-dynamic-item-cannot-publish-a-usable-canonical-lane/README.md) | Tuple/RefRange `Dynamic` Item cannot publish a usable canonical lane | needs-triage | unranked | P5-AUD-005 |
| [TASK-0097](tickets/semantic/TASK-0097-single-lane-for-leaks-one-operand-on-natural-exhaustion/README.md) | Single-lane `for` leaks one operand on natural exhaustion | needs-triage | unranked | P5-AUD-006 |
| [TASK-0098](tickets/semantic/TASK-0098-active-corpus-still-encodes-superseded-cursor-repeatability-semantics/README.md) | Active corpus still encodes superseded cursor/repeatability semantics | needs-triage | unranked | P5-AUD-007 |
| [TASK-0101](tickets/semantic/TASK-0101-tuple-zipped-reintroduces-structural-iterator-behavior-internally/README.md) | `Tuple.zipped` reintroduces structural iterator behavior internally | needs-triage | unranked | P5-AUD-009 |
| [TASK-0102](tickets/semantic/TASK-0102-inline-implicit-universe-semantic-support-is-a-hard-coded-shadow-prelude/README.md) | Inline implicit-Universe semantic support is a hard-coded shadow prelude | needs-triage | unranked | P5-AUD-010 |
| [TASK-0103](tickets/semantic/TASK-0103-missing-runtime-generic-bindings-silently-degrade-to-dynamic/README.md) | Missing runtime generic bindings silently degrade to Dynamic | needs-triage | unranked | P5-AUD-011 |
| [TASK-0133](tickets/semantic/TASK-0133-investigate-selective-import-failure-for-unsupported-export/README.md) | Investigate selective import failure for Unsupported export | needs-triage | unranked | E012 |
| [TASK-0136](tickets/semantic/TASK-0136-stack-overflow-aborts-the-semantic-test-binary/README.md) | stack overflow aborts the semantic test binary | needs-triage | unranked | F-002 |
| [TASK-0139](tickets/semantic/TASK-0139-duplicate-annotationunsupported-and-a-cascade-typemismatch/README.md) | duplicate `AnnotationUnsupported` and a cascade `TypeMismatch` | needs-triage | unranked | F-006 |
| [TASK-0144](tickets/semantic/TASK-0144-triage-universe-future-preserves-payload-types-through-async-map-then-an/README.md) | Triage universe_future_preserves_payload_types_through_async_map_then_and_await | needs-triage | unranked | F-003 |
| [TASK-0145](tickets/semantic/TASK-0145-triage-universe-future-rejects-incompatible-settlement-chaining-and-reco/README.md) | Triage universe_future_rejects_incompatible_settlement_chaining_and_recovery | needs-triage | unranked | F-003 |
| [TASK-0146](tickets/semantic/TASK-0146-triage-source-universe-integer-constants-and-trait-defaults-publish-to-c/README.md) | Triage source_universe_integer_constants_and_trait_defaults_publish_to_clients | needs-triage | unranked | F-003 |
| [TASK-0147](tickets/semantic/TASK-0147-triage-test-block-and-control-flow-typing/README.md) | Triage test_block_and_control_flow_typing | needs-triage | unranked | F-003 |
| [TASK-0148](tickets/semantic/TASK-0148-triage-test-native-surface-conformance/README.md) | Triage test_native_surface_conformance | needs-triage | unranked | F-003 |
| [TASK-0149](tickets/semantic/TASK-0149-triage-published-module-body-analysis-attaches-bindings-through-source-i/README.md) | Triage published_module_body_analysis_attaches_bindings_through_source_index | needs-triage | unranked | F-003 |
| [TASK-0150](tickets/semantic/TASK-0150-triage-universe-numbers-runtime-binding-attaches-to-its-module-source-si/README.md) | Triage universe_numbers_runtime_binding_attaches_to_its_module_source_site | needs-triage | unranked | F-003 |
| [TASK-0151](tickets/semantic/TASK-0151-triage-annotation-diagnostic-root-cause-marks-binding-without-erasing-va/README.md) | Triage annotation_diagnostic_root_cause_marks_binding_without_erasing_value | needs-triage | unranked | F-003 |
| [TASK-0152](tickets/semantic/TASK-0152-triage-contextual-product-components-propagate-to-nested-literals/README.md) | Triage contextual_product_components_propagate_to_nested_literals | needs-triage | unranked | F-003 |
| [TASK-0153](tickets/semantic/TASK-0153-triage-test-bidirectional-empty-collections/README.md) | Triage test_bidirectional_empty_collections | needs-triage | unranked | F-003 |
| [TASK-0154](tickets/semantic/TASK-0154-triage-contextual-empty-list-inherits-expected-contract-authority/README.md) | Triage contextual_empty_list_inherits_expected_contract_authority | needs-triage | unranked | F-003 |
| [TASK-0155](tickets/semantic/TASK-0155-triage-assumed-expansion-weakens-aggregate/README.md) | Triage assumed_expansion_weakens_aggregate | needs-triage | unranked | F-003 |
| [TASK-0156](tickets/semantic/TASK-0156-triage-assumed-list-element-weakens-aggregate/README.md) | Triage assumed_list_element_weakens_aggregate | needs-triage | unranked | F-003 |
| [TASK-0157](tickets/semantic/TASK-0157-triage-list-unknown-element-does-not-disappear/README.md) | Triage list_unknown_element_does_not_disappear | needs-triage | unranked | F-003 |
| [TASK-0158](tickets/semantic/TASK-0158-triage-map-expansion-does-not-fabricate-record-row/README.md) | Triage map_expansion_does_not_fabricate_record_row | needs-triage | unranked | F-003 |
| [TASK-0159](tickets/semantic/TASK-0159-triage-unknown-expansions-do-not-disappear/README.md) | Triage unknown_expansions_do_not_disappear | needs-triage | unranked | F-003 |
| [TASK-0160](tickets/semantic/TASK-0160-triage-golden-07-unknown-authority/README.md) | Triage golden_07_unknown_authority | needs-triage | unranked | F-003 |
| [TASK-0161](tickets/semantic/TASK-0161-triage-binding-attachment-incident-does-not-hide-expression-attachment/README.md) | Triage binding_attachment_incident_does_not_hide_expression_attachment | needs-triage | unranked | F-003 |
| [TASK-0162](tickets/semantic/TASK-0162-triage-formal-projection-preserves-causal-invalidity-and-binding-contrac/README.md) | Triage formal_projection_preserves_causal_invalidity_and_binding_contracts | needs-triage | unranked | F-003 |
| [TASK-0163](tickets/semantic/TASK-0163-triage-class-cannot-inherit-from-data-incremental/README.md) | Triage class_cannot_inherit_from_data_incremental | needs-triage | unranked | F-003 |
| [TASK-0164](tickets/semantic/TASK-0164-triage-structural-wrapper-cannot-hide-local-existential-escape/README.md) | Triage structural_wrapper_cannot_hide_local_existential_escape | needs-triage | unranked | F-003 |
| [TASK-0165](tickets/semantic/TASK-0165-triage-test-matrix-1-record-row-subtyping-and-unification/README.md) | Triage test_matrix_1_record_row_subtyping_and_unification | needs-triage | unranked | F-003 |
| [TASK-0166](tickets/semantic/TASK-0166-triage-bare-generic-type-tests-preserve-applied-facts-through-branch-and/README.md) | Triage bare_generic_type_tests_preserve_applied_facts_through_branch_and_loop_joins | needs-triage | unranked | F-003 |
| [TASK-0167](tickets/semantic/TASK-0167-triage-infer-generic-method-call-with-associated-specialization/README.md) | Triage infer_generic_method_call_with_associated_specialization | needs-triage | unranked | F-003 |
| [TASK-0168](tickets/semantic/TASK-0168-triage-generic-pack-query-constructor-preserves-abstract-field-lane/README.md) | Triage generic_pack_query_constructor_preserves_abstract_field_lane | needs-triage | unranked | F-003 |
| [TASK-0169](tickets/semantic/TASK-0169-triage-incompatible-open-record-expansions-have-explicit-diagnostic/README.md) | Triage incompatible_open_record_expansions_have_explicit_diagnostic | needs-triage | unranked | F-003 |
| [TASK-0170](tickets/semantic/TASK-0170-triage-legacy-record-metadata-fails-closed-for-non-symbol-keys-and-domai/README.md) | Triage legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains | needs-triage | unranked | F-003 |
| [TASK-0171](tickets/semantic/TASK-0171-triage-repeated-row-parameter-conflict-is-rejected/README.md) | Triage repeated_row_parameter_conflict_is_rejected | needs-triage | unranked | F-003 |
| [TASK-0172](tickets/semantic/TASK-0172-triage-row-conflict-message-does-not-expose-solver-variables/README.md) | Triage row_conflict_message_does_not_expose_solver_variables | needs-triage | unranked | F-003 |
| [TASK-0173](tickets/semantic/TASK-0173-triage-field-mutation-through-loop-preserves-contract/README.md) | Triage field_mutation_through_loop_preserves_contract | needs-triage | unranked | F-003 |
| [TASK-0174](tickets/semantic/TASK-0174-triage-loop-fixpoint-preserves-mutated-integer-and-abrupt-edges/README.md) | Triage loop_fixpoint_preserves_mutated_integer_and_abrupt_edges | needs-triage | unranked | F-003 |
| [TASK-0175](tickets/semantic/TASK-0175-triage-loop-control-error-reads-match-materialized-trap-paths/README.md) | Triage loop_control_error_reads_match_materialized_trap_paths | needs-triage | unranked | F-003 |
| [TASK-0177](tickets/semantic/TASK-0177-triage-higher-kinded-parameter-infers-list-constructor-and-element/README.md) | Triage higher_kinded_parameter_infers_list_constructor_and_element | needs-triage | unranked | F-003 |
| [TASK-0178](tickets/semantic/TASK-0178-triage-collection-and-destructure-facts-preserve-element-shapes/README.md) | Triage collection_and_destructure_facts_preserve_element_shapes | needs-triage | unranked | F-003 |
| [TASK-0181](tickets/semantic/TASK-0181-triage-mapped-pack-constructor-edit-matches-cold-analysis-and-changes-co/README.md) | Triage mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract | needs-triage | unranked | F-003 |
| [TASK-0182](tickets/semantic/TASK-0182-triage-trait-default-replays-external-nominal-callable-dependencies/README.md) | Triage trait_default_replays_external_nominal_callable_dependencies | needs-triage | unranked | F-003 |
| [TASK-0183](tickets/semantic/TASK-0183-triage-trait-defaults-reject-unknown-members-storage-and-super-without-c/README.md) | Triage trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities | needs-triage | unranked | F-003 |
| [TASK-0184](tickets/semantic/TASK-0184-triage-class-indexer-match-publishes-callable-body-and-proven-resolution/README.md) | Triage class_indexer_match_publishes_callable_body_and_proven_resolution | needs-triage | unranked | F-003 |
| [TASK-0185](tickets/semantic/TASK-0185-triage-trait-contract-edit-invalidates-derived-evidence/README.md) | Triage trait_contract_edit_invalidates_derived_evidence | needs-triage | unranked | F-003 |
| [TASK-0186](tickets/semantic/TASK-0186-triage-alias-dual-relation/README.md) | Triage alias_dual_relation | needs-triage | unranked | F-003 |
| [TASK-0187](tickets/semantic/TASK-0187-triage-imported-binding/README.md) | Triage imported_binding | needs-triage | unranked | F-003 |
| [TASK-0188](tickets/semantic/TASK-0188-triage-production-module-session-import-products-preserve-dual-identity/README.md) | Triage production_module_session_import_products_preserve_dual_identity | needs-triage | unranked | F-003 |
| [TASK-0189](tickets/semantic/TASK-0189-triage-imported-alias-keeps-local-binding-and-separate-external-origin/README.md) | Triage imported_alias_keeps_local_binding_and_separate_external_origin | needs-triage | unranked | F-003 |
| [TASK-0190](tickets/semantic/TASK-0190-triage-imported-binding-use-resolves-to-exported-declaration-not-local-i/README.md) | Triage imported_binding_use_resolves_to_exported_declaration_not_local_import_site | needs-triage | unranked | F-003 |
| [TASK-0191](tickets/semantic/TASK-0191-triage-exported-global-and-top-level-binding-use-module-binding-target/README.md) | Triage exported_global_and_top_level_binding_use_module_binding_target | needs-triage | unranked | F-003 |
| [TASK-0192](tickets/semantic/TASK-0192-triage-module-import-read-resolves-to-canonical-module-target/README.md) | Triage module_import_read_resolves_to_canonical_module_target | needs-triage | unranked | F-003 |
| [TASK-0193](tickets/semantic/TASK-0193-triage-alias-cycle-quarantine-preserves-unaffected-products-and-removes/README.md) | Triage alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms | needs-triage | unranked | F-003 |
| [TASK-0290](tickets/semantic/TASK-0290-triage-module-function-route-dependencies-do-not-block-required-query-ex/README.md) | Triage module_function_route_dependencies_do_not_block_required_query_exports | needs-triage | unranked |  |
| [TASK-0291](tickets/semantic/TASK-0291-triage-missing-module-method-records-exact-method-and-getter-routes/README.md) | Triage missing_module_method_records_exact_method_and_getter_routes | needs-triage | unranked |  |
| [TASK-0292](tickets/semantic/TASK-0292-triage-constructor-argument-transfer-uses-public-canonical-parameter-ide/README.md) | Triage constructor_argument_transfer_uses_public_canonical_parameter_identity | needs-triage | unranked |  |
| [TASK-0293](tickets/semantic/TASK-0293-triage-bare-variant-without-an-independent-owner-remains-unresolved/README.md) | Triage bare_variant_without_an_independent_owner_remains_unresolved | needs-triage | unranked |  |
| [TASK-0294](tickets/semantic/TASK-0294-triage-exact-case-elimination-reopens-hidden-locals-without-changing-can/README.md) | Triage exact_case_elimination_reopens_hidden_locals_without_changing_canonical_case | needs-triage | unranked |  |
| [TASK-0295](tickets/semantic/TASK-0295-triage-unknown-initializer-allows-developer-annotation-to-supply-binding/README.md) | Triage unknown_initializer_allows_developer_annotation_to_supply_binding_knowledge | needs-triage | unranked |  |
| [TASK-0296](tickets/semantic/TASK-0296-triage-opaque-call-drops-narrow-field-refinement-to-validated-contract/README.md) | Triage opaque_call_drops_narrow_field_refinement_to_validated_contract | needs-triage | unranked |  |
| [TASK-0297](tickets/semantic/TASK-0297-triage-associated-specialization-elaborates-to-conforms-and-equivalent/README.md) | Triage associated_specialization_elaborates_to_conforms_and_equivalent | needs-triage | unranked |  |
| [TASK-0298](tickets/semantic/TASK-0298-triage-generic-callable-return-inference-requires-exact-parameter-domain/README.md) | Triage generic_callable_return_inference_requires_exact_parameter_domain | needs-triage | unranked |  |
| [TASK-0299](tickets/semantic/TASK-0299-triage-unsaturated-generic-constructors-are-cleanly-rejected-in-proper-t/README.md) | Triage unsaturated_generic_constructors_are_cleanly_rejected_in_proper_type_positions | needs-triage | unranked |  |
| [TASK-0300](tickets/semantic/TASK-0300-triage-rest-labeled-lane-preserves-labels-and-order/README.md) | Triage rest_labeled_lane_preserves_labels_and_order | needs-triage | unranked |  |
| [TASK-0301](tickets/semantic/TASK-0301-triage-explicit-impl-of-canonical-call-is-rejected/README.md) | Triage explicit_impl_of_canonical_call_is_rejected | needs-triage | unranked |  |
| [TASK-0302](tickets/semantic/TASK-0302-triage-explicit-impl-of-canonical-call-shape-is-rejected/README.md) | Triage explicit_impl_of_canonical_call_shape_is_rejected | needs-triage | unranked |  |
| [TASK-0303](tickets/semantic/TASK-0303-triage-explicit-impl-of-canonical-intercepted-is-rejected/README.md) | Triage explicit_impl_of_canonical_intercepted_is_rejected | needs-triage | unranked |  |
| [TASK-0304](tickets/semantic/TASK-0304-triage-explicit-impl-of-canonical-product-is-rejected/README.md) | Triage explicit_impl_of_canonical_product_is_rejected | needs-triage | unranked |  |
| [TASK-0305](tickets/semantic/TASK-0305-triage-explicit-impl-of-canonical-sum-is-rejected/README.md) | Triage explicit_impl_of_canonical_sum_is_rejected | needs-triage | unranked |  |
| [TASK-0306](tickets/semantic/TASK-0306-triage-tuple-component-refutation-preserves-actual-product-fact/README.md) | Triage tuple_component_refutation_preserves_actual_product_fact | needs-triage | unranked |  |
| [TASK-0307](tickets/semantic/TASK-0307-triage-tuple-supertype-annotation-preserves-specific-product-fact/README.md) | Triage tuple_supertype_annotation_preserves_specific_product_fact | needs-triage | unranked |  |
| [TASK-0308](tickets/semantic/TASK-0308-triage-interceptor-conformance-satisfies-proxy-surface-bound/README.md) | Triage interceptor_conformance_satisfies_proxy_surface_bound | needs-triage | unranked |  |
| [TASK-0310](tickets/semantic/TASK-0310-triage-signature-projection-preserves-unknown-declared-state/README.md) | Triage signature_projection_preserves_unknown_declared_state | needs-triage | unranked |  |
| [TASK-0311](tickets/semantic/TASK-0311-triage-module-value-exports-preserve-family-type-for-selective-and-quali/README.md) | Triage module_value_exports_preserve_family_type_for_selective_and_qualified_calls | needs-triage | unranked |  |
| [TASK-0312](tickets/semantic/TASK-0312-triage-qualified-module-calls-distinguish-unknown-exports-from-known-non/README.md) | Triage qualified_module_calls_distinguish_unknown_exports_from_known_noncallables | needs-triage | unranked |  |
| [TASK-0313](tickets/semantic/TASK-0313-triage-qualified-module-value-dependencies-follow-reads-not-import-seedi/README.md) | Triage qualified_module_value_dependencies_follow_reads_not_import_seeding_or_shadowed_names | needs-triage | unranked |  |
| [TASK-0314](tickets/semantic/TASK-0314-triage-comparison-chain-uses-inherited-object-operator/README.md) | Triage comparison_chain_uses_inherited_object_operator | needs-triage | unranked |  |
| [TASK-0315](tickets/semantic/TASK-0315-triage-generic-supertype-specialization-materializes-in-live-store/README.md) | Triage generic_supertype_specialization_materializes_in_live_store | needs-triage | unranked |  |
| [TASK-0316](tickets/semantic/TASK-0316-triage-user-object-name-is-not-universal-supertype/README.md) | Triage user_object_name_is_not_universal_supertype | needs-triage | unranked |  |
| [TASK-0317](tickets/semantic/TASK-0317-triage-binary-operator-checks-rhs-parameter-relation/README.md) | Triage binary_operator_checks_rhs_parameter_relation | needs-triage | unranked |  |
| [TASK-0318](tickets/semantic/TASK-0318-triage-b2-product-sum-placement-and-collection-elimination-subtyping/README.md) | Triage b2_product_sum_placement_and_collection_elimination_subtyping | needs-triage | unranked |  |
| [TASK-0319](tickets/semantic/TASK-0319-triage-canonical-universe-error-subclasses-widen-without-erasing-express/README.md) | Triage canonical_universe_error_subclasses_widen_without_erasing_expression_types | needs-triage | unranked |  |
| [TASK-0320](tickets/semantic/TASK-0320-triage-superclass-declared-later-in-the-module-publishes-before-its-subc/README.md) | Triage superclass_declared_later_in_the_module_publishes_before_its_subclass | needs-triage | unranked |  |
| [TASK-0321](tickets/semantic/TASK-0321-triage-binding-mismatch-presentation-is-specialized-and-trace-is-determi/README.md) | Triage binding_mismatch_presentation_is_specialized_and_trace_is_deterministic | needs-triage | unranked |  |
| [TASK-0322](tickets/semantic/TASK-0322-triage-record-row-lacks-unproven-presentation-is-stable-and-names-the-ro/README.md) | Triage record_row_lacks_unproven_presentation_is_stable_and_names_the_row_field | needs-triage | unranked |  |
| [TASK-0323](tickets/semantic/TASK-0323-triage-explanation-refs-disambiguate-callable-local-ids/README.md) | Triage explanation_refs_disambiguate_callable_local_ids | needs-triage | unranked |  |
| [TASK-0325](tickets/semantic/TASK-0325-triage-test-protocol-derived-iteration-typing-no-name-matching/README.md) | Triage test_protocol_derived_iteration_typing_no_name_matching | needs-triage | unranked |  |
| [TASK-0326](tickets/semantic/TASK-0326-triage-subtype-checks-fixed-keys-and-row-tails-against-key-domains/README.md) | Triage subtype_checks_fixed_keys_and_row_tails_against_key_domains | needs-triage | unranked |  |
| [TASK-0327](tickets/semantic/TASK-0327-triage-expected-contract-blockage-reaches-expression-status/README.md) | Triage expected_contract_blockage_reaches_expression_status | needs-triage | unranked |  |
| [TASK-0329](tickets/semantic/TASK-0329-triage-structural-universe-ids-match-canonical-universe-declarations/README.md) | Triage structural_universe_ids_match_canonical_universe_declarations | needs-triage | unranked |  |
| [TASK-0330](tickets/semantic/TASK-0330-triage-scoped-record-row-type-fields-substitute-and-alpha-normalize/README.md) | Triage scoped_record_row_type_fields_substitute_and_alpha_normalize | needs-triage | unranked |  |
| [TASK-0331](tickets/semantic/TASK-0331-triage-variadic-generic-binders-derive-modes-kinds-and-reject-ambiguous/README.md) | Triage variadic_generic_binders_derive_modes_kinds_and_reject_ambiguous_order | needs-triage | unranked |  |
| [TASK-0332](tickets/semantic/TASK-0332-triage-intrinsic-type-member-source-products-match-the-evaluator-catalog/README.md) | Triage intrinsic_type_member_source_products_match_the_evaluator_catalog | needs-triage | unranked |  |
| [TASK-0333](tickets/semantic/TASK-0333-triage-record-fields-projection-preserves-exact-row-identity/README.md) | Triage record_fields_projection_preserves_exact_row_identity | needs-triage | unranked |  |
| [TASK-0334](tickets/semantic/TASK-0334-triage-source-visible-complete-pack-lane-projections-keep-canonical-memb/README.md) | Triage source_visible_complete_pack_lane_projections_keep_canonical_member_declarations | needs-triage | unranked |  |
| [TASK-0335](tickets/semantic/TASK-0335-triage-symbolic-pack-maps-preserve-domain-and-source-member-identity/README.md) | Triage symbolic_pack_maps_preserve_domain_and_source_member_identity | needs-triage | unranked |  |
| [TASK-0336](tickets/semantic/TASK-0336-triage-artifact-parameter-type-rejects-mismatched-kind/README.md) | Triage artifact_parameter_type_rejects_mismatched_kind | needs-triage | unranked |  |
| [TASK-0337](tickets/semantic/TASK-0337-triage-artifact-parameter-type-rejects-record-row-domain/README.md) | Triage artifact_parameter_type_rejects_record_row_domain | needs-triage | unranked |  |
| [TASK-0338](tickets/semantic/TASK-0338-triage-golden-13-reflection-boundary/README.md) | Triage golden_13_reflection_boundary | needs-triage | unranked |  |
| [TASK-0339](tickets/semantic/TASK-0339-triage-rich-diagnostic-a-constructor-binding-mismatch-keeps-constructor/README.md) | Triage rich_diagnostic_a_constructor_binding_mismatch_keeps_constructor_self_chain | needs-triage | unranked |  |
| [TASK-0340](tickets/semantic/TASK-0340-triage-incremental-delegated-backing-field-type-edit-refreshes-accessors/README.md) | Triage incremental_delegated_backing_field_type_edit_refreshes_accessors_and_callers | needs-triage | unranked |  |
| [TASK-0341](tickets/semantic/TASK-0341-triage-case-e-imported-linked-surface-change-recomputes-importer/README.md) | Triage case_e_imported_linked_surface_change_recomputes_importer | needs-triage | unranked |  |
| [TASK-0342](tickets/semantic/TASK-0342-triage-defining-source-preserves-canonical-allocator-contract-on-replay/README.md) | Triage defining_source_preserves_canonical_allocator_contract_on_replay | needs-triage | unranked |  |
| [TASK-0343](tickets/semantic/TASK-0343-triage-parent-constructor-product-change-revalidates-explicit-super-body/README.md) | Triage parent_constructor_product_change_revalidates_explicit_super_body | needs-triage | unranked |  |
| [TASK-0344](tickets/semantic/TASK-0344-triage-constructor-products-refresh-when-deriving-and-field-defaults-cha/README.md) | Triage constructor_products_refresh_when_deriving_and_field_defaults_change | needs-triage | unranked |  |
| [TASK-0345](tickets/semantic/TASK-0345-triage-constructor-generic-bound-edit-invalidates-dependent-call-and-mat/README.md) | Triage constructor_generic_bound_edit_invalidates_dependent_call_and_matches_cold | needs-triage | unranked |  |
| [TASK-0346](tickets/semantic/TASK-0346-triage-f1-external-missing-route-records-exact-public-export-and-transit/README.md) | Triage f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present | needs-triage | unranked |  |
| [TASK-0347](tickets/semantic/TASK-0347-triage-f2-body-and-signature-edits-use-callable-products-and-preserve-ex/README.md) | Triage f2_body_and_signature_edits_use_callable_products_and_preserve_exact_routes | needs-triage | unranked |  |
| [TASK-0348](tickets/semantic/TASK-0348-triage-f3-public-export-deltas-are-selector-exact-and-keep-internal-rout/README.md) | Triage f3_public_export_deltas_are_selector_exact_and_keep_internal_routes | needs-triage | unranked |  |
| [TASK-0349](tickets/semantic/TASK-0349-triage-f4-selector-rename-removal-collision-and-readdition-retire-exact/README.md) | Triage f4_selector_rename_removal_collision_and_readdition_retire_exact_callables | needs-triage | unranked |  |
| [TASK-0350](tickets/semantic/TASK-0350-triage-f5-alias-retarget-changes-only-the-public-route-consumers/README.md) | Triage f5_alias_retarget_changes_only_the_public_route_consumers | needs-triage | unranked |  |
| [TASK-0351](tickets/semantic/TASK-0351-triage-f6-whole-module-removal-purges-owned-route-products-before-readdi/README.md) | Triage f6_whole_module_removal_purges_owned_route_products_before_readdition | needs-triage | unranked |  |
| [TASK-0352](tickets/semantic/TASK-0352-triage-f7-range-only-route-changes-refresh-provenance-without-recomputin/README.md) | Triage f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers | needs-triage | unranked |  |
| [TASK-0354](tickets/semantic/TASK-0354-triage-pa8-recomputed-stable-intermediate-allows-downstream-reuse/README.md) | Triage pa8_recomputed_stable_intermediate_allows_downstream_reuse | needs-triage | unranked |  |
| [TASK-0355](tickets/semantic/TASK-0355-triage-removed-module-removes-all-diagnostics/README.md) | Triage removed_module_removes_all_diagnostics | needs-triage | unranked |  |
| [TASK-0356](tickets/semantic/TASK-0356-triage-signature-edit-recomputes-exact-callers-and-reuses-unrelated-bodi/README.md) | Triage signature_edit_recomputes_exact_callers_and_reuses_unrelated_bodies | needs-triage | unranked |  |
| [TASK-0357](tickets/semantic/TASK-0357-triage-stable-intermediate-callable-product-stops-later-propagation/README.md) | Triage stable_intermediate_callable_product_stops_later_propagation | needs-triage | unranked |  |
| [TASK-0358](tickets/semantic/TASK-0358-triage-superclass-edit-recomputes-hierarchy-consumers-without-touching-u/README.md) | Triage superclass_edit_recomputes_hierarchy_consumers_without_touching_unrelated_bodies | needs-triage | unranked |  |
| [TASK-0372](tickets/semantic/TASK-0372-investigate-string-equality-type-check-failure/README.md) | Investigate String equality type-check failure | needs-triage | unranked |  |
| [TASK-0374](tickets/semantic/TASK-0374-resolve-type-probe-empty-tuple-to-open-tuple/README.md) | Resolve type probe: empty tuple to open tuple | needs-triage | unranked |  |
| [TASK-0375](tickets/semantic/TASK-0375-resolve-type-probe-empty-tuple-to-unit/README.md) | Resolve type probe: empty tuple to unit | needs-triage | unranked |  |
| [TASK-0376](tickets/semantic/TASK-0376-resolve-type-probe-expansive-inheritance/README.md) | Resolve type probe: expansive inheritance | needs-triage | unranked |  |
| [TASK-0377](tickets/semantic/TASK-0377-resolve-type-probe-intersection-annotation/README.md) | Resolve type probe: intersection annotation | needs-triage | unranked |  |
| [TASK-0378](tickets/semantic/TASK-0378-resolve-type-probe-override-narrows-dynamic/README.md) | Resolve type probe: override narrows dynamic | needs-triage | unranked |  |
| [TASK-0379](tickets/semantic/TASK-0379-resolve-type-probe-product-label-unknown-in-method/README.md) | Resolve type probe: product label unknown in method | needs-triage | unranked |  |
| [TASK-0380](tickets/semantic/TASK-0380-resolve-type-probe-product-label-unknown/README.md) | Resolve type probe: product label unknown | needs-triage | unranked |  |
| [TASK-0381](tickets/semantic/TASK-0381-resolve-type-probe-product-label-wrong-type-in-method/README.md) | Resolve type probe: product label wrong type in method | needs-triage | unranked |  |
| [TASK-0382](tickets/semantic/TASK-0382-resolve-type-probe-product-label-wrong-type/README.md) | Resolve type probe: product label wrong type | needs-triage | unranked |  |
| [TASK-0383](tickets/semantic/TASK-0383-resolve-type-probe-recursive-structural-alias/README.md) | Resolve type probe: recursive structural alias | needs-triage | unranked |  |
| [TASK-0384](tickets/semantic/TASK-0384-resolve-type-probe-sub-member-of-union/README.md) | Resolve type probe: sub member of union | needs-triage | unranked |  |
| [TASK-0385](tickets/semantic/TASK-0385-resolve-type-probe-sub-never-bottom/README.md) | Resolve type probe: sub never bottom | needs-triage | unranked |  |
| [TASK-0386](tickets/semantic/TASK-0386-resolve-type-probe-sub-param-bound/README.md) | Resolve type probe: sub param bound | needs-triage | unranked |  |
| [TASK-0387](tickets/semantic/TASK-0387-resolve-type-probe-sub-param-union-bound-wider/README.md) | Resolve type probe: sub param union bound wider | needs-triage | unranked |  |
| [TASK-0388](tickets/semantic/TASK-0388-resolve-type-probe-sub-param-union-bound/README.md) | Resolve type probe: sub param union bound | needs-triage | unranked |  |
| [TASK-0389](tickets/semantic/TASK-0389-resolve-type-probe-unit-to-empty-tuple/README.md) | Resolve type probe: unit to empty tuple | needs-triage | unranked |  |
| [TASK-0390](tickets/semantic/TASK-0390-resolve-type-probe-unit-to-open-tuple/README.md) | Resolve type probe: unit to open tuple | needs-triage | unranked |  |
| [TASK-0056](tickets/semantic/TASK-0056-incompatible-overrides-invalidate-nominal-call-contracts/README.md) | Incompatible overrides invalidate nominal call contracts | done | unranked | AUD-SEM-001 |
| [TASK-0057](tickets/semantic/TASK-0057-invoked-closure-leaves-a-stale-established-int-fact/README.md) | Invoked closure leaves a stale established Int fact | done | unranked | AUD-SEM-002 |
| [TASK-0058](tickets/semantic/TASK-0058-applied-type-value-lowers-to-none/README.md) | Applied type value lowers to None | done | unranked | AUD-SEM-003 |
| [TASK-0059](tickets/semantic/TASK-0059-successful-union-checks-leak-active-cycle-state/README.md) | Successful union checks leak active-cycle state | done | unranked | AUD-SEM-004 |
| [TASK-0060](tickets/semantic/TASK-0060-applied-subclasses-lose-nongeneric-supertypes/README.md) | Applied subclasses lose nongeneric supertypes | done | unranked | AUD-SEM-005 |
| [TASK-0061](tickets/semantic/TASK-0061-empty-tuple-literal-is-not-canonical-unit/README.md) | Empty tuple literal is not canonical Unit | done | unranked | AUD-SEM-006 |
| [TASK-0062](tickets/semantic/TASK-0062-subtype-pair-budget-does-not-account-for-recursive-work/README.md) | Subtype pair budget does not account for recursive work | done | unranked | AUD-SEM-007 |
| [TASK-0066](tickets/semantic/TASK-0066-typeview-and-checked-generic-materialization-silently-close-open-tuple-t/README.md) | TypeView and checked generic materialization silently close open Tuple types | done | unranked | INC-004 |
| [TASK-0067](tickets/semantic/TASK-0067-materialize-captured-record-row-bindings/README.md) | Materialize captured Record row bindings | done | unranked | INC-005 |
| [TASK-0068](tickets/semantic/TASK-0068-substitute-typed-anonymous-record-remainders/README.md) | Substitute typed anonymous Record remainders | done | unranked | INC-005 |
| [TASK-0069](tickets/semantic/TASK-0069-closed-after-normative-review-fixed-entry-projections-are-not-whole-shap/README.md) | Closed after normative review: fixed-entry projections are not whole-shape projections | rejected | unranked | INC-006 |
| [TASK-0118](tickets/semantic/TASK-0118-an-unannotated-let-mut-local-read-after-an-opaque-call-carried-no-type-s/README.md) | An unannotated `let mut` local read after an opaque call carried no type, so a closure returning it under-constrained its generic call | done | unranked |  |
| [TASK-0119](tickets/semantic/TASK-0119-the-scc-iteration-budget-was-spent-body-wide-silently-dropping-call-spec/README.md) | The SCC iteration budget was spent body-wide, silently dropping call specializations | done | unranked |  |
| [TASK-0138](tickets/semantic/TASK-0138-ordinary-misuse-reports-an-internal-failure-not-a-diagnostic/README.md) | ordinary `***:` misuse reports an internal failure, not a diagnostic | done | unranked | F-005 |
| [TASK-0436](tickets/semantic/TASK-0436-support-generic-getters/README.md) | Support generic getters | done | unranked |  |

## static-eval

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0072](tickets/static-eval/TASK-0072-apply-child-specialization-drops-captured-environment/README.md) | Apply child specialization drops captured environment | needs-triage | unranked | T7-AUD-001 |
| [TASK-0073](tickets/static-eval/TASK-0073-static-formal-bindings-not-reconciled-with-typeparameterid-bindings/README.md) | Static formal bindings not reconciled with TypeParameterId bindings | needs-triage | unranked | T7-AUD-002 |
| [TASK-0074](tickets/static-eval/TASK-0074-non-tail-symbolic-child-incorrectly-becomes-entire-result/README.md) | Non-tail symbolic child incorrectly becomes entire result | needs-triage | unranked | T7-AUD-003 |
| [TASK-0075](tickets/static-eval/TASK-0075-unvalidated-proof-facts-treated-as-authoritative-evidence/README.md) | Unvalidated proof facts treated as authoritative evidence | needs-triage | unranked | T7-AUD-004 |
| [TASK-0076](tickets/static-eval/TASK-0076-specialization-omits-result-domain-and-store-ownership-validation/README.md) | Specialization omits result domain and store ownership validation | needs-triage | unranked | T7-AUD-005 |
| [TASK-0077](tickets/static-eval/TASK-0077-budget-cancellation-rewritten-into-malformed-semantic-environment/README.md) | Budget/cancellation rewritten into malformed semantic environment | needs-triage | unranked | T7-AUD-006 |
| [TASK-0078](tickets/static-eval/TASK-0078-cyclic-substitution-and-fixed-round-closure-break-normalization/README.md) | Cyclic substitution and fixed-round closure break normalization | needs-triage | unranked | T7-AUD-007 |
| [TASK-0079](tickets/static-eval/TASK-0079-composite-openness-and-closed-exact-proof-specialization-inconsistent/README.md) | Composite openness and closed exact proof specialization inconsistent | needs-triage | unranked | T7-AUD-008 |
| [TASK-0080](tickets/static-eval/TASK-0080-mixed-kinded-value-formal-positions-use-different-index-domains/README.md) | Mixed kinded/value formal positions use different index domains | needs-triage | unranked | T7-AUD-009 |
| [TASK-0081](tickets/static-eval/TASK-0081-detached-specialization-host-contaminates-cycle-identity/README.md) | Detached specialization host contaminates cycle identity | needs-triage | unranked | T7-AUD-010 |
| [TASK-0082](tickets/static-eval/TASK-0082-callee-inherited-environment-incorrectly-reconstructed-from-identity-pro/README.md) | Callee inherited environment incorrectly reconstructed from identity projection | needs-triage | unranked | T7-AUD-011 |
| [TASK-0083](tickets/static-eval/TASK-0083-memberprojection-stuck-branch-drops-composed-specialization-environment/README.md) | MemberProjection Stuck branch drops composed specialization environment | needs-triage | unranked | T7-AUD-012 |
| [TASK-0084](tickets/static-eval/TASK-0084-conformance-facts-are-represented-but-not-substituted-consumed-consisten/README.md) | Conformance facts are represented but not substituted/consumed consistently | needs-triage | unranked | T7-AUD-013 |
| [TASK-0085](tickets/static-eval/TASK-0085-recursive-specialization-execution-uses-host-call-stack/README.md) | Recursive specialization execution uses host call stack | needs-triage | unranked | T7-AUD-014 |
| [TASK-0176](tickets/static-eval/TASK-0176-triage-static-while-uses-loop-control-work-and-rejects-while-true-as-sta/README.md) | Triage static_while_uses_loop_control_work_and_rejects_while_true_as_static_control | needs-triage | unranked | F-003 |
| [TASK-0179](tickets/static-eval/TASK-0179-triage-static-pack-storage-slicing-and-equality/README.md) | Triage static_pack_storage_slicing_and_equality | needs-triage | unranked | F-003 |
| [TASK-0180](tickets/static-eval/TASK-0180-triage-static-sequence-materialization-is-recursive-and-truthfully-defer/README.md) | Triage static_sequence_materialization_is_recursive_and_truthfully_deferred | needs-triage | unranked | F-003 |
| [TASK-0234](tickets/static-eval/TASK-0234-triage-static-anonymous-products-compile-and-execute-through-program-pat/README.md) | Triage static_anonymous_products_compile_and_execute_through_program_path | needs-triage | unranked |  |
| [TASK-0276](tickets/static-eval/TASK-0276-triage-nested-static-arrays-are-frozen-through-aliases-and-survive-gc/README.md) | Triage nested_static_arrays_are_frozen_through_aliases_and_survive_gc | needs-triage | unranked |  |
| [TASK-0277](tickets/static-eval/TASK-0277-triage-static-const-array-alias-stays-frozen-at-runtime/README.md) | Triage static_const_array_alias_stays_frozen_at_runtime | needs-triage | unranked |  |
| [TASK-0278](tickets/static-eval/TASK-0278-triage-static-const-array-does-not-become-a-stable-map-key/README.md) | Triage static_const_array_does_not_become_a_stable_map_key | needs-triage | unranked |  |
| [TASK-0309](tickets/static-eval/TASK-0309-triage-user-static-domain-trait-binder-is-targeted-and-not-published-as/README.md) | Triage user_static_domain_trait_binder_is_targeted_and_not_published_as_trait_evidence | needs-triage | unranked |  |
| [TASK-0324](tickets/static-eval/TASK-0324-triage-type-member-compatibility-inputs-canonicalize-exact-integers-and/README.md) | Triage type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata | needs-triage | unranked |  |
| [TASK-0328](tickets/static-eval/TASK-0328-triage-test-evaluation-controls-and-lkg/README.md) | Triage test_evaluation_controls_and_lkg | needs-triage | unranked |  |
| [TASK-0353](tickets/static-eval/TASK-0353-triage-static-parameter-mode-edit-invalidates-definition-and-application/README.md) | Triage static_parameter_mode_edit_invalidates_definition_and_application | needs-triage | unranked |  |

## stdlib

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0013](tickets/stdlib/TASK-0013-mixed-int-float-floor-division-must-retain-exact-integer-precision/README.md) | Mixed Int/Float floor division must retain exact integer precision | needs-triage | unranked | AUD-RUNTIME-006 |
| [TASK-0014](tickets/stdlib/TASK-0014-float-remainder-must-obey-floor-remainder-contract/README.md) | Float remainder must obey floor remainder contract | needs-triage | unranked | AUD-RUNTIME-006 |
| [TASK-0015](tickets/stdlib/TASK-0015-buffered-flush-forgets-unaccepted-bytes/README.md) | Buffered flush forgets unaccepted bytes | needs-triage | unranked | AUD-RUNTIME-007 |
| [TASK-0016](tickets/stdlib/TASK-0016-resource-identity-is-transported-through-a-lossy-float/README.md) | Resource identity is transported through a lossy Float | needs-triage | unranked | AUD-RUNTIME-008 |
| [TASK-0018](tickets/stdlib/TASK-0018-string-raw-byte-accessor-contract-mismatch/README.md) | String raw byte accessor contract mismatch | needs-triage | unranked | AUD-RUNTIME-010, RUNTIME-L21 |
| [TASK-0019](tickets/stdlib/TASK-0019-bufferedreader-close-does-not-close-its-inner-reader/README.md) | BufferedReader close does not close its inner reader | needs-triage | unranked | AUD-RUNTIME-011, RUNTIME-L25 |
| [TASK-0020](tickets/stdlib/TASK-0020-resource-close-loses-idempotency-after-slot-reuse/README.md) | Resource close loses idempotency after slot reuse | needs-triage | unranked | AUD-RUNTIME-012, RUNTIME-L26 |
| [TASK-0022](tickets/stdlib/TASK-0022-mixed-relational-comparisons-round-before-ordering/README.md) | Mixed relational comparisons round before ordering | needs-triage | unranked | AUD-RUNTIME-014, RUNTIME-L20 |
| [TASK-0023](tickets/stdlib/TASK-0023-bufferedwriter-fixture-depends-on-missing-bytes-each-protocol/README.md) | BufferedWriter fixture depends on missing Bytes each protocol | needs-triage | unranked | AUD-RUNTIME-015 |
| [TASK-0409](tickets/stdlib/TASK-0409-bitwise-operations-on-int-have-no-decision-record-and-unbounded-int-figh/README.md) | Bitwise operations on `Int` have no decision record — and unbounded `Int` fights them | deferred | unranked |  |
| [TASK-0410](tickets/stdlib/TASK-0410-bytes-has-no-multi-byte-load-store/README.md) | `Bytes` has no multi-byte load/store | deferred | unranked |  |
| [TASK-0411](tickets/stdlib/TASK-0411-there-is-no-fixed-size-array-of-values/README.md) | There is no fixed-size array of values | deferred | unranked |  |
| [TASK-0421](tickets/stdlib/TASK-0421-constant-pool-largeint-gc-roots/README.md) | Constant-pool `LargeInt` GC roots | deferred | unranked |  |
| [TASK-0422](tickets/stdlib/TASK-0422-strict-collection-index-boundaries/README.md) | Strict collection/index boundaries | deferred | unranked |  |
| [TASK-0423](tickets/stdlib/TASK-0423-numeric-budget-defaults/README.md) | Numeric budget defaults | deferred | unranked |  |
| [TASK-0424](tickets/stdlib/TASK-0424-serialization-interchange/README.md) | Serialization/interchange | deferred | unranked |  |
| [TASK-0425](tickets/stdlib/TASK-0425-extended-numeric-api/README.md) | Extended numeric API | deferred | unranked |  |
| [TASK-0426](tickets/stdlib/TASK-0426-public-total-order-float-bits/README.md) | Public total order / Float bits | deferred | unranked |  |
| [TASK-0427](tickets/stdlib/TASK-0427-numeric-literal-diagnostic-catalogue/README.md) | Numeric literal diagnostic catalogue | deferred | unranked |  |
| [TASK-0437](tickets/stdlib/TASK-0437-design-independent-stateless-i-o-protocol-axes/README.md) | Design independent stateless I/O protocol axes | deferred | unranked |  |
| [TASK-0017](tickets/stdlib/TASK-0017-bytes-utf-8-declaration-contract-mismatch/README.md) | Bytes UTF-8 declaration contract mismatch | done | unranked | AUD-RUNTIME-009, RUNTIME-L24 |
| [TASK-0049](tickets/stdlib/TASK-0049-utf-8-slice-boundary-suspicion/README.md) | UTF-8 slice boundary suspicion | rejected | unranked |  |

## syntax

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0142](tickets/syntax/TASK-0142-triage-parser-snapshot-error-display-trailing-garbage/README.md) | Triage parser snapshot: error_display_trailing_garbage | needs-triage | unranked | F-009 |
| [TASK-0143](tickets/syntax/TASK-0143-triage-parser-snapshot-error-missing-expression/README.md) | Triage parser snapshot: error_missing_expression | needs-triage | unranked | F-009 |
| [TASK-0438](tickets/syntax/TASK-0438-design-block-level-nested-class-declaration-grammar/README.md) | Design block-level nested class declaration grammar | deferred | unranked |  |

## toolchain

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0135](tickets/toolchain/TASK-0135-archon-check-packages-universe-fails/README.md) | `archon check packages/universe` fails | needs-triage | unranked | F-001 |
| [TASK-0365](tickets/toolchain/TASK-0365-triage-v1-lockfile-roundtrips-deterministically/README.md) | Triage v1_lockfile_roundtrips_deterministically | needs-triage | unranked |  |
| [TASK-0366](tickets/toolchain/TASK-0366-triage-resolution-and-selection-failures-stop-before-the-compiler/README.md) | Triage resolution_and_selection_failures_stop_before_the_compiler | needs-triage | unranked |  |
| [TASK-0367](tickets/toolchain/TASK-0367-restore-doc-build-frontend-dependency-environment/README.md) | Restore doc-build frontend dependency environment | needs-triage | unranked |  |
| [TASK-0444](tickets/toolchain/TASK-0444-unify-file-run-and-check-syntax-diagnostics/README.md) | Unify file-run and check syntax diagnostics | deferred | unranked |  |
| [TASK-0449](tickets/toolchain/TASK-0449-expose-trace-configuration/README.md) | Expose trace configuration | deferred | unranked |  |
| [TASK-0450](tickets/toolchain/TASK-0450-recursively-disassemble-nested-callables/README.md) | Recursively disassemble nested callables | deferred | unranked |  |
| [TASK-0137](tickets/toolchain/TASK-0137-archon-doc-dependencies-fails-telos-docs-prerender-404/README.md) | `archon doc --dependencies` fails: telos-docs prerender 404 | done | unranked | F-004 |

## verification

| Ticket | Scope | Status | Priority | Legacy IDs |
|---|---|---|---|---|
| [TASK-0063](tickets/verification/TASK-0063-workspace-baseline-is-blocked-by-parser-and-stale-snapshots/README.md) | Workspace baseline is blocked by parser and stale snapshots | needs-triage | unranked | INC-001 |
| [TASK-0141](tickets/verification/TASK-0141-dispatch-tests-write-to-bare-val-fields-that-the-checker-treats-as-immut/README.md) | dispatch tests write to bare `_val` fields that the checker treats as immutable | needs-triage | unranked | F-008 |
| [TASK-0456](tickets/verification/TASK-0456-attribute-canonical-source-diagnostics-blocking-checked-storage-fixture/README.md) | Attribute canonical-source diagnostics blocking checked storage fixture | done | unranked |  |
