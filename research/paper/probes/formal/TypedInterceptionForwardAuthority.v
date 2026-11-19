(** 
  Explicit-forward confused-deputy boundary for typed interception.

  Status: CHECKED_PROOF, run research/paper/probes/evidence/runs/2026-11-19-p3-extension-formal/.

  Proceed is allowed to use the creator grant retained for the hidden target.
  Explicit forward(to:) instead requires an ExplicitTargetGrant for the
  explicitly named target. Hidden-target creator authority is never promoted
  into explicit forwarding authority, even when target identities coincide.
*)

From Coq Require Import List Arith Bool.
Import ListNotations.

Module TypedInterceptionForwardAuthority.

Inductive GrantOrigin : Type :=
| HiddenCreatorGrant
| ExplicitTargetGrant.

Record TargetGrant : Type := {
  grant_target : nat;
  grant_origin : GrantOrigin
}.

Definition grant_for_target (target : nat) (grant : TargetGrant) : bool :=
  Nat.eqb target (grant_target grant).

Definition proceed_authority
    (hidden_target : nat)
    (grants : list TargetGrant) : list TargetGrant :=
  filter (grant_for_target hidden_target) grants.

Definition is_explicit_target_grant (grant : TargetGrant) : bool :=
  match grant_origin grant with
  | ExplicitTargetGrant => true
  | HiddenCreatorGrant => false
  end.

Definition forward_authority
    (explicit_target : nat)
    (grants : list TargetGrant) : list TargetGrant :=
  filter
    (fun grant =>
       andb
         (grant_for_target explicit_target grant)
         (is_explicit_target_grant grant))
    grants.

Theorem proceed_may_retain_hidden_creator_grant :
  forall hidden grants,
    In {| grant_target := hidden;
          grant_origin := HiddenCreatorGrant |} grants ->
    In {| grant_target := hidden;
          grant_origin := HiddenCreatorGrant |}
      (proceed_authority hidden grants).
Proof.
  intros hidden grants Hin.
  unfold proceed_authority.
  apply filter_In.
  split.
  - exact Hin.
  - unfold grant_for_target. simpl.
    apply Nat.eqb_refl.
Qed.

Theorem explicit_forward_never_uses_hidden_creator_grant :
  forall hidden explicit grants,
    ~ In {| grant_target := hidden;
            grant_origin := HiddenCreatorGrant |}
        (forward_authority explicit grants).
Proof.
  intros hidden explicit grants Hin.
  unfold forward_authority in Hin.
  apply filter_In in Hin.
  destruct Hin as [_ Hfilter].
  simpl in Hfilter.
  rewrite andb_false_r in Hfilter.
  discriminate.
Qed.

Theorem explicit_forward_authority_mentions_only_explicit_target :
  forall explicit grants grant,
    In grant (forward_authority explicit grants) ->
    grant_target grant = explicit.
Proof.
  intros explicit grants grant Hin.
  unfold forward_authority in Hin.
  apply filter_In in Hin.
  destruct Hin as [_ Hfilter].
  apply andb_true_iff in Hfilter.
  destruct Hfilter as [Htarget _].
  unfold grant_for_target in Htarget.
  apply Nat.eqb_eq in Htarget.
  symmetry.
  exact Htarget.
Qed.

Theorem explicit_forward_authority_has_explicit_origin :
  forall explicit grants grant,
    In grant (forward_authority explicit grants) ->
    grant_origin grant = ExplicitTargetGrant.
Proof.
  intros explicit grants grant Hin.
  unfold forward_authority in Hin.
  apply filter_In in Hin.
  destruct Hin as [_ Hfilter].
  apply andb_true_iff in Hfilter.
  destruct Hfilter as [_ Horigin].
  unfold is_explicit_target_grant in Horigin.
  destruct (grant_origin grant); simpl in Horigin.
  - discriminate.
  - reflexivity.
Qed.

Theorem explicit_forward_requires_explicit_grant :
  forall explicit grants,
    In {| grant_target := explicit;
          grant_origin := ExplicitTargetGrant |} grants ->
    In {| grant_target := explicit;
          grant_origin := ExplicitTargetGrant |}
      (forward_authority explicit grants).
Proof.
  intros explicit grants Hin.
  unfold forward_authority.
  apply filter_In.
  split.
  - exact Hin.
  - unfold grant_for_target, is_explicit_target_grant; cbn [grant_target grant_origin].
    rewrite Nat.eqb_refl.
    reflexivity.
Qed.

End TypedInterceptionForwardAuthority.
