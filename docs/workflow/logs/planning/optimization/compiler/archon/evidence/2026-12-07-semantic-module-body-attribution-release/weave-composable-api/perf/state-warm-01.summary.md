# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **25,568.899 ms**
- Spans: **51**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 11,421.056 | 11,421.056 | 11,421.056 |
| `semantic.update.callable_bodies.downstream` | 1 | 6,254.025 | 6,254.025 | 6,254.025 |
| `semantic.update.callable_bodies.initial` | 1 | 3,112.782 | 3,112.782 | 3,112.782 |
| `semantic.update.callable_signatures` | 1 | 1,695.000 | 1,695.000 | 1,695.000 |
| `universe_artifact.section_validation` | 1 | 1,199.561 | 1,199.561 | 1,199.561 |
| `archon.toolchain_load.universe` | 1 | 1,962.476 | 581.379 | 1,962.476 |
| `semantic.update.source_index` | 1 | 298.264 | 298.264 | 298.264 |
| `semantic.update.conformances` | 1 | 248.900 | 248.900 | 248.900 |
| `universe_artifact.relocation` | 1 | 125.604 | 125.604 | 125.604 |
| `package.check` | 1 | 23,511.476 | 87.728 | 23,511.476 |
| `semantic.update.snapshot_publication` | 1 | 79.723 | 79.723 | 79.723 |
| `archon.toolchain_load.universe_digest` | 1 | 54.772 | 54.772 | 54.772 |
| `universe_artifact.container_validation` | 1 | 49.400 | 49.400 | 49.400 |
| `semantic.update.formal_projection` | 1 | 47.631 | 47.631 | 47.631 |
| `package.executable_finalize` | 1 | 39.746 | 39.746 | 39.746 |
| `archon.command` | 1 | 25,568.893 | 39.660 | 25,568.893 |
| `package.capture.total` | 1 | 23,409.093 | 39.258 | 23,409.093 |
| `semantic.update.declaration_surfaces` | 1 | 29.606 | 29.606 | 29.606 |
| `package.query_freeze` | 1 | 21.191 | 21.191 | 21.191 |
| `source_discovery` | 1 | 20.027 | 20.027 | 20.027 |
| `semantic.session_init` | 1 | 19.920 | 19.920 | 19.920 |
| `semantic.update.static_definitions` | 1 | 17.551 | 17.551 | 17.551 |
| `package.dependency_admission` | 1 | 14.654 | 14.654 | 14.654 |
| `semantic.update.total` | 1 | 11,828.496 | 11.310 | 11,828.496 |
| `semantic.update.dependency_graphs` | 1 | 6.723 | 6.723 | 6.723 |
| `universe_artifact.file_read` | 1 | 6.525 | 6.525 | 6.525 |
| `package.dependency_fingerprints` | 1 | 6.229 | 6.229 | 6.229 |
| `semantic.update.declarations` | 1 | 6.029 | 6.029 | 6.029 |
| `semantic.update.structural_shards` | 1 | 5.600 | 5.600 | 5.600 |
| `semantic.update.diagnostics` | 1 | 5.034 | 5.034 | 5.034 |
| `package.documentation` | 1 | 4.997 | 4.997 | 4.997 |
| `link` | 1 | 4.407 | 4.407 | 4.407 |
| `compilation` | 1 | 11,876.413 | 3.764 | 11,876.413 |
| `semantic.update.module_publication_prep` | 1 | 2.845 | 2.845 | 2.845 |
| `semantic.update.effects` | 1 | 2.303 | 2.303 | 2.303 |
| `semantic.update.generic_headers` | 1 | 2.272 | 2.272 | 2.272 |
| `semantic.update.module_initializers` | 1 | 1.209 | 1.209 | 1.209 |
| `semantic.update.inputs` | 1 | 0.861 | 0.861 | 0.861 |
| `semantic.update.module_bindings` | 1 | 0.616 | 0.616 | 0.616 |
| `archon.project_discovery` | 2 | 0.259 | 0.259 | 0.200 |
| `semantic.update.advisory` | 1 | 0.163 | 0.163 | 0.163 |
| `archon.dependency_resolution` | 1 | 0.139 | 0.139 | 0.139 |
| `archon.toolchain_load.total` | 1 | 2,017.340 | 0.061 | 2,017.340 |
| `semantic.update.invalidation` | 1 | 0.047 | 0.047 | 0.047 |
| `archon.toolchain_load.definition` | 1 | 0.031 | 0.031 | 0.031 |
| `archon.root_action` | 1 | 23,511.495 | 0.019 | 23,511.495 |
| `universe_artifact.publication` | 1 | 0.007 | 0.007 | 0.007 |
| `semantic.update.module_bodies` | 1 | 6,263.731 | 0.002 | 6,263.731 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 11,421.057 | 0.001 | 11,421.057 |

## Recorder coverage

