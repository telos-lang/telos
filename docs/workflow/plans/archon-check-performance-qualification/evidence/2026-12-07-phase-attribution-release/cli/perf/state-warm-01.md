# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **5,522.108 ms**
- Spans: **24**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `compilation` | 1 | 2,537.219 | 2,537.219 | 2,537.219 |
| `universe_artifact.section_validation` | 1 | 1,206.767 | 1,206.767 | 1,206.767 |
| `package.incremental_graph` | 1 | 820.725 | 820.725 | 820.725 |
| `archon.toolchain_load.universe` | 1 | 1,962.522 | 536.324 | 1,962.522 |
| `universe_artifact.relocation` | 1 | 157.986 | 157.986 | 157.986 |
| `archon.command` | 1 | 5,522.101 | 61.464 | 5,522.101 |
| `archon.toolchain_load.universe_digest` | 1 | 53.801 | 53.801 | 53.801 |
| `universe_artifact.container_validation` | 1 | 49.955 | 49.955 | 49.955 |
| `package.check` | 1 | 3,443.764 | 32.209 | 3,443.764 |
| `package.capture.total` | 1 | 3,398.376 | 29.991 | 3,398.376 |
| `package.dependency_admission` | 1 | 13.174 | 13.174 | 13.174 |
| `universe_artifact.file_read` | 1 | 11.489 | 11.489 | 11.489 |
| `package.query_freeze` | 1 | 4.079 | 4.079 | 4.079 |
| `source_discovery` | 1 | 3.758 | 3.758 | 3.758 |
| `package.dependency_fingerprints` | 1 | 1.933 | 1.933 | 1.933 |
| `package.documentation` | 1 | 0.672 | 0.672 | 0.672 |
| `archon.project_discovery` | 2 | 0.271 | 0.271 | 0.209 |
| `archon.dependency_resolution` | 1 | 0.140 | 0.140 | 0.140 |
| `archon.toolchain_load.total` | 1 | 2,016.447 | 0.098 | 2,016.447 |
| `archon.toolchain_load.definition` | 1 | 0.027 | 0.027 | 0.027 |
| `archon.root_action` | 1 | 3,443.778 | 0.014 | 3,443.778 |
| `package.graph_realization` | 1 | 0.005 | 0.005 | 0.005 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **5,522.101 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 641.932 | 31.596 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 284.544 | 2.501 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 80.955 | 2.139 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 12.877 | 1.309 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.068 | 1.110 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.058 | 0.563 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.265 | 0.033 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 1.796 | 0.024 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.191 | 0.014 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.610 | 0.023 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.475 | 0.132 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.298 | 0.020 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.204 | 0.009 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.204 | 0.015 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.160 | 0.009 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.147 | 0.008 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.098 | 0.015 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.091 | 0.014 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.082 | 0.009 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.064 | 0.008 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.049 | 0.010 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.046 | 0.005 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.045 | 0.005 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.042 | 0.004 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.038 | 0.007 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.018 | 0.010 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.005 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 282.379 | 31.596 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 94.007 | 5.914 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 55.881 | 2.501 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 53.546 | 7.368 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 48.594 | 1.992 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 47.312 | 1.971 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 44.544 | 8.481 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 32.215 | 17.032 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 30.001 | 4.399 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 27.503 | 2.139 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 25.550 | 2.088 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 25.392 | 2.427 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 24.993 | 1.057 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 24.027 | 1.921 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 21.442 | 10.449 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 21.169 | 4.156 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 19.501 | 2.065 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 19.323 | 3.265 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 16.899 | 1.733 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 15.335 | 1.991 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 14.842 | 1.939 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 14.444 | 2.399 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 13.580 | 13.580 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 12.685 | 1.309 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 9.126 | 1.841 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 4.985 | 1.674 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.434 | 1.750 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.407 | 1.706 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.407 | 1.715 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 2.893 | 0.563 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.476 | 2.263 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.260 | 1.448 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 1.910 | 1.874 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.894 | 1.853 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 1.819 | 1.819 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.240 | 1.110 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.800 | 0.731 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.540 | 0.357 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.401 | 0.364 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.396 | 0.030 |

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
