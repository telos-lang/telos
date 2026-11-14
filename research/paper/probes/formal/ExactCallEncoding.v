(*
  ExactCallEncoding.v: representation-only leaf module.

  An ExactCall (FiniteDispatchCore) is the semantic object. The nat key below
  is a lookup representation used by the resolved-row seed. It lives outside
  FiniteDispatchCore so semantic dispatch does not depend on any encoding.
*)

From Coq Require Import List Bool Arith Lia.
Require Import FiniteDispatchCore.
Import ListNotations.

(*
  Canonical structural encoding of ExactCall into nat.

  pair_nat uses the unique factorization 2^left * odd(right), shifted by one.
  encode_type_list tags [] with 0 and cons with S(...), so list boundaries are
  structural rather than concatenated decimal/string encodings.

  Injectivity is proved below (encode_exact_call_injective), but no safety
  theorem may require it: structural ExactCall provenance is the semantic
  authority and encoded keys are only the lookup representation.
*)
Definition pair_nat (left right : nat) : nat :=
  Nat.pred ((Nat.pow 2 left) * (2 * right + 1)).

Fixpoint encode_type_list (types : list TypeId) : nat :=
  match types with
  | [] => 0
  | head :: tail => S (pair_nat head (encode_type_list tail))
  end.

Definition encode_exact_call (call : ExactCall) : nat :=
  pair_nat
    (call_receiver call)
    (pair_nat
      (call_selector call)
      (pair_nat
        (encode_type_list (call_arguments call))
        (call_generic call))).

Lemma pow2_odd_unique (a b r s : nat) :
  2 ^ a * (2 * r + 1) = 2 ^ b * (2 * s + 1) -> a = b /\ r = s.
Proof.
  revert b r s.
  induction a as [|a IH]; intros b r s H.
  - destruct b as [|b].
    + simpl in H. split; [reflexivity | lia].
    + exfalso. rewrite Nat.pow_succ_r' in H. simpl in H.
      assert (E : 2 * 2 ^ b * (2 * s + 1) = 2 * (2 ^ b * (2 * s + 1)))
        by (rewrite Nat.mul_assoc; reflexivity).
      lia.
  - destruct b as [|b].
    + exfalso. rewrite Nat.pow_succ_r' in H. simpl in H.
      assert (E : 2 * 2 ^ a * (2 * r + 1) = 2 * (2 ^ a * (2 * r + 1)))
        by (rewrite Nat.mul_assoc; reflexivity).
      lia.
    + rewrite !Nat.pow_succ_r' in H.
      rewrite <- !Nat.mul_assoc in H.
      assert (H' : 2 ^ a * (2 * r + 1) = 2 ^ b * (2 * s + 1)) by lia.
      destruct (IH b r s H') as [Hab Hrs].
      split; [lia | exact Hrs].
Qed.

Lemma pair_nat_injective (l1 r1 l2 r2 : nat) :
  pair_nat l1 r1 = pair_nat l2 r2 -> l1 = l2 /\ r1 = r2.
Proof.
  unfold pair_nat. intro H.
  assert (P1 : 2 ^ l1 * (2 * r1 + 1) <> 0).
  { apply Nat.neq_mul_0. split; [apply Nat.pow_nonzero; discriminate | lia]. }
  assert (P2 : 2 ^ l2 * (2 * r2 + 1) <> 0).
  { apply Nat.neq_mul_0. split; [apply Nat.pow_nonzero; discriminate | lia]. }
  apply pow2_odd_unique. lia.
Qed.

Lemma encode_type_list_injective (xs ys : list TypeId) :
  encode_type_list xs = encode_type_list ys -> xs = ys.
Proof.
  revert ys. induction xs as [|x xs IH]; intros [|y ys] H; simpl in H;
    try reflexivity; try discriminate.
  inversion H as [Hpair].
  apply pair_nat_injective in Hpair as [Hxy Htail].
  apply IH in Htail. subst. reflexivity.
Qed.

Theorem encode_exact_call_injective (c1 c2 : ExactCall) :
  encode_exact_call c1 = encode_exact_call c2 -> c1 = c2.
Proof.
  destruct c1 as [r1 s1 a1 g1], c2 as [r2 s2 a2 g2].
  unfold encode_exact_call; simpl. intro H.
  apply pair_nat_injective in H as [Hr H].
  apply pair_nat_injective in H as [Hs H].
  apply pair_nat_injective in H as [Ha Hg].
  apply encode_type_list_injective in Ha.
  subst. reflexivity.
Qed.
