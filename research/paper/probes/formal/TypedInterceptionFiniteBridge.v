(**
  Concrete bridge from FiniteDispatchCore to typed-interception evidence.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  This file removes a deliberate abstraction seam from the P3 groundwork.
  Site/Arm construction and Proceed target-result refinement are derived from
  the shared finite dispatch kernel rather than restated as independent
  selection axioms.

  The bridge remains finite and fixed-surface. It does not model production
  CallKey encoding, open-world publication, argument-changing surface maps,
  reflection authority, or allocation.
*)

From Coq Require Import List Arith Bool.
Import ListNotations.

Require Import FiniteDispatchCore.

Module TypedInterceptionFiniteBridge.

Record FiniteSite : Type := {
  site_receiver_bound : TypeId;
  site_selector : SelectorId;
  site_argument_bounds : list TypeId;
  site_generic : GenericId;
  site_result_bound : TypeId
}.

Definition site_domain
    (world : SemanticWorld)
    (site : FiniteSite) : list ExactCall :=
  generate_call_domain
    (semantic_types world)
    (site_receiver_bound site)
    (site_selector site)
    (site_argument_bounds site)
    (site_generic site).

Definition site_checkedb
    (world : SemanticWorld)
    (site : FiniteSite) : bool :=
  semantic_call_okb
    world
    (site_receiver_bound site)
    (site_selector site)
    (site_argument_bounds site)
    (site_generic site)
    (site_result_bound site).

Record FiniteArmKey : Type := {
  finite_arm_identity : ArmId;
  finite_arm_selector : SelectorId;
  finite_arm_generic : GenericId;
  finite_arm_arguments : list TypeId;
  finite_arm_result : TypeId
}.

Definition selected_arm_key
    (site : FiniteSite)
    (arm : Arm) : FiniteArmKey :=
  {|
    finite_arm_identity := arm_id arm;
    finite_arm_selector := site_selector site;
    finite_arm_generic := site_generic site;
    finite_arm_arguments := arm_parameters arm;
    finite_arm_result := arm_result arm
  |}.

Lemma route_key_eqb_sound :
  forall receiver selector entry,
    route_key_eqb receiver selector entry = true ->
    route_receiver entry = receiver /\
    route_selector entry = selector.
Proof.
  intros receiver selector entry H.
  unfold route_key_eqb in H.
  apply andb_true_iff in H as [Hreceiver Hselector].
  apply Nat.eqb_eq in Hreceiver.
  apply Nat.eqb_eq in Hselector.
  split; symmetry; assumption.
Qed.

Lemma exact_entry_selected_membership :
  forall entries receiver selector entry,
    exact_entry entries receiver selector = Some entry ->
    In entry entries /\
    route_receiver entry = receiver /\
    route_selector entry = selector.