- Root-span union: **25,568.893 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,645.076 | 21.539 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,183.784 | 2.699 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 296.576 | 2.358 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 22.120 | 2.015 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 11.195 | 0.050 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 8.970 | 0.404 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 8.777 | 0.193 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 8.698 | 0.060 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 6.966 | 0.069 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.363 | 0.490 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.034 | 0.053 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 1.910 | 0.041 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.633 | 0.033 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.038 | 0.032 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.033 | 0.019 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.917 | 0.050 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.382 | 0.043 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.372 | 0.136 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.361 | 0.013 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.273 | 0.014 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.214 | 0.012 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.192 | 0.009 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.189 | 0.008 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.071 | 0.017 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.068 | 0.032 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.051 | 0.016 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.041 | 0.007 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.016 | 0.005 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 156.609 | 17.189 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 128.246 | 9.598 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 127.759 | 10.198 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 123.685 | 2.359 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 111.338 | 6.041 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 109.372 | 7.565 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 96.900 | 7.373 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 88.005 | 2.479 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 87.180 | 13.606 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 77.489 | 2.587 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 69.514 | 3.408 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 65.646 | 2.316 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 64.707 | 5.628 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 59.708 | 4.076 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 58.567 | 1.403 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 57.459 | 2.179 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 55.172 | 2.699 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 54.373 | 2.098 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 51.378 | 2.117 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 49.758 | 2.141 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 47.363 | 2.441 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 46.383 | 2.599 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 45.478 | 3.309 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 43.883 | 2.551 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 41.851 | 6.034 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 41.562 | 2.489 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 39.770 | 2.487 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 39.299 | 5.758 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 38.492 | 2.444 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 37.616 | 2.580 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 34.982 | 2.126 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 33.569 | 2.523 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 32.561 | 1.978 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.transform }` | `` | 6 | 10 | 31.843 | 21.539 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 31.804 | 4.560 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 29.870 | 4.726 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 29.786 | 1.925 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 29.752 | 2.292 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 29.688 | 1.928 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 28.136 | 2.186 |

## Counters

| Counter | Value |
|---|---:|
| `conformance_contributions_examined` | 276,836 |
| `type_store_intern_requests` | 189,580 |
| `type_store_intern_hits` | 183,973 |
| `flow_bindings_visited` | 37,810 |
| `type_normalization_calls` | 31,120 |
| `type_relation_memo_misses` | 29,863 |
| `type_relation_pairs_evaluated` | 29,863 |
| `type_relation_steps` | 29,863 |
| `flow_fixpoint_entries_visited` | 28,176 |
| `type_relation_subtype_checks` | 19,965 |
| `flow_fields_visited` | 17,618 |
| `semantic_db_undo_dependency_entries` | 9,711 |
| `conformance_bucket_reads` | 9,448 |
| `type_substitution_nodes_visited` | 6,896 |
| `canonical_query.total_rows_examined` | 6,127 |
| `semantic_db_undo_dependency_forward_entries` | 6,127 |
| `semantic_db_undo_product_entries` | 6,127 |
| `semantic_db_undo_query_state_entries` | 6,127 |
| `semantic_db_undo_last_known_good_entries` | 6,070 |
| `flow_states_joined` | 5,907 |
| `type_store_intern_misses` | 5,607 |
| `flow_widen_bindings_visited` | 4,613 |
| `canonical_query.immutable_hits` | 4,008 |
| `semantic_db_undo_dependency_reverse_entries` | 3,584 |
| `flow_fixpoint_key_builds` | 3,158 |
| `canonical_query.ready_eligible` | 2,973 |
| `canonical_query.rejected` | 2,965 |
| `flow_join_calls` | 2,898 |
| `relation_hit_assumption_hashes` | 2,566 |
| `type_relation_assignability_checks` | 2,367 |
| `canonical_query_rejected_unsupported_query_kind` | 2,067 |
| `generic_inference_constraints_visited` | 1,837 |
| `generic_inference_solve_calls` | 1,833 |
| `generic_conformance_proof_attempts` | 1,574 |
| `generic_inference_constraints_generated` | 1,543 |
| `generic_conformance_proof_queries` | 1,453 |
| `trait_surfaces_examined` | 1,090 |
| `generic_inference_sessions` | 926 |
| `flow_loop_probes` | 794 |
| `flow_widen_calls` | 785 |
| `canonical_query_rejected_negative_local_candidate_set` | 763 |
| `flow_facts_visited` | 685 |
| `generic_inference_constraints_requeued` | 287 |
| `relation_scoped_cache_misses` | 209 |
| `semantic_reverse_closure_nodes_visited` | 176 |
| `type_substitution_summary_computations` | 166 |
| `semantic_reverse_closure_edges_considered` | 137 |
| `type_substitution_nodes_rebuilt` | 110 |
| `semantic_reverse_closure_seeds` | 87 |
| `canonical_query_rejected_final_aggregate_mismatch` | 80 |
| `relation_scoped_cache_hits` | 74 |
| `semantic_db_undo_module_key_entries` | 66 |
| `canonical_query_rejected_mutable_dependency` | 55 |
| `type_substitution_summary_hits` | 8 |
| `generic_conformance_derived_proofs` | 4 |
| `type_substitution_subtrees_skipped` | 3 |

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,475.009 | 1,180.430 | 8.214 |
| `incremental_graph.node_capture_ns` | 3,791 | 10,574.550 | 2,789.383 | 10.823 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 6,258.424 | 1,607.610 | 5.366 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 1.017 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 1.811 | 7 |
| `incremental_graph.dependencies_per_node` | 3,791 | 3,892 | 1.027 | 7 |
