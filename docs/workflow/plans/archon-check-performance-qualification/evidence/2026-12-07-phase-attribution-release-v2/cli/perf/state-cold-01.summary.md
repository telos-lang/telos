# Archon performance report summary

- Run: `archon.check.cli.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **6,284.604 ms**
- Spans: **29**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 2,819.219 | 2,819.219 | 2,819.219 |
| `universe_artifact.section_validation` | 1 | 1,474.096 | 1,474.096 | 1,474.096 |
| `incremental_graph.canonicalization` | 1 | 864.042 | 864.042 | 864.042 |
| `archon.toolchain_load.universe` | 1 | 2,320.871 | 648.105 | 2,320.871 |
| `universe_artifact.relocation` | 1 | 140.320 | 140.320 | 140.320 |
| `archon.command` | 1 | 6,284.586 | 109.206 | 6,284.586 |
| `archon.toolchain_load.universe_digest` | 1 | 56.234 | 56.234 | 56.234 |
| `universe_artifact.container_validation` | 1 | 51.321 | 51.321 | 51.321 |
| `package.check` | 1 | 3,796.390 | 35.084 | 3,796.390 |
| `semantic.session_init` | 1 | 22.267 | 22.267 | 22.267 |
| `package.dependency_admission` | 1 | 14.353 | 14.353 | 14.353 |
| `package.executable_finalize` | 1 | 13.089 | 13.089 | 13.089 |
| `package.capture.total` | 1 | 3,746.952 | 11.486 | 3,746.952 |
| `source_discovery` | 1 | 8.084 | 8.084 | 8.084 |
| `universe_artifact.file_read` | 1 | 7.029 | 7.029 | 7.029 |
| `package.query_freeze` | 1 | 4.545 | 4.545 | 4.545 |
| `package.dependency_fingerprints` | 1 | 2.100 | 2.100 | 2.100 |
| `archon.project_discovery` | 2 | 1.005 | 1.005 | 0.906 |
| `compilation` | 1 | 2,833.730 | 0.741 | 2,833.730 |
| `package.documentation` | 1 | 0.700 | 0.700 | 0.700 |
| `link` | 1 | 0.681 | 0.681 | 0.681 |
| `archon.dependency_resolution` | 1 | 0.481 | 0.481 | 0.481 |
| `archon.toolchain_load.definition` | 1 | 0.194 | 0.194 | 0.194 |
| `archon.toolchain_load.total` | 1 | 2,377.410 | 0.111 | 2,377.410 |
| `archon.root_action` | 1 | 3,796.483 | 0.093 | 3,796.483 |
| `package.incremental_graph` | 1 | 864.042 | 0.001 | 864.042 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **6,284.586 ms**
- Recorder time outside root spans: **0.018 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 722.406 | 46.875 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 327.144 | 2.775 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 92.562 | 2.484 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 14.656 | 1.497 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.642 | 1.143 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.256 | 0.652 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.738 | 0.039 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.260 | 0.037 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.374 | 0.031 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.697 | 0.060 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.628 | 0.201 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.337 | 0.047 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.302 | 0.035 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.200 | 0.013 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.197 | 0.084 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.180 | 0.015 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.164 | 0.011 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.096 | 0.011 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.082 | 0.009 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.082 | 0.012 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.052 | 0.008 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.052 | 0.011 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.051 | 0.006 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.049 | 0.011 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.044 | 0.007 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.028 | 0.016 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 322.310 | 46.875 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 98.808 | 6.512 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 63.536 | 2.491 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 58.984 | 8.421 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 57.144 | 2.482 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 55.796 | 2.775 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 52.376 | 10.636 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 40.211 | 21.427 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 34.718 | 5.080 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 30.928 | 2.261 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 29.155 | 2.559 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 29.107 | 2.376 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 28.699 | 2.546 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 27.546 | 1.012 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 23.680 | 11.693 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 23.391 | 4.744 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 21.211 | 2.250 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 19.779 | 2.879 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 19.167 | 2.216 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 17.315 | 2.462 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 16.703 | 2.279 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 15.172 | 15.172 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 14.477 | 1.497 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 14.119 | 2.279 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 10.792 | 2.412 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 6.397 | 2.403 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 4.564 | 2.484 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 4.299 | 2.200 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.682 | 1.855 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 3.081 | 2.771 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 3.059 | 0.652 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 2.461 | 2.414 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.351 | 1.454 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 2.313 | 2.313 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.050 | 2.006 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.386 | 1.143 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.880 | 0.791 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.608 | 0.558 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.584 | 0.367 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.473 | 0.034 |

## Counters

| Counter | Value |
|---|---:|
| `type_normalization_calls` | 165,342 |
| `type_store_intern_requests` | 156,283 |
| `type_store_intern_hits` | 151,541 |
| `flow_fields_visited` | 13,468 |
| `flow_bindings_visited` | 7,683 |
| `type_relation_memo_misses` | 7,336 |
| `type_relation_pairs_evaluated` | 7,336 |
| `type_relation_steps` | 7,336 |
| `conformance_bucket_reads` | 7,244 |
| `flow_fixpoint_entries_visited` | 6,037 |
| `type_relation_subtype_checks` | 4,911 |
| `type_store_intern_misses` | 4,742 |
| `type_substitution_nodes_visited` | 4,701 |
| `canonical_query.immutable_hits` | 3,504 |
| `relation_hit_assumption_hashes` | 3,403 |
| `semantic_db_undo_dependency_entries` | 2,475 |
| `flow_states_joined` | 2,198 |
| `generic_inference_constraints_visited` | 2,026 |
| `generic_inference_solve_calls` | 1,782 |
| `conformance_contributions_examined` | 1,769 |
| `canonical_query.total_rows_examined` | 1,608 |
| `semantic_db_undo_dependency_forward_entries` | 1,608 |
| `semantic_db_undo_product_entries` | 1,608 |
| `semantic_db_undo_query_state_entries` | 1,608 |
| `semantic_db_undo_last_known_good_entries` | 1,589 |
| `generic_inference_constraints_generated` | 1,482 |
| `flow_join_calls` | 1,031 |
| `semantic_db_undo_dependency_reverse_entries` | 867 |
| `type_relation_assignability_checks` | 803 |
| `canonical_query.ready_eligible` | 796 |
| `canonical_query.rejected` | 752 |
| `flow_fixpoint_key_builds` | 722 |
| `generic_inference_sessions` | 603 |
| `canonical_query_rejected_unsupported_query_kind` | 555 |
| `trait_surfaces_examined` | 548 |
| `generic_inference_constraints_requeued` | 544 |
| `flow_widen_bindings_visited` | 541 |
| `generic_conformance_proof_attempts` | 533 |
| `flow_facts_visited` | 242 |
| `flow_loop_probes` | 181 |
| `flow_widen_calls` | 180 |
| `canonical_query_rejected_negative_local_candidate_set` | 178 |
| `type_substitution_summary_hits` | 116 |
| `semantic_db_undo_module_key_entries` | 29 |
| `canonical_query_rejected_final_aggregate_mismatch` | 19 |
| `semantic_reverse_closure_nodes_visited` | 18 |
| `semantic_reverse_closure_seeds` | 18 |
| `type_substitution_summary_computations` | 11 |
| `generic_conformance_proof_queries` | 10 |

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 21 |
| `incremental_graph.dependencies_per_node` | 1,011 | 1,082 | 8 |
| `incremental_graph.dependency_conversion_ns` | 1,011 | 356,636,420 | 2,293,916 |
| `incremental_graph.node_capture_ns` | 1,011 | 810,681,412 | 2,716,833 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 460,513,688 | 2,331,500 |
