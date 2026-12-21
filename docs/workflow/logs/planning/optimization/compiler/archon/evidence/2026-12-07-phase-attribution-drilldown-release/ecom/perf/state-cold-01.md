# Archon performance report summary

- Run: `archon.check.ecom.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **37,109.799 ms**
- Spans: **71**
- Query metric rows: **2589**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 4 | 15,894.778 | 15,894.778 | 5,724.037 |
| `semantic.update.total` | 4 | 14,912.658 | 14,912.658 | 5,154.619 |
| `archon.root_action` | 1 | 34,925.309 | 3,139.733 | 34,925.309 |
| `universe_artifact.section_validation` | 1 | 1,268.084 | 1,268.084 | 1,268.084 |
| `archon.toolchain_load.universe` | 1 | 2,079.325 | 610.338 | 2,079.325 |
| `package.dependency_admission` | 4 | 522.269 | 522.269 | 398.757 |
| `universe_artifact.relocation` | 1 | 142.555 | 142.555 | 142.555 |
| `package.check` | 1 | 11,527.469 | 93.485 | 11,527.469 |
| `semantic.session_init` | 4 | 88.781 | 88.781 | 27.336 |
| `package.executable_finalize` | 4 | 75.386 | 75.386 | 36.053 |
| `package.capture.total` | 4 | 31,141.595 | 69.164 | 11,007.736 |
| `archon.toolchain_load.universe_digest` | 1 | 56.966 | 56.966 | 56.966 |
| `universe_artifact.container_validation` | 1 | 51.169 | 51.169 | 51.169 |
| `archon.command` | 1 | 37,109.787 | 46.083 | 37,109.787 |
| `package.query_freeze` | 4 | 36.513 | 36.513 | 14.039 |
| `source_discovery` | 4 | 31.677 | 31.677 | 14.735 |
| `package.graph_realization` | 1 | 27.491 | 27.491 | 27.491 |
| `package.dependency_fingerprints` | 4 | 12.682 | 12.682 | 4.641 |
| `universe_artifact.file_read` | 1 | 7.178 | 7.178 | 7.178 |
| `link` | 4 | 6.659 | 6.659 | 3.107 |
| `package.documentation` | 4 | 6.648 | 6.648 | 2.591 |
| `compilation` | 4 | 15,001.347 | 6.644 | 5,196.698 |
| `archon.dependency_resolution` | 1 | 1.249 | 1.249 | 1.249 |
| `vm.kernel` | 3 | 0.735 | 0.735 | 0.279 |
| `archon.project_discovery` | 2 | 0.735 | 0.735 | 0.634 |
| `archon.toolchain_load.total` | 1 | 2,136.412 | 0.081 | 2,136.412 |
| `archon.toolchain_load.definition` | 1 | 0.040 | 0.040 | 0.040 |
| `package.incremental_graph` | 4 | 15,894.783 | 0.005 | 5,724.039 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **37,109.787 ms**
- Recorder time outside root spans: **0.012 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1394 | 17 | 0 | 1869 | 911 | 2,231.812 | 59.339 |
| `callable_declaration_contract` | 4427 | 2826 | 0 | 1734 | 0 | 1,016.802 | 9.210 |
| `field_signature` | 93 | 0 | 0 | 93 | 0 | 186.086 | 3.941 |
| `effective_witness_route` | 488 | 244 | 0 | 244 | 0 | 35.703 | 0.681 |
| `static_constant` | 125 | 0 | 0 | 125 | 125 | 34.427 | 1.032 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 28.942 | 0.570 |
| `linked_name` | 1829 | 0 | 0 | 1829 | 0 | 24.270 | 0.168 |
| `declaration_surface` | 473 | 0 | 0 | 473 | 17 | 15.946 | 1.044 |
| `callable_signature` | 1019 | 0 | 0 | 2733 | 999 | 12.673 | 0.051 |
| `source_formal_attachment` | 1097 | 0 | 0 | 1097 | 0 | 9.391 | 0.034 |
| `module_behavior_route` | 1000 | 0 | 0 | 1000 | 0 | 9.168 | 0.087 |
| `generic_conformance` | 90 | 0 | 0 | 96 | 0 | 8.825 | 1.375 |
| `callable_definition` | 1516 | 565 | 0 | 951 | 0 | 6.628 | 0.048 |
| `unlinked_interface` | 137 | 0 | 0 | 137 | 0 | 4.751 | 0.271 |
| `checked_static_body` | 10 | 0 | 0 | 5 | 0 | 4.678 | 4.590 |
| `hierarchy_edge` | 408 | 0 | 0 | 408 | 0 | 3.252 | 0.072 |
| `constructor_initialization` | 432 | 0 | 0 | 432 | 0 | 2.179 | 0.030 |
| `declaration_shell` | 1109 | 697 | 0 | 412 | 0 | 2.120 | 0.020 |
| `associated_surface` | 408 | 0 | 0 | 408 | 0 | 1.808 | 0.012 |
| `data_declaration` | 283 | 0 | 0 | 283 | 0 | 1.405 | 0.019 |
| `module_static_bindings` | 548 | 390 | 0 | 158 | 21 | 1.340 | 0.071 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.102 | 0.109 |
| `source_structure` | 137 | 0 | 0 | 137 | 0 | 0.965 | 0.041 |
| `module_static_binding_catalog` | 137 | 0 | 0 | 137 | 0 | 0.618 | 0.023 |
| `enum_declaration` | 78 | 0 | 0 | 78 | 0 | 0.589 | 0.018 |
| `linked_interface` | 3320 | 3183 | 0 | 137 | 0 | 0.508 | 0.024 |
| `parsed_module` | 137 | 0 | 0 | 137 | 0 | 0.488 | 0.009 |
| `public_export` | 54 | 0 | 0 | 54 | 0 | 0.440 | 0.018 |
| `enum_requirements` | 78 | 0 | 0 | 78 | 0 | 0.432 | 0.015 |
| `trait_surface` | 598 | 424 | 0 | 16 | 0 | 0.182 | 0.018 |
| `static_definition` | 5 | 0 | 0 | 5 | 0 | 0.127 | 0.102 |
| `trait_header` | 16 | 0 | 0 | 16 | 0 | 0.074 | 0.009 |
| `conformance_dispatch` | 243 | 243 | 0 | 243 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 137 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 45 | 51 | 220.457 | 32.890 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 40 | 41 | 183.890 | 12.771 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrinker }` | `` | 9 | 8 | 179.893 | 59.339 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 139.792 | 46.208 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.search }` | `` | 17 | 16 | 100.818 | 28.064 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 98.985 | 8.524 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 34 | 34 | 68.238 | 2.661 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 65.275 | 9.210 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 63.360 | 5.512 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 70 | 82 | 58.407 | 4.686 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 159 | 42 | 55.376 | 2.623 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 50.982 | 2.142 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 87 | 38 | 47.653 | 2.445 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 45.965 | 6.913 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 45.779 | 1.053 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 43.302 | 2.910 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 57 | 19 | 41.563 | 2.920 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 38.005 | 2.263 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 56 | 20 | 37.215 | 3.051 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 43 | 43 | 36.875 | 2.987 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: strategies.collections }` | `` | 10 | 15 | 36.284 | 5.173 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 34.588 | 4.072 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 31.670 | 4.749 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: gen }` | `` | 37 | 14 | 29.858 | 2.435 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 34 | 34 | 29.748 | 2.771 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 29.309 | 2.217 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 28.968 | 3.055 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 42 | 14 | 28.913 | 2.136 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 26.582 | 6.056 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 26.085 | 2.459 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: legacy }` | `` | 16 | 16 | 25.509 | 3.507 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 25.245 | 2.233 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: core.assume }` | `` | 33 | 11 | 24.806 | 2.607 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 24.638 | 4.133 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 23.817 | 10.736 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 23.734 | 2.489 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: event_stream }` | `` | 14 | 14 | 23.558 | 5.451 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 23.103 | 7.138 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: suite }` | `` | 34 | 12 | 21.762 | 2.374 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 11 | 11 | 21.171 | 2.203 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 308,177 |
| `type_store_intern_hits` | 296,609 |
| `type_normalization_calls` | 82,995 |
| `conformance_contributions_examined` | 61,957 |
| `flow_bindings_visited` | 57,245 |
| `type_relation_memo_misses` | 52,651 |
| `type_relation_pairs_evaluated` | 52,651 |
| `type_relation_steps` | 52,651 |
| `type_relation_subtype_checks` | 33,826 |
| `type_substitution_nodes_visited` | 30,788 |
| `conformance_bucket_reads` | 25,136 |
| `semantic_db_undo_dependency_entries` | 22,173 |
| `flow_fixpoint_entries_visited` | 20,604 |
| `canonical_query.immutable_hits` | 15,505 |
| `flow_fields_visited` | 14,807 |
| `canonical_query.total_rows_examined` | 13,859 |
| `semantic_db_undo_dependency_forward_entries` | 13,859 |
| `semantic_db_undo_product_entries` | 13,859 |
| `semantic_db_undo_query_state_entries` | 13,859 |
| `semantic_db_undo_last_known_good_entries` | 13,705 |
| `type_store_intern_misses` | 11,568 |
| `semantic_db_undo_dependency_reverse_entries` | 8,314 |
| `flow_states_joined` | 7,176 |
| `canonical_query.ready_eligible` | 7,098 |
| `generic_inference_constraints_visited` | 7,091 |
| `canonical_query.rejected` | 6,344 |
| `generic_inference_constraints_generated` | 5,114 |
| `canonical_query_rejected_unsupported_query_kind` | 4,971 |
| `generic_inference_solve_calls` | 4,963 |
| `relation_hit_assumption_hashes` | 4,701 |
| `flow_widen_bindings_visited` | 4,250 |
| `type_relation_assignability_checks` | 3,797 |
| `generic_conformance_proof_attempts` | 3,746 |
| `flow_join_calls` | 3,410 |
| `generic_conformance_proof_queries` | 3,348 |
| `flow_facts_visited` | 2,398 |
| `flow_fixpoint_key_builds` | 2,336 |
| `generic_inference_sessions` | 2,114 |
| `trait_surfaces_examined` | 2,007 |
| `generic_inference_constraints_requeued` | 1,971 |
| `canonical_query_rejected_negative_local_candidate_set` | 1,208 |
| `type_substitution_nodes_rebuilt` | 1,157 |
| `type_substitution_summary_hits` | 805 |
| `flow_loop_probes` | 591 |
| `flow_widen_calls` | 577 |
| `type_substitution_summary_computations` | 294 |
| `semantic_reverse_closure_nodes_visited` | 272 |
| `semantic_reverse_closure_seeds` | 243 |
| `generic_conformance_derived_proofs` | 222 |
| `semantic_db_undo_module_key_entries` | 184 |
| `relation_scoped_cache_hits` | 142 |
| `canonical_query_rejected_final_aggregate_mismatch` | 135 |
| `relation_scoped_cache_misses` | 114 |
| `compiler_modules_lowered` | 97 |
| `semantic_reverse_closure_edges_considered` | 59 |
| `type_substitution_subtrees_skipped` | 50 |
| `canonical_query_rejected_mutable_dependency` | 30 |
| `runtime_type_environment_intern_requests` | 12 |
| `runtime_type_environment_entries_created` | 9 |
| `runtime_specialization_requests` | 6 |
| `runtime_binding_recipe_requests` | 3 |
| `runtime_specialization_cache_hits` | 3 |
| `runtime_specialization_cache_misses` | 3 |
| `runtime_type_adapter_constructions` | 3 |

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 8,491 | 5,840.117 | 687.801 | 24.420 |
| `incremental_graph.node_capture_ns` | 8,491 | 15,426.538 | 1,816.811 | 25.639 |
| `incremental_graph.stable_query_key_ns` | 8,545 | 9,653.811 | 1,129.761 | 22.216 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,746 | 4,014 | 1.072 | 2 |
| `generic_inference_constraints_per_solve` | 4,963 | 11,424 | 2.302 | 8 |
| `incremental_graph.dependencies_per_node` | 8,491 | 6,030 | 0.710 | 11 |
