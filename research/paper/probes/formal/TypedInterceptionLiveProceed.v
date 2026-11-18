(**
  Escaped Proceed composed with the behavior-world publication registry.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  This file does not assume that an escaped Proceed keeps using the world in
  which its Invocation was created. It retains the selected source Arm as a
  call contract, registers that contract as a live P1 dependency, and uses the
  P1 publication invariant to show that every accepted later world continues
  to satisfy the contract.

  The theorem is intentionally conditional on the current BehaviorWorldSeed
  publication machinery. It must not be promoted ahead of the P1 dependency.
*)

From Coq Require Import List Bool.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import BehaviorWorldSeed.
Require Import ExactCallEncoding.
Require Import TypedInterceptionFiniteBridge.

Import TypedInterceptionFiniteBridge.TypedInterceptionFiniteBridge.

Record ProceedArmCertificate
    (source_world : SemanticWorld)
    (site : FiniteSite)
    (source_call : ExactCall)
    (source_arm : Arm) : Type := {
  proceed_invocation :
    FiniteInvocationEvidence
      source_world
      site
      source_call
      source_arm;

  proceed_surface : TypeId;
  proceed_call_cert : CallCert;

  proceed_cert_receiver :
    cert_receiver_bound proceed_call_cert =
      proceed_surface;

  proceed_cert_selector :
    cert_selector proceed_call_cert =
      site_selector site;

  proceed_cert_arguments :
    cert_argument_bounds proceed_call_cert =
      arm_parameters source_arm;

  proceed_cert_generic :
    cert_generic proceed_call_cert =
      site_generic site;

  proceed_cert_result :
    cert_result_bound proceed_call_cert =
      arm_result source_arm;

  proceed_cert_exact_domain :
    cert_exact_domain proceed_call_cert =
      generate_call_domain
        (semantic_types source_world)
        proceed_surface
        (site_selector site)
        (arm_parameters source_arm)
        (site_generic site);

  proceed_cert_encoded_domain :
    cert_finite_domain proceed_call_cert =
      map encode_exact_call
        (cert_exact_domain proceed_call_cert)
}.

Arguments proceed_invocation
  {source_world site source_call source_arm} _.
Arguments proceed_surface
  {source_world site source_call source_arm} _.
Arguments proceed_call_cert
  {source_world site source_call source_arm} _.
Arguments proceed_cert_receiver
  {source_world site source_call source_arm} _.
Arguments proceed_cert_selector
  {source_world site source_call source_arm} _.
Arguments proceed_cert_arguments
  {source_world site source_call source_arm} _.
Arguments proceed_cert_generic
  {source_world site source_call source_arm} _.
Arguments proceed_cert_result
  {source_world site source_call source_arm} _.
Arguments proceed_cert_exact_domain
  {source_world site source_call source_arm} _.
Arguments proceed_cert_encoded_domain
  {source_world site source_call source_arm} _.

Definition ProceedRegistration
    {source_world site source_call source_arm}
    (contract :
      ProceedArmCertificate
        source_world site source_call source_arm)
    (registration : CodeRegistration) : Prop :=
  In
    (CallDependency (proceed_call_cert contract))
    (registered_dependencies registration).

Lemma publish_success_preserves_loaded_code :
  forall st candidate next,
    publish st candidate = Some next ->
    state_loaded_code next = state_loaded_code st.
Proof.
  intros st candidate next Hpublish.
  unfold publish in Hpublish.
  destruct
    (finite_types_eqb
       (world_types (state_world st))
       (world_types candidate) &&
     (world_validb candidate &&
      registry_okb candidate (state_loaded_code st)))
    eqn:Haccepted;
    try discriminate.
  inversion Hpublish; subst next.
  reflexivity.
Qed.

Theorem escaped_proceed_contract_survives_publication :
  forall st candidate next
         source_world site source_call source_arm
         (contract :
            ProceedArmCertificate
              source_world site source_call source_arm)
         registration,
    In registration (state_loaded_code st) ->
    ProceedRegistration contract registration ->
    publish st candidate = Some next ->
    CallSatisfied
      (state_world next)
      (proceed_call_cert contract).
Proof.
  intros
    st candidate next
    source_world site source_call source_arm
    contract registration
    Hregistration Hdependency Hpublish.
  pose proof
    (publish_success_world_satisfies_registry
      st candidate next Hpublish)
    as Hregistry.
  unfold RegistrySatisfied in Hregistry.
  apply
    (Hregistry
      registration
      ltac:(rewrite
              (publish_success_preserves_loaded_code
                st candidate next Hpublish);
            exact Hregistration)
      (CallDependency (proceed_call_cert contract))
      Hdependency).
