(*
  STATUS: UNCHECKED ROCQ/COQ SEMANTIC KERNEL.

  This file is the next layer below BehaviorWorldSeed.v. It replaces the
  seed's Nat.le result ordering and already-resolved integer call keys with
  explicit finite nominal type identities, exact call tuples, route arms,
  componentwise admission/specificity, unique-least selection, and route
  result monotonicity.

  No command has parsed, compiled, or checked this source. It is intentionally
  limited to an unconditional, fixed finite type universe. Conditional guards,
  structural types, open-world type creation, proxy/interception transforms,
  bilateral operator decline, and production key encoding remain outside this
  kernel and must be added only with explicit correspondence obligations.
*)

From Coq Require Import List Bool Arith.
Import ListNotations.

Definition TypeId := nat.
Definition SelectorId := nat.
Definition GenericId := nat.
Definition ArmId := nat.
Definition BindingId := nat.

Definition nat_pair_eqb (left right : nat * nat) : bool :=
  Nat.eqb (fst left) (fst right) && Nat.eqb (snd left) (snd right).

Definition pair_inb (needle : nat * nat) (pairs : list (nat * nat)) : bool :=
  existsb (fun pair => nat_pair_eqb needle pair) pairs.


Lemma finite_forallb_true_forall {A : Type}
    (f : A -> bool) (xs : list A) :
  forallb f xs = true ->
  forall x, In x xs -> f x = true.
Proof.
  induction xs as [|head tail IH]; intros Hcheck x Hin.
  - contradiction.
  - simpl in Hcheck.
    apply andb_true_iff in Hcheck as [Hhead Htail].
    simpl in Hin.
    destruct Hin as [Heq | Hin].
    + subst x. exact Hhead.
    + eapply IH; eauto.
Qed.

(*
  subtype_pairs is the finite reflexive-transitive subtype closure used by the
  executable kernel. A later bridge should derive this closure from Telos's
  canonical parent graph and prove equality with production subtype queries.
*)
Record FiniteTypes := {
  finite_types : list TypeId;
  runtime_types : list TypeId;
  subtype_pairs : list (TypeId * TypeId)
}.

Definition type_knownb (g : FiniteTypes) (t : TypeId) : bool :=
  existsb (Nat.eqb t) (finite_types g).

Definition runtime_typeb (g : FiniteTypes) (t : TypeId) : bool :=
  existsb (Nat.eqb t) (runtime_types g).

Definition subtypeb (g : FiniteTypes) (child parent : TypeId) : bool :=
  pair_inb (child, parent) (subtype_pairs g).

Definition reflexive_subtypingb (g : FiniteTypes) : bool :=
  forallb (fun t => subtypeb g t t) (finite_types g).

Definition runtime_types_knownb (g : FiniteTypes) : bool :=
  forallb (type_knownb g) (runtime_types g).

Definition subtype_pairs_knownb (g : FiniteTypes) : bool :=
  forallb
    (fun pair => type_knownb g (fst pair) && type_knownb g (snd pair))
    (subtype_pairs g).

Definition transitive_atb (g : FiniteTypes) (left right : TypeId) : bool :=
  forallb
    (fun upper =>
       if subtypeb g left right && subtypeb g right upper
       then subtypeb g left upper
       else true)
    (finite_types g).

Definition transitive_subtypingb (g : FiniteTypes) : bool :=
  forallb
    (fun left =>
       forallb
         (fun right => transitive_atb g left right)
         (finite_types g))
    (finite_types g).

Definition finite_types_validb (g : FiniteTypes) : bool :=
  runtime_types_knownb g &&
  subtype_pairs_knownb g &&
  reflexive_subtypingb g &&
  transitive_subtypingb g.

Fixpoint nat_list_eqb (left right : list nat) : bool :=
  match left, right with
  | [], [] => true
  | l :: left_tail, r :: right_tail =>
      Nat.eqb l r && nat_list_eqb left_tail right_tail
  | _, _ => false
  end.

Fixpoint nat_pair_list_eqb
    (left right : list (nat * nat)) : bool :=
  match left, right with
  | [], [] => true
  | l :: left_tail, r :: right_tail =>
      nat_pair_eqb l r && nat_pair_list_eqb left_tail right_tail
  | _, _ => false
  end.

Definition finite_types_eqb (left right : FiniteTypes) : bool :=
  nat_list_eqb (finite_types left) (finite_types right) &&
  (nat_list_eqb (runtime_types left) (runtime_types right) &&
   nat_pair_list_eqb (subtype_pairs left) (subtype_pairs right)).

Definition FiniteTypesEqbExact : Prop :=
  forall left right,
    finite_types_eqb left right = true <-> left = right.

Lemma nat_pair_eqb_refl (pair : nat * nat) :
  nat_pair_eqb pair pair = true.
Proof.
  destruct pair as [left right].
  unfold nat_pair_eqb. simpl.
  rewrite Nat.eqb_refl, Nat.eqb_refl. reflexivity.
Qed.

Lemma nat_pair_eqb_exact (left right : nat * nat) :
  nat_pair_eqb left right = true <-> left = right.
Proof.
  destruct left as [ll lr], right as [rl rr].
  unfold nat_pair_eqb. simpl.
  rewrite andb_true_iff.
  split.
  - intros [Hl Hr].
    apply Nat.eqb_eq in Hl.
    apply Nat.eqb_eq in Hr.
    subst. reflexivity.
  - intro H. inversion H. subst.
    split; apply Nat.eqb_refl.
