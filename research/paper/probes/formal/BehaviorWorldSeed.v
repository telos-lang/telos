(*
  STATUS: UNCHECKED ROCQ/COQ SEED.

  This file is a small executable specification and proof sketch made for the
  paper probe. It has NOT been passed to coqc or any other checker. It models
  finite call-key enumerations and the already-resolved dispatch table. The
  seed now carries the same finite nominal subtype environment used by
  FiniteDispatchCore.v and checks declared results with subtypeb rather than
  numeric Nat.le. It still does not prove Telos route
  planning, compiler certificate generation, or runtime
  correspondence.

  A call key is an opaque finite encoding of one exact tuple
  (receiver, selector, argument tags, generic descriptor, evidence). CallCert
  retains the generic descriptor explicitly, but the producer is still
  responsible for enumerating the complete Call(T,s,A,G,R) domain;
  that bridge is an explicit open obligation in P05/P06.
*)

From Coq Require Import List Bool Arith.
Require Import FiniteDispatchCore.
Import ListNotations.

Record Binding := {
  binding_id : nat;
  binding_body_id : nat;
  binding_body_digest : nat;
  binding_inline_digest : option nat;
  binding_receiver_bound : TypeId;
  binding_argument_bounds : list TypeId;
  binding_result : TypeId
}.

(* Each table row is the result of dispatch-plan construction for one finite
   exact call key. Besides executable identity and result, the row retains the
   selected route's input-domain metadata so the code/body linker can prove
   invocation admission without decoding the opaque key. Multiple rows for one
   key are malformed. Proving that this table equals Telos's unique
   least-admitting-arm semantics remains open. *)
Record DispatchWorld := {
  world_id : nat;
  world_types : FiniteTypes;
  world_routes : list (nat * Binding)
}.

Fixpoint route_keys_unique (routes : list (nat * Binding)) : bool :=
  match routes with
  | [] => true
  | (key, _) :: tail =>
      negb (existsb (fun entry => Nat.eqb key (fst entry)) tail)
      && route_keys_unique tail
  end.

Definition binding_types_knownb
    (g : FiniteTypes) (binding : Binding) : bool :=
  type_knownb g (binding_receiver_bound binding) &&
  forallb (type_knownb g) (binding_argument_bounds binding) &&
  type_knownb g (binding_result binding).

Definition world_validb (w : DispatchWorld) : bool :=
  finite_types_validb (world_types w) &&
  route_keys_unique (world_routes w) &&
  forallb
    (fun row => binding_types_knownb (world_types w) (snd row))
    (world_routes w).

Lemma world_validb_finite_types_valid (w : DispatchWorld) :
  world_validb w = true -> finite_types_validb (world_types w) = true.
Proof.
  unfold world_validb.
  intro Hvalid.
  apply andb_true_iff in Hvalid as [Hbefore _].
  apply andb_true_iff in Hbefore as [Htypes _].
  exact Htypes.
Qed.

Definition routes_for (w : DispatchWorld) (key : nat) :=
  filter (fun entry => Nat.eqb key (fst entry)) (world_routes w).

