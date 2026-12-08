# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `0fb5d3f94e6b8893c5060e3d05cc7f8c5f536072`
- Recorder elapsed: **4,231.349 ms**
- Spans: **1610**
- Query metric rows: **308**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,200.143 | 1,200.143 | 1,200.143 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 921.416 | 921.416 | 921.416 |
| `callable_body.recompute_lifecycle` | 263 | 704.063 | 704.063 | 36.057 |
| `archon.toolchain_load.universe` | 1 | 1,969.020 | 582.337 | 1,969.020 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 553.570 | 553.570 | 553.570 |
| `semantic.update.callable_signatures` | 1 | 484.138 | 484.138 | 484.138 |
| `semantic.callable_signature_snapshot` | 154 | 414.718 | 414.718 | 17.496 |
| `universe_artifact.relocation` | 1 | 128.703 | 128.703 | 128.703 |
| `archon.toolchain_load.universe_digest` | 1 | 55.558 | 55.558 | 55.558 |
| `universe_artifact.container_validation` | 1 | 50.432 | 50.432 | 50.432 |
| `semantic.update.conformances` | 1 | 48.700 | 48.700 | 48.700 |
| `archon.command` | 1 | 4,231.262 | 40.553 | 4,231.262 |
| `package.capture.total` | 1 | 2,149.446 | 30.160 | 2,149.446 |
| `semantic.session_init` | 1 | 19.518 | 19.518 | 19.518 |
| `semantic.update.snapshot_publication` | 1 | 19.058 | 19.058 | 19.058 |
| `semantic.update.declaration_surfaces` | 1 | 18.359 | 18.359 | 18.359 |
| `callable_body.preparation` | 263 | 16.980 | 16.980 | 0.539 |
| `package.dependency_admission` | 1 | 13.414 | 13.414 | 13.414 |
| `package.executable_finalize` | 1 | 12.201 | 12.201 | 12.201 |
| `universe_artifact.file_read` | 1 | 7.405 | 7.405 | 7.405 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 7.403 | 7.403 | 7.403 |
| `semantic.update.callable_bodies.downstream` | 1 | 6.501 | 6.501 | 6.501 |
| `callable_body.fingerprint` | 263 | 5.244 | 5.244 | 0.088 |
| `source_discovery` | 1 | 4.405 | 4.405 | 4.405 |
| `package.query_freeze` | 1 | 4.141 | 4.141 | 4.141 |
| `semantic.update.static_definitions` | 1 | 3.871 | 3.871 | 3.871 |
| `callable_body.reuse_validation` | 253 | 3.798 | 3.798 | 0.280 |
| `semantic.update.total` | 1 | 2,075.614 | 2.712 | 2,075.614 |
| `package.check` | 1 | 2,165.552 | 2.689 | 2,165.552 |
| `package.dependency_fingerprints` | 1 | 2.057 | 2.057 | 2.057 |
| `semantic.update.dependency_graphs` | 1 | 1.890 | 1.890 | 1.890 |
| `semantic.update.declarations` | 1 | 1.816 | 1.816 | 1.816 |
| `semantic.update.generic_headers` | 1 | 1.311 | 1.311 | 1.311 |
| `semantic.update.structural_shards` | 1 | 1.255 | 1.255 | 1.255 |
| `callable_body.declaration_contract` | 362 | 1.066 | 1.066 | 0.041 |
| `semantic.update.diagnostics` | 1 | 0.998 | 0.998 | 0.998 |
| `semantic.update.callable_bodies.initial.main` | 1 | 0.824 | 0.824 | 0.824 |
| `compilation` | 1 | 2,089.166 | 0.692 | 2,089.166 |
| `link` | 1 | 0.659 | 0.659 | 0.659 |
| `semantic.update.module_publication_prep` | 1 | 0.473 | 0.473 | 0.473 |
| `semantic.update.effects` | 1 | 0.371 | 0.371 | 0.371 |
| `archon.project_discovery` | 2 | 0.321 | 0.321 | 0.251 |
| `semantic.update.module_initializers` | 1 | 0.316 | 0.316 | 0.316 |
| `semantic.update.source_index` | 1 | 0.221 | 0.221 | 0.221 |
| `semantic.update.inputs` | 1 | 0.160 | 0.160 | 0.160 |
| `archon.dependency_resolution` | 1 | 0.141 | 0.141 | 0.141 |
| `semantic.update.formal_projection` | 1 | 0.135 | 0.135 | 0.135 |
| `semantic.update.module_bindings` | 1 | 0.072 | 0.072 | 0.072 |
| `archon.toolchain_load.total` | 1 | 2,024.679 | 0.068 | 2,024.679 |
| `archon.toolchain_load.definition` | 1 | 0.033 | 0.033 | 0.033 |
| `semantic.update.invalidation` | 1 | 0.024 | 0.024 | 0.024 |
| `semantic.update.advisory` | 1 | 0.018 | 0.018 | 0.018 |
| `archon.root_action` | 1 | 2,165.568 | 0.016 | 2,165.568 |
| `semantic.update.callable_bodies.initial` | 1 | 1,483.214 | 0.002 | 1,483.214 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `semantic.update.module_bodies` | 1 | 8.361 | 0.001 | 8.361 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **4,231.262 ms**
- Recorder time outside root spans: **0.086 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 253 | 0 | 0 | 255 | 103 | 694.815 | 35.612 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 325.687 | 2.576 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 91.846 | 2.305 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 14.151 | 1.572 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.446 | 1.139 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.113 | 0.577 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.728 | 0.064 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.282 | 0.028 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.627 | 0.023 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.594 | 0.191 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.329 | 0.025 |
| `callable_definition` | 46 | 1 | 0 | 45 | 0 | 0.238 | 0.012 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.195 | 0.013 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.183 | 0.013 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.162 | 0.010 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.093 | 0.011 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.083 | 0.013 |
| `module_static_bindings` | 85 | 68 | 0 | 17 | 0 | 0.076 | 0.011 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.052 | 0.007 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.050 | 0.010 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.050 | 0.006 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.049 | 0.006 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.046 | 0.012 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.021 | 0.011 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.003 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 69 | 68 | 240.122 | 35.612 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 11 | 11 | 106.097 | 27.682 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 16 | 16 | 81.290 | 10.999 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 37 | 34 | 76.702 | 6.824 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 62.121 | 2.511 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 56.564 | 2.576 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 54.699 | 2.550 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 3 | 3 | 46.157 | 15.800 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 15 | 13 | 40.333 | 7.349 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 31 | 31 | 39.017 | 11.020 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 31.152 | 2.199 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 29.588 | 2.480 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 28.665 | 2.390 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 28.038 | 2.522 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 21.603 | 2.166 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 19.452 | 2.257 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 18.063 | 2.481 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 13 | 19 | 17.714 | 10.991 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 13 | 13 | 17.663 | 3.300 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 17.295 | 2.556 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 15.515 | 2.283 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 13.973 | 1.572 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 8 | 7 | 13.569 | 4.543 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 35 | 35 | 13.549 | 0.756 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 10.518 | 2.333 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 6.018 | 2.243 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 4.137 | 2.146 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 3.599 | 1.831 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 3.580 | 1.838 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 2.934 | 0.577 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.601 | 1.653 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 2.305 | 2.305 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.245 | 2.211 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 2.124 | 2.080 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.303 | 1.139 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.835 | 0.759 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.608 | 0.377 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.476 | 0.037 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.455 | 0.415 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 27 | 27 | 0.443 | 0.064 |

