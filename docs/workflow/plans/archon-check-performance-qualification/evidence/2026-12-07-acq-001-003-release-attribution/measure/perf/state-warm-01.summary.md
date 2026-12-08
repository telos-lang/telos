# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`
- Recorder elapsed: **3,583.636 ms**
- Spans: **48**
- Query metric rows: **448**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,176.220 | 1,176.220 | 1,176.220 |
| `archon.toolchain_load.universe` | 1 | 1,946.274 | 587.631 | 1,946.274 |
| `semantic.update.callable_bodies.initial` | 1 | 429.927 | 429.927 | 429.927 |
| `semantic.update.conformances` | 1 | 400.585 | 400.585 | 400.585 |
| `semantic.update.callable_bodies.downstream` | 1 | 224.348 | 224.348 | 224.348 |
| `semantic.update.static_definitions` | 1 | 189.412 | 189.412 | 189.412 |
| `universe_artifact.relocation` | 1 | 125.622 | 125.622 | 125.622 |
| `semantic.update.callable_signatures` | 1 | 73.306 | 73.306 | 73.306 |
| `archon.toolchain_load.universe_digest` | 1 | 54.492 | 54.492 | 54.492 |
| `archon.command` | 1 | 3,583.630 | 53.831 | 3,583.630 |
| `universe_artifact.container_validation` | 1 | 49.998 | 49.998 | 49.998 |
| `package.capture.total` | 1 | 1,506.798 | 39.170 | 1,506.798 |
| `semantic.update.declaration_surfaces` | 1 | 38.647 | 38.647 | 38.647 |
| `semantic.update.module_initializers` | 1 | 21.066 | 21.066 | 21.066 |
| `package.dependency_admission` | 1 | 19.238 | 19.238 | 19.238 |
| `semantic.session_init` | 1 | 19.108 | 19.108 | 19.108 |
| `semantic.update.snapshot_publication` | 1 | 18.307 | 18.307 | 18.307 |
| `package.executable_finalize` | 1 | 12.793 | 12.793 | 12.793 |
| `package.query_freeze` | 1 | 7.001 | 7.001 | 7.001 |
| `universe_artifact.file_read` | 1 | 6.799 | 6.799 | 6.799 |
| `source_discovery` | 1 | 6.419 | 6.419 | 6.419 |
| `semantic.update.total` | 1 | 1,416.839 | 5.754 | 1,416.839 |
| `semantic.update.dependency_graphs` | 1 | 3.744 | 3.744 | 3.744 |
| `semantic.update.declarations` | 1 | 2.690 | 2.690 | 2.690 |
| `package.check` | 1 | 1,528.466 | 2.428 | 1,528.466 |
| `package.dependency_fingerprints` | 1 | 2.416 | 2.416 | 2.416 |
| `semantic.update.structural_shards` | 1 | 2.149 | 2.149 | 2.149 |
| `semantic.update.diagnostics` | 1 | 1.796 | 1.796 | 1.796 |
| `link` | 1 | 1.528 | 1.528 | 1.528 |
| `compilation` | 1 | 1,432.685 | 1.524 | 1,432.685 |
| `semantic.update.generic_headers` | 1 | 1.118 | 1.118 | 1.118 |
| `semantic.update.module_publication_prep` | 1 | 1.030 | 1.030 | 1.030 |
| `semantic.update.module_bindings` | 1 | 0.896 | 0.896 | 0.896 |
| `semantic.update.effects` | 1 | 0.681 | 0.681 | 0.681 |
| `semantic.update.formal_projection` | 1 | 0.660 | 0.660 | 0.660 |
| `semantic.update.source_index` | 1 | 0.353 | 0.353 | 0.353 |
| `semantic.update.inputs` | 1 | 0.313 | 0.313 | 0.313 |
| `archon.project_discovery` | 2 | 0.308 | 0.308 | 0.237 |
| `archon.dependency_resolution` | 1 | 0.136 | 0.136 | 0.136 |
| `archon.toolchain_load.total` | 1 | 2,000.875 | 0.079 | 2,000.875 |
| `archon.toolchain_load.definition` | 1 | 0.031 | 0.031 | 0.031 |
| `semantic.update.advisory` | 1 | 0.029 | 0.029 | 0.029 |
| `semantic.update.invalidation` | 1 | 0.025 | 0.025 | 0.025 |
| `archon.root_action` | 1 | 1,528.481 | 0.015 | 1,528.481 |
| `universe_artifact.publication` | 1 | 0.003 | 0.003 | 0.003 |
| `semantic.update.module_bodies` | 1 | 249.138 | 0.002 | 249.138 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **3,583.630 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 75 | 4 | 0 | 358 | 69 | 48.523 | 2.441 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 26.116 | 1.186 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 22.534 | 0.509 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.877 | 2.815 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.094 | 5.094 |
| `callable_definition` | 385 | 69 | 0 | 316 | 0 | 2.411 | 0.038 |
| `linked_name` | 178 | 0 | 0 | 178 | 0 | 1.991 | 0.028 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.692 | 0.035 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.275 | 0.151 |
| `module_behavior_route` | 138 | 0 | 0 | 138 | 0 | 1.105 | 0.020 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.030 | 0.129 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.846 | 0.180 |
| `module_static_bindings` | 185 | 123 | 0 | 62 | 25 | 0.839 | 0.097 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.590 | 0.069 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.346 | 0.011 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.325 | 0.015 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.267 | 0.010 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.250 | 0.021 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.247 | 0.009 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.152 | 0.023 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.145 | 0.011 |
| `linked_interface` | 424 | 387 | 0 | 37 | 0 | 0.140 | 0.011 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.128 | 0.128 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.046 | 0.005 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.017 | 0.017 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 38 | 159 | 19.354 | 1.026 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 17.843 | 0.357 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 13 | 29 | 13.259 | 2.210 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 6.852 | 1.186 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 5.755 | 0.421 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.306 | 0.606 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 5.119 | 2.815 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.094 | 5.094 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.668 | 1.467 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.513 | 1.112 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 3 | 55 | 3.985 | 2.441 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.437 | 0.509 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.773 | 0.610 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 2 | 15 | 1.757 | 0.930 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 3 | 7 | 1.693 | 0.730 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 6 | 18 | 1.548 | 0.309 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.123 | 0.092 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 161 | 123 | 1.003 | 0.038 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.902 | 0.034 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 1 | 10 | 0.854 | 0.854 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.798 | 0.169 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.626 | 0.019 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.552 | 0.116 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 1 | 7 | 0.549 | 0.549 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 1 | 16 | 0.543 | 0.543 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.499 | 0.021 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 57 | 54 | 0.390 | 0.017 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.356 | 0.030 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.331 | 0.114 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.326 | 0.025 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 40 | 40 | 0.323 | 0.016 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.320 | 0.028 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 1 | 15 | 0.312 | 0.312 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.270 | 0.022 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.263 | 0.021 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 4 | 2 | 0.259 | 0.142 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.259 | 0.024 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 30 | 15 | 0.248 | 0.032 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 36 | 36 | 0.234 | 0.015 |
| `constructor_initialization` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.218 | 0.011 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 43,556 |
| `type_store_intern_hits` | 39,925 |
| `conformance_contributions_examined` | 22,619 |
| `type_normalization_calls` | 14,155 |
| `conformance_bucket_reads` | 8,380 |
| `semantic_db_undo_dependency_entries` | 4,237 |
| `type_relation_memo_misses` | 4,067 |
| `type_relation_pairs_evaluated` | 4,067 |
| `type_relation_steps` | 4,067 |
| `type_store_intern_misses` | 3,631 |
| `canonical_query.immutable_hits` | 3,303 |
| `canonical_query.total_rows_examined` | 2,636 |
| `semantic_db_undo_dependency_forward_entries` | 2,636 |
| `semantic_db_undo_product_entries` | 2,636 |
| `semantic_db_undo_query_state_entries` | 2,636 |
| `semantic_db_undo_last_known_good_entries` | 2,599 |
| `type_relation_subtype_checks` | 2,597 |
| `type_substitution_nodes_visited` | 2,136 |
| `semantic_db_undo_dependency_reverse_entries` | 1,601 |
| `canonical_query.ready_eligible` | 1,481 |
| `relation_hit_assumption_hashes` | 1,313 |
| `trait_surfaces_examined` | 1,262 |
| `generic_conformance_proof_attempts` | 1,162 |
| `generic_conformance_proof_queries` | 1,030 |
| `canonical_query.rejected` | 976 |
| `canonical_query_rejected_unsupported_query_kind` | 513 |
| `flow_bindings_visited` | 497 |
| `generic_inference_constraints_visited` | 491 |
| `canonical_query_rejected_negative_local_candidate_set` | 448 |
| `generic_inference_constraints_generated` | 299 |
| `generic_inference_solve_calls` | 271 |
| `generic_inference_constraints_requeued` | 192 |
| `generic_inference_sessions` | 181 |
| `semantic_reverse_closure_nodes_visited` | 166 |
| `semantic_reverse_closure_seeds` | 158 |
| `flow_states_joined` | 152 |
| `flow_facts_visited` | 130 |
| `type_relation_assignability_checks` | 127 |
| `generic_conformance_derived_proofs` | 112 |
| `flow_fixpoint_entries_visited` | 105 |
| `type_substitution_nodes_rebuilt` | 79 |
| `flow_join_calls` | 76 |
| `semantic_db_undo_module_key_entries` | 44 |
| `semantic_callable_body_module_pass_queries` | 38 |
| `semantic_callable_body_downstream_pass_queries` | 31 |
| `flow_fixpoint_key_builds` | 26 |
| `flow_widen_bindings_visited` | 24 |
| `semantic_reverse_closure_edges_considered` | 18 |
| `canonical_query_rejected_mutable_dependency` | 9 |
| `flow_loop_probes` | 7 |
| `canonical_query_rejected_final_aggregate_mismatch` | 6 |
| `flow_widen_calls` | 6 |
| `type_substitution_summary_computations` | 2 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,162 | 1,274 | 1.096 | 2 |
| `generic_inference_constraints_per_solve` | 271 | 422 | 1.557 | 5 |

