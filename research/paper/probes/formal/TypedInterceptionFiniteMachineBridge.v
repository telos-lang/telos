(**
  Adapter from concrete FiniteDispatchCore evidence to the abstract
  TypedInterceptionMachine contracts.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-ratified).

  This file is deliberately an adapter, not another selector. Every selected
  source/target Arm originates in TypedInterceptionFiniteBridge, which itself
  derives selection from FiniteDispatchCore.resolve_call.

  The machine uses a total reflexive subtype relation because its abstract Ty
  carrier includes all nat identities, while FiniteDispatchCore's checked
  subtype closure is authoritative on known finite types. Equality is therefore
  accepted directly; nontrivial subtype steps use subtypeb = true.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionFiniteBridge.
Require Import TypedInterceptionMachine.

Import TypedInterceptionFiniteBridge.TypedInterceptionFiniteBridge.

Module TypedInterceptionFiniteMachineBridge.

Definition finite_machine_subtype
    (g : FiniteTypes)
    (child parent : TypeId) : Prop :=
  child = parent \/
  subtypeb g child parent = true.

Definition finite_machine_arguments_refine
    (g : FiniteTypes)
    (actual expected : list TypeId) : Prop :=
  vector_subtypeb g actual expected = true.

Lemma finite_machine_subtype_reflexive :
  forall g t,
    finite_machine_subtype g t t.
Proof.
  intros g t.
  left.
  reflexivity.
Qed.

Lemma finite_machine_subtype_transitive :
  forall g,
    finite_types_validb g = true ->
    forall a b c,
      finite_machine_subtype g a b ->
      finite_machine_subtype g b c ->
      finite_machine_subtype g a c.
Proof.
  intros g Hvalid a b c Hab Hbc.
  destruct Hab as [Hab | Hab];
  destruct Hbc as [Hbc | Hbc].
  - left.
    subst.
    reflexivity.
  - subst a. right. exact Hbc.
  - subst c. right. exact Hab.
  - right.
    eapply finite_types_subtypeb_transitive.
    + exact Hvalid.
    + exact Hab.
    + exact Hbc.
Qed.

Definition machine_site_key
    (site : FiniteSite)
    : @TypedInterceptionMachine.CallKey
        TypeId SelectorId GenericId :=
  {|
    TypedInterceptionMachine.key_selector :=
      site_selector site;
    TypedInterceptionMachine.key_generic :=
      site_generic site;
    TypedInterceptionMachine.key_arguments :=
      site_argument_bounds site;
    TypedInterceptionMachine.key_result :=
      site_result_bound site
  |}.

Definition machine_selected_arm_key
    (site : FiniteSite)
    (arm : Arm)
    : @TypedInterceptionMachine.CallKey
        TypeId SelectorId GenericId :=
  {|
    TypedInterceptionMachine.key_selector :=
      site_selector site;
    TypedInterceptionMachine.key_generic :=
      site_generic site;
    TypedInterceptionMachine.key_arguments :=
      arm_parameters arm;
    TypedInterceptionMachine.key_result :=
      arm_result arm
  |}.
(** Exposed-arm key of a uniformly mapped source arm (MappedArmOf
    derivation): parameters mapped by FA, result mapped by FR, selector and
    fixed G shared with the source key. *)
Definition machine_mapped_arm_key
    (map_parameter map_result : TypeId -> TypeId)
    (site : FiniteSite)
    (arm : Arm)
    : @TypedInterceptionMachine.CallKey
        TypeId SelectorId GenericId :=
  {|
    TypedInterceptionMachine.key_selector :=
      site_selector site;
    TypedInterceptionMachine.key_generic :=
      site_generic site;
    TypedInterceptionMachine.key_arguments :=
      map map_parameter (arm_parameters arm);
    TypedInterceptionMachine.key_result :=
      map_result (arm_result arm)
  |}.

