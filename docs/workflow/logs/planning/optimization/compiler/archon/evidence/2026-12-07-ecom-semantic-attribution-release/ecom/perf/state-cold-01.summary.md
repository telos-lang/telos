# Archon performance report summary

- Run: `archon.check.ecom.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **38,102.646 ms**
- Spans: **139**
- Query metric rows: **2589**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 4 | 15,638.524 | 15,638.524 | 6,072.107 |
| `semantic.update.module_bodies` | 4 | 9,500.498 | 9,500.498 | 3,767.043 |
| `archon.root_action` | 1 | 35,883.300 | 3,393.605 | 35,883.300 |
| `semantic.update.callable_bodies.initial` | 4 | 2,387.742 | 2,387.742 | 1,185.052 |
| `semantic.update.callable_signatures` | 4 | 1,579.573 | 1,579.573 | 622.005 |
| `universe_artifact.section_validation` | 1 | 1,257.646 | 1,257.646 | 1,257.646 |
| `semantic.update.conformances` | 4 | 1,012.490 | 1,012.490 | 598.527 |
| `archon.toolchain_load.universe` | 1 | 2,057.392 | 610.318 | 2,057.392 |
| `semantic.update.source_index` | 4 | 548.803 | 548.803 | 220.716 |
| `package.dependency_admission` | 4 | 533.884 | 533.884 | 415.507 |
| `semantic.update.static_definitions` | 4 | 320.012 | 320.012 | 193.218 |
| `package.check` | 1 | 12,103.379 | 140.574 | 12,103.379 |
| `semantic.update.snapshot_publication` | 4 | 135.572 | 135.572 | 52.712 |
| `universe_artifact.relocation` | 1 | 131.025 | 131.025 | 131.025 |
| `semantic.update.declaration_surfaces` | 4 | 114.538 | 114.538 | 37.311 |
| `archon.command` | 1 | 38,102.614 | 99.578 | 38,102.614 |
| `semantic.update.formal_projection` | 4 | 94.910 | 94.910 | 52.979 |
| `semantic.session_init` | 4 | 94.798 | 94.798 | 29.358 |
| `package.capture.total` | 4 | 31,788.134 | 91.782 | 11,521.043 |
| `package.executable_finalize` | 4 | 78.988 | 78.988 | 36.472 |
| `archon.toolchain_load.universe_digest` | 1 | 59.868 | 59.868 | 59.868 |
| `universe_artifact.container_validation` | 1 | 51.158 | 51.158 | 51.158 |
| `package.query_freeze` | 4 | 37.951 | 37.951 | 14.196 |
| `source_discovery` | 4 | 35.015 | 35.015 | 17.059 |
| `package.graph_realization` | 1 | 26.255 | 26.255 | 26.255 |
| `semantic.update.total` | 4 | 15,777.797 | 23.001 | 5,305.811 |
| `semantic.update.generic_headers` | 4 | 16.197 | 16.197 | 10.040 |
| `semantic.update.declarations` | 4 | 14.959 | 14.959 | 5.631 |
| `semantic.update.dependency_graphs` | 4 | 14.405 | 14.405 | 4.864 |
| `package.dependency_fingerprints` | 4 | 12.533 | 12.533 | 4.407 |
| `semantic.update.structural_shards` | 4 | 8.569 | 8.569 | 2.583 |
| `universe_artifact.file_read` | 1 | 7.244 | 7.244 | 7.244 |
| `package.documentation` | 4 | 7.043 | 7.043 | 2.867 |
| `compilation` | 4 | 15,870.483 | 6.873 | 5,348.406 |
| `link` | 4 | 6.824 | 6.824 | 3.151 |
| `semantic.update.effects` | 4 | 4.665 | 4.665 | 2.090 |
| `semantic.update.inputs` | 4 | 1.455 | 1.455 | 0.567 |
| `archon.dependency_resolution` | 1 | 1.184 | 1.184 | 1.184 |
| `archon.project_discovery` | 2 | 0.974 | 0.974 | 0.854 |
| `vm.kernel` | 3 | 0.848 | 0.848 | 0.401 |
| `archon.toolchain_load.definition` | 1 | 0.225 | 0.225 | 0.225 |
| `semantic.update.advisory` | 4 | 0.213 | 0.213 | 0.063 |
| `semantic.update.invalidation` | 4 | 0.196 | 0.196 | 0.113 |
| `archon.toolchain_load.total` | 1 | 2,117.578 | 0.092 | 2,117.578 |
| `package.incremental_graph` | 4 | 15,638.529 | 0.005 | 6,072.108 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **38,102.614 ms**
- Recorder time outside root spans: **0.032 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1394 | 17 | 0 | 1869 | 911 | 2,256.327 | 55.715 |
| `callable_declaration_contract` | 4427 | 2826 | 0 | 1734 | 0 | 1,054.549 | 9.281 |
| `field_signature` | 93 | 0 | 0 | 93 | 0 | 178.978 | 2.567 |
| `effective_witness_route` | 488 | 244 | 0 | 244 | 0 | 37.718 | 0.706 |
| `static_constant` | 125 | 0 | 0 | 125 | 125 | 35.107 | 1.229 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 30.077 | 0.662 |
| `linked_name` | 1829 | 0 | 0 | 1829 | 0 | 25.096 | 0.226 |
| `declaration_surface` | 473 | 0 | 0 | 473 | 17 | 15.112 | 1.097 |
| `callable_signature` | 1019 | 0 | 0 | 2733 | 999 | 13.030 | 0.104 |
| `generic_conformance` | 90 | 0 | 0 | 96 | 0 | 9.919 | 1.852 |
| `source_formal_attachment` | 1097 | 0 | 0 | 1097 | 0 | 9.814 | 0.050 |
| `module_behavior_route` | 1000 | 0 | 0 | 1000 | 0 | 9.276 | 0.070 |
| `callable_definition` | 1516 | 565 | 0 | 951 | 0 | 6.729 | 0.081 |
| `checked_static_body` | 10 | 0 | 0 | 5 | 0 | 5.283 | 5.194 |
| `unlinked_interface` | 137 | 0 | 0 | 137 | 0 | 4.528 | 0.266 |
| `hierarchy_edge` | 408 | 0 | 0 | 408 | 0 | 3.300 | 0.144 |
| `constructor_initialization` | 432 | 0 | 0 | 432 | 0 | 2.162 | 0.032 |
| `declaration_shell` | 1109 | 697 | 0 | 412 | 0 | 2.107 | 0.024 |
| `associated_surface` | 408 | 0 | 0 | 408 | 0 | 1.960 | 0.015 |
| `data_declaration` | 283 | 0 | 0 | 283 | 0 | 1.496 | 0.024 |
| `module_static_bindings` | 548 | 390 | 0 | 158 | 21 | 1.420 | 0.066 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.088 | 0.102 |
| `source_structure` | 137 | 0 | 0 | 137 | 0 | 0.958 | 0.032 |
| `module_static_binding_catalog` | 137 | 0 | 0 | 137 | 0 | 0.622 | 0.021 |
| `enum_declaration` | 78 | 0 | 0 | 78 | 0 | 0.583 | 0.019 |
| `linked_interface` | 3320 | 3183 | 0 | 137 | 0 | 0.502 | 0.013 |
| `parsed_module` | 137 | 0 | 0 | 137 | 0 | 0.472 | 0.008 |
| `public_export` | 54 | 0 | 0 | 54 | 0 | 0.448 | 0.023 |
| `enum_requirements` | 78 | 0 | 0 | 78 | 0 | 0.435 | 0.016 |
| `trait_surface` | 598 | 424 | 0 | 16 | 0 | 0.207 | 0.030 |
| `static_definition` | 5 | 0 | 0 | 5 | 0 | 0.132 | 0.109 |
| `trait_header` | 16 | 0 | 0 | 16 | 0 | 0.079 | 0.009 |
| `conformance_dispatch` | 243 | 243 | 0 | 243 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 137 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 45 | 51 | 241.356 | 45.856 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 40 | 41 | 187.306 | 12.784 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrinker }` | `` | 9 | 8 | 170.427 | 55.715 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 113.492 | 15.781 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.search }` | `` | 17 | 16 | 101.579 | 27.802 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 95.244 | 7.458 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 69.055 | 8.365 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 34 | 34 | 66.695 | 2.567 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 57.602 | 2.715 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 70 | 82 | 57.554 | 4.542 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 56.409 | 3.006 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 54.997 | 1.365 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 159 | 42 | 52.629 | 2.585 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 87 | 38 | 48.900 | 3.271 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 45.622 | 2.957 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 44.611 | 6.992 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 57 | 19 | 42.118 | 2.655 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: strategies.collections }` | `` | 10 | 15 | 37.031 | 4.536 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 56 | 20 | 36.710 | 2.650 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 43 | 43 | 35.679 | 2.574 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 34.703 | 2.111 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: gen }` | `` | 37 | 14 | 33.620 | 3.116 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 32.097 | 2.504 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 30.981 | 4.695 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 34 | 34 | 29.890 | 2.693 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 29.017 | 2.532 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 42 | 14 | 28.812 | 2.470 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 28.427 | 2.622 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 28.154 | 2.899 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 27.817 | 2.553 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: legacy }` | `` | 16 | 16 | 26.027 | 3.845 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 25.936 | 6.421 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.complexity }` | `` | 2 | 4 | 25.291 | 23.692 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 24.704 | 2.336 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 24.639 | 11.850 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: suite }` | `` | 34 | 12 | 24.075 | 3.241 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: event_stream }` | `` | 14 | 14 | 23.968 | 5.967 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 23.901 | 3.958 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: core.assume }` | `` | 33 | 11 | 23.243 | 2.713 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 23.048 | 6.655 |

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
| `incremental_graph.dependency_conversion_ns` | 8,491 | 5,974.715 | 703.653 | 36.571 |
| `incremental_graph.node_capture_ns` | 8,491 | 15,230.076 | 1,793.673 | 48.336 |
| `incremental_graph.stable_query_key_ns` | 8,545 | 9,310.812 | 1,089.621 | 18.128 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,746 | 4,014 | 1.072 | 2 |
| `generic_inference_constraints_per_solve` | 4,963 | 11,424 | 2.302 | 8 |
| `incremental_graph.dependencies_per_node` | 8,491 | 6,030 | 0.710 | 11 |
