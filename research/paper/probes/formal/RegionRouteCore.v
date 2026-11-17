(*
  Set-theoretic region route core (milestone M1 of
  docs/formal/typed-dispatch-core.md).

  FiniteDispatchCore.v models route domains as nominal type identities under a
  finite subtype closure. This file replaces the nominal slot with a Boolean
  region language (top, bottom, atom, union, intersection, complement)
  interpreted over one finite universe of exact runtime tags, and proves the
  route-algebra laws on that fragment:

    - subtyping is denotation inclusion, is decidable, and equals emptiness of
      the difference region;
    - an admitted route set (explicit meet arms, no equivalent distinct
      domains, result monotonicity) has exactly one least admitting arm for
      every runtime tuple that any arm admits;
    - the executable selector is sound and complete for that least arm;
    - the selected arm result refines every admitting arm result, so a call
      covered by arms whose results fit the caller result needs no outer
      result check;
    - additive publication into an admitted world preserves retained call
      proofs, and fresh reselection stays inside a retained arm result;
    - a checked boundary delivers only members of the caller result region.

  Scope limits. The atom theory is an abstract decidable oracle [u_inst]; the
  universe of exact runtime tags is finite and fixed. Generic binders,
  structural rows, recursive types, viewers, authority, and interception are
  outside this file.
*)

From Coq Require Import List Bool Arith.
Import ListNotations.

(* ------------------------------------------------------------------ *)
(* Semantic universe and regions                                       *)
(* ------------------------------------------------------------------ *)

Definition Tag := nat.
Definition AtomId := nat.

Record Universe := {
  u_tags : list Tag;
  u_inst : Tag -> AtomId -> bool
}.

Inductive Region :=
| RTop
| RBot
| RAtom (a : AtomId)
| RUnion (l r : Region)
| RInter (l r : Region)
| RCompl (r : Region).

Fixpoint memb (U : Universe) (r : Region) (t : Tag) : bool :=
  match r with
  | RTop => true
  | RBot => false
  | RAtom a => u_inst U t a
  | RUnion l r' => memb U l t || memb U r' t
  | RInter l r' => memb U l t && memb U r' t
  | RCompl r' => negb (memb U r' t)
  end.

Definition Den (U : Universe) (r : Region) (t : Tag) : Prop :=
  In t (u_tags U) /\ memb U r t = true.

Definition Sub (U : Universe) (a b : Region) : Prop :=
  forall t, Den U a t -> Den U b t.

Definition subb (U : Universe) (a b : Region) : bool :=
  forallb (fun t => implb (memb U a t) (memb U b t)) (u_tags U).

Definition emptyb (U : Universe) (r : Region) : bool :=
  forallb (fun t => negb (memb U r t)) (u_tags U).

Lemma subb_spec (U : Universe) (a b : Region) :
  subb U a b = true <->
  forall t, In t (u_tags U) -> memb U a t = true -> memb U b t = true.
Proof.
  unfold subb. split.
  - intros H t Hin Ha.
    pose proof (proj1 (forallb_forall _ _) H t Hin) as Ht.
    cbv beta in Ht. rewrite Ha in Ht. exact Ht.
  - intros H. apply forallb_forall. intros t Hin.
    destruct (memb U a t) eqn:E; simpl; [|reflexivity].
    apply H; assumption.
Qed.

Theorem subb_reflects_inclusion (U : Universe) (a b : Region) :
  subb U a b = true <-> Sub U a b.
Proof.
  split.
  - intros H t [Hin Ha]. split; [exact Hin|].
    exact (proj1 (subb_spec U a b) H t Hin Ha).
  - intros H. apply subb_spec. intros t Hin Ha.
    exact (proj2 (H t (conj Hin Ha))).
Qed.

Theorem sub_decidable (U : Universe) (a b : Region) :
  Sub U a b \/ ~ Sub U a b.
Proof.
  destruct (subb U a b) eqn:E.
  - left. apply subb_reflects_inclusion. exact E.
  - right. intro H. apply subb_reflects_inclusion in H.
    rewrite H in E. discriminate.
Qed.

Lemma sub_empty_list (U : Universe) (a b : Region) (l : list Tag) :
  forallb (fun t => implb (memb U a t) (memb U b t)) l =
  forallb (fun t => negb (memb U (RInter a (RCompl b)) t)) l.
