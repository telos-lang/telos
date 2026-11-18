# Typed-dispatch executable law catalogue

Status: initial certification spine for `next`.

This catalogue maps accepted typed-dispatch obligations to executable tests. It
does not redefine the language rules; expected semantics remain owned by
`docs/spec/lang/dispatch/*` and `docs/spec/arch/typed-dispatch/*`.

## Current tranche

| Test law | Owning architecture rule | Semantic differential | Runtime |
|---|---|---|---|
| `TD-TEST-UNIQUE-LEAST` | `ARCH-VERIFY-COVERAGE-SELECTION` / route-set unique least | `semantic::dispatch::differential::finite_diamond_selection_agrees_with_independent_oracle` | `typed_dispatch::runtime::runtime_dispatch_selects_the_explicit_diagonal_meet` |
| `TD-TEST-MEET` | route coherence / explicit meet | `missing_meet_rejection_agrees_with_independent_oracle` | core diagonal fixture + `typed-dispatch/route_diagonal_meet.telos` |
| `TD-TEST-DUPLICATE` | route duplicate-domain rejection | `duplicate_domain_rejection_agrees_with_independent_oracle` | `typed-dispatch/negative/route_duplicate_domain.telos` |
| `TD-TEST-MONOTONE` | route result monotonicity | `non_monotone_result_rejection_agrees_with_independent_oracle` | `typed-dispatch/negative/route_non_monotone_result.telos` |
| `TD-TEST-COVERAGE` | `ARCH-VERIFY-COVERAGE-SELECTION` | `static_union_coverage_agrees_with_finite_oracle` + `static_union_coverage_hole_agrees_with_finite_oracle` | pending expanded union corpus |
| `TD-TEST-ORDER` | `ARCH-VERIFY-DETERMINISTIC` | `candidate_permutations_preserve_canonical_domains_and_selection` (all 24 permutations) | core runtime + `typed-dispatch/route_declaration_order.telos` |
| `TD-TEST-STATIC-VIEW` | caller Site / runtime Arm separation | finite oracle selection | core runtime + `typed-dispatch/route_static_view_runtime_specialization.telos` |
| `TD-TEST-SHARED-ENTRY` | conceptual full-arm admission + `ARCH-VERIFY-ROUTE-NEGATIVE` | `shared_fixed_slot_is_part_of_arm_admission`; exhaustive finite model | `shared_nondiscriminating_slot_rejects_before_arm_activation` |
| `TD-TEST-SHARED-FOREIGN-SLOT` | conceptual full-arm admission + link closure | n/a | `shared_foreign_fixed_slot_links_its_runtime_predicate_class` proves a shared fixed slot typed by a foreign Universe class (`Int`) gets a link read for its predicate class, admits matching Dynamic values, and rejects mismatches with `TypeError` |
| `TD-TEST-EXACT-REST` | exact/rest closure-matrix obligation + `ARCH-VERIFY-RESOLUTION-PARITY` | n/a | `exact_before_rest_agrees_between_direct_and_dynamic_send` |
| `TD-TEST-ROUTE-NEGATIVE` | `ARCH-VERIFY-ROUTE-NEGATIVE` | semantic mismatch/frontier coverage | `existing_route_arm_miss_is_type_error_not_message_not_understood` + `absent_dynamic_selector_remains_message_not_understood` |
| `TD-TEST-FINITE-EXHAUSTIVE` | `ARCH-VERIFY-NO-IMPLEMENTATION-ORACLE`, `ARCH-VERIFY-DETERMINISTIC` | every >=2-arm subset of the 3×3 nominal product lattice is formation-compared to the independent oracle; every admitted set is exhaustively selected over all 9 runtime tuples | semantic differential |
| `TD-TEST-CONSUMER-PARITY` | `ARCH-VERIFY-RESOLUTION-PARITY` | n/a | direct/Dynamic exact-rest parity + `bound_family_matches_direct_typed_route_selection` + `primitive::message::tests::message_send_to_matches_direct_typed_route_selection` |
| `TD-TEST-ROUTE-HEAD-CACHE` | current route-head cache safety floor | n/a | `warmed_route_head_cache_reselects_when_second_argument_changes` proves a cached route head never freezes an arm and selection still observes all current runtime arguments |
| `TD-TEST-ARTIFACT-ROUTE` | dispatch artifact relocation/source-denial closure obligation | n/a | `invocation_membership_survives_source_free_package_loading` also executes broad/narrow `ArtifactRouter` arms after deleting package source, loading the package artifact, and installing it into a fresh VM |

