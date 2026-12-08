# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **14,446.602 ms**
- Spans: **29**
- Query metric rows: **962**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 6,176.269 | 6,176.269 | 6,176.269 |
| `semantic.update.total` | 1 | 4,879.650 | 4,879.650 | 4,879.650 |
| `universe_artifact.section_validation` | 1 | 1,199.646 | 1,199.646 | 1,199.646 |
| `archon.root_action` | 1 | 12,380.543 | 668.054 | 12,380.543 |
| `archon.toolchain_load.universe` | 1 | 1,953.991 | 571.423 | 1,953.991 |
| `package.dependency_admission` | 1 | 410.864 | 410.864 | 410.864 |
| `universe_artifact.relocation` | 1 | 125.701 | 125.701 | 125.701 |
| `package.check` | 1 | 11,712.489 | 85.486 | 11,712.489 |
| `archon.toolchain_load.universe_digest` | 1 | 57.726 | 57.726 | 57.726 |
| `archon.command` | 1 | 14,446.593 | 52.433 | 14,446.593 |
| `universe_artifact.container_validation` | 1 | 50.313 | 50.313 | 50.313 |
| `package.executable_finalize` | 1 | 36.537 | 36.537 | 36.537 |
| `package.capture.total` | 1 | 11,190.555 | 32.979 | 11,190.555 |
| `semantic.session_init` | 1 | 29.056 | 29.056 | 29.056 |
| `package.graph_realization` | 1 | 25.583 | 25.583 | 25.583 |
| `package.query_freeze` | 1 | 13.488 | 13.488 | 13.488 |
| `source_discovery` | 1 | 11.081 | 11.081 | 11.081 |
| `universe_artifact.file_read` | 1 | 6.907 | 6.907 | 6.907 |
| `package.dependency_fingerprints` | 1 | 4.250 | 4.250 | 4.250 |
| `link` | 1 | 2.910 | 2.910 | 2.910 |
| `compilation` | 1 | 4,921.970 | 2.873 | 4,921.970 |
| `package.documentation` | 1 | 1.459 | 1.459 | 1.459 |
| `archon.dependency_resolution` | 1 | 1.049 | 1.049 | 1.049 |
| `archon.project_discovery` | 2 | 0.595 | 0.595 | 0.515 |
| `archon.toolchain_load.definition` | 1 | 0.189 | 0.189 | 0.189 |
| `archon.toolchain_load.total` | 1 | 2,011.974 | 0.068 | 2,011.974 |
| `package.incremental_graph` | 1 | 6,176.272 | 0.002 | 6,176.272 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **14,446.593 ms**
- Recorder time outside root spans: **0.009 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 370 | 2 | 0 | 478 | 180 | 659.960 | 12.800 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 378.662 | 2.624 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 28.394 | 0.519 |
| `linked_name` | 1010 | 0 | 0 | 1010 | 0 | 13.002 | 0.527 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 8.303 | 0.686 |
| `module_behavior_route` | 616 | 0 | 0 | 616 | 0 | 5.687 | 0.031 |
| `callable_signature` | 415 | 0 | 0 | 990 | 310 | 4.617 | 0.028 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.241 | 0.235 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 4.170 | 0.284 |
| `source_formal_attachment` | 338 | 0 | 0 | 338 | 0 | 3.037 | 0.069 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 2.271 | 0.323 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 2.235 | 0.050 |
| `callable_definition` | 475 | 125 | 0 | 350 | 0 | 2.224 | 0.042 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.150 | 0.020 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.119 | 0.111 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.943 | 0.020 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 0.923 | 0.014 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 0.854 | 0.023 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.667 | 0.011 |
| `module_static_bindings` | 160 | 110 | 0 | 50 | 10 | 0.509 | 0.053 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.382 | 0.017 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.352 | 0.017 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.306 | 0.039 |
| `source_structure` | 40 | 0 | 0 | 40 | 0 | 0.286 | 0.016 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.179 | 0.019 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.151 | 0.013 |
| `linked_interface` | 1563 | 1523 | 0 | 40 | 0 | 0.138 | 0.010 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.091 | 0.047 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.027 | 0.016 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.023 | 0.009 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.014 | 0.010 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 96.743 | 8.262 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 49.408 | 2.040 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 44.046 | 6.805 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 29.535 | 4.593 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 26.832 | 6.350 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 26.800 | 2.948 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 25.064 | 2.014 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 24.413 | 4.204 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 24.273 | 2.150 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 24.219 | 11.367 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 23.955 | 7.268 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 23.338 | 2.333 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 6 | 6 | 20.122 | 5.244 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 18 | 27 | 19.708 | 2.483 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 15 | 20 | 18.629 | 2.202 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 12 | 14 | 18.540 | 2.715 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 18.443 | 12.800 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 11 | 11 | 18.158 | 2.981 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 15.753 | 2.394 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 15.686 | 2.048 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 10 | 15 | 14.809 | 2.789 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 14.373 | 2.183 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: foundation }` | `` | 16 | 31 | 14.264 | 1.393 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 14.162 | 2.029 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 14.096 | 2.219 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 6 | 7 | 13.526 | 3.338 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 10 | 10 | 13.500 | 2.389 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 11 | 14 | 13.170 | 2.055 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 12 | 21 | 12.959 | 5.504 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 12.847 | 2.482 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: events }` | `` | 9 | 12 | 12.491 | 3.584 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: inventory }` | `` | 7 | 13 | 12.440 | 2.423 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 12.402 | 2.154 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 12.156 | 2.624 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 12.031 | 2.093 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: capability_workflow }` | `` | 7 | 10 | 11.781 | 3.979 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: reporting }` | `` | 3 | 3 | 11.661 | 4.326 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: logistics_measure }` | `` | 5 | 6 | 11.196 | 3.642 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 8 | 9 | 10.889 | 2.676 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 4 | 4 | 10.404 | 4.935 |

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

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 3,259 | 2,310.650 | 709.006 | 13.069 |
| `incremental_graph.node_capture_ns` | 3,259 | 6,158.948 | 1,889.828 | 14.583 |
| `incremental_graph.stable_query_key_ns` | 3,265 | 3,854.279 | 1,180.483 | 12.417 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,022 | 1,128 | 1.104 | 2 |
| `generic_inference_constraints_per_solve` | 2,040 | 4,609 | 2.259 | 8 |
| `incremental_graph.dependencies_per_node` | 3,259 | 2,121 | 0.651 | 11 |
