(*
  STATUS: UNCHECKED ROCQ/COQ PROJECTION BRIDGE.

  This file connects the explicit finite dispatch semantics in
  FiniteDispatchCore.v to the resolved-row representation used by
  BehaviorWorldSeed.v.

  The bridge is intentionally domain-relative: it projects only a declared
  finite set of ExactCall values (normally the union of active generated Call
  domains). This avoids pretending the unconditional kernel has a global
  selector/generic universe that it does not yet model.

  IMPORTANT RESULT-TYPE BOUNDARY:
  BehaviorWorldSeed.call_cert_okb still compares result naturals with Nat.leb.
  FiniteDispatchCore uses an arbitrary finite nominal subtype relation over
  TypeId. There is no sound general embedding of an arbitrary nominal partial
  order into Nat.le that both preserves and reflects subtype. Therefore this
  file DOES NOT claim that the old seed's call-result checker corresponds to
  semantic_call_okb. It establishes the representation needed for route/key/
  binding projection and defines a semantic-result checker over projected
  rows. Replacing/parameterizing the seed's toy Nat.le result check is a
  prerequisite for a full checker-correspondence theorem.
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
    (table : list BindingMetadata) (arm : Arm) : option Binding :=
  match metadata_for table (arm_binding arm) with
  | Some metadata =>
      Some
        {| binding_id := arm_binding arm;
           binding_body_id := metadata_body_id metadata;
           binding_body_digest := metadata_body_digest metadata;
           binding_inline_digest := metadata_inline_digest metadata;
           binding_result := arm_result arm |}
  | None => None
  end.

Definition project_call_row
    (world : SemanticWorld)
    (metadata : list BindingMetadata)
    (call : ExactCall) : option (nat * Binding) :=
  match resolve_call world call with
  | Selected arm =>
      match project_arm_binding metadata arm with
      | Some binding => Some (encode_exact_call call, binding)
      | None => None
      end
  | Miss => None
  | Ambiguous => None
  end.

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
             world_routes := rows |}
        else None
    | None => None
    end
  else None.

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

Definition projected_call_point_okb
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (call : ExactCall)
    (result_bound : TypeId) : bool :=
  match resolve resolved_world (encode_exact_call call) with
  | Some target =>
      subtypeb
        (semantic_types semantic_world)
        (binding_result target)
        result_bound
  | None => false
  end.

Definition projected_call_okb
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (cert : ProjectedCallCert) : bool :=
  forallb
    (fun call =>
       projected_call_point_okb
         semantic_world resolved_world call (projected_result_bound cert))
    (projected_exact_domain cert).

Definition ProjectedCallSatisfied
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (cert : ProjectedCallCert) : Prop :=
  forall call,
    In call (projected_exact_domain cert) ->
    exists target,
      resolve resolved_world (encode_exact_call call) = Some target /\
      subtypeb
        (semantic_types semantic_world)
        (binding_result target)
        (projected_result_bound cert) = true.

Lemma projected_call_point_okb_sound
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (call : ExactCall)
    (result_bound : TypeId) :
  projected_call_point_okb semantic_world resolved_world call result_bound = true ->
  exists target,
    resolve resolved_world (encode_exact_call call) = Some target /\
    subtypeb
      (semantic_types semantic_world)
      (binding_result target)
      result_bound = true.
Proof.
  unfold projected_call_point_okb.
  destruct (resolve resolved_world (encode_exact_call call))
    as [target |] eqn:Hresolve.
  - intro Hresult. exists target. split; assumption.
  - discriminate.
Qed.

Lemma projected_call_okb_sound
    (semantic_world : SemanticWorld)
    (resolved_world : DispatchWorld)
    (cert : ProjectedCallCert) :
  projected_call_okb semantic_world resolved_world cert = true ->
  ProjectedCallSatisfied semantic_world resolved_world cert.
Proof.
  unfold projected_call_okb, ProjectedCallSatisfied.
  intros H call Hcall.
  eapply projected_call_point_okb_sound.
  eapply forallb_true_forall; eauto.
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
  projected_call_okb semantic_world resolved_world cert.

(*
  Next proof order:

  1. pair_nat_injective and encode_type_list_injective.
  2. encode_exact_call_injective.
  3. generated-domain exactness and NoDup encoded-domain corollary.
  4. project_rows preserves one row per selected exact call.
  5. project_world success -> ProjectionResolveSound/Complete.
  6. ProjectionCallCorrespondence for project_call_cert + project_world.
  7. Only after BehaviorWorldSeed stops using Nat.le for semantic result
     checking: refine ProjectedCallCert into BehaviorWorldSeed.CallCert and
     prove the old registry checker consumes the same result relation.

  Do not prove step 7 by assigning numeric ranks to nominal types. A total
  Nat.le ranking can introduce false subtype positives for incomparable types.
*)
