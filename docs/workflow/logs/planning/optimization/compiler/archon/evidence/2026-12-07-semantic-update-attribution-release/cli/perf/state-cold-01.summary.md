# Archon performance report summary

- Run: `archon.check.cli.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **5,975.873 ms**
- Spans: **46**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.module_bodies` | 1 | 1,459.637 | 1,459.637 | 1,459.637 |
| `universe_artifact.section_validation` | 1 | 1,209.246 | 1,209.246 | 1,209.246 |
| `incremental_graph.canonicalization` | 1 | 946.738 | 946.738 | 946.738 |
| `semantic.update.callable_bodies.initial` | 1 | 676.908 | 676.908 | 676.908 |
| `archon.toolchain_load.universe` | 1 | 1,974.770 | 582.752 | 1,974.770 |
| `semantic.update.callable_signatures` | 1 | 459.202 | 459.202 | 459.202 |
| `universe_artifact.relocation` | 1 | 125.582 | 125.582 | 125.582 |
| `archon.command` | 1 | 5,975.850 | 99.356 | 5,975.850 |
| `semantic.update.source_index` | 1 | 84.825 | 84.825 | 84.825 |
| `archon.toolchain_load.universe_digest` | 1 | 55.062 | 55.062 | 55.062 |
| `universe_artifact.container_validation` | 1 | 50.604 | 50.604 | 50.604 |
| `semantic.update.conformances` | 1 | 50.051 | 50.051 | 50.051 |
| `package.check` | 1 | 3,844.986 | 29.720 | 3,844.986 |
| `semantic.update.snapshot_publication` | 1 | 21.315 | 21.315 | 21.315 |
| `semantic.update.declaration_surfaces` | 1 | 18.525 | 18.525 | 18.525 |
| `semantic.session_init` | 1 | 18.414 | 18.414 | 18.414 |
| `package.dependency_admission` | 1 | 14.155 | 14.155 | 14.155 |
| `semantic.update.formal_projection` | 1 | 13.834 | 13.834 | 13.834 |
| `package.executable_finalize` | 1 | 12.767 | 12.767 | 12.767 |
| `package.capture.total` | 1 | 3,801.106 | 11.654 | 3,801.106 |
| `universe_artifact.file_read` | 1 | 6.586 | 6.586 | 6.586 |
| `package.query_freeze` | 1 | 4.391 | 4.391 | 4.391 |
| `source_discovery` | 1 | 4.162 | 4.162 | 4.162 |
| `semantic.update.static_definitions` | 1 | 3.868 | 3.868 | 3.868 |
| `semantic.update.total` | 1 | 2,798.197 | 2.531 | 2,798.197 |
| `package.dependency_fingerprints` | 1 | 2.111 | 2.111 | 2.111 |
| `semantic.update.dependency_graphs` | 1 | 1.902 | 1.902 | 1.902 |
| `semantic.update.declarations` | 1 | 1.876 | 1.876 | 1.876 |
| `semantic.update.structural_shards` | 1 | 1.462 | 1.462 | 1.462 |
| `semantic.update.generic_headers` | 1 | 1.404 | 1.404 | 1.404 |
| `package.documentation` | 1 | 1.239 | 1.239 | 1.239 |
| `archon.project_discovery` | 2 | 0.926 | 0.926 | 0.753 |
| `compilation` | 1 | 2,812.395 | 0.782 | 2,812.395 |
| `link` | 1 | 0.649 | 0.649 | 0.649 |
| `semantic.update.effects` | 1 | 0.451 | 0.451 | 0.451 |
| `archon.dependency_resolution` | 1 | 0.320 | 0.320 | 0.320 |
| `archon.toolchain_load.definition` | 1 | 0.235 | 0.235 | 0.235 |
| `semantic.update.inputs` | 1 | 0.228 | 0.228 | 0.228 |
| `semantic.update.invalidation` | 1 | 0.106 | 0.106 | 0.106 |
| `archon.toolchain_load.total` | 1 | 2,030.165 | 0.097 | 2,030.165 |
| `archon.root_action` | 1 | 3,845.083 | 0.097 | 3,845.083 |
| `semantic.update.advisory` | 1 | 0.069 | 0.069 | 0.069 |
| `package.graph_realization` | 1 | 0.005 | 0.005 | 0.005 |
| `package.incremental_graph` | 1 | 946.739 | 0.002 | 946.739 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **5,975.850 ms**
- Recorder time outside root spans: **0.024 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 717.895 | 34.377 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 308.231 | 2.690 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 88.445 | 2.435 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 13.653 | 1.357 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.788 | 1.289 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.210 | 0.622 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.575 | 0.063 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.028 | 0.026 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.347 | 0.034 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.671 | 0.066 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.487 | 0.133 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.376 | 0.055 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.249 | 0.022 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.222 | 0.013 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.208 | 0.022 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.168 | 0.013 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.111 | 0.015 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.106 | 0.011 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.071 | 0.009 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.071 | 0.011 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.067 | 0.015 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.051 | 0.010 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.048 | 0.006 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.043 | 0.004 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.040 | 0.009 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.022 | 0.012 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.005 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 311.448 | 34.377 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 99.669 | 6.700 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 58.099 | 2.460 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 57.146 | 7.553 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 56.742 | 14.056 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 52.576 | 2.550 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 52.130 | 2.690 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 36.542 | 5.177 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 36.190 | 18.698 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 30.728 | 2.290 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 27.614 | 2.384 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 27.593 | 1.099 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 27.226 | 2.436 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 26.762 | 2.399 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 25.694 | 11.406 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 23.680 | 4.837 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 21.982 | 3.834 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 20.698 | 2.184 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 17.937 | 2.197 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 17.404 | 2.422 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 16.792 | 2.298 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 15.703 | 15.703 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 14.559 | 2.415 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 13.467 | 1.357 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 10.945 | 2.593 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.329 | 1.833 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.914 | 2.102 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.723 | 1.881 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.681 | 1.926 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 3.022 | 0.622 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.952 | 2.735 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.557 | 1.537 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 2.435 | 2.435 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 1.975 | 1.943 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.915 | 1.874 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.501 | 1.289 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.814 | 0.738 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.703 | 0.663 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.580 | 0.348 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.484 | 0.063 |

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
| `incremental_graph.dependency_conversion_ns` | 1,011 | 396.925 | 392.606 | 3.318 |
| `incremental_graph.node_capture_ns` | 1,011 | 896.905 | 887.146 | 4.558 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 504.025 | 493.658 | 3.007 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 1.353 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 2.697 | 21 |
| `incremental_graph.dependencies_per_node` | 1,011 | 1,082 | 1.070 | 8 |
