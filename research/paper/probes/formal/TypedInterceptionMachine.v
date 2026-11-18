(**
  Fixed-world small-step mediation machine for arm- and site-indexed
  interception, aligned with the ratified dispatch suite (2026-11-16):
  interception.md, transformers.md, proxies.md section 3, soundness.md
  sections 1-6.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-ratified).

  This file is type-level. A handler instruction [HReturn r] returns a value
  whose exact runtime type is [r]; a target return of type [r] is a value the
  selected target arm can produce. Route selection is not defined here:
  [SourceInvocation] and [ProceedSelection] are evidence supplied by the
  shared typed-dispatch layer (see TypedInterceptionFiniteBridge.v and
  TypedInterceptionExposedSelection.v for the finite instantiation).

  One mediation event carries three call keys:

  * [event_site]    the caller's call key on the exposed surface;
  * [event_exposed] the arm selected in the admitted exposed route set
                    (the handler result bound);
  * [event_source]  the declared source arm whose contract Proceed retains.

  Plain interception is the case [event_exposed = event_source]
  (Invocation<S,Site,Arm>).  A transforming proxy is the case where the
  exposed arm is a [MappedArmShape] image of the source arm
  (Transformation<S,FA,FR,Site,ExposedArm>, ExposedArm::Source).  The
  machine itself never consults the mapping: there is no Rekey step
  (XFORM-NO-REKEY), and there is no finality input (FINAL-INHERITANCE-ONLY,
  PROXY-FINAL-MEDIATED): every stub entry runs the handler.

  A site is either proven ([Call<S>]: the event guarantees
  [Exposed.Result <: Site.Result] and delivery performs no check) or checked
  ([CallSite<S>]: no subtype fact is invented and delivery runs the outer
  boundary check, which may reject).

  Results proved here:

  * fixed_machine_preservation, fixed_machine_progress (TI-P4/TI-P5);
  * fixed_machine_strongly_normalizing, fixed_machine_terminates (every
    well-typed mediation reaches Delivered or BoundaryRejected);
  * delivered_result_within_site_and_arm (arm-contract integrity: the
    delivered value is inside the selected exposed arm AND the caller site);
  * proven_event_never_boundary_rejected (SOUND-PROVEN-NO-ROUTE-TYPEERROR
    analogue for mediation);
  * identity_handler_transparent[_proven] (TI-P7, fixed-world no-op
    transparency at the machine's observation level);
  * identity_program_typing / mapped_identity_requires_inclusion (a
    transformer cannot return the untransformed continuation result unless
    the mapped result already contains it).

  Live-world escaped Proceed belongs to TypedInterceptionLiveProceed.v and is
  not assumed here.
*)

From Coq Require Import List Arith Lia.
Import ListNotations.

Module TypedInterceptionMachine.

Section FixedSurfaceMachine.

Context {Ty Selector Generic : Type}.

Variable subtype : Ty -> Ty -> Prop.
Variable arguments_refine : list Ty -> list Ty -> Prop.

Hypothesis subtype_reflexive :
  forall t, subtype t t.

Hypothesis subtype_transitive :
  forall a b c,
    subtype a b ->
    subtype b c ->
    subtype a c.

Record CallKey : Type := {
  key_selector : Selector;
  key_generic : Generic;
  key_arguments : list Ty;
  key_result : Ty;
}.

(** TI-P1 construction result for a proven site. *)
Record SourceInvocation (site arm : CallKey) : Prop := {
  source_same_selector :
    key_selector site = key_selector arm;
  source_same_generic :
    key_generic site = key_generic arm;
  source_arm_result_refines_site :
    subtype (key_result arm) (key_result site);
}.

(** TI-P3: a fresh target send under a retained source-arm contract. *)
Record ProceedSelection (arm target : CallKey) : Prop := {
  proceed_same_selector :
    key_selector arm = key_selector target;
  proceed_same_generic :
    key_generic arm = key_generic target;
  proceed_target_arguments_refine_arm :
    arguments_refine
      (key_arguments target)
      (key_arguments arm);
  proceed_target_result_refines_arm :
    subtype (key_result target) (key_result arm);
}.

