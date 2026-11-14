(*
  STATUS: BASELINE DECLARATIONS CHECKED WITH COQ 8.20.1 AT 0deac9ae;
  NEW CORRESPONDENCE PROOFS AUTHORED AFTER THAT COMMIT ARE UNCHECKED.

  This file connects the explicit finite dispatch semantics in
  FiniteDispatchCore.v to the resolved-row representation used by
  BehaviorWorldSeed.v.

  The bridge is intentionally domain-relative: it projects only a declared
  finite set of ExactCall values (normally the union of active generated Call
  domains). This avoids pretending the unconditional kernel has a global
  selector/generic universe that it does not yet model.

  RESULT-TYPE ALIGNMENT:
  BehaviorWorldSeed now carries FiniteTypes in each resolved world and checks
  results with the same subtypeb relation as FiniteDispatchCore. This file can
  therefore project semantic certificates directly into the resolved-row seed
  without introducing a numeric ranking for nominal types.
*)

From Coq Require Import List Bool Arith.
Require Import FiniteDispatchCore BehaviorWorldSeed.
Import ListNotations.

(*
  Canonical structural encoding of ExactCall into nat.

  pair_nat uses the unique factorization 2^left * odd(right), shifted by one.
  encode_type_list tags [] with 0 and cons with S(...), so list boundaries are
  structural rather than concatenated decimal/string encodings.

  Injectivity is an explicit open theorem below; no proof is supplied here.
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

(*
  Arm semantics intentionally does not carry executable body metadata.
  Projection therefore requires an explicit binding metadata table. This
  prevents stable arm/binding identity from being confused with stable body
  identity, which would invalidate Direct/inline assumptions.
*)
Record BindingMetadata := {
  metadata_binding_id : BindingId;
  metadata_body_id : nat;
  metadata_body_digest : nat;
  metadata_inline_digest : option nat
}.

Definition metadata_matchesb
    (binding : BindingId) (metadata : BindingMetadata) : bool :=
  Nat.eqb binding (metadata_binding_id metadata).

Definition metadata_for
    (table : list BindingMetadata) (binding : BindingId)
    : option BindingMetadata :=
  match filter (metadata_matchesb binding) table with
  | [metadata] => Some metadata
  | _ => None
  end.

Definition project_arm_binding
    (table : list BindingMetadata)
    (call : ExactCall)
    (arm : Arm) : option Binding :=
  match metadata_for table (arm_binding arm) with
  | Some metadata =>
      Some
        {| binding_id := arm_binding arm;
           binding_body_id := metadata_body_id metadata;
           binding_body_digest := metadata_body_digest metadata;
           binding_inline_digest := metadata_inline_digest metadata;
           binding_receiver_bound := call_receiver call;
           binding_argument_bounds := arm_parameters arm;
           binding_result := arm_result arm |}
  | None => None
  end.


Theorem project_arm_binding_sound
    (table : list BindingMetadata)
    (call : ExactCall)
    (arm : Arm)
    (binding : Binding) :
  project_arm_binding table call arm = Some binding ->
  exists metadata,
    metadata_for table (arm_binding arm) = Some metadata /\
    binding_id binding = arm_binding arm /\
    binding_body_id binding = metadata_body_id metadata /\
    binding_body_digest binding = metadata_body_digest metadata /\
    binding_inline_digest binding = metadata_inline_digest metadata /\
    binding_receiver_bound binding = call_receiver call /\
    binding_argument_bounds binding = arm_parameters arm /\
    binding_result binding = arm_result arm.
Proof.
  unfold project_arm_binding.
  destruct (metadata_for table (arm_binding arm))
    as [metadata |] eqn:Hmetadata; try discriminate.
  intro Hbinding.
  inversion Hbinding; subst binding.
  exists metadata.
  split.
  { reflexivity. }
  split.
  { reflexivity. }
  split.
  { reflexivity. }
  split.
  { reflexivity. }
  split.
  { reflexivity. }
  split.
  { reflexivity. }
  split; reflexivity.
Qed.

Definition project_call_row
    (world : SemanticWorld)
    (metadata : list BindingMetadata)
    (call : ExactCall) : option (nat * Binding) :=
  match resolve_call world call with
  | Selected arm =>
      match project_arm_binding metadata call arm with
      | Some binding => Some (encode_exact_call call, binding)
      | None => None
      end
  | Miss => None
  | Ambiguous => None
  end.


Theorem project_call_row_sound
    (world : SemanticWorld)
    (metadata : list BindingMetadata)
    (call : ExactCall)
    (key : nat)
    (binding : Binding) :
  project_call_row world metadata call = Some (key, binding) ->
  exists arm,
    resolve_call world call = Selected arm /\
    key = encode_exact_call call /\
    binding_id binding = arm_binding arm /\
    binding_receiver_bound binding = call_receiver call /\
    binding_argument_bounds binding = arm_parameters arm /\
    binding_result binding = arm_result arm.
Proof.
  unfold project_call_row.
  destruct (resolve_call world call) as [arm | |] eqn:Hresolve;
    try discriminate.
  destruct (project_arm_binding metadata call arm)
    as [projected |] eqn:Hbinding; try discriminate.
  intro Hrow.
  inversion Hrow; subst key binding.
  pose proof
    (project_arm_binding_sound
       metadata call arm projected Hbinding) as Hsound.
  destruct Hsound as
    [meta
      [Hmeta
        [Hid
          [Hbody
            [Hdigest
              [Hinline
                [Hreceiver [Harguments Hresult]]]]]]]].
  exists arm.
  split.
  { reflexivity. }
  split.
  { reflexivity. }
  split.
  { exact Hid. }
  split.
  { exact Hreceiver. }
  split.
  { exact Harguments. }
  exact Hresult.
Qed.

Fixpoint project_rows
    (world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall) : option (list (nat * Binding)) :=
  match calls with
  | [] => Some []
  | call :: tail =>
      match project_call_row world metadata call,
            project_rows world metadata tail with
      | Some row, Some rows => Some (row :: rows)
      | _, _ => None
      end
  end.


Theorem project_rows_sound
    (world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (rows : list (nat * Binding)) :
  project_rows world metadata calls = Some rows ->
  forall key binding,
    In (key, binding) rows ->
    exists call arm,
      In call calls /\
      resolve_call world call = Selected arm /\
      key = encode_exact_call call /\
      binding_id binding = arm_binding arm /\
      binding_receiver_bound binding = call_receiver call /\
      binding_argument_bounds binding = arm_parameters arm /\
      binding_result binding = arm_result arm.
Proof.
  revert rows.
  induction calls as [|call calls IH]; intros rows Hproject key binding Hin.
  - simpl in Hproject. inversion Hproject; subst rows.
    contradiction.
  - simpl in Hproject.
    destruct (project_call_row world metadata call)
      as [[head_key head_binding] |] eqn:Hhead; try discriminate.
    destruct (project_rows world metadata calls)
      as [tail_rows |] eqn:Htail; try discriminate.
    inversion Hproject; subst rows.
    simpl in Hin.
    destruct Hin as [Hhere | HtailIn].
    + inversion Hhere; subst key binding.
      pose proof
        (project_call_row_sound
           world metadata call head_key head_binding Hhead) as Hsound.
      destruct Hsound as
        [arm [Hresolve [Hkey [Hid [Hreceiver [Harguments Hresult]]]]]].
      exists call, arm.
      split.
      { left. reflexivity. }
      split.
      { exact Hresolve. }
      split.
      { exact Hkey. }
      split.
      { exact Hid. }
      split.
      { exact Hreceiver. }
      split.
      { exact Harguments. }
      exact Hresult.
    + specialize (IH tail_rows eq_refl key binding HtailIn).
      destruct IH as
        [source [arm
          [HinSource
            [Hresolve [Hkey [Hid [Hreceiver [Harguments Hresult]]]]]]]].
      exists source, arm.
      split.
      { right. exact HinSource. }
      split.
      { exact Hresolve. }
      split.
      { exact Hkey. }
      split.
      { exact Hid. }
      split.
      { exact Hreceiver. }
      split.
      { exact Harguments. }
      exact Hresult.
Qed.


(* Successful fail-closed projection emits a row for every input call.
   This converse complements project_rows_sound without assuming that
   resolve_call succeeded separately. *)
Theorem project_rows_complete
    (world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (rows : list (nat * Binding)) :
  project_rows world metadata calls = Some rows ->
  forall call,
    In call calls ->
    exists binding,
      In (encode_exact_call call, binding) rows /\
      project_call_row world metadata call =
        Some (encode_exact_call call, binding).
Proof.
  revert rows.
  induction calls as [|head tail IH]; intros rows Hproject call Hin.
  - simpl in Hin. contradiction.
  - simpl in Hproject.
    destruct (project_call_row world metadata head)
      as [[head_key head_binding] |] eqn:Hhead; try discriminate.
    destruct (project_rows world metadata tail)
      as [tail_rows |] eqn:Htail; try discriminate.
    inversion Hproject; subst rows.
    simpl in Hin. destruct Hin as [Hsame | HtailIn].
    + subst call.
      pose proof
        (project_call_row_sound
          world metadata head head_key head_binding Hhead)
        as [arm [_ [Hkey _]]].
      subst head_key.
      exists head_binding.
      split.
      * simpl. left. reflexivity.
      * exact Hhead.
    + destruct (IH tail_rows eq_refl call HtailIn)
        as [binding [Hmember Hrow]].
      exists binding.
      split.
      * simpl. right. exact Hmember.
      * exact Hrow.
Qed.

Definition project_world
    (projected_world_id : nat)
    (world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall) : option DispatchWorld :=
  if semantic_world_validb world
  then
    match project_rows world metadata calls with
    | Some rows =>
        if route_keys_unique rows
        then Some
          {| world_id := projected_world_id;
             world_types := semantic_types world;
             world_routes := rows |}
        else None
    | None => None
    end
  else None.


(* Recover the exact checked components of successful world projection. *)
Theorem project_world_success_inv
    (projected_world_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (resolved_world : DispatchWorld) :
  project_world projected_world_id semantic_world metadata calls =
    Some resolved_world ->
  semantic_world_validb semantic_world = true /\
  exists rows,
    project_rows semantic_world metadata calls = Some rows /\
    route_keys_unique rows = true /\
    world_id resolved_world = projected_world_id /\
    world_types resolved_world = semantic_types semantic_world /\
    world_routes resolved_world = rows.
Proof.
  unfold project_world.
  destruct (semantic_world_validb semantic_world)
    eqn:Hvalid; [|discriminate].
  destruct (project_rows semantic_world metadata calls)
    as [rows |] eqn:Hrows; [|discriminate].
  destruct (route_keys_unique rows)
    eqn:Hunique; [|discriminate].
  intro Hresolved.
  inversion Hresolved; subst resolved_world.
  split.
  - reflexivity.
  - exists rows.
    split.
    + reflexivity.
    + split.
      * exact Hunique.
      * split.
        -- reflexivity.
        -- split; reflexivity.
Qed.

(*
  A projected certificate retains the semantic source bounds and generated
  domain alongside the encoded seed keys. The source exact calls remain the
  authority for semantic result-subtype checking.
*)
Record ProjectedCallCert := {
  projected_cert_id : nat;
  projected_receiver_bound : TypeId;
  projected_selector : SelectorId;
  projected_argument_bounds : list TypeId;
  projected_generic : GenericId;
  projected_result_bound : TypeId;
  projected_exact_domain : list ExactCall;
  projected_encoded_domain : list nat
}.

Definition project_call_cert
    (g : FiniteTypes)
    (cert_id : nat)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (result_bound : TypeId) : ProjectedCallCert :=
  let exact_domain :=
    generate_call_domain
      g receiver_bound selector argument_bounds generic in
  {| projected_cert_id := cert_id;
     projected_receiver_bound := receiver_bound;
     projected_selector := selector;
     projected_argument_bounds := argument_bounds;
     projected_generic := generic;
     projected_result_bound := result_bound;
     projected_exact_domain := exact_domain;
     projected_encoded_domain := map encode_exact_call exact_domain |}.

Definition to_seed_call_cert
    (cert : ProjectedCallCert) : CallCert :=
  {| cert_id := projected_cert_id cert;
     cert_receiver_bound := projected_receiver_bound cert;
     cert_selector := projected_selector cert;
     cert_argument_bounds := projected_argument_bounds cert;
     cert_generic := projected_generic cert;
     cert_exact_domain := projected_exact_domain cert;
     cert_finite_domain := projected_encoded_domain cert;
     cert_result_bound := projected_result_bound cert |}.

Definition projected_seed_call_okb
    (resolved_world : DispatchWorld)
    (cert : ProjectedCallCert) : bool :=
  call_cert_okb resolved_world (to_seed_call_cert cert).


Theorem project_call_cert_exact_domain_sound
    (g : FiniteTypes)
    (cert_id : nat)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (result_bound : TypeId)
    (call : ExactCall) :
  In call
    (projected_exact_domain
      (project_call_cert
        g cert_id receiver_bound selector argument_bounds generic result_bound)) ->
  ExactCallWithinBounds
    g receiver_bound selector argument_bounds generic call.
Proof.
  simpl.
  apply generate_call_domain_sound.
Qed.

Theorem project_call_cert_encoded_domain_complete
    (g : FiniteTypes)
    (cert_id : nat)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (result_bound : TypeId)
    (call : ExactCall) :
  In call
    (projected_exact_domain
      (project_call_cert
        g cert_id receiver_bound selector argument_bounds generic result_bound)) ->
  In (encode_exact_call call)
    (projected_encoded_domain
      (project_call_cert
        g cert_id receiver_bound selector argument_bounds generic result_bound)).
Proof.
  simpl.
  intro Hin.
  apply in_map. exact Hin.
Qed.

Theorem projected_seed_call_okb_sound
    (resolved_world : DispatchWorld)
    (cert : ProjectedCallCert) :
  projected_seed_call_okb resolved_world cert = true ->
  CallSatisfied resolved_world (to_seed_call_cert cert).
Proof.
  unfold projected_seed_call_okb.
  apply call_cert_okb_sound.
Qed.

(*
  The following propositions name the bridge obligations without asserting
  them as axioms or completed theorems.
*)

Definition ExactCallEncodingInjective : Prop :=
  forall left right,
    encode_exact_call left = encode_exact_call right ->
    left = right.

Definition ProjectionDomainExact
    (g : FiniteTypes)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId) : Prop :=
  forall call,
    In call
      (generate_call_domain
        g receiver_bound selector argument_bounds generic) <->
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


Theorem projection_domain_exact
    (g : FiniteTypes)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId) :
  ProjectionDomainExact
    g receiver_bound selector argument_bounds generic.
Proof.
  unfold ProjectionDomainExact, ExactCallWithinBounds.
  intro call.
  apply generate_call_domain_exact.
Qed.

Definition ProjectionResolveSound
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (calls : list ExactCall) : Prop :=
  forall call arm,
    In call calls ->
    resolve_call semantic_world call = Selected arm ->
    exists target,
      resolve resolved_world (encode_exact_call call) = Some target /\
      binding_id target = arm_binding arm /\
      binding_result target = arm_result arm.

Definition ProjectionResolveComplete
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (calls : list ExactCall) : Prop :=
  forall call target,
    In call calls ->
    resolve resolved_world (encode_exact_call call) = Some target ->
    exists arm,
      resolve_call semantic_world call = Selected arm /\
      binding_id target = arm_binding arm /\
      binding_result target = arm_result arm.

Definition ProjectionCallCorrespondence
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (cert : ProjectedCallCert) : Prop :=
  semantic_call_okb
    semantic_world
    (projected_receiver_bound cert)
    (projected_selector cert)
    (projected_argument_bounds cert)
    (projected_generic cert)
    (projected_result_bound cert)
  =
  projected_seed_call_okb resolved_world cert.


(* Success-conditioned correspondence uses the row emitted for this exact
   source call. It does not require global encoding injectivity. *)
Theorem project_world_selected_row
    (projected_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (resolved_world : DispatchWorld)
    (call : ExactCall) :
  project_world projected_id semantic_world metadata calls =
    Some resolved_world ->
  In call calls ->
  exists arm target,
    resolve_call semantic_world call = Selected arm /\
    resolve resolved_world (encode_exact_call call) = Some target /\
    binding_id target = arm_binding arm /\
    binding_receiver_bound target = call_receiver call /\
    binding_argument_bounds target = arm_parameters arm /\
    binding_result target = arm_result arm.
Proof.
  intros Hworld Hin.
  pose proof (project_world_success_inv
    projected_id semantic_world metadata calls resolved_world Hworld)
    as [_ [rows [Hrows [Hunique [_ [_ Hroutes]]]]]].
  destruct (project_rows_complete
    semantic_world metadata calls rows Hrows call Hin)
    as [target [Hmember Hrow]].
  pose proof (project_call_row_sound
    semantic_world metadata call (encode_exact_call call)
    target Hrow)
    as
      [arm
        [Hselected
          [_ [Hid [Hreceiver [Harguments Hresult]]]]]].
  exists arm, target.
  split; [exact Hselected |].
  split.
  - apply resolve_unique_member.
    + rewrite Hroutes. exact Hunique.
    + rewrite Hroutes. exact Hmember.
  - split; [exact Hid |].
    split; [exact Hreceiver |].
    split; assumption.
Qed.

Lemma resolve_call_selected_admits
    (semantic_world : SemanticWorld)
    (call : ExactCall)
    (arm : Arm) :
  resolve_call semantic_world call = Selected arm ->
  arm_admitsb (semantic_types semantic_world) call arm = true.
Proof.
  unfold resolve_call.
  destruct
    (exact_entry
       (semantic_routes semantic_world)
       (call_receiver call)
       (call_selector call))
    as [entry |] eqn:Hentry; try discriminate.
  intro Hselected.
  pose proof
    (select_arms_selected_least
      (semantic_types semantic_world)
      call
      (route_arms entry)
      arm
      Hselected) as Hleast.
  unfold SelectedLeast in Hleast.
  destruct Hleast as [_ [Hadmits _]].
  exact Hadmits.
Qed.

Theorem project_world_resolve_sound
    (projected_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (resolved_world : DispatchWorld) :
  project_world projected_id semantic_world metadata calls =
    Some resolved_world ->
  ProjectionResolveSound semantic_world resolved_world calls.
Proof.
  intros Hworld call arm Hin Hselected.
  destruct (project_world_selected_row
    projected_id semantic_world metadata calls resolved_world call
    Hworld Hin)
    as
      [selected
        [target
          [Hsemantic
            [Hlookup [Hid [_ [_ Hresult]]]]]]].
  rewrite Hselected in Hsemantic.
  inversion Hsemantic; subst selected.
  exists target. repeat split; assumption.
Qed.

Theorem project_world_resolve_complete
    (projected_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (resolved_world : DispatchWorld) :
  project_world projected_id semantic_world metadata calls =
    Some resolved_world ->
  ProjectionResolveComplete semantic_world resolved_world calls.
Proof.
  intros Hworld call target Hin Hlookup.
  destruct (project_world_selected_row
    projected_id semantic_world metadata calls resolved_world call
    Hworld Hin)
    as
      [arm
        [selected
          [Hsemantic
            [Hselected [Hid [_ [_ Hresult]]]]]]].
  rewrite Hlookup in Hselected.
  inversion Hselected; subst selected.
  exists arm. repeat split; assumption.
Qed.

Theorem projected_call_point_correspondence
    (projected_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (resolved_world : DispatchWorld)
    (call : ExactCall)
    (result_bound : TypeId) :
  project_world projected_id semantic_world metadata calls =
    Some resolved_world ->
  In call calls ->
  semantic_call_point_okb semantic_world call result_bound =
  match resolve resolved_world (encode_exact_call call) with
  | Some target =>
      Nat.eqb
        (call_receiver call)
        (binding_receiver_bound target) &&
      vector_subtypeb
        (world_types resolved_world)
        (call_arguments call)
        (binding_argument_bounds target) &&
      subtypeb
        (world_types resolved_world)
        (binding_result target)
        result_bound
  | None => false
  end.
Proof.
  intros Hworld Hin.
  destruct (project_world_selected_row
    projected_id semantic_world metadata calls resolved_world call
    Hworld Hin)
    as
      [arm
        [target
          [Hselected
            [Hlookup
              [_ [Hreceiver [Harguments Hresult]]]]]]].
  pose proof
    (resolve_call_selected_admits
      semantic_world call arm Hselected) as Hadmits.
  pose proof (project_world_success_inv
    projected_id semantic_world metadata calls resolved_world Hworld)
    as [_ [rows [_ [_ [_ [Htypes _]]]]]].
  unfold semantic_call_point_okb, call_result_okb.
  unfold arm_admitsb in Hadmits.
  rewrite Hselected, Hlookup, Hreceiver, Harguments, Hresult, Htypes.
  rewrite Nat.eqb_refl, Hadmits.
  reflexivity.
Qed.


(* Lift the pointwise theorem over any sublist of the successfully projected
   input domain, without assuming global key injectivity or NoDup. *)
Lemma projected_forallb_correspondence
    (projected_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (calls : list ExactCall)
    (resolved_world : DispatchWorld)
    (result_bound : TypeId) :
  project_world projected_id semantic_world metadata calls =
    Some resolved_world ->
  forall xs,
    (forall call, In call xs -> In call calls) ->
    forallb
      (fun call => semantic_call_point_okb
        semantic_world call result_bound) xs =
    forallb
      (fun call =>
        match resolve resolved_world (encode_exact_call call) with
        | Some target =>
            Nat.eqb
              (call_receiver call)
              (binding_receiver_bound target) &&
            vector_subtypeb
              (world_types resolved_world)
              (call_arguments call)
              (binding_argument_bounds target) &&
            subtypeb
              (world_types resolved_world)
              (binding_result target)
              result_bound
        | None => false
        end)
      xs.
Proof.
  intros Hworld xs.
  induction xs as [|head tail IH]; intro Hsubset.
  - reflexivity.
  - simpl.
    rewrite (projected_call_point_correspondence
      projected_id semantic_world metadata calls resolved_world
      head result_bound Hworld).
    2: { apply Hsubset. left. reflexivity. }
    specialize (IH (fun call Hin => Hsubset call (or_intror Hin))).
    rewrite IH. reflexivity.
Qed.

(* Generic certificate bridge, stated with explicit domain consistency.
   The project_call_cert constructor below discharges both equalities. *)
Theorem project_world_cert_domain_correspondence
    (projected_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (cert : ProjectedCallCert)
    (resolved_world : DispatchWorld) :
  projected_exact_domain cert =
    generate_call_domain
      (semantic_types semantic_world)
      (projected_receiver_bound cert)
      (projected_selector cert)
      (projected_argument_bounds cert)
      (projected_generic cert) ->
  projected_encoded_domain cert =
    map encode_exact_call (projected_exact_domain cert) ->
  project_world projected_id semantic_world metadata
    (projected_exact_domain cert) = Some resolved_world ->
  ProjectionCallCorrespondence semantic_world resolved_world cert.
Proof.
  intros Hdomain _ Hworld.
  unfold ProjectionCallCorrespondence, semantic_call_okb,
    projected_seed_call_okb, call_cert_okb, to_seed_call_cert.
  simpl.
  rewrite <- Hdomain.
  unfold call_point_okb.
  apply projected_forallb_correspondence
    with (calls := projected_exact_domain cert)
         (projected_id := projected_id)
         (metadata := metadata).
  - exact Hworld.
  - intros call Hin. exact Hin.
Qed.

Theorem project_world_call_correspondence
    (projected_id : nat)
    (semantic_world : SemanticWorld)
    (metadata : list BindingMetadata)
    (cert_id : nat)
    (receiver_bound : TypeId)
    (selector : SelectorId)
    (argument_bounds : list TypeId)
    (generic : GenericId)
    (result_bound : TypeId)
    (resolved_world : DispatchWorld) :
  let cert := project_call_cert
    (semantic_types semantic_world) cert_id receiver_bound
    selector argument_bounds generic result_bound in
  project_world projected_id semantic_world metadata
    (projected_exact_domain cert) = Some resolved_world ->
  ProjectionCallCorrespondence semantic_world resolved_world cert.
Proof.
  simpl.
  intro Hworld.
  eapply project_world_cert_domain_correspondence.
  - reflexivity.
  - reflexivity.
  - exact Hworld.
Qed.

(*
  Authored, pending the Coq 8.20.1 validation gate:

  - Exact-row membership and unique-key resolved lookup lemmas.
  - Projected row completeness and project_world success inversion.
  - Success-conditioned semantic/resolved lookup correspondence.
  - Pointwise and whole-certificate Boolean checker correspondence.

  Later obligations:

  1. Coq-check the entire five-file formal chain and assumption audit.
  2. Add a theorem-backed FirstResults example.
  3. Prove global encoder injectivity independently if useful.
  4. Investigate canonical NoDup finite runtime domains.
  5. Lift correspondence through dependency and publication registry checks.
  6. Prove semantic world validity and the mixed-world machine obligations.

  The old numeric-result-order blocker has been removed from BehaviorWorldSeed;
  do not reintroduce a numeric ranking layer in later extraction work.
*)