The semantic-negative corpus also pins missing-meet admission at `typed-dispatch/negative/route_missing_meet.telos`.

The independent reference model is
`telos-semantic/tests/semantic/dispatch/oracle.rs`. It intentionally uses
integer type identities and a tiny single-inheritance relation and must not call
production route formation, subtype, selection, or cache helpers.

## Existing production-kernel unit coverage

`telos-semantic/src/route_kernel.rs` already directly covers:

- first-admitting canonical selection and miss frontiers;
- fixed-`G` substitution;
- Dynamic-`G` inference and phase separation;
- declaration-order independence;
- exact selected-arm keys;
- monomorphic and generic route mismatch behavior.

Those tests remain implementation-level guards. The independent differential
suite above exists specifically so agreement among production helpers is not
treated as an oracle.

## Existing mediation and authority coverage

The focused certification lane also executes existing tests that already
exercise implemented portions of the broader architecture. These are reused
rather than copied into a second fixture ontology.

| Architecture obligation | Executable evidence |
|---|---|
| Invocation carries grounded selected-arm argument/result types | `language::typed_interception::invocation_frame_grounds_arm_arguments_and_result_for_membership` |
| Proceed is repeatable and performs a fresh target arm selection under the captured broad contract | `language::typed_interception::proceed_is_repeatable_and_reselects_a_more_specific_target_arm` |
| Explicit forwarding does not borrow hidden-target private authority | `language::typed_interception::forward_to_explicit_target_does_not_borrow_hidden_target_private_authority` |
| interception capability internals are not ordinary reflective members; capabilities survive GC | assertions inside `assert_invocation_membership` |
| source-free artifact preserves Invocation membership behavior and executable typed-route arm selection | `invocation_membership_survives_source_free_package_loading` |
| source-free package install admits every certified typed-route arm with its certified lowering before any initializer runs; all ranks of a non-declaration-ordered three-arm chain and of a shared-fixed-slot route stay reachable, and the shared slot still rejects with `TypeError` | `typed_dispatch::artifact::source_free_package_routes_keep_every_certified_arm` |
| proxy delivers ordinary calls through interception | `proxy_of_delivers_calls_to_the_interceptor` |
| stacked proxies preserve nested mediation order and unwind order when the promised protocol is pinned at each creation site | `language::typed_interception::proxy_stacking_runs_outer_then_inner_then_unwinds_inner_then_outer` |
| final non-reserved routes remain mediated | `proxy_of_mediates_final_target_entries` |
| proxy shape derives from the promised static surface | `proxy_of_shape_follows_static_surface` |
| reserved root behavior remains local to generated proxy/capability | `proxy_of_keeps_reserved_root_selectors_local`, `capability_attenuate_keeps_reserved_root_selectors_local` |
| attenuation is closed and Dynamic cannot recover omitted selectors | `capability_attenuate_confines_target_to_protocol` |
| Dynamic proxy/attenuation targets are rejected | `capability_attenuate_rejects_dynamic_target` |
| generic attenuation cannot synthesize an unknown runtime surface | `capability_attenuate_rejects_generic_wrapper_surface` |
| binding a MethodFamily retains the snapshot rather than live-reselecting | `execution_family_runtime::method_family_bind_captures_receiver_without_live_selection` |
| snapshot reflection is descriptive while executable Method extraction is explicit | `execution_family_runtime::method_family_reflection_exposes_snapshot_routes_without_allocation_access` |
| MethodFamily/bound-family lifetime participates in GC | `execution_family_runtime::method_family_and_bound_receiver_are_gc_edges` |

