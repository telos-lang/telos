# Archon performance report summary

- Run: `archon.check.measure.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,628.997 ms**
- Spans: **51**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,453.306 | 3,453.306 | 3,453.306 |
| `semantic.update.callable_bodies.downstream` | 1 | 1,733.301 | 1,733.301 | 1,733.301 |
| `universe_artifact.section_validation` | 1 | 1,170.246 | 1,170.246 | 1,170.246 |
| `archon.toolchain_load.universe` | 1 | 1,906.907 | 557.161 | 1,906.907 |
| `semantic.update.callable_bodies.initial` | 1 | 438.269 | 438.269 | 438.269 |
| `semantic.update.conformances` | 1 | 380.670 | 380.670 | 380.670 |
| `semantic.update.static_definitions` | 1 | 191.622 | 191.622 | 191.622 |
| `universe_artifact.relocation` | 1 | 123.974 | 123.974 | 123.974 |
| `semantic.update.source_index` | 1 | 90.909 | 90.909 | 90.909 |
| `archon.command` | 1 | 8,628.990 | 80.900 | 8,628.990 |
| `semantic.update.callable_signatures` | 1 | 71.004 | 71.004 | 71.004 |
| `archon.toolchain_load.universe_digest` | 1 | 53.371 | 53.371 | 53.371 |
| `universe_artifact.container_validation` | 1 | 49.034 | 49.034 | 49.034 |
| `semantic.update.declaration_surfaces` | 1 | 36.753 | 36.753 | 36.753 |
| `package.check` | 1 | 6,587.174 | 36.628 | 6,587.174 |
| `semantic.update.snapshot_publication` | 1 | 22.204 | 22.204 | 22.204 |
| `semantic.update.module_initializers` | 1 | 19.986 | 19.986 | 19.986 |
| `semantic.session_init` | 1 | 19.015 | 19.015 | 19.015 |
| `package.capture.total` | 1 | 6,537.075 | 15.716 | 6,537.075 |
| `package.dependency_admission` | 1 | 13.470 | 13.470 | 13.470 |
| `package.executable_finalize` | 1 | 12.305 | 12.305 | 12.305 |
| `semantic.update.formal_projection` | 1 | 10.830 | 10.830 | 10.830 |
| `package.query_freeze` | 1 | 8.219 | 8.219 | 8.219 |
| `universe_artifact.file_read` | 1 | 6.489 | 6.489 | 6.489 |
| `source_discovery` | 1 | 6.061 | 6.061 | 6.061 |
| `semantic.update.total` | 1 | 3,015.395 | 5.458 | 3,015.395 |
| `semantic.update.dependency_graphs` | 1 | 3.671 | 3.671 | 3.671 |
| `package.dependency_fingerprints` | 1 | 2.588 | 2.588 | 2.588 |
| `semantic.update.declarations` | 1 | 2.442 | 2.442 | 2.442 |
| `semantic.update.structural_shards` | 1 | 2.318 | 2.318 | 2.318 |
| `semantic.update.diagnostics` | 1 | 1.793 | 1.793 | 1.793 |
| `package.documentation` | 1 | 1.649 | 1.649 | 1.649 |
| `compilation` | 1 | 3,030.520 | 1.475 | 3,030.520 |
| `link` | 1 | 1.345 | 1.345 | 1.345 |
| `semantic.update.generic_headers` | 1 | 1.076 | 1.076 | 1.076 |
| `semantic.update.module_publication_prep` | 1 | 1.036 | 1.036 | 1.036 |
| `semantic.update.module_bindings` | 1 | 0.897 | 0.897 | 0.897 |
| `semantic.update.effects` | 1 | 0.779 | 0.779 | 0.779 |
| `archon.project_discovery` | 2 | 0.319 | 0.319 | 0.246 |
| `semantic.update.inputs` | 1 | 0.287 | 0.287 | 0.287 |
| `archon.dependency_resolution` | 1 | 0.136 | 0.136 | 0.136 |
| `archon.toolchain_load.total` | 1 | 1,960.441 | 0.115 | 1,960.441 |
| `semantic.update.advisory` | 1 | 0.055 | 0.055 | 0.055 |
| `archon.toolchain_load.definition` | 1 | 0.048 | 0.048 | 0.048 |
| `semantic.update.invalidation` | 1 | 0.031 | 0.031 | 0.031 |
| `archon.root_action` | 1 | 6,587.194 | 0.021 | 6,587.194 |
| `universe_artifact.publication` | 1 | 0.003 | 0.003 | 0.003 |
| `semantic.update.module_bodies` | 1 | 1,757.015 | 0.002 | 1,757.015 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 3,453.307 | 0.001 | 3,453.307 |

## Recorder coverage

- Root-span union: **8,628.990 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 192.650 | 2.417 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 26.616 | 1.091 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 22.690 | 0.555 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.403 | 2.502 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 4.868 | 4.868 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.840 | 0.034 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.545 | 0.085 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.206 | 0.029 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.630 | 0.028 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.272 | 0.024 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.181 | 0.078 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.014 | 0.127 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.815 | 0.171 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.539 | 0.040 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.511 | 0.067 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.349 | 0.012 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.340 | 0.011 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.263 | 0.011 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.246 | 0.009 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.241 | 0.020 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.239 | 0.015 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.147 | 0.011 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.131 | 0.008 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.116 | 0.014 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.108 | 0.108 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.048 | 0.007 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 49.696 | 1.440 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 40.153 | 2.417 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 29.650 | 2.196 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 17.731 | 0.344 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 11.379 | 2.010 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 10.866 | 1.397 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 9.146 | 1.489 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 9.055 | 1.508 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.275 | 1.091 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 6.849 | 0.715 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 6.477 | 0.991 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 6.095 | 1.560 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.002 | 0.443 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 4.911 | 0.630 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 4.868 | 4.868 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 4.755 | 2.502 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.612 | 1.565 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.537 | 0.907 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.141 | 0.785 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.673 | 0.555 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 3.058 | 0.733 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 3.006 | 1.360 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.526 | 0.776 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.107 | 0.078 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.977 | 0.017 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 0.897 | 0.029 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.754 | 0.022 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.751 | 0.028 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.702 | 0.186 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.577 | 0.016 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.575 | 0.122 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.479 | 0.023 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.446 | 0.085 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.444 | 0.018 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.371 | 0.033 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.350 | 0.014 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.335 | 0.119 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.322 | 0.030 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.285 | 0.012 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.266 | 0.018 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 46,999 |
| `type_store_intern_hits` | 43,370 |
| `conformance_contributions_examined` | 40,912 |
| `type_normalization_calls` | 14,446 |
| `conformance_bucket_reads` | 8,576 |
| `type_relation_memo_misses` | 5,087 |
| `type_relation_pairs_evaluated` | 5,087 |
| `type_relation_steps` | 5,087 |
| `semantic_db_undo_dependency_entries` | 4,669 |
| `type_store_intern_misses` | 3,629 |
| `canonical_query.immutable_hits` | 3,303 |
| `type_relation_subtype_checks` | 3,200 |
| `canonical_query.total_rows_examined` | 3,015 |
| `semantic_db_undo_dependency_forward_entries` | 3,015 |
| `semantic_db_undo_product_entries` | 3,015 |
| `semantic_db_undo_query_state_entries` | 3,015 |
| `semantic_db_undo_last_known_good_entries` | 2,978 |
| `type_substitution_nodes_visited` | 2,166 |
| `semantic_db_undo_dependency_reverse_entries` | 1,654 |
| `relation_hit_assumption_hashes` | 1,541 |
| `canonical_query.ready_eligible` | 1,481 |
| `canonical_query.rejected` | 1,355 |
| `trait_surfaces_examined` | 1,339 |
| `generic_conformance_proof_attempts` | 1,306 |
| `generic_conformance_proof_queries` | 1,174 |
| `canonical_query_rejected_unsupported_query_kind` | 892 |
| `flow_bindings_visited` | 813 |
| `generic_inference_constraints_visited` | 558 |
| `canonical_query_rejected_negative_local_candidate_set` | 448 |
| `generic_inference_constraints_generated` | 336 |
| `generic_inference_solve_calls` | 305 |
| `flow_states_joined` | 254 |
| `generic_inference_constraints_requeued` | 222 |
| `flow_facts_visited` | 207 |
| `generic_inference_sessions` | 192 |
| `type_relation_assignability_checks` | 191 |
| `flow_fixpoint_entries_visited` | 178 |
| `semantic_reverse_closure_nodes_visited` | 166 |
| `semantic_reverse_closure_seeds` | 158 |
| `flow_join_calls` | 127 |
| `generic_conformance_derived_proofs` | 112 |
| `type_substitution_nodes_rebuilt` | 82 |
| `flow_fixpoint_key_builds` | 44 |
| `semantic_db_undo_module_key_entries` | 44 |
| `flow_widen_bindings_visited` | 40 |
| `semantic_reverse_closure_edges_considered` | 18 |
| `flow_loop_probes` | 12 |
| `flow_widen_calls` | 10 |
| `canonical_query_rejected_mutable_dependency` | 9 |
| `canonical_query_rejected_final_aggregate_mismatch` | 6 |
| `type_substitution_summary_computations` | 2 |

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,383.675 | 741.519 | 43.300 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,428.527 | 1,837.367 | 51.310 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 2,049.572 | 1,095.442 | 21.918 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 1.086 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 1.715 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 0.628 | 6 |
