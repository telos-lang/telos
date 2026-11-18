(**
  Operational form of TI-N1: a site-only handler bound breaks the unchecked
  proven delivery step of the mediation machine.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-ratified).

  TypedInterceptionCharacterization.v proves the order-level statement
  (F(join Ri) is not below join F(Ri) for F = Dual). This file replays it in
  TypedInterceptionMachine.v, instantiated with the same closed DualInstance
  model:

  * source surface: build(Expr) -> ExprOut, build(Stmt) -> StmtOut;
  * transforming proxy with FA = id, FR = Dual (T * T, covariant, so the
    mapped surface is admitted: XFORM-ADMISSION-TRIVIAL);
  * proven exposed caller with argument Expr | Stmt, whose static result is
    the coverage result of the exposed route set, Dual ExprOut | Dual StmtOut;
  * runtime selection picks the Expr arm.

  The site-only rule bounds the handler by FR(source Site result) =
  Dual(ExprOut | StmtOut). The handler program [HReturn {mixed}] satisfies
  that bound. The arm-indexed machine rejects the program; run anyway, the
  machine delivers the mixed pair to the proven caller without a check, and
  the pair is outside the caller's static result. The site-only bound also
  cannot be the handler bound of any proven event at this site, because the
  event invariant Exposed.Result <: Site.Result fails for it.
*)

From Coq Require Import List.
Import ListNotations.

Require Import TypedInterceptionMachine.
Require Import TypedInterceptionCharacterization.

Module TypedInterceptionSiteOnlyMachine.

Definition MTy : Type := DualInstance.Ty.

Definition msub : MTy -> MTy -> Prop := DualInstance.sub.

Definition margs : list MTy -> list MTy -> Prop := fun _ _ => True.

Definition key
    (arguments : list MTy)
    (result : MTy)
    : @TypedInterceptionMachine.CallKey MTy unit unit :=
  {|
    TypedInterceptionMachine.key_selector := tt;
    TypedInterceptionMachine.key_generic := tt;
    TypedInterceptionMachine.key_arguments := arguments;
    TypedInterceptionMachine.key_result := result
  |}.

(** Source declared arm build(Expr) -> ExprOut. *)
Definition source_arm := key [DualInstance.ExprT] DualInstance.ExprOut.

(** Selected exposed arm build(Expr) -> Dual ExprOut. *)
Definition exposed_arm :=
  key [DualInstance.ExprT] (DualInstance.Dual DualInstance.ExprOut).

(** Exposed caller site: argument Expr | Stmt, result computed by coverage of
    the exposed route set. *)
Definition exposed_site_result : MTy :=
  armwise_envelope
    DualInstance.join DualInstance.Dual DualInstance.branch_results.

Definition exposed_site :=
  key
    [DualInstance.join [DualInstance.ExprT; DualInstance.StmtT]]
    exposed_site_result.

(** The source-surface Site result the site-only rule maps through FR. *)
Definition source_site_result : MTy :=
  DualInstance.join DualInstance.branch_results.

Definition site_only_bound : MTy :=
  DualInstance.Dual source_site_result.

Lemma example_shape :
  @TypedInterceptionMachine.MappedArmShape
    MTy unit unit (fun arguments => arguments) DualInstance.Dual
    source_arm exposed_arm.
Proof.
  constructor; reflexivity.
Qed.

Lemma example_exposed_below_site :
  msub (DualInstance.Dual DualInstance.ExprOut) exposed_site_result.
Proof.
  unfold exposed_site_result, armwise_envelope.
  apply DualInstance.join_upper.
  simpl.
  left.
  reflexivity.
Qed.

Lemma example_target_available :
  exists target,
    @TypedInterceptionMachine.ProceedSelection
      MTy unit unit msub margs source_arm target.
Proof.
  exists source_arm.
  constructor.
  - reflexivity.
  - reflexivity.
  - exact I.
  - apply DualInstance.sub_refl.
Qed.

Definition example_event :
    @TypedInterceptionMachine.MediationEvent MTy unit unit msub margs :=
  @TypedInterceptionMachine.mapped_event
    MTy unit unit msub margs
    (fun arguments => arguments) DualInstance.Dual
    TypedInterceptionMachine.ProvenSite
    exposed_site exposed_arm source_arm
    example_shape
    eq_refl
    eq_refl
    (fun _ => example_exposed_below_site)
    example_target_available.