Theorem finite_mapped_arm_to_machine_shape :
  forall map_parameter map_result site arm,
    @TypedInterceptionMachine.MappedArmShape
      TypeId SelectorId GenericId
      (map map_parameter)
      map_result
      (machine_selected_arm_key site arm)
      (machine_mapped_arm_key map_parameter map_result site arm).
Proof.
  intros map_parameter map_result site arm.
  constructor; reflexivity.
Qed.


Theorem finite_invocation_to_machine_source :
  forall world site call winner,
    FiniteInvocationEvidence world site call winner ->
    @TypedInterceptionMachine.SourceInvocation
      TypeId SelectorId GenericId
      (finite_machine_subtype (semantic_types world))
      (machine_site_key site)
      (machine_selected_arm_key site winner).
Proof.
  intros world site call winner Hinv.
  constructor.
  - reflexivity.
  - reflexivity.
  - right.
    exact
      (invocation_selected_result_refines_site
        world site call winner Hinv).
Qed.

Record ProceedCallMatchesSite
    (site : FiniteSite)
    (call : ExactCall) : Prop := {
  proceed_call_selector_matches :
    call_selector call = site_selector site;
  proceed_call_generic_matches :
    call_generic call = site_generic site
}.

Record FiniteProceedEvidence
    (world : SemanticWorld)
    (site : FiniteSite)
    (retained target : Arm)
    (call : ExactCall) : Prop := {
  finite_proceed_call_identity :
    ProceedCallMatchesSite site call;

  finite_proceed_target_selected :
    resolve_call world call = Selected target;

  finite_proceed_arguments_refine :
    vector_subtypeb
      (semantic_types world)
      (arm_parameters target)
      (arm_parameters retained)
    = true;

  finite_proceed_result_refines :
    subtypeb
      (semantic_types world)
      (arm_result target)
      (arm_result retained)
    = true
}.

Theorem finite_proceed_from_target_route :
  forall world site retained target call,
    SemanticWorldValid world ->
    ProceedCallMatchesSite site call ->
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
    FiniteProceedEvidence
      world site retained target call.
Proof.
  intros
    world site retained target call
    Hworld Hidentity Hselected Hrepresented.
  constructor.
  - exact Hidentity.
  - exact Hselected.
  - eapply proceed_target_arguments_refine_retained.
    + exact Hselected.
    + exact Hrepresented.
  - eapply proceed_target_result_refines_retained.
    + exact Hworld.
    + exact Hselected.
    + exact Hrepresented.
Qed.

Theorem finite_proceed_to_machine_selection :
  forall world site retained target call,
    FiniteProceedEvidence
      world site retained target call ->
    @TypedInterceptionMachine.ProceedSelection
      TypeId SelectorId GenericId
      (finite_machine_subtype (semantic_types world))
      (finite_machine_arguments_refine (semantic_types world))
      (machine_selected_arm_key site retained)
      (machine_selected_arm_key site target).
Proof.
  intros world site retained target call Hproceed.
  destruct Hproceed as
    [Hidentity Hselected Hargs Hresult].
  constructor.
  - reflexivity.
  - reflexivity.
  - exact Hargs.
  - right.
    exact Hresult.
Qed.

(**
  The machine key uses the retained Site selector/G. The following theorem
  records that this is not fabricated: concrete target-call identity equals
  the Site identity before conversion.
*)
Theorem finite_proceed_machine_key_matches_exact_call :
  forall world site retained target call,
    FiniteProceedEvidence
      world site retained target call ->
    call_selector call =
      TypedInterceptionMachine.key_selector
        (machine_selected_arm_key site target)
    /\
    call_generic call =
      TypedInterceptionMachine.key_generic
        (machine_selected_arm_key site target).
Proof.
  intros world site retained target call Hproceed.
  destruct Hproceed as [Hidentity _ _ _].
  destruct Hidentity as [Hselector Hgeneric].
  simpl.
  split; assumption.
Qed.

