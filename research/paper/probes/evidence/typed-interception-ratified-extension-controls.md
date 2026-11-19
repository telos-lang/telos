# Typed-interception ratified extension controls

**Status:** authored controls for the post-ratification paper-side extensions. These controls do not promote production claims by themselves.

| Control | Deliberate defect | Paper-side kill evidence |
|---|---|---|
| TI-M89 | preselect a source arm from mapped caller values before exposed-surface selection | `test_nonidentity_argument_map_selects_exposed_before_source`; mapped caller uses `LazyExpr`, which deliberately misses the source `Expr` route |
| TI-M90 | accept an argument map that collapses distinct source domains into one ambiguous exposed domain | `test_argument_map_domain_collapse_is_rejected_by_route_admission` |
| TI-M91 | recover mapped source provenance by structural reverse search instead of retained derivation identity | `test_structurally_equal_exposed_arms_keep_distinct_source_provenance`; `test_provenance_collision_keeps_each_source_identity` |
| TI-M92 | re-infer or replace the fixed generic descriptor during transformed mediation | `test_fixed_generic_is_shared_by_site_exposed_and_source`; schema-3 generic mismatch control |
| TI-M93 | let `Transformation.lowered` change labels, position, rest topology, assigned lane, or source slot typing | `TypedInterceptionLowerArguments.lower_pack_*` theorem family; checked Python controls `test_lower_pack_preserves_order_labels_rest_and_assigned_lane`, `test_rest_reordering_mutant_changes_topology`, `test_label_erasure_mutant_changes_topology`, `test_user_lowering_must_return_source_type` |
| TI-M94 | let explicit `forward(to:)` spend the hidden-target creator grant | `TypedInterceptionForwardAuthority.explicit_forward_never_uses_hidden_creator_grant`; `test_hidden_grant_never_appears_in_forward_authority` |
| TI-M95 | collapse checked Site, proven Call, declared Arm, selected Arm, and mapped provenance into one undifferentiated evidence role | `TypedInterceptionEvidenceRoles` negative role-separation lemmas; checked Python `EvidenceRoleSeparationTests` including the collapse mutant |
| TI-M96 | instantiate a mapped generic arm differently depending on whether mapping or grounding happens first | `TypedInterceptionGenericFamilies.instantiate_uniform_map_arm_commutes` |
| TI-M97 | alias two exact selectors that share one symbolic rest declaration in the dispatch cache | `test_one_symbolic_stub_yields_distinct_exact_call_identities`; `test_rest_invocation_records_exact_selector_and_fixed_generic` |
| TI-M98 | make transformed selection depend on source declaration order | `test_declaration_order_does_not_change_selected_source_identity` over generated shuffled route families |
| TI-M99 | allow canonical evidence templates to regress to schema 2 or reintroduce pre-ratification fields | `test_typed_interception_templates`; `typed_interception_paper_consistency_audit` |
| TI-M100 | author a production expectation that violates Site/ExposedArm/SourceArm transformation correspondence before any trace is collected | `validate_typed_interception_manifest.py`; `test_typed_interception_future_manifests` |
| TI-M101 | retain an escaped Proceed dependency after the capability is released | `test_release_removes_dependency_and_allows_previously_blocked_publication`; `test_release_preserves_unrelated_live_dependencies` |
| TI-M102 | authorize explicit `forward(to:)` by target equality alone, thereby spending a hidden creator grant | `test_target_only_mutant_leaks_hidden_creator_authority`; strengthened `TypedInterceptionForwardAuthority` origin theorem |
| TI-M103 | omit an open production correspondence scenario from preregistration | `typed_interception_future_evidence_audit`; required future-manifest and future-experiment case sets |
| TI-M104 | treat a partially defined FA or FR map as if every source arm were transformable | `test_missing_argument_map_row_rejects_surface`; `test_missing_result_map_row_rejects_surface` |
| TI-M105 | admit a mapped arm whose parameter or result type is outside the declared type universe | `test_unknown_mapped_argument_type_rejects_surface`; `test_unknown_mapped_result_type_rejects_surface` |
| TI-M106 | skip ordinary route-result monotonicity after result transformation | `test_result_map_that_breaks_route_monotonicity_is_rejected` |
| TI-M107 | reuse a source guard unchanged after a nonidentity argument map without a guard-transport rule | `test_guarded_route_with_nonidentity_argument_map_is_rejected` |
| TI-M108 | infer a new generic environment after mapping instead of retaining fixed `G` | `test_reinference_after_mapping_is_observable_and_forbidden`; `TypedInterceptionGenericFamilies.instantiate_uniform_map_arm_commutes` |
| TI-M109 | let a transformed-stack child inherit the parent ExposedArm rather than the retained SourceArm | schema-3 stack-link rule; `transformed-stack.json`; existing `test_inner_mapping_cannot_be_a_proven_child_of_the_source_arm` |
| TI-M110 | persist process-local overlay/object/world/frame identity in a proxy artifact recipe | `test_process_local_overlay_identity_is_rejected`; `test_nested_process_local_continuation_identity_is_rejected` |
| TI-M111 | accept an ambiguous portable transform recipe with duplicate source rows | `test_duplicate_transform_source_is_rejected` |
| TI-M112 | promote a conjunctive parent claim from one representative passing subset while another required child is BLOCKED/FAILED/INCONCLUSIVE | `validate_typed_interception_subclaims.py`; checked TI-P1 over-promotion mutant |
| TI-M113 | let a scoped child such as nominal-`S` TI-P1d silently satisfy a broader structural-surface parent obligation | `validate_typed_interception_subclaims.py`; checked scope-narrowing mutant |
| TI-M114 | let the cross-paper claim ledger advertise a stronger production state than the canonical child ledger | `validate_claim_ledger_alignment`; checked cross-ledger over-promotion mutant |

