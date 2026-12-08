# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **6,173.140 ms**
- Spans: **29**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 2,660.448 | 2,660.448 | 2,660.448 |
| `universe_artifact.section_validation` | 1 | 1,373.985 | 1,373.985 | 1,373.985 |
| `incremental_graph.canonicalization` | 1 | 1,123.075 | 1,123.075 | 1,123.075 |
| `archon.toolchain_load.universe` | 1 | 2,175.363 | 609.810 | 2,175.363 |
| `universe_artifact.relocation` | 1 | 133.786 | 133.786 | 133.786 |
| `archon.command` | 1 | 6,173.135 | 57.302 | 6,173.135 |
| `archon.toolchain_load.universe_digest` | 1 | 55.337 | 55.337 | 55.337 |
| `universe_artifact.container_validation` | 1 | 50.009 | 50.009 | 50.009 |
| `package.check` | 1 | 3,884.323 | 32.777 | 3,884.323 |
| `semantic.session_init` | 1 | 19.443 | 19.443 | 19.443 |
| `package.dependency_admission` | 1 | 13.683 | 13.683 | 13.683 |
| `package.executable_finalize` | 1 | 11.903 | 11.903 | 11.903 |
| `package.capture.total` | 1 | 3,837.862 | 9.883 | 3,837.862 |
| `universe_artifact.file_read` | 1 | 7.773 | 7.773 | 7.773 |
| `package.query_freeze` | 1 | 4.479 | 4.479 | 4.479 |
| `source_discovery` | 1 | 4.180 | 4.180 | 4.180 |
| `package.dependency_fingerprints` | 1 | 2.190 | 2.190 | 2.190 |
| `package.documentation` | 1 | 0.844 | 0.844 | 0.844 |
| `compilation` | 1 | 2,673.767 | 0.725 | 2,673.767 |
| `link` | 1 | 0.692 | 0.692 | 0.692 |
| `archon.project_discovery` | 2 | 0.310 | 0.310 | 0.241 |
| `archon.dependency_resolution` | 1 | 0.255 | 0.255 | 0.255 |
| `archon.toolchain_load.definition` | 1 | 0.148 | 0.148 | 0.148 |
| `archon.toolchain_load.total` | 1 | 2,230.927 | 0.078 | 2,230.927 |
| `archon.root_action` | 1 | 3,884.341 | 0.017 | 3,884.341 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 1,123.076 | 0.001 | 1,123.076 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **6,173.135 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 675.009 | 33.652 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 308.878 | 2.612 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 86.517 | 2.206 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 13.536 | 1.376 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.470 | 1.303 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.123 | 0.579 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.401 | 0.034 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.046 | 0.066 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.335 | 0.022 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.656 | 0.074 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.510 | 0.136 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.311 | 0.024 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.257 | 0.012 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.215 | 0.013 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.179 | 0.013 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.169 | 0.010 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.132 | 0.019 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.104 | 0.015 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.096 | 0.011 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.072 | 0.009 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.056 | 0.010 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.047 | 0.007 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.047 | 0.006 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.044 | 0.008 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.043 | 0.004 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.022 | 0.012 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 299.870 | 33.652 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 95.536 | 6.604 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 59.545 | 2.346 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 54.599 | 7.254 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 53.180 | 2.407 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 53.016 | 2.612 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 49.433 | 9.581 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 33.755 | 18.038 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 31.753 | 4.541 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 29.903 | 2.206 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 26.971 | 2.275 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 26.886 | 2.494 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 26.623 | 2.113 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 25.245 | 1.046 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 23.772 | 11.845 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 22.860 | 4.691 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 20.176 | 2.037 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 18.827 | 2.892 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 18.162 | 2.066 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 17.531 | 2.524 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 16.613 | 2.380 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 14.494 | 14.494 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 13.879 | 2.182 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 13.357 | 1.376 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 9.992 | 2.136 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.213 | 1.785 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.971 | 2.202 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.712 | 1.910 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.561 | 1.805 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 2.942 | 0.579 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.569 | 1.639 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.346 | 2.314 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.297 | 2.075 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 2.041 | 2.001 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.820 | 1.820 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.482 | 1.303 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.832 | 0.742 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.546 | 0.316 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.432 | 0.387 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.422 | 0.029 |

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
| `incremental_graph.dependency_conversion_ns` | 1,011 | 470,061,504 | 2,512,417 |
| `incremental_graph.node_capture_ns` | 1,011 | 1,058,743,114 | 3,007,000 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 594,505,390 | 948,958 |
