(**
  Concrete negative witness and positive boundary control for P3.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  Superseded as the TI-N1 witness by TypedInterceptionCharacterization.v
  (DualInstance), where the mixed value is derived from a monotone F rather
  than listed in the mapped site region by hand. Kept as a minimal control.

  The purpose of this file is to make TI-N1 concrete without relying on the
  production implementation.  The transform used here is monotone over the
  named branch inclusions: each branch image is contained in the image of the
  joined site result.  It nevertheless fails to preserve the join in the
  safety direction because the site image contains BoxMixed, which is absent
  from the armwise join.
*)

From Coq Require Import List.
Import ListNotations.

Module TypedInterceptionNegative.

Inductive SourceAtom : Type :=
| ExprId
| StmtId.

Inductive WrappedAtom : Type :=
| BoxExpr
| BoxStmt
| BoxMixed.

Definition SourceRegion := SourceAtom -> Prop.
Definition WrappedRegion := WrappedAtom -> Prop.

Definition expr_region : SourceRegion :=
  fun x => x = ExprId.

Definition stmt_region : SourceRegion :=
  fun x => x = StmtId.

Definition joined_region : SourceRegion :=
  fun x => expr_region x \/ stmt_region x.

Definition mapped_expr : WrappedRegion :=
  fun x => x = BoxExpr.

Definition mapped_stmt : WrappedRegion :=
  fun x => x = BoxStmt.

Definition mapped_site : WrappedRegion :=
  fun x => x = BoxExpr \/ x = BoxStmt \/ x = BoxMixed.

Definition mapped_armwise_join : WrappedRegion :=
  fun x => mapped_expr x \/ mapped_stmt x.

Definition source_subset (left right : SourceRegion) : Prop :=
  forall x, left x -> right x.

Definition wrapped_subset (left right : WrappedRegion) : Prop :=
  forall x, left x -> right x.

Lemma expr_below_join :
  source_subset expr_region joined_region.
Proof.
  intros x H.
  left.
  exact H.
Qed.

Lemma stmt_below_join :
  source_subset stmt_region joined_region.
Proof.
  intros x H.
  right.
  exact H.
Qed.

Lemma mapped_expr_below_site :
  wrapped_subset mapped_expr mapped_site.
Proof.
  intros x H.
  left.
  exact H.
Qed.

Lemma mapped_stmt_below_site :
  wrapped_subset mapped_stmt mapped_site.
Proof.
  intros x H.
  right.
  left.
  exact H.
Qed.

Lemma box_mixed_is_site_result :
  mapped_site BoxMixed.
Proof.
  unfold mapped_site.
  right.
  right.
  reflexivity.
Qed.

Lemma box_mixed_is_not_armwise_result :
  ~ mapped_armwise_join BoxMixed.
Proof.
  unfold mapped_armwise_join, mapped_expr, mapped_stmt.
  intros [H | H].
  - discriminate.
  - discriminate.
Qed.

Theorem site_only_unsound_witness :
  exists value,
    mapped_site value /\
    ~ mapped_armwise_join value.
Proof.
  exists BoxMixed.
  split.
  - apply box_mixed_is_site_result.
  - apply box_mixed_is_not_armwise_result.
Qed.

(**
  Positive boundary control: a transform whose joined-site image is exactly
  the union of the two branch images does not create the BoxMixed witness.
*)

Definition good_mapped_site : WrappedRegion :=
  fun x => x = BoxExpr \/ x = BoxStmt.

Theorem good_transform_preserves_this_join :
  forall value,
    good_mapped_site value <->
    mapped_armwise_join value.
Proof.
  intros value.
  unfold good_mapped_site, mapped_armwise_join, mapped_expr, mapped_stmt.
  split.
  - intros H.
    exact H.
  - intros H.
    exact H.
Qed.

Theorem arm_indexed_branch_is_inside_armwise_join :
  (forall value, mapped_expr value -> mapped_armwise_join value) /\
  (forall value, mapped_stmt value -> mapped_armwise_join value).
Proof.
  split.
  - intros value H.
    left.
    exact H.
  - intros value H.
    right.
    exact H.
Qed.

End TypedInterceptionNegative.
