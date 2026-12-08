# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **5,488.480 ms**
- Spans: **51**
- Query metric rows: **342**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_bodies.downstream` | 1 | 1,277.107 | 1,277.107 | 1,277.107 |
| `universe_artifact.section_validation` | 1 | 1,172.122 | 1,172.122 | 1,172.122 |
| `incremental_graph.canonicalization` | 1 | 819.217 | 819.217 | 819.217 |
| `semantic.update.callable_bodies.initial` | 1 | 636.647 | 636.647 | 636.647 |
| `archon.toolchain_load.universe` | 1 | 1,916.152 | 565.703 | 1,916.152 |
| `semantic.update.callable_signatures` | 1 | 446.781 | 446.781 | 446.781 |
| `universe_artifact.relocation` | 1 | 122.999 | 122.999 | 122.999 |
| `semantic.update.source_index` | 1 | 80.509 | 80.509 | 80.509 |
| `archon.toolchain_load.universe_digest` | 1 | 53.112 | 53.112 | 53.112 |
| `universe_artifact.container_validation` | 1 | 49.011 | 49.011 | 49.011 |
| `archon.command` | 1 | 5,488.474 | 47.424 | 5,488.474 |
| `semantic.update.conformances` | 1 | 47.243 | 47.243 | 47.243 |
| `package.check` | 1 | 3,471.278 | 29.371 | 3,471.278 |
| `semantic.update.snapshot_publication` | 1 | 19.687 | 19.687 | 19.687 |
| `semantic.session_init` | 1 | 18.638 | 18.638 | 18.638 |
| `semantic.update.declaration_surfaces` | 1 | 17.717 | 17.717 | 17.717 |
| `package.dependency_admission` | 1 | 13.776 | 13.776 | 13.776 |
| `semantic.update.formal_projection` | 1 | 13.378 | 13.378 | 13.378 |
| `package.executable_finalize` | 1 | 12.027 | 12.027 | 12.027 |
| `package.capture.total` | 1 | 3,428.130 | 10.303 | 3,428.130 |
| `universe_artifact.file_read` | 1 | 6.314 | 6.314 | 6.314 |
| `package.query_freeze` | 1 | 4.776 | 4.776 | 4.776 |
| `source_discovery` | 1 | 4.330 | 4.330 | 4.330 |
| `semantic.update.static_definitions` | 1 | 3.908 | 3.908 | 3.908 |
| `semantic.update.total` | 1 | 2,554.559 | 2.784 | 2,554.559 |
| `package.dependency_fingerprints` | 1 | 2.232 | 2.232 | 2.232 |
| `semantic.update.declarations` | 1 | 2.037 | 2.037 | 2.037 |
| `semantic.update.dependency_graphs` | 1 | 1.663 | 1.663 | 1.663 |
| `semantic.update.generic_headers` | 1 | 1.313 | 1.313 | 1.313 |
| `semantic.update.structural_shards` | 1 | 1.196 | 1.196 | 1.196 |
| `semantic.update.diagnostics` | 1 | 0.960 | 0.960 | 0.960 |
| `compilation` | 1 | 2,567.957 | 0.708 | 2,567.957 |
| `package.documentation` | 1 | 0.677 | 0.677 | 0.677 |
| `link` | 1 | 0.663 | 0.663 | 0.663 |
| `semantic.update.module_publication_prep` | 1 | 0.522 | 0.522 | 0.522 |
| `semantic.update.effects` | 1 | 0.468 | 0.468 | 0.468 |
| `semantic.update.module_initializers` | 1 | 0.261 | 0.261 | 0.261 |
| `archon.project_discovery` | 2 | 0.250 | 0.250 | 0.186 |
| `semantic.update.module_bindings` | 1 | 0.163 | 0.163 | 0.163 |
| `semantic.update.inputs` | 1 | 0.159 | 0.159 | 0.159 |
| `archon.dependency_resolution` | 1 | 0.136 | 0.136 | 0.136 |
| `archon.toolchain_load.total` | 1 | 1,969.366 | 0.072 | 1,969.366 |
| `semantic.update.advisory` | 1 | 0.034 | 0.034 | 0.034 |
| `archon.toolchain_load.definition` | 1 | 0.030 | 0.030 | 0.030 |
| `semantic.update.invalidation` | 1 | 0.022 | 0.022 | 0.022 |
| `archon.root_action` | 1 | 3,471.298 | 0.020 | 3,471.298 |
| `semantic.update.module_bodies` | 1 | 1,279.016 | 0.004 | 1,279.016 |
| `universe_artifact.publication` | 1 | 0.003 | 0.003 | 0.003 |
| `package.incremental_graph` | 1 | 819.218 | 0.001 | 819.218 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **5,488.474 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 349 | 0 | 0 | 351 | 199 | 656.701 | 32.994 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 299.786 | 2.561 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 86.202 | 2.279 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 13.312 | 1.387 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.605 | 1.114 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.029 | 0.581 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.341 | 0.034 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.031 | 0.056 |
| `source_formal_attachment` | 177 | 0 | 0 | 177 | 0 | 1.360 | 0.017 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.606 | 0.027 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.496 | 0.127 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.370 | 0.028 |
| `callable_definition` | 55 | 10 | 0 | 45 | 0 | 0.252 | 0.021 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.189 | 0.014 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.170 | 0.012 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.167 | 0.010 |
| `source_structure` | 17 | 0 | 0 | 17 | 0 | 0.111 | 0.017 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.098 | 0.013 |
| `module_static_bindings` | 68 | 51 | 0 | 17 | 0 | 0.080 | 0.012 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.071 | 0.011 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.052 | 0.007 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.050 | 0.010 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.049 | 0.008 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.043 | 0.006 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.036 | 0.005 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.019 | 0.010 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.005 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 85 | 84 | 284.373 | 32.994 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 52 | 49 | 94.553 | 6.104 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 58.233 | 2.390 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 22 | 20 | 57.211 | 9.094 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 51.853 | 2.346 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 50.051 | 2.462 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 10 | 10 | 47.425 | 9.342 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 6 | 6 | 34.018 | 18.098 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 50 | 50 | 33.938 | 4.985 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 29.537 | 2.279 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 27.644 | 2.376 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 25.772 | 2.444 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 25.400 | 2.332 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 61 | 61 | 23.819 | 0.950 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 25 | 31 | 22.429 | 10.630 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 15 | 14 | 21.125 | 4.216 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 20.185 | 2.267 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 18 | 18 | 18.823 | 2.994 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 18.008 | 2.101 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 16.781 | 2.494 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 16.710 | 2.561 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 1 | 1 | 14.422 | 14.422 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 13.128 | 1.387 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 13.072 | 1.902 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 10.184 | 2.382 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.421 | 2.027 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.821 | 2.022 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 3.765 | 1.887 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.412 | 1.717 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 2.856 | 0.581 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: error }` | `` | 2 | 4 | 2.317 | 2.144 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.247 | 1.387 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 2.054 | 2.054 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.955 | 1.913 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 1.885 | 1.853 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.318 | 1.114 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.824 | 0.752 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.652 | 0.445 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.502 | 0.456 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.391 | 0.029 |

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

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 1,011 | 340.641 | 336.935 | 2.140 |
| `incremental_graph.node_capture_ns` | 1,011 | 771.994 | 763.595 | 2.561 |
| `incremental_graph.stable_query_key_ns` | 1,021 | 435.322 | 426.369 | 1.073 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 533 | 721 | 1.353 | 2 |
| `generic_inference_constraints_per_solve` | 1,782 | 4,806 | 2.697 | 21 |
| `incremental_graph.dependencies_per_node` | 1,011 | 1,082 | 1.070 | 8 |