| TI-M115 | freeze the handler implementation/body at proxy creation instead of resolving the retained semantic requirement in the current world | `test_existing_proxy_observes_current_world_override`; `test_frozen_body_mutant_stays_on_creation_time_handler` |
| TI-M116 | recover handler delivery authority by selector-text lookup rather than semantic requirement identity | `test_requirement_identity_distinguishes_same_selector_text` |
| TI-M117 | perform initial interception selection in the hidden target route set, allowing target-only extras to become the intercepted Arm | `test_hidden_target_more_specific_extra_is_not_initial_interception_arm`; `test_hidden_target_extra_selector_outside_surface_cannot_create_initial_route` |

| TI-M118 | label a multi-phase production experiment `PASS` while omitting a required planned observation | `test_pass_missing_required_observation_is_rejected` |
| TI-M119 | label a multi-phase production experiment `PASS` even though a preregistered forbidden observation occurred | `test_pass_observed_forbidden_event_is_rejected` |
| TI-M120 | detach an acquired result from the exact preregistered plan by changing plan bytes after acquisition | `test_plan_digest_mismatch_is_rejected` |
| TI-M121 | detach an acquired result from the exact execution record or revision | `test_run_record_digest_mismatch_is_rejected`; `test_run_record_revision_must_match_result` |
| TI-M122 | promote a zero-test or otherwise invalid execution record into a multi-phase result | `test_bound_run_record_must_be_valid` |
| TI-M123 | attach a `PASS` adjudication with no preserved evidence reference for a step or observation | `test_pass_step_without_evidence_is_rejected` |

The Python controls are executable against the independent paper model/oracle. The Coq additions are intended for `gate-p3.sh`; their claims remain **AUTHORED_NOT_RUN / UNCHECKED** until the Coq gate is actually executed and its assumption audit passes.


## Checked extension-model subset

The bounded exact-source run at `runs/2026-11-19-p3-extension-model/` checked the Python controls for TI-M93, TI-M94/TI-M102, TI-M95, TI-M108 and TI-M110/TI-M111: **37 tests, 37 passed, 0 failures/errors/skips**. The corresponding new Coq extension libraries remain `AUTHORED_NOT_RUN / UNCHECKED`; this model run does not promote proof or production status.


## Checked live-handler / structural-surface subset

The exact-source run at `runs/2026-11-19-p3-live-handler-structural-model/` checked TI-M115–TI-M117 and the corresponding positive controls: **12 tests, 12 passed, 0 failures/errors/skips**. This is model evidence only; TI-P4 and structural TI-P1d remain production-open.


## Checked experiment-result integrity controls

The exact-source validator run at `runs/2026-11-19-p3-experiment-result-validator/` checked TI-M118–TI-M123 and the positive result-record path: **11 tests, 11 passed, 0 failures/errors/skips**. These controls validate evidence integrity only; they do not acquire any production experiment.
