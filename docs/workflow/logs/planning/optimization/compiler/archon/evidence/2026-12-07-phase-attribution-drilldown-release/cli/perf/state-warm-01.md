# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **5,525.136 ms**
- Spans: **29**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 2,439.271 | 2,439.271 | 2,439.271 |
| `universe_artifact.section_validation` | 1 | 1,226.329 | 1,226.329 | 1,226.329 |
| `incremental_graph.canonicalization` | 1 | 830.935 | 830.935 | 830.935 |
| `archon.toolchain_load.universe` | 1 | 2,014.059 | 592.473 | 2,014.059 |
| `universe_artifact.relocation` | 1 | 133.138 | 133.138 | 133.138 |
| `archon.toolchain_load.universe_digest` | 1 | 86.605 | 86.605 | 86.605 |
| `archon.command` | 1 | 5,525.129 | 53.807 | 5,525.129 |
| `universe_artifact.container_validation` | 1 | 53.571 | 53.571 | 53.571 |
| `package.check` | 1 | 3,369.764 | 30.986 | 3,369.764 |
| `semantic.session_init` | 1 | 19.084 | 19.084 | 19.084 |
| `package.dependency_admission` | 1 | 14.031 | 14.031 | 14.031 |
| `package.executable_finalize` | 1 | 12.167 | 12.167 | 12.167 |
| `package.capture.total` | 1 | 3,324.745 | 10.533 | 3,324.745 |
| `universe_artifact.file_read` | 1 | 8.548 | 8.548 | 8.548 |
| `package.query_freeze` | 1 | 4.436 | 4.436 | 4.436 |
| `source_discovery` | 1 | 4.089 | 4.089 | 4.089 |
| `package.dependency_fingerprints` | 1 | 2.098 | 2.098 | 2.098 |
| `compilation` | 1 | 2,452.860 | 0.738 | 2,452.860 |
| `package.documentation` | 1 | 0.709 | 0.709 | 0.709 |
| `link` | 1 | 0.683 | 0.683 | 0.683 |
| `archon.dependency_resolution` | 1 | 0.336 | 0.336 | 0.336 |
| `archon.project_discovery` | 2 | 0.294 | 0.294 | 0.225 |
| `archon.toolchain_load.definition` | 1 | 0.195 | 0.195 | 0.195 |
| `archon.toolchain_load.total` | 1 | 2,100.912 | 0.054 | 2,100.912 |
| `archon.root_action` | 1 | 3,369.779 | 0.015 | 3,369.779 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `package.incremental_graph` | 1 | 830.936 | 0.001 | 830.936 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **5,525.129 ms**
- Recorder time outside root spans: **0.007 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 626.097 | 31.265 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 285.189 | 2.679 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 80.635 | 2.218 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 12.953 | 1.308 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.040 | 1.059 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.217 | 0.599 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.146 | 0.037 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 1.765 | 0.021 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.274 | 0.017 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.579 | 0.020 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.520 | 0.155 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.305 | 0.020 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.259 | 0.016 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.230 | 0.016 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.185 | 0.012 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.174 | 0.013 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.138 | 0.060 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.121 | 0.014 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.108 | 0.014 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.070 | 0.009 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.051 | 0.010 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.049 | 0.007 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.045 | 0.005 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.044 | 0.009 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.042 | 0.005 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.018 | 0.010 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.008 | 0.005 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 273.466 | 31.265 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 91.529 | 5.786 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 54.048 | 2.092 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 51.737 | 7.028 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 49.217 | 2.679 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 48.678 | 1.976 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 44.615 | 8.492 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 32.001 | 16.898 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 30.998 | 4.390 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 26.952 | 2.329 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 26.594 | 1.741 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 26.147 | 2.545 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 23.987 | 1.899 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 23.442 | 0.921 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 21.598 | 10.780 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 20.948 | 4.306 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 19.082 | 1.776 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 17.696 | 2.743 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 16.831 | 1.709 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 15.350 | 1.976 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 14.843 | 1.943 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 13.493 | 13.493 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 12.885 | 1.879 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 12.784 | 1.308 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 9.089 | 1.838 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.629 | 2.218 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.802 | 2.050 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.486 | 1.778 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.407 | 1.714 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 3.046 | 0.599 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.336 | 2.154 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.237 | 1.389 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 1.883 | 1.849 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.880 | 1.841 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.804 | 1.804 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.195 | 1.059 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.889 | 0.822 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.505 | 0.323 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.447 | 0.405 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.378 | 0.029 |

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
| `incremental_graph.dependency_conversion_ns` | 1,011 | 342.625 | 338.897 | 2.200 |
| `incremental_graph.node_capture_ns` | 1,011 | 783.085 | 774.564 | 2.638 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 444.686 | 435.540 | 1.015 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 1.353 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 2.697 | 21 |
| `incremental_graph.dependencies_per_node` | 1,011 | 1,082 | 1.070 | 8 |
