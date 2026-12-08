# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **26,877.193 ms**
- Spans: **29**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 12,410.581 | 12,410.581 | 12,410.581 |
| `incremental_graph.canonicalization` | 1 | 12,049.616 | 12,049.616 | 12,049.616 |
| `universe_artifact.section_validation` | 1 | 1,280.885 | 1,280.885 | 1,280.885 |
| `archon.toolchain_load.universe` | 1 | 2,022.488 | 554.456 | 2,022.488 |
| `universe_artifact.relocation` | 1 | 128.693 | 128.693 | 128.693 |
| `package.check` | 1 | 24,715.677 | 82.455 | 24,715.677 |
| `archon.command` | 1 | 26,877.186 | 81.418 | 26,877.186 |
| `archon.toolchain_load.universe_digest` | 1 | 56.821 | 56.821 | 56.821 |
| `universe_artifact.container_validation` | 1 | 51.449 | 51.449 | 51.449 |
| `package.capture.total` | 1 | 24,620.467 | 40.630 | 24,620.467 |
| `package.executable_finalize` | 1 | 38.528 | 38.528 | 38.528 |
| `source_discovery` | 1 | 22.885 | 22.885 | 22.885 |
| `package.query_freeze` | 1 | 20.815 | 20.815 | 20.815 |
| `semantic.session_init` | 1 | 17.985 | 17.985 | 17.985 |
| `package.dependency_admission` | 1 | 12.755 | 12.755 | 12.755 |
| `universe_artifact.file_read` | 1 | 7.005 | 7.005 | 7.005 |
| `package.dependency_fingerprints` | 1 | 6.159 | 6.159 | 6.159 |
| `package.documentation` | 1 | 4.866 | 4.866 | 4.866 |
| `link` | 1 | 4.530 | 4.530 | 4.530 |
| `compilation` | 1 | 12,457.509 | 3.869 | 12,457.509 |
| `archon.project_discovery` | 2 | 0.440 | 0.440 | 0.360 |
| `archon.dependency_resolution` | 1 | 0.163 | 0.163 | 0.163 |
| `archon.toolchain_load.total` | 1 | 2,079.472 | 0.085 | 2,079.472 |
| `archon.toolchain_load.definition` | 1 | 0.077 | 0.077 | 0.077 |
| `archon.root_action` | 1 | 24,715.693 | 0.016 | 24,715.693 |
| `package.incremental_graph` | 1 | 12,049.618 | 0.002 | 12,049.618 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **26,877.186 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,730.162 | 17.017 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,209.291 | 4.068 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 306.039 | 2.745 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 23.025 | 2.020 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 19.033 | 7.352 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 12.752 | 0.057 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.067 | 0.063 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 8.897 | 0.196 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 7.241 | 0.077 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.372 | 0.573 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.231 | 0.044 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.083 | 0.063 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.969 | 0.029 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.060 | 0.019 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.013 | 0.071 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.974 | 0.026 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.458 | 0.030 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.387 | 0.026 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.379 | 0.140 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.300 | 0.017 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.211 | 0.015 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.199 | 0.011 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.182 | 0.009 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.068 | 0.031 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.058 | 0.014 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.056 | 0.010 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.049 | 0.018 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.017 | 0.005 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 165.837 | 17.017 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 130.434 | 10.141 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 129.453 | 2.838 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 128.567 | 9.354 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 118.866 | 6.872 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 118.570 | 8.281 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 99.354 | 6.180 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 88.976 | 14.714 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 88.454 | 2.705 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 81.988 | 2.893 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 76.683 | 8.700 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 75.478 | 3.627 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 73.665 | 2.993 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 66.946 | 5.540 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 64.240 | 3.982 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 57.392 | 2.670 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 57.259 | 2.115 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 55.776 | 2.556 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 50.478 | 2.285 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 49.710 | 2.146 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 48.585 | 2.564 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 45.308 | 2.500 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 45.073 | 3.145 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 44.057 | 2.821 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 44.016 | 6.720 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 43.602 | 2.930 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 41.581 | 2.543 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 40.955 | 6.997 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 40.118 | 2.508 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 38.566 | 6.878 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 35.686 | 2.667 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 34.290 | 2.528 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 34.168 | 1.960 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 34.018 | 4.583 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 33.444 | 2.519 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 33.254 | 2.392 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 31.495 | 2.296 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 29.736 | 2.978 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 29.616 | 2.387 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 28.296 | 1.854 |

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
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,766.682 | 1,257.368 | 13.995 |
| `incremental_graph.node_capture_ns` | 3,791 | 11,166.101 | 2,945.424 | 22.497 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 6,574.197 | 1,688.722 | 19.822 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 1.017 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 1.811 | 7 |
| `incremental_graph.dependencies_per_node` | 3,791 | 3,892 | 1.027 | 7 |
