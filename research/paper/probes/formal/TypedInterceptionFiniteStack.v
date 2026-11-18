(**
  Arbitrary-depth same-surface stack return/unwind relation.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  Entry handoff is already represented by FiniteStackLink:
      Site_inner = Arm_outer
  in selector/G/arguments/result shape.

  This file adds the return direction. Each frame carries concrete
  FiniteInvocationEvidence from FiniteDispatchCore. An innermost dynamic result
  below the innermost selected Arm is shown to remain below every enclosing
  selected Arm and the outermost Site while unwinding.

  Result-mapped stacks are deliberately outside this file.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionFiniteBridge.
Require Import TypedInterceptionFiniteMachineBridge.

Import TypedInterceptionFiniteBridge.TypedInterceptionFiniteBridge.
Import TypedInterceptionFiniteMachineBridge.TypedInterceptionFiniteMachineBridge.

Module TypedInterceptionFiniteStack.

Record FiniteStackFrame
    (world : SemanticWorld) : Type := {
  frame_site : FiniteSite;
  frame_call : ExactCall;
  frame_arm : Arm;

  frame_invocation :
    FiniteInvocationEvidence
      world
      frame_site
      frame_call
      frame_arm
}.

Arguments frame_site {world} _.
Arguments frame_call {world} _.
Arguments frame_arm {world} _.
Arguments frame_invocation {world} _.

Definition FiniteFrameLink
    {world : SemanticWorld}
    (outer inner : FiniteStackFrame world) : Prop :=
  FiniteStackLink
    (frame_site outer)
    (frame_arm outer)
    (frame_site inner).

Inductive FiniteStackUnwind
    (world : SemanticWorld)
    (result : TypeId)
    : list (FiniteStackFrame world) -> Prop :=
| FSU_Leaf :
    forall frame,
      finite_machine_subtype
        (semantic_types world)
        result
        (arm_result (frame_arm frame)) ->
      FiniteStackUnwind
        world
        result
        [frame]
| FSU_Push :
    forall outer inner rest,
      FiniteFrameLink outer inner ->
      FiniteStackUnwind
        world
        result
        (inner :: rest) ->
      FiniteStackUnwind
        world
        result
        (outer :: inner :: rest).

Lemma frame_arm_refines_frame_site :
  forall world (frame : FiniteStackFrame world),
    finite_machine_subtype
      (semantic_types world)
      (arm_result (frame_arm frame))
      (site_result_bound (frame_site frame)).
Proof.
  intros world frame.
  right.
  exact
    (invocation_selected_result_refines_site
      world
      (frame_site frame)
      (frame_call frame)
      (frame_arm frame)
      (frame_invocation frame)).
Qed.

Lemma linked_inner_arm_refines_outer_arm :
  forall world
         (outer inner : FiniteStackFrame world),
    FiniteFrameLink outer inner ->
    finite_machine_subtype
      (semantic_types world)
      (arm_result (frame_arm inner))
      (arm_result (frame_arm outer)).
Proof.
  intros world outer inner Hlink.
  right.
  pose proof
    (invocation_selected_result_refines_site
      world
      (frame_site inner)
      (frame_call inner)
      (frame_arm inner)
      (frame_invocation inner))
    as Hinner.
  unfold FiniteFrameLink in Hlink.
  pose proof
    (stack_result_is_outer_arm
      (frame_site outer)
      (frame_arm outer)
      (frame_site inner)
      Hlink)
    as Hsite.
  rewrite Hsite in Hinner.
  exact Hinner.
Qed.

Theorem finite_stack_unwind_refines_head_arm :
  forall world result frames,
    SemanticWorldValid world ->
    FiniteStackUnwind world result frames ->
    forall head tail,
      frames = head :: tail ->
      finite_machine_subtype
        (semantic_types world)
        result
        (arm_result (frame_arm head)).
Proof.
  intros world result frames Hworld Hunwind.
  induction Hunwind.
  - intros head tail Heq.
    inversion Heq; subst.
    exact H.
  - intros head tail Heq.
    inversion Heq; subst head tail.
    assert (HresultInner :
      finite_machine_subtype
        (semantic_types world)
        result
        (arm_result (frame_arm inner))).
    {
      eapply IHHunwind.
      reflexivity.
    }
    eapply finite_machine_subtype_transitive.
    + unfold SemanticWorldValid in Hworld.
      destruct Hworld as [Htypes _].
      exact Htypes.
    + exact HresultInner.
    + eapply linked_inner_arm_refines_outer_arm.
      exact H.
Qed.

Theorem finite_stack_unwind_refines_head_site :
  forall world result frames,
    SemanticWorldValid world ->
    FiniteStackUnwind world result frames ->
    forall head tail,
      frames = head :: tail ->
      finite_machine_subtype
        (semantic_types world)
        result
        (site_result_bound (frame_site head)).
Proof.
  intros
    world result frames
    Hworld Hunwind head tail Heq.
  assert (Harm :
    finite_machine_subtype
      (semantic_types world)
      result
      (arm_result (frame_arm head))).
  {
    eapply finite_stack_unwind_refines_head_arm.
    - exact Hworld.
    - exact Hunwind.
    - exact Heq.
  }
  eapply finite_machine_subtype_transitive.
  - unfold SemanticWorldValid in Hworld.
    destruct Hworld as [Htypes _].
    exact Htypes.
  - exact Harm.
  - apply frame_arm_refines_frame_site.
Qed.

Theorem finite_stack_unwind_refines_every_arm :
  forall world result frames,
    SemanticWorldValid world ->
    FiniteStackUnwind world result frames ->
    Forall
      (fun frame =>
        finite_machine_subtype
          (semantic_types world)
          result
          (arm_result (frame_arm frame)))
      frames.
Proof.
  intros world result frames Hworld Hunwind.
  induction Hunwind.
  - constructor.
    + exact H.
    + constructor.
  - constructor.
    + assert (HresultInner :
        finite_machine_subtype
          (semantic_types world)
          result
          (arm_result (frame_arm inner))).
      {
        eapply finite_stack_unwind_refines_head_arm.
        - exact Hworld.
        - exact Hunwind.
        - reflexivity.
      }
      eapply finite_machine_subtype_transitive.
      * unfold SemanticWorldValid in Hworld.
        destruct Hworld as [Htypes _].
        exact Htypes.
      * exact HresultInner.
      * eapply linked_inner_arm_refines_outer_arm.
        exact H.
    + exact IHHunwind.
Qed.

Theorem finite_stack_unwind_refines_every_site :
  forall world result frames,
    SemanticWorldValid world ->
    FiniteStackUnwind world result frames ->
    Forall
      (fun frame =>
        finite_machine_subtype
          (semantic_types world)
          result
          (site_result_bound (frame_site frame)))
      frames.
Proof.
  intros world result frames Hworld Hunwind.
  pose proof
    (finite_stack_unwind_refines_every_arm
      world result frames Hworld Hunwind)
    as Harms.
  clear Hunwind.
  induction Harms.
  - constructor.
  - constructor.
    + eapply finite_machine_subtype_transitive.
      * unfold SemanticWorldValid in Hworld.
        destruct Hworld as [Htypes _].
        exact Htypes.
      * exact H.
      * apply frame_arm_refines_frame_site.
    + exact IHHarms.
Qed.

Definition StackReturnsToOuterCaller
    (world : SemanticWorld)
    (result : TypeId)
    (frames : list (FiniteStackFrame world)) : Prop :=
  exists outer rest,
    frames = outer :: rest /\
    finite_machine_subtype
      (semantic_types world)
      result
      (site_result_bound (frame_site outer)).

Theorem finite_stack_unwind_returns_to_outer_caller :
  forall world result frames,
    SemanticWorldValid world ->
    FiniteStackUnwind world result frames ->
    StackReturnsToOuterCaller
      world result frames.
Proof.
  intros world result frames Hworld Hunwind.
  destruct Hunwind.
  - exists frame, [].
    split.
    + reflexivity.
    + eapply finite_stack_unwind_refines_head_site.
      * exact Hworld.
      * apply FSU_Leaf.
        exact H.
      * reflexivity.
  - exists outer, (inner :: rest).
    split.
    + reflexivity.
    + eapply finite_stack_unwind_refines_head_site.
      * exact Hworld.
      * apply FSU_Push.
        -- exact H.
        -- exact Hunwind.
      * reflexivity.
Qed.

(**
  Operational correspondence target:

  The Python StackMachineState stores one suspended continuation per enclosing
  handler. When a deeper layer reaches Done(result), stack_step requires:

      result <: outer retained Arm.Result

  before restoring the outer HandlerState with result as last_target_result.

  finite_stack_unwind_refines_every_arm is the arbitrary-depth finite theorem
  corresponding to those dynamic checks.

  This file proves result-bound safety of unwind. It does not yet prove handler
  order, exactly-once continuation restoration, exceptions/effects, or mapped
  stack result-transform composition.
*)

End TypedInterceptionFiniteStack.
