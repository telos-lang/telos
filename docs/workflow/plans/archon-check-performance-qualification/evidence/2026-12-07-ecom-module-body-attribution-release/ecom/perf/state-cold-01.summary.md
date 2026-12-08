# Archon performance report summary

- Run: `archon.check.ecom.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **33,817.075 ms**
- Spans: **159**
- Query metric rows: **2589**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 4 | 13,586.731 | 13,586.731 | 5,190.475 |
| `semantic.update.callable_bodies.downstream` | 4 | 8,376.079 | 8,376.079 | 3,436.139 |
| `archon.root_action` | 1 | 31,566.404 | 3,114.191 | 31,566.404 |
| `semantic.update.callable_bodies.initial` | 4 | 2,118.937 | 2,118.937 | 1,044.485 |
| `semantic.update.callable_signatures` | 4 | 1,409.635 | 1,409.635 | 576.569 |
| `universe_artifact.section_validation` | 1 | 1,233.342 | 1,233.342 | 1,233.342 |
| `semantic.update.conformances` | 4 | 750.630 | 750.630 | 376.631 |
| `archon.toolchain_load.universe` | 1 | 2,147.011 | 723.935 | 2,147.011 |
| `semantic.update.source_index` | 4 | 524.663 | 524.663 | 208.478 |
| `package.dependency_admission` | 4 | 499.192 | 499.192 | 388.352 |
| `semantic.update.static_definitions` | 4 | 301.255 | 301.255 | 183.180 |
| `universe_artifact.relocation` | 1 | 131.525 | 131.525 | 131.525 |
| `semantic.update.snapshot_publication` | 4 | 125.690 | 125.690 | 48.831 |
| `semantic.update.declaration_surfaces` | 4 | 99.700 | 99.700 | 36.477 |
| `package.check` | 1 | 10,620.188 | 94.871 | 10,620.188 |
| `semantic.update.formal_projection` | 4 | 92.216 | 92.216 | 52.193 |
| `semantic.session_init` | 4 | 82.874 | 82.874 | 26.118 |
| `package.executable_finalize` | 4 | 75.670 | 75.670 | 36.234 |
| `package.capture.total` | 4 | 27,831.737 | 66.873 | 10,111.328 |
| `archon.toolchain_load.universe_digest` | 1 | 56.006 | 56.006 | 56.006 |
| `universe_artifact.container_validation` | 1 | 50.749 | 50.749 | 50.749 |
| `archon.command` | 1 | 33,817.039 | 44.913 | 33,817.039 |
| `package.query_freeze` | 4 | 36.854 | 36.854 | 13.844 |
| `source_discovery` | 4 | 29.759 | 29.759 | 13.552 |
| `semantic.update.module_initializers` | 4 | 28.218 | 28.218 | 18.787 |
| `package.graph_realization` | 1 | 25.638 | 25.638 | 25.638 |
| `semantic.update.total` | 4 | 13,920.983 | 22.146 | 4,795.799 |
| `semantic.update.generic_headers` | 4 | 14.763 | 14.763 | 9.530 |
| `semantic.update.dependency_graphs` | 4 | 13.996 | 13.996 | 4.803 |
| `semantic.update.declarations` | 4 | 13.121 | 13.121 | 5.129 |
| `package.dependency_fingerprints` | 4 | 12.307 | 12.307 | 4.365 |
| `semantic.update.diagnostics` | 4 | 8.777 | 8.777 | 3.457 |
| `semantic.update.structural_shards` | 4 | 8.084 | 8.084 | 2.448 |
| `universe_artifact.file_read` | 1 | 7.423 | 7.423 | 7.423 |
| `package.documentation` | 4 | 6.776 | 6.776 | 2.732 |
| `link` | 4 | 6.526 | 6.526 | 2.833 |
| `compilation` | 4 | 14,009.556 | 6.378 | 4,837.628 |
| `semantic.update.module_publication_prep` | 4 | 4.686 | 4.686 | 1.987 |
| `semantic.update.effects` | 4 | 4.434 | 4.434 | 2.211 |
| `semantic.update.module_bindings` | 4 | 2.128 | 2.128 | 0.853 |
| `semantic.update.inputs` | 4 | 1.420 | 1.420 | 0.541 |
| `archon.project_discovery` | 2 | 1.250 | 1.250 | 1.124 |
| `archon.dependency_resolution` | 1 | 1.145 | 1.145 | 1.145 |
| `vm.kernel` | 3 | 0.775 | 0.775 | 0.368 |
| `semantic.update.advisory` | 4 | 0.208 | 0.208 | 0.077 |
| `archon.toolchain_load.definition` | 1 | 0.207 | 0.207 | 0.207 |
| `semantic.update.invalidation` | 4 | 0.191 | 0.191 | 0.109 |
| `archon.toolchain_load.total` | 1 | 2,203.328 | 0.105 | 2,203.328 |
| `universe_artifact.publication` | 1 | 0.037 | 0.037 | 0.037 |
| `semantic.update.module_bodies` | 4 | 8,419.894 | 0.007 | 3,450.275 |
| `package.incremental_graph` | 4 | 13,586.738 | 0.007 | 5,190.478 |

## Recorder coverage

- Root-span union: **33,817.039 ms**
- Recorder time outside root spans: **0.036 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1394 | 17 | 0 | 1869 | 911 | 2,058.884 | 54.099 |
| `callable_declaration_contract` | 4427 | 2826 | 0 | 1734 | 0 | 933.492 | 2.637 |
| `field_signature` | 93 | 0 | 0 | 93 | 0 | 168.166 | 2.325 |
| `effective_witness_route` | 488 | 244 | 0 | 244 | 0 | 34.793 | 0.756 |
| `static_constant` | 125 | 0 | 0 | 125 | 125 | 32.399 | 0.923 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 28.213 | 0.527 |
| `linked_name` | 1829 | 0 | 0 | 1829 | 0 | 21.490 | 0.184 |
| `declaration_surface` | 473 | 0 | 0 | 473 | 17 | 13.539 | 0.997 |
| `callable_signature` | 1019 | 0 | 0 | 2733 | 999 | 11.699 | 0.032 |
| `source_formal_attachment` | 1097 | 0 | 0 | 1097 | 0 | 9.636 | 0.077 |
| `module_behavior_route` | 1000 | 0 | 0 | 1000 | 0 | 8.714 | 0.028 |
| `generic_conformance` | 90 | 0 | 0 | 96 | 0 | 8.016 | 1.185 |
| `callable_definition` | 1516 | 565 | 0 | 951 | 0 | 6.046 | 0.038 |
| `checked_static_body` | 10 | 0 | 0 | 5 | 0 | 5.329 | 5.234 |
| `unlinked_interface` | 137 | 0 | 0 | 137 | 0 | 4.427 | 0.258 |
| `hierarchy_edge` | 408 | 0 | 0 | 408 | 0 | 3.047 | 0.133 |
| `constructor_initialization` | 432 | 0 | 0 | 432 | 0 | 2.120 | 0.016 |
| `declaration_shell` | 1109 | 697 | 0 | 412 | 0 | 2.067 | 0.019 |
| `associated_surface` | 408 | 0 | 0 | 408 | 0 | 1.787 | 0.022 |
| `data_declaration` | 283 | 0 | 0 | 283 | 0 | 1.380 | 0.029 |
| `module_static_bindings` | 548 | 390 | 0 | 158 | 21 | 1.318 | 0.058 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.101 | 0.101 |
| `source_structure` | 137 | 0 | 0 | 137 | 0 | 0.883 | 0.020 |
| `module_static_binding_catalog` | 137 | 0 | 0 | 137 | 0 | 0.656 | 0.025 |
| `enum_declaration` | 78 | 0 | 0 | 78 | 0 | 0.566 | 0.018 |
| `linked_interface` | 3320 | 3183 | 0 | 137 | 0 | 0.483 | 0.012 |
| `parsed_module` | 137 | 0 | 0 | 137 | 0 | 0.476 | 0.015 |
| `public_export` | 54 | 0 | 0 | 54 | 0 | 0.431 | 0.018 |
| `enum_requirements` | 78 | 0 | 0 | 78 | 0 | 0.414 | 0.018 |
| `trait_surface` | 598 | 424 | 0 | 16 | 0 | 0.175 | 0.026 |
| `static_definition` | 5 | 0 | 0 | 5 | 0 | 0.124 | 0.103 |
| `trait_header` | 16 | 0 | 0 | 16 | 0 | 0.071 | 0.008 |
| `conformance_dispatch` | 243 | 243 | 0 | 243 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 137 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 45 | 51 | 211.132 | 31.975 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 40 | 41 | 174.281 | 11.775 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrinker }` | `` | 9 | 8 | 164.818 | 54.099 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 102.683 | 15.579 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.search }` | `` | 17 | 16 | 92.423 | 27.681 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 90.928 | 7.336 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 34 | 34 | 61.448 | 2.240 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 57.599 | 5.222 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 70 | 82 | 54.329 | 4.169 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 51.384 | 2.297 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 159 | 42 | 50.309 | 2.467 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 49.878 | 2.338 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 45.740 | 1.120 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 87 | 38 | 43.244 | 2.206 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 42.077 | 6.368 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 39.939 | 2.540 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 57 | 19 | 39.163 | 2.371 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 37.415 | 2.558 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 56 | 20 | 34.636 | 2.502 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: strategies.collections }` | `` | 10 | 15 | 34.420 | 4.491 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 43 | 43 | 33.634 | 2.585 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 30.814 | 4.544 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: gen }` | `` | 37 | 14 | 28.850 | 2.610 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 28.843 | 2.535 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 28.649 | 1.991 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 34 | 34 | 28.177 | 2.517 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 42 | 14 | 28.001 | 2.302 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 26.236 | 2.812 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 25.294 | 5.807 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 24.774 | 2.243 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: legacy }` | `` | 16 | 16 | 23.863 | 3.308 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 23.768 | 2.240 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 23.626 | 3.929 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: core.assume }` | `` | 33 | 11 | 23.258 | 2.371 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 23.028 | 10.629 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 22.328 | 2.365 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 21.780 | 6.641 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: event_stream }` | `` | 14 | 14 | 21.434 | 4.293 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 6 | 6 | 19.490 | 5.110 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.evaluator }` | `` | 12 | 12 | 19.265 | 3.516 |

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
| `incremental_graph.dependency_conversion_ns` | 8,491 | 5,110.413 | 601.862 | 10.709 |
| `incremental_graph.node_capture_ns` | 8,491 | 13,232.109 | 1,558.369 | 11.687 |
| `incremental_graph.stable_query_key_ns` | 8,545 | 8,174.561 | 956.648 | 5.693 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,746 | 4,014 | 1.072 | 2 |
| `generic_inference_constraints_per_solve` | 4,963 | 11,424 | 2.302 | 8 |
| `incremental_graph.dependencies_per_node` | 8,491 | 6,030 | 0.710 | 11 |