Definition MixedT : MTy := fun v => v = DualInstance.mixed.

Definition mixed_program :
    list (@TypedInterceptionMachine.HandlerInstruction MTy) :=
  [TypedInterceptionMachine.HReturn MixedT].

Lemma site_only_bound_admits_mixed :
  msub MixedT site_only_bound.
Proof.
  intros v Hv.
  unfold MixedT in Hv.
  subst v.
  exact DualInstance.mixed_in_site_image.
Qed.

Lemma arm_bound_rejects_mixed :
  ~ msub MixedT (DualInstance.Dual DualInstance.ExprOut).
Proof.
  intros Hsub.
  specialize (Hsub DualInstance.mixed eq_refl).
  destruct Hsub as [x [y [Hpair [_ Hy]]]].
  unfold DualInstance.mixed in Hpair.
  inversion Hpair; subst x y.
  discriminate Hy.
Qed.

Lemma mixed_program_ill_typed :
  ~ @TypedInterceptionMachine.ProgramWellTyped
      MTy unit unit msub margs example_event None mixed_program.
Proof.
  intros Hprogram.
  inversion Hprogram; subst.
  apply arm_bound_rejects_mixed.
  assumption.
Qed.

Lemma mixed_program_delivered_unchecked :
  @TypedInterceptionMachine.Steps
    MTy unit unit msub margs
    (TypedInterceptionMachine.Stub msub margs example_event mixed_program)
    (TypedInterceptionMachine.Delivered msub margs example_event MixedT).
Proof.
  eapply TypedInterceptionMachine.Steps_step.
  { apply TypedInterceptionMachine.Step_StubEnter. }
  eapply TypedInterceptionMachine.Steps_step.
  { apply TypedInterceptionMachine.Step_HandlerReturn. }
  eapply TypedInterceptionMachine.Steps_step.
  { apply TypedInterceptionMachine.Step_DeliverProven.
    reflexivity. }
  apply TypedInterceptionMachine.Steps_refl.
Qed.

Lemma mixed_outside_exposed_site :
  ~ msub MixedT exposed_site_result.
Proof.
  intros Hsub.
  apply DualInstance.mixed_not_in_armwise_envelope.
  apply Hsub.
  reflexivity.
Qed.

(** Operational TI-N1. *)
Theorem site_only_handler_bound_breaks_proven_delivery :
  DualInstance.RouteResultMonotone DualInstance.builder_arms /\
  DualInstance.RouteResultMonotone
    (map (DualInstance.map_arm DualInstance.Dual) DualInstance.builder_arms) /\
  TypedInterceptionMachine.event_mode msub margs example_event =
    TypedInterceptionMachine.ProvenSite /\
  msub MixedT site_only_bound /\
  ~ @TypedInterceptionMachine.ProgramWellTyped
      MTy unit unit msub margs example_event None mixed_program /\
  @TypedInterceptionMachine.Steps
    MTy unit unit msub margs
    (TypedInterceptionMachine.Stub msub margs example_event mixed_program)
    (TypedInterceptionMachine.Delivered msub margs example_event MixedT) /\
  ~ msub
      MixedT
      (TypedInterceptionMachine.key_result
        (TypedInterceptionMachine.event_site msub margs example_event)).
Proof.
  split; [exact DualInstance.builder_family_admitted |].
  split; [exact DualInstance.mapped_builder_family_admitted |].
  split; [reflexivity |].
  split; [exact site_only_bound_admits_mixed |].
  split; [exact mixed_program_ill_typed |].
  split; [exact mixed_program_delivered_unchecked |].
  exact mixed_outside_exposed_site.
Qed.

(** The site-only bound is not below the exposed caller's result, so it can
    never be the handler bound of a proven mediation event at this site: the
    machine's event invariant itself excludes site-only typing. *)
Theorem site_only_bound_violates_proven_event_invariant :
  ~ msub site_only_bound exposed_site_result.
Proof.
  intros Hsub.
  apply mixed_outside_exposed_site.
  intros v Hv.
  apply Hsub.
  apply site_only_bound_admits_mixed.
  exact Hv.
Qed.

End TypedInterceptionSiteOnlyMachine.
