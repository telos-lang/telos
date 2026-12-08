# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **14,240.781 ms**
- Spans: **24**
- Query metric rows: **962**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `package.incremental_graph` | 1 | 6,035.409 | 6,035.409 | 6,035.409 |
| `compilation` | 1 | 4,860.119 | 4,860.119 | 4,860.119 |
| `universe_artifact.section_validation` | 1 | 1,195.943 | 1,195.943 | 1,195.943 |
| `archon.root_action` | 1 | 12,200.614 | 691.165 | 12,200.614 |
| `archon.toolchain_load.universe` | 1 | 1,929.200 | 552.768 | 1,929.200 |
| `package.dependency_admission` | 1 | 408.090 | 408.090 | 408.090 |
| `universe_artifact.relocation` | 1 | 123.342 | 123.342 | 123.342 |
| `package.check` | 1 | 11,509.448 | 85.543 | 11,509.448 |
| `package.capture.total` | 1 | 10,989.540 | 63.187 | 10,989.540 |
| `archon.toolchain_load.universe_digest` | 1 | 59.487 | 59.487 | 59.487 |
| `universe_artifact.container_validation` | 1 | 50.219 | 50.219 | 50.219 |
| `archon.command` | 1 | 14,240.774 | 49.961 | 14,240.774 |
| `package.graph_realization` | 1 | 26.276 | 26.276 | 26.276 |
| `package.query_freeze` | 1 | 13.906 | 13.906 | 13.906 |
| `source_discovery` | 1 | 10.907 | 10.907 | 10.907 |
| `universe_artifact.file_read` | 1 | 6.927 | 6.927 | 6.927 |
| `package.dependency_fingerprints` | 1 | 4.574 | 4.574 | 4.574 |
| `package.documentation` | 1 | 1.437 | 1.437 | 1.437 |
| `archon.dependency_resolution` | 1 | 0.778 | 0.778 | 0.778 |
| `archon.project_discovery` | 2 | 0.500 | 0.500 | 0.423 |
| `archon.toolchain_load.definition` | 1 | 0.161 | 0.161 | 0.161 |
| `archon.toolchain_load.total` | 1 | 1,988.922 | 0.074 | 1,988.922 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **14,240.774 ms**
- Recorder time outside root spans: **0.007 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 370 | 2 | 0 | 478 | 180 | 635.762 | 12.761 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 374.302 | 2.577 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 27.778 | 0.537 |
| `linked_name` | 1010 | 0 | 0 | 1010 | 0 | 12.164 | 0.183 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 7.754 | 0.573 |
| `module_behavior_route` | 616 | 0 | 0 | 616 | 0 | 5.489 | 0.052 |
| `callable_signature` | 415 | 0 | 0 | 990 | 310 | 4.635 | 0.042 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 4.221 | 0.268 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.166 | 0.234 |
| `source_formal_attachment` | 338 | 0 | 0 | 338 | 0 | 2.782 | 0.057 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 2.170 | 0.289 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 2.126 | 0.044 |
| `callable_definition` | 475 | 125 | 0 | 350 | 0 | 2.100 | 0.028 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.199 | 0.101 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.148 | 0.022 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 0.958 | 0.019 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.865 | 0.033 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 0.858 | 0.013 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.658 | 0.010 |
| `module_static_bindings` | 160 | 110 | 0 | 50 | 10 | 0.486 | 0.063 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.327 | 0.015 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.318 | 0.014 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.277 | 0.017 |
| `source_structure` | 40 | 0 | 0 | 40 | 0 | 0.228 | 0.018 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.164 | 0.015 |
| `linked_interface` | 1563 | 1523 | 0 | 40 | 0 | 0.133 | 0.009 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.124 | 0.008 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.090 | 0.042 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.019 | 0.007 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.017 | 0.009 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.011 | 0.008 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 53 | 68 | 92.572 | 7.456 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 50.049 | 2.362 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 11 | 11 | 42.080 | 6.552 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 9 | 9 | 29.923 | 4.536 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 23 | 29 | 26.401 | 3.082 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 24.935 | 5.992 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 24.779 | 1.985 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 12 | 15 | 24.640 | 4.259 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 23.855 | 2.105 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 8 | 8 | 22.782 | 10.436 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 17 | 19 | 22.754 | 2.339 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 10 | 13 | 22.746 | 6.728 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 6 | 6 | 19.605 | 5.078 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 18 | 27 | 18.186 | 2.276 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 15 | 20 | 18.114 | 2.019 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 18.050 | 12.761 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 12 | 14 | 17.953 | 2.718 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 11 | 11 | 17.096 | 2.834 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 16.098 | 2.442 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 15.546 | 2.027 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 10 | 15 | 14.844 | 2.738 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 14.176 | 2.127 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 13.947 | 1.994 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: foundation }` | `` | 16 | 31 | 13.864 | 1.440 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 13.746 | 2.089 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 6 | 7 | 13.554 | 3.516 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 10 | 10 | 12.945 | 2.390 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 12.915 | 2.504 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 11 | 14 | 12.756 | 2.012 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 12 | 21 | 12.752 | 5.406 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 12.278 | 2.132 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 12.249 | 2.296 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: reporting }` | `` | 3 | 3 | 11.595 | 4.292 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: inventory }` | `` | 7 | 13 | 11.484 | 2.094 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: capability_workflow }` | `` | 7 | 10 | 11.444 | 3.829 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: events }` | `` | 9 | 12 | 11.027 | 2.820 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 10.938 | 2.198 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 8 | 9 | 10.465 | 2.630 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 4 | 4 | 10.447 | 4.924 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: logistics_measure }` | `` | 5 | 6 | 10.233 | 3.062 |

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

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,022 | 1,128 | 1.104 | 2 |
| `generic_inference_constraints_per_solve` | 2,040 | 4,609 | 2.259 | 8 |
