(**
  Finite generic/rest extension lemmas for typed interception.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-ratified).

  These lemmas stay above FiniteDispatchCore. They do not alter route
  selection. Their purpose is to make three P3 implementation extensions
  explicit in the same finite vocabulary used by the concrete Site/Arm bridge:
  one fixed ground generic descriptor and exact-selector rest instantiation.

  Finality is deliberately absent. The ratified suite makes finality an
  inheritance/replacement restriction only (FINAL-INHERITANCE-ONLY,
  PROXY-FINAL-MEDIATED): final target routes are mediated like any other.
  The previous revision's entry-target finality lemmas modelled a bypass rule
  that the language no longer has and were removed.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionFiniteBridge.
Require Import TypedInterceptionFiniteMachineBridge.
Require Import TypedInterceptionMachine.

Import TypedInterceptionFiniteBridge.TypedInterceptionFiniteBridge.
Import TypedInterceptionFiniteMachineBridge.TypedInterceptionFiniteMachineBridge.

Module TypedInterceptionFiniteExtensions.

Record SymbolicRestStub : Type := {
  rest_stub_identity : nat;
  rest_receiver_bound : TypeId;
  rest_argument_bounds : list TypeId;
  rest_generic : GenericId;
  rest_result_bound : TypeId
}.

Definition instantiate_rest_site
    (stub : SymbolicRestStub)
    (incoming_selector : SelectorId) : FiniteSite :=
  {|
    site_receiver_bound := rest_receiver_bound stub;
    site_selector := incoming_selector;
    site_argument_bounds := rest_argument_bounds stub;
    site_generic := rest_generic stub;
    site_result_bound := rest_result_bound stub
  |}.

Theorem rest_site_uses_exact_incoming_selector :
  forall stub selector,
    site_selector (instantiate_rest_site stub selector) = selector.
Proof.
  reflexivity.
Qed.

Theorem rest_site_preserves_fixed_generic :
  forall stub selector,
    site_generic (instantiate_rest_site stub selector) =
      rest_generic stub.
Proof.
  reflexivity.
Qed.

Theorem checked_rest_invocation_preserves_exact_selector :
  forall world stub incoming_selector call winner,
    FiniteInvocationEvidence
      world
      (instantiate_rest_site stub incoming_selector)
      call
      winner ->
    call_selector call = incoming_selector.
Proof.
  intros world stub incoming_selector call winner Hinv.
  pose proof
    (finite_invocation_exact_selector
      world
      (instantiate_rest_site stub incoming_selector)
      call
      winner
      Hinv)
    as Hselector.
  simpl in Hselector.
  exact Hselector.
Qed.

Theorem checked_rest_invocation_preserves_fixed_generic :
  forall world stub incoming_selector call winner,
    FiniteInvocationEvidence
      world
      (instantiate_rest_site stub incoming_selector)
      call
      winner ->
    call_generic call = rest_generic stub.
Proof.
  intros world stub incoming_selector call winner Hinv.
  pose proof
    (finite_invocation_exact_generic
      world
      (instantiate_rest_site stub incoming_selector)
      call
      winner
      Hinv)
    as Hgeneric.
  simpl in Hgeneric.
  exact Hgeneric.
Qed.

(** One symbolic stub serves every incoming selector: two instantiations
    share receiver bound, argument bounds, fixed G and result bound, and
    differ only in the exact selector each one records. *)
Theorem rest_instantiations_differ_only_in_selector :
  forall stub (left right : SelectorId),
    site_receiver_bound (instantiate_rest_site stub left) =
      site_receiver_bound (instantiate_rest_site stub right) /\
    site_argument_bounds (instantiate_rest_site stub left) =
      site_argument_bounds (instantiate_rest_site stub right) /\
    site_generic (instantiate_rest_site stub left) =
      site_generic (instantiate_rest_site stub right) /\
    site_result_bound (instantiate_rest_site stub left) =
      site_result_bound (instantiate_rest_site stub right) /\
    site_selector (instantiate_rest_site stub left) = left /\
    site_selector (instantiate_rest_site stub right) = right.
Proof.
  intros.
  repeat split.
Qed.

Theorem finite_proceed_preserves_ground_generic :
  forall world site retained target call,
    FiniteProceedEvidence
      world site retained target call ->
    call_generic call = site_generic site.
Proof.
  intros world site retained target call Hproceed.
  destruct Hproceed as [Hidentity _ _ _].
  destruct Hidentity as [_ Hgeneric].
  exact Hgeneric.
Qed.

Theorem finite_proceed_machine_target_uses_same_generic :
  forall world site retained target call,
    FiniteProceedEvidence
      world site retained target call ->
    TypedInterceptionMachine.key_generic
      (machine_selected_arm_key site retained)
    =
    TypedInterceptionMachine.key_generic
      (machine_selected_arm_key site target).
Proof.
  intros.
  reflexivity.
Qed.

(**
  Extension interpretation:

  * symbolic rest is a synthesis/declaration compression mechanism. A single
    stub identity can instantiate arbitrarily many exact Site selectors, but
    each constructed invocation proves equality with its incoming selector;

  * the rest stub and every concrete invocation retain one already-ground
    generic descriptor; no arm-level reinference appears in these definitions;

  * no finality classification exists; TypedInterceptionMachine's stub entry
    has no finality premise.
*)

End TypedInterceptionFiniteExtensions.
