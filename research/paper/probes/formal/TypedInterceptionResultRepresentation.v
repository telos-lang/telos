(**
  Concrete transformed caller Result representation contracts.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  This file separates preservation safety from representation precision.

  A mapped caller contract is semantically the downward closure of the finite
  armwise mapped result alternatives. A production Telos Result type is safe
  when that semantic contract is contained in the concrete Result type. Exact
  representation additionally requires the converse on known finite types.

  Crucially, preservation requires only SafeResultRepresentation because the
  handler itself remains Arm-indexed. A broad concrete caller Result does not
  reintroduce TI-N1 unless it is incorrectly reused as the handler bound.
*)

From Coq Require Import List.
Import ListNotations.

Require Import FiniteDispatchCore.
Require Import TypedInterceptionFiniteBridge.
Require Import TypedInterceptionFiniteMachineBridge.

Import TypedInterceptionFiniteBridge.TypedInterceptionFiniteBridge.
Import TypedInterceptionFiniteMachineBridge.TypedInterceptionFiniteMachineBridge.

Module TypedInterceptionResultRepresentation.

Record SafeResultRepresentation
    (g : FiniteTypes)
    (alternatives : list TypeId) : Type := {
  safe_represented_result : TypeId;

  safe_represented_result_known :
    type_knownb g safe_represented_result = true;

  safe_covers_semantic_alternatives :
    forall bound,
      In bound alternatives ->
      finite_machine_subtype
        g
        bound
        safe_represented_result
}.

Definition concrete_result_accepts
    (g : FiniteTypes)
    (represented_result actual : TypeId) : Prop :=
  finite_machine_subtype
    g
    actual
    represented_result.

Theorem safe_representation_contains_semantic_acceptance :
  forall world alternatives
         (representation :
            SafeResultRepresentation
              (semantic_types world)
              alternatives),
    SemanticWorldValid world ->
    forall actual,
      MappedCallerAccepts
        (semantic_types world)
        alternatives
        actual ->
      concrete_result_accepts
        (semantic_types world)
        (safe_represented_result
          (semantic_types world)
          alternatives
          representation)
        actual.
Proof.
  intros
    world alternatives representation
    Hworld actual Haccepted.
  unfold MappedCallerAccepts in Haccepted.
  destruct Haccepted as
    [bound [Hin HactualBound]].
  unfold concrete_result_accepts.
  eapply finite_machine_subtype_transitive.
  - unfold SemanticWorldValid in Hworld.
    destruct Hworld as [Htypes _].
    exact Htypes.
  - exact HactualBound.
  - eapply safe_covers_semantic_alternatives.
    exact Hin.
Qed.

Theorem safe_representation_contains_selected_rekey :
  forall map_result world site call winner
         (representation :
            SafeResultRepresentation
              (semantic_types world)
              (mapped_caller_results
                map_result world site)),
    SemanticWorldValid world ->
    FiniteInvocationEvidence
      world site call winner ->
    concrete_result_accepts
      (semantic_types world)
      (safe_represented_result
        (semantic_types world)
        (mapped_caller_results
          map_result world site)
        representation)
      (map_result (arm_result winner)).
Proof.
  intros
    map_result world site call winner
    representation Hworld Hinv.
  eapply safe_representation_contains_semantic_acceptance.
  - exact Hworld.
  - eapply selected_rekey_is_accepted_by_mapped_caller.
    exact Hinv.
Qed.

Record ExactResultRepresentation
    (g : FiniteTypes)
    (alternatives : list TypeId) : Type := {
  exact_safe_representation :
    SafeResultRepresentation g alternatives;

  exact_no_spurious_known_results :
    forall actual,
      type_knownb g actual = true ->
      concrete_result_accepts
        g
        (safe_represented_result
          g alternatives
          exact_safe_representation)
        actual ->
      MappedCallerAccepts
        g
        alternatives
        actual
}.

