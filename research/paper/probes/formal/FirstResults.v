(*
  FIRST RESULTS CORPUS — UNCHECKED UNTIL ROCQ/COQ IS RUN.

  This file is intentionally closed and executable. It instantiates the finite
  semantic kernel with a tiny nominal universe and evaluates the paper's core
  motivating cases:

    1. a baseline call contract is accepted;
    2. adding a more-specific covariant arm preserves the old call contract;
    3. adding a more-specific result-widening arm is rejected;
    4. an incomparable overlapping pair is rejected as ambiguous;
    5. semantic projection into resolved rows preserves the safe Call check.

  Every Example below should reduce by computation. Once checked by the proof
  assistant, these become the first mechanized experimental results rather than
  design-only obligations.
*)

From Coq Require Import List Bool Arith.
Require Import FiniteDispatchCore ExactCallEncoding BehaviorWorldSeed SemanticProjection.
Import ListNotations.

Definition TTop : TypeId := 0.
Definition TAnimal : TypeId := 1.
Definition TDog : TypeId := 2.
Definition TText : TypeId := 3.
Definition THtml : TypeId := 4.
Definition TSocket : TypeId := 5.

Definition FormatSelector : SelectorId := 10.
Definition NonGeneric : GenericId := 0.

Definition paper_types : FiniteTypes :=
  {| finite_types := [TTop; TAnimal; TDog; TText; THtml; TSocket];
     runtime_types := [TAnimal; TDog; TText; THtml; TSocket];
     subtype_pairs :=
       [(TTop, TTop);
        (TAnimal, TAnimal); (TAnimal, TTop);
        (TDog, TDog); (TDog, TAnimal); (TDog, TTop);
        (TText, TText); (TText, TTop);
        (THtml, THtml); (THtml, TText); (THtml, TTop);
        (TSocket, TSocket); (TSocket, TTop)] |}.

Example first_result_finite_type_universe_valid :
  finite_types_validb paper_types = true.
Proof.
  vm_compute. reflexivity.
Qed.

Definition broad_format_arm : Arm :=
  {| arm_id := 1;
     arm_parameters := [TAnimal];
     arm_result := TText;
     arm_binding := 100 |}.

Definition covariant_dog_arm : Arm :=
  {| arm_id := 2;
     arm_parameters := [TDog];
     arm_result := THtml;
     arm_binding := 101 |}.

Definition widening_dog_arm : Arm :=
  {| arm_id := 3;
     arm_parameters := [TDog];
     arm_result := TSocket;
     arm_binding := 102 |}.

Definition baseline_entry : RouteEntry :=
  {| route_receiver := TDog;
     route_selector := FormatSelector;
     route_arms := [broad_format_arm] |}.

Definition safe_refined_entry : RouteEntry :=
  {| route_receiver := TDog;
     route_selector := FormatSelector;
     route_arms := [broad_format_arm; covariant_dog_arm] |}.

Definition bad_refined_entry : RouteEntry :=
  {| route_receiver := TDog;
     route_selector := FormatSelector;
     route_arms := [broad_format_arm; widening_dog_arm] |}.

Definition baseline_world : SemanticWorld :=
  {| semantic_types := paper_types;
     semantic_routes := [baseline_entry] |}.

Definition safe_refined_world : SemanticWorld :=
  {| semantic_types := paper_types;
     semantic_routes := [safe_refined_entry] |}.

Definition bad_refined_world : SemanticWorld :=
  {| semantic_types := paper_types;
     semantic_routes := [bad_refined_entry] |}.

Definition old_format_contract (world : SemanticWorld) : bool :=
  semantic_call_okb
    world
    TDog
    FormatSelector
    [TAnimal]
    NonGeneric
    TText.

Example first_result_baseline_world_valid :
  semantic_world_validb baseline_world = true.
Proof.
  vm_compute. reflexivity.
Qed.

Example first_result_baseline_call_accepted :
  old_format_contract baseline_world = true.
Proof.
  vm_compute. reflexivity.
Qed.

Example first_result_covariant_specialization_world_valid :
  semantic_world_validb safe_refined_world = true.
Proof.
  vm_compute. reflexivity.
Qed.

Example first_result_covariant_specialization_preserves_old_call :
  old_format_contract safe_refined_world = true.
Proof.
  vm_compute. reflexivity.
Qed.


Definition exact_dog_format_call : ExactCall :=
  {| call_receiver := TDog;
     call_selector := FormatSelector;
     call_arguments := [TDog];
     call_generic := NonGeneric |}.

Example first_result_covariant_specialization_selected :
  resolve_call safe_refined_world exact_dog_format_call =
    Selected covariant_dog_arm.
Proof.
  vm_compute. reflexivity.
Qed.

Example first_result_covariant_specialization_is_unique_least :
  SelectedLeast
    paper_types
    exact_dog_format_call
    [broad_format_arm; covariant_dog_arm]
    covariant_dog_arm.
Proof.
  apply select_arms_selected_least.
  vm_compute. reflexivity.
Qed.


