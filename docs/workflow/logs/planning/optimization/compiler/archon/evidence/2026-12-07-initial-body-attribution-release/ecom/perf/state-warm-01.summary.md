# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `0fb5d3f94e6b8893c5060e3d05cc7f8c5f536072`
- Recorder elapsed: **7,920.388 ms**
- Spans: **2089**
- Query metric rows: **882**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 2,180.986 | 2,180.986 | 2,180.986 |
| `semantic.callable_signature_snapshot` | 269 | 1,440.621 | 1,440.621 | 144.065 |
| `universe_artifact.section_validation` | 1 | 1,187.293 | 1,187.293 | 1,187.293 |
| `archon.root_action` | 1 | 5,794.434 | 785.928 | 5,794.434 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 761.373 | 761.373 | 761.373 |
| `callable_body.recompute_lifecycle` | 362 | 730.279 | 730.279 | 20.141 |
| `archon.toolchain_load.universe` | 1 | 1,994.766 | 615.862 | 1,994.766 |
| `semantic.update.callable_signatures` | 1 | 521.942 | 521.942 | 521.942 |
| `package.dependency_admission` | 1 | 440.747 | 440.747 | 440.747 |
| `semantic.update.callable_bodies.downstream` | 1 | 347.226 | 347.226 | 347.226 |
| `semantic.update.conformances` | 1 | 206.298 | 206.298 | 206.298 |
| `universe_artifact.relocation` | 1 | 133.552 | 133.552 | 133.552 |
| `semantic.update.static_definitions` | 1 | 122.026 | 122.026 | 122.026 |
| `archon.toolchain_load.universe_digest` | 1 | 68.820 | 68.820 | 68.820 |
| `package.capture.total` | 1 | 4,483.352 | 62.829 | 4,483.352 |
| `archon.command` | 1 | 7,920.289 | 60.735 | 7,920.289 |
| `semantic.update.snapshot_publication` | 1 | 54.200 | 54.200 | 54.200 |
| `package.check` | 1 | 5,008.506 | 51.275 | 5,008.506 |
| `universe_artifact.container_validation` | 1 | 50.857 | 50.857 | 50.857 |
| `package.executable_finalize` | 1 | 42.048 | 42.048 | 42.048 |
| `package.graph_realization` | 1 | 33.132 | 33.132 | 33.132 |
| `semantic.session_init` | 1 | 32.198 | 32.198 | 32.198 |
| `semantic.update.declaration_surfaces` | 1 | 30.560 | 30.560 | 30.560 |
| `callable_body.preparation` | 379 | 26.126 | 26.126 | 0.786 |
| `source_discovery` | 1 | 16.550 | 16.550 | 16.550 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 14.881 | 14.881 | 14.881 |
| `package.query_freeze` | 1 | 14.622 | 14.622 | 14.622 |
| `semantic.update.module_initializers` | 1 | 11.650 | 11.650 | 11.650 |
| `semantic.update.generic_headers` | 1 | 10.862 | 10.862 | 10.862 |
| `semantic.update.total` | 1 | 4,304.178 | 10.582 | 4,304.178 |
| `universe_artifact.file_read` | 1 | 7.202 | 7.202 | 7.202 |
| `callable_body.fingerprint` | 379 | 6.634 | 6.634 | 0.162 |
| `callable_body.reuse_validation` | 269 | 6.534 | 6.534 | 0.307 |
| `semantic.update.callable_bodies.initial.main` | 1 | 6.297 | 6.297 | 6.297 |
| `semantic.update.declarations` | 1 | 6.146 | 6.146 | 6.146 |
| `semantic.update.dependency_graphs` | 1 | 6.137 | 6.137 | 6.137 |
| `package.dependency_fingerprints` | 1 | 4.577 | 4.577 | 4.577 |
| `semantic.update.diagnostics` | 1 | 3.840 | 3.840 | 3.840 |
| `compilation` | 1 | 4,352.577 | 3.341 | 4,352.577 |
| `link` | 1 | 3.009 | 3.009 | 3.009 |
| `semantic.update.structural_shards` | 1 | 2.541 | 2.541 | 2.541 |
| `semantic.update.module_publication_prep` | 1 | 2.072 | 2.072 | 2.072 |
| `semantic.update.effects` | 1 | 1.877 | 1.877 | 1.877 |
| `callable_body.declaration_contract` | 379 | 0.962 | 0.962 | 0.018 |
| `archon.dependency_resolution` | 1 | 0.767 | 0.767 | 0.767 |
| `semantic.update.module_bindings` | 1 | 0.730 | 0.730 | 0.730 |
| `semantic.update.formal_projection` | 1 | 0.727 | 0.727 | 0.727 |
| `semantic.update.inputs` | 1 | 0.656 | 0.656 | 0.656 |
| `archon.project_discovery` | 2 | 0.546 | 0.546 | 0.449 |
| `semantic.update.source_index` | 1 | 0.492 | 0.492 | 0.492 |
| `archon.toolchain_load.definition` | 1 | 0.149 | 0.149 | 0.149 |
| `archon.toolchain_load.total` | 1 | 2,063.807 | 0.072 | 2,063.807 |
| `semantic.update.invalidation` | 1 | 0.035 | 0.035 | 0.035 |
| `semantic.update.advisory` | 1 | 0.032 | 0.032 | 0.032 |
| `semantic.update.callable_bodies.initial` | 1 | 2,963.543 | 0.006 | 2,963.543 |
| `semantic.update.module_bodies` | 1 | 365.521 | 0.003 | 365.521 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **7,920.289 ms**
- Recorder time outside root spans: **0.100 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 269 | 17 | 0 | 362 | 64 | 624.059 | 20.124 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 421.046 | 3.182 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 30.602 | 0.634 |
| `linked_name` | 1008 | 0 | 0 | 1008 | 0 | 14.091 | 0.065 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 9.240 | 0.808 |
| `module_behavior_route` | 612 | 0 | 0 | 612 | 0 | 6.684 | 0.486 |
| `callable_signature` | 415 | 0 | 0 | 989 | 309 | 5.366 | 0.102 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.879 | 0.279 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 4.431 | 0.303 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 3.015 | 0.188 |
| `callable_definition` | 376 | 26 | 0 | 350 | 0 | 2.604 | 0.076 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 2.226 | 0.305 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.311 | 0.044 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.290 | 0.098 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 1.132 | 0.068 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.960 | 0.031 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 0.933 | 0.014 |
| `module_static_bindings` | 200 | 143 | 0 | 57 | 17 | 0.820 | 0.069 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.794 | 0.019 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.443 | 0.045 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.360 | 0.020 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.342 | 0.020 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.192 | 0.016 |
| `linked_interface` | 1561 | 1521 | 0 | 40 | 0 | 0.148 | 0.012 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.142 | 0.010 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.089 | 0.043 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.022 | 0.012 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.021 | 0.008 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.016 | 0.012 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 35 | 42 | 72.389 | 8.158 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 58.785 | 3.101 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 12 | 10 | 49.121 | 8.549 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 13 | 13 | 47.034 | 12.357 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 16 | 21 | 39.334 | 20.124 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 29.298 | 6.346 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 28.857 | 2.704 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 8 | 7 | 28.423 | 5.575 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 13 | 16 | 28.405 | 6.429 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 26.731 | 2.607 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 8 | 11 | 23.740 | 5.681 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 19.860 | 13.480 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 13 | 14 | 18.759 | 2.738 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 18.560 | 2.753 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 13 | 18 | 18.094 | 2.423 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 5 | 5 | 17.293 | 6.153 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 9 | 18 | 17.233 | 6.208 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 17.222 | 3.013 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 8 | 10 | 16.740 | 3.198 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 16.740 | 3.083 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 16.731 | 2.422 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 15.201 | 2.965 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 8 | 12 | 15.184 | 4.481 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 8 | 8 | 15.131 | 3.344 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 5 | 6 | 14.438 | 3.582 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 14.330 | 2.309 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 13.970 | 2.963 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 13.366 | 2.446 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 10 | 19 | 12.875 | 2.257 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: stress }` | `` | 10 | 5 | 12.047 | 3.030 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 4 | 4 | 11.974 | 5.570 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 11.728 | 2.657 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 16 | 8 | 11.255 | 2.625 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 8 | 8 | 11.184 | 2.572 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: reporting }` | `` | 2 | 2 | 10.782 | 5.887 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 28 | 14 | 10.609 | 2.249 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 6 | 9 | 10.435 | 3.384 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: logistics_measure }` | `` | 4 | 5 | 9.815 | 3.420 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: policies }` | `` | 14 | 7 | 9.746 | 3.182 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 26 | 13 | 9.725 | 2.074 |

