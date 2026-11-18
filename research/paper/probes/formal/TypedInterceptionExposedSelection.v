(**
  Finite instantiation of exposed-arm selection for transforming proxies and
  of the ratified mediation machine (TypedInterceptionMachine.v).

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-ratified).

  Ratified rules modelled (transformers.md, soundness.md section 6):

  * XFORM-UNIFORM / XFORM-CORRESPONDENCE: every source arm (P1..Pn) -> R is
    mapped to one exposed arm (FA P1..FA Pn) -> FR R; the derivation, not a
    structural search, records which source arm an exposed arm came from.
  * SOUND-XFORM-EXPOSED-SELECT: the VM selects in the admitted exposed route
    set. It never preselects a source arm from mapped caller values.
  * XFORM-PROVEN-RESULT: for a proven exposed Site, ExposedArm.Result <:
    Site.Result follows from ordinary selection in the exposed route set.
  * XFORM-PROCEED-SOURCE: Proceed retains ExposedArm::Source.

  Results:

  * select_arms_natural: least-arm selection commutes with any arm map that
    preserves admission and the domain order.
  * result_only_exposed_selection_is_mapped_source_selection: for FA = id the
    exposed arm the VM selects is exactly the FR-image of the source arm the
    unmediated call would select. The previous revision's result-only
    "Rekey<Arm,T>" is therefore the ratified ExposedArm, obtained by
    selection rather than by a lookup.
  * exposed_selected_arm_has_source / finite_transformation_theorem: the
    selected exposed arm has a derivation source arm A with
    E.Arguments = map FA A.Arguments, E.Result = FR A.Result, and
    E.Result <: Site.Result for a checked exposed site.
  * finite_plain_event_*, finite_mapped_event_*: instantiate the mediation
    machine with FiniteDispatchCore evidence and discharge all machine
    premises (reflexivity, transitivity, decidability, target availability),
    so total correctness holds with no residual hypothesis beyond finite
    world validity.
*)

From Coq Require Import List Arith Bool.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionMachine.
Require Import TypedInterceptionFiniteBridge.
Require Import TypedInterceptionFiniteMachineBridge.

Import TypedInterceptionFiniteBridge.TypedInterceptionFiniteBridge.
Import TypedInterceptionFiniteMachineBridge.TypedInterceptionFiniteMachineBridge.

Module TypedInterceptionExposedSelection.

(* ------------------------------------------------------------------ *)
(** * Uniform arm mapping *)

Definition uniform_map_arm
    (map_parameter map_result : TypeId -> TypeId)
    (arm : Arm) : Arm :=
  {|
    arm_id := arm_id arm;
    arm_parameters := map map_parameter (arm_parameters arm);
    arm_result := map_result (arm_result arm);
    arm_binding := arm_binding arm
  |}.

Definition map_selection
    (map_arm : Arm -> Arm)
    (selection : Selection) : Selection :=
  match selection with
  | Selected winner => Selected (map_arm winner)
  | Miss => Miss
  | Ambiguous => Ambiguous
  end.

(* ------------------------------------------------------------------ *)
(** * Selection naturality *)

Section SelectionNaturality.

Variable g : FiniteTypes.
Variable map_arm : Arm -> Arm.
Variables source_call exposed_call : ExactCall.

Hypothesis map_arm_admission :
  forall arm,
    arm_admitsb g exposed_call (map_arm arm) =
    arm_admitsb g source_call arm.

Hypothesis map_arm_order :
  forall left right,
    arm_leqb g (map_arm left) (map_arm right) =
    arm_leqb g left right.

Lemma admitting_arms_natural :
  forall arms,
    admitting_arms g exposed_call (map map_arm arms) =
    map map_arm (admitting_arms g source_call arms).
Proof.
  intros arms.
  unfold admitting_arms.
  induction arms as [| arm rest IH]; simpl.
  - reflexivity.
  - rewrite map_arm_admission.
    destruct (arm_admitsb g source_call arm); simpl; rewrite IH; reflexivity.
Qed.

Lemma least_amongb_natural :
  forall arms candidate,
    least_amongb g (map map_arm arms) (map_arm candidate) =
    least_amongb g arms candidate.
Proof.
  intros arms candidate.
  unfold least_amongb.
  induction arms as [| arm rest IH]; simpl.
  - reflexivity.
  - rewrite map_arm_order.
    rewrite IH.
    reflexivity.
Qed.

Lemma least_arms_natural :
  forall arms,
    least_arms g (map map_arm arms) =
    map map_arm (least_arms g arms).
