(** 
  Explicit-forward confused-deputy boundary for typed interception.

  Status: AUTHORED_NOT_RUN / UNCHECKED.

  Proceed is allowed to use the creator grant retained for the hidden target.
  Explicit forward(to:) instead filters authority for the explicitly named
  target.  Therefore a hidden-target creator grant cannot authorize forwarding
  to a distinct explicit target.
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

Definition forward_authority
    (explicit_target : nat)
    (grants : list TargetGrant) : list TargetGrant :=
  filter (grant_for_target explicit_target) grants.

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

Theorem explicit_forward_does_not_use_hidden_creator_grant :
  forall hidden explicit grants,
    hidden <> explicit ->
    ~ In {| grant_target := hidden;
            grant_origin := HiddenCreatorGrant |}
        (forward_authority explicit grants).
Proof.
  intros hidden explicit grants Hdistinct Hin.
  unfold forward_authority in Hin.
  apply filter_In in Hin.
  destruct Hin as [_ Htarget].
  unfold grant_for_target in Htarget.
  simpl in Htarget.
  apply Nat.eqb_eq in Htarget.
  apply Hdistinct.
  symmetry.
  exact Htarget.
Qed.

Theorem explicit_forward_authority_mentions_only_explicit_target :
  forall explicit grants grant,
    In grant (forward_authority explicit grants) ->
    grant_target grant = explicit.
Proof.
  intros explicit grants grant Hin.
  unfold forward_authority in Hin.
  apply filter_In in Hin.
  destruct Hin as [_ Htarget].
  unfold grant_for_target in Htarget.
  apply Nat.eqb_eq in Htarget.
  symmetry.
  exact Htarget.
Qed.

End TypedInterceptionForwardAuthority.
