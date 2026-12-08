# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **13,718.960 ms**
- Spans: **51**
- Query metric rows: **962**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 5,359.010 | 5,359.010 | 5,359.010 |
| `semantic.update.callable_bodies.downstream` | 1 | 3,603.918 | 3,603.918 | 3,603.918 |
| `universe_artifact.section_validation` | 1 | 1,178.962 | 1,178.962 | 1,178.962 |
| `archon.root_action` | 1 | 11,696.905 | 651.393 | 11,696.905 |
| `archon.toolchain_load.universe` | 1 | 1,922.393 | 563.664 | 1,922.393 |
| `semantic.update.callable_signatures` | 1 | 485.370 | 485.370 | 485.370 |
| `package.dependency_admission` | 1 | 392.251 | 392.251 | 392.251 |
| `semantic.update.callable_bodies.initial` | 1 | 332.703 | 332.703 | 332.703 |
| `semantic.update.conformances` | 1 | 183.369 | 183.369 | 183.369 |
| `semantic.update.source_index` | 1 | 180.059 | 180.059 | 180.059 |
| `universe_artifact.relocation` | 1 | 123.777 | 123.777 | 123.777 |
| `semantic.update.static_definitions` | 1 | 111.821 | 111.821 | 111.821 |
| `package.check` | 1 | 11,045.512 | 83.782 | 11,045.512 |
| `archon.toolchain_load.universe_digest` | 1 | 54.771 | 54.771 | 54.771 |
| `semantic.update.snapshot_publication` | 1 | 51.510 | 51.510 | 51.510 |
| `universe_artifact.container_validation` | 1 | 49.118 | 49.118 | 49.118 |
| `archon.command` | 1 | 13,718.953 | 43.167 | 13,718.953 |
| `package.executable_finalize` | 1 | 37.269 | 37.269 | 37.269 |
| `package.capture.total` | 1 | 10,543.591 | 32.071 | 10,543.591 |
| `semantic.session_init` | 1 | 29.096 | 29.096 | 29.096 |
| `semantic.update.declaration_surfaces` | 1 | 28.614 | 28.614 | 28.614 |
| `package.graph_realization` | 1 | 25.887 | 25.887 | 25.887 |
| `semantic.update.formal_projection` | 1 | 23.558 | 23.558 | 23.558 |
| `package.query_freeze` | 1 | 13.576 | 13.576 | 13.576 |
| `source_discovery` | 1 | 10.178 | 10.178 | 10.178 |
| `semantic.update.generic_headers` | 1 | 9.896 | 9.896 | 9.896 |
| `semantic.update.module_initializers` | 1 | 8.440 | 8.440 | 8.440 |
| `semantic.update.total` | 1 | 5,050.392 | 8.422 | 5,050.392 |
| `universe_artifact.file_read` | 1 | 6.868 | 6.868 | 6.868 |
| `semantic.update.declarations` | 1 | 5.391 | 5.391 | 5.391 |
| `semantic.update.dependency_graphs` | 1 | 5.178 | 5.178 | 5.178 |
| `package.dependency_fingerprints` | 1 | 4.435 | 4.435 | 4.435 |
| `semantic.update.diagnostics` | 1 | 3.882 | 3.882 | 3.882 |
| `compilation` | 1 | 5,093.769 | 3.142 | 5,093.769 |
| `link` | 1 | 2.967 | 2.967 | 2.967 |
| `semantic.update.structural_shards` | 1 | 2.847 | 2.847 | 2.847 |
| `semantic.update.module_publication_prep` | 1 | 2.207 | 2.207 | 2.207 |
| `semantic.update.effects` | 1 | 1.838 | 1.838 | 1.838 |
| `package.documentation` | 1 | 1.455 | 1.455 | 1.455 |
| `archon.dependency_resolution` | 1 | 1.196 | 1.196 | 1.196 |
| `semantic.update.module_bindings` | 1 | 0.650 | 0.650 | 0.650 |
| `semantic.update.inputs` | 1 | 0.629 | 0.629 | 0.629 |
| `archon.project_discovery` | 2 | 0.286 | 0.286 | 0.222 |
| `archon.toolchain_load.definition` | 1 | 0.153 | 0.153 | 0.153 |
| `archon.toolchain_load.total` | 1 | 1,977.399 | 0.082 | 1,977.399 |
| `semantic.update.advisory` | 1 | 0.049 | 0.049 | 0.049 |
| `semantic.update.invalidation` | 1 | 0.037 | 0.037 | 0.037 |
| `universe_artifact.publication` | 1 | 0.005 | 0.005 | 0.005 |
| `semantic.update.module_bodies` | 1 | 3,619.101 | 0.004 | 3,619.101 |
| `package.incremental_graph` | 1 | 5,359.011 | 0.001 | 5,359.011 |