## Counters

| Counter | Value |
|---|---:|
| `callable_signature_snapshot_entries` | 1,278,826 |
| `type_store_intern_requests` | 99,469 |
| `type_store_intern_hits` | 90,790 |
| `type_normalization_calls` | 23,416 |
| `conformance_contributions_examined` | 13,725 |
| `type_substitution_nodes_visited` | 13,694 |
| `type_relation_memo_misses` | 13,448 |
| `type_relation_pairs_evaluated` | 13,448 |
| `type_relation_steps` | 13,448 |
| `conformance_bucket_reads` | 9,652 |
| `type_relation_subtype_checks` | 9,034 |
| `semantic_db_undo_dependency_entries` | 8,868 |
| `type_store_intern_misses` | 8,679 |
| `flow_bindings_visited` | 6,066 |
| `canonical_query.total_rows_examined` | 5,384 |
| `semantic_db_undo_dependency_forward_entries` | 5,384 |
| `semantic_db_undo_product_entries` | 5,384 |
| `semantic_db_undo_query_state_entries` | 5,384 |
| `semantic_db_undo_last_known_good_entries` | 5,335 |
| `canonical_query.immutable_hits` | 5,007 |
| `semantic_db_undo_dependency_reverse_entries` | 3,484 |
| `generic_inference_constraints_visited` | 2,886 |
| `canonical_query.ready_eligible` | 2,795 |
| `canonical_query.rejected` | 2,474 |
| `flow_fixpoint_entries_visited` | 2,136 |
| `canonical_query_rejected_unsupported_query_kind` | 2,068 |
| `generic_inference_constraints_generated` | 1,935 |
| `generic_inference_solve_calls` | 1,690 |
| `flow_states_joined` | 1,154 |
| `generic_inference_constraints_requeued` | 947 |
| `generic_conformance_proof_attempts` | 945 |
| `type_substitution_nodes_rebuilt` | 859 |
| `relation_hit_assumption_hashes` | 795 |
| `generic_conformance_proof_queries` | 789 |
| `generic_inference_sessions` | 782 |
| `type_relation_assignability_checks` | 703 |
| `type_substitution_summary_hits` | 654 |
| `flow_join_calls` | 543 |
| `flow_widen_bindings_visited` | 516 |
| `callable_body_declaration_contract_currentness_checks` | 379 |
| `callable_body_declaration_contract_observations` | 379 |
| `callable_body_fingerprint_initial_calls` | 379 |
| `callable_body_requests` | 379 |
| `callable_body_recomputed` | 362 |
| `flow_fixpoint_key_builds` | 344 |
| `canonical_query_rejected_negative_local_candidate_set` | 326 |
| `flow_facts_visited` | 309 |
| `callable_signature_snapshots` | 269 |
| `type_substitution_summary_computations` | 180 |
| `relation_scoped_cache_hits` | 97 |
| `generic_conformance_derived_proofs` | 96 |
| `flow_loop_probes` | 86 |
| `flow_widen_calls` | 86 |
| `trait_surfaces_examined` | 76 |
| `canonical_query_rejected_final_aggregate_mismatch` | 73 |
| `relation_scoped_cache_misses` | 73 |
| `semantic_db_undo_module_key_entries` | 57 |
| `semantic_reverse_closure_edges_considered` | 51 |
| `semantic_reverse_closure_nodes_visited` | 51 |
| `type_substitution_subtrees_skipped` | 50 |
| `semantic_callable_body_downstream_pass_queries` | 36 |
| `semantic_callable_body_module_pass_queries` | 28 |
| `semantic_reverse_closure_seeds` | 24 |
| `callable_body_direct_reuse` | 17 |
| `canonical_query_rejected_mutable_dependency` | 7 |
| `prior_object_read_count` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 945 | 1,045 | 1.106 | 2 |
| `generic_inference_constraints_per_solve` | 1,690 | 3,740 | 2.213 | 8 |