Example first_result_covariant_contract_semantically_satisfied :
  SemanticCallSatisfied
    safe_refined_world
    TDog
    FormatSelector
    [TAnimal]
    NonGeneric
    TText.
Proof.
  apply semantic_call_okb_sound.
  exact first_result_covariant_specialization_preserves_old_call.
Qed.

Example first_result_widening_specialization_world_rejected :
  semantic_world_validb bad_refined_world = false.
Proof.
  vm_compute. reflexivity.
Qed.

Example first_result_widening_specialization_breaks_old_call :
  old_format_contract bad_refined_world = false.
Proof.
  vm_compute. reflexivity.
Qed.

Definition dog_animal_arm : Arm :=
  {| arm_id := 20;
     arm_parameters := [TDog; TAnimal];
     arm_result := TText;
     arm_binding := 200 |}.

Definition animal_dog_arm : Arm :=
  {| arm_id := 21;
     arm_parameters := [TAnimal; TDog];
     arm_result := TText;
     arm_binding := 201 |}.

Definition ambiguous_entry : RouteEntry :=
  {| route_receiver := TDog;
     route_selector := FormatSelector;
     route_arms := [dog_animal_arm; animal_dog_arm] |}.

Definition ambiguous_world : SemanticWorld :=
  {| semantic_types := paper_types;
     semantic_routes := [ambiguous_entry] |}.

Definition dog_dog_call : ExactCall :=
  {| call_receiver := TDog;
     call_selector := FormatSelector;
     call_arguments := [TDog; TDog];
     call_generic := NonGeneric |}.

Example first_result_incomparable_overlap_selects_ambiguous :
  resolve_call ambiguous_world dog_dog_call = Ambiguous.
Proof.
  vm_compute. reflexivity.
Qed.

Example first_result_ambiguous_world_rejected :
  semantic_world_validb ambiguous_world = false.
Proof.
  vm_compute. reflexivity.
Qed.

Definition broad_binding_metadata : BindingMetadata :=
  {| metadata_binding_id := 100;
     metadata_body_id := 1000;
     metadata_body_digest := 5000;
     metadata_inline_digest := None |}.

Definition covariant_binding_metadata : BindingMetadata :=
  {| metadata_binding_id := 101;
     metadata_body_id := 1001;
     metadata_body_digest := 5001;
     metadata_inline_digest := None |}.

Definition safe_binding_metadata : list BindingMetadata :=
  [broad_binding_metadata; covariant_binding_metadata].

Definition projected_old_contract : ProjectedCallCert :=
  project_call_cert
    paper_types
    700
    TDog
    FormatSelector
    [TAnimal]
    NonGeneric
    TText.

Definition projected_safe_world : option DispatchWorld :=
  project_world
    900
    safe_refined_world
    safe_binding_metadata
    (projected_exact_domain projected_old_contract).

Example first_result_safe_projection_succeeds :
  match projected_safe_world with
  | Some _ => true
  | None => false
  end = true.
Proof.
  vm_compute. reflexivity.
Qed.

Example first_result_projected_seed_checker_accepts_old_call :
  match projected_safe_world with
  | Some resolved =>
      projected_seed_call_okb resolved projected_old_contract
  | None => false
  end = true.
Proof.
  vm_compute. reflexivity.
Qed.


Example first_result_projected_seed_contract_satisfied :
  exists resolved,
    projected_safe_world = Some resolved /\
    CallSatisfied resolved (to_seed_call_cert projected_old_contract).
Proof.
  destruct projected_safe_world as [resolved |] eqn:Hworld.
  - exists resolved. split; [reflexivity |].
    apply projected_seed_call_okb_sound.
    pose proof first_result_projected_seed_checker_accepts_old_call as Haccepted.
    rewrite Hworld in Haccepted. simpl in Haccepted.
    exact Haccepted.
  - pose proof first_result_safe_projection_succeeds as Hprojection.
    rewrite Hworld in Hprojection. discriminate.
Qed.

Example first_result_projected_world_call_correspondence :
  exists resolved,
    projected_safe_world = Some resolved /\
    ProjectionCallCorrespondence
      safe_refined_world resolved projected_old_contract.
Proof.
  destruct projected_safe_world as [resolved |] eqn:Hworld.
  - exists resolved. split; [reflexivity |].
    unfold projected_safe_world in Hworld.
    unfold projected_old_contract.
    eapply project_world_call_correspondence.
    exact Hworld.
  - pose proof first_result_safe_projection_succeeds as Hprojection.
    rewrite Hworld in Hprojection. discriminate.
Qed.

Definition bad_binding_metadata : list BindingMetadata :=
  [broad_binding_metadata;
   {| metadata_binding_id := 102;
      metadata_body_id := 1002;
      metadata_body_digest := 5002;
      metadata_inline_digest := None |}].

Definition projected_bad_world : option DispatchWorld :=
  project_world
    901
    bad_refined_world
    bad_binding_metadata
    (projected_exact_domain projected_old_contract).

Example first_result_bad_projection_fails_closed :
  projected_bad_world = None.
Proof.
  vm_compute. reflexivity.
Qed.
