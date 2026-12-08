# Archon performance report summary

- Run: `archon.check.cli.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **5,642.457 ms**
- Spans: **24**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `compilation` | 1 | 2,540.283 | 2,540.283 | 2,540.283 |
| `universe_artifact.section_validation` | 1 | 1,236.233 | 1,236.233 | 1,236.233 |
| `package.incremental_graph` | 1 | 830.088 | 830.088 | 830.088 |
| `archon.toolchain_load.universe` | 1 | 2,012.336 | 589.097 | 2,012.336 |
| `universe_artifact.relocation` | 1 | 130.404 | 130.404 | 130.404 |
| `archon.command` | 1 | 5,642.433 | 111.762 | 5,642.433 |
| `archon.toolchain_load.universe_digest` | 1 | 56.508 | 56.508 | 56.508 |
| `universe_artifact.container_validation` | 1 | 49.487 | 49.487 | 49.487 |
| `package.capture.total` | 1 | 3,415.760 | 30.179 | 3,415.760 |
| `package.check` | 1 | 3,459.992 | 29.980 | 3,459.992 |
| `package.dependency_admission` | 1 | 14.240 | 14.240 | 14.240 |
| `source_discovery` | 1 | 7.506 | 7.506 | 7.506 |
| `universe_artifact.file_read` | 1 | 7.113 | 7.113 | 7.113 |
| `package.query_freeze` | 1 | 4.406 | 4.406 | 4.406 |
| `package.dependency_fingerprints` | 1 | 2.528 | 2.528 | 2.528 |
| `archon.project_discovery` | 2 | 0.945 | 0.945 | 0.849 |
| `package.documentation` | 1 | 0.770 | 0.770 | 0.770 |
| `archon.dependency_resolution` | 1 | 0.458 | 0.458 | 0.458 |
| `archon.toolchain_load.definition` | 1 | 0.246 | 0.246 | 0.246 |
| `archon.toolchain_load.total` | 1 | 2,069.188 | 0.097 | 2,069.188 |
| `archon.root_action` | 1 | 3,460.081 | 0.089 | 3,460.081 |
| `package.graph_realization` | 1 | 0.012 | 0.012 | 0.012 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **5,642.433 ms**
- Recorder time outside root spans: **0.023 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 658.049 | 33.048 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 291.200 | 2.579 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 81.765 | 2.218 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 13.283 | 1.276 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.304 | 1.310 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.056 | 0.564 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.304 | 0.039 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 1.968 | 0.091 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.266 | 0.014 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.594 | 0.021 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.483 | 0.139 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.338 | 0.048 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.219 | 0.018 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.210 | 0.015 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.169 | 0.013 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.163 | 0.014 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.100 | 0.017 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.097 | 0.015 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.075 | 0.009 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.062 | 0.009 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.051 | 0.011 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.049 | 0.009 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.044 | 0.006 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.044 | 0.005 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.042 | 0.006 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.034 | 0.022 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.005 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 283.133 | 33.048 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 94.110 | 6.554 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 59.377 | 8.040 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 56.228 | 2.579 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 51.945 | 2.446 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 49.654 | 2.398 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 48.549 | 9.639 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 34.672 | 18.734 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 30.728 | 4.409 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 26.849 | 1.726 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 25.492 | 1.909 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 24.809 | 0.970 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 24.666 | 1.948 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 24.612 | 2.093 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 21.943 | 10.468 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 21.716 | 4.563 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 20.008 | 2.218 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 19.393 | 3.230 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 17.411 | 2.107 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 16.780 | 2.503 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 15.218 | 1.968 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 15.098 | 15.098 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 13.101 | 1.276 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 12.894 | 1.874 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 9.513 | 2.052 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.165 | 1.764 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.513 | 1.804 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.509 | 1.768 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.473 | 1.762 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 2.893 | 0.564 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.293 | 2.137 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.228 | 1.359 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.019 | 1.986 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.952 | 1.909 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.836 | 1.836 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.458 | 1.310 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.840 | 0.762 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.521 | 0.329 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.420 | 0.382 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.405 | 0.039 |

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

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 1.353 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 2.697 | 21 |
