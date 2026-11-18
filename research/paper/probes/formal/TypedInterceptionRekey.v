(**
  Armwise result-surface construction for typed interception.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-ratified).

  The purpose of this file is narrow: make the result-only MappedArmOf
  derivation (XFORM-CORRESPONDENCE) functional and structural. A mapped arm is
  derived from one source arm by preserving identity/selector/generic/
  arguments and mapping only its result. "Rekey" in the identifiers is the
  historical name of this forward derivation; it is not a runtime or
  type-level lookup (XFORM-NO-REKEY). Exposed-arm selection and argument maps
  are in TypedInterceptionExposedSelection.v.

  Production correspondence still has to prove that the compiler's generated
  mapped surface is extensionally the same construction for the supported
  MapResults fragment.
*)

From Coq Require Import List.
Import ListNotations.

Module TypedInterceptionRekey.

Section ArmwiseMapping.

Context {Ty Selector Generic ArmId : Type}.

Variable map_result : Ty -> Ty.

Record ArmKey : Type := {
  arm_identity : ArmId;
  arm_selector : Selector;
  arm_generic : Generic;
  arm_arguments : list Ty;
  arm_result : Ty;
}.

Definition map_arm (source : ArmKey) : ArmKey :=
  {|
    arm_identity := arm_identity source;
    arm_selector := arm_selector source;
    arm_generic := arm_generic source;
    arm_arguments := arm_arguments source;
    arm_result := map_result (arm_result source)
  |}.

Record RekeyShape (source target : ArmKey) : Prop := {
  rekey_identity_preserved :
    arm_identity source = arm_identity target;
  rekey_selector_preserved :
    arm_selector source = arm_selector target;
  rekey_generic_preserved :
    arm_generic source = arm_generic target;
  rekey_arguments_preserved :
    arm_arguments source = arm_arguments target;
  rekey_result_mapped :
    arm_result target = map_result (arm_result source);
}.

Theorem map_arm_has_rekey_shape :
  forall source,
    RekeyShape source (map_arm source).
Proof.
  intros source.
  destruct source.
  constructor; reflexivity.
Qed.

Theorem map_arm_unique_correspondence :
  forall source target1 target2,
    target1 = map_arm source ->
    target2 = map_arm source ->
    target1 = target2.
Proof.
  intros source target1 target2 H1 H2.
  rewrite H1, H2.
  reflexivity.
Qed.

Definition map_surface (source_arms : list ArmKey) : list ArmKey :=
  map map_arm source_arms.

Theorem mapped_arm_is_present :
  forall source_arms source,
    In source source_arms ->
    In (map_arm source) (map_surface source_arms).
Proof.
  intros source_arms source Hin.
  unfold map_surface.
  apply in_map.
  exact Hin.
Qed.

Theorem every_mapped_arm_has_source :
  forall source_arms target,
    In target (map_surface source_arms) ->
    exists source,
      In source source_arms /\
      target = map_arm source.
Proof.
  intros source_arms target Hin.
  unfold map_surface in Hin.
  apply in_map_iff in Hin.
  destruct Hin as [source [Heq HinSource]].
  exists source.
  split.
  - exact HinSource.
  - symmetry.
    exact Heq.
Qed.

Definition final_result_preserved (source : ArmKey) : Prop :=
  map_result (arm_result source) = arm_result source.

Theorem final_result_identity :
  forall source,
    final_result_preserved source ->
    arm_result (map_arm source) = arm_result source.
Proof.
  intros source Hfinal.
  unfold map_arm.
  simpl.
  exact Hfinal.
Qed.

Section ResultOrder.

Variable subtype : Ty -> Ty -> Prop.

Definition result_monotone_pair
    (specific broad : ArmKey) : Prop :=
  subtype (arm_result specific) (arm_result broad).

Definition mapped_result_monotone_pair
    (specific broad : ArmKey) : Prop :=
  subtype
    (arm_result (map_arm specific))
    (arm_result (map_arm broad)).

Definition map_preserves_result_order_for
    (specific broad : ArmKey) : Prop :=
  subtype
    (map_result (arm_result specific))
    (map_result (arm_result broad)).

Theorem mapped_pair_monotonicity_from_result_map :
  forall specific broad,
    map_preserves_result_order_for specific broad ->
    mapped_result_monotone_pair specific broad.
Proof.
  intros specific broad H.
  unfold
    map_preserves_result_order_for,
    mapped_result_monotone_pair,
    map_arm.
  simpl.
  exact H.
Qed.

End ResultOrder.

(**
  This file deliberately does not prove that an arbitrary map_result preserves
  route monotonicity. That is a surface-admission premise and is exactly why the
  paper's negative witness must use a transform that passes the mapped-route
  gate. The functional construction only proves correspondence/shape.
*)

End ArmwiseMapping.

End TypedInterceptionRekey.