Theorem finite_entry_target_to_machine_direct :
  forall world site retained target call,
    FiniteProceedEvidence
      world site retained target call ->
    @TypedInterceptionMachine.DirectSelection
      TypeId SelectorId GenericId
      (machine_site_key site)
      (machine_selected_arm_key site target).
Proof.
  intros world site retained target call Hproceed.
  constructor; reflexivity.
Qed.

Theorem finite_entry_target_accepted_by_ordinary_site :
  forall source_world target_world site source_call retained
         target_call target,
    SemanticWorldValid source_world ->
    semantic_types source_world =
      semantic_types target_world ->
    FiniteInvocationEvidence
      source_world site source_call retained ->
    FiniteProceedEvidence
      target_world site retained target target_call ->
    finite_machine_subtype
      (semantic_types source_world)
      (arm_result target)
      (site_result_bound site).
Proof.
  intros
    source_world target_world site source_call retained
    target_call target
    HsourceWorld Htypes Hsource Htarget.
  assert (HtargetRetained :
    finite_machine_subtype
      (semantic_types source_world)
      (arm_result target)
      (arm_result retained)).
  {
    right.
    destruct Htarget as [_ _ _ Hresult].
    rewrite Htypes.
    exact Hresult.
  }
  assert (HretainedSite :
    finite_machine_subtype
      (semantic_types source_world)
      (arm_result retained)
      (site_result_bound site)).
  {
    right.
    exact
      (invocation_selected_result_refines_site
        source_world site source_call retained Hsource).
  }
  eapply finite_machine_subtype_transitive.
  - unfold SemanticWorldValid in HsourceWorld.
    destruct HsourceWorld as [Hvalid _].
    exact Hvalid.
  - exact HtargetRetained.
  - exact HretainedSite.
Qed.

Definition MappedCallerAccepts
    (g : FiniteTypes)
    (alternatives : list TypeId)
    (result : TypeId) : Prop :=
  exists bound,
    In bound alternatives /\
    finite_machine_subtype g result bound.

Theorem mapped_caller_accepts_downward :
  forall world alternatives,
    SemanticWorldValid world ->
    forall actual bound,
      finite_machine_subtype
        (semantic_types world)
        actual
        bound ->
      MappedCallerAccepts
        (semantic_types world)
        alternatives
        bound ->
      MappedCallerAccepts
        (semantic_types world)
        alternatives
        actual.
Proof.
  intros
    world alternatives Hworld
    actual bound Hactual Haccepted.
  unfold MappedCallerAccepts in *.
  destruct Haccepted as
    [caller_bound [Hin Hbound]].
  exists caller_bound.
  split.
  - exact Hin.
  - eapply finite_machine_subtype_transitive.
    + unfold SemanticWorldValid in Hworld.
      destruct Hworld as [Htypes _].
      exact Htypes.
    + exact Hactual.
    + exact Hbound.
Qed.

Theorem selected_rekey_is_accepted_by_mapped_caller :
  forall map_result world site call winner,
    FiniteInvocationEvidence world site call winner ->
    MappedCallerAccepts
      (semantic_types world)
      (mapped_caller_results map_result world site)
      (map_result (arm_result winner)).
Proof.
  intros map_result world site call winner Hinv.
  unfold MappedCallerAccepts.
  exists (map_result (arm_result winner)).
  split.
  - eapply finite_invocation_rekey_result_in_mapped_caller.
    exact Hinv.
  - apply finite_machine_subtype_reflexive.
Qed.

Record FiniteStackLink
    (outer_site : FiniteSite)
    (outer_arm : Arm)
    (inner_site : FiniteSite) : Prop := {
  stack_selector_preserved :
    site_selector inner_site =
      site_selector outer_site;
  stack_generic_preserved :
    site_generic inner_site =
      site_generic outer_site;
  stack_arguments_are_outer_arm :
    site_argument_bounds inner_site =
      arm_parameters outer_arm;
  stack_result_is_outer_arm :
    site_result_bound inner_site =
      arm_result outer_arm
}.

