(** 
  Generic-instantiation / transformed-arm commutation lemma.

  Status: CHECKED_PROOF, run research/paper/probes/evidence/runs/2026-11-19-p3-extension-formal/.

  The production rule fixes G at the caller boundary.  This file isolates the
  algebraic obligation needed by symbolic generic route families: once a
  ground instantiation operation commutes pointwise with FA and FR, grounding
  a uniformly mapped arm is the same as uniformly mapping the grounded source
  arm.  No second generic-inference phase appears in the statement.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionExposedSelection.

Import TypedInterceptionExposedSelection.TypedInterceptionExposedSelection.

Module TypedInterceptionGenericFamilies.

Definition instantiate_arm
    (instantiate_type : TypeId -> TypeId)
    (arm : Arm) : Arm :=
  {|
    arm_id := arm_id arm;
    arm_parameters := map instantiate_type (arm_parameters arm);
    arm_result := instantiate_type (arm_result arm);
    arm_binding := arm_binding arm
  |}.

Section Commutation.

Variable instantiate_type : TypeId -> TypeId.
Variable map_parameter map_result : TypeId -> TypeId.

Hypothesis instantiate_parameter_commutes :
  forall T,
    instantiate_type (map_parameter T) =
    map_parameter (instantiate_type T).

Hypothesis instantiate_result_commutes :
  forall T,
    instantiate_type (map_result T) =
    map_result (instantiate_type T).

Lemma instantiate_map_parameters_commutes :
  forall parameters,
    map instantiate_type (map map_parameter parameters) =
    map map_parameter (map instantiate_type parameters).
Proof.
  induction parameters as [|parameter rest IH].
  - reflexivity.
  - simpl.
    rewrite instantiate_parameter_commutes.
    rewrite IH.
    reflexivity.
Qed.

Theorem instantiate_uniform_map_arm_commutes :
  forall arm,
    instantiate_arm instantiate_type
      (uniform_map_arm map_parameter map_result arm) =
    uniform_map_arm map_parameter map_result
      (instantiate_arm instantiate_type arm).
Proof.
  intros arm.
  destruct arm.
  unfold instantiate_arm, uniform_map_arm; simpl.
  rewrite instantiate_map_parameters_commutes.
  rewrite instantiate_result_commutes.
  reflexivity.
Qed.

End Commutation.

End TypedInterceptionGenericFamilies.