Proof.
  intros arms.
  unfold least_arms.
  assert (Hfilter :
    forall candidates,
      filter (least_amongb g (map map_arm arms)) (map map_arm candidates) =
      map map_arm (filter (least_amongb g arms) candidates)).
  {
    induction candidates as [| candidate rest IH]; simpl.
    - reflexivity.
    - rewrite least_amongb_natural.
      destruct (least_amongb g arms candidate); simpl; rewrite IH;
        reflexivity.
  }
  apply Hfilter.
Qed.

Theorem select_arms_natural :
  forall arms,
    select_arms g exposed_call (map map_arm arms) =
    map_selection map_arm (select_arms g source_call arms).
Proof.
  intros arms.
  unfold select_arms.
  cbv zeta.
  rewrite admitting_arms_natural.
  rewrite least_arms_natural.
  destruct (admitting_arms g source_call arms) as [| first rest].
  - reflexivity.
  - destruct (least_arms g (first :: rest))
      as [| winner [| second tail]];
      reflexivity.
Qed.

End SelectionNaturality.

(** Result-only mapping (FA = id) preserves admission and domain order, so
    selecting in the exposed set selects the image of the source winner. *)
Theorem result_only_exposed_selection_is_mapped_source_selection :
  forall g call map_result arms,
    select_arms g call
      (map (uniform_map_arm (fun t => t) map_result) arms)
    =
    map_selection
      (uniform_map_arm (fun t => t) map_result)
      (select_arms g call arms).
Proof.
  intros g call map_result arms.
  apply select_arms_natural.
  - intros arm.
    unfold arm_admitsb.
    simpl.
    rewrite map_id.
    reflexivity.
  - intros left right.
    unfold arm_leqb.
    simpl.
    rewrite !map_id.
    reflexivity.
Qed.

Corollary result_only_exposed_winner_has_mapped_result :
  forall g call map_result arms winner,
    select_arms g call arms = Selected winner ->
    select_arms g call
      (map (uniform_map_arm (fun t => t) map_result) arms)
    = Selected (uniform_map_arm (fun t => t) map_result winner) /\
    arm_result (uniform_map_arm (fun t => t) map_result winner) =
      map_result (arm_result winner) /\
    arm_parameters (uniform_map_arm (fun t => t) map_result winner) =
      arm_parameters winner.
Proof.
  intros g call map_result arms winner Hselected.
  rewrite result_only_exposed_selection_is_mapped_source_selection.
  rewrite Hselected.
  simpl.
  rewrite map_id.
  repeat split.
Qed.

(* ------------------------------------------------------------------ *)
(** * Exposed-arm provenance *)

(** The derivation that formed an exposed route entry from a source entry
    (MappedArmOf provenance is retained, not recomputed). *)
Record ExposedEntryDerivation
    (map_parameter map_result : TypeId -> TypeId)
    (source_entry exposed_entry : RouteEntry) : Prop := {
  derived_selector :
    route_selector exposed_entry = route_selector source_entry;
  derived_arms :
    route_arms exposed_entry =
      map (uniform_map_arm map_parameter map_result)
        (route_arms source_entry)
}.

Theorem exposed_selected_arm_has_source :
  forall map_parameter map_result exposed_world call exposed
         source_entry exposed_entry,
    resolve_call exposed_world call = Selected exposed ->
    exact_entry
      (semantic_routes exposed_world)
      (call_receiver call)
      (call_selector call)
    = Some exposed_entry ->
    ExposedEntryDerivation
      map_parameter map_result source_entry exposed_entry ->
    exists source,
      In source (route_arms source_entry) /\
      exposed = uniform_map_arm map_parameter map_result source.
Proof.
  intros map_parameter map_result exposed_world call exposed
    source_entry exposed_entry Hresolve Hentry Hderived.
  destruct (resolve_call_selected_entry exposed_world call exposed Hresolve)
    as [entry [Hexact [_ [_ [_ Hselect]]]]].
  rewrite Hentry in Hexact.
  inversion Hexact; subst entry.
  pose proof
    (select_arms_selected_least
      (semantic_types exposed_world) call
      (route_arms exposed_entry) exposed Hselect)
    as Hleast.
  destruct Hleast as [Hin _].
  rewrite (derived_arms _ _ _ _ Hderived) in Hin.
  apply in_map_iff in Hin as [source [Hmapped Hsource]].
  exists source.
  split.
  - exact Hsource.
  - symmetry.
    exact Hmapped.