The certification lane intentionally selects dispatch-relevant authority regressions from `semantic::capabilities::authority` rather than treating that entire historical module as a typed-dispatch gate; unrelated legacy evidence/inheritance failures remain ordinary branch debt.

The current Universe implementation still declares interception in terms of
`Site |= Call<S>`, while the accepted NEXT specification has split proven
`Call<S>` from checked `CallSite<S>`. Therefore the existing interception
tests certify the implemented proven-site path only. They do **not** satisfy
`ARCH-VERIFY-INTERCEPT-CHECKED`; that row remains open until the implementation
migrates to the accepted Site/Arm model.

## Existing world lifetime and cache coverage

The focused world lane executes four implementation-level invariants that are
already present in the VM. They are partial evidence for the accepted world
model, not a substitute for the full publication/proof-stability litmus matrix.

| World obligation | Executable evidence |
|---|---|
| immutable captures retain the exact binding observed in their world | `vm::send::tests::dispatch_world_capture_retains_replaced_exact_binding` |
| captured typed-route arm inventory does not mutate after later publication | `vm::send::tests::dispatch_world_capture_freezes_route_arm_membership` |
| an old capture remains valid but cannot publish cache entries into the newer current world | `vm::send::tests::dispatch_world_currentness_only_controls_cache_publication` |
| retired world storage remains reachable while leased and is pruned after the lease dies | `vm::send::tests::retired_dispatch_world_is_weakly_rooted_only_while_capture_lives` |

These tests provide focused partial evidence for
`ARCH-VERIFY-CAPABILITY-LIFETIME`, `ARCH-VERIFY-OLD-WORLD-RETAINED` and
`ARCH-VERIFY-WORLD-CACHE-SAFE`. They do not establish
`ARCH-VERIFY-WORLD-ONE-SEND`, `ARCH-VERIFY-WORLD-NESTED-FRESH`,
`ARCH-VERIFY-WORLD-ATOMIC-FAIL` or the persistent-proof publication rules.

## Existing bilateral-operator coverage

The focused bilateral lane certifies the implemented orchestration as ordinary
exact-selector sends plus the private decline protocol. It intentionally uses
the existing semantic and runtime suites instead of introducing a second
operator test model.

| Bilateral obligation | Executable evidence |
|---|---|
| registry distinguishes bilateral operators and uses labeled `from` reflected selectors | `telos_semantic::bilateral::tests` |
| direct-first when both orientations are viable | `semantic::capabilities::bilateral_plans::both_viable_orientations_keep_direct_first_and_check_the_reflected_result` |
| RHS strict nominal subtype gets reflected priority | `rhs_strict_subtype_reflected_override_is_reflected_first` + `arithmetic_bilateral_custom.telos` |
| explicit sends do not reconstruct bilateral orchestration | `explicit_send_publishes_no_bilateral_plan` + `explicit_send_selected_body_refusal_raises_unsupported_member` + `typed_route_admission_miss_on_explicit_send_does_not_reflect` |
| a route-admission miss declines the orientation and may try reflected | `typed_route_admission_miss_declines_to_reflected_candidate` |
| selected-arm `unsupported()` declines the whole orientation and never retries a less-specific arm | `selected_typed_arm_decline_does_not_retry_a_less_specific_arm` |
| ordinary errors, cleanup failures and `unimplemented()` do not backtrack | `ordinary_candidate_error_propagates_without_fallback`, `cleanup_error_supersedes_decline_without_fallback`, `unimplemented_candidate_raises_structured_error_without_fallback` |
| private decline ownership does not leak through ordinary helpers, escaped closures or cross-fiber execution | the corresponding `language::native_decline` ownership tests |
| bilateral exhaustion remains structured unsupported-operand behavior | `native_refusal_without_reflected_candidate_exhausts_operator` |
| non-commutative reflected arithmetic preserves source operand order | `arithmetic_bilateral_custom.telos` subtraction/division rows |