(**
  DirectSelection is the key relation of an ordinary direct send. It
  deliberately does not require target.arguments <: caller Site.arguments:
  static caller bounds and a runtime-selected overload domain can be
  incomparable while the exact runtime argument inhabits both. Exact argument
  admission belongs to the concrete dispatch bridge.
*)
Record DirectSelection (caller target : CallKey) : Prop := {
  direct_same_selector :
    key_selector caller = key_selector target;
  direct_same_generic :
    key_generic caller = key_generic target;
}.

(* ------------------------------------------------------------------ *)
(** * Mediation events *)

Inductive SiteMode : Type :=
| ProvenSite
| CheckedSite.

Record MediationEvent : Type := {
  event_mode : SiteMode;
  event_site : CallKey;
  event_exposed : CallKey;
  event_source : CallKey;

  event_site_exposed_selector :
    key_selector event_site = key_selector event_exposed;
  event_site_exposed_generic :
    key_generic event_site = key_generic event_exposed;
  event_exposed_source_selector :
    key_selector event_exposed = key_selector event_source;
  event_exposed_source_generic :
    key_generic event_exposed = key_generic event_source;

  (** INT-PROVEN-SITE-RESULT / XFORM-PROVEN-RESULT. Checked sites receive no
      invented subtype fact (INT-CHECKED-SITE-RESULT). *)
  event_proven_result :
    event_mode = ProvenSite ->
    subtype (key_result event_exposed) (key_result event_site);

  (** The hidden target was proven to satisfy the source surface at proxy
      creation (PROXY-TARGET-PROOF), so a target send under the source arm
      contract can be issued. *)
  event_target_available :
    exists target, ProceedSelection event_source target;
}.

Definition plain_event
    (mode : SiteMode)
    (site arm : CallKey)
    (Hselector : key_selector site = key_selector arm)
    (Hgeneric : key_generic site = key_generic arm)
    (Hproven :
      mode = ProvenSite ->
      subtype (key_result arm) (key_result site))
    (Htarget : exists target, ProceedSelection arm target)
    : MediationEvent :=
  {|
    event_mode := mode;
    event_site := site;
    event_exposed := arm;
    event_source := arm;
    event_site_exposed_selector := Hselector;
    event_site_exposed_generic := Hgeneric;
    event_exposed_source_selector := eq_refl;
    event_exposed_source_generic := eq_refl;
    event_proven_result := Hproven;
    event_target_available := Htarget
  |}.

Definition proven_plain_event
    (site arm : CallKey)
    (Hinv : SourceInvocation site arm)
    (Htarget : exists target, ProceedSelection arm target)
    : MediationEvent :=
  plain_event
    ProvenSite site arm
    (source_same_selector site arm Hinv)
    (source_same_generic site arm Hinv)
    (fun _ => source_arm_result_refines_site site arm Hinv)
    Htarget.

Definition IsPlainEvent (event : MediationEvent) : Prop :=
  event_exposed event = event_source event.

Theorem plain_event_is_plain :
  forall mode site arm Hselector Hgeneric Hproven Htarget,
    IsPlainEvent
      (plain_event mode site arm Hselector Hgeneric Hproven Htarget).
Proof.
  intros.
  reflexivity.
Qed.

Variable map_arguments : list Ty -> list Ty.
Variable map_result : Ty -> Ty.

(** MappedArmOf<S,FA,FR> derivation shape (XFORM-CORRESPONDENCE): exposed
    arguments are MapPack<Source.Arguments,FA>, exposed result is
    FR<Source.Result>, selector and fixed G are shared. *)
Record MappedArmShape (source exposed : CallKey) : Prop := {
  mapped_same_selector :
    key_selector source = key_selector exposed;
  mapped_same_generic :
    key_generic source = key_generic exposed;
  mapped_arguments_shape :
    key_arguments exposed = map_arguments (key_arguments source);
  mapped_result_shape :
    key_result exposed = map_result (key_result source);
}.

Definition mapped_event
    (mode : SiteMode)
    (site exposed source : CallKey)
    (Hshape : MappedArmShape source exposed)
    (Hselector : key_selector site = key_selector exposed)
    (Hgeneric : key_generic site = key_generic exposed)
    (Hproven :
      mode = ProvenSite ->
      subtype (key_result exposed) (key_result site))
    (Htarget : exists target, ProceedSelection source target)
    : MediationEvent :=
  {|
    event_mode := mode;
    event_site := site;
    event_exposed := exposed;
    event_source := source;
    event_site_exposed_selector := Hselector;
    event_site_exposed_generic := Hgeneric;
    event_exposed_source_selector :=
      eq_sym (mapped_same_selector source exposed Hshape);
    event_exposed_source_generic :=
      eq_sym (mapped_same_generic source exposed Hshape);
    event_proven_result := Hproven;
    event_target_available := Htarget
  |}.

