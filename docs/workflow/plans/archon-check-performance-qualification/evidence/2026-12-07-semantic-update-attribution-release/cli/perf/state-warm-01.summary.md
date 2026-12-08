# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **6,130.767 ms**
- Spans: **46**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.module_bodies` | 1 | 1,561.913 | 1,561.913 | 1,561.913 |
| `universe_artifact.section_validation` | 1 | 1,251.328 | 1,251.328 | 1,251.328 |
| `incremental_graph.canonicalization` | 1 | 865.358 | 865.358 | 865.358 |
| `semantic.update.callable_bodies.initial` | 1 | 702.322 | 702.322 | 702.322 |
| `archon.toolchain_load.universe` | 1 | 2,063.936 | 624.778 | 2,063.936 |
| `semantic.update.callable_signatures` | 1 | 521.832 | 521.832 | 521.832 |
| `universe_artifact.relocation` | 1 | 128.631 | 128.631 | 128.631 |
| `semantic.update.source_index` | 1 | 83.654 | 83.654 | 83.654 |
| `archon.toolchain_load.universe_digest` | 1 | 59.613 | 59.613 | 59.613 |
| `universe_artifact.container_validation` | 1 | 51.975 | 51.975 | 51.975 |
| `semantic.update.conformances` | 1 | 50.973 | 50.973 | 50.973 |
| `archon.command` | 1 | 6,130.755 | 49.145 | 6,130.755 |
| `package.check` | 1 | 3,957.180 | 31.415 | 3,957.180 |
| `semantic.update.snapshot_publication` | 1 | 20.695 | 20.695 | 20.695 |
| `semantic.update.declaration_surfaces` | 1 | 19.714 | 19.714 | 19.714 |
| `semantic.session_init` | 1 | 19.279 | 19.279 | 19.279 |
| `package.dependency_admission` | 1 | 14.474 | 14.474 | 14.474 |
| `semantic.update.formal_projection` | 1 | 14.221 | 14.221 | 14.221 |
| `package.executable_finalize` | 1 | 12.283 | 12.283 | 12.283 |
| `package.capture.total` | 1 | 3,911.290 | 11.984 | 3,911.290 |
| `universe_artifact.file_read` | 1 | 7.222 | 7.222 | 7.222 |
| `package.query_freeze` | 1 | 4.708 | 4.708 | 4.708 |
| `source_discovery` | 1 | 4.681 | 4.681 | 4.681 |
| `semantic.update.static_definitions` | 1 | 4.081 | 4.081 | 4.081 |
| `semantic.update.total` | 1 | 2,988.599 | 2.647 | 2,988.599 |
| `package.dependency_fingerprints` | 1 | 2.283 | 2.283 | 2.283 |
| `semantic.update.declarations` | 1 | 1.807 | 1.807 | 1.807 |
| `semantic.update.dependency_graphs` | 1 | 1.671 | 1.671 | 1.671 |
| `semantic.update.generic_headers` | 1 | 1.270 | 1.270 | 1.270 |
| `semantic.update.structural_shards` | 1 | 1.172 | 1.172 | 1.172 |
| `package.documentation` | 1 | 0.744 | 0.744 | 0.744 |
| `compilation` | 1 | 3,002.251 | 0.732 | 3,002.251 |
| `link` | 1 | 0.637 | 0.637 | 0.637 |
| `archon.project_discovery` | 2 | 0.549 | 0.549 | 0.436 |
| `semantic.update.effects` | 1 | 0.404 | 0.404 | 0.404 |
| `archon.dependency_resolution` | 1 | 0.190 | 0.190 | 0.190 |
| `semantic.update.inputs` | 1 | 0.169 | 0.169 | 0.169 |
| `archon.toolchain_load.total` | 1 | 2,123.675 | 0.089 | 2,123.675 |
| `archon.toolchain_load.definition` | 1 | 0.038 | 0.038 | 0.038 |
| `semantic.update.advisory` | 1 | 0.035 | 0.035 | 0.035 |
| `semantic.update.invalidation` | 1 | 0.018 | 0.018 | 0.018 |
| `archon.root_action` | 1 | 3,957.195 | 0.016 | 3,957.195 |
| `package.incremental_graph` | 1 | 865.359 | 0.001 | 865.359 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **6,130.755 ms**
- Recorder time outside root spans: **0.011 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 805.272 | 69.038 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 350.209 | 7.029 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 100.706 | 4.092 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 14.018 | 1.487 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.897 | 1.319 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 3.489 | 0.658 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.216 | 0.632 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.443 | 0.081 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.488 | 0.088 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.690 | 0.034 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.492 | 0.136 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.299 | 0.020 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.257 | 0.014 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.245 | 0.025 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.206 | 0.021 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.153 | 0.009 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.124 | 0.013 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.107 | 0.017 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.102 | 0.015 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.080 | 0.009 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.049 | 0.010 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.048 | 0.005 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.047 | 0.008 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.045 | 0.005 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.044 | 0.005 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.019 | 0.011 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.005 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 315.837 | 34.124 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 195.480 | 69.038 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 65.816 | 7.029 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 62.912 | 2.745 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 58.040 | 7.877 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 57.059 | 2.649 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 50.134 | 9.772 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 36.161 | 18.544 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 34.698 | 4.915 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 33.260 | 2.990 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 32.999 | 3.962 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 29.399 | 2.744 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 28.560 | 1.964 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 27.869 | 2.518 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 22.762 | 5.216 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 22.449 | 10.395 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 22.262 | 2.425 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 22.193 | 4.354 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 21.719 | 2.329 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 19.287 | 2.822 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 18.213 | 2.783 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 16.975 | 16.975 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 16.304 | 2.495 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 13.818 | 1.487 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 11.257 | 2.597 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 8.228 | 4.092 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 4.771 | 2.491 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 4.722 | 2.619 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.788 | 2.026 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 3.037 | 0.632 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.862 | 2.826 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.825 | 2.607 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.633 | 1.736 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 2.515 | 2.466 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.955 | 1.955 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.500 | 1.319 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.987 | 0.818 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 18 | 18 | 0.910 | 0.658 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.635 | 0.380 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.477 | 0.034 |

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
| `incremental_graph.dependency_conversion_ns` | 1,011 | 356.272 | 352.395 | 2.279 |
| `incremental_graph.node_capture_ns` | 1,011 | 814.548 | 805.686 | 2.891 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 462.832 | 453.312 | 2.784 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 1.353 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 2.697 | 21 |
| `incremental_graph.dependencies_per_node` | 1,011 | 1,082 | 1.070 | 8 |
