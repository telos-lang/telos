(**
  Result-only transformed stack boundary composition.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-ratified).

  This file distinguishes two result channels at every mapped frame:

    1. a child proxy returns into the enclosing Proceed through the enclosing
       retained *source Arm* result; and
    2. after resumption, the enclosing handler may return through its own
       selected ExposedArm.Result (= FR<Source.Result>) into its
       transformed caller contract.

  Therefore transformed stack composition is staged. The metatheory does not
  assume a generic F(G(R)) law, nor does it permit an inner mapped caller result
  merely because it happens to equal the outer mapped HandlerBound.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionFiniteBridge.
Require Import TypedInterceptionFiniteMachineBridge.

Import TypedInterceptionFiniteBridge.TypedInterceptionFiniteBridge.
Import TypedInterceptionFiniteMachineBridge.TypedInterceptionFiniteMachineBridge.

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
  Arbitrary-depth staged transformed returns.

  One result is recorded per frame. The result at frame i is that frame's own
  caller-visible handler result. It need not equal the result produced by its
  child frame i+1. The child result crosses only the immediate Proceed boundary
  through the parent's retained source Arm; the parent may then transform it
  before producing its own result.
*)
Inductive FiniteTransformedStackReturns
    (world : SemanticWorld)
    : list (FiniteMappedStackFrame world) ->
      list TypeId ->
      Prop :=
| FTSR_Leaf :
    forall frame result,
      finite_machine_subtype
        (semantic_types world)
        result
        (mapped_frame_handler_bound frame) ->
      FiniteTransformedStackReturns
        world
        [frame]
        [result]
| FTSR_Push :
    forall outer inner rest
           outer_result inner_result rest_results,
      FiniteTransformedFrameLink outer inner ->
      finite_machine_subtype
        (semantic_types world)
        outer_result
        (mapped_frame_handler_bound outer) ->
      FiniteTransformedStackReturns
        world
        (inner :: rest)
        (inner_result :: rest_results) ->
      FiniteTransformedStackReturns
        world
        (outer :: inner :: rest)
        (outer_result :: inner_result :: rest_results).

Theorem finite_transformed_stack_head_result_accepted :
  forall world frames results,
    SemanticWorldValid world ->
    FiniteTransformedStackReturns world frames results ->
    forall frame rest result result_rest,
      frames = frame :: rest ->
      results = result :: result_rest ->
      mapped_frame_caller_accepts frame result.
Proof.
  intros world frames results Hworld Hreturns.
  induction Hreturns as
    [frame result Hbound
    | outer inner rest outer_result inner_result rest_results
      Hlink HouterBound Htail IH].
  - intros head tail actual actual_tail Hframes Hresults.
    inversion Hframes; subst.
    inversion Hresults; subst.
    eapply mapped_frame_handler_return_is_caller_accepted.
    + exact Hworld.
    + exact Hbound.
  - intros head tail actual actual_tail Hframes Hresults.
    inversion Hframes; subst.
    inversion Hresults; subst.
    eapply mapped_frame_handler_return_is_caller_accepted.
    + exact Hworld.
    + exact HouterBound.
Qed.

Theorem finite_transformed_stack_results_align :
  forall world frames results,
    FiniteTransformedStackReturns world frames results ->
    length frames = length results.
Proof.
  intros world frames results Hreturns.
  induction Hreturns as
    [frame result Hbound
    | outer inner rest outer_result inner_result rest_results
      Hlink HouterBound Htail IH].
  - reflexivity.
  - simpl in IH |- *.
    f_equal.
    exact IH.
Qed.

Theorem finite_transformed_stack_every_result_accepted :
  forall world frames results,
    SemanticWorldValid world ->
    FiniteTransformedStackReturns world frames results ->
    Forall2
      (fun frame result =>
        mapped_frame_caller_accepts frame result)
      frames
      results.
Proof.
  intros world frames results Hworld Hreturns.
  induction Hreturns as
    [frame result Hbound
    | outer inner rest outer_result inner_result rest_results
      Hlink HouterBound Htail IH].
  - constructor.
    + eapply mapped_frame_handler_return_is_caller_accepted.
      * exact Hworld.
      * exact Hbound.
    + constructor.
  - constructor.
    + eapply mapped_frame_handler_return_is_caller_accepted.
      * exact Hworld.
      * exact HouterBound.
    + exact IH.
Qed.

Fixpoint TransformedResumeBoundaries
    (world : SemanticWorld)
    (frames : list (FiniteMappedStackFrame world))
    (results : list TypeId) : Prop :=
  match frames, results with
  | [], [] => True
  | [_], [_] => True
  | outer :: ((_ :: _) as frame_tail),
    _ :: ((inner_result :: _) as result_tail) =>
      finite_machine_subtype
        (semantic_types world)
        inner_result
        (arm_result (mapped_frame_arm outer))
      /\
      TransformedResumeBoundaries
        world
        frame_tail
        result_tail
  | _, _ => False
  end.

Theorem finite_transformed_stack_every_child_resumes_parent :
  forall world frames results,
    SemanticWorldValid world ->
    FiniteTransformedStackReturns world frames results ->
    TransformedResumeBoundaries world frames results.