The bilateral certification lane selects only the bilateral/private-decline regressions named above; it intentionally does not gate on unrelated historical tests in `language::native_decline` (for example reentrant Map fatal propagation or standalone route-diagnostic import fixtures).

This is substantial evidence for `BIL-EXPRESSION`,
`BIL-RHS-SUBCLASS-PRIORITY`, `BIL-ONE-ARM-PER-ORIENTATION`,
`BIL-NO-ERROR-BACKTRACK`, `BIL-NO-ARM-RETRY` and the private decline
protocol. It does **not** yet certify the operator-site checked result boundary,
independent generic-`G` fixation across orientations, or one pinned
`DispatchWorld` across both candidate attempts.

## Closure ledger

The following accepted verification families remain explicit gaps after this
initial tranche and must not be reported as certified:

- reflection argument-bearing route-selection differential remains open; direct/Dynamic, Message `send(to)`, and bound exact-Family activation now have typed-arm parity coverage;
- checked-site `CallSite`/Arm separation and outer result barrier (proven-site interception has partial coverage above);
- Proceed escape across a later published world and explicit world-age reselection (repeatability and more-specific arm reselection are covered above);
- forwarding authority beyond the same-class private-target confused-deputy fixture above;
- contextual/direct proxy-result stacking without a typed creation boundary (`let inner = Proxy(...); Proxy(of: inner, ...)`) until the Universe facade migrates to the ratified explicit/inferred `S,T,I` constructor; typed promised-surface stacking is covered above;
- generated logical-arm identity (stacking plus shape/root/final mediation have coverage above);
- transformation provenance and collapsed-domain admission;
- authority-cache separation and deeper attenuation attacks (closed/Dynamic confinement have coverage above);
- DispatchWorld litmus matrix and persistent-proof publication;
- complete descriptor-versus-executable authority differential beyond the MethodFamily snapshot checks above;
- bilateral operator-site result-boundary, independent candidate-`G`, and one-world-across-fallback litmus tests (core orchestration/fallback coverage is certified above);
- source-denied package loading now covers Invocation membership plus executable typed-route selection over every certified arm rank (including shared fixed-slot admission) in a fresh VM, with missing arm lowering rejected before installation; separate OS-process relocation, generic/rest route artifacts, stable descriptor identity parity, and malformed/negative readmission remain open;
- selected-arm/decision-verdict cache-key completeness remains open; the current receiver/world route-head cache is covered against arm freezing and second-argument omission, but a future arm verdict cache must key/guard every semantically relevant runtime argument plus fixed `G` and world; GC/escape and mediation allocation gates remain open;
- mutation-kill matrix and performance equivalence.

## Current conservative runtime-membership limitation

The shared-entry repair certifies and checks every fixed route slot at runtime,
not only the discriminating subset. This is deliberately fail-closed while
runtime membership predicates cover only the currently representable ground
forms: a route whose shared structural fixed slot cannot be represented by a
complete runtime predicate may be rejected even though the language
specification only requires runtime testability for discriminating slots. This
is an implementation restriction to remove when general runtime membership
plans are wired; it is not a language-semantic amendment.

The historical
`behavior_pattern_extraction_snapshots_effective_exact_methods` fixture is
currently red on `next`, so effective exact-method inventory snapshotting is
not claimed as certified by this lane. The three selected MethodFamily tests
cover binding, descriptive reflection and GC lifetime only.

A green current tranche is evidence for the implemented route, proven-site
interception/proxy/attenuation, authority-guard, and MethodFamily
binding/reflection/lifetime slices above. It is not full typed-dispatch
architecture closure.
