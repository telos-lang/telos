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
  nat_list_eqb (runtime_types left) (runtime_types right) &&
  nat_pair_list_eqb (subtype_pairs left) (subtype_pairs right).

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
  repeat rewrite andb_true_iff.
  split.
  - intros [Htypes [Hruntime Hpairs]].
    apply nat_list_eqb_exact in Htypes.
    apply nat_list_eqb_exact in Hruntime.
    apply nat_pair_list_eqb_exact in Hpairs.
    subst. reflexivity.
  - intro H. inversion H. subst.
    split.
    + apply nat_list_eqb_refl.
    + split.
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
  exists winner. split; assumption.
Qed.

(*
  Exact domain generation for a Call certificate is deliberately represented
  as a direct cartesian product over runtime types below static bounds. It does
  not accept a producer-supplied list as the semantic definition.
*)
Definition runtime_subtypes
    (g : FiniteTypes) (bound : TypeId) : list TypeId :=
  filter (fun exact => subtypeb g exact bound) (runtime_types g).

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

(*
  Deliberately open proof obligations for the next mechanization slice:

  1. finite_types_validb_sound:
       executable finite closure is reflexive/transitive on known types.

  1a. finite_types_eqb_exact:
       the fixed-universe equality gate accepts exactly structural equality of
       the finite type/runtime/subtype environment.

  2. generate_call_domain_exact:
       membership in generate_call_domain iff exact receiver/arguments are
       runtime types below the declared bounds.

  3. select_arms_unique_least:
       Selected winner iff winner admits and is the unique least admitting arm.

  4. semantic_world_validb_sound:
       accepted world checks establish known identities, unique exact route
       keys, consistent arm arity, distinct parameter domains, result
       monotonicity, and absence of ambiguous selection for every enumerated
       runtime argument vector. Miss remains legal until a Call requires it.

  5. route_result_monotoneb_sound:
       comparable specific/broad domains imply result(specific) <: result(broad).

  6. semantic_call_okb_sound:
       acceptance implies every generated exact tuple resolves uniquely and
       returns below the promised result bound.

  7. projection_to_seed_sound:
       projecting a SemanticWorld to BehaviorWorldSeed.DispatchWorld preserves
       resolve for every certified exact call key.

  These are obligations, not theorem claims. Do not replace them by Axiom or
  Admitted merely to make the operational outline compile.
*)
