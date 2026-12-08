# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **14,656.586 ms**
- Spans: **46**
- Query metric rows: **962**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 5,773.823 | 5,773.823 | 5,773.823 |
| `semantic.update.module_bodies` | 1 | 3,815.319 | 3,815.319 | 3,815.319 |
| `universe_artifact.section_validation` | 1 | 1,231.216 | 1,231.216 | 1,231.216 |
| `archon.root_action` | 1 | 12,519.265 | 726.773 | 12,519.265 |
| `archon.toolchain_load.universe` | 1 | 2,028.201 | 608.202 | 2,028.201 |
| `semantic.update.callable_signatures` | 1 | 547.133 | 547.133 | 547.133 |
| `package.dependency_admission` | 1 | 417.862 | 417.862 | 417.862 |
| `semantic.update.callable_bodies.initial` | 1 | 349.244 | 349.244 | 349.244 |
| `semantic.update.conformances` | 1 | 188.473 | 188.473 | 188.473 |
| `semantic.update.source_index` | 1 | 183.136 | 183.136 | 183.136 |
| `universe_artifact.relocation` | 1 | 129.287 | 129.287 | 129.287 |
| `semantic.update.static_definitions` | 1 | 115.914 | 115.914 | 115.914 |
| `package.check` | 1 | 11,792.493 | 85.521 | 11,792.493 |
| `semantic.update.snapshot_publication` | 1 | 59.270 | 59.270 | 59.270 |
| `archon.toolchain_load.universe_digest` | 1 | 57.643 | 57.643 | 57.643 |
| `universe_artifact.container_validation` | 1 | 52.377 | 52.377 | 52.377 |
| `archon.command` | 1 | 14,656.580 | 49.579 | 14,656.580 |
| `package.executable_finalize` | 1 | 37.350 | 37.350 | 37.350 |
| `package.capture.total` | 1 | 11,263.564 | 33.260 | 11,263.564 |
| `semantic.update.declaration_surfaces` | 1 | 31.461 | 31.461 | 31.461 |
| `semantic.session_init` | 1 | 29.874 | 29.874 | 29.874 |
| `package.graph_realization` | 1 | 25.546 | 25.546 | 25.546 |
| `semantic.update.formal_projection` | 1 | 24.847 | 24.847 | 24.847 |
| `package.query_freeze` | 1 | 14.524 | 14.524 | 14.524 |
| `source_discovery` | 1 | 10.696 | 10.696 | 10.696 |
| `semantic.update.total` | 1 | 5,351.404 | 10.399 | 5,351.404 |
| `semantic.update.generic_headers` | 1 | 10.102 | 10.102 | 10.102 |
| `universe_artifact.file_read` | 1 | 7.117 | 7.117 | 7.117 |
| `semantic.update.declarations` | 1 | 5.764 | 5.764 | 5.764 |
| `semantic.update.dependency_graphs` | 1 | 5.043 | 5.043 | 5.043 |
| `package.dependency_fingerprints` | 1 | 4.252 | 4.252 | 4.252 |
| `link` | 1 | 3.356 | 3.356 | 3.356 |
| `compilation` | 1 | 5,395.340 | 3.230 | 5,395.340 |
| `semantic.update.structural_shards` | 1 | 2.540 | 2.540 | 2.540 |
| `semantic.update.effects` | 1 | 2.092 | 2.092 | 2.092 |
| `package.documentation` | 1 | 1.795 | 1.795 | 1.795 |
| `archon.dependency_resolution` | 1 | 0.960 | 0.960 | 0.960 |
| `archon.project_discovery` | 2 | 0.660 | 0.660 | 0.550 |
| `semantic.update.inputs` | 1 | 0.577 | 0.577 | 0.577 |
| `archon.toolchain_load.definition` | 1 | 0.190 | 0.190 | 0.190 |
| `archon.toolchain_load.total` | 1 | 2,086.115 | 0.081 | 2,086.115 |
| `semantic.update.advisory` | 1 | 0.049 | 0.049 | 0.049 |
| `semantic.update.invalidation` | 1 | 0.042 | 0.042 | 0.042 |
| `package.incremental_graph` | 1 | 5,773.824 | 0.001 | 5,773.824 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **14,656.580 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 370 | 2 | 0 | 478 | 180 | 692.091 | 11.972 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 442.212 | 5.372 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 28.429 | 0.580 |
| `linked_name` | 1010 | 0 | 0 | 1010 | 0 | 14.282 | 0.230 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 9.139 | 0.613 |
| `module_behavior_route` | 616 | 0 | 0 | 616 | 0 | 5.902 | 0.043 |
| `callable_signature` | 415 | 0 | 0 | 990 | 310 | 5.428 | 0.204 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.307 | 0.299 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 3.962 | 0.261 |
| `source_formal_attachment` | 338 | 0 | 0 | 338 | 0 | 3.311 | 0.130 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 2.426 | 0.097 |
| `callable_definition` | 475 | 125 | 0 | 350 | 0 | 2.218 | 0.018 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 2.031 | 0.265 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.163 | 0.108 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.145 | 0.023 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 1.006 | 0.015 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 0.914 | 0.017 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.886 | 0.044 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.664 | 0.011 |
| `module_static_bindings` | 160 | 110 | 0 | 50 | 10 | 0.474 | 0.064 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.368 | 0.019 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.360 | 0.016 |
| `source_structure` | 40 | 0 | 0 | 40 | 0 | 0.307 | 0.016 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.286 | 0.016 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.166 | 0.015 |
| `linked_interface` | 1563 | 1523 | 0 | 40 | 0 | 0.149 | 0.014 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.132 | 0.009 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.098 | 0.042 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.040 | 0.024 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.022 | 0.008 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.013 | 0.009 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 101.704 | 7.703 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 52.691 | 2.343 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 45.456 | 6.838 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 32.842 | 5.238 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 30.395 | 2.627 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 30.160 | 3.555 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 28.731 | 3.110 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 28.495 | 6.590 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 25.613 | 4.374 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 25.033 | 11.580 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 23.708 | 7.429 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 23.226 | 2.289 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 18 | 27 | 21.015 | 2.461 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 11 | 11 | 20.800 | 3.501 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 20.537 | 5.372 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 6 | 6 | 20.425 | 5.211 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 12 | 14 | 19.308 | 3.004 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 19.172 | 3.111 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 15 | 20 | 18.902 | 2.358 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 10 | 15 | 18.694 | 6.159 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 18.147 | 11.972 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 17.749 | 2.666 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 17.421 | 2.951 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: foundation }` | `` | 16 | 31 | 15.158 | 1.288 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 14.630 | 2.285 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 6 | 7 | 14.395 | 3.830 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 12 | 21 | 14.282 | 6.141 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: inventory }` | `` | 7 | 13 | 14.177 | 2.476 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 14.174 | 2.545 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 14.040 | 2.854 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 28 | 14 | 13.843 | 3.184 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 10 | 10 | 13.598 | 2.356 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 13.558 | 3.352 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 13.268 | 2.530 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 11 | 14 | 13.204 | 2.084 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: events }` | `` | 9 | 12 | 12.470 | 3.413 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: reporting }` | `` | 3 | 3 | 12.028 | 4.526 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: capability_workflow }` | `` | 7 | 10 | 11.976 | 3.850 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 8 | 9 | 11.460 | 2.638 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 16 | 8 | 11.393 | 2.542 |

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
| `incremental_graph.dependency_conversion_ns` | 3,259 | 2,072.392 | 635.898 | 12.845 |
| `incremental_graph.node_capture_ns` | 3,259 | 5,755.782 | 1,766.119 | 21.531 |
| `incremental_graph.stable_query_key_ns` | 3,265 | 3,688.454 | 1,129.695 | 21.529 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,022 | 1,128 | 1.104 | 2 |
| `generic_inference_constraints_per_solve` | 2,040 | 4,609 | 2.259 | 8 |
| `incremental_graph.dependencies_per_node` | 3,259 | 2,121 | 0.651 | 11 |