Qed.

(** SOUND-XFORM-EXPOSED-SELECT + XFORM-PROVEN-RESULT in the finite model.
    The exposed world is independently admitted (XFORM-ADMITTED is the
    [SemanticWorldValid] premise used by the site check). *)
Theorem finite_transformation_theorem :
  forall map_parameter map_result exposed_world exposed_site call
         source_entry exposed_entry,
    site_checkedb exposed_world exposed_site = true ->
    In call (site_domain exposed_world exposed_site) ->
    exact_entry
      (semantic_routes exposed_world)
      (call_receiver call)
      (call_selector call)
    = Some exposed_entry ->
    ExposedEntryDerivation
      map_parameter map_result source_entry exposed_entry ->
    exists exposed source,
      FiniteInvocationEvidence exposed_world exposed_site call exposed /\
      In source (route_arms source_entry) /\
      exposed = uniform_map_arm map_parameter map_result source /\
      arm_parameters exposed = map map_parameter (arm_parameters source) /\
      arm_result exposed = map_result (arm_result source) /\
      subtypeb
        (semantic_types exposed_world)
        (arm_result exposed)
        (site_result_bound exposed_site)
      = true.
Proof.
  intros map_parameter map_result exposed_world exposed_site call
    source_entry exposed_entry Hchecked Hin Hentry Hderived.
  destruct
    (checked_site_constructs_finite_invocation
      exposed_world exposed_site call Hchecked Hin)
    as [exposed Hinv].
  destruct
    (exposed_selected_arm_has_source
      map_parameter map_result exposed_world call exposed
      source_entry exposed_entry
      (invocation_resolves_selected_arm _ _ _ _ Hinv)
      Hentry Hderived)
    as [source [Hsource Hmapped]].
  exists exposed, source.
  split; [exact Hinv |].
  split; [exact Hsource |].
  split; [exact Hmapped |].
  split; [subst exposed; reflexivity |].
  split; [subst exposed; reflexivity |].
  exact (invocation_selected_result_refines_site _ _ _ _ Hinv).
Qed.

(* ------------------------------------------------------------------ *)
(** * Machine instantiation *)

Lemma finite_machine_subtype_dec :
  forall g actual expected,
    {finite_machine_subtype g actual expected} +
    {~ finite_machine_subtype g actual expected}.
Proof.
  intros g actual expected.
  unfold finite_machine_subtype.
  destruct (Nat.eq_dec actual expected) as [Heq | Hneq].
  - left.
    left.
    exact Heq.
  - destruct (subtypeb g actual expected) eqn:Hsub.
    + left.
      right.
      reflexivity.
    + right.
      intros [Heq | Htrue].
      * contradiction.
      * discriminate Htrue.
Defined.

Section FiniteMediation.

Variable g : FiniteTypes.
Hypothesis g_valid : finite_types_validb g = true.

Definition fsub : TypeId -> TypeId -> Prop :=
  finite_machine_subtype g.

Definition fargs : list TypeId -> list TypeId -> Prop :=
  finite_machine_arguments_refine g.

Definition FEvent : Type :=
  @TypedInterceptionMachine.MediationEvent
    TypeId SelectorId GenericId fsub fargs.

Definition FControl : Type :=
  @TypedInterceptionMachine.Control
    TypeId SelectorId GenericId fsub fargs.

Definition FStub
    (event : FEvent)
    (program : list (@TypedInterceptionMachine.HandlerInstruction TypeId))
    : FControl :=
  @TypedInterceptionMachine.Stub
    TypeId SelectorId GenericId fsub fargs event program.

Definition FDelivered (event : FEvent) (result : TypeId) : FControl :=
  @TypedInterceptionMachine.Delivered
    TypeId SelectorId GenericId fsub fargs event result.

Definition FSteps : FControl -> FControl -> Prop :=
  @TypedInterceptionMachine.Steps
    TypeId SelectorId GenericId fsub fargs.

Definition FProgramWellTyped
    (event : FEvent)
    (program : list (@TypedInterceptionMachine.HandlerInstruction TypeId))
    : Prop :=
  @TypedInterceptionMachine.ProgramWellTyped
    TypeId SelectorId GenericId fsub fargs event None program.

Lemma fsub_reflexive : forall t, fsub t t.
Proof.
  exact (finite_machine_subtype_reflexive g).
Qed.

Lemma fsub_transitive :
  forall a b c, fsub a b -> fsub b c -> fsub a c.