Qed.

Lemma type_knownb_sound (g : FiniteTypes) (t : TypeId) :
  type_knownb g t = true -> In t (finite_types g).
Proof.
  unfold type_knownb.
  rewrite existsb_exists.
  intros [candidate [Hin Heq]].
  apply Nat.eqb_eq in Heq.
  subst candidate. exact Hin.
Qed.

Lemma type_knownb_complete (g : FiniteTypes) (t : TypeId) :
  In t (finite_types g) -> type_knownb g t = true.
Proof.
  unfold type_knownb.
  rewrite existsb_exists.
  intro Hin.
  exists t. split; [exact Hin | apply Nat.eqb_refl].
Qed.

Lemma pair_inb_sound
    (needle : nat * nat) (pairs : list (nat * nat)) :
  pair_inb needle pairs = true -> In needle pairs.
Proof.
  unfold pair_inb.
  rewrite existsb_exists.
  intros [candidate [Hin Heq]].
  apply nat_pair_eqb_exact in Heq.
  subst candidate. exact Hin.
Qed.

Lemma subtypeb_known_endpoints
    (g : FiniteTypes) (left right : TypeId) :
  subtype_pairs_knownb g = true ->
  subtypeb g left right = true ->
  In left (finite_types g) /\ In right (finite_types g).
Proof.
  intros Hknown Hsub.
  unfold subtype_pairs_knownb in Hknown.
  unfold subtypeb in Hsub.
  apply pair_inb_sound in Hsub.
  pose proof
    (finite_forallb_true_forall
       (fun pair =>
          type_knownb g (fst pair) && type_knownb g (snd pair))
       (subtype_pairs g) Hknown (left, right) Hsub) as Hpair.
  simpl in Hpair.
  apply andb_true_iff in Hpair as [Hleft Hright].
  split; apply type_knownb_sound; assumption.
Qed.

Lemma finite_types_subtypeb_transitive
    (g : FiniteTypes) (left middle right : TypeId) :
  finite_types_validb g = true ->
  subtypeb g left middle = true ->
  subtypeb g middle right = true ->
  subtypeb g left right = true.
Proof.
  intros Hvalid Hleftmiddle Hmiddleright.
  unfold finite_types_validb in Hvalid.
  apply andb_true_iff in Hvalid as [Hbefore Htransitive].
  apply andb_true_iff in Hbefore as [Hbefore _].
  apply andb_true_iff in Hbefore as [_ Hpairs].
  destruct
    (subtypeb_known_endpoints g left middle Hpairs Hleftmiddle)
    as [Hleft Hmiddle].
  destruct
    (subtypeb_known_endpoints g middle right Hpairs Hmiddleright)
    as [_ Hright].
  unfold transitive_subtypingb in Htransitive.
  pose proof
    (finite_forallb_true_forall
       (fun candidate =>
          forallb
            (fun parent => transitive_atb g candidate parent)
            (finite_types g))
       (finite_types g) Htransitive left Hleft) as Hleftcheck.
  pose proof
    (finite_forallb_true_forall
       (fun parent => transitive_atb g left parent)
       (finite_types g) Hleftcheck middle Hmiddle) as Hpaircheck.
  unfold transitive_atb in Hpaircheck.
  pose proof
    (finite_forallb_true_forall
       (fun upper =>
          if subtypeb g left middle && subtypeb g middle upper
          then subtypeb g left upper
          else true)
       (finite_types g) Hpaircheck right Hright) as Hresult.
  rewrite Hleftmiddle, Hmiddleright in Hresult.
  simpl in Hresult.
  exact Hresult.
Qed.

Lemma nat_list_eqb_refl (values : list nat) :
  nat_list_eqb values values = true.
Proof.
  induction values as [|head tail IH]; simpl.
  - reflexivity.
  - rewrite Nat.eqb_refl, IH. reflexivity.
Qed.

Lemma nat_list_eqb_exact (left right : list nat) :
  nat_list_eqb left right = true <-> left = right.
Proof.
  revert right.
  induction left as [|lh lt IH]; intros right; destruct right as [|rh rt]; simpl.
  - split; auto.
  - split; intro H; discriminate.
  - split; intro H; discriminate.
  - rewrite andb_true_iff.
    split.
    + intros [Hhead Htail].
      apply Nat.eqb_eq in Hhead.
      apply IH in Htail.
      subst. reflexivity.
    + intro H. inversion H. subst.
      split; [apply Nat.eqb_refl | apply nat_list_eqb_refl].
Qed.

Lemma nat_pair_list_eqb_refl (values : list (nat * nat)) :
  nat_pair_list_eqb values values = true.
Proof.
  induction values as [|head tail IH]; simpl.
  - reflexivity.
  - rewrite nat_pair_eqb_refl, IH. reflexivity.
Qed.

Lemma nat_pair_list_eqb_exact
    (left right : list (nat * nat)) :
  nat_pair_list_eqb left right = true <-> left = right.
Proof.
  revert right.
  induction left as [|lh lt IH]; intros right; destruct right as [|rh rt]; simpl.
  - split; auto.
  - split; intro H; discriminate.
  - split; intro H; discriminate.
  - rewrite andb_true_iff.
    split.
    + intros [Hhead Htail].
      apply nat_pair_eqb_exact in Hhead.
      apply IH in Htail.
      subst. reflexivity.
    + intro H. inversion H. subst.
      split; [apply nat_pair_eqb_refl | apply nat_pair_list_eqb_refl].