Proof.
  intros entries receiver selector entry Hentry.
  unfold exact_entry in Hentry.
  remember
    (filter (route_key_eqb receiver selector) entries)
    as matches eqn:Hmatches.
  destruct matches as [|only rest]; try discriminate.
  destruct rest as [|extra rest']; try discriminate.
  inversion Hentry; subst only.
  assert (HinFiltered :
    In entry
      (filter (route_key_eqb receiver selector) entries)).
  {
    rewrite <- Hmatches.
    simpl.
    left.
    reflexivity.
  }
  rewrite filter_In in HinFiltered.
  destruct HinFiltered as [Hin Hkey].
  pose proof
    (route_key_eqb_sound receiver selector entry Hkey)
    as [Hreceiver Hselector].
  repeat split; assumption.
Qed.

Lemma resolve_call_selected_entry :
  forall world call winner,
    resolve_call world call = Selected winner ->
    exists entry,
      exact_entry
        (semantic_routes world)
        (call_receiver call)
        (call_selector call)
      = Some entry /\
      In entry (semantic_routes world) /\
      route_receiver entry = call_receiver call /\
      route_selector entry = call_selector call /\
      select_arms
        (semantic_types world)
        call
        (route_arms entry)
      = Selected winner.
Proof.
  intros world call winner Hresolve.
  unfold resolve_call in Hresolve.
  remember
    (exact_entry
      (semantic_routes world)
      (call_receiver call)
      (call_selector call))
    as selected_entry eqn:Hentry.
  destruct selected_entry as [entry |]; try discriminate.
  exists entry.
  split.
  - first [reflexivity | symmetry; exact Hentry].
  - pose proof
      (exact_entry_selected_membership
        (semantic_routes world)
        (call_receiver call)
        (call_selector call)
        entry
        (eq_sym Hentry))
      as [Hin [Hreceiver Hselector]].
    repeat split; try assumption.
Qed.

Lemma semantic_world_route_well_formed :
  forall world entry,
    SemanticWorldValid world ->
    In entry (semantic_routes world) ->
    RouteEntryWellFormed (semantic_types world) entry.
Proof.
  intros world entry Hvalid Hin.
  unfold SemanticWorldValid in Hvalid.
  destruct Hvalid as [_ [_ [Hroutes _]]].
  rewrite Forall_forall in Hroutes.
  apply Hroutes.
  exact Hin.
Qed.

Lemma selected_arm_has_declared_provenance :
  forall world call winner,
    resolve_call world call = Selected winner ->
    exists entry,
      In entry (semantic_routes world) /\
      route_receiver entry = call_receiver call /\
      route_selector entry = call_selector call /\
      SelectedLeast
        (semantic_types world)
        call
        (route_arms entry)
        winner.
Proof.
  intros world call winner Hresolve.
  destruct
    (resolve_call_selected_entry world call winner Hresolve)
    as
      [entry
        [_ [Hin [Hreceiver [Hselector Hselected]]]]].
  exists entry.
  refine (conj Hin (conj Hreceiver (conj Hselector _))).
  eapply select_arms_selected_least.
  exact Hselected.
Qed.

Record FiniteInvocationEvidence
    (world : SemanticWorld)
    (site : FiniteSite)
    (call : ExactCall)
    (winner : Arm) : Prop := {
  invocation_call_in_site_domain :
    In call (site_domain world site);

  invocation_exact_call_within_site :
    ExactCallWithinBounds
      (semantic_types world)
      (site_receiver_bound site)
      (site_selector site)
      (site_argument_bounds site)
      (site_generic site)
      call;

  invocation_resolves_selected_arm :
    resolve_call world call = Selected winner;

  invocation_selected_result_refines_site :
    subtypeb
      (semantic_types world)
      (arm_result winner)
      (site_result_bound site)
    = true;

  invocation_selected_declared_least :
    exists entry,
      In entry (semantic_routes world) /\
      route_receiver entry = call_receiver call /\
      route_selector entry = call_selector call /\
      SelectedLeast
        (semantic_types world)
        call
        (route_arms entry)
        winner
}.

Theorem checked_site_constructs_finite_invocation :
  forall world site call,
    site_checkedb world site = true ->
    In call (site_domain world site) ->
    exists winner,
      FiniteInvocationEvidence
        world site call winner.
Proof.
  intros world site call Hchecked Hin.
  unfold site_checkedb in Hchecked.
  unfold site_domain in Hin.
  pose proof
    (semantic_call_okb_sound
      world
      (site_receiver_bound site)
      (site_selector site)
      (site_argument_bounds site)
      (site_generic site)
      (site_result_bound site)
      Hchecked)
    as Hsatisfied.
  unfold SemanticCallSatisfied in Hsatisfied.
  specialize (Hsatisfied call Hin).
  destruct Hsatisfied as
    [Hwithin
      [winner [Hresolve Hresult]]].
  exists winner.
  constructor.
  - unfold site_domain.
    exact Hin.
  - exact Hwithin.
  - exact Hresolve.
  - exact Hresult.
  - eapply selected_arm_has_declared_provenance.
    exact Hresolve.
Qed.

Theorem finite_invocation_exact_selector :
  forall world site call winner,
    FiniteInvocationEvidence world site call winner ->
    call_selector call = site_selector site.
Proof.
  intros world site call winner Hinv.
  destruct Hinv as [_ Hwithin _ _ _].
  unfold ExactCallWithinBounds in Hwithin.
  destruct Hwithin as [_ [_ [Hselector _]]].
  exact Hselector.
Qed.

Theorem finite_invocation_exact_generic :
  forall world site call winner,
    FiniteInvocationEvidence world site call winner ->
    call_generic call = site_generic site.
Proof.
  intros world site call winner Hinv.
  destruct Hinv as [_ Hwithin _ _ _].
  unfold ExactCallWithinBounds in Hwithin.
  destruct Hwithin as [_ [_ [_ [Hgeneric _]]]].
  exact Hgeneric.
Qed.

Theorem finite_invocation_selected_arm_admits_call :
  forall world site call winner,
    FiniteInvocationEvidence world site call winner ->
    arm_admitsb
      (semantic_types world)
      call
      winner
    = true.
Proof.
  intros world site call winner Hinv.
  destruct Hinv as [_ _ _ _ Hdeclared].
  destruct Hdeclared as
    [entry [_ [_ [_ Hleast]]]].
  unfold SelectedLeast in Hleast.
  destruct Hleast as [_ [Hadmit _]].
  exact Hadmit.
Qed.

Theorem finite_invocation_result_refinement :
  forall world site call winner,
    FiniteInvocationEvidence world site call winner ->
    subtypeb
      (semantic_types world)
      (finite_arm_result (selected_arm_key site winner))
      (site_result_bound site)
    = true.
Proof.
  intros world site call winner Hinv.
  simpl.
  exact (invocation_selected_result_refines_site
    world site call winner Hinv).
Qed.

(**
  The target surface may differ from the source/proxy surface. To derive
  Proceed result refinement from the target route law, the retained Arm
  contract must be represented by an admitting broad arm in the actual target
  route. This is the finite formal counterpart of a forwarding/proxy surface
  preserving the target operation contract.
*)
Record RetainedArmRepresentation
    (retained broad target : Arm) : Prop := {
  retained_parameters_represented :
    arm_parameters broad = arm_parameters retained;
  retained_result_represented :
    arm_result broad = arm_result retained;
  target_broad_identity_case :
    broad = target \/
    arm_id target <> arm_id broad
}.

Lemma selected_target_refines_admitting_broad :
  forall world call target entry broad,
    SemanticWorldValid world ->
    resolve_call world call = Selected target ->
    exact_entry
      (semantic_routes world)
      (call_receiver call)
      (call_selector call)
    = Some entry ->
    In broad (route_arms entry) ->
    arm_admitsb (semantic_types world) call broad = true ->
    (broad = target \/ arm_id target <> arm_id broad) ->
    subtypeb
      (semantic_types world)
      (arm_result target)
      (arm_result broad)
    = true.
Proof.
  intros
    world call target entry broad
    Hworld Hresolve Hentry Hbroad Hadmits Hidentity.
  destruct
    (resolve_call_selected_entry
      world call target Hresolve)
    as
      [selected_entry
        [HselectedEntry
          [HinSelected
            [Hreceiver [Hselector Hselected]]]]].
  rewrite Hentry in HselectedEntry.
  inversion HselectedEntry; subst selected_entry.
  pose proof
    (select_arms_selected_least
      (semantic_types world)
      call
      (route_arms entry)
      target
      Hselected)
    as Hleast.
  unfold SelectedLeast in Hleast.
  destruct Hleast as
    [HtargetIn
      [HtargetAdmits
        [HleastAll _]]].
  specialize (HleastAll broad Hbroad Hadmits).
  destruct Hidentity as [Heq | Hdistinct].
  - subst broad.
    assert (HvalidTypes :
      finite_types_validb (semantic_types world) = true).
    {
      pose proof Hworld as HworldTypes.
      unfold SemanticWorldValid in HworldTypes.
      destruct HworldTypes as [Htypes _].
      exact Htypes.
    }
    unfold finite_types_validb in HvalidTypes.
    apply andb_true_iff in HvalidTypes
      as [Hbefore Htransitive].
    apply andb_true_iff in Hbefore
      as [Hbefore Hreflexive].
    unfold reflexive_subtypingb in Hreflexive.
    pose proof
      (semantic_world_route_well_formed
        world entry Hworld HinSelected)
      as HentryWf.
    unfold RouteEntryWellFormed in HentryWf.
    destruct HentryWf
      as [_ [_ [_ [HarmTypes _]]]].
    rewrite Forall_forall in HarmTypes.
    specialize (HarmTypes target HtargetIn).
    unfold arm_types_knownb in HarmTypes.
    apply andb_true_iff in HarmTypes as [HresultKnown _].
    pose proof
      (type_knownb_sound
        (semantic_types world)
        (arm_result target)
        HresultKnown)
      as Hknown.
    exact
      (finite_forallb_true_forall
        (fun t => subtypeb (semantic_types world) t t)
        (finite_types (semantic_types world))
        Hreflexive
        (arm_result target)
        Hknown).
  - pose proof
      (semantic_world_route_well_formed
        world entry Hworld HinSelected)
      as HentryWf.
    unfold RouteEntryWellFormed in HentryWf.
    destruct HentryWf
      as [_ [_ [_ [_ [_ Hmonotone]]]]].
    eapply route_result_monotoneb_sound.
    + exact Hmonotone.
    + exact HtargetIn.
    + exact Hbroad.
    + exact Hdistinct.
    + exact HleastAll.
Qed.

Theorem proceed_target_arguments_refine_retained :
  forall world call retained target,
    resolve_call world call = Selected target ->
    (exists entry broad,
      exact_entry
        (semantic_routes world)
        (call_receiver call)
        (call_selector call)
      = Some entry /\
      In broad (route_arms entry) /\
      arm_admitsb
        (semantic_types world)
        call
        broad
      = true /\
      RetainedArmRepresentation
        retained broad target) ->
    vector_subtypeb
      (semantic_types world)
      (arm_parameters target)
      (arm_parameters retained)
    = true.
Proof.
  intros
    world call retained target
    Hresolve Hrepresented.
  destruct Hrepresented as
    [entry
      [broad
        [Hentry
          [Hbroad
            [Hadmits Hrepresentation]]]]].
  destruct Hrepresentation
    as [Hparameters Hresult Hidentity].
  destruct
    (resolve_call_selected_entry
      world call target Hresolve)
    as
      [selected_entry
        [HselectedEntry
          [HinSelected
            [Hreceiver [Hselector Hselected]]]]].
  rewrite Hentry in HselectedEntry.
  inversion HselectedEntry; subst selected_entry.
  pose proof
    (select_arms_selected_least
      (semantic_types world)
      call
      (route_arms entry)
      target
      Hselected)
    as Hleast.
  unfold SelectedLeast in Hleast.
  destruct Hleast as
    [HtargetIn
      [HtargetAdmits
        [HleastAll _]]].
  specialize (HleastAll broad Hbroad Hadmits).
  unfold arm_leqb in HleastAll.
  rewrite Hparameters in HleastAll.
  exact HleastAll.
Qed.

Theorem proceed_target_result_refines_retained :
  forall world call retained target,
    SemanticWorldValid world ->
    resolve_call world call = Selected target ->
    (exists entry broad,
      exact_entry
        (semantic_routes world)
        (call_receiver call)
        (call_selector call)
      = Some entry /\
      In broad (route_arms entry) /\
      arm_admitsb
        (semantic_types world)
        call
        broad
      = true /\
      RetainedArmRepresentation
        retained broad target) ->
    subtypeb
      (semantic_types world)
      (arm_result target)
      (arm_result retained)
    = true.
Proof.
  intros
    world call retained target
    Hworld Hresolve Hrepresented.
  destruct Hrepresented as
    [entry
      [broad
        [Hentry
          [Hbroad
            [Hadmits Hrepresentation]]]]].
  destruct Hrepresentation
    as [Hparameters Hresult Hidentity].
  pose proof
    (selected_target_refines_admitting_broad
      world call target entry broad
      Hworld Hresolve Hentry Hbroad Hadmits Hidentity)
    as Hrefines.
  rewrite Hresult in Hrefines.
  exact Hrefines.
Qed.

(**
  The transformed caller contract is represented here as a finite list of
  reachable selected-arm result alternatives. This intentionally avoids
  assuming that the language's static result constructor is literally a union
  or that F(Site.Result) is the transformed call result.
*)
Definition selection_result_list
    (selection : Selection) : list TypeId :=
  match selection with
  | Selected arm => [arm_result arm]
  | Miss => []
  | Ambiguous => []
  end.

Definition reachable_selected_results
    (world : SemanticWorld)
    (site : FiniteSite) : list TypeId :=
  flat_map
    (fun call =>
      selection_result_list (resolve_call world call))
    (site_domain world site).

Definition mapped_caller_results
    (map_result : TypeId -> TypeId)
    (world : SemanticWorld)
    (site : FiniteSite) : list TypeId :=
  map map_result (reachable_selected_results world site).

Lemma selected_result_is_reachable :
  forall world site call winner,
    In call (site_domain world site) ->
    resolve_call world call = Selected winner ->
    In
      (arm_result winner)
      (reachable_selected_results world site).
Proof.
  intros world site call winner Hin Hresolve.
  unfold reachable_selected_results.
  apply in_flat_map.
  exists call.
  split.
  - exact Hin.
  - unfold selection_result_list.
    rewrite Hresolve.
    simpl.
    left.
    reflexivity.
Qed.

Theorem selected_rekey_result_in_mapped_caller :
  forall map_result world site call winner,
    In call (site_domain world site) ->
    resolve_call world call = Selected winner ->
    In
      (map_result (arm_result winner))
      (mapped_caller_results map_result world site).
Proof.
  intros
    map_result world site call winner
    Hin Hresolve.
  unfold mapped_caller_results.
  apply in_map.
  eapply selected_result_is_reachable.
  - exact Hin.
  - exact Hresolve.
Qed.

Theorem finite_invocation_rekey_result_in_mapped_caller :
  forall map_result world site call winner,
    FiniteInvocationEvidence world site call winner ->
    In
      (map_result (arm_result winner))
      (mapped_caller_results map_result world site).
Proof.
  intros map_result world site call winner Hinv.
  eapply selected_rekey_result_in_mapped_caller.
  - exact
      (invocation_call_in_site_domain
        world site call winner Hinv).
  - exact
      (invocation_resolves_selected_arm
        world site call winner Hinv).
Qed.

Theorem finite_two_layer_stack_result_refinement :
  forall world outer_site outer_call outer_arm
         inner_site inner_call inner_arm,
    SemanticWorldValid world ->
    FiniteInvocationEvidence
      world outer_site outer_call outer_arm ->
    FiniteInvocationEvidence
      world inner_site inner_call inner_arm ->
    site_result_bound inner_site = arm_result outer_arm ->
    subtypeb
      (semantic_types world)
      (arm_result inner_arm)
      (site_result_bound outer_site)
    = true.
Proof.
  intros
    world outer_site outer_call outer_arm
    inner_site inner_call inner_arm
    Hworld Houter Hinner Hsite.
  assert (HinnerOuter :
    subtypeb
      (semantic_types world)
      (arm_result inner_arm)
      (arm_result outer_arm)
    = true).
  {
    pose proof
      (invocation_selected_result_refines_site
        world inner_site inner_call inner_arm Hinner)
      as H.
    rewrite Hsite in H.
    exact H.
  }
  pose proof
    (invocation_selected_result_refines_site
      world outer_site outer_call outer_arm Houter)
    as HouterSite.
  unfold SemanticWorldValid in Hworld.
  destruct Hworld as [Htypes _].
  eapply finite_types_subtypeb_transitive.
  - exact Htypes.
  - exact HinnerOuter.
  - exact HouterSite.
Qed.

(**
  What this bridge now derives from FiniteDispatchCore:

  TI-P1:
    checked finite Site + exact call in its generated domain
    -> actual resolve_call winner
    -> declared least/admitting arm provenance
    -> winner.Result <: Site.Result.

  TI-P2 (finite-alternative form):
    the selected arm's mapped result is a member of the mapped caller result
    alternatives computed from the same generated domain and resolve_call.

  TI-P3:
    when the retained Arm contract is represented by an admitting broad target
    route arm, unique-least target selection derives
    TargetArm.Arguments <: RetainedArm.Arguments, while checked route result
    monotonicity derives TargetArm.Result <: RetainedArm.Result.

  TI-P6 (two-layer result chain):
    if the inner Site result is the outer selected Arm result, the concrete
    finite subtype relation composes InnerArm.Result <: OuterSite.Result.

  Remaining bridge work:
    * instantiate TypedInterceptionMachine's abstract records with these
      concrete witnesses without duplicating definitions;
    * connect mapped caller-result alternatives to Telos's concrete static
      result type constructor;
    * add a multi-layer stack relation including selector/G/argument equality;
    * certify these source proofs with the proof assistant when execution is
      authorized.
*)

End TypedInterceptionFiniteBridge.