Proof.
  exact (finite_machine_subtype_transitive g g_valid).
Qed.

Lemma fsub_dec :
  forall actual expected,
    {fsub actual expected} + {~ fsub actual expected}.
Proof.
  exact (finite_machine_subtype_dec g).
Defined.

Lemma finite_source_invocation_in :
  forall world site call arm,
    semantic_types world = g ->
    FiniteInvocationEvidence world site call arm ->
    @TypedInterceptionMachine.SourceInvocation
      TypeId SelectorId GenericId fsub
      (machine_site_key site)
      (machine_selected_arm_key site arm).
Proof.
  intros world site call arm Htypes Hinv.
  unfold fsub.
  rewrite <- Htypes.
  eapply finite_invocation_to_machine_source.
  exact Hinv.
Qed.

Lemma finite_proceed_selection_in :
  forall world site retained target call,
    semantic_types world = g ->
    FiniteProceedEvidence world site retained target call ->
    exists target_key,
      @TypedInterceptionMachine.ProceedSelection
        TypeId SelectorId GenericId fsub fargs
        (machine_selected_arm_key site retained)
        target_key.
Proof.
  intros world site retained target call Htypes Hproceed.
  exists (machine_selected_arm_key site target).
  unfold fsub, fargs.
  rewrite <- Htypes.
  eapply finite_proceed_to_machine_selection.
  exact Hproceed.
Qed.

(** Plain interception event built from finite TI-P1/TI-P3 evidence. *)
Definition finite_plain_event
    (site : FiniteSite)
    (arm : Arm)
    (Hinv :
      @TypedInterceptionMachine.SourceInvocation
        TypeId SelectorId GenericId fsub
        (machine_site_key site)
        (machine_selected_arm_key site arm))
    (Htarget :
      exists target_key,
        @TypedInterceptionMachine.ProceedSelection
          TypeId SelectorId GenericId fsub fargs
          (machine_selected_arm_key site arm)
          target_key)
    : FEvent :=
  @TypedInterceptionMachine.proven_plain_event
    TypeId SelectorId GenericId fsub fargs
    (machine_site_key site)
    (machine_selected_arm_key site arm)
    Hinv Htarget.

Lemma finite_mapped_shape :
  forall map_parameter map_result exposed_site source_site exposed source,
    exposed = uniform_map_arm map_parameter map_result source ->
    site_selector exposed_site = site_selector source_site ->
    site_generic exposed_site = site_generic source_site ->
    @TypedInterceptionMachine.MappedArmShape
      TypeId SelectorId GenericId
      (map map_parameter) map_result
      (machine_selected_arm_key source_site source)
      (machine_selected_arm_key exposed_site exposed).
Proof.
  intros map_parameter map_result exposed_site source_site exposed source
    Hmapped Hselector Hgeneric.
  subst exposed.
  constructor; simpl.
  - symmetry.
    exact Hselector.
  - symmetry.
    exact Hgeneric.
  - reflexivity.
  - reflexivity.
Qed.

(** Transforming-proxy event: Site and ExposedArm on the exposed surface,
    Proceed under ExposedArm::Source on the source surface. *)
Definition finite_mapped_event
    (map_parameter map_result : TypeId -> TypeId)
    (exposed_site source_site : FiniteSite)
    (exposed source : Arm)
    (Hmapped : exposed = uniform_map_arm map_parameter map_result source)
    (Hselector : site_selector exposed_site = site_selector source_site)
    (Hgeneric : site_generic exposed_site = site_generic source_site)
    (Hinv :
      @TypedInterceptionMachine.SourceInvocation
        TypeId SelectorId GenericId fsub
        (machine_site_key exposed_site)
        (machine_selected_arm_key exposed_site exposed))
    (Htarget :
      exists target_key,
        @TypedInterceptionMachine.ProceedSelection
          TypeId SelectorId GenericId fsub fargs
          (machine_selected_arm_key source_site source)
          target_key)
    : FEvent :=
  @TypedInterceptionMachine.mapped_event
    TypeId SelectorId GenericId fsub fargs
    (map map_parameter) map_result
    TypedInterceptionMachine.ProvenSite
    (machine_site_key exposed_site)
    (machine_selected_arm_key exposed_site exposed)
    (machine_selected_arm_key source_site source)
    (finite_mapped_shape
      map_parameter map_result exposed_site source_site exposed source
      Hmapped Hselector Hgeneric)
    eq_refl
    eq_refl
    (fun _ =>
      TypedInterceptionMachine.source_arm_result_refines_site
        fsub _ _ Hinv)
    Htarget.