Definition finite_mapped_accepts
    (map_result : TypeId -> TypeId)
    (world : SemanticWorld)
    (site : FiniteSite)
    (result : TypeId) : Prop :=
  MappedCallerAccepts
    (semantic_types world)
    (mapped_caller_results map_result world site)
    result.

Theorem finite_selected_rekey_accepted :
  forall map_result world site call winner,
    FiniteInvocationEvidence world site call winner ->
    finite_mapped_accepts
      map_result
      world
      site
      (map_result (arm_result winner)).
Proof.
  intros map_result world site call winner Hinv.
  unfold finite_mapped_accepts.
  eapply selected_rekey_is_accepted_by_mapped_caller.
  exact Hinv.
Qed.

Theorem finite_mapped_accepts_downward :
  forall map_result world site,
    SemanticWorldValid world ->
    forall actual bound,
      finite_machine_subtype
        (semantic_types world)
        actual
        bound ->
      finite_mapped_accepts
        map_result world site bound ->
      finite_mapped_accepts
        map_result world site actual.
Proof.
  intros map_result world site Hworld actual bound Hsub Haccept.
  unfold finite_mapped_accepts in *.
  eapply mapped_caller_accepts_downward.
  - exact Hworld.
  - exact Hsub.
  - exact Haccept.
Qed.

Theorem finite_stack_link_machine_key_equality :
  forall outer_site outer_arm inner_site,
    FiniteStackLink outer_site outer_arm inner_site ->
    machine_site_key inner_site =
      machine_selected_arm_key outer_site outer_arm.
Proof.
  intros outer_site outer_arm inner_site Hlink.
  destruct Hlink as
    [Hselector Hgeneric Harguments Hresult].
  destruct outer_site.
  destruct inner_site.
  simpl in *.
  subst.
  reflexivity.
Qed.

Theorem finite_stack_two_layer_result_chain :
  forall world outer_site outer_call outer_arm
         inner_site inner_call inner_arm,
    SemanticWorldValid world ->
    FiniteInvocationEvidence
      world outer_site outer_call outer_arm ->
    FiniteInvocationEvidence
      world inner_site inner_call inner_arm ->
    FiniteStackLink outer_site outer_arm inner_site ->
    finite_machine_subtype
      (semantic_types world)
      (arm_result inner_arm)
      (site_result_bound outer_site).
Proof.
  intros
    world outer_site outer_call outer_arm
    inner_site inner_call inner_arm
    Hworld Houter Hinner Hlink.
  right.
  eapply finite_two_layer_stack_result_refinement.
  - exact Hworld.
  - exact Houter.
  - exact Hinner.
  - exact (stack_result_is_outer_arm
      outer_site outer_arm inner_site Hlink).
Qed.

(**
  Concrete machine instantiation boundary.

  From FiniteInvocationEvidence we now obtain the abstract machine's
  SourceInvocation without an independent selection premise.

  From a concrete target resolve_call plus a retained broad target-route
  representation we obtain the machine's ProceedSelection, including both
  argument-pack and result refinement. The same evidence yields structural
  DirectSelection for the direct send, and the target result is below the
  Site result by composing target -> retained -> Site result bounds.

  A uniformly mapped source arm is converted into the abstract machine's
  MappedArmShape by machine_mapped_arm_key (MappedArmOf derivation; no Rekey
  lookup).

  From a FiniteStackLink we obtain literal machine-key equality:
      Site_inner = Arm_outer.

  The finite-alternative mapped caller acceptance predicate below is retained
  as the precision model of TypedInterceptionResultRepresentation.v. Under
  the ratified design the exposed caller is an ordinary site on the admitted
  exposed route set, so preservation uses ordinary Site evidence there
  (TypedInterceptionExposedSelection.v).
*)

End TypedInterceptionFiniteMachineBridge.