Qed.

Theorem finite_types_eqb_exact :
  FiniteTypesEqbExact.
Proof.
  unfold FiniteTypesEqbExact.
  intros left right.
  destruct left as [left_types left_runtime left_pairs].
  destruct right as [right_types right_runtime right_pairs].
  unfold finite_types_eqb. simpl.
  split.
  - intro H.
    apply andb_true_iff in H.
    destruct H as [Htypes Hrest].
    apply andb_true_iff in Hrest.
    destruct Hrest as [Hruntime Hpairs].
    apply nat_list_eqb_exact in Htypes.
    apply nat_list_eqb_exact in Hruntime.
    apply nat_pair_list_eqb_exact in Hpairs.
    subst. reflexivity.
  - intro H. inversion H. subst.
    apply andb_true_iff.
    split.
    + apply nat_list_eqb_refl.
    + apply andb_true_iff.
      split.
      * apply nat_list_eqb_refl.
      * apply nat_pair_list_eqb_refl.
Qed.

Fixpoint vector_subtypeb
    (g : FiniteTypes) (actual expected : list TypeId) : bool :=
  match actual, expected with
  | [], [] => true
  | a :: actual_tail, e :: expected_tail =>
      subtypeb g a e && vector_subtypeb g actual_tail expected_tail
  | _, _ => false
  end.

Record ExactCall := {
  call_receiver : TypeId;
  call_selector : SelectorId;
  call_arguments : list TypeId;
  call_generic : GenericId
}.

Record Arm := {
  arm_id : ArmId;
  arm_parameters : list TypeId;
  arm_result : TypeId;
  arm_binding : BindingId
}.

Definition arm_admitsb (g : FiniteTypes) (call : ExactCall) (arm : Arm) : bool :=
  vector_subtypeb g (call_arguments call) (arm_parameters arm).

Definition arm_leqb (g : FiniteTypes) (left right : Arm) : bool :=
  vector_subtypeb g (arm_parameters left) (arm_parameters right).

Definition admitting_arms
    (g : FiniteTypes) (call : ExactCall) (arms : list Arm) : list Arm :=
  filter (arm_admitsb g call) arms.

Definition least_amongb (g : FiniteTypes) (arms : list Arm) (candidate : Arm) : bool :=
  forallb (fun other => arm_leqb g candidate other) arms.

Definition least_arms (g : FiniteTypes) (arms : list Arm) : list Arm :=
  filter (least_amongb g arms) arms.

Inductive Selection :=
| Selected : Arm -> Selection
| Miss : Selection
| Ambiguous : Selection.

Definition select_arms
    (g : FiniteTypes) (call : ExactCall) (arms : list Arm) : Selection :=
  let admitted := admitting_arms g call arms in
  match admitted with
  | [] => Miss
  | _ =>
      match least_arms g admitted with
      | [winner] => Selected winner
      | _ => Ambiguous
      end
  end.


Definition SelectedLeast
    (g : FiniteTypes)
    (call : ExactCall)
    (arms : list Arm)
    (winner : Arm) : Prop :=
  In winner arms /\
  arm_admitsb g call winner = true /\
  (forall other,
     In other arms ->
     arm_admitsb g call other = true ->
     arm_leqb g winner other = true) /\
  (forall candidate,
     In candidate arms ->
     arm_admitsb g call candidate = true ->
     (forall other,
        In other arms ->
        arm_admitsb g call other = true ->
        arm_leqb g candidate other = true) ->
     candidate = winner).

Lemma admitted_arm_in_source
    (g : FiniteTypes)
    (call : ExactCall)
    (arms : list Arm)
    (arm : Arm) :
  In arm (admitting_arms g call arms) ->
  In arm arms /\ arm_admitsb g call arm = true.
Proof.
  unfold admitting_arms.
  rewrite filter_In.
  intro H. exact H.
Qed.

Lemma source_admitted_in_filtered
    (g : FiniteTypes)
    (call : ExactCall)
    (arms : list Arm)
    (arm : Arm) :
  In arm arms ->
  arm_admitsb g call arm = true ->
  In arm (admitting_arms g call arms).
Proof.
  intros Hin Hadmits.
  unfold admitting_arms.
  rewrite filter_In.
  split; assumption.
Qed.

Lemma least_arm_in_admitted
    (g : FiniteTypes)
    (admitted : list Arm)
    (arm : Arm) :
  In arm (least_arms g admitted) ->
  In arm admitted /\ least_amongb g admitted arm = true.
Proof.
  unfold least_arms.
  rewrite filter_In.
  intro H. exact H.
Qed.

Lemma admitted_least_in_filtered
    (g : FiniteTypes)
    (admitted : list Arm)
    (arm : Arm) :
  In arm admitted ->
  least_amongb g admitted arm = true ->
  In arm (least_arms g admitted).
Proof.
  intros Hin Hleast.
  unfold least_arms.
  rewrite filter_In.
  split; assumption.
Qed.

Lemma least_amongb_sound
    (g : FiniteTypes)
    (admitted : list Arm)
    (candidate : Arm) :
  least_amongb g admitted candidate = true ->
  forall other, In other admitted ->
    arm_leqb g candidate other = true.
