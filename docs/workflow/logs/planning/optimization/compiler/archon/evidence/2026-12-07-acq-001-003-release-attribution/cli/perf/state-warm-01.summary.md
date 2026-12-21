# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`
- Recorder elapsed: **4,172.254 ms**
- Spans: **48**
- Query metric rows: **308**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_bodies.initial` | 1 | 1,404.653 | 1,404.653 | 1,404.653 |
| `universe_artifact.section_validation` | 1 | 1,236.764 | 1,236.764 | 1,236.764 |
| `archon.toolchain_load.universe` | 1 | 1,995.927 | 575.584 | 1,995.927 |
| `semantic.update.callable_signatures` | 1 | 472.619 | 472.619 | 472.619 |
| `universe_artifact.relocation` | 1 | 126.463 | 126.463 | 126.463 |
| `archon.toolchain_load.universe_digest` | 1 | 53.557 | 53.557 | 53.557 |
| `universe_artifact.container_validation` | 1 | 50.548 | 50.548 | 50.548 |
| `semantic.update.conformances` | 1 | 49.584 | 49.584 | 49.584 |
| `archon.command` | 1 | 4,172.248 | 41.350 | 4,172.248 |
| `package.capture.total` | 1 | 2,063.619 | 32.822 | 2,063.619 |
| `semantic.session_init` | 1 | 19.632 | 19.632 | 19.632 |
| `semantic.update.declaration_surfaces` | 1 | 19.498 | 19.498 | 19.498 |
| `semantic.update.snapshot_publication` | 1 | 18.514 | 18.514 | 18.514 |
| `package.dependency_admission` | 1 | 14.669 | 14.669 | 14.669 |
| `package.executable_finalize` | 1 | 12.666 | 12.666 | 12.666 |
| `universe_artifact.file_read` | 1 | 6.564 | 6.564 | 6.564 |
| `semantic.update.callable_bodies.downstream` | 1 | 6.501 | 6.501 | 6.501 |
| `source_discovery` | 1 | 4.596 | 4.596 | 4.596 |
| `package.query_freeze` | 1 | 4.087 | 4.087 | 4.087 |
| `semantic.update.static_definitions` | 1 | 3.613 | 3.613 | 3.613 |
| `semantic.update.total` | 1 | 1,986.423 | 2.764 | 1,986.423 |
| `package.check` | 1 | 2,080.885 | 2.596 | 2,080.885 |
| `package.dependency_fingerprints` | 1 | 2.011 | 2.011 | 2.011 |
| `semantic.update.declarations` | 1 | 1.810 | 1.810 | 1.810 |
| `semantic.update.dependency_graphs` | 1 | 1.631 | 1.631 | 1.631 |
| `semantic.update.generic_headers` | 1 | 1.286 | 1.286 | 1.286 |
| `semantic.update.structural_shards` | 1 | 1.174 | 1.174 | 1.174 |
| `semantic.update.diagnostics` | 1 | 0.957 | 0.957 | 0.957 |
| `compilation` | 1 | 2,000.470 | 0.744 | 2,000.470 |
| `link` | 1 | 0.637 | 0.637 | 0.637 |
| `semantic.update.module_publication_prep` | 1 | 0.502 | 0.502 | 0.502 |
| `semantic.update.effects` | 1 | 0.404 | 0.404 | 0.404 |
| `semantic.update.module_initializers` | 1 | 0.312 | 0.312 | 0.312 |
| `archon.project_discovery` | 2 | 0.256 | 0.256 | 0.192 |
| `semantic.update.source_index` | 1 | 0.217 | 0.217 | 0.217 |
| `semantic.update.inputs` | 1 | 0.157 | 0.157 | 0.157 |
| `archon.dependency_resolution` | 1 | 0.134 | 0.134 | 0.134 |
| `semantic.update.formal_projection` | 1 | 0.120 | 0.120 | 0.120 |
| `archon.toolchain_load.total` | 1 | 2,049.606 | 0.091 | 2,049.606 |
| `semantic.update.module_bindings` | 1 | 0.074 | 0.074 | 0.074 |
| `archon.toolchain_load.definition` | 1 | 0.031 | 0.031 | 0.031 |
| `semantic.update.advisory` | 1 | 0.020 | 0.020 | 0.020 |
| `archon.root_action` | 1 | 2,080.901 | 0.016 | 2,080.901 |
| `semantic.update.invalidation` | 1 | 0.014 | 0.014 | 0.014 |
| `universe_artifact.publication` | 1 | 0.003 | 0.003 | 0.003 |
| `semantic.update.module_bodies` | 1 | 8.346 | 0.001 | 8.346 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **4,172.248 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 253 | 0 | 0 | 255 | 103 | 645.960 | 34.225 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 317.630 | 2.678 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 89.456 | 2.173 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 14.210 | 1.528 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.500 | 1.118 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.122 | 0.564 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.379 | 0.033 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.065 | 0.021 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.634 | 0.026 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.482 | 0.131 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.303 | 0.025 |
| `callable_definition` | 46 | 1 | 0 | 45 | 0 | 0.268 | 0.025 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.219 | 0.021 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.170 | 0.014 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.150 | 0.010 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.102 | 0.012 |
| `module_static_bindings` | 85 | 68 | 0 | 17 | 0 | 0.085 | 0.013 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.074 | 0.010 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.053 | 0.010 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.048 | 0.005 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.045 | 0.005 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.043 | 0.004 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.041 | 0.007 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.030 | 0.015 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.005 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 69 | 68 | 230.220 | 34.225 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 11 | 11 | 87.037 | 18.963 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 16 | 16 | 78.484 | 9.790 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 37 | 34 | 73.718 | 6.379 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 61.154 | 2.546 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 53.849 | 2.489 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 53.444 | 2.565 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 3 | 3 | 45.329 | 16.630 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 15 | 13 | 37.898 | 8.081 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 31 | 31 | 30.640 | 4.815 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 29.475 | 2.132 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 28.899 | 2.552 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 28.392 | 2.463 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 27.145 | 2.342 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 21.542 | 2.173 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 19.111 | 2.050 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 17.173 | 2.354 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 13 | 19 | 16.803 | 10.297 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 13 | 13 | 16.692 | 3.034 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 16.663 | 2.670 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 16.128 | 2.678 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 14.023 | 1.528 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 35 | 35 | 13.738 | 0.872 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 8 | 7 | 13.050 | 4.486 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 10.493 | 2.342 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.952 | 2.078 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 4.136 | 2.073 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.861 | 2.008 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.531 | 1.790 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 2.937 | 0.564 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.353 | 1.465 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.081 | 2.037 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.969 | 1.921 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.848 | 1.848 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.284 | 1.118 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.890 | 0.799 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.586 | 0.345 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.481 | 0.412 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.429 | 0.028 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 27 | 27 | 0.354 | 0.033 |

## Counters

| Counter | Value |
|---|---:|
| `type_normalization_calls` | 161,197 |
| `type_store_intern_requests` | 153,227 |
| `type_store_intern_hits` | 148,485 |
| `flow_fields_visited` | 10,448 |
| `flow_bindings_visited` | 8,690 |
| `conformance_bucket_reads` | 7,412 |
| `type_relation_memo_misses` | 7,040 |
| `type_relation_pairs_evaluated` | 7,040 |
| `type_relation_steps` | 7,040 |
| `flow_fixpoint_entries_visited` | 5,489 |
| `type_substitution_nodes_visited` | 5,015 |
| `type_store_intern_misses` | 4,742 |
| `type_relation_subtype_checks` | 4,664 |
| `canonical_query.immutable_hits` | 3,504 |
| `relation_hit_assumption_hashes` | 3,467 |
| `semantic_db_undo_dependency_entries` | 2,264 |
| `flow_states_joined` | 2,240 |
| `conformance_contributions_examined` | 1,809 |
| `generic_inference_constraints_visited` | 1,751 |
| `generic_inference_solve_calls` | 1,592 |
| `canonical_query.total_rows_examined` | 1,414 |
| `semantic_db_undo_dependency_forward_entries` | 1,414 |
| `semantic_db_undo_product_entries` | 1,414 |
| `semantic_db_undo_query_state_entries` | 1,414 |
| `semantic_db_undo_last_known_good_entries` | 1,395 |
| `generic_inference_constraints_generated` | 1,291 |
| `flow_join_calls` | 1,060 |
| `semantic_db_undo_dependency_reverse_entries` | 850 |
| `canonical_query.ready_eligible` | 796 |
| `type_relation_assignability_checks` | 770 |
| `flow_fixpoint_key_builds` | 746 |
| `trait_surfaces_examined` | 652 |
| `flow_widen_bindings_visited` | 622 |
| `generic_inference_sessions` | 569 |
| `canonical_query.rejected` | 558 |
| `generic_conformance_proof_attempts` | 546 |
| `generic_inference_constraints_requeued` | 460 |
| `canonical_query_rejected_unsupported_query_kind` | 361 |
| `flow_facts_visited` | 212 |
| `flow_loop_probes` | 187 |
| `flow_widen_calls` | 186 |
| `canonical_query_rejected_negative_local_candidate_set` | 178 |
| `semantic_callable_body_downstream_pass_queries` | 103 |
| `type_substitution_summary_hits` | 92 |
| `semantic_db_undo_module_key_entries` | 29 |
| `canonical_query_rejected_final_aggregate_mismatch` | 19 |
| `semantic_reverse_closure_nodes_visited` | 18 |
| `semantic_reverse_closure_seeds` | 18 |
| `generic_conformance_proof_queries` | 11 |
| `type_substitution_summary_computations` | 11 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 546 | 738 | 1.352 | 2 |
| `generic_inference_constraints_per_solve` | 1,592 | 3,887 | 2.442 | 21 |