Theorem finite_mapped_event_bound :
  forall map_parameter map_result exposed_site source_site exposed source
         Hmapped Hselector Hgeneric Hinv Htarget,
    TypedInterceptionMachine.key_result
      (TypedInterceptionMachine.event_exposed
        fsub fargs
        (finite_mapped_event
          map_parameter map_result exposed_site source_site exposed source
          Hmapped Hselector Hgeneric Hinv Htarget))
    = map_result (arm_result source).
Proof.
  intros.
  simpl.
  subst exposed.
  reflexivity.
Qed.

(** Total correctness of a finite plain interception event. *)
Theorem finite_plain_event_delivers_within_arm :
  forall site arm Hinv Htarget program,
    FProgramWellTyped (finite_plain_event site arm Hinv Htarget) program ->
    exists result,
      FSteps
        (FStub (finite_plain_event site arm Hinv Htarget) program)
        (FDelivered (finite_plain_event site arm Hinv Htarget) result) /\
      fsub result (arm_result arm) /\
      fsub result (site_result_bound site).
Proof.
  intros site arm Hinv Htarget program Hprogram.
  exact
    (TypedInterceptionMachine.proven_event_delivers_within_arm
      fsub fargs fsub_reflexive fsub_transitive fsub_dec
      (finite_plain_event site arm Hinv Htarget) program
      eq_refl Hprogram).
Qed.

(** Total correctness of a finite transforming event: the delivered value is
    inside FR<Source.Result> and the exposed caller Site, unchecked. *)
Theorem finite_mapped_event_delivers_within_arm :
  forall map_parameter map_result exposed_site source_site exposed source
         Hmapped Hselector Hgeneric Hinv Htarget program,
    FProgramWellTyped
      (finite_mapped_event
        map_parameter map_result exposed_site source_site exposed source
        Hmapped Hselector Hgeneric Hinv Htarget)
      program ->
    exists result,
      FSteps
        (FStub
          (finite_mapped_event
            map_parameter map_result exposed_site source_site exposed source
            Hmapped Hselector Hgeneric Hinv Htarget)
          program)
        (FDelivered
          (finite_mapped_event
            map_parameter map_result exposed_site source_site exposed source
            Hmapped Hselector Hgeneric Hinv Htarget)
          result) /\
      fsub result (map_result (arm_result source)) /\
      fsub result (site_result_bound exposed_site).
Proof.
  intros map_parameter map_result exposed_site source_site exposed source
    Hmapped Hselector Hgeneric Hinv Htarget program Hprogram.
  destruct
    (TypedInterceptionMachine.proven_event_delivers_within_arm
      fsub fargs fsub_reflexive fsub_transitive fsub_dec
      (finite_mapped_event
        map_parameter map_result exposed_site source_site exposed source
        Hmapped Hselector Hgeneric Hinv Htarget)
      program eq_refl Hprogram)
    as [result [Hsteps [Harm Hsite]]].
  exists result.
  split; [exact Hsteps |].
  split.
  - rewrite <- (finite_mapped_event_bound
      map_parameter map_result exposed_site source_site exposed source
      Hmapped Hselector Hgeneric Hinv Htarget).
    exact Harm.
  - exact Hsite.
Qed.

(** TI-P7 for a finite plain event: the identity handler is well typed and
    delivers exactly the direct target results. *)
Theorem finite_identity_handler_transparent :
  forall site arm Hinv Htarget result,
    FProgramWellTyped
      (finite_plain_event site arm Hinv Htarget)
      TypedInterceptionMachine.identity_program /\
    (FSteps
      (FStub
        (finite_plain_event site arm Hinv Htarget)
        TypedInterceptionMachine.identity_program)
      (FDelivered (finite_plain_event site arm Hinv Htarget) result)
    <->
    TypedInterceptionMachine.DirectTargetResult
      fsub fargs
      (finite_plain_event site arm Hinv Htarget)
      result).
Proof.
  intros site arm Hinv Htarget result.
  split.
  - apply
      (TypedInterceptionMachine.identity_program_well_typed_plain
        fsub fargs fsub_reflexive).
    reflexivity.
  - exact
      (TypedInterceptionMachine.identity_handler_transparent_proven
        fsub fargs
        (finite_plain_event site arm Hinv Htarget)
        result eq_refl).
Qed.

End FiniteMediation.

End TypedInterceptionExposedSelection.
