# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **14,075.578 ms**
- Spans: **29**
- Query metric rows: **962**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 5,408.972 | 5,408.972 | 5,408.972 |
| `semantic.update.total` | 1 | 5,261.944 | 5,261.944 | 5,261.944 |
| `universe_artifact.section_validation` | 1 | 1,205.112 | 1,205.112 | 1,205.112 |
| `archon.root_action` | 1 | 11,987.948 | 680.032 | 11,987.948 |
| `archon.toolchain_load.universe` | 1 | 1,989.895 | 600.875 | 1,989.895 |
| `package.dependency_admission` | 1 | 395.492 | 395.492 | 395.492 |
| `universe_artifact.relocation` | 1 | 128.247 | 128.247 | 128.247 |
| `package.check` | 1 | 11,307.916 | 77.994 | 11,307.916 |
| `archon.toolchain_load.universe_digest` | 1 | 56.673 | 56.673 | 56.673 |
| `universe_artifact.container_validation` | 1 | 49.140 | 49.140 | 49.140 |
| `archon.command` | 1 | 14,075.570 | 39.546 | 14,075.570 |
| `package.executable_finalize` | 1 | 38.629 | 38.629 | 38.629 |
| `package.capture.total` | 1 | 10,808.313 | 31.857 | 10,808.313 |
| `semantic.session_init` | 1 | 30.150 | 30.150 | 30.150 |
| `package.graph_realization` | 1 | 26.117 | 26.117 | 26.117 |
| `package.query_freeze` | 1 | 14.184 | 14.184 | 14.184 |
| `source_discovery` | 1 | 10.276 | 10.276 | 10.276 |
| `universe_artifact.file_read` | 1 | 6.519 | 6.519 | 6.519 |
| `package.dependency_fingerprints` | 1 | 4.773 | 4.773 | 4.773 |
| `compilation` | 1 | 5,306.661 | 3.085 | 5,306.661 |
| `link` | 1 | 3.003 | 3.003 | 3.003 |
| `package.documentation` | 1 | 1.440 | 1.440 | 1.440 |
| `archon.dependency_resolution` | 1 | 0.725 | 0.725 | 0.725 |
| `archon.project_discovery` | 2 | 0.490 | 0.490 | 0.412 |
| `archon.toolchain_load.definition` | 1 | 0.222 | 0.222 | 0.222 |
| `archon.toolchain_load.total` | 1 | 2,046.861 | 0.071 | 2,046.861 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 5,408.973 | 0.001 | 5,408.973 |

## Recorder coverage

