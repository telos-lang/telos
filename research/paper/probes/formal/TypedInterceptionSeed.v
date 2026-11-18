(**
  Typed-interception proof vocabulary over the shared finite dispatch workspace.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  This file intentionally seeds definitions and only a small structural lemma.
  It does not claim the P3 negative theorem, preservation, progress, Rekey
  correspondence, target reselection, stacking, finality, or production
  correspondence. Those are theorem targets documented in the paper plan.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.

Module TypedInterceptionSeed.

Section AbstractInterception.

Context {Ty Selector Generic Value : Type}.

Variable subtype : Ty -> Ty -> Prop.
Variable denotes : Value -> Ty -> Prop.
Hypothesis subtype_transitive :
  forall a b c, subtype a b -> subtype b c -> subtype a c.

Record CallKey : Type := {
  key_selector : Selector;
  key_generic : Generic;
  key_arguments : list Ty;
  key_result : Ty;
}.

Record InvocationEvidence (site arm : CallKey) : Prop := {
  invocation_same_selector :
    key_selector site = key_selector arm;
  invocation_same_generic :
    key_generic site = key_generic arm;
  invocation_arm_result_refines_site :
    subtype (key_result arm) (key_result site);
}.

Variable F : Ty -> Ty.
Variable join_results : list Ty -> Ty.

Definition site_only_safe (results : list Ty) : Prop :=
  subtype
    (F (join_results results))
    (join_results (map F results)).

Definition site_only_counterexample (results : list Ty) : Prop :=
  exists v,
    denotes v (F (join_results results)) /\
    ~ denotes v (join_results (map F results)).

Definition arm_indexed_safe (results : list Ty) : Prop :=
  forall result,
    In result results ->
    subtype
      (F result)
      (join_results (map F results)).

Definition join_is_upper_bound : Prop :=
  forall results result,
    In result results ->
    subtype result (join_results results).

Lemma arm_indexed_safe_from_join_upper_bound :
  join_is_upper_bound ->
  forall results, arm_indexed_safe results.
Proof.
  intros Hjoin results result Hin.
  apply Hjoin.
  apply in_map.
  exact Hin.
Qed.

Record RekeyShape (source target : CallKey) : Prop := {
  rekey_same_selector :
    key_selector source = key_selector target;
  rekey_same_generic :
    key_generic source = key_generic target;
  rekey_same_arguments :
    key_arguments source = key_arguments target;
  rekey_mapped_result :
    key_result target = F (key_result source);
}.

Record ProceedSelection (arm target : CallKey) : Prop := {
  proceed_same_selector :
    key_selector arm = key_selector target;
  proceed_same_generic :
    key_generic arm = key_generic target;
  proceed_target_result_refines_arm :
    subtype (key_result target) (key_result arm);
}.

Lemma proceed_result_refines_site :
  forall site arm target,
    InvocationEvidence site arm ->
    ProceedSelection arm target ->
    subtype (key_result target) (key_result site).
Proof.
  intros site arm target Hinv Hproceed.
  destruct Hinv as [_ _ HarmSite].
  destruct Hproceed as [_ _ HtargetArm].
  eapply subtype_transitive.
  - exact HtargetArm.
  - exact HarmSite.
Qed.

Definition stack_site_matches_outer_arm
    (outer_site outer_arm inner_site : CallKey) : Prop :=
  InvocationEvidence outer_site outer_arm /\
  inner_site = outer_arm.

Lemma two_layer_stack_result_refinement :
  forall site0 arm0 arm1,
    InvocationEvidence site0 arm0 ->
    InvocationEvidence arm0 arm1 ->
    subtype (key_result arm1) (key_result site0).
Proof.
  intros site0 arm0 arm1 Houter Hinner.
  destruct Houter as [_ _ Harm0Site].
  destruct Hinner as [_ _ Harm1Arm0].
  eapply subtype_transitive.
  - exact Harm1Arm0.
  - exact Harm0Site.
Qed.

(**
  Central theorem targets, deliberately left as documentation rather than
  unproved declarations:

  TI-N1:
    site_only_counterexample results ->
    preservation fails for the hypothetical caller-site-only rule.

  TI-N2:
    under the declared transform assumptions, site_only_safe characterizes
    safety for every runtime-selected branch in the finite result family.

  TI-P1:
    every machine construction yields InvocationEvidence Site Arm and the Arm
    corresponds to the actual unique-least selected declared route arm.

  TI-P2:
    well-formed result mapping yields one RekeyShape Arm TargetArm and the
    mapped Arm result lies below the transformed caller result.

  TI-P3:
    ordinary target reselection through Proceed returns below Arm.result by the
    shared route-result monotonicity theorem.

  TI-P4/P5:
    handler/proxy steps preserve typing and make progress.

  TI-P6:
    same-surface stacking uses the outer selected Arm as the inner Site.

  TI-P8:
    escaped Proceed in a later compatible world is a theorem composition with
    behavior-world refinement, not a new world axiom here.
*)

End AbstractInterception.

End TypedInterceptionSeed.