Proof.
  induction l as [|t l IH]; simpl; [reflexivity|].
  rewrite IH. destruct (memb U a t), (memb U b t); reflexivity.
Qed.

Theorem sub_is_empty_difference (U : Universe) (a b : Region) :
  subb U a b = emptyb U (RInter a (RCompl b)).
Proof. unfold subb, emptyb. apply sub_empty_list. Qed.

Lemma subb_refl (U : Universe) (a : Region) : subb U a a = true.
Proof. apply subb_spec. intros t _ H. exact H. Qed.

Lemma subb_trans (U : Universe) (a b c : Region) :
  subb U a b = true -> subb U b c = true -> subb U a c = true.
Proof.
  intros H1 H2. apply subb_spec. intros t Hin Ha.
  apply (proj1 (subb_spec U b c) H2 t Hin).
  exact (proj1 (subb_spec U a b) H1 t Hin Ha).
Qed.

Lemma memb_not_empty (U : Universe) (r : Region) (t : Tag) :
  In t (u_tags U) -> memb U r t = true -> emptyb U r = false.
Proof.
  intros Hin Hm. destruct (emptyb U r) eqn:E; [|reflexivity].
  unfold emptyb in E.
  pose proof (proj1 (forallb_forall _ _) E t Hin) as Ht.
  cbv beta in Ht. rewrite Hm in Ht. discriminate.
Qed.

(* ------------------------------------------------------------------ *)
(* Argument packs                                                      *)
(* ------------------------------------------------------------------ *)

Definition Known (U : Universe) (ts : list Tag) : Prop :=
  Forall (fun t => In t (u_tags U)) ts.

Fixpoint pack_memb (U : Universe) (dom : list Region) (ts : list Tag) : bool :=
  match dom, ts with
  | [], [] => true
  | r :: dom', t :: ts' => memb U r t && pack_memb U dom' ts'
  | _, _ => false
  end.

Fixpoint pack_subb (U : Universe) (l r : list Region) : bool :=
  match l, r with
  | [], [] => true
  | a :: l', b :: r' => subb U a b && pack_subb U l' r'
  | _, _ => false
  end.

Fixpoint pack_inter (l r : list Region) : list Region :=
  match l, r with
  | a :: l', b :: r' => RInter a b :: pack_inter l' r'
  | _, _ => []
  end.

Definition pack_overlapb (U : Universe) (l r : list Region) : bool :=
  forallb (fun x => negb (emptyb U x)) (pack_inter l r).

Lemma pack_subb_refl (U : Universe) :
  forall l, pack_subb U l l = true.
Proof.
  induction l as [|a l IH]; simpl; [reflexivity|].
  rewrite subb_refl, IH. reflexivity.
Qed.

Lemma pack_subb_trans (U : Universe) :
  forall l m r,
    pack_subb U l m = true -> pack_subb U m r = true -> pack_subb U l r = true.
Proof.
  induction l as [|a l IH]; intros [|b m] [|c r] H1 H2;
    simpl in *; try discriminate; auto.
  apply andb_true_iff in H1 as [Hab H1].
  apply andb_true_iff in H2 as [Hbc H2].
  rewrite (subb_trans U a b c Hab Hbc). simpl. exact (IH m r H1 H2).
Qed.

Lemma pack_sub_memb (U : Universe) :
  forall l r ts,
    pack_subb U l r = true -> Known U ts ->
    pack_memb U l ts = true -> pack_memb U r ts = true.
