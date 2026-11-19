(** 
  Evidence-role separation regressions for the typed-dispatch lattice.

  Status: CHECKED_PROOF, run research/paper/probes/evidence/runs/2026-11-19-p3-extension-formal/.

  The source interfaces CallSite, Call, ArmOf, Intercepted and MappedArmOf are
  deliberately not aliases.  This tiny model records the distinctions that a
  runtime representation must preserve and supplies negative lemmas used as
  regression obligations by the implementation correspondence.
*)

From Coq Require Import Bool.

Module TypedInterceptionEvidenceRoles.

Inductive EvidenceRole : Type :=
| ProvenSite
| CheckedSite
| DeclaredArm
| SelectedArm
| MappedDeclaredArm
| MappedSelectedArm.

Definition is_call_site (_ : EvidenceRole) : bool := true.

Definition is_call (role : EvidenceRole) : bool :=
  match role with
  | ProvenSite => true
  | _ => false
  end.

Definition is_arm_of (role : EvidenceRole) : bool :=
  match role with
  | DeclaredArm | SelectedArm | MappedDeclaredArm | MappedSelectedArm => true
  | _ => false
  end.

Definition is_intercepted (role : EvidenceRole) : bool :=
  match role with
  | SelectedArm | MappedSelectedArm => true
  | _ => false
  end.

Definition is_mapped_arm_of (role : EvidenceRole) : bool :=
  match role with
  | MappedDeclaredArm | MappedSelectedArm => true
  | _ => false
  end.

Theorem every_role_is_call_site :
  forall role,
    is_call_site role = true.
Proof.
  intros role. reflexivity.
Qed.

Theorem checked_site_is_not_call :
  is_call CheckedSite = false.
Proof.
  reflexivity.
Qed.

Theorem arm_of_is_not_call :
  forall role,
    is_arm_of role = true ->
    is_call role = false.
Proof.
  intros role Harm.
  destruct role; simpl in *; try discriminate; reflexivity.
Qed.

Theorem call_is_not_arm_of :
  forall role,
    is_call role = true ->
    is_arm_of role = false.
Proof.
  intros role Hcall.
  destruct role; simpl in *; try discriminate; reflexivity.
Qed.

Theorem intercepted_implies_arm_of :
  forall role,
    is_intercepted role = true ->
    is_arm_of role = true.
Proof.
  intros role Hintercepted.
  destruct role; simpl in *; try discriminate; reflexivity.
Qed.

Theorem mapped_arm_of_does_not_imply_intercepted :
  ~ (forall role,
      is_mapped_arm_of role = true ->
      is_intercepted role = true).
Proof.
  intro Hall.
  specialize (Hall MappedDeclaredArm eq_refl).
  discriminate.
Qed.

End TypedInterceptionEvidenceRoles.