Proof.
  unfold least_amongb.
  intro Hleast.
  intros other Hother.
  eapply finite_forallb_true_forall; eauto.
Qed.

Lemma least_amongb_complete
    (g : FiniteTypes)
    (admitted : list Arm)
    (candidate : Arm) :
  (forall other, In other admitted ->
     arm_leqb g candidate other = true) ->
  least_amongb g admitted candidate = true.
Proof.
  unfold least_amongb.
  intro Hall.
  apply forallb_forall.
  intros other Hother.
  apply Hall. exact Hother.
Qed.

Theorem select_arms_selected_least
    (g : FiniteTypes)
    (call : ExactCall)
    (arms : list Arm)
    (winner : Arm) :
  select_arms g call arms = Selected winner ->
  SelectedLeast g call arms winner.
Proof.
  unfold select_arms.
  remember (admitting_arms g call arms) as admitted eqn:Hadmitted.
  destruct admitted as [|first admitted_tail]; try discriminate.
  remember (least_arms g (first :: admitted_tail)) as least eqn:Hleast.
  destruct least as [|selected least_tail]; try discriminate.
  destruct least_tail as [|extra rest]; try discriminate.
  intro Hselected.
  inversion Hselected; subst selected.
  assert (HwinnerLeast :
    In winner (least_arms g (first :: admitted_tail))).
  {
    rewrite <- Hleast. simpl. left. reflexivity.
  }
  destruct
    (least_arm_in_admitted
       g (first :: admitted_tail) winner HwinnerLeast)
    as [HwinnerAdmitted HwinnerLeastb].
  assert (HwinnerSource :
    In winner arms /\ arm_admitsb g call winner = true).
  {
    apply admitted_arm_in_source.
    rewrite <- Hadmitted.
    exact HwinnerAdmitted.
  }
  destruct HwinnerSource as [HwinnerIn HwinnerAdmits].
  split; [exact HwinnerIn |].
  split; [exact HwinnerAdmits |].
  split.
  - intros other HotherIn HotherAdmits.
    apply least_amongb_sound with (admitted := first :: admitted_tail).
    + exact HwinnerLeastb.
    + rewrite Hadmitted.
      apply source_admitted_in_filtered; assumption.
  - intros candidate HcandidateIn HcandidateAdmits HcandidateLeast.
    assert (HcandidateAdmitted :
      In candidate (first :: admitted_tail)).
    {
      rewrite Hadmitted.
      apply source_admitted_in_filtered; assumption.
    }
    assert (HcandidateLeastb :
      least_amongb g (first :: admitted_tail) candidate = true).
    {
      apply least_amongb_complete.
      intros other HotherAdmitted.
      destruct
        (admitted_arm_in_source
           g call arms other) as [HotherIn HotherAdmits].
      - rewrite <- Hadmitted. exact HotherAdmitted.
      - apply HcandidateLeast; assumption.
    }
    assert (HcandidateInLeast :
      In candidate (least_arms g (first :: admitted_tail))).
    {
      apply admitted_least_in_filtered; assumption.
    }
    rewrite <- Hleast in HcandidateInLeast.
    simpl in HcandidateInLeast.
    destruct HcandidateInLeast as [Heq | Hfalse].
    + symmetry. exact Heq.
    + contradiction.
Qed.

Record RouteEntry := {
  route_receiver : TypeId;
  route_selector : SelectorId;
  route_arms : list Arm
}.

Definition route_key_eqb
    (receiver : TypeId) (selector : SelectorId) (entry : RouteEntry) : bool :=
  Nat.eqb receiver (route_receiver entry) &&
  Nat.eqb selector (route_selector entry).

Definition exact_entry
    (entries : list RouteEntry) (receiver : TypeId) (selector : SelectorId)
    : option RouteEntry :=
  match filter (route_key_eqb receiver selector) entries with
  | [entry] => Some entry
  | _ => None
  end.

Definition arm_types_knownb (g : FiniteTypes) (arm : Arm) : bool :=
  type_knownb g (arm_result arm) &&
  forallb (type_knownb g) (arm_parameters arm).

Definition arm_ids_uniqueb (arms : list Arm) : bool :=
  let ids := map arm_id arms in
  Nat.eqb (length ids) (length (nodup Nat.eq_dec ids)).

Definition arm_arity (arm : Arm) : nat :=
  length (arm_parameters arm).

Definition same_arityb (arms : list Arm) : bool :=
  match arms with
  | [] => true
  | first :: tail =>
      forallb (fun arm => Nat.eqb (arm_arity arm) (arm_arity first)) tail
  end.

Fixpoint route_keys_uniqueb (entries : list RouteEntry) : bool :=
  match entries with
  | [] => true
  | entry :: tail =>
      negb
        (existsb
           (fun other =>
              Nat.eqb (route_receiver entry) (route_receiver other) &&
              Nat.eqb (route_selector entry) (route_selector other))
           tail)
      && route_keys_uniqueb tail
  end.

(*
  Result monotonicity is independent of retained call certificates:
  whenever one arm domain is at least as specific as another comparable arm
  domain, the more-specific arm's result must be a subtype of the broader
  arm's result.
*)
Definition arm_result_monotone_pairb
    (g : FiniteTypes) (specific broad : Arm) : bool :=
  if Nat.eqb (arm_id specific) (arm_id broad)
  then true
  else
    if arm_leqb g specific broad
    then subtypeb g (arm_result specific) (arm_result broad)
    else true.