Qed.

Lemma escaped_proceed_exact_call_is_certified :
  forall source_world site source_call source_arm
         (contract :
            ProceedArmCertificate
              source_world site source_call source_arm)
         exact,
    ExactCallWithinBounds
      (semantic_types source_world)
      (proceed_surface contract)
      (site_selector site)
      (arm_parameters source_arm)
      (site_generic site)
      exact ->
    In exact
      (cert_exact_domain
        (proceed_call_cert contract)).
Proof.
  intros
    source_world site source_call source_arm
    contract exact Hwithin.
  rewrite (proceed_cert_exact_domain contract).
  eapply generate_call_domain_complete.
  exact Hwithin.
Qed.

Theorem escaped_proceed_later_target_result_refines_source_arm :
  forall st candidate next
         source_world site source_call source_arm
         (contract :
            ProceedArmCertificate
              source_world site source_call source_arm)
         registration exact,
    In registration (state_loaded_code st) ->
    ProceedRegistration contract registration ->
    publish st candidate = Some next ->
    ExactCallWithinBounds
      (semantic_types source_world)
      (proceed_surface contract)
      (site_selector site)
      (arm_parameters source_arm)
      (site_generic site)
      exact ->
    exists target,
      resolve
        (state_world next)
        (encode_exact_call exact)
      = Some target /\
      subtypeb
        (world_types (state_world next))
        (binding_result target)
        (arm_result source_arm)
      = true.
Proof.
  intros
    st candidate next
    source_world site source_call source_arm
    contract registration exact
    Hregistration Hdependency Hpublish Hwithin.
  assert (Hexact :
    In exact
      (cert_exact_domain
        (proceed_call_cert contract))).
  {
    eapply escaped_proceed_exact_call_is_certified.
    exact Hwithin.
  }
  pose proof
    (escaped_proceed_contract_survives_publication
      st candidate next
      source_world site source_call source_arm
      contract registration
      Hregistration Hdependency Hpublish)
    as Hsatisfied.
  unfold CallSatisfied in Hsatisfied.
  specialize (Hsatisfied exact Hexact).
  destruct Hsatisfied as
    [target
      [Hresolve
        [Hreceiver
          [Harguments Hresult]]]].
  exists target.
  split.
  - exact Hresolve.
  - rewrite <-
      (proceed_cert_result contract).
    exact Hresult.
Qed.

Theorem escaped_proceed_keeps_source_selector_generic_and_arguments :
  forall source_world site source_call source_arm
         (contract :
            ProceedArmCertificate
              source_world site source_call source_arm),
    cert_selector (proceed_call_cert contract) =
      site_selector site /\
    cert_generic (proceed_call_cert contract) =
      site_generic site /\
    cert_argument_bounds (proceed_call_cert contract) =
      arm_parameters source_arm /\
    cert_result_bound (proceed_call_cert contract) =
      arm_result source_arm.
Proof.
  intros source_world site source_call source_arm contract.
  repeat split.
  - exact (proceed_cert_selector contract).
  - exact (proceed_cert_generic contract).
  - exact (proceed_cert_arguments contract).
  - exact (proceed_cert_result contract).
Qed.

(**
  Interpretation.

  P3 supplies the machine-created source Arm evidence. The ProceedArmCertificate
  converts that retained Arm contract into the P1 CallCert shape and requires
  its explicit exact-call domain to equal the complete finite domain generated
  from surface + Arm arguments + fixed G. Its encoded runtime-key domain must
  also be exactly map encode_exact_call over that structural authority. This
  prevents an empty/incomplete certificate or a structural/runtime domain
  mismatch from making publication compatibility vacuous. Keeping the
  registration live means an accepted publication must satisfy that CallCert.
  Therefore a later Proceed may select a newly published target arm, but that
  target result remains below the retained source Arm.Result.

  This file does not prove:
    * that production escaped Proceed registers such a dependency;
    * that production publication implements BehaviorWorldSeed.publish;
    * that the P1 formal source is certified;
    * lifetime/unregistration rules for dead Proceed capabilities;
    * mapped/Rekey result transformation.

  Those are separate correspondence/certification gates.
*)