Theorem mapped_event_handler_bound_is_mapped_source :
  forall mode site exposed source Hshape Hselector Hgeneric Hproven Htarget,
    key_result
      (event_exposed
        (mapped_event
          mode site exposed source Hshape
          Hselector Hgeneric Hproven Htarget))
    =
    map_result
      (key_result
        (event_source
          (mapped_event
            mode site exposed source Hshape
            Hselector Hgeneric Hproven Htarget))).
Proof.
  intros.
  simpl.
  exact (mapped_result_shape source exposed Hshape).
Qed.

(* ------------------------------------------------------------------ *)
(** * Handler programs *)

(** [HReturn r] returns a handler-constructed value of exact type [r];
    [HProceed] issues a fresh target send under the source arm contract
    (proceed() and proceed(with:) have the same type-level behaviour; an
    explicit forward(to:) has the same typing and differs only in authority,
    see TypedInterceptionAuthority.v); [HReturnLast] returns the last target
    result unchanged. *)
Inductive HandlerInstruction : Type :=
| HReturn : Ty -> HandlerInstruction
| HProceed : HandlerInstruction
| HReturnLast : HandlerInstruction.

(** Handler typing: every returned value is bounded by the selected exposed
    arm (INT-RETURN-ARM, TransformSend returns ExposedArm::Result); a
    continuation result is statically typed at the source arm result
    (proceed -> Arm::Result, proceed -> ExposedArm::Source::Result). *)
Inductive ProgramWellTyped
    (event : MediationEvent)
    : option Ty -> list HandlerInstruction -> Prop :=
| PWT_Return :
    forall last result,
      subtype result (key_result (event_exposed event)) ->
      ProgramWellTyped event last [HReturn result]
| PWT_Proceed :
    forall last rest,
      ProgramWellTyped
        event
        (Some (key_result (event_source event)))
        rest ->
      ProgramWellTyped event last (HProceed :: rest)
| PWT_ReturnLast :
    forall result,
      subtype result (key_result (event_exposed event)) ->
      ProgramWellTyped event (Some result) [HReturnLast].

Lemma program_last_refinement :
  forall event program actual declared,
    subtype actual declared ->
    ProgramWellTyped event (Some declared) program ->
    ProgramWellTyped event (Some actual) program.
Proof.
  intros event program actual declared Hactual Hprogram.
  inversion Hprogram; subst.
  - apply PWT_Return.
    assumption.
  - apply PWT_Proceed.
    assumption.
  - apply PWT_ReturnLast.
    eapply subtype_transitive; eassumption.
Qed.

(* ------------------------------------------------------------------ *)
(** * Control states and steps *)

Inductive Control : Type :=
| Stub :
    MediationEvent ->
    list HandlerInstruction ->
    Control
| Handler :
    MediationEvent ->
    list HandlerInstruction ->
    option Ty ->
    Control
| Target :
    MediationEvent ->
    list HandlerInstruction ->
    CallKey ->
    Control
| Returned :
    MediationEvent ->
    Ty ->
    Control
| Delivered :
    MediationEvent ->
    Ty ->
    Control
| BoundaryRejected :
    MediationEvent ->
    Ty ->
    Control.