Proof.
  induction l as [|a l IH]; intros [|b r] [|t ts] Hs Hk Hm;
    simpl in *; try discriminate; auto.
  apply andb_true_iff in Hs as [Hab Hs].
  apply andb_true_iff in Hm as [Ha Hm].
  inversion Hk as [|? ? Ht Hk']; subst.
  apply andb_true_iff. split.
  - exact (proj1 (subb_spec U a b) Hab t Ht Ha).
  - exact (IH r ts Hs Hk' Hm).
Qed.

Lemma pack_inter_memb (U : Universe) :
  forall l r ts,
    pack_memb U l ts = true -> pack_memb U r ts = true ->
    pack_memb U (pack_inter l r) ts = true.
Proof.
  induction l as [|a l IH]; intros [|b r] [|t ts] Hl Hr;
    simpl in *; try discriminate; auto.
  apply andb_true_iff in Hl as [Ha Hl].
  apply andb_true_iff in Hr as [Hb Hr].
  rewrite Ha, Hb. simpl. exact (IH r ts Hl Hr).
Qed.

Lemma pack_memb_nonempty (U : Universe) :
  forall d ts,
    Known U ts -> pack_memb U d ts = true ->
    forallb (fun x => negb (emptyb U x)) d = true.
Proof.
  induction d as [|r d IH]; intros [|t ts] Hk Hm;
    simpl in *; try discriminate; auto.
  apply andb_true_iff in Hm as [Hr Hm].
  inversion Hk as [|? ? Ht Hk']; subst.
  rewrite (memb_not_empty U r t Ht Hr). simpl. exact (IH ts Hk' Hm).
Qed.

(* ------------------------------------------------------------------ *)
(* Route arms and admission                                            *)
(* ------------------------------------------------------------------ *)

Record Arm := {
  arm_id : nat;
  arm_dom : list Region;
  arm_res : Region
}.

Definition admitsb (U : Universe) (a : Arm) (ts : list Tag) : bool :=
  pack_memb U (arm_dom a) ts.

Definition arm_leb (U : Universe) (a b : Arm) : bool :=
  pack_subb U (arm_dom a) (arm_dom b).

(* [m] is an explicit meet arm of [a] and [b]: below both and covering their
   whole overlap. *)
Definition is_meetb (U : Universe) (m a b : Arm) : bool :=
  arm_leb U m a && arm_leb U m b &&
  pack_subb U (pack_inter (arm_dom a) (arm_dom b)) (arm_dom m).

Definition meet_okb (U : Universe) (arms : list Arm) (a b : Arm) : bool :=
  negb (pack_overlapb U (arm_dom a) (arm_dom b)) ||
  existsb (fun m => is_meetb U m a b) arms.

Definition distinct_okb (U : Universe) (a b : Arm) : bool :=
  negb (arm_leb U a b && arm_leb U b a) || Nat.eqb (arm_id a) (arm_id b).

Definition monotone_okb (U : Universe) (a b : Arm) : bool :=
  negb (arm_leb U a b) || subb U (arm_res a) (arm_res b).

Definition admittedb (U : Universe) (arms : list Arm) : bool :=
  forallb
    (fun a =>
       forallb
         (fun b => meet_okb U arms a b && distinct_okb U a b && monotone_okb U a b)
         arms)
    arms.

Lemma admitted_pair (U : Universe) (arms : list Arm) (a b : Arm) :
  admittedb U arms = true -> In a arms -> In b arms ->
  meet_okb U arms a b = true /\
  distinct_okb U a b = true /\
  monotone_okb U a b = true.
Proof.
  intros H Ha Hb. unfold admittedb in H.
  pose proof (proj1 (forallb_forall _ _) H a Ha) as H1. cbv beta in H1.
  pose proof (proj1 (forallb_forall _ _) H1 b Hb) as H2. cbv beta in H2.
  apply andb_true_iff in H2 as [H2 Hm].
  apply andb_true_iff in H2 as [Hmeet Hd].
  auto.
Qed.

(* ------------------------------------------------------------------ *)
(* Least-arm selection                                                 *)
(* ------------------------------------------------------------------ *)

Definition Least (U : Universe) (arms : list Arm) (ts : list Tag) (a : Arm) : Prop :=
  In a arms /\
  admitsb U a ts = true /\
  forall b, In b arms -> admitsb U b ts = true -> arm_leb U a b = true.

Definition admitting (U : Universe) (arms : list Arm) (ts : list Tag) : list Arm :=
  filter (fun x => admitsb U x ts) arms.

Lemma lower_bound (U : Universe) (arms : list Arm) (ts : list Tag) :
  admittedb U arms = true -> Known U ts ->
  forall l,
    l <> [] ->
    (forall x, In x l -> In x arms /\ admitsb U x ts = true) ->
    exists m,
      In m arms /\ admitsb U m ts = true /\
      forall x, In x l -> arm_leb U m x = true.
Proof.
  intros Hadm Hk. induction l as [|a l IH]; intros Hne Hall.
  - exfalso. apply Hne. reflexivity.
  - destruct (Hall a (or_introl eq_refl)) as [Ha_in Ha_ad].
    destruct l as [|b l].
    + exists a. split; [exact Ha_in|]. split; [exact Ha_ad|].
      intros x [Hx|[]]. subst x. apply pack_subb_refl.
    + assert (Hne' : b :: l <> []) by discriminate.
      assert (Hall' : forall x, In x (b :: l) ->
                 In x arms /\ admitsb U x ts = true).
      { intros x Hx. apply Hall. right. exact Hx. }
      destruct (IH Hne' Hall') as [m' [Hm'_in [Hm'_ad Hm'_le]]].
      destruct (admitted_pair U arms a m' Hadm Ha_in Hm'_in) as [Hmeet _].
      assert (Hinter :
                pack_memb U (pack_inter (arm_dom a) (arm_dom m')) ts = true).
      { apply pack_inter_memb; [exact Ha_ad | exact Hm'_ad]. }
      assert (Hov : pack_overlapb U (arm_dom a) (arm_dom m') = true).
      { unfold pack_overlapb. exact (pack_memb_nonempty U _ ts Hk Hinter). }
      unfold meet_okb in Hmeet. rewrite Hov in Hmeet. simpl in Hmeet.
      apply existsb_exists in Hmeet as [m [Hm_in Hm]].
      unfold is_meetb in Hm.
      apply andb_true_iff in Hm as [Hm Hcov].
      apply andb_true_iff in Hm as [Hma Hmm'].
      exists m. split; [exact Hm_in|]. split.
      * exact (pack_sub_memb U _ _ ts Hcov Hk Hinter).
      * intros x [Hx|Hx]; [subst x; exact Hma|].
        exact (pack_subb_trans U _ _ _ Hmm' (Hm'_le x Hx)).
Qed.

(* ROUTE coherence: every admitted tuple has a least admitting arm. *)
Theorem least_exists (U : Universe) (arms : list Arm) (ts : list Tag) :
  admittedb U arms = true -> Known U ts ->
  (exists a, In a arms /\ admitsb U a ts = true) ->
  exists m, Least U arms ts m.
Proof.
  intros Hadm Hk [a [Ha Had]].
  assert (Hal : In a (admitting U arms ts)).
  { unfold admitting. apply filter_In. split; assumption. }
  assert (Hne : admitting U arms ts <> []).
  { intro E. rewrite E in Hal. exact Hal. }
  assert (Hall : forall x, In x (admitting U arms ts) ->
             In x arms /\ admitsb U x ts = true).
  { intros x Hx. unfold admitting in Hx. apply filter_In in Hx. exact Hx. }
  destruct (lower_bound U arms ts Hadm Hk _ Hne Hall) as [m [Hm [Hmad Hle]]].
  exists m. split; [exact Hm|]. split; [exact Hmad|].
  intros b Hb Hbad. apply Hle. unfold admitting. apply filter_In.
  split; assumption.
Qed.

(* ... and that arm is unique up to declaration identity. *)
Theorem least_unique (U : Universe) (arms : list Arm) (ts : list Tag) (a b : Arm) :
  admittedb U arms = true ->
  Least U arms ts a -> Least U arms ts b ->
  arm_id a = arm_id b.
Proof.
  intros Hadm [Ha [Had Hale]] [Hb [Hbd Hble]].
  destruct (admitted_pair U arms a b Hadm Ha Hb) as [_ [Hd _]].
  unfold distinct_okb in Hd.
  rewrite (Hale b Hb Hbd), (Hble a Ha Had) in Hd. simpl in Hd.
  apply Nat.eqb_eq. exact Hd.
Qed.

Definition leastb (U : Universe) (arms : list Arm) (ts : list Tag) (a : Arm) : bool :=
  admitsb U a ts &&
  forallb (fun b => implb (admitsb U b ts) (arm_leb U a b)) arms.

Definition select (U : Universe) (arms : list Arm) (ts : list Tag) : option Arm :=
  find (leastb U arms ts) arms.

Lemma leastb_sound (U : Universe) (arms : list Arm) (ts : list Tag) (a : Arm) :
  In a arms -> leastb U arms ts a = true -> Least U arms ts a.
Proof.
  intros Ha H. unfold leastb in H. apply andb_true_iff in H as [Had Hall].
  split; [exact Ha|]. split; [exact Had|].
  intros b Hb Hbad.
  pose proof (proj1 (forallb_forall _ _) Hall b Hb) as Hb'.
  cbv beta in Hb'. rewrite Hbad in Hb'. exact Hb'.
Qed.

Lemma leastb_complete (U : Universe) (arms : list Arm) (ts : list Tag) (a : Arm) :
  Least U arms ts a -> leastb U arms ts a = true.
Proof.
  intros [_ [Had Hle]]. unfold leastb. rewrite Had. simpl.
  apply forallb_forall. intros b Hb.
  destruct (admitsb U b ts) eqn:E; simpl; [|reflexivity].
  apply Hle; assumption.
Qed.

Theorem select_sound (U : Universe) (arms : list Arm) (ts : list Tag) (a : Arm) :
  select U arms ts = Some a -> Least U arms ts a.
Proof.
  unfold select. intros H. apply find_some in H as [Hin Hl].
  apply leastb_sound; assumption.
Qed.

Theorem select_complete (U : Universe) (arms : list Arm) (ts : list Tag) :
  admittedb U arms = true -> Known U ts ->
  (exists a, In a arms /\ admitsb U a ts = true) ->
  exists m, select U arms ts = Some m /\ Least U arms ts m.
Proof.
  intros Hadm Hk Hex.
  destruct (select U arms ts) as [m|] eqn:E.
  - exists m. split; [reflexivity|]. apply select_sound. exact E.
  - exfalso. destruct (least_exists U arms ts Hadm Hk Hex) as [m Hm].
    pose proof Hm as [Hm_in _].
    unfold select in E.
    pose proof (find_none _ _ E m Hm_in) as Hf.
    rewrite (leastb_complete U arms ts m Hm) in Hf. discriminate.
Qed.

(* ------------------------------------------------------------------ *)
(* Coverage, result preservation, proven sends                         *)
(* ------------------------------------------------------------------ *)

(* The selected arm refines every admitting arm. This is the fact behind both
   the proven-send result theorem and fresh reselection through Proceed. *)
Theorem selected_refines_admitting
  (U : Universe) (arms : list Arm) (ts : list Tag) (a b : Arm) :
  admittedb U arms = true ->
  select U arms ts = Some b ->
  In a arms -> admitsb U a ts = true ->
  subb U (arm_res b) (arm_res a) = true.
Proof.
  intros Hadm Hsel Ha Had.
  destruct (select_sound U arms ts b Hsel) as [Hb [_ Hle]].
  destruct (admitted_pair U arms b a Hadm Hb Ha) as [_ [_ Hmono]].
  unfold monotone_okb in Hmono. rewrite (Hle a Ha Had) in Hmono.
  simpl in Hmono. exact Hmono.
Qed.

(* A retained static call proof: covering arms [C] drawn from the route set,
   each with a result inside the caller result [R]. *)
Definition CallProof
  (U : Universe) (arms : list Arm) (A : list Region) (R : Region)
  (C : list Arm) : Prop :=
  (forall c, In c C -> In c arms) /\
  (forall ts, Known U ts -> pack_memb U A ts = true ->
     exists c, In c C /\ admitsb U c ts = true) /\
  (forall c, In c C -> subb U (arm_res c) R = true).

(* Coverage-selection-result: no route miss and no result widening for any
   runtime refinement of the static argument pack. *)
Theorem proven_send_safe
  (U : Universe) (arms : list Arm) (A : list Region) (R : Region)
  (C : list Arm) (ts : list Tag) :
  admittedb U arms = true ->
  CallProof U arms A R C ->
  Known U ts -> pack_memb U A ts = true ->
  exists a, select U arms ts = Some a /\ subb U (arm_res a) R = true.
Proof.
  intros Hadm [Hsub [Hcov Hres]] Hk HA.
  destruct (Hcov ts Hk HA) as [c [Hc Hcad]].
  assert (Hex : exists a, In a arms /\ admitsb U a ts = true).
  { exists c. split; [apply Hsub; exact Hc | exact Hcad]. }
  destruct (select_complete U arms ts Hadm Hk Hex) as [m [Hsel _]].
  exists m. split; [exact Hsel|].
  apply (subb_trans U _ (arm_res c)).
  - exact (selected_refines_admitting U arms ts c m Hadm Hsel (Hsub c Hc) Hcad).
  - exact (Hres c Hc).
Qed.

(* Delivered values inhabit the caller result region. *)
Theorem proven_send_result_member
  (U : Universe) (a : Arm) (R : Region) (v : Tag) :
  subb U (arm_res a) R = true ->
  In v (u_tags U) -> memb U (arm_res a) v = true ->
  memb U R v = true.
Proof. intros Hs Hin Hv. exact (proj1 (subb_spec U _ _) Hs v Hin Hv). Qed.

(* Executable brute-force call checker over the enumerated static domain. *)
Fixpoint tuples (U : Universe) (A : list Region) : list (list Tag) :=
  match A with
  | [] => [[]]
  | r :: A' =>
      flat_map (fun t => map (cons t) (tuples U A'))
               (filter (memb U r) (u_tags U))
  end.

Lemma tuples_complete (U : Universe) :
  forall A ts, Known U ts -> pack_memb U A ts = true -> In ts (tuples U A).
Proof.
  induction A as [|r A IH]; intros [|t ts] Hk Hm;
    simpl in *; try discriminate.
  - left. reflexivity.
  - apply andb_true_iff in Hm as [Hr Hm].
    inversion Hk as [|? ? Ht Hk']; subst.
    apply in_flat_map. exists t. split.
    + apply filter_In. split; assumption.
    + apply in_map. exact (IH ts Hk' Hm).
Qed.

Definition call_checkb
  (U : Universe) (arms : list Arm) (A : list Region) (R : Region) : bool :=
  forallb
    (fun ts =>
       match select U arms ts with
       | Some a => subb U (arm_res a) R
       | None => false
       end)
    (tuples U A).

Theorem call_checkb_sound
  (U : Universe) (arms : list Arm) (A : list Region) (R : Region)
  (ts : list Tag) :
  call_checkb U arms A R = true ->
  Known U ts -> pack_memb U A ts = true ->
  exists a, select U arms ts = Some a /\ subb U (arm_res a) R = true.
Proof.
  intros H Hk HA. unfold call_checkb in H.
  pose proof (proj1 (forallb_forall _ _) H ts (tuples_complete U A ts Hk HA)) as Ht.
  cbv beta in Ht.
  destruct (select U arms ts) as [a|]; [|discriminate].
  exists a. split; [reflexivity | exact Ht].
Qed.

(* ------------------------------------------------------------------ *)
(* Worlds: additive publication and fresh reselection                  *)
(* ------------------------------------------------------------------ *)

Definition Extends (arms0 arms1 : list Arm) : Prop :=
  forall a, In a arms0 -> In a arms1.

Lemma call_proof_extends
  (U : Universe) (arms0 arms1 : list Arm) (A : list Region) (R : Region)
  (C : list Arm) :
  Extends arms0 arms1 -> CallProof U arms0 A R C -> CallProof U arms1 A R C.
Proof.
  intros Hext [Hsub [Hcov Hres]]. split; [|split]; auto.
Qed.

(* WORLD-PROOF-STABLE for additive publication: admission of the candidate
   world is the only extra premise. *)
Theorem additive_publication_stable
  (U : Universe) (arms0 arms1 : list Arm) (A : list Region) (R : Region)
  (C : list Arm) (ts : list Tag) :
  admittedb U arms1 = true -> Extends arms0 arms1 ->
  CallProof U arms0 A R C ->
  Known U ts -> pack_memb U A ts = true ->
  exists a, select U arms1 ts = Some a /\ subb U (arm_res a) R = true.
Proof.
  intros Hadm Hext Hproof.
  apply proven_send_safe with (C := C); [exact Hadm|].
  exact (call_proof_extends U arms0 arms1 A R C Hext Hproof).
Qed.

(* Proceed retains a declared arm, not a selected method. Reselection in any
   admitted world still containing that arm stays inside its result. *)
Theorem proceed_reselection_safe
  (U : Universe) (arms1 : list Arm) (a : Arm) (ts : list Tag) :
  admittedb U arms1 = true -> In a arms1 ->
  Known U ts -> admitsb U a ts = true ->
  exists b, select U arms1 ts = Some b /\
            subb U (arm_res b) (arm_res a) = true.
Proof.
  intros Hadm Ha Hk Had.
  assert (Hex : exists x, In x arms1 /\ admitsb U x ts = true).
  { exists a. split; assumption. }
  destruct (select_complete U arms1 ts Hadm Hk Hex) as [b [Hsel _]].
  exists b. split; [exact Hsel|].
  exact (selected_refines_admitting U arms1 ts a b Hadm Hsel Ha Had).
Qed.

(* ------------------------------------------------------------------ *)
(* Checked boundary                                                    *)
(* ------------------------------------------------------------------ *)

Inductive Outcome :=
| Return (v : Tag)
| RaiseTypeError.

Definition checked_deliver (U : Universe) (R : Region) (v : Tag) : Outcome :=
  if memb U R v then Return v else RaiseTypeError.

Theorem checked_boundary_safe (U : Universe) (R : Region) (v v' : Tag) :
  checked_deliver U R v = Return v' -> v' = v /\ memb U R v' = true.
Proof.
  unfold checked_deliver. destruct (memb U R v) eqn:E; intros H.
  - inversion H; subst. split; [reflexivity | exact E].
  - discriminate.
Qed.

(* ------------------------------------------------------------------ *)
(* Closed witnesses: the theory is not vacuous                         *)
(* ------------------------------------------------------------------ *)

Module RegionWitness.

  (* Tags: 0 Dog, 1 Cat, 2 Robot. Atoms: 0 Animal, 1 Pet, 2 Dog. *)
  Definition inst (t a : nat) : bool :=
    match a, t with
    | 0, 0 => true
    | 0, 1 => true
    | 1, 0 => true
    | 1, 2 => true
    | 2, 0 => true
    | _, _ => false
    end.

  Definition U := {| u_tags := [0; 1; 2]; u_inst := inst |}.

  Definition animal := RAtom 0.
  Definition pet := RAtom 1.
  Definition dog := RAtom 2.

  Definition on_animal := {| arm_id := 0; arm_dom := [animal]; arm_res := animal |}.
  Definition on_pet := {| arm_id := 1; arm_dom := [pet]; arm_res := pet |}.
  Definition on_both :=
    {| arm_id := 2; arm_dom := [RInter animal pet]; arm_res := dog |}.
  Definition on_both_wide :=
    {| arm_id := 2; arm_dom := [RInter animal pet]; arm_res := RTop |}.

  (* The overlap Animal & Pet is neither operand, yet equals Dog. *)
  Example meet_is_neither_operand :
    subb U (RInter animal pet) animal = true /\
    subb U animal (RInter animal pet) = false /\
    subb U pet (RInter animal pet) = false /\
    subb U (RInter animal pet) dog = true /\
    subb U dog (RInter animal pet) = true.
  Proof. vm_compute. repeat split. Qed.

  Example unordered_overlap_rejected :
    admittedb U [on_animal; on_pet] = false.
  Proof. vm_compute. reflexivity. Qed.

  Example explicit_meet_admitted :
    admittedb U [on_animal; on_pet; on_both] = true.
  Proof. vm_compute. reflexivity. Qed.

  Example widening_meet_rejected :
    admittedb U [on_animal; on_pet; on_both_wide] = false.
  Proof. vm_compute. reflexivity. Qed.

  Example dog_selects_meet :
    select U [on_animal; on_pet; on_both] [0] = Some on_both.
  Proof. vm_compute. reflexivity. Qed.

  Example cat_selects_animal :
    select U [on_animal; on_pet; on_both] [1] = Some on_animal.
  Proof. vm_compute. reflexivity. Qed.

  Example union_call_checked :
    call_checkb U [on_animal; on_pet; on_both] [RUnion animal pet]
                (RUnion animal pet) = true.
  Proof. vm_compute. reflexivity. Qed.

  Example uncovered_call_rejected :
    call_checkb U [on_animal] [RTop] RTop = false.
  Proof. vm_compute. reflexivity. Qed.

End RegionWitness.
