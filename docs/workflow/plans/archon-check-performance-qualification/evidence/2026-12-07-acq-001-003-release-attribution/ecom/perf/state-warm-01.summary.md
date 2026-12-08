# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`
- Recorder elapsed: **7,311.287 ms**
- Spans: **48**
- Query metric rows: **882**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_bodies.initial` | 1 | 2,686.406 | 2,686.406 | 2,686.406 |
| `universe_artifact.section_validation` | 1 | 1,202.725 | 1,202.725 | 1,202.725 |
| `archon.root_action` | 1 | 5,256.258 | 679.790 | 5,256.258 |
| `archon.toolchain_load.universe` | 1 | 1,958.052 | 571.384 | 1,958.052 |
| `semantic.update.callable_signatures` | 1 | 513.157 | 513.157 | 513.157 |
| `package.dependency_admission` | 1 | 400.523 | 400.523 | 400.523 |
| `semantic.update.callable_bodies.downstream` | 1 | 327.960 | 327.960 | 327.960 |
| `semantic.update.conformances` | 1 | 182.201 | 182.201 | 182.201 |
| `universe_artifact.relocation` | 1 | 127.361 | 127.361 | 127.361 |
| `semantic.update.static_definitions` | 1 | 114.053 | 114.053 | 114.053 |
| `package.capture.total` | 1 | 4,114.012 | 57.597 | 4,114.012 |
| `archon.toolchain_load.universe_digest` | 1 | 55.136 | 55.136 | 55.136 |
| `semantic.update.snapshot_publication` | 1 | 49.930 | 49.930 | 49.930 |
| `universe_artifact.container_validation` | 1 | 49.797 | 49.797 | 49.797 |
| `archon.command` | 1 | 7,311.279 | 40.912 | 7,311.279 |
| `package.executable_finalize` | 1 | 36.670 | 36.670 | 36.670 |
| `package.check` | 1 | 4,576.468 | 35.273 | 4,576.468 |
| `semantic.update.declaration_surfaces` | 1 | 30.185 | 30.185 | 30.185 |
| `semantic.session_init` | 1 | 29.061 | 29.061 | 29.061 |
| `package.graph_realization` | 1 | 26.660 | 26.660 | 26.660 |
| `package.query_freeze` | 1 | 13.599 | 13.599 | 13.599 |
| `source_discovery` | 1 | 10.758 | 10.758 | 10.758 |
| `semantic.update.module_initializers` | 1 | 10.128 | 10.128 | 10.128 |
| `semantic.update.generic_headers` | 1 | 9.373 | 9.373 | 9.373 |
| `semantic.update.total` | 1 | 3,955.721 | 8.978 | 3,955.721 |
| `universe_artifact.file_read` | 1 | 6.782 | 6.782 | 6.782 |
| `semantic.update.declarations` | 1 | 5.739 | 5.739 | 5.739 |
| `semantic.update.dependency_graphs` | 1 | 5.022 | 5.022 | 5.022 |
| `package.dependency_fingerprints` | 1 | 4.579 | 4.579 | 4.579 |
| `semantic.update.diagnostics` | 1 | 3.696 | 3.696 | 3.696 |
| `compilation` | 1 | 3,998.418 | 3.045 | 3,998.418 |
| `link` | 1 | 2.981 | 2.981 | 2.981 |
| `semantic.update.structural_shards` | 1 | 2.692 | 2.692 | 2.692 |
| `semantic.update.module_publication_prep` | 1 | 2.080 | 2.080 | 2.080 |
| `semantic.update.effects` | 1 | 1.840 | 1.840 | 1.840 |
| `semantic.update.module_bindings` | 1 | 0.696 | 0.696 | 0.696 |
| `semantic.update.inputs` | 1 | 0.604 | 0.604 | 0.604 |
| `archon.dependency_resolution` | 1 | 0.552 | 0.552 | 0.552 |
| `semantic.update.formal_projection` | 1 | 0.507 | 0.507 | 0.507 |
| `semantic.update.source_index` | 1 | 0.405 | 0.405 | 0.405 |
| `archon.project_discovery` | 2 | 0.282 | 0.282 | 0.213 |
| `archon.toolchain_load.total` | 1 | 2,013.275 | 0.056 | 2,013.275 |
| `semantic.update.invalidation` | 1 | 0.036 | 0.036 | 0.036 |
| `archon.toolchain_load.definition` | 1 | 0.031 | 0.031 | 0.031 |
| `semantic.update.advisory` | 1 | 0.030 | 0.030 | 0.030 |
| `semantic.update.module_bodies` | 1 | 344.564 | 0.004 | 344.564 |
| `universe_artifact.publication` | 1 | 0.003 | 0.003 | 0.003 |

## Recorder coverage

- Root-span union: **7,311.279 ms**
- Recorder time outside root spans: **0.009 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 269 | 17 | 0 | 362 | 64 | 581.788 | 14.855 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 414.632 | 2.996 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 28.970 | 0.620 |
| `linked_name` | 1008 | 0 | 0 | 1008 | 0 | 12.952 | 0.126 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 8.429 | 0.591 |
| `module_behavior_route` | 612 | 0 | 0 | 612 | 0 | 5.618 | 0.035 |
| `callable_signature` | 415 | 0 | 0 | 989 | 309 | 4.950 | 0.054 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.401 | 0.248 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 4.126 | 0.269 |
| `callable_definition` | 376 | 26 | 0 | 350 | 0 | 2.250 | 0.041 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 2.217 | 0.073 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 2.081 | 0.282 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.218 | 0.023 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.114 | 0.110 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 1.062 | 0.024 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 0.911 | 0.061 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.873 | 0.037 |
| `module_static_bindings` | 200 | 143 | 0 | 57 | 17 | 0.674 | 0.085 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.631 | 0.012 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.341 | 0.018 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.329 | 0.015 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.281 | 0.024 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.166 | 0.015 |
| `linked_interface` | 1561 | 1521 | 0 | 40 | 0 | 0.142 | 0.012 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.127 | 0.008 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.075 | 0.035 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.019 | 0.011 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.019 | 0.006 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.012 | 0.009 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 35 | 42 | 74.443 | 8.262 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 55.691 | 2.568 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 13 | 13 | 43.696 | 11.484 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 12 | 10 | 42.092 | 7.260 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 27.756 | 2.401 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 27.328 | 2.700 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 13 | 16 | 25.640 | 5.803 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 25.359 | 6.520 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 8 | 7 | 25.143 | 5.126 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 5 | 6 | 22.947 | 10.301 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: logistics_measure }` | `` | 4 | 5 | 21.111 | 14.855 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 20.459 | 14.843 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 8 | 11 | 19.483 | 5.702 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 16 | 21 | 19.411 | 3.345 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 13 | 14 | 17.795 | 2.147 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 17.333 | 2.477 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 16.662 | 2.507 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 13 | 18 | 16.200 | 1.719 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 9 | 18 | 16.116 | 5.458 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 15.838 | 2.469 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 5 | 5 | 15.799 | 5.186 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 15.644 | 2.599 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 8 | 10 | 15.642 | 2.909 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 15.299 | 2.427 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 8 | 8 | 14.214 | 3.221 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 14.172 | 2.996 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 13.954 | 2.602 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 13.599 | 2.433 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 4 | 4 | 13.108 | 5.423 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 12.194 | 2.532 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 8 | 12 | 11.437 | 3.033 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: stress }` | `` | 10 | 5 | 10.780 | 2.244 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 8 | 8 | 10.631 | 2.399 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 16 | 8 | 10.614 | 2.349 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 28 | 14 | 10.490 | 2.416 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 10 | 19 | 10.430 | 1.579 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 26 | 13 | 10.419 | 2.433 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: reporting }` | `` | 2 | 2 | 9.299 | 5.186 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: events }` | `` | 56 | 28 | 9.142 | 2.323 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 30 | 15 | 9.027 | 2.389 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 99,469 |
| `type_store_intern_hits` | 90,790 |
| `type_normalization_calls` | 23,416 |
| `conformance_contributions_examined` | 13,725 |
| `type_substitution_nodes_visited` | 13,694 |
| `type_relation_memo_misses` | 13,448 |
| `type_relation_pairs_evaluated` | 13,448 |
| `type_relation_steps` | 13,448 |
| `conformance_bucket_reads` | 9,652 |
| `type_relation_subtype_checks` | 9,034 |
| `semantic_db_undo_dependency_entries` | 8,868 |
| `type_store_intern_misses` | 8,679 |
| `flow_bindings_visited` | 6,066 |
| `canonical_query.total_rows_examined` | 5,384 |
| `semantic_db_undo_dependency_forward_entries` | 5,384 |
| `semantic_db_undo_product_entries` | 5,384 |
| `semantic_db_undo_query_state_entries` | 5,384 |
| `semantic_db_undo_last_known_good_entries` | 5,335 |
| `canonical_query.immutable_hits` | 5,007 |
| `semantic_db_undo_dependency_reverse_entries` | 3,484 |
| `generic_inference_constraints_visited` | 2,886 |
| `canonical_query.ready_eligible` | 2,795 |
| `canonical_query.rejected` | 2,474 |
| `flow_fixpoint_entries_visited` | 2,136 |
| `canonical_query_rejected_unsupported_query_kind` | 2,068 |
| `generic_inference_constraints_generated` | 1,935 |
| `generic_inference_solve_calls` | 1,690 |
| `flow_states_joined` | 1,154 |
| `generic_inference_constraints_requeued` | 947 |
| `generic_conformance_proof_attempts` | 945 |
| `type_substitution_nodes_rebuilt` | 859 |
| `relation_hit_assumption_hashes` | 795 |
| `generic_conformance_proof_queries` | 789 |
| `generic_inference_sessions` | 782 |
| `type_relation_assignability_checks` | 703 |
| `type_substitution_summary_hits` | 654 |
| `flow_join_calls` | 543 |
| `flow_widen_bindings_visited` | 516 |
| `flow_fixpoint_key_builds` | 344 |
| `canonical_query_rejected_negative_local_candidate_set` | 326 |
| `flow_facts_visited` | 309 |
| `type_substitution_summary_computations` | 180 |
| `relation_scoped_cache_hits` | 97 |
| `generic_conformance_derived_proofs` | 96 |
| `flow_loop_probes` | 86 |
| `flow_widen_calls` | 86 |
| `trait_surfaces_examined` | 76 |
| `canonical_query_rejected_final_aggregate_mismatch` | 73 |
| `relation_scoped_cache_misses` | 73 |
| `semantic_db_undo_module_key_entries` | 57 |
| `semantic_reverse_closure_edges_considered` | 51 |
| `semantic_reverse_closure_nodes_visited` | 51 |
| `type_substitution_subtrees_skipped` | 50 |
| `semantic_callable_body_downstream_pass_queries` | 36 |
| `semantic_callable_body_module_pass_queries` | 28 |
| `semantic_reverse_closure_seeds` | 24 |
| `canonical_query_rejected_mutable_dependency` | 7 |
| `prior_object_read_count` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 945 | 1,045 | 1.106 | 2 |
| `generic_inference_constraints_per_solve` | 1,690 | 3,740 | 2.213 | 8 |