## Recorder coverage

- Root-span union: **13,718.953 ms**
- Recorder time outside root spans: **0.007 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 370 | 2 | 0 | 478 | 180 | 667.638 | 12.131 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 391.974 | 2.672 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 29.288 | 0.553 |
| `linked_name` | 1010 | 0 | 0 | 1010 | 0 | 12.772 | 0.218 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 8.241 | 0.578 |
| `module_behavior_route` | 616 | 0 | 0 | 616 | 0 | 5.931 | 0.126 |
| `callable_signature` | 415 | 0 | 0 | 990 | 310 | 5.020 | 0.058 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.246 | 0.270 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 4.004 | 0.260 |
| `source_formal_attachment` | 338 | 0 | 0 | 338 | 0 | 3.113 | 0.025 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 2.337 | 0.056 |
| `callable_definition` | 475 | 125 | 0 | 350 | 0 | 2.239 | 0.032 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 2.140 | 0.316 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.158 | 0.115 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.133 | 0.024 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 0.969 | 0.022 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 0.955 | 0.020 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.817 | 0.011 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.743 | 0.015 |
| `module_static_bindings` | 160 | 110 | 0 | 50 | 10 | 0.471 | 0.062 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.385 | 0.017 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.364 | 0.056 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.364 | 0.021 |
| `source_structure` | 40 | 0 | 0 | 40 | 0 | 0.297 | 0.018 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.171 | 0.015 |
| `linked_interface` | 1563 | 1523 | 0 | 40 | 0 | 0.138 | 0.009 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.132 | 0.010 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.098 | 0.046 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.020 | 0.012 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.019 | 0.006 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.011 | 0.008 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 96.470 | 7.458 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 53.453 | 2.672 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 43.534 | 6.889 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 31.985 | 6.530 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 28.331 | 2.934 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 26.587 | 6.660 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 25.705 | 2.525 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 25.510 | 2.278 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 25.252 | 4.396 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 23.617 | 10.973 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 23.183 | 2.304 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 23.167 | 7.403 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 6 | 6 | 21.312 | 5.379 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 18 | 27 | 20.276 | 2.808 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 12 | 14 | 20.059 | 3.036 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 15 | 20 | 18.609 | 2.116 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 11 | 11 | 17.724 | 2.938 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 17.301 | 12.131 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 15.760 | 2.491 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 15.741 | 2.306 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 15.725 | 2.604 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 15.688 | 2.034 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 10 | 15 | 15.304 | 2.669 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 14.309 | 2.392 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: foundation }` | `` | 16 | 31 | 14.267 | 1.366 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 6 | 7 | 13.948 | 3.558 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 10 | 10 | 13.547 | 2.328 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 13.540 | 2.559 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 12 | 21 | 13.479 | 5.776 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 11 | 14 | 13.210 | 2.046 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 13.042 | 2.482 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: reporting }` | `` | 3 | 3 | 12.930 | 4.667 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 12.765 | 2.381 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: capability_workflow }` | `` | 7 | 10 | 12.458 | 4.585 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: inventory }` | `` | 7 | 13 | 12.089 | 2.424 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 8 | 9 | 11.649 | 2.712 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: events }` | `` | 9 | 12 | 11.400 | 3.029 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 11.061 | 2.296 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: logistics_measure }` | `` | 5 | 6 | 10.554 | 3.219 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 4 | 4 | 10.478 | 4.859 |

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
| `incremental_graph.dependency_conversion_ns` | 3,259 | 1,975.864 | 606.279 | 11.958 |
| `incremental_graph.node_capture_ns` | 3,259 | 5,342.483 | 1,639.301 | 13.092 |
| `incremental_graph.stable_query_key_ns` | 3,265 | 3,372.089 | 1,032.799 | 2.446 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,022 | 1,128 | 1.104 | 2 |
| `generic_inference_constraints_per_solve` | 2,040 | 4,609 | 2.259 | 8 |
| `incremental_graph.dependencies_per_node` | 3,259 | 2,121 | 0.651 | 11 |
