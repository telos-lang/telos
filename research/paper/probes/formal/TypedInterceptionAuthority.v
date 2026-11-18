(**
  Scoped no-forgery model for typed-interception authority.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  This development formalizes only the authority boundary audited for TI-P11.
  User/reflection actions may observe descriptive metadata and may use a
  capability already in their possession. They have no constructor that turns
  a descriptor into Invocation/Proceed authority. VM transitions are the only
  transitions that mint fresh capability identities.

  This is intentionally not a theorem about arbitrary native extensions,
  debugger/tooling authority, memory unsafety, or a future public CallKey
  descriptor with new inverse operations. Production correspondence remains a
  separate obligation.
*)

From Coq Require Import List.
Import ListNotations.

Module TypedInterceptionAuthority.

Inductive CapabilityKind : Type :=
| InvocationKind
| ProceedKind.

Record Capability : Type := {
  capability_kind : CapabilityKind;
  capability_id : nat;
}.

Inductive ReflectedFact : Type :=
| TypeDescription : nat -> ReflectedFact
| CallKeyDescription : nat -> ReflectedFact
| SelectorDescription : nat -> ReflectedFact
| ArgumentDescription : nat -> ReflectedFact
| ResultDescription : nat -> ReflectedFact.

Record AuthorityState : Type := {
  possessed_capabilities : list Capability;
  reflected_facts : list ReflectedFact;
  vm_minted_capabilities : list Capability;
}.

Definition with_reflected_fact
    (st : AuthorityState)
    (fact : ReflectedFact) : AuthorityState :=
  {|
    possessed_capabilities := possessed_capabilities st;
    reflected_facts := fact :: reflected_facts st;
    vm_minted_capabilities := vm_minted_capabilities st;
  |}.

Definition with_vm_mint
    (st : AuthorityState)
    (cap : Capability) : AuthorityState :=
  {|
    possessed_capabilities :=
      cap :: possessed_capabilities st;
    reflected_facts := reflected_facts st;
    vm_minted_capabilities :=
      cap :: vm_minted_capabilities st;
  |}.

(** Source-visible/reflection-only transitions.

    [UserUse] represents moving, invoking, passing, or otherwise using an
    already-possessed capability without creating a new capability identity.
    The reflection constructors produce descriptive facts only.
*)
Inductive UserStep : AuthorityState -> AuthorityState -> Prop :=
| UserReflectType :
    forall st id,
      UserStep st (with_reflected_fact st (TypeDescription id))
| UserReflectCallKey :
    forall st id,
      UserStep st
        (with_reflected_fact st (CallKeyDescription id))
| UserReflectSelector :
    forall st id,
      UserStep st
        (with_reflected_fact st (SelectorDescription id))
| UserReflectArguments :
    forall st id,
      UserStep st
        (with_reflected_fact st (ArgumentDescription id))
| UserReflectResult :
    forall st id,
      UserStep st
        (with_reflected_fact st (ResultDescription id))
| UserUse :
    forall st cap,
      In cap (possessed_capabilities st) ->
      UserStep st st.

(** Trusted VM transitions.

    Invocation creation is VM-owned. Proceed creation additionally requires an
    actual possessed Invocation capability, mirroring production
    [capture_proceed]'s dependence on a VM-created Invocation.
*)
Inductive MachineStep : AuthorityState -> AuthorityState -> Prop :=
| MachineUser :
    forall st st',
      UserStep st st' ->
      MachineStep st st'
| MachineMintInvocation :
    forall st id,
      MachineStep st
        (with_vm_mint st
          {| capability_kind := InvocationKind;
             capability_id := id |})
| MachineMintProceed :
    forall st invocation id,
      In invocation (possessed_capabilities st) ->
      capability_kind invocation = InvocationKind ->
      MachineStep st
        (with_vm_mint st
          {| capability_kind := ProceedKind;
             capability_id := id |}).

Inductive UserReach : AuthorityState -> AuthorityState -> Prop :=
| UserReachRefl :
    forall st,
      UserReach st st
| UserReachStep :
    forall st mid final,
      UserStep st mid ->
      UserReach mid final ->
      UserReach st final.

Inductive MachineReach : AuthorityState -> AuthorityState -> Prop :=
| MachineReachRefl :
    forall st,
      MachineReach st st
| MachineReachStep :
    forall st mid final,
      MachineStep st mid ->
      MachineReach mid final ->
      MachineReach st final.

Lemma user_step_preserves_capabilities :
  forall st st',
    UserStep st st' ->
    possessed_capabilities st' =
    possessed_capabilities st.
Proof.
  intros st st' Hstep.
  inversion Hstep; reflexivity.
Qed.

Lemma user_step_preserves_vm_mints :
  forall st st',
    UserStep st st' ->
    vm_minted_capabilities st' =
    vm_minted_capabilities st.
Proof.
  intros st st' Hstep.
  inversion Hstep; reflexivity.
Qed.

Theorem reflection_only_cannot_forge_capability :
  forall initial final,
    UserReach initial final ->
    possessed_capabilities final =
    possessed_capabilities initial.
Proof.
  intros initial final Hreach.
  induction Hreach.
  - reflexivity.
  - rewrite IHHreach.
    apply user_step_preserves_capabilities.
    exact H.
