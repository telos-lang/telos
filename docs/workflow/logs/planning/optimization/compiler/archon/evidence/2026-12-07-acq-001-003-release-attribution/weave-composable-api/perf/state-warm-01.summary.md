# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`
- Recorder elapsed: **8,813.667 ms**
- Spans: **48**
- Query metric rows: **921**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_bodies.initial` | 1 | 4,262.151 | 4,262.151 | 4,262.151 |
| `semantic.update.callable_signatures` | 1 | 1,798.804 | 1,798.804 | 1,798.804 |
| `universe_artifact.section_validation` | 1 | 1,187.249 | 1,187.249 | 1,187.249 |
| `archon.toolchain_load.universe` | 1 | 1,954.970 | 578.202 | 1,954.970 |
| `semantic.update.conformances` | 1 | 281.651 | 281.651 | 281.651 |
| `universe_artifact.relocation` | 1 | 131.065 | 131.065 | 131.065 |
| `package.capture.total` | 1 | 6,746.604 | 84.846 | 6,746.604 |
| `semantic.update.snapshot_publication` | 1 | 74.258 | 74.258 | 74.258 |
| `archon.toolchain_load.universe_digest` | 1 | 54.852 | 54.852 | 54.852 |
| `universe_artifact.container_validation` | 1 | 51.716 | 51.716 | 51.716 |
| `archon.command` | 1 | 8,813.661 | 40.728 | 8,813.661 |
| `semantic.update.callable_bodies.downstream` | 1 | 37.520 | 37.520 | 37.520 |
| `package.executable_finalize` | 1 | 37.191 | 37.191 | 37.191 |
| `semantic.update.declaration_surfaces` | 1 | 28.775 | 28.775 | 28.775 |
| `package.query_freeze` | 1 | 21.637 | 21.637 | 21.637 |
| `source_discovery` | 1 | 20.488 | 20.488 | 20.488 |
| `semantic.session_init` | 1 | 19.292 | 19.292 | 19.292 |
| `semantic.update.static_definitions` | 1 | 18.934 | 18.934 | 18.934 |
| `package.dependency_admission` | 1 | 13.528 | 13.528 | 13.528 |
| `semantic.update.total` | 1 | 6,547.756 | 11.400 | 6,547.756 |
| `package.dependency_fingerprints` | 1 | 7.340 | 7.340 | 7.340 |
| `universe_artifact.file_read` | 1 | 6.735 | 6.735 | 6.735 |
| `semantic.update.dependency_graphs` | 1 | 6.728 | 6.728 | 6.728 |
| `semantic.update.declarations` | 1 | 6.026 | 6.026 | 6.026 |
| `semantic.update.structural_shards` | 1 | 5.673 | 5.673 | 5.673 |
| `semantic.update.diagnostics` | 1 | 5.154 | 5.154 | 5.154 |
| `link` | 1 | 4.442 | 4.442 | 4.442 |
| `compilation` | 1 | 6,593.000 | 3.610 | 6,593.000 |
| `package.check` | 1 | 6,762.617 | 2.484 | 6,762.617 |
| `semantic.update.generic_headers` | 1 | 2.423 | 2.423 | 2.423 |
| `semantic.update.module_publication_prep` | 1 | 2.363 | 2.363 | 2.363 |
| `semantic.update.effects` | 1 | 1.858 | 1.858 | 1.858 |
| `semantic.update.module_initializers` | 1 | 1.482 | 1.482 | 1.482 |
| `semantic.update.inputs` | 1 | 0.871 | 0.871 | 0.871 |
| `semantic.update.source_index` | 1 | 0.787 | 0.787 | 0.787 |
| `semantic.update.formal_projection` | 1 | 0.411 | 0.411 | 0.411 |
| `semantic.update.module_bindings` | 1 | 0.292 | 0.292 | 0.292 |
| `archon.project_discovery` | 2 | 0.244 | 0.244 | 0.185 |
| `semantic.update.advisory` | 1 | 0.149 | 0.149 | 0.149 |
| `archon.dependency_resolution` | 1 | 0.144 | 0.144 | 0.144 |
| `archon.toolchain_load.total` | 1 | 2,009.913 | 0.055 | 2,009.913 |
| `semantic.update.invalidation` | 1 | 0.045 | 0.045 | 0.045 |
| `archon.toolchain_load.definition` | 1 | 0.035 | 0.035 | 0.035 |
| `archon.root_action` | 1 | 6,762.632 | 0.015 | 6,762.632 |
| `universe_artifact.publication` | 1 | 0.003 | 0.003 | 0.003 |
| `semantic.update.module_bodies` | 1 | 46.813 | 0.002 | 46.813 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,813.661 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,261.682 | 6.984 |
| `callable_body` | 887 | 83 | 0 | 907 | 238 | 1,028.048 | 36.868 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 307.436 | 3.540 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 23.637 | 2.220 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 13.335 | 0.324 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 10.085 | 0.474 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.768 | 0.358 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.723 | 0.109 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.490 | 0.396 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.221 | 0.471 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.013 | 0.033 |
| `callable_definition` | 318 | 70 | 0 | 248 | 0 | 1.962 | 0.039 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.065 | 0.028 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.040 | 0.025 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.834 | 0.011 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.432 | 0.059 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.373 | 0.142 |
| `module_static_bindings` | 260 | 208 | 0 | 52 | 0 | 0.289 | 0.026 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.200 | 0.010 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.191 | 0.012 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.189 | 0.010 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.082 | 0.041 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.070 | 0.014 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.069 | 0.022 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.038 | 0.011 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.020 | 0.008 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 132.699 | 2.740 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 67 | 67 | 120.144 | 36.868 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 29 | 29 | 104.569 | 16.852 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 92.506 | 2.566 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 43 | 43 | 84.869 | 9.405 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 84.182 | 6.984 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 64 | 65 | 82.496 | 8.977 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 75.253 | 2.912 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 26 | 26 | 73.444 | 6.407 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 64.473 | 2.705 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 61.423 | 2.615 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 58 | 61 | 61.353 | 6.714 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 19 | 21 | 55.741 | 14.042 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 55.717 | 2.708 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 55.446 | 2.517 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 96 | 69 | 53.643 | 2.187 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 51.543 | 1.970 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 48.660 | 2.632 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 45.186 | 2.026 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 44.955 | 2.436 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 44 | 45 | 42.107 | 3.127 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 41.045 | 2.455 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 31 | 31 | 38.172 | 6.077 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 37.938 | 2.796 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 37.562 | 2.455 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 35.803 | 2.309 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 34.349 | 2.726 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 34.265 | 2.665 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 32.407 | 3.198 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 37 | 36 | 32.307 | 5.465 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 28.863 | 1.895 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 13 | 13 | 27.491 | 6.306 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 26.721 | 1.864 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 13 | 13 | 26.174 | 2.207 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 35 | 35 | 24.140 | 2.936 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 13 | 13 | 24.022 | 2.045 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 33 | 11 | 23.836 | 2.426 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 46 | 18 | 23.414 | 2.639 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 10 | 10 | 23.328 | 5.633 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: transform }` | `` | 20 | 10 | 23.039 | 2.580 |

