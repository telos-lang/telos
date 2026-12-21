# Archon performance report summary

- Run: `archon.check.ecom.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **34,079.197 ms**
- Spans: **71**
- Query metric rows: **2589**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 4 | 14,110.630 | 14,110.630 | 5,704.663 |
| `semantic.update.total` | 4 | 13,817.590 | 13,817.590 | 4,863.327 |
| `archon.root_action` | 1 | 31,959.757 | 3,069.582 | 31,959.757 |
| `universe_artifact.section_validation` | 1 | 1,241.394 | 1,241.394 | 1,241.394 |
| `archon.toolchain_load.universe` | 1 | 2,012.424 | 588.844 | 2,012.424 |
| `package.dependency_admission` | 4 | 503.240 | 503.240 | 393.095 |
| `universe_artifact.relocation` | 1 | 125.868 | 125.868 | 125.868 |
| `package.check` | 1 | 11,223.990 | 105.054 | 11,223.990 |
| `semantic.session_init` | 4 | 81.323 | 81.323 | 25.997 |
| `package.executable_finalize` | 4 | 75.469 | 75.469 | 36.899 |
| `package.capture.total` | 4 | 28,255.274 | 70.616 | 10,699.817 |
| `archon.toolchain_load.universe_digest` | 1 | 54.166 | 54.166 | 54.166 |
| `archon.command` | 1 | 34,079.190 | 51.633 | 34,079.190 |
| `universe_artifact.container_validation` | 1 | 49.699 | 49.699 | 49.699 |
| `package.query_freeze` | 4 | 36.288 | 36.288 | 14.531 |
| `source_discovery` | 4 | 29.932 | 29.932 | 13.580 |
| `package.graph_realization` | 1 | 26.024 | 26.024 | 26.024 |
| `package.dependency_fingerprints` | 4 | 13.546 | 13.546 | 5.797 |
| `package.documentation` | 4 | 6.848 | 6.848 | 2.433 |
| `universe_artifact.file_read` | 1 | 6.619 | 6.619 | 6.619 |
| `compilation` | 4 | 13,906.088 | 6.551 | 4,905.957 |
| `link` | 4 | 6.477 | 6.477 | 2.874 |
| `archon.dependency_resolution` | 1 | 0.622 | 0.622 | 0.622 |
| `vm.kernel` | 3 | 0.582 | 0.582 | 0.203 |
| `archon.project_discovery` | 2 | 0.502 | 0.502 | 0.432 |
| `archon.toolchain_load.total` | 1 | 2,066.675 | 0.055 | 2,066.675 |
| `archon.toolchain_load.definition` | 1 | 0.030 | 0.030 | 0.030 |
| `package.incremental_graph` | 4 | 14,110.635 | 0.004 | 5,704.665 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **34,079.190 ms**
- Recorder time outside root spans: **0.008 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1394 | 17 | 0 | 1869 | 911 | 2,050.637 | 53.933 |
| `callable_declaration_contract` | 4427 | 2826 | 0 | 1734 | 0 | 974.018 | 13.840 |
| `field_signature` | 93 | 0 | 0 | 93 | 0 | 169.764 | 2.279 |
| `effective_witness_route` | 488 | 244 | 0 | 244 | 0 | 35.278 | 1.415 |
| `static_constant` | 125 | 0 | 0 | 125 | 125 | 33.856 | 1.017 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 29.582 | 0.618 |
| `linked_name` | 1829 | 0 | 0 | 1829 | 0 | 21.689 | 0.196 |
| `declaration_surface` | 473 | 0 | 0 | 473 | 17 | 13.684 | 1.041 |
| `callable_signature` | 1019 | 0 | 0 | 2733 | 999 | 11.933 | 0.066 |
| `source_formal_attachment` | 1097 | 0 | 0 | 1097 | 0 | 10.164 | 0.076 |
| `module_behavior_route` | 1000 | 0 | 0 | 1000 | 0 | 8.474 | 0.032 |
| `generic_conformance` | 90 | 0 | 0 | 96 | 0 | 8.151 | 1.148 |
| `callable_definition` | 1516 | 565 | 0 | 951 | 0 | 5.891 | 0.031 |
| `checked_static_body` | 10 | 0 | 0 | 5 | 0 | 4.656 | 4.502 |
| `unlinked_interface` | 137 | 0 | 0 | 137 | 0 | 4.354 | 0.261 |
| `hierarchy_edge` | 408 | 0 | 0 | 408 | 0 | 3.127 | 0.077 |
| `constructor_initialization` | 432 | 0 | 0 | 432 | 0 | 2.168 | 0.015 |
| `declaration_shell` | 1109 | 697 | 0 | 412 | 0 | 1.956 | 0.016 |
| `associated_surface` | 408 | 0 | 0 | 408 | 0 | 1.805 | 0.017 |
| `data_declaration` | 283 | 0 | 0 | 283 | 0 | 1.443 | 0.021 |
| `module_static_bindings` | 548 | 390 | 0 | 158 | 21 | 1.307 | 0.057 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.259 | 0.099 |
| `source_structure` | 137 | 0 | 0 | 137 | 0 | 0.981 | 0.028 |
| `module_static_binding_catalog` | 137 | 0 | 0 | 137 | 0 | 0.605 | 0.022 |
| `enum_declaration` | 78 | 0 | 0 | 78 | 0 | 0.487 | 0.017 |
| `linked_interface` | 3320 | 3183 | 0 | 137 | 0 | 0.481 | 0.009 |
| `parsed_module` | 137 | 0 | 0 | 137 | 0 | 0.466 | 0.009 |
| `public_export` | 54 | 0 | 0 | 54 | 0 | 0.413 | 0.022 |
| `enum_requirements` | 78 | 0 | 0 | 78 | 0 | 0.384 | 0.014 |
| `trait_surface` | 598 | 424 | 0 | 16 | 0 | 0.151 | 0.014 |
| `static_definition` | 5 | 0 | 0 | 5 | 0 | 0.114 | 0.096 |
| `trait_header` | 16 | 0 | 0 | 16 | 0 | 0.071 | 0.011 |
| `conformance_dispatch` | 243 | 243 | 0 | 243 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 137 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 45 | 51 | 207.484 | 30.973 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 40 | 41 | 171.407 | 10.951 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrinker }` | `` | 9 | 8 | 164.692 | 53.933 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 103.556 | 15.691 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 92.400 | 7.311 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.search }` | `` | 17 | 16 | 90.502 | 25.603 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 34 | 34 | 60.752 | 1.945 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 57.668 | 5.061 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 159 | 42 | 54.132 | 2.485 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 70 | 82 | 53.198 | 3.923 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 52.591 | 2.416 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 87 | 38 | 50.846 | 4.471 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 50.498 | 2.451 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 46.207 | 1.046 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 57 | 19 | 42.180 | 2.569 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 42.008 | 6.381 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 40.577 | 3.074 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 38.987 | 2.386 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 43 | 43 | 34.228 | 3.217 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: strategies.collections }` | `` | 10 | 15 | 33.321 | 3.996 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 56 | 20 | 30.916 | 2.064 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 30.379 | 5.317 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 28.644 | 2.335 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 42 | 14 | 28.430 | 2.344 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: gen }` | `` | 37 | 14 | 28.366 | 2.369 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 34 | 34 | 28.083 | 2.747 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 27.409 | 1.972 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 27.209 | 13.840 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 26.483 | 2.686 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 25.858 | 2.746 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 25.763 | 2.545 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 24.650 | 5.809 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: legacy }` | `` | 16 | 16 | 23.541 | 3.367 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 22.848 | 10.491 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 22.831 | 3.742 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 22.345 | 2.251 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: core.assume }` | `` | 33 | 11 | 22.171 | 2.305 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 22.158 | 6.591 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: event_stream }` | `` | 14 | 14 | 21.000 | 4.363 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 11 | 11 | 20.998 | 2.047 |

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

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,746 | 4,014 | 2 |
| `generic_inference_constraints_per_solve` | 4,963 | 11,424 | 8 |
| `incremental_graph.dependencies_per_node` | 8,491 | 6,030 | 11 |
| `incremental_graph.dependency_conversion_ns` | 8,491 | 5,304,981,030 | 19,310,958 |
| `incremental_graph.node_capture_ns` | 8,491 | 13,759,912,742 | 40,942,875 |
| `incremental_graph.stable_query_key_ns` | 8,545 | 8,505,690,389 | 32,139,833 |