Definition route_result_monotoneb (g : FiniteTypes) (arms : list Arm) : bool :=
  forallb
    (fun specific =>
       forallb
         (fun broad => arm_result_monotone_pairb g specific broad)
         arms)
    arms.


Theorem route_result_monotoneb_sound
    (g : FiniteTypes)
    (arms : list Arm) :
  route_result_monotoneb g arms = true ->
  forall specific broad,
    In specific arms ->
    In broad arms ->
    arm_id specific <> arm_id broad ->
    arm_leqb g specific broad = true ->
    subtypeb g (arm_result specific) (arm_result broad) = true.
Proof.
  unfold route_result_monotoneb.
  intros Hcheck specific broad Hspecific Hbroad Hdistinct Hle.
  pose proof
    (finite_forallb_true_forall
       (fun candidate =>
          forallb
            (fun target => arm_result_monotone_pairb g candidate target)
            arms)
       arms Hcheck specific Hspecific) as HspecificCheck.
  pose proof
    (finite_forallb_true_forall
       (fun target => arm_result_monotone_pairb g specific target)
       arms HspecificCheck broad Hbroad) as Hpair.
  unfold arm_result_monotone_pairb in Hpair.
  destruct (Nat.eqb (arm_id specific) (arm_id broad)) eqn:Hsame.
  - apply Nat.eqb_eq in Hsame. contradiction.
  - rewrite Hle in Hpair. exact Hpair.
Qed.

Definition same_parameter_domainb
    (g : FiniteTypes) (left right : Arm) : bool :=
  arm_leqb g left right && arm_leqb g right left.

Definition no_equivalent_distinct_domainsb
    (g : FiniteTypes) (arms : list Arm) : bool :=
  forallb
    (fun left =>
       forallb
         (fun right =>
            if Nat.eqb (arm_id left) (arm_id right)
            then true
            else negb (same_parameter_domainb g left right))
         arms)
    arms.

Definition route_arms_well_formedb
    (g : FiniteTypes) (arms : list Arm) : bool :=
  arm_ids_uniqueb arms &&
  same_arityb arms &&
  forallb (arm_types_knownb g) arms &&
  no_equivalent_distinct_domainsb g arms &&
  route_result_monotoneb g arms.

Definition call_result_okb
    (g : FiniteTypes) (result_bound : TypeId) (selection : Selection) : bool :=
  match selection with
  | Selected arm => subtypeb g (arm_result arm) result_bound
  | Miss => false
  | Ambiguous => false
  end.

Definition CallPointSatisfied
    (g : FiniteTypes) (arms : list Arm) (call : ExactCall)
    (result_bound : TypeId) : Prop :=
  exists winner,
    select_arms g call arms = Selected winner /\
    subtypeb g (arm_result winner) result_bound = true.

Lemma call_result_okb_sound
    (g : FiniteTypes) (arms : list Arm) (call : ExactCall)
    (result_bound : TypeId) :
  call_result_okb g result_bound (select_arms g call arms) = true ->
  CallPointSatisfied g arms call result_bound.
Proof.
  unfold call_result_okb, CallPointSatisfied.
  destruct (select_arms g call arms) as [winner | |] eqn:Hselection;
    simpl; try discriminate.
  intro Hresult.
  exists winner. split.
  - reflexivity.
  - exact Hresult.
Qed.

(*
  Exact domain generation for a Call certificate is deliberately represented
  as a direct cartesian product over runtime types below static bounds. It does
  not accept a producer-supplied list as the semantic definition.
*)
Definition runtime_subtypes
    (g : FiniteTypes) (bound : TypeId) : list TypeId :=
  filter (fun exact => subtypeb g exact bound) (runtime_types g).


Lemma runtime_typeb_sound
    (g : FiniteTypes) (t : TypeId) :
  runtime_typeb g t = true ->
  In t (runtime_types g).
Proof.
  unfold runtime_typeb.
  rewrite existsb_exists.
  intros [candidate [Hin Heq]].
  apply Nat.eqb_eq in Heq.
  subst candidate. exact Hin.
Qed.

Lemma runtime_typeb_complete
    (g : FiniteTypes) (t : TypeId) :
  In t (runtime_types g) ->
  runtime_typeb g t = true.
Proof.
  unfold runtime_typeb.
  rewrite existsb_exists.
  intro Hin.
  exists t. split; [exact Hin | apply Nat.eqb_refl].
Qed.

Lemma runtime_subtypes_sound
    (g : FiniteTypes) (bound exact : TypeId) :
  In exact (runtime_subtypes g bound) ->
  runtime_typeb g exact = true /\
  subtypeb g exact bound = true.
Proof.
  unfold runtime_subtypes.
  rewrite filter_In.
  intros [Hin Hsub].
  split.
  - apply runtime_typeb_complete. exact Hin.
  - exact Hsub.
Qed.

Lemma runtime_subtypes_complete
    (g : FiniteTypes) (bound exact : TypeId) :
  runtime_typeb g exact = true ->
  subtypeb g exact bound = true ->
  In exact (runtime_subtypes g bound).
Proof.
  intros Hruntime Hsub.
  unfold runtime_subtypes.
  rewrite filter_In.
  split.
  - apply runtime_typeb_sound. exact Hruntime.
  - exact Hsub.
Qed.