## Counters

| Counter | Value |
|---|---:|
| `conformance_contributions_examined` | 184,109 |
| `type_store_intern_requests` | 151,957 |
| `type_store_intern_hits` | 146,350 |
| `flow_bindings_visited` | 24,099 |
| `type_normalization_calls` | 21,478 |
| `type_relation_memo_misses` | 19,114 |
| `type_relation_pairs_evaluated` | 19,114 |
| `type_relation_steps` | 19,114 |
| `flow_fixpoint_entries_visited` | 17,978 |
| `type_relation_subtype_checks` | 12,920 |
| `flow_fields_visited` | 10,994 |
| `semantic_db_undo_dependency_entries` | 8,886 |
| `conformance_bucket_reads` | 6,536 |
| `type_store_intern_misses` | 5,607 |
| `canonical_query.total_rows_examined` | 5,354 |
| `semantic_db_undo_dependency_forward_entries` | 5,354 |
| `semantic_db_undo_product_entries` | 5,354 |
| `semantic_db_undo_query_state_entries` | 5,354 |
| `semantic_db_undo_last_known_good_entries` | 5,297 |
| `type_substitution_nodes_visited` | 4,986 |
| `canonical_query.immutable_hits` | 4,008 |
| `flow_states_joined` | 3,725 |
| `semantic_db_undo_dependency_reverse_entries` | 3,532 |
| `flow_widen_bindings_visited` | 2,978 |
| `canonical_query.ready_eligible` | 2,973 |
| `canonical_query.rejected` | 2,192 |
| `relation_hit_assumption_hashes` | 2,153 |
| `flow_fixpoint_key_builds` | 2,010 |
| `flow_join_calls` | 1,827 |
| `type_relation_assignability_checks` | 1,488 |
| `canonical_query_rejected_unsupported_query_kind` | 1,294 |
| `generic_inference_solve_calls` | 1,163 |
| `generic_inference_constraints_visited` | 1,155 |
| `generic_conformance_proof_attempts` | 995 |
| `generic_inference_constraints_generated` | 975 |
| `generic_conformance_proof_queries` | 887 |
| `canonical_query_rejected_negative_local_candidate_set` | 763 |
| `trait_surfaces_examined` | 686 |
| `generic_inference_sessions` | 591 |
| `flow_loop_probes` | 505 |
| `flow_widen_calls` | 500 |
| `flow_facts_visited` | 421 |
| `semantic_reverse_closure_nodes_visited` | 242 |
| `semantic_callable_body_downstream_pass_queries` | 238 |
| `semantic_reverse_closure_edges_considered` | 235 |
| `generic_inference_constraints_requeued` | 174 |
| `type_substitution_summary_computations` | 166 |
| `relation_scoped_cache_misses` | 128 |
| `type_substitution_nodes_rebuilt` | 110 |
| `semantic_reverse_closure_seeds` | 87 |
| `canonical_query_rejected_final_aggregate_mismatch` | 80 |
| `semantic_db_undo_module_key_entries` | 66 |
| `canonical_query_rejected_mutable_dependency` | 55 |
| `relation_scoped_cache_hits` | 49 |
| `type_substitution_summary_hits` | 5 |
| `generic_conformance_derived_proofs` | 3 |
| `type_substitution_subtrees_skipped` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 995 | 1,010 | 1.015 | 2 |
| `generic_inference_constraints_per_solve` | 1,163 | 2,094 | 1.801 | 7 |