(** Steps carry no static type checks: handler returns and proven delivery
    are unchecked, as in the VM (SOUND-PROVEN-SEND). The only runtime test is
    the outer checked-site boundary. A target return of type [r] below the
    selected target arm result is the base calculus' dispatch guarantee. *)
Inductive Step : Control -> Control -> Prop :=
| Step_StubEnter :
    forall event program,
      Step
        (Stub event program)
        (Handler event program None)
| Step_HandlerReturn :
    forall event last result,
      Step
        (Handler event [HReturn result] last)
        (Returned event result)
| Step_HandlerProceed :
    forall event last rest target,
      ProceedSelection (event_source event) target ->
      Step
        (Handler event (HProceed :: rest) last)
        (Target event rest target)
| Step_HandlerReturnLast :
    forall event result,
      Step
        (Handler event [HReturnLast] (Some result))
        (Returned event result)
| Step_TargetReturn :
    forall event rest target result,
      subtype result (key_result target) ->
      Step
        (Target event rest target)
        (Handler event rest (Some result))
| Step_DeliverProven :
    forall event result,
      event_mode event = ProvenSite ->
      Step
        (Returned event result)
        (Delivered event result)
| Step_DeliverChecked :
    forall event result,
      event_mode event = CheckedSite ->
      subtype result (key_result (event_site event)) ->
      Step
        (Returned event result)
        (Delivered event result)
| Step_RejectChecked :
    forall event result,
      event_mode event = CheckedSite ->
      ~ subtype result (key_result (event_site event)) ->
      Step
        (Returned event result)
        (BoundaryRejected event result).

Inductive WellTypedControl : Control -> Prop :=
| WT_Stub :
    forall event program,
      ProgramWellTyped event None program ->
      WellTypedControl (Stub event program)
| WT_Handler :
    forall event program last,
      ProgramWellTyped event last program ->
      WellTypedControl (Handler event program last)
| WT_Target :
    forall event rest target,
      ProceedSelection (event_source event) target ->
      ProgramWellTyped
        event
        (Some (key_result (event_source event)))
        rest ->
      WellTypedControl (Target event rest target)
| WT_Returned :
    forall event result,
      subtype result (key_result (event_exposed event)) ->
      WellTypedControl (Returned event result)
| WT_Delivered :
    forall event result,
      subtype result (key_result (event_exposed event)) ->
      subtype result (key_result (event_site event)) ->
      WellTypedControl (Delivered event result)
| WT_Rejected :
    forall event result,
      event_mode event = CheckedSite ->
      subtype result (key_result (event_exposed event)) ->
      ~ subtype result (key_result (event_site event)) ->
      WellTypedControl (BoundaryRejected event result).

Theorem fixed_machine_preservation :
  forall before after,
    WellTypedControl before ->
    Step before after ->
    WellTypedControl after.
Proof.
  intros before after Htyped Hstep.
  inversion Hstep; subst; inversion Htyped; subst.
  - (* stub entry *)
    apply WT_Handler.
    assumption.
  - (* handler return *)
    match goal with
    | Hprog : ProgramWellTyped _ _ [HReturn _] |- _ =>
        inversion Hprog; subst
    end.
    apply WT_Returned.
    assumption.
  - (* proceed *)
    match goal with
    | Hprog : ProgramWellTyped _ _ (HProceed :: _) |- _ =>
        inversion Hprog; subst
    end.
    apply WT_Target; assumption.
  - (* return last *)
    match goal with
    | Hprog : ProgramWellTyped _ _ [HReturnLast] |- _ =>
        inversion Hprog; subst
    end.
    apply WT_Returned.
    assumption.
  - (* target return *)
    apply WT_Handler.
    eapply program_last_refinement.
    + eapply subtype_transitive.
      * eassumption.
      * eapply proceed_target_result_refines_arm.
        eassumption.
    + assumption.
  - (* proven delivery: unchecked *)
    apply WT_Delivered.
    + assumption.
    + eapply subtype_transitive.
      * eassumption.
      * apply event_proven_result.
        assumption.
  - (* checked delivery *)
    apply WT_Delivered; assumption.
  - (* checked rejection *)
    apply WT_Rejected; assumption.
Qed.

(** Delivery at a checked site runs a runtime type test, so progress needs
    the subtype relation to be decidable. The finite bridge discharges this
    with its boolean subtype relation. *)
Hypothesis subtype_dec :
  forall actual expected,
    {subtype actual expected} + {~ subtype actual expected}.

Definition terminal (control : Control) : Prop :=
  match control with
  | Delivered _ _ => True
  | BoundaryRejected _ _ => True
  | _ => False
  end.

Theorem fixed_machine_progress :
  forall control,
    WellTypedControl control ->
    terminal control \/
    exists next, Step control next.
Proof.
  intros control Htyped.
  inversion Htyped; subst.
  - right.
    exists (Handler event program None).
    apply Step_StubEnter.
  - match goal with
    | Hprog : ProgramWellTyped _ _ _ |- _ =>
        inversion Hprog; subst
    end.
    + right.
      eexists.
      apply Step_HandlerReturn.
    + right.
      destruct (event_target_available event) as [target Htarget].
      eexists.
      apply Step_HandlerProceed.
      exact Htarget.
    + right.
      eexists.
      apply Step_HandlerReturnLast.
  - right.
    eexists.
    apply Step_TargetReturn.
    apply subtype_reflexive.
  - right.
    destruct (event_mode event) eqn:Hmode.
    + eexists.
      apply Step_DeliverProven.
      exact Hmode.
    + destruct
        (subtype_dec result (key_result (event_site event)))
        as [Haccept | Hreject].
      * eexists.
        apply Step_DeliverChecked; assumption.
      * eexists.
        apply Step_RejectChecked; assumption.
  - left.
    exact I.
  - left.
    exact I.
Qed.

Lemma terminal_has_no_step :
  forall control next,
    terminal control ->
    ~ Step control next.
Proof.
  intros control next Hterminal Hstep.
  destruct control; simpl in Hterminal;
    try contradiction;
    inversion Hstep.
Qed.

(* ------------------------------------------------------------------ *)
(** * Multi-step safety and termination *)

Inductive Steps : Control -> Control -> Prop :=
| Steps_refl :
    forall control,
      Steps control control
| Steps_step :
    forall control mid final,
      Step control mid ->
      Steps mid final ->
      Steps control final.

Theorem fixed_machine_multi_step_preservation :
  forall before after,
    WellTypedControl before ->
    Steps before after ->
    WellTypedControl after.
Proof.
  intros before after Htyped Hsteps.
  induction Hsteps as [control | control mid final Hstep _ IH].
  - exact Htyped.
  - apply IH.
    eapply fixed_machine_preservation; eassumption.
Qed.

Theorem fixed_machine_safety :
  forall before after,
    WellTypedControl before ->
    Steps before after ->
    terminal after \/ exists next, Step after next.
Proof.
  intros before after Htyped Hsteps.
  apply fixed_machine_progress.
  eapply fixed_machine_multi_step_preservation; eassumption.
Qed.

Definition control_measure (control : Control) : nat :=
  match control with
  | Stub _ program => 2 * length program + 3
  | Handler _ program _ => 2 * length program + 2
  | Target _ rest _ => 2 * length rest + 3
  | Returned _ _ => 1
  | Delivered _ _ => 0
  | BoundaryRejected _ _ => 0
  end.

Lemma step_decreases_measure :
  forall before after,
    Step before after ->
    control_measure after < control_measure before.
Proof.
  intros before after Hstep.
  inversion Hstep; subst; simpl; lia.
Qed.

Lemma bounded_controls_accessible :
  forall bound control,
    control_measure control < bound ->
    Acc (fun after before => Step before after) control.
Proof.
  induction bound as [| bound IH]; intros control Hbound.
  - lia.
  - constructor.
    intros next Hstep.
    apply IH.
    pose proof (step_decreases_measure control next Hstep).
    lia.
Qed.

(** No mediation event runs forever in the fixed world: handler programs are
    finite and every step consumes program or completes delivery. *)
Theorem fixed_machine_strongly_normalizing :
  forall control,
    Acc (fun after before => Step before after) control.
Proof.
  intros control.
  apply (bounded_controls_accessible (S (control_measure control))).
  lia.
Qed.

Theorem fixed_machine_terminates :
  forall control,
    WellTypedControl control ->
    exists final,
      Steps control final /\
      terminal final /\
      WellTypedControl final.
Proof.
  intros control.
  induction (fixed_machine_strongly_normalizing control)
    as [control _ IH].
  intros Htyped.
  destruct (fixed_machine_progress control Htyped)
    as [Hterminal | [next Hstep]].
  - exists control.
    split; [apply Steps_refl | split; assumption].
  - destruct
      (IH next Hstep
        (fixed_machine_preservation control next Htyped Hstep))
      as [final [Hsteps [Hterminal Hfinal]]].
    exists final.
    split.
    + eapply Steps_step; eassumption.
    + split; assumption.
Qed.

(* ------------------------------------------------------------------ *)
(** * Arm-contract integrity and proven-site safety *)

Definition control_event (control : Control) : MediationEvent :=
  match control with
  | Stub event _ => event
  | Handler event _ _ => event
  | Target event _ _ => event
  | Returned event _ => event
  | Delivered event _ => event
  | BoundaryRejected event _ => event
  end.

Lemma step_preserves_event :
  forall before after,
    Step before after ->
    control_event after = control_event before.
Proof.
  intros before after Hstep.
  inversion Hstep; subst; reflexivity.
Qed.

Lemma steps_preserve_event :
  forall before after,
    Steps before after ->
    control_event after = control_event before.
Proof.
  intros before after Hsteps.
  induction Hsteps as [control | control mid final Hstep _ IH].
  - reflexivity.
  - rewrite IH.
    apply step_preserves_event.
    exact Hstep.
Qed.

(** Every delivered value lies inside the selected exposed arm's result and
    inside the caller site's result, for proven and checked sites alike. *)
Theorem delivered_result_within_site_and_arm :
  forall event program event' result,
    WellTypedControl (Stub event program) ->
    Steps (Stub event program) (Delivered event' result) ->
    event' = event /\
    subtype result (key_result (event_exposed event)) /\
    subtype result (key_result (event_site event)).
Proof.
  intros event program event' result Htyped Hsteps.
  pose proof (steps_preserve_event _ _ Hsteps) as Hevent.
  simpl in Hevent.
  subst event'.
  pose proof
    (fixed_machine_multi_step_preservation _ _ Htyped Hsteps)
    as Hfinal.
  inversion Hfinal; subst.
  split; [reflexivity | split; assumption].
Qed.

(** A boundary rejection happens only at a checked site, and even then the
    rejected value is inside the selected exposed arm: the handler did not
    fabricate it, the caller's claimed result was wrong. *)
Theorem boundary_rejection_is_checked_and_within_arm :
  forall event program event' result,
    WellTypedControl (Stub event program) ->
    Steps (Stub event program) (BoundaryRejected event' result) ->
    event' = event /\
    event_mode event = CheckedSite /\
    subtype result (key_result (event_exposed event)) /\
    ~ subtype result (key_result (event_site event)).
Proof.
  intros event program event' result Htyped Hsteps.
  pose proof (steps_preserve_event _ _ Hsteps) as Hevent.
  simpl in Hevent.
  subst event'.
  pose proof
    (fixed_machine_multi_step_preservation _ _ Htyped Hsteps)
    as Hfinal.
  inversion Hfinal; subst.
  split; [reflexivity | split; [assumption | split; assumption]].
Qed.

Theorem proven_event_never_boundary_rejected :
  forall event program event' result,
    event_mode event = ProvenSite ->
    WellTypedControl (Stub event program) ->
    ~ Steps (Stub event program) (BoundaryRejected event' result).
Proof.
  intros event program event' result Hproven Htyped Hsteps.
  destruct
    (boundary_rejection_is_checked_and_within_arm
      event program event' result Htyped Hsteps)
    as [_ [Hchecked _]].
  rewrite Hproven in Hchecked.
  discriminate Hchecked.
Qed.

(** Total correctness of one proven mediation event: it terminates, and it
    terminates by delivering a value inside both the selected exposed arm and
    the caller site, without any runtime result check. *)
Theorem proven_event_delivers_within_arm :
  forall event program,
    event_mode event = ProvenSite ->
    ProgramWellTyped event None program ->
    exists result,
      Steps (Stub event program) (Delivered event result) /\
      subtype result (key_result (event_exposed event)) /\
      subtype result (key_result (event_site event)).
Proof.
  intros event program Hproven Hprogram.
  assert (Htyped : WellTypedControl (Stub event program))
    by (apply WT_Stub; exact Hprogram).
  destruct (fixed_machine_terminates _ Htyped)
    as [final [Hsteps [Hterminal _]]].
  destruct final; simpl in Hterminal; try contradiction.
  - destruct
      (delivered_result_within_site_and_arm
        event program m t Htyped Hsteps)
      as [Hevent [Harm Hsite]].
    subst m.
    exists t.
    split; [exact Hsteps | split; assumption].
  - exfalso.
    eapply proven_event_never_boundary_rejected; eassumption.
Qed.

(* ------------------------------------------------------------------ *)
(** * Identity transparency (TI-P7) and continuation-result leakage *)

Definition identity_program : list HandlerInstruction :=
  [HProceed; HReturnLast].

(** Results observable from the direct, unmediated target send of the same
    operation in the same fixed world. *)
Definition DirectTargetResult
    (event : MediationEvent)
    (result : Ty) : Prop :=
  exists target,
    ProceedSelection (event_source event) target /\
    subtype result (key_result target).

Theorem identity_program_typing :
  forall event,
    ProgramWellTyped event None identity_program <->
    subtype
      (key_result (event_source event))
      (key_result (event_exposed event)).
Proof.
  intros event.
  unfold identity_program.
  split.
  - intros Hprogram.
    inversion Hprogram; subst.
    match goal with
    | Hrest : ProgramWellTyped _ _ [HReturnLast] |- _ =>
        inversion Hrest; subst
    end.
    assumption.
  - intros Hinclusion.
    apply PWT_Proceed.
    apply PWT_ReturnLast.
    exact Hinclusion.
Qed.

Corollary identity_program_well_typed_plain :
  forall event,
    IsPlainEvent event ->
    ProgramWellTyped event None identity_program.
Proof.
  intros event Hplain.
  apply identity_program_typing.
  unfold IsPlainEvent in Hplain.
  rewrite Hplain.
  apply subtype_reflexive.
Qed.

(** A transformer cannot hand the continuation result back unmapped: the
    identity program is typable for a mapped event only when the source
    result is already below FR<source result>. *)
Corollary mapped_identity_requires_inclusion :
  forall mode site exposed source Hshape Hselector Hgeneric Hproven Htarget,
    ProgramWellTyped
      (mapped_event
        mode site exposed source Hshape
        Hselector Hgeneric Hproven Htarget)
      None identity_program ->
    subtype (key_result source) (map_result (key_result source)).
Proof.
  intros mode site exposed source Hshape Hselector Hgeneric Hproven Htarget
    Hprogram.
  apply identity_program_typing in Hprogram.
  simpl in Hprogram.
  rewrite (mapped_result_shape source exposed Hshape) in Hprogram.
  exact Hprogram.
Qed.

Ltac invert_one_step :=
  match goal with
  | H : Step _ _ |- _ => inversion H; subst; clear H
  end.

Ltac invert_one_steps :=
  match goal with
  | H : Steps _ _ |- _ => inversion H; subst; clear H
  end.

(** TI-P7 at the machine's observation level: the values an identity
    handler returns are exactly the values the direct target send returns. *)
Theorem identity_handler_transparent :
  forall event result,
    Steps (Stub event identity_program) (Returned event result) <->
    DirectTargetResult event result.
Proof.
  intros event result.
  unfold identity_program, DirectTargetResult.
  split.
  - intros Hsteps.
    repeat (first [invert_one_step | invert_one_steps]).
    eexists.
    split; eassumption.
  - intros [target [Hselection Hresult]].
    eapply Steps_step; [apply Step_StubEnter |].
    eapply Steps_step; [apply Step_HandlerProceed; exact Hselection |].
    eapply Steps_step; [apply Step_TargetReturn; exact Hresult |].
    eapply Steps_step; [apply Step_HandlerReturnLast |].
    apply Steps_refl.
Qed.

Theorem identity_handler_transparent_proven :
  forall event result,
    event_mode event = ProvenSite ->
    Steps (Stub event identity_program) (Delivered event result) <->
    DirectTargetResult event result.
Proof.
  intros event result Hproven.
  unfold identity_program, DirectTargetResult.
  split.
  - intros Hsteps.
    repeat (first [invert_one_step | invert_one_steps]);
      try congruence.
    eexists.
    split; eassumption.
  - intros [target [Hselection Hresult]].
    eapply Steps_step; [apply Step_StubEnter |].
    eapply Steps_step; [apply Step_HandlerProceed; exact Hselection |].
    eapply Steps_step; [apply Step_TargetReturn; exact Hresult |].
    eapply Steps_step; [apply Step_HandlerReturnLast |].
    eapply Steps_step; [apply Step_DeliverProven; exact Hproven |].
    apply Steps_refl.
Qed.

(**
  Scope notes:

  * SourceInvocation is the TI-P1 construction result; this file does not
    axiomatize which arm is selected. The finite bridges supply least-arm
    evidence from FiniteDispatchCore.
  * MappedArmShape is the MappedArmOf derivation boundary. The exposed arm is
    selected in the admitted exposed route set; it is never obtained by
    mapping the caller Site (TI-N1) or by a reverse Rekey search.
  * ProceedSelection is the TI-P3 target-reselection premise.
  * There is no finality branch. The previous revision's
    [final_direct_progress] premise quantified over all contracts and,
    in any model with a final arm and a caller that does not accept its
    direct result, forced finality to be empty; it is gone together with the
    bypass rule it supported.
  * Escaped/live Proceed is intentionally absent.
*)

End FixedSurfaceMachine.

End TypedInterceptionMachine.
