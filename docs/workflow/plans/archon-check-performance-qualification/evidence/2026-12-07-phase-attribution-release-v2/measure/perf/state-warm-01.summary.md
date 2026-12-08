# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **9,840.432 ms**
- Spans: **29**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,934.786 | 3,934.786 | 3,934.786 |
| `semantic.update.total` | 1 | 3,179.824 | 3,179.824 | 3,179.824 |
| `universe_artifact.section_validation` | 1 | 1,605.685 | 1,605.685 | 1,605.685 |
| `archon.toolchain_load.universe` | 1 | 2,486.739 | 610.393 | 2,486.739 |
| `universe_artifact.relocation` | 1 | 213.659 | 213.659 | 213.659 |
| `archon.command` | 1 | 9,840.424 | 57.422 | 9,840.424 |
| `archon.toolchain_load.universe_digest` | 1 | 56.212 | 56.212 | 56.212 |
| `universe_artifact.container_validation` | 1 | 49.961 | 49.961 | 49.961 |
| `package.check` | 1 | 7,239.316 | 37.761 | 7,239.316 |
| `semantic.session_init` | 1 | 21.824 | 21.824 | 21.824 |
| `package.capture.total` | 1 | 7,186.806 | 15.924 | 7,186.806 |
| `package.dependency_admission` | 1 | 14.747 | 14.747 | 14.747 |
| `package.executable_finalize` | 1 | 12.449 | 12.449 | 12.449 |
| `package.query_freeze` | 1 | 7.702 | 7.702 | 7.702 |
| `universe_artifact.file_read` | 1 | 7.040 | 7.040 | 7.040 |
| `source_discovery` | 1 | 6.646 | 6.646 | 6.646 |
| `package.dependency_fingerprints` | 1 | 2.709 | 2.709 | 2.709 |
| `compilation` | 1 | 3,195.553 | 1.677 | 3,195.553 |
| `package.documentation` | 1 | 1.662 | 1.662 | 1.662 |
| `link` | 1 | 1.603 | 1.603 | 1.603 |
| `archon.project_discovery` | 2 | 0.318 | 0.318 | 0.243 |
| `archon.dependency_resolution` | 1 | 0.298 | 0.298 | 0.298 |
| `archon.toolchain_load.total` | 1 | 2,543.055 | 0.056 | 2,543.055 |
| `archon.toolchain_load.definition` | 1 | 0.047 | 0.047 | 0.047 |
| `archon.root_action` | 1 | 7,239.332 | 0.016 | 7,239.332 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 3,934.787 | 0.001 | 3,934.787 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **9,840.424 ms**
- Recorder time outside root spans: **0.008 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 208.055 | 2.640 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 27.841 | 1.296 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 23.664 | 0.517 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 8.511 | 2.932 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 6.073 | 6.073 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.849 | 0.023 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.571 | 0.056 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.445 | 0.038 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.872 | 0.043 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.414 | 0.216 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.369 | 0.089 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.334 | 0.112 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.990 | 0.196 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.646 | 0.081 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.629 | 0.054 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.476 | 0.057 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.384 | 0.017 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.311 | 0.030 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.279 | 0.024 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.278 | 0.024 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.254 | 0.009 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.182 | 0.026 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.179 | 0.015 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.168 | 0.010 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.100 | 0.100 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.048 | 0.007 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.009 | 0.009 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 53.564 | 1.355 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 44.323 | 2.640 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 31.183 | 2.316 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 18.882 | 0.348 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 12.499 | 2.436 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 11.893 | 1.353 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 9.965 | 1.596 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 9.941 | 1.538 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.808 | 1.190 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 7.525 | 0.783 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 7.035 | 0.922 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 6.289 | 1.498 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 6.073 | 6.073 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.046 | 0.432 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 5.546 | 2.932 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.274 | 0.567 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.978 | 1.296 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.570 | 0.861 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.569 | 1.462 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.462 | 0.517 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 2.985 | 1.240 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.906 | 0.618 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.714 | 0.897 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.280 | 0.112 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 1.009 | 0.026 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.924 | 0.015 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.878 | 0.035 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.693 | 0.170 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.674 | 0.028 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.665 | 0.028 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.569 | 0.123 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.490 | 0.019 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.460 | 0.056 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.425 | 0.016 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.382 | 0.032 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.361 | 0.033 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.349 | 0.034 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.348 | 0.118 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.347 | 0.038 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 36 | 36 | 0.332 | 0.089 |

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

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 6 |
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,565,017,678 | 9,322,375 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,909,138,550 | 13,379,209 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 2,349,598,837 | 11,648,334 |