Definition exact_represented_result
    {g alternatives}
    (representation :
      ExactResultRepresentation g alternatives) : TypeId :=
  safe_represented_result
    g
    alternatives
    (exact_safe_representation
      g
      alternatives
      representation).

Theorem exact_representation_equivalence_on_known_types :
  forall world alternatives
         (representation :
            ExactResultRepresentation
              (semantic_types world)
              alternatives),
    SemanticWorldValid world ->
    forall actual,
      type_knownb
        (semantic_types world)
        actual
      = true ->
      (MappedCallerAccepts
         (semantic_types world)
         alternatives
         actual
       <->
       concrete_result_accepts
         (semantic_types world)
         (exact_represented_result representation)
         actual).
Proof.
  intros
    world alternatives representation
    Hworld actual Hknown.
  split.
  - intro Hsemantic.
    unfold exact_represented_result.
    eapply safe_representation_contains_semantic_acceptance.
    + exact Hworld.
    + exact Hsemantic.
  - intro Hconcrete.
    eapply exact_no_spurious_known_results.
    + exact Hknown.
    + exact Hconcrete.
Qed.

Definition SpuriousConcreteResult
    (g : FiniteTypes)
    (alternatives : list TypeId)
    (represented_result : TypeId) : Prop :=
  exists actual,
    type_knownb g actual = true /\
    concrete_result_accepts
      g
      represented_result
      actual /\
    ~ MappedCallerAccepts
        g
        alternatives
        actual.

Theorem exact_representation_has_no_spurious_result :
  forall world alternatives
         (representation :
            ExactResultRepresentation
              (semantic_types world)
              alternatives),
    ~ SpuriousConcreteResult
        (semantic_types world)
        alternatives
        (exact_represented_result representation).
Proof.
  intros world alternatives representation Hspurious.
  unfold SpuriousConcreteResult in Hspurious.
  destruct Hspurious as
    [actual [Hknown [Hconcrete HnotSemantic]]].
  apply HnotSemantic.
  eapply exact_no_spurious_known_results.
  - exact Hknown.
  - exact Hconcrete.
Qed.

Definition SafeButImpreciseResultRepresentation
    (g : FiniteTypes)
    (alternatives : list TypeId)
    (representation :
      SafeResultRepresentation g alternatives) : Prop :=
  SpuriousConcreteResult
    g
    alternatives
    (safe_represented_result
      g alternatives representation).

Theorem imprecision_does_not_break_selected_rekey_safety :
  forall map_result world site call winner
         (representation :
            SafeResultRepresentation
              (semantic_types world)
              (mapped_caller_results
                map_result world site)),
    SemanticWorldValid world ->
    FiniteInvocationEvidence
      world site call winner ->
    SafeButImpreciseResultRepresentation
      (semantic_types world)
      (mapped_caller_results map_result world site)
      representation ->
    concrete_result_accepts
      (semantic_types world)
      (safe_represented_result
        (semantic_types world)
        (mapped_caller_results
          map_result world site)
        representation)
      (map_result (arm_result winner)).
Proof.
  intros
    map_result world site call winner representation
    Hworld Hinv Himprecise.
  eapply safe_representation_contains_selected_rekey.
  - exact Hworld.
  - exact Hinv.
Qed.

(**
  Interpretation:

  * SafeResultRepresentation is the preservation contract:
      semantic armwise caller results <: concrete Telos caller Result.

  * ExactResultRepresentation is a stronger precision contract:
      on known finite types, the concrete caller Result denotes exactly the
      semantic armwise caller acceptance relation.

  * A safe-but-imprecise representation is allowed by the preservation proof.
    The dangerous rule remains:
      HandlerBound := concrete broad caller Result
    instead of:
      HandlerBound := Rekey<SelectedArm>.Result.

  Therefore the production implementation may choose a broad nominal/union
  caller Result for ergonomic reasons without invalidating the P3 soundness
  theorem, provided handler typing stays Arm-indexed and the representation is
  at least safe.
*)

End TypedInterceptionResultRepresentation.