Fixpoint cartesian_type_vectors
    (columns : list (list TypeId)) : list (list TypeId) :=
  match columns with
  | [] => [[]]
  | column :: tail =>
      flat_map
        (fun head =>
           map (fun rest => head :: rest) (cartesian_type_vectors tail))
        column
  end.


Lemma cartesian_type_vectors_sound
    (columns : list (list TypeId)) (values : list TypeId) :
  In values (cartesian_type_vectors columns) ->
  Forall2 (fun value column => In value column) values columns.
Proof.
  revert values.
  induction columns as [|column columns IH]; intros values Hin.
  - simpl in Hin. destruct Hin as [Heq | Hfalse].
    + subst values. constructor.
    + contradiction.
  - simpl in Hin.
    apply in_flat_map in Hin.
    destruct Hin as [head [Hhead HinMap]].
    apply in_map_iff in HinMap.
    destruct HinMap as [rest [Heq Hrest]].
    subst values.
    constructor.
    + exact Hhead.
    + apply IH. exact Hrest.
Qed.


Lemma cartesian_type_vectors_complete
    (columns : list (list TypeId)) (values : list TypeId) :
  Forall2 (fun value column => In value column) values columns ->
  In values (cartesian_type_vectors columns).
Proof.
  intro H.
  induction H as [|value column values columns HinColumn Htail IH].
  - simpl. left. reflexivity.
  - simpl.
    apply in_flat_map.
    exists value. split.
    + exact HinColumn.
    + apply in_map. exact IH.
Qed.

Lemma runtime_argument_vectors_sound
    (g : FiniteTypes)
    (bounds values : list TypeId) :
  In values
    (cartesian_type_vectors (map (runtime_subtypes g) bounds)) ->
  Forall2
    (fun actual bound =>
       runtime_typeb g actual = true /\
       subtypeb g actual bound = true)
    values bounds.
Proof.
  intro Hin.
  pose proof
    (cartesian_type_vectors_sound
       (map (runtime_subtypes g) bounds) values Hin) as Hcolumns.
  clear Hin.
  revert values Hcolumns.
  induction bounds as [|bound bounds IH]; intros values Hcolumns.
  - inversion Hcolumns. constructor.
  - simpl in Hcolumns.
    inversion Hcolumns as [|actual column values' columns' HinColumn Htail];
      subst.
    constructor.
    + apply runtime_subtypes_sound. exact HinColumn.
    + apply IH. exact Htail.
Qed.


Lemma runtime_argument_vectors_complete
    (g : FiniteTypes)
    (bounds values : list TypeId) :
  Forall2
    (fun actual bound =>
       runtime_typeb g actual = true /\
       subtypeb g actual bound = true)
    values bounds ->
  In values
    (cartesian_type_vectors (map (runtime_subtypes g) bounds)).
Proof.
  intro Htyped.
  apply cartesian_type_vectors_complete.
  induction Htyped as
    [|actual bound values bounds [Hruntime Hsub] Htail IH].
  - constructor.
  - simpl. constructor.
    + apply runtime_subtypes_complete; assumption.
    + exact IH.
Qed.

Definition generate_call_domain
    (g : FiniteTypes)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId) : list ExactCall :=
  let receivers := runtime_subtypes g receiver_bound in
  let argument_columns := map (runtime_subtypes g) argument_bounds in
  let argument_vectors := cartesian_type_vectors argument_columns in
  flat_map
    (fun receiver =>
       map
         (fun arguments =>
            {| call_receiver := receiver;
               call_selector := selector;
               call_arguments := arguments;
               call_generic := generic |})
         argument_vectors)
    receivers.


Definition ExactCallWithinBounds
    (g : FiniteTypes)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (call : ExactCall) : Prop :=
  runtime_typeb g (call_receiver call) = true /\
  subtypeb g (call_receiver call) receiver_bound = true /\
  call_selector call = selector /\
  call_generic call = generic /\
  Forall2
    (fun actual bound =>
       runtime_typeb g actual = true /\
       subtypeb g actual bound = true)
    (call_arguments call)
    argument_bounds.

Theorem generate_call_domain_sound
    (g : FiniteTypes)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (call : ExactCall) :
  In call
    (generate_call_domain
       g receiver_bound selector argument_bounds generic) ->
  ExactCallWithinBounds
    g receiver_bound selector argument_bounds generic call.
Proof.
  unfold generate_call_domain.
  intro Hin.
  apply in_flat_map in Hin.
  destruct Hin as [receiver [Hreceiver HinMap]].
  apply in_map_iff in HinMap.
  destruct HinMap as [arguments [Heq Harguments]].
  subst call.
  unfold ExactCallWithinBounds. simpl.
  destruct
    (runtime_subtypes_sound g receiver_bound receiver Hreceiver)
    as [HruntimeReceiver HsubReceiver].
  split.
  - exact HruntimeReceiver.
  - split.
    + exact HsubReceiver.
    + split.
      * reflexivity.
      * split.
        -- reflexivity.
        -- apply runtime_argument_vectors_sound. exact Harguments.
Qed.


Theorem generate_call_domain_complete
    (g : FiniteTypes)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (call : ExactCall) :
  ExactCallWithinBounds
    g receiver_bound selector argument_bounds generic call ->
  In call
    (generate_call_domain
       g receiver_bound selector argument_bounds generic).