Qed.

Theorem reflection_only_cannot_add_vm_mint :
  forall initial final,
    UserReach initial final ->
    vm_minted_capabilities final =
    vm_minted_capabilities initial.
Proof.
  intros initial final Hreach.
  induction Hreach.
  - reflexivity.
  - rewrite IHHreach.
    apply user_step_preserves_vm_mints.
    exact H.
Qed.

Definition CapabilityProvenance
    (initial current : AuthorityState) : Prop :=
  forall cap,
    In cap (possessed_capabilities current) ->
    In cap (possessed_capabilities initial) \/
    In cap (vm_minted_capabilities current).

Lemma initial_capability_provenance :
  forall st,
    CapabilityProvenance st st.
Proof.
  intros st cap Hin.
  left.
  exact Hin.
Qed.

Lemma user_step_preserves_provenance :
  forall initial st st',
    CapabilityProvenance initial st ->
    UserStep st st' ->
    CapabilityProvenance initial st'.
Proof.
  intros initial st st' Hprov Hstep cap Hin.
  pose proof
    (user_step_preserves_capabilities
      st st' Hstep) as Hcaps.
  pose proof
    (user_step_preserves_vm_mints
      st st' Hstep) as Hmints.
  rewrite Hcaps in Hin.
  specialize (Hprov cap Hin).
  destruct Hprov as [Hinitial | Hmint].
  - left. exact Hinitial.
  - right. rewrite Hmints. exact Hmint.
Qed.

Lemma vm_mint_preserves_old_mint_membership :
  forall st cap old,
    In old (vm_minted_capabilities st) ->
    In old
      (vm_minted_capabilities
        (with_vm_mint st cap)).
Proof.
  intros st cap old Hin.
  simpl.
  right.
  exact Hin.
Qed.

Lemma machine_step_preserves_provenance :
  forall initial st st',
    CapabilityProvenance initial st ->
    MachineStep st st' ->
    CapabilityProvenance initial st'.
Proof.
  intros initial st st' Hprov Hstep.
  destruct Hstep as
    [user_st user_st' Huser
    | mint_st id
    | proceed_st invocation id HinInvocation HinvocationKind].
  - eapply user_step_preserves_provenance.
    + exact Hprov.
    + exact Huser.
  - intros cap Hin.
    simpl in Hin.
    destruct Hin as [Hnew | Hold].
    + right.
      simpl.
      left.
      exact Hnew.
    + specialize (Hprov cap Hold).
      destruct Hprov as [Hinitial | Hmint].
      * left. exact Hinitial.
      * right.
        simpl.
        right.
        exact Hmint.
  - intros cap Hin.
    simpl in Hin.
    destruct Hin as [Hnew | Hold].
    + right.
      simpl.
      left.
      exact Hnew.
    + specialize (Hprov cap Hold).
      destruct Hprov as [Hinitial | Hmint].
      * left. exact Hinitial.
      * right.
        simpl.
        right.
        exact Hmint.
Qed.

Theorem every_capability_has_initial_or_vm_provenance :
  forall initial final,
    MachineReach initial final ->
    CapabilityProvenance initial final.
Proof.
  intros initial final Hreach.
  assert (Hgen :
    forall mid,
      CapabilityProvenance initial mid ->
      MachineReach mid final ->
      CapabilityProvenance initial final).
  { clear Hreach.
    intros mid Hprov Hmid.
    induction Hmid as [st | st mid' final' Hstep Hrest IH].
    - exact Hprov.
    - apply IH.
      eapply machine_step_preserves_provenance.
      + exact Hprov.
      + exact Hstep. }
  apply (Hgen initial).
  - apply initial_capability_provenance.
  - exact Hreach.
Qed.

Corollary empty_source_possession_implies_vm_provenance :
  forall initial final cap,
    possessed_capabilities initial = [] ->
    MachineReach initial final ->
    In cap (possessed_capabilities final) ->
    In cap (vm_minted_capabilities final).
Proof.
  intros initial final cap Hempty Hreach Hin.
  pose proof
    (every_capability_has_initial_or_vm_provenance
      initial final Hreach cap Hin)
    as Hprov.
  destruct Hprov as [Hinitial | Hmint].
  - rewrite Hempty in Hinitial.
    contradiction.
  - exact Hmint.
Qed.

(** Interpretation.

    [reflection_only_cannot_forge_capability] states the reflection/no-inverse
    boundary directly: descriptive operations do not change possession.

    [every_capability_has_initial_or_vm_provenance] is the stronger mixed-trace
    provenance statement: if a capability is present after arbitrary user and
    VM transitions, it was either possessed at the start or appears in the
    VM-mint log. A source program starting with no capability can therefore
    obtain one only through a trusted VM mint transition.

    The theorem would cease to hold if the source/reflection grammar gained an
    action such as:

      Descriptor -> Invocation
      Descriptor -> Proceed
      raw object storage -> InterceptionCall -> capability

    without routing that action through the VM authority boundary. That is the
    formal counterpart of TI-M32..TI-M35 and TI-M44..TI-M47.
*)

End TypedInterceptionAuthority.