- Root-span union: **14,075.570 ms**
- Recorder time outside root spans: **0.008 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 370 | 2 | 0 | 478 | 180 | 714.829 | 41.813 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 400.426 | 2.851 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 30.448 | 0.549 |
| `linked_name` | 1010 | 0 | 0 | 1010 | 0 | 12.814 | 0.218 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 8.545 | 0.609 |
| `module_behavior_route` | 616 | 0 | 0 | 616 | 0 | 5.808 | 0.068 |
| `callable_signature` | 415 | 0 | 0 | 990 | 310 | 4.957 | 0.032 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.165 | 0.232 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 4.077 | 0.268 |
| `source_formal_attachment` | 338 | 0 | 0 | 338 | 0 | 3.221 | 0.071 |
| `callable_definition` | 475 | 125 | 0 | 350 | 0 | 2.397 | 0.078 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 2.268 | 0.054 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 2.010 | 0.267 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.134 | 0.109 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.114 | 0.014 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 0.969 | 0.053 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 0.945 | 0.017 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.876 | 0.011 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.735 | 0.017 |
| `module_static_bindings` | 160 | 110 | 0 | 50 | 10 | 0.477 | 0.058 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.346 | 0.018 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.324 | 0.015 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.283 | 0.023 |
| `source_structure` | 40 | 0 | 0 | 40 | 0 | 0.276 | 0.020 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.170 | 0.016 |
| `linked_interface` | 1563 | 1523 | 0 | 40 | 0 | 0.130 | 0.006 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.126 | 0.009 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.083 | 0.041 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.022 | 0.010 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.017 | 0.009 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.014 | 0.011 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 100.043 | 8.024 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 54.070 | 2.590 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: capability_workflow }` | `` | 7 | 10 | 50.194 | 41.813 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 43.646 | 6.576 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 30.600 | 4.817 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 28.060 | 7.175 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 27.575 | 3.339 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 25.917 | 2.299 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 25.611 | 2.623 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 25.446 | 4.397 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 23.630 | 11.233 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 23.538 | 2.360 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 22.921 | 7.117 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 6 | 6 | 20.765 | 5.629 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 12 | 14 | 19.765 | 2.911 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 15 | 20 | 19.705 | 2.327 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 11 | 11 | 19.224 | 3.484 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 18 | 27 | 18.927 | 2.371 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 18.406 | 12.547 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 17.289 | 2.397 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 16.609 | 2.851 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: foundation }` | `` | 16 | 31 | 16.346 | 1.689 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 10 | 15 | 16.001 | 3.153 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 15.620 | 2.336 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 15.141 | 2.369 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 14.921 | 2.623 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 6 | 7 | 14.919 | 3.742 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 11 | 14 | 14.394 | 2.488 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 10 | 10 | 13.353 | 2.423 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 13.288 | 2.813 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 13.149 | 2.430 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 12 | 21 | 13.017 | 5.303 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 12.965 | 2.587 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: events }` | `` | 9 | 12 | 12.627 | 3.308 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: inventory }` | `` | 7 | 13 | 12.392 | 2.389 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 12.092 | 2.216 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: reporting }` | `` | 3 | 3 | 11.985 | 4.172 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 4 | 4 | 11.795 | 5.524 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 16 | 8 | 11.235 | 2.594 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 8 | 9 | 10.749 | 2.551 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 110,678 |
| `type_store_intern_hits` | 102,021 |
| `type_normalization_calls` | 27,342 |
| `conformance_contributions_examined` | 16,201 |
| `type_relation_memo_misses` | 15,155 |
| `type_relation_pairs_evaluated` | 15,155 |
| `type_relation_steps` | 15,155 |
| `type_substitution_nodes_visited` | 14,564 |
| `conformance_bucket_reads` | 10,236 |
| `type_relation_subtype_checks` | 10,117 |
| `semantic_db_undo_dependency_entries` | 9,298 |
| `type_store_intern_misses` | 8,657 |
| `canonical_query.total_rows_examined` | 5,768 |
| `semantic_db_undo_dependency_forward_entries` | 5,768 |
| `semantic_db_undo_product_entries` | 5,768 |
| `semantic_db_undo_query_state_entries` | 5,768 |
| `semantic_db_undo_last_known_good_entries` | 5,719 |
| `flow_bindings_visited` | 5,504 |
| `canonical_query.immutable_hits` | 5,007 |
| `semantic_db_undo_dependency_reverse_entries` | 3,530 |
| `generic_inference_constraints_visited` | 3,363 |
| `canonical_query.rejected` | 2,858 |
| `canonical_query.ready_eligible` | 2,795 |
| `canonical_query_rejected_unsupported_query_kind` | 2,452 |
| `generic_inference_constraints_generated` | 2,298 |
| `generic_inference_solve_calls` | 2,040 |
| `flow_fixpoint_entries_visited` | 1,744 |
| `flow_states_joined` | 1,241 |
| `generic_inference_constraints_requeued` | 1,059 |
| `generic_conformance_proof_attempts` | 1,022 |
| `type_substitution_nodes_rebuilt` | 975 |
| `generic_inference_sessions` | 921 |
| `generic_conformance_proof_queries` | 858 |
| `relation_hit_assumption_hashes` | 836 |
| `type_relation_assignability_checks` | 762 |
| `type_substitution_summary_hits` | 755 |
| `flow_join_calls` | 579 |
| `flow_widen_bindings_visited` | 420 |
| `flow_facts_visited` | 410 |
| `flow_fixpoint_key_builds` | 328 |
| `canonical_query_rejected_negative_local_candidate_set` | 326 |
| `type_substitution_summary_computations` | 180 |
| `relation_scoped_cache_hits` | 140 |
| `relation_scoped_cache_misses` | 102 |
| `generic_conformance_derived_proofs` | 100 |
| `trait_surfaces_examined` | 85 |
| `flow_loop_probes` | 82 |
| `flow_widen_calls` | 82 |
| `canonical_query_rejected_final_aggregate_mismatch` | 73 |
| `semantic_db_undo_module_key_entries` | 57 |
| `type_substitution_subtrees_skipped` | 50 |
| `semantic_reverse_closure_nodes_visited` | 30 |
| `semantic_reverse_closure_seeds` | 24 |
| `semantic_reverse_closure_edges_considered` | 13 |
| `canonical_query_rejected_mutable_dependency` | 7 |
| `prior_object_read_count` | 3 |

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,022 | 1,128 | 2 |
| `generic_inference_constraints_per_solve` | 2,040 | 4,609 | 8 |
| `incremental_graph.dependencies_per_node` | 3,259 | 2,121 | 11 |
| `incremental_graph.dependency_conversion_ns` | 3,259 | 2,020,821,930 | 12,077,625 |
| `incremental_graph.node_capture_ns` | 3,259 | 5,392,760,589 | 13,463,875 |
| `incremental_graph.stable_query_key_ns` | 3,265 | 3,377,029,277 | 7,749,834 |