## Counters

| Counter | Value |
|---|---:|
| `callable_signature_snapshot_entries` | 489,874 |
| `type_normalization_calls` | 161,197 |
| `type_store_intern_requests` | 153,227 |
| `type_store_intern_hits` | 148,485 |
| `flow_fields_visited` | 10,448 |
| `flow_bindings_visited` | 8,690 |
| `conformance_bucket_reads` | 7,412 |
| `type_relation_memo_misses` | 7,040 |
| `type_relation_pairs_evaluated` | 7,040 |
| `type_relation_steps` | 7,040 |
| `flow_fixpoint_entries_visited` | 5,489 |
| `type_substitution_nodes_visited` | 5,015 |
| `type_store_intern_misses` | 4,742 |
| `type_relation_subtype_checks` | 4,664 |
| `canonical_query.immutable_hits` | 3,504 |
| `relation_hit_assumption_hashes` | 3,467 |
| `semantic_db_undo_dependency_entries` | 2,264 |
| `flow_states_joined` | 2,240 |
| `conformance_contributions_examined` | 1,809 |
| `generic_inference_constraints_visited` | 1,751 |
| `generic_inference_solve_calls` | 1,592 |
| `canonical_query.total_rows_examined` | 1,414 |
| `semantic_db_undo_dependency_forward_entries` | 1,414 |
| `semantic_db_undo_product_entries` | 1,414 |
| `semantic_db_undo_query_state_entries` | 1,414 |
| `semantic_db_undo_last_known_good_entries` | 1,395 |
| `generic_inference_constraints_generated` | 1,291 |
| `flow_join_calls` | 1,060 |
| `semantic_db_undo_dependency_reverse_entries` | 850 |
| `canonical_query.ready_eligible` | 796 |
| `type_relation_assignability_checks` | 770 |
| `flow_fixpoint_key_builds` | 746 |
| `trait_surfaces_examined` | 652 |
| `flow_widen_bindings_visited` | 622 |
| `generic_inference_sessions` | 569 |
| `canonical_query.rejected` | 558 |
| `generic_conformance_proof_attempts` | 546 |
| `generic_inference_constraints_requeued` | 460 |
| `canonical_query_rejected_unsupported_query_kind` | 361 |
| `callable_body_declaration_contract_currentness_checks` | 263 |
| `callable_body_declaration_contract_observations` | 263 |
| `callable_body_fingerprint_initial_calls` | 263 |
| `callable_body_requests` | 263 |
| `callable_body_recomputed` | 255 |
| `flow_facts_visited` | 212 |
| `flow_loop_probes` | 187 |
| `flow_widen_calls` | 186 |
| `canonical_query_rejected_negative_local_candidate_set` | 178 |
| `callable_signature_snapshots` | 154 |
| `semantic_callable_body_downstream_pass_queries` | 103 |
| `callable_body_declaration_contract_acquisitions` | 99 |
| `type_substitution_summary_hits` | 92 |
| `semantic_db_undo_module_key_entries` | 29 |
| `canonical_query_rejected_final_aggregate_mismatch` | 19 |
| `semantic_reverse_closure_nodes_visited` | 18 |
| `semantic_reverse_closure_seeds` | 18 |
| `generic_conformance_proof_queries` | 11 |
| `type_substitution_summary_computations` | 11 |
| `callable_body_blocked` | 8 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 546 | 738 | 1.352 | 2 |
| `generic_inference_constraints_per_solve` | 1,592 | 3,887 | 2.442 | 21 |