Proof.
  intros world frames results Hworld Hreturns.
  induction Hreturns as
    [frame result Hbound
    | outer inner rest outer_result inner_result rest_results
      Hlink HouterBound Htail IH].
  - simpl.
    exact I.
  - simpl.
    split.
    + assert (HinnerAccepted :
        mapped_frame_caller_accepts inner inner_result).
      {
        eapply finite_transformed_stack_head_result_accepted.
        - exact Hworld.
        - exact Htail.
        - reflexivity.
        - reflexivity.
      }
      eapply transformed_child_caller_result_resumes_outer_proceed.
      * exact Hlink.
      * exact HinnerAccepted.
    + exact IH.
Qed.

Theorem finite_transformed_stack_outer_result_reaches_caller :
  forall world outer rest
         outer_result result_rest,
    SemanticWorldValid world ->
    FiniteTransformedStackReturns
      world
      (outer :: rest)
      (outer_result :: result_rest) ->
    mapped_frame_caller_accepts outer outer_result.
Proof.
  intros
    world outer rest
    outer_result result_rest
    Hworld Hreturns.
  eapply finite_transformed_stack_head_result_accepted.
  - exact Hworld.
  - exact Hreturns.
  - reflexivity.
  - reflexivity.
Qed.

Inductive FiniteTransformedFrameChain
    {world : SemanticWorld}
    : list (FiniteMappedStackFrame world) -> Prop :=
| TransformedFrameChainSingle :
    forall frame,
      FiniteTransformedFrameChain [frame]
| TransformedFrameChainCons :
    forall outer inner tail,
      FiniteTransformedFrameLink outer inner ->
      FiniteTransformedFrameChain (inner :: tail) ->
      FiniteTransformedFrameChain
        (outer :: inner :: tail).

Definition FiniteTransformedCallerResults
    {world : SemanticWorld}
    (frames : list (FiniteMappedStackFrame world))
    (results : list TypeId) : Prop :=
  Forall2
    (fun frame result =>
      mapped_frame_caller_accepts frame result)
    frames
    results.

Inductive FiniteTransformedResumeBounds
    {world : SemanticWorld}
    : list (FiniteMappedStackFrame world) ->
      list TypeId ->
      Prop :=
| TransformedResumeBoundsSingle :
    forall frame result,
      mapped_frame_caller_accepts frame result ->
      FiniteTransformedResumeBounds
        [frame]
        [result]
| TransformedResumeBoundsCons :
    forall outer inner tail
           outer_result child_result deeper_results,
      finite_machine_subtype
        (semantic_types world)
        child_result
        (arm_result (mapped_frame_arm outer)) ->
      FiniteTransformedResumeBounds
        (inner :: tail)
        (child_result :: deeper_results) ->
      FiniteTransformedResumeBounds
        (outer :: inner :: tail)
        (outer_result :: child_result :: deeper_results).

Theorem transformed_stack_all_resume_boundaries :
  forall world frames results,
    FiniteTransformedFrameChain
      (world := world)
      frames ->
    FiniteTransformedCallerResults
      frames
      results ->
    FiniteTransformedResumeBounds
      frames
      results.
Proof.
  intros world frames results Hchain.
  revert results.
  induction Hchain as
    [frame
    | outer inner tail Hlink HtailChain IH].
  - intros results Hresults.
    unfold FiniteTransformedCallerResults in Hresults.
    inversion Hresults as
      [| frame' result frames' results'
          Haccepted HtailResults];
      subst.
    inversion HtailResults; subst.
    apply TransformedResumeBoundsSingle.
    exact Haccepted.
  - intros results Hresults.
    unfold FiniteTransformedCallerResults in Hresults.
    inversion Hresults as
      [| outer' outer_result frames' results'
          HouterAccepted HrestAccepted];
      subst.
    pose proof HrestAccepted as HrestForIH.
    inversion HrestAccepted as
      [| inner' child_result tail' deeper_results
          HchildAccepted HdeeperAccepted];
      subst.
    apply TransformedResumeBoundsCons.
    + eapply
        transformed_child_caller_result_resumes_outer_proceed.
      * exact Hlink.
      * exact HchildAccepted.
    + apply IH.
      exact HrestForIH.
Qed.

Corollary transformed_stack_needs_only_adjacent_resume_bounds :
  forall world frames results,
    FiniteTransformedFrameChain
      (world := world)
      frames ->
    FiniteTransformedCallerResults
      frames
      results ->
    FiniteTransformedResumeBounds
      frames
      results.
Proof.
  intros world frames results Hchain Hresults.
  eapply transformed_stack_all_resume_boundaries.
  - exact Hchain.
  - exact Hresults.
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
          <: outer ExposedArm.Result (= FR<outer Source.Result>)
          accepted by outer mapped caller.

  The arbitrary-depth FiniteTransformedStackReturns relation records one
  caller-visible result per frame. finite_transformed_stack_every_child_resumes_parent
  proves every child result crosses its immediate parent boundary through that
  parent's retained source Arm, while finite_transformed_stack_every_result_accepted
  proves every frame's own result is accepted by its mapped caller contract.
  No equality between adjacent frame results is assumed.

  The arbitrary-depth layer above deliberately records one caller-visible
  result per frame. Each inner result is checked only against its immediate
  parent's retained source Arm before that parent resumes. The parent's own
  caller-visible result is a separate value checked against the parent mapped
  caller contract. This is exactly why the theorem needs no F(G(R)) law and
  why one innermost result is not propagated unchanged through all frames.

  This is the formal counterpart of the transformed Python stack driver. A
  production correspondence theorem must additionally show that each VM child
  return really resumes the named retained Proceed frame and that every
  subsequent handler return is checked against that frame's mapped Arm bound.
*)

End TypedInterceptionTransformedStack.
