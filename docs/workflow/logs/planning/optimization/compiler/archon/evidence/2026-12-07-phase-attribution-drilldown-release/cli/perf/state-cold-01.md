# Archon performance report summary

- Run: `archon.check.cli.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **6,174.253 ms**
- Spans: **29**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 2,752.528 | 2,752.528 | 2,752.528 |
| `universe_artifact.section_validation` | 1 | 1,332.246 | 1,332.246 | 1,332.246 |
| `incremental_graph.canonicalization` | 1 | 940.887 | 940.887 | 940.887 |
| `archon.toolchain_load.universe` | 1 | 2,133.751 | 606.663 | 2,133.751 |
| `archon.command` | 1 | 6,174.233 | 157.171 | 6,174.233 |
| `universe_artifact.relocation` | 1 | 127.383 | 127.383 | 127.383 |
| `archon.toolchain_load.universe_digest` | 1 | 71.466 | 71.466 | 71.466 |
| `universe_artifact.container_validation` | 1 | 56.717 | 56.717 | 56.717 |
| `package.check` | 1 | 3,808.459 | 39.494 | 3,808.459 |
| `semantic.session_init` | 1 | 20.434 | 20.434 | 20.434 |
| `package.dependency_admission` | 1 | 14.841 | 14.841 | 14.841 |
| `package.capture.total` | 1 | 3,754.124 | 11.844 | 3,754.124 |
| `package.executable_finalize` | 1 | 11.810 | 11.810 | 11.810 |
| `universe_artifact.file_read` | 1 | 10.741 | 10.741 | 10.741 |
| `source_discovery` | 1 | 7.351 | 7.351 | 7.351 |
| `package.query_freeze` | 1 | 4.389 | 4.389 | 4.389 |
| `package.dependency_fingerprints` | 1 | 2.521 | 2.521 | 2.521 |
| `archon.project_discovery` | 2 | 1.734 | 1.734 | 1.587 |
| `archon.dependency_resolution` | 1 | 1.182 | 1.182 | 1.182 |
| `link` | 1 | 0.888 | 0.888 | 0.888 |
| `compilation` | 1 | 2,765.967 | 0.741 | 2,765.967 |
| `package.documentation` | 1 | 0.730 | 0.730 | 0.730 |
| `archon.toolchain_load.definition` | 1 | 0.268 | 0.268 | 0.268 |
| `archon.toolchain_load.total` | 1 | 2,205.593 | 0.108 | 2,205.593 |
| `archon.root_action` | 1 | 3,808.553 | 0.093 | 3,808.553 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 940.887 | 0.001 | 940.887 |

## Recorder coverage

- Root-span union: **6,174.233 ms**
- Recorder time outside root spans: **0.021 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 687.088 | 34.321 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 313.041 | 4.570 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 88.172 | 2.420 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 13.270 | 1.370 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.513 | 1.135 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.468 | 0.791 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.566 | 0.040 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.110 | 0.050 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.397 | 0.019 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.691 | 0.153 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.635 | 0.024 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.335 | 0.047 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.226 | 0.012 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.201 | 0.012 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.178 | 0.012 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.166 | 0.012 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.150 | 0.028 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.101 | 0.013 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.095 | 0.019 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.090 | 0.011 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.056 | 0.011 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.052 | 0.010 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.050 | 0.008 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.049 | 0.006 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.043 | 0.004 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.023 | 0.011 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.007 | 0.004 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 300.716 | 34.321 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 99.334 | 6.210 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 59.804 | 2.451 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 56.179 | 7.888 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 54.821 | 2.579 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 52.096 | 2.564 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 48.776 | 9.361 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 35.272 | 18.394 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 33.419 | 4.764 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 29.894 | 2.371 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 28.918 | 2.338 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 27.730 | 2.539 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 26.258 | 2.496 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 26.221 | 0.997 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 23.939 | 10.991 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 23.144 | 4.516 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 20.743 | 2.420 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 19.841 | 2.871 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 18.253 | 2.271 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 17.218 | 2.517 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 16.295 | 2.452 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 15.204 | 15.204 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 13.037 | 1.982 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 12.976 | 1.370 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 12.155 | 4.570 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.428 | 2.088 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.997 | 2.081 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.948 | 2.068 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.942 | 1.980 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 3.293 | 0.791 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.634 | 1.735 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.409 | 2.144 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.356 | 2.318 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 2.085 | 2.043 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.967 | 1.967 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.281 | 1.135 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.894 | 0.806 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.601 | 0.368 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.451 | 0.032 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.448 | 0.387 |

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

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 1,011 | 394.204 | 389.915 | 2.780 |
| `incremental_graph.node_capture_ns` | 1,011 | 891.320 | 881.622 | 3.613 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 501.087 | 490.780 | 2.327 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 1.353 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 2.697 | 21 |
| `incremental_graph.dependencies_per_node` | 1,011 | 1,082 | 1.070 | 8 |