Proof.
  destruct call as [receiver actual_selector arguments actual_generic].
  unfold ExactCallWithinBounds. simpl.
  intros
    [HruntimeReceiver
      [HsubReceiver
        [Hselector [Hgeneric Harguments]]]].
  subst actual_selector actual_generic.
  unfold generate_call_domain. simpl.
  apply in_flat_map.
  exists receiver. split.
  - apply runtime_subtypes_complete; assumption.
  - apply in_map_iff.
    exists arguments. split.
    + reflexivity.
    + apply runtime_argument_vectors_complete.
      exact Harguments.
Qed.

Theorem generate_call_domain_exact
    (g : FiniteTypes)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (call : ExactCall) :
  In call
    (generate_call_domain
       g receiver_bound selector argument_bounds generic) <->
  ExactCallWithinBounds
    g receiver_bound selector argument_bounds generic call.
Proof.
  split.
  - apply generate_call_domain_sound.
  - apply generate_call_domain_complete.
Qed.

Record SemanticWorld := {
  semantic_types : FiniteTypes;
  semantic_routes : list RouteEntry
}.

Definition route_entry_well_formedb
    (g : FiniteTypes) (entry : RouteEntry) : bool :=
  type_knownb g (route_receiver entry) &&
  route_arms_well_formedb g (route_arms entry).

Definition semantic_world_shape_validb (world : SemanticWorld) : bool :=
  finite_types_validb (semantic_types world) &&
  route_keys_uniqueb (semantic_routes world) &&
  forallb
    (route_entry_well_formedb (semantic_types world))
    (semantic_routes world).

Definition selection_coherentb (selection : Selection) : bool :=
  match selection with
  | Ambiguous => false
  | _ => true
  end.

Definition route_runtime_argument_vectors
    (g : FiniteTypes) (entry : RouteEntry) : list (list TypeId) :=
  match route_arms entry with
  | [] => [[]]
  | first :: _ =>
      cartesian_type_vectors
        (repeat (runtime_types g) (arm_arity first))
  end.

Definition route_coherentb
    (g : FiniteTypes) (entry : RouteEntry) : bool :=
  forallb
    (fun arguments =>
       selection_coherentb
         (select_arms g
           {| call_receiver := route_receiver entry;
              call_selector := route_selector entry;
              call_arguments := arguments;
              call_generic := 0 |}
           (route_arms entry)))
    (route_runtime_argument_vectors g entry).

Definition semantic_world_validb (world : SemanticWorld) : bool :=
  semantic_world_shape_validb world &&
  forallb
    (route_coherentb (semantic_types world))
    (semantic_routes world).

Definition RouteEntryWellFormed
    (g : FiniteTypes) (entry : RouteEntry) : Prop :=
  type_knownb g (route_receiver entry) = true /\
  arm_ids_uniqueb (route_arms entry) = true /\
  same_arityb (route_arms entry) = true /\
  Forall
    (fun arm => arm_types_knownb g arm = true)
    (route_arms entry) /\
  no_equivalent_distinct_domainsb g (route_arms entry) = true /\
  route_result_monotoneb g (route_arms entry) = true.

Definition RouteEntryCoherent
    (g : FiniteTypes) (entry : RouteEntry) : Prop :=
  forall arguments,
    In arguments (route_runtime_argument_vectors g entry) ->
    select_arms g
      {| call_receiver := route_receiver entry;
         call_selector := route_selector entry;
         call_arguments := arguments;
         call_generic := 0 |}
      (route_arms entry) <> Ambiguous.

Definition SemanticWorldValid (world : SemanticWorld) : Prop :=
  finite_types_validb (semantic_types world) = true /\
  route_keys_uniqueb (semantic_routes world) = true /\
  Forall
    (RouteEntryWellFormed (semantic_types world))
    (semantic_routes world) /\
  Forall
    (RouteEntryCoherent (semantic_types world))
    (semantic_routes world).

Theorem semantic_world_validb_sound (world : SemanticWorld) :
  semantic_world_validb world = true -> SemanticWorldValid world.
Proof.
  unfold semantic_world_validb.
  intro Hvalid.
  apply andb_true_iff in Hvalid as [Hshape Hcoherent].
  unfold semantic_world_shape_validb in Hshape.
  apply andb_true_iff in Hshape as [Htypes_keys Hroutes].
  apply andb_true_iff in Htypes_keys as [Htypes Hkeys].
  unfold SemanticWorldValid.
  split; [exact Htypes |].
  split; [exact Hkeys |].
  split.
  - apply Forall_forall.
    intros entry Hin.
    pose proof
      (finite_forallb_true_forall
        (route_entry_well_formedb (semantic_types world))
        (semantic_routes world) Hroutes entry Hin) as Hentry.
    unfold route_entry_well_formedb in Hentry.
    apply andb_true_iff in Hentry as [Hreceiver Harm].
    unfold route_arms_well_formedb in Harm.
    apply andb_true_iff in Harm as [Hparts Hmonotone].
    apply andb_true_iff in Hparts as [Hparts Hdomains].
    apply andb_true_iff in Hparts as [Hids_arity HarmTypes].
    apply andb_true_iff in Hids_arity as [Hids Harity].
    split; [exact Hreceiver |].
    split; [exact Hids |].
    split; [exact Harity |].
    split.
    + apply Forall_forall.
      intros arm HarmIn.
      eapply finite_forallb_true_forall; eauto.
    + split; assumption.
  - apply Forall_forall.
    intros entry Hin arguments Harguments.
    pose proof
      (finite_forallb_true_forall
        (route_coherentb (semantic_types world))
        (semantic_routes world) Hcoherent entry Hin) as Hentry.
    unfold route_coherentb in Hentry.
    pose proof
      (finite_forallb_true_forall
        (fun arguments =>
           selection_coherentb
             (select_arms (semantic_types world)
               {| call_receiver := route_receiver entry;
                  call_selector := route_selector entry;
                  call_arguments := arguments;
                  call_generic := 0 |}
               (route_arms entry)))
        (route_runtime_argument_vectors (semantic_types world) entry)
        Hentry arguments Harguments) as Hselection.
    unfold selection_coherentb in Hselection.
    intro Hambiguous.
    rewrite Hambiguous in Hselection.
    discriminate.
