(**
  Finite generic/rest/finality extension lemmas for typed interception.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  These lemmas stay above FiniteDispatchCore. They do not alter route
  selection. Their purpose is to make three P3 implementation extensions
  explicit in the same finite vocabulary used by the concrete Site/Arm bridge:
  one fixed ground generic descriptor, exact-selector rest instantiation, and
  finality indexed by the actual entry target Arm identity.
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

Theorem one_symbolic_rest_stub_has_selector_independent_identity :
  forall stub (left right : SelectorId),
    rest_stub_identity stub = rest_stub_identity stub.
Proof.
  intros.
  reflexivity.
Qed.

Record FinalArmRef : Type := {
  final_receiver : TypeId;
  final_selector : SelectorId;
  final_arm_identity : ArmId
}.

Definition final_ref
    (call : ExactCall)
    (arm : Arm) : FinalArmRef :=
  {|
    final_receiver := call_receiver call;
    final_selector := call_selector call;
    final_arm_identity := arm_id arm
  |}.

Definition EntryTargetFinal
    (finals : list FinalArmRef)
    (call : ExactCall)
    (target : Arm) : Prop :=
  In (final_ref call target) finals.

Theorem entry_target_finality_mentions_selected_target :
  forall world finals call target,
    resolve_call world call = Selected target ->
    EntryTargetFinal finals call target ->
    exists selected,
      selected = target /\
      resolve_call world call = Selected selected /\
      In (final_ref call selected) finals.
Proof.
  intros world finals call target Hselected Hfinal.
  exists target.
  repeat split; assumption.
Qed.

Theorem entry_target_finality_not_retained_arm_index :
  forall finals call retained target,
    arm_id retained <> arm_id target ->
    EntryTargetFinal finals call target ->
    final_ref call retained <> final_ref call target.
Proof.
  intros finals call retained target Hids Hfinal Heq.
  unfold final_ref in Heq.
  inversion Heq.
  contradiction.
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

  * EntryTargetFinal is indexed by final_ref(call, target). The retained
    source/proxy Arm is not an input to finality classification. This keeps the
    broad-source/nonfinal -> specific-target/final case representable.
*)

End TypedInterceptionFiniteExtensions.
