(** 
  Typed pack-shape model for Transformation.lowered(using:).

  Status: CHECKED_PROOF, run research/paper/probes/evidence/runs/2026-11-19-p3-extension-formal/.

  This file deliberately proves only the compiler intrinsic's structural
  obligation.  It does not assume that a user-defined LowerArguments mapper is
  an inverse for FA and it does not prove termination of arbitrary user code.
  Given a slotwise lowering operation FA<T> -> T, the intrinsic traversal
  preserves position, labels, rest topology and the setter-assigned lane while
  returning a pack whose slot values are indexed by the source types.
*)

From Coq Require Import List Arith Bool.
Import ListNotations.

Module TypedInterceptionLowerArguments.

Inductive SlotShape : Type :=
| Positional
| Labeled (label : nat)
| PositionalRest
| LabeledRest (label : nat)
| CompleteRest
| Assigned.

Definition slot_label (shape : SlotShape) : option nat :=
  match shape with
  | Labeled label => Some label
  | LabeledRest label => Some label
  | _ => None
  end.

Definition slot_is_rest (shape : SlotShape) : bool :=
  match shape with
  | PositionalRest | LabeledRest _ | CompleteRest => true
  | _ => false
  end.

Definition slot_is_assigned (shape : SlotShape) : bool :=
  match shape with
  | Assigned => true
  | _ => false
  end.

Section TypedTraversal.

Variable TypeId : Type.
Variable Value : TypeId -> Type.
Variable FA : TypeId -> TypeId.
Variable lower_value : forall T, Value (FA T) -> Value T.

Record MappedSlot : Type := {
  mapped_shape : SlotShape;
  mapped_source_type : TypeId;
  mapped_value : Value (FA mapped_source_type)
}.

Record SourceSlot : Type := {
  source_shape : SlotShape;
  source_type : TypeId;
  source_value : Value source_type
}.

Definition lower_slot (slot : MappedSlot) : SourceSlot :=
  {|
    source_shape := mapped_shape slot;
    source_type := mapped_source_type slot;
    source_value := lower_value
      (mapped_source_type slot)
      (mapped_value slot)
  |}.

Definition lower_pack (pack : list MappedSlot) : list SourceSlot :=
  map lower_slot pack.

Definition mapped_shapes (pack : list MappedSlot) : list SlotShape :=
  map mapped_shape pack.

Definition source_shapes (pack : list SourceSlot) : list SlotShape :=
  map source_shape pack.

Definition mapped_source_types (pack : list MappedSlot) : list TypeId :=
  map mapped_source_type pack.

Definition source_types (pack : list SourceSlot) : list TypeId :=
  map source_type pack.

Definition mapped_labels (pack : list MappedSlot) : list (option nat) :=
  map (fun slot => slot_label (mapped_shape slot)) pack.

Definition source_labels (pack : list SourceSlot) : list (option nat) :=
  map (fun slot => slot_label (source_shape slot)) pack.

Definition mapped_rest_topology (pack : list MappedSlot) : list bool :=
  map (fun slot => slot_is_rest (mapped_shape slot)) pack.

Definition source_rest_topology (pack : list SourceSlot) : list bool :=
  map (fun slot => slot_is_rest (source_shape slot)) pack.

Definition mapped_assigned_topology (pack : list MappedSlot) : list bool :=
  map (fun slot => slot_is_assigned (mapped_shape slot)) pack.

Definition source_assigned_topology (pack : list SourceSlot) : list bool :=
  map (fun slot => slot_is_assigned (source_shape slot)) pack.

Theorem lower_slot_shape :
  forall slot,
    source_shape (lower_slot slot) = mapped_shape slot.
Proof.
  reflexivity.
Qed.

Theorem lower_slot_type :
  forall slot,
    source_type (lower_slot slot) = mapped_source_type slot.
Proof.
  reflexivity.
Qed.

Theorem lower_pack_position :
  forall pack,
    length (lower_pack pack) = length pack.
Proof.
  intros pack.
  unfold lower_pack.
  now rewrite length_map.
Qed.

Theorem lower_pack_shape :
  forall pack,
    source_shapes (lower_pack pack) = mapped_shapes pack.
Proof.
  induction pack as [|slot rest IH].
  - reflexivity.
  - simpl. rewrite IH. reflexivity.
Qed.

Theorem lower_pack_labels :
  forall pack,
    source_labels (lower_pack pack) = mapped_labels pack.
Proof.
  induction pack as [|slot rest IH].
  - reflexivity.
  - simpl. rewrite IH. reflexivity.
Qed.

Theorem lower_pack_rest :
  forall pack,
    source_rest_topology (lower_pack pack) =
    mapped_rest_topology pack.
Proof.
  induction pack as [|slot rest IH].
  - reflexivity.
  - simpl. rewrite IH. reflexivity.
Qed.

Theorem lower_pack_assigned :
  forall pack,
    source_assigned_topology (lower_pack pack) =
    mapped_assigned_topology pack.
Proof.
  induction pack as [|slot rest IH].
  - reflexivity.
  - simpl. rewrite IH. reflexivity.
Qed.

Theorem lower_pack_typed :
  forall pack,
    source_types (lower_pack pack) = mapped_source_types pack.
Proof.
  induction pack as [|slot rest IH].
  - reflexivity.
  - simpl. rewrite IH. reflexivity.
Qed.

End TypedTraversal.

(** 
  Interpretation: the intrinsic owns traversal and topology.  The only user
  premise is the typed slot operation FA<T> -> T supplied as [lower_value].
  Nothing here states or needs lower(raise(x)) = x.
*)

End TypedInterceptionLowerArguments.