(* A route resolves only when exactly one row exists. Thus duplicate rows fail
   closed here; the selector's least-arm proof is outside this seed. *)
Definition resolve (w : DispatchWorld) (key : nat) : option Binding :=
  match routes_for w key with
  | [(_, target)] => Some target
  | _ => None
  end.


(* Exact resolved-table lookup: soundness and unique-key completeness. *)
Lemma resolve_sound_member (w : DispatchWorld) (key : nat)
    (target : Binding) :
  resolve w key = Some target ->
  In (key, target) (world_routes w).
Proof.
  unfold resolve, routes_for.
  destruct (filter (fun entry => Nat.eqb key (fst entry))
                   (world_routes w))
    as [|[found_key found_target] tail] eqn:Hfiltered;
    try discriminate.
  destruct tail as [|second rest]; try discriminate.
  intro Hresolved. inversion Hresolved; subst found_target.
  assert (Hin : In (found_key, target)
      (filter (fun entry => Nat.eqb key (fst entry))
              (world_routes w))).
  { rewrite Hfiltered. simpl. left. reflexivity. }
  apply filter_In in Hin as [Hsource Hkey].
  simpl in Hkey. apply Nat.eqb_eq in Hkey.
  subst found_key. exact Hsource.
Qed.

Lemma existsb_false_filter_empty {A : Type} (p : A -> bool)
    (xs : list A) :
  existsb p xs = false -> filter p xs = [].
Proof.
  induction xs as [|x xs IH]; simpl; intro H.
  - reflexivity.
  - apply orb_false_iff in H as [Hx Hxs].
    rewrite Hx. apply IH. exact Hxs.
Qed.

Lemma unique_rows_filter_member (routes : list (nat * Binding))
    (key : nat) (target : Binding) :
  route_keys_unique routes = true ->
  In (key, target) routes ->
  filter (fun entry => Nat.eqb key (fst entry)) routes =
    [(key, target)].
Proof.
  induction routes as [|[head_key head_target] tail IH];
    simpl; intros Hunique Hin.
  - contradiction.
  - apply andb_true_iff in Hunique as [Hfresh Htail].
    apply negb_true_iff in Hfresh.
    simpl in Hin. destruct Hin as [Hhead | Hin].
    + inversion Hhead; subst head_key head_target.
      rewrite Nat.eqb_refl.
      rewrite (existsb_false_filter_empty
        (fun entry => Nat.eqb key (fst entry)) tail Hfresh).
      reflexivity.
    + assert (Hneq : Nat.eqb key head_key = false).
      { destruct (Nat.eqb key head_key) eqn:Heq;
          [|reflexivity].
        apply Nat.eqb_eq in Heq. subst head_key.
        assert (Hfound :
          existsb (fun entry => Nat.eqb key (fst entry)) tail = true).
        { apply existsb_exists.
          exists (key, target).
          split; [exact Hin | simpl; apply Nat.eqb_refl]. }
        rewrite Hfound in Hfresh. discriminate.
      }
      rewrite Hneq.
      apply IH; assumption.
Qed.

Theorem resolve_unique_member (w : DispatchWorld) (key : nat)
    (target : Binding) :
  route_keys_unique (world_routes w) = true ->
  In (key, target) (world_routes w) ->
  resolve w key = Some target.
Proof.
  intros Hunique Hin.
  unfold resolve, routes_for.
  rewrite (unique_rows_filter_member
    (world_routes w) key target Hunique Hin).
  reflexivity.
Qed.

Record CallCert := {
  cert_id : nat;
  cert_receiver_bound : TypeId;
  cert_selector : nat;
  cert_argument_bounds : list TypeId;
  cert_generic : GenericId;
  (* Structural exact calls remain the semantic authority.  The encoded
     domain below is retained as the runtime lookup projection. *)
  cert_exact_domain : list ExactCall;
  cert_finite_domain : list nat;
  cert_result_bound : TypeId
}.

Definition call_point_okb
    (w : DispatchWorld) (c : CallCert) (call : ExactCall) : bool :=
  match resolve w (encode_exact_call call) with
  | Some target =>
      subtypeb
        (world_types w)
        (call_receiver call)
        (binding_receiver_bound target) &&
      vector_subtypeb
        (world_types w)
        (call_arguments call)
        (binding_argument_bounds target) &&
      subtypeb
        (world_types w)
        (binding_result target)
        (cert_result_bound c)
  | None => false
  end.

Definition call_cert_okb (w : DispatchWorld) (c : CallCert) : bool :=
  forallb (call_point_okb w c) (cert_exact_domain c).

Definition CallSatisfied (w : DispatchWorld) (c : CallCert) : Prop :=
  forall call, In call (cert_exact_domain c) ->
    exists target,
      resolve w (encode_exact_call call) = Some target /\
      subtypeb
        (world_types w)
        (call_receiver call)
        (binding_receiver_bound target) = true /\
      vector_subtypeb
        (world_types w)
        (call_arguments call)
        (binding_argument_bounds target) = true /\
      subtypeb
        (world_types w)
        (binding_result target)
        (cert_result_bound c) = true.

Lemma forallb_true_forall {A : Type} (f : A -> bool) (xs : list A) :
  forallb f xs = true -> forall x, In x xs -> f x = true.
Proof.
  induction xs as [|a xs IH]; intros H x Hin.
  - simpl in Hin. contradiction.
  - simpl in H. apply andb_true_iff in H as [Ha Htail].
    simpl in Hin. destruct Hin as [Heq | Hin].
    + subst x. exact Ha.
    + eapply IH; eauto.
Qed.

Lemma call_point_okb_sound
    (w : DispatchWorld) (c : CallCert) (call : ExactCall) :
  call_point_okb w c call = true ->
  exists target,
    resolve w (encode_exact_call call) = Some target /\
    subtypeb
      (world_types w)
      (call_receiver call)
      (binding_receiver_bound target) = true /\
    vector_subtypeb
      (world_types w)
      (call_arguments call)
      (binding_argument_bounds target) = true /\
    subtypeb
      (world_types w)
      (binding_result target)
      (cert_result_bound c) = true.
Proof.
  unfold call_point_okb.
  destruct (resolve w (encode_exact_call call))
    as [target |] eqn:Hresolve; try discriminate.
  intro Hcheck.
  apply andb_true_iff in Hcheck as [Hbefore Hresult].
  apply andb_true_iff in Hbefore as [Hreceiver Harguments].
  exists target.
  split; [exact Hresolve |].
  split; [exact Hreceiver |].
  split; assumption.
Qed.

Theorem call_cert_okb_sound (w : DispatchWorld) (c : CallCert) :
  call_cert_okb w c = true -> CallSatisfied w c.
Proof.
  unfold call_cert_okb, CallSatisfied.
  intros H call Hcall.
  pose proof
    (forallb_true_forall
       (call_point_okb w c) (cert_exact_domain c)
       H call Hcall) as Hpoint.
  eapply call_point_okb_sound. exact Hpoint.
Qed.

Record DirectCert := {
  direct_key : nat;
  direct_binding_id : nat;
  direct_body_id : nat;
  direct_body_digest : nat;
  direct_inline_digest : option nat
}.

Definition option_nat_eqb (left right : option nat) : bool :=
  match left, right with
  | None, None => true
  | Some x, Some y => Nat.eqb x y
  | _, _ => false
  end.

Lemma option_nat_eqb_sound (left right : option nat) :
  option_nat_eqb left right = true -> left = right.
Proof.
  destruct left as [x |], right as [y |]; simpl; intros H;
    try discriminate; try reflexivity.
  apply Nat.eqb_eq in H. subst y. reflexivity.
Qed.

Definition direct_okb (w : DispatchWorld) (d : DirectCert) : bool :=
  match resolve w (direct_key d) with
  | Some target =>
      andb (Nat.eqb (binding_id target) (direct_binding_id d))
        (andb (Nat.eqb (binding_body_id target) (direct_body_id d))
          (andb (Nat.eqb (binding_body_digest target) (direct_body_digest d))
            (option_nat_eqb (binding_inline_digest target) (direct_inline_digest d))))
  | None => false
  end.

Definition InlineDigestSatisfied (expected actual : option nat) : Prop :=
  match expected with
  | None => True
  | Some digest => actual = Some digest
  end.

Definition DirectSatisfied (w : DispatchWorld) (d : DirectCert) : Prop :=
  exists target,
    resolve w (direct_key d) = Some target /\
    binding_id target = direct_binding_id d /\
    binding_body_id target = direct_body_id d /\
    binding_body_digest target = direct_body_digest d /\
    InlineDigestSatisfied (direct_inline_digest d) (binding_inline_digest target).

Lemma direct_okb_sound (w : DispatchWorld) (d : DirectCert) :
  direct_okb w d = true -> DirectSatisfied w d.
Proof.
  unfold direct_okb, DirectSatisfied.
  destruct (resolve w (direct_key d)) as [target |] eqn:Hresolve.
  - simpl. intro H.
    apply andb_true_iff in H as [Hid Hrest].
    apply andb_true_iff in Hrest as [Hbody_id Hrest].
    apply andb_true_iff in Hrest as [Hbody_digest Hinline].
    exists target.
    split.
    { reflexivity. }
    split.
    { apply Nat.eqb_eq. exact Hid. }
    split.
    { apply Nat.eqb_eq. exact Hbody_id. }
    split.
    { apply Nat.eqb_eq. exact Hbody_digest. }
    apply option_nat_eqb_sound in Hinline.
    destruct (direct_inline_digest d) as [expected |] eqn:Hexpected.
    + exact Hinline.
    + exact I.
  - simpl. discriminate.
Qed.

Inductive Dependency : Type :=
| CallDependency : CallCert -> Dependency
| DirectDependency : DirectCert -> Dependency.

Definition dependency_okb (w : DispatchWorld) (d : Dependency) : bool :=
  match d with
  | CallDependency c => call_cert_okb w c
  | DirectDependency exact => direct_okb w exact
  end.

Definition DependencySatisfied (w : DispatchWorld) (d : Dependency) : Prop :=
  match d with
  | CallDependency c => CallSatisfied w c
  | DirectDependency exact => DirectSatisfied w exact
  end.

Lemma dependency_okb_sound (w : DispatchWorld) (d : Dependency) :
  dependency_okb w d = true -> DependencySatisfied w d.
Proof.
  destruct d as [c | exact]; simpl.
  - apply call_cert_okb_sound.
  - apply direct_okb_sound.
Qed.

Record CodeRegistration := {
  registered_code_id : nat;
  registered_body_id : nat;
  registered_dependencies : list Dependency
}.

Definition dependency_list_okb (w : DispatchWorld) (ds : list Dependency) : bool :=
  forallb (dependency_okb w) ds.

Definition registry_okb (w : DispatchWorld) (registry : list CodeRegistration) : bool :=
  forallb
    (fun code => dependency_list_okb w (registered_dependencies code))
    registry.

Definition RegistrySatisfied
    (w : DispatchWorld) (registry : list CodeRegistration) : Prop :=
  forall code, In code registry ->
    forall d, In d (registered_dependencies code) -> DependencySatisfied w d.

Theorem registry_okb_sound (w : DispatchWorld) (registry : list CodeRegistration) :
  registry_okb w registry = true -> RegistrySatisfied w registry.
Proof.
  unfold registry_okb, RegistrySatisfied, dependency_list_okb.
  intros Hregistry code Hcode d Hd.
  pose proof
    (forallb_true_forall
       (fun image => forallb (dependency_okb w) (registered_dependencies image))
       registry Hregistry code Hcode) as Hdeps.
  pose proof
    (forallb_true_forall (dependency_okb w) (registered_dependencies code)
       Hdeps d Hd) as Hd_ok.
  eapply dependency_okb_sound. exact Hd_ok.
Qed.

Record FrozenMethod := {
  frozen_world_id : nat;
  frozen_call_key : nat;
  frozen_binding_id : nat;
  frozen_body_id : nat;
  frozen_body_digest : nat;
  frozen_inline_digest : option nat
}.

Definition frozen_identity (f : FrozenMethod) :=
  (frozen_world_id f, frozen_call_key f, frozen_binding_id f,
   frozen_body_id f, frozen_body_digest f, frozen_inline_digest f).

Record RuntimeState := {
  state_epoch : nat;
  state_world : DispatchWorld;
  state_loaded_code : list CodeRegistration;
  state_frozen_methods : list FrozenMethod
}.

Definition frozen_identities (st : RuntimeState) :=
  map frozen_identity (state_frozen_methods st).

(* A single functional state transition commits candidate world and advances
   the serialization epoch only after the whole retained registry validates. *)
Definition publish (st : RuntimeState) (candidate : DispatchWorld)
  : option RuntimeState :=
  if andb (finite_types_eqb (world_types (state_world st)) (world_types candidate))
       (andb (world_validb candidate)
          (registry_okb candidate (state_loaded_code st)))
  then Some
    {| state_epoch := S (state_epoch st);
       state_world := candidate;
       state_loaded_code := state_loaded_code st;
       state_frozen_methods := state_frozen_methods st |}
  else None.

(* Code and its obligations enter the live registry in the same transition.
   This seed represents all dependencies on one image as one registration. *)
Definition register_code (st : RuntimeState) (image : CodeRegistration)
  : option RuntimeState :=
  let next_registry := image :: state_loaded_code st in
  if registry_okb (state_world st) next_registry
  then Some
    {| state_epoch := S (state_epoch st);
       state_world := state_world st;
       state_loaded_code := next_registry;
       state_frozen_methods := state_frozen_methods st |}
  else None.

Theorem publish_success_world_satisfies_registry
    (st : RuntimeState) (candidate : DispatchWorld) (next : RuntimeState) :
  publish st candidate = Some next ->
  RegistrySatisfied (state_world next) (state_loaded_code next).
Proof.
  unfold publish.
  destruct
    (finite_types_eqb (world_types (state_world st)) (world_types candidate) &&
     (world_validb candidate && registry_okb candidate (state_loaded_code st)))
    eqn:Haccepted; [|discriminate].
  intro Hnext. inversion Hnext; subst next.
  apply registry_okb_sound.
  apply andb_true_iff in Haccepted as [_ Hrest].
  apply andb_true_iff in Hrest as [_ Hregistry].
  exact Hregistry.
Qed.

Theorem register_success_world_satisfies_registry
    (st : RuntimeState) (image : CodeRegistration) (next : RuntimeState) :
  register_code st image = Some next ->
  RegistrySatisfied (state_world next) (state_loaded_code next).
Proof.
  unfold register_code.
  destruct (registry_okb (state_world st) (image :: state_loaded_code st))
    eqn:Haccepted; [|discriminate].
  intro Hnext. inversion Hnext; subst next.
  apply registry_okb_sound. exact Haccepted.
Qed.

Theorem publish_preserves_frozen_identities
    (st : RuntimeState) (candidate : DispatchWorld) (next : RuntimeState) :
  publish st candidate = Some next ->
  frozen_identities next = frozen_identities st.
Proof.
  unfold publish.
  destruct
    (finite_types_eqb (world_types (state_world st)) (world_types candidate) &&
     (world_validb candidate && registry_okb candidate (state_loaded_code st)))
    eqn:Haccepted; [|discriminate].
  intro Hnext. inversion Hnext; subst next. reflexivity.
Qed.

(* SemanticProjection.v now authors the representation bridge from generated
   exact-call domains and selected semantic arms into this resolved-row form.
   The bridge remains unchecked: key injectivity, domain exactness, selected-row
   correspondence, compiler certificate generation, and production runtime
   correspondence are still open obligations. See P05 and P06. *)
