# Archon performance report summary

- Run: `archon.check.ecom.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **34,657.785 ms**
- Spans: **51**
- Query metric rows: **2589**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `package.incremental_graph` | 4 | 14,632.237 | 14,632.237 | 5,861.051 |
| `compilation` | 4 | 14,025.478 | 14,025.478 | 4,904.175 |
| `archon.root_action` | 1 | 32,655.791 | 3,137.026 | 32,655.791 |
| `universe_artifact.section_validation` | 1 | 1,186.636 | 1,186.636 | 1,186.636 |
| `archon.toolchain_load.universe` | 1 | 1,898.692 | 533.587 | 1,898.692 |
| `package.dependency_admission` | 4 | 504.434 | 504.434 | 390.861 |
| `package.capture.total` | 4 | 28,895.516 | 149.603 | 10,852.015 |
| `universe_artifact.relocation` | 1 | 123.259 | 123.259 | 123.259 |
| `package.check` | 1 | 11,361.071 | 91.759 | 11,361.071 |
| `archon.toolchain_load.universe_digest` | 1 | 53.434 | 53.434 | 53.434 |
| `archon.command` | 1 | 34,657.779 | 48.697 | 34,657.779 |
| `universe_artifact.container_validation` | 1 | 48.600 | 48.600 | 48.600 |
| `package.query_freeze` | 4 | 36.594 | 36.594 | 13.861 |
| `source_discovery` | 4 | 32.391 | 32.391 | 15.780 |
| `package.graph_realization` | 1 | 26.436 | 26.436 | 26.436 |
| `package.dependency_fingerprints` | 4 | 12.665 | 12.665 | 4.364 |
| `universe_artifact.file_read` | 1 | 6.609 | 6.609 | 6.609 |
| `package.documentation` | 4 | 6.548 | 6.548 | 2.470 |
| `vm.kernel` | 3 | 0.619 | 0.619 | 0.227 |
| `archon.dependency_resolution` | 1 | 0.613 | 0.613 | 0.613 |
| `archon.project_discovery` | 2 | 0.442 | 0.442 | 0.371 |
| `archon.toolchain_load.total` | 1 | 1,952.235 | 0.079 | 1,952.235 |
| `archon.toolchain_load.definition` | 1 | 0.030 | 0.030 | 0.030 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **34,657.779 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1394 | 17 | 0 | 1869 | 911 | 2,050.744 | 57.500 |
| `callable_declaration_contract` | 4427 | 2826 | 0 | 1734 | 0 | 969.895 | 13.928 |
| `field_signature` | 93 | 0 | 0 | 93 | 0 | 172.177 | 2.703 |
| `effective_witness_route` | 488 | 244 | 0 | 244 | 0 | 34.898 | 0.612 |
| `static_constant` | 125 | 0 | 0 | 125 | 125 | 32.294 | 0.906 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 28.000 | 0.616 |
| `linked_name` | 1829 | 0 | 0 | 1829 | 0 | 21.604 | 0.166 |
| `declaration_surface` | 473 | 0 | 0 | 473 | 17 | 14.342 | 0.961 |
| `callable_signature` | 1019 | 0 | 0 | 2733 | 999 | 12.176 | 0.084 |
| `source_formal_attachment` | 1097 | 0 | 0 | 1097 | 0 | 9.303 | 0.069 |
| `module_behavior_route` | 1000 | 0 | 0 | 1000 | 0 | 8.454 | 0.061 |
| `generic_conformance` | 90 | 0 | 0 | 96 | 0 | 8.179 | 1.139 |
| `callable_definition` | 1516 | 565 | 0 | 951 | 0 | 6.025 | 0.039 |
| `checked_static_body` | 10 | 0 | 0 | 5 | 0 | 4.643 | 4.557 |
| `unlinked_interface` | 137 | 0 | 0 | 137 | 0 | 4.444 | 0.251 |
| `hierarchy_edge` | 408 | 0 | 0 | 408 | 0 | 3.076 | 0.068 |
| `constructor_initialization` | 432 | 0 | 0 | 432 | 0 | 2.060 | 0.018 |
| `declaration_shell` | 1109 | 697 | 0 | 412 | 0 | 2.015 | 0.017 |
| `associated_surface` | 408 | 0 | 0 | 408 | 0 | 1.780 | 0.012 |
| `data_declaration` | 283 | 0 | 0 | 283 | 0 | 1.377 | 0.012 |
| `module_static_bindings` | 548 | 390 | 0 | 158 | 21 | 1.307 | 0.064 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.116 | 0.100 |
| `source_structure` | 137 | 0 | 0 | 137 | 0 | 0.848 | 0.019 |
| `module_static_binding_catalog` | 137 | 0 | 0 | 137 | 0 | 0.602 | 0.024 |
| `enum_declaration` | 78 | 0 | 0 | 78 | 0 | 0.493 | 0.017 |
| `linked_interface` | 3320 | 3183 | 0 | 137 | 0 | 0.490 | 0.012 |
| `parsed_module` | 137 | 0 | 0 | 137 | 0 | 0.455 | 0.008 |
| `public_export` | 54 | 0 | 0 | 54 | 0 | 0.422 | 0.016 |
| `enum_requirements` | 78 | 0 | 0 | 78 | 0 | 0.389 | 0.012 |
| `trait_surface` | 598 | 424 | 0 | 16 | 0 | 0.175 | 0.016 |
| `static_definition` | 5 | 0 | 0 | 5 | 0 | 0.128 | 0.110 |
| `trait_header` | 16 | 0 | 0 | 16 | 0 | 0.068 | 0.009 |
| `conformance_dispatch` | 243 | 243 | 0 | 243 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 137 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 45 | 51 | 206.311 | 31.450 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 40 | 41 | 170.865 | 12.533 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrinker }` | `` | 9 | 8 | 168.619 | 57.500 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 103.906 | 12.729 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 101.000 | 15.986 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.search }` | `` | 17 | 16 | 94.423 | 26.303 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 34 | 34 | 63.878 | 2.315 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 159 | 42 | 57.592 | 2.678 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 57.581 | 4.952 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 54.003 | 2.591 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 70 | 82 | 53.445 | 4.537 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 49.846 | 1.913 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 87 | 38 | 45.989 | 2.632 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 43.351 | 6.679 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 43.050 | 0.966 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 42 | 14 | 41.233 | 13.928 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 38.641 | 2.384 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 57 | 19 | 38.065 | 2.107 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 56 | 20 | 35.800 | 2.986 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 43 | 43 | 34.060 | 2.904 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 33.367 | 1.967 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: strategies.collections }` | `` | 10 | 15 | 32.504 | 4.263 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 29.673 | 4.598 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: gen }` | `` | 37 | 14 | 27.946 | 2.523 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 34 | 34 | 27.636 | 2.542 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: legacy }` | `` | 16 | 16 | 27.418 | 6.406 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 26.971 | 1.835 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 26.823 | 1.990 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 26.318 | 2.849 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 25.377 | 5.861 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 25.188 | 2.030 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: core.assume }` | `` | 33 | 11 | 24.800 | 3.084 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 24.609 | 2.175 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 23.315 | 3.800 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 22.307 | 10.177 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 11 | 11 | 21.806 | 2.276 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 21.775 | 6.856 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 21.722 | 2.186 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: event_stream }` | `` | 14 | 14 | 21.250 | 4.517 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: suite }` | `` | 34 | 12 | 20.233 | 2.410 |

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

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,746 | 4,014 | 1.072 | 2 |
| `generic_inference_constraints_per_solve` | 4,963 | 11,424 | 2.302 | 8 |
