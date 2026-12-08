# Archon performance report summary

- Run: `archon.check.cli.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **5,912.912 ms**
- Spans: **51**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_bodies.downstream` | 1 | 1,348.047 | 1,348.047 | 1,348.047 |
| `universe_artifact.section_validation` | 1 | 1,154.389 | 1,154.389 | 1,154.389 |
| `incremental_graph.canonicalization` | 1 | 827.670 | 827.670 | 827.670 |
| `archon.toolchain_load.universe` | 1 | 2,132.733 | 803.651 | 2,132.733 |
| `semantic.update.callable_bodies.initial` | 1 | 679.861 | 679.861 | 679.861 |
| `semantic.update.callable_signatures` | 1 | 418.748 | 418.748 | 418.748 |
| `archon.command` | 1 | 5,912.894 | 143.909 | 5,912.894 |
| `universe_artifact.relocation` | 1 | 119.678 | 119.678 | 119.678 |
| `semantic.update.source_index` | 1 | 80.841 | 80.841 | 80.841 |
| `archon.toolchain_load.universe_digest` | 1 | 60.338 | 60.338 | 60.338 |
| `universe_artifact.container_validation` | 1 | 48.564 | 48.564 | 48.564 |
| `semantic.update.conformances` | 1 | 48.465 | 48.465 | 48.465 |
| `package.check` | 1 | 3,571.859 | 29.592 | 3,571.859 |
| `semantic.update.snapshot_publication` | 1 | 20.461 | 20.461 | 20.461 |
| `semantic.session_init` | 1 | 18.976 | 18.976 | 18.976 |
| `semantic.update.declaration_surfaces` | 1 | 17.712 | 17.712 | 17.712 |
| `package.dependency_admission` | 1 | 14.306 | 14.306 | 14.306 |
| `semantic.update.formal_projection` | 1 | 13.268 | 13.268 | 13.268 |
| `package.executable_finalize` | 1 | 12.355 | 12.355 | 12.355 |
| `package.capture.total` | 1 | 3,527.961 | 10.902 | 3,527.961 |
| `universe_artifact.file_read` | 1 | 6.432 | 6.432 | 6.432 |
| `source_discovery` | 1 | 4.557 | 4.557 | 4.557 |
| `package.query_freeze` | 1 | 4.534 | 4.534 | 4.534 |
| `semantic.update.static_definitions` | 1 | 3.790 | 3.790 | 3.790 |
| `semantic.update.total` | 1 | 2,644.403 | 2.940 | 2,644.403 |
| `package.dependency_fingerprints` | 1 | 2.451 | 2.451 | 2.451 |
| `semantic.update.dependency_graphs` | 1 | 2.201 | 2.201 | 2.201 |
| `semantic.update.declarations` | 1 | 2.044 | 2.044 | 2.044 |
| `archon.toolchain_load.definition` | 1 | 1.946 | 1.946 | 1.946 |
| `archon.project_discovery` | 2 | 1.606 | 1.606 | 1.458 |
| `semantic.update.structural_shards` | 1 | 1.508 | 1.508 | 1.508 |
| `semantic.update.generic_headers` | 1 | 1.501 | 1.501 | 1.501 |
| `semantic.update.diagnostics` | 1 | 1.111 | 1.111 | 1.111 |
| `compilation` | 1 | 2,658.179 | 0.730 | 2,658.179 |
| `package.documentation` | 1 | 0.692 | 0.692 | 0.692 |
| `link` | 1 | 0.691 | 0.691 | 0.691 |
| `semantic.update.module_publication_prep` | 1 | 0.526 | 0.526 | 0.526 |
| `semantic.update.effects` | 1 | 0.506 | 0.506 | 0.506 |
| `archon.dependency_resolution` | 1 | 0.297 | 0.297 | 0.297 |
| `semantic.update.module_initializers` | 1 | 0.267 | 0.267 | 0.267 |
| `semantic.update.inputs` | 1 | 0.240 | 0.240 | 0.240 |
| `semantic.update.module_bindings` | 1 | 0.180 | 0.180 | 0.180 |
| `semantic.update.invalidation` | 1 | 0.108 | 0.108 | 0.108 |
| `archon.root_action` | 1 | 3,571.962 | 0.104 | 3,571.962 |
| `archon.toolchain_load.total` | 1 | 2,195.119 | 0.103 | 2,195.119 |
| `semantic.update.advisory` | 1 | 0.075 | 0.075 | 0.075 |
| `universe_artifact.publication` | 1 | 0.018 | 0.018 | 0.018 |
| `semantic.update.module_bodies` | 1 | 1,350.134 | 0.002 | 1,350.134 |
| `package.incremental_graph` | 1 | 827.670 | 0.001 | 827.670 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **5,912.894 ms**
- Recorder time outside root spans: **0.018 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 692.644 | 34.845 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 281.251 | 2.442 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 80.841 | 2.147 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 13.717 | 1.457 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.037 | 1.054 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.178 | 0.573 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.130 | 0.035 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 1.778 | 0.025 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.187 | 0.019 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.689 | 0.133 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.655 | 0.055 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.335 | 0.055 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.257 | 0.014 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.203 | 0.015 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.183 | 0.015 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.166 | 0.014 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.098 | 0.011 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.090 | 0.013 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.075 | 0.008 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.069 | 0.017 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.067 | 0.012 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.061 | 0.012 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.050 | 0.009 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.044 | 0.005 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.044 | 0.010 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.020 | 0.011 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.009 | 0.006 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 305.995 | 34.845 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 100.284 | 6.601 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 55.240 | 7.685 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 53.981 | 2.167 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 49.437 | 2.442 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 48.455 | 1.949 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 48.014 | 9.353 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 36.722 | 19.972 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 36.128 | 4.844 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 26.363 | 1.683 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 25.583 | 1.016 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 25.201 | 1.863 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 24.396 | 1.926 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 23.880 | 1.888 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 23.185 | 10.742 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 22.077 | 4.339 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 20.770 | 2.147 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 19.573 | 3.420 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 16.708 | 1.703 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 15.159 | 1.971 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 15.063 | 15.063 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 14.842 | 1.958 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 13.536 | 1.457 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 12.826 | 1.919 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 9.080 | 1.835 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 4.891 | 1.661 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.482 | 1.743 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.478 | 1.769 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.376 | 1.692 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 3.002 | 0.573 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.396 | 2.177 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.384 | 1.558 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.885 | 1.840 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 1.869 | 1.827 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.774 | 1.774 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.188 | 1.054 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.845 | 0.762 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.508 | 0.331 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.407 | 0.356 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.385 | 0.030 |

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
| `incremental_graph.dependency_conversion_ns` | 1,011 | 344.424 | 340.677 | 2.589 |
| `incremental_graph.node_capture_ns` | 1,011 | 781.208 | 772.708 | 3.011 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 440.918 | 431.849 | 0.720 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 1.353 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 2.697 | 21 |
| `incremental_graph.dependencies_per_node` | 1,011 | 1,082 | 1.070 | 8 |
