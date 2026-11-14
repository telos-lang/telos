(**
  Result-only transformed stack boundary composition.

  Status: AUTHORED_NOT_RUN / UNCHECKED.

  This file distinguishes two result channels at every mapped frame:

    1. a child proxy returns into the enclosing Proceed through the enclosing
       retained *source Arm* result; and
    2. after resumption, the enclosing handler may return through its own
       Rekey<Arm, F>.Result into its transformed caller contract.

  Therefore transformed stack composition is staged. The metatheory does not
  assume a generic F(G(R)) law, nor does it permit an inner mapped caller result
  merely because it happens to equal the outer mapped HandlerBound.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionFiniteBridge.
Require Import TypedInterceptionFiniteMachineBridge.

Import TypedInterceptionFiniteBridge.
Import TypedInterceptionFiniteMachineBridge.

Module TypedInterceptionTransformedStack.

Record FiniteMappedStackFrame
    (world : SemanticWorld) : Type := {
  mapped_frame_site : FiniteSite;
  mapped_frame_call : ExactCall;
  mapped_frame_arm : Arm;
  mapped_frame_result_map : TypeId -> TypeId;

  mapped_frame_invocation :
    FiniteInvocationEvidence
      world
      mapped_frame_site
      mapped_frame_call
      mapped_frame_arm
}.

Arguments mapped_frame_site {world} _.
Arguments mapped_frame_call {world} _.
Arguments mapped_frame_arm {world} _.
Arguments mapped_frame_result_map {world} _.
Arguments mapped_frame_invocation {world} _.

Definition mapped_frame_handler_bound
    {world : SemanticWorld}
    (frame : FiniteMappedStackFrame world) : TypeId :=
  mapped_frame_result_map frame
    (arm_result (mapped_frame_arm frame)).

Definition mapped_frame_caller_accepts
    {world : SemanticWorld}
    (frame : FiniteMappedStackFrame world)
    (result : TypeId) : Prop :=
  finite_mapped_accepts
    (mapped_frame_result_map frame)
    world
    (mapped_frame_site frame)
    result.

Lemma mapped_frame_handler_bound_is_caller_accepted :
  forall world (frame : FiniteMappedStackFrame world),
    mapped_frame_caller_accepts
      frame
      (mapped_frame_handler_bound frame).
Proof.
  intros world frame.
  unfold mapped_frame_caller_accepts.
  unfold mapped_frame_handler_bound.
  eapply finite_selected_rekey_accepted.
  exact (mapped_frame_invocation frame).
Qed.

Lemma mapped_frame_handler_return_is_caller_accepted :
  forall world (frame : FiniteMappedStackFrame world),
    SemanticWorldValid world ->
    forall actual,
      finite_machine_subtype
        (semantic_types world)
        actual
        (mapped_frame_handler_bound frame) ->
      mapped_frame_caller_accepts frame actual.
Proof.
  intros world frame Hworld actual Hactual.
  unfold mapped_frame_caller_accepts.
  eapply finite_mapped_accepts_downward.
  - exact Hworld.
  - exact Hactual.
  - apply mapped_frame_handler_bound_is_caller_accepted.
Qed.

Record FiniteTransformedFrameLink
    {world : SemanticWorld}
    (outer inner : FiniteMappedStackFrame world) : Prop := {
  transformed_source_key_link :
    FiniteStackLink
      (mapped_frame_site outer)
      (mapped_frame_arm outer)
      (mapped_frame_site inner);

  transformed_inner_caller_refines_outer_source_arm :
    forall result,
      mapped_frame_caller_accepts inner result ->
      finite_machine_subtype
        (semantic_types world)
        result
        (arm_result (mapped_frame_arm outer))
}.

Lemma transformed_inner_handler_bound_refines_outer_source_arm :
  forall world
         (outer inner : FiniteMappedStackFrame world),
    FiniteTransformedFrameLink outer inner ->
    finite_machine_subtype
      (semantic_types world)
      (mapped_frame_handler_bound inner)
      (arm_result (mapped_frame_arm outer)).
Proof.
  intros world outer inner Hlink.
  eapply transformed_inner_caller_refines_outer_source_arm.
  - exact Hlink.
  - apply mapped_frame_handler_bound_is_caller_accepted.
Qed.

Theorem transformed_child_caller_result_resumes_outer_proceed :
  forall world
         (outer inner : FiniteMappedStackFrame world),
    FiniteTransformedFrameLink outer inner ->
    forall child_result,
      mapped_frame_caller_accepts inner child_result ->
      finite_machine_subtype
        (semantic_types world)
        child_result
        (arm_result (mapped_frame_arm outer)).
Proof.
  intros
    world outer inner Hlink
    child_result Hchild.
  eapply transformed_inner_caller_refines_outer_source_arm.
  - exact Hlink.
  - exact Hchild.
Qed.

Theorem transformed_child_handler_return_resumes_outer_proceed :
  forall world
         (outer inner : FiniteMappedStackFrame world),
    SemanticWorldValid world ->
    FiniteTransformedFrameLink outer inner ->
    forall child_result,
      finite_machine_subtype
        (semantic_types world)
        child_result
        (mapped_frame_handler_bound inner) ->
      finite_machine_subtype
        (semantic_types world)
        child_result
        (arm_result (mapped_frame_arm outer)).
Proof.
  intros
    world outer inner
    Hworld Hlink child_result HchildBound.
  eapply transformed_child_caller_result_resumes_outer_proceed.
  - exact Hlink.
  - eapply mapped_frame_handler_return_is_caller_accepted.
    + exact Hworld.
    + exact HchildBound.
Qed.

Theorem transformed_outer_handler_return_reaches_outer_caller :
  forall world
         (outer : FiniteMappedStackFrame world),
    SemanticWorldValid world ->
    forall outer_result,
      finite_machine_subtype
        (semantic_types world)
        outer_result
        (mapped_frame_handler_bound outer) ->
      mapped_frame_caller_accepts outer outer_result.
Proof.
  intros
    world outer Hworld
    outer_result HouterBound.
  eapply mapped_frame_handler_return_is_caller_accepted.
  - exact Hworld.
  - exact HouterBound.
Qed.

Record FiniteTransformedReturnStage
    {world : SemanticWorld}
    (outer inner : FiniteMappedStackFrame world)
    (child_result outer_result : TypeId) : Prop := {
  transformed_stage_link :
    FiniteTransformedFrameLink outer inner;

  transformed_stage_child_accepted :
    mapped_frame_caller_accepts inner child_result;

  transformed_stage_outer_handler_result :
    finite_machine_subtype
      (semantic_types world)
      outer_result
      (mapped_frame_handler_bound outer)
}.

Theorem transformed_return_stage_preserves_both_boundaries :
  forall world
         (outer inner : FiniteMappedStackFrame world)
         child_result outer_result,
    SemanticWorldValid world ->
    FiniteTransformedReturnStage
      outer inner child_result outer_result ->
    finite_machine_subtype
      (semantic_types world)
      child_result
      (arm_result (mapped_frame_arm outer))
    /\
    mapped_frame_caller_accepts outer outer_result.
Proof.
  intros
    world outer inner
    child_result outer_result
    Hworld Hstage.
  destruct Hstage as
    [Hlink Hchild Houter].
  split.
  - eapply transformed_child_caller_result_resumes_outer_proceed.
    + exact Hlink.
    + exact Hchild.
  - eapply transformed_outer_handler_return_reaches_outer_caller.
    + exact Hworld.
    + exact Houter.
Qed.

(**
  Interpretation.

  The child result and the outer handler result are intentionally distinct
  variables. No theorem above states:

      outer_result = F(child_result)

  or:

      outer_result = F(G(source_result)).

  Such an equation would require semantics of the concrete handler body and of
  the particular transforms. Typed interception only needs the staged typing
  facts:

      child caller result
          <: outer retained source Arm.Result

      outer handler result
          <: Rekey<outer Arm, F>.Result
          accepted by outer mapped caller.

  This is the formal counterpart of the transformed Python stack driver. A
  production correspondence theorem must additionally show that the VM child
  return really resumes the retained Proceed frame and that the subsequent
  handler return is checked against the mapped Arm bound.
*)

End TypedInterceptionTransformedStack.