Qed.

Definition resolve_call
    (world : SemanticWorld) (call : ExactCall) : Selection :=
  match exact_entry
          (semantic_routes world)
          (call_receiver call)
          (call_selector call) with
  | Some entry => select_arms (semantic_types world) call (route_arms entry)
  | None => Miss
  end.

Definition semantic_call_point_okb
    (world : SemanticWorld) (call : ExactCall) (result_bound : TypeId) : bool :=
  call_result_okb
    (semantic_types world)
    result_bound
    (resolve_call world call).

Definition semantic_call_okb
    (world : SemanticWorld)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (result_bound : TypeId) : bool :=
  forallb
    (fun call => semantic_call_point_okb world call result_bound)
    (generate_call_domain
       (semantic_types world)
       receiver_bound selector argument_bounds generic).


Definition SemanticCallSatisfied
    (world : SemanticWorld)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (result_bound : TypeId) : Prop :=
  forall call,
    In call
      (generate_call_domain
         (semantic_types world)
         receiver_bound selector argument_bounds generic) ->
    ExactCallWithinBounds
      (semantic_types world)
      receiver_bound selector argument_bounds generic call /\
    exists winner,
      resolve_call world call = Selected winner /\
      subtypeb
        (semantic_types world)
        (arm_result winner)
        result_bound = true.

Lemma semantic_call_point_okb_sound
    (world : SemanticWorld)
    (call : ExactCall)
    (result_bound : TypeId) :
  semantic_call_point_okb world call result_bound = true ->
  exists winner,
    resolve_call world call = Selected winner /\
    subtypeb
      (semantic_types world)
      (arm_result winner)
      result_bound = true.
Proof.
  unfold semantic_call_point_okb, call_result_okb.
  destruct (resolve_call world call) as [winner | |] eqn:Hresolve;
    simpl; try discriminate.
  intro Hresult.
  exists winner. split.
  - reflexivity.
  - exact Hresult.
Qed.

Theorem semantic_call_okb_sound
    (world : SemanticWorld)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (result_bound : TypeId) :
  semantic_call_okb
    world receiver_bound selector argument_bounds generic result_bound = true ->
  SemanticCallSatisfied
    world receiver_bound selector argument_bounds generic result_bound.
Proof.
  unfold semantic_call_okb, SemanticCallSatisfied.
  intros Hcheck call Hin.
  split.
  - eapply generate_call_domain_sound. exact Hin.
  - pose proof
      (finite_forallb_true_forall
         (fun exact => semantic_call_point_okb world exact result_bound)
         (generate_call_domain
            (semantic_types world)
            receiver_bound selector argument_bounds generic)
         Hcheck call Hin) as Hpoint.
    eapply semantic_call_point_okb_sound. exact Hpoint.
Qed.

(*
  Deliberately open proof obligations for the next mechanization slice:

  1. finite_types_validb_sound:
       executable finite closure is reflexive/transitive on known types.

  1a. finite_types_eqb_exact:
       AUTHORED PROOF SCRIPT: the fixed-universe equality gate accepts exactly
       structural equality of the finite type/runtime/subtype environment.

  2. generate_call_domain_exact:
       AUTHORED PROOF SCRIPT: generated membership is equivalent to exact
       runtime receiver/arguments below the declared bounds with exact
       selector/generic identity.
       membership in generate_call_domain iff exact receiver/arguments are
       runtime types below the declared bounds.

  3. select_arms_unique_least:
       PARTIAL/AUTHORED: select_arms_selected_least proves the forward
       direction—Selected winner implies membership, admission, leastness, and
       uniqueness among least admitting candidates. The converse remains open.

  4. semantic_world_validb_sound:
       accepted world checks establish known identities, unique exact route
       keys, consistent arm arity, distinct parameter domains, result
       monotonicity, and absence of ambiguous selection for every enumerated
       runtime argument vector. Miss remains legal until a Call requires it.

  5. route_result_monotoneb_sound:
       AUTHORED PROOF SCRIPT: for distinct arms in a checked route, comparable
       specific/broad domains imply result(specific) <: result(broad).

  6. semantic_call_okb_sound:
       AUTHORED PROOF SCRIPT: acceptance implies every generated exact tuple
       is within the declared runtime/static domain, resolves to Selected, and
       returns below the promised result bound.

  7. projection_to_seed_sound:
       projecting a SemanticWorld to BehaviorWorldSeed.DispatchWorld preserves
       resolve for every certified exact call key.

  These are obligations, not theorem claims. Do not replace them by Axiom or
  Admitted merely to make the operational outline compile.
*)
