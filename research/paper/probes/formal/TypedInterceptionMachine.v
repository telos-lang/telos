(**
  Fixed-surface small-step calculus for arm- and site-indexed interception.

  Status: CHECKED_PROOF by gate-p3.sh + audit_p3.py
  (run record: evidence/runs/2026-11-18-p3-formal; dirty tree over f81ecd894).

  This file is intentionally type-level. It does not execute Telos bodies and
  it does not define route selection. SourceInvocation, ProceedSelection, and
  DirectSelection are evidence supplied by the shared typed-dispatch layer.
  The purpose of this file is to make handler entry/return, Proceed, target
  return, final bypass, and mapped handler bounds explicit enough to state and
  prove local preservation/progress.

  "Fixed surface" means the source/proxy and target dispatch inputs remain
  immutable during one derivation. Live-world escaped Proceed belongs to the
  P1/P3 composition theorem and is not assumed here.
*)

From Coq Require Import List.
Import ListNotations.

Module TypedInterceptionMachine.

Section FixedSurfaceMachine.

Context {Ty Selector Generic : Type}.

Variable subtype : Ty -> Ty -> Prop.
Variable arguments_refine : list Ty -> list Ty -> Prop.

Hypothesis subtype_reflexive :
  forall t, subtype t t.

Hypothesis subtype_transitive :
  forall a b c,
    subtype a b ->
    subtype b c ->
    subtype a c.

Record CallKey : Type := {
  key_selector : Selector;
  key_generic : Generic;
  key_arguments : list Ty;
  key_result : Ty;
}.

Record SourceInvocation (site arm : CallKey) : Prop := {
  source_same_selector :
    key_selector site = key_selector arm;
  source_same_generic :
    key_generic site = key_generic arm;
  source_arm_result_refines_site :
    subtype (key_result arm) (key_result site);
}.

Record ProceedSelection (arm target : CallKey) : Prop := {
  proceed_same_selector :
    key_selector arm = key_selector target;
  proceed_same_generic :
    key_generic arm = key_generic target;
  proceed_target_arguments_refine_arm :
    arguments_refine
      (key_arguments target)
      (key_arguments arm);
  proceed_target_result_refines_arm :
    subtype (key_result target) (key_result arm);
}.

Record DirectSelection (caller target : CallKey) : Prop := {
  direct_same_selector :
    key_selector caller = key_selector target;
  direct_same_generic :
    key_generic caller = key_generic target;
}.

(**
  DirectSelection deliberately does not require target.arguments <: caller
  Site.arguments. Static caller bounds and a runtime-selected overload domain
  can be incomparable while the exact runtime argument inhabits both. Exact
  argument admission belongs to the concrete dispatch bridge.
*)

Record MachineContract : Type := {
  source_site : CallKey;
  source_arm : CallKey;
  caller_site : CallKey;
  handler_result_bound : Ty;
  entry_target_arm : CallKey;
  caller_accepts : Ty -> Prop;

  contract_source_invocation :
    SourceInvocation source_site source_arm;

  contract_entry_target_selection :
    ProceedSelection source_arm entry_target_arm;

  contract_handler_result_accepted :
    caller_accepts handler_result_bound;

  contract_caller_downward_closed :
    forall actual bound,
      subtype actual bound ->
      caller_accepts bound ->
      caller_accepts actual;
}.

Definition make_ordinary_contract
    (site arm entry_target : CallKey)
    (Hinv : SourceInvocation site arm)
    (Htarget : ProceedSelection arm entry_target)
    : MachineContract.
Proof.
  refine {|
    source_site := site;
    source_arm := arm;
    caller_site := site;
    handler_result_bound := key_result arm;
    entry_target_arm := entry_target;
    caller_accepts :=
      fun result => subtype result (key_result site);
    contract_source_invocation := Hinv;
    contract_entry_target_selection := Htarget;
    contract_handler_result_accepted := _;
    contract_caller_downward_closed := _
  |}.
  - destruct Hinv as [_ _ Hresult].
    exact Hresult.
  - intros actual bound Hactual Hbound.
    eapply subtype_transitive.
    + exact Hactual.
    + exact Hbound.
Defined.

Variable map_result : Ty -> Ty.

Record RekeyShape (source target : CallKey) : Prop := {
  rekey_same_selector :
    key_selector source = key_selector target;
  rekey_same_generic :
    key_generic source = key_generic target;
  rekey_same_arguments :
    key_arguments source = key_arguments target;
  rekey_result :
    key_result target = map_result (key_result source);
}.

Definition make_mapped_contract
    (site arm transformed_site transformed_arm entry_target : CallKey)
    (accepts : Ty -> Prop)
    (Hinv : SourceInvocation site arm)
    (Hrekey : RekeyShape arm transformed_arm)
    (Hentry : ProceedSelection arm entry_target)
    (Haccepted :
      accepts (key_result transformed_arm))
    (Hdownward :
      forall actual bound,
        subtype actual bound ->
        accepts bound ->
        accepts actual)
    : MachineContract :=
  {|
    source_site := site;
    source_arm := arm;
    caller_site := transformed_site;
    handler_result_bound := key_result transformed_arm;
    entry_target_arm := entry_target;
    caller_accepts := accepts;
    contract_source_invocation := Hinv;
    contract_entry_target_selection := Hentry;
    contract_handler_result_accepted := Haccepted;
    contract_caller_downward_closed := Hdownward
  |}.

Inductive HandlerInstruction : Type :=
| HReturn : Ty -> HandlerInstruction
| HProceed : CallKey -> HandlerInstruction
| HReturnLast : HandlerInstruction.

Inductive ProgramWellTyped
    (contract : MachineContract)
    : option Ty -> list HandlerInstruction -> Prop :=
| PWT_Return :
    forall last result,
      subtype result (handler_result_bound contract) ->
      ProgramWellTyped contract last [HReturn result]
| PWT_Proceed :
    forall last target rest,
      ProceedSelection (source_arm contract) target ->
      ProgramWellTyped
        contract
        (Some (key_result target))
        rest ->
      ProgramWellTyped
        contract
        last
        (HProceed target :: rest)
| PWT_ReturnLast :
    forall result,
      subtype result (handler_result_bound contract) ->
      ProgramWellTyped contract (Some result) [HReturnLast].

Lemma program_last_refinement :
  forall contract program actual declared,
    subtype actual declared ->
    ProgramWellTyped contract (Some declared) program ->
    ProgramWellTyped contract (Some actual) program.
Proof.
  intros contract program actual declared Hactual Hprogram.
  inversion Hprogram; subst.
  - apply PWT_Return.
    assumption.
  - eapply PWT_Proceed; eassumption.
  - apply PWT_ReturnLast.
    eapply subtype_transitive; eassumption.
Qed.

Variable target_final : CallKey -> Prop.

Inductive TargetContinuation : Type :=
| ReturnToCaller
| ReturnToHandler.

Inductive Control : Type :=
| Stub :
    MachineContract ->
    list HandlerInstruction ->
    Control
| Handler :
    MachineContract ->
    list HandlerInstruction ->
    option Ty ->
    Control
| Target :
    MachineContract ->
    list HandlerInstruction ->
    CallKey ->
    TargetContinuation ->
    Control
| Done :
    MachineContract ->
    Ty ->
    Control.

Inductive Step : Control -> Control -> Prop :=
| Step_StubEnter :
    forall contract program,
      ~ target_final (entry_target_arm contract) ->
      Step
        (Stub contract program)
        (Handler contract program None)
| Step_StubFinal :
    forall contract program,
      target_final (entry_target_arm contract) ->
      DirectSelection
        (caller_site contract)
        (entry_target_arm contract) ->
      caller_accepts
        contract
        (key_result (entry_target_arm contract)) ->
      Step
        (Stub contract program)
        (Target
          contract
          []
          (entry_target_arm contract)
          ReturnToCaller)
| Step_HandlerReturn :
    forall contract last result,
      subtype result (handler_result_bound contract) ->
      Step
        (Handler contract [HReturn result] last)
        (Done contract result)
| Step_HandlerProceed :
    forall contract last target rest,
      ProceedSelection (source_arm contract) target ->
      Step
        (Handler contract (HProceed target :: rest) last)
        (Target contract rest target ReturnToHandler)
| Step_HandlerReturnLast :
    forall contract result,
      subtype result (handler_result_bound contract) ->
      Step
        (Handler contract [HReturnLast] (Some result))
        (Done contract result)
| Step_TargetToHandler :
    forall contract rest target result,
      subtype result (key_result target) ->
      Step
        (Target contract rest target ReturnToHandler)
        (Handler contract rest (Some result))
| Step_TargetToCaller :
    forall contract target result,
      subtype result (key_result target) ->
      Step
        (Target contract [] target ReturnToCaller)
        (Done contract result).

Inductive WellTypedControl : Control -> Prop :=
| WT_Stub :
    forall contract program,
      ProgramWellTyped contract None program ->
      WellTypedControl (Stub contract program)
| WT_Handler :
    forall contract program last,
      ProgramWellTyped contract last program ->
      WellTypedControl (Handler contract program last)
| WT_TargetHandler :
    forall contract rest target,
      ProceedSelection (source_arm contract) target ->
      ProgramWellTyped
        contract
        (Some (key_result target))
        rest ->
      WellTypedControl
        (Target contract rest target ReturnToHandler)
| WT_TargetCaller :
    forall contract target,
      DirectSelection (caller_site contract) target ->
      caller_accepts contract (key_result target) ->
      WellTypedControl
        (Target contract [] target ReturnToCaller)
| WT_Done :
    forall contract result,
      caller_accepts contract result ->
      WellTypedControl (Done contract result).

Lemma handler_result_accepted_by_caller :
  forall contract result,
    subtype result (handler_result_bound contract) ->
    caller_accepts contract result.
Proof.
  intros contract result Hresult.
  eapply contract_caller_downward_closed.
  - exact Hresult.
  - exact (contract_handler_result_accepted contract).
Qed.

Theorem fixed_machine_preservation :
  forall before after,
    WellTypedControl before ->
    Step before after ->
    WellTypedControl after.
Proof.
  intros before after Htyped Hstep.
  inversion Hstep; subst; inversion Htyped; subst.
  - apply WT_Handler.
    assumption.
  - apply WT_TargetCaller; assumption.
  - apply WT_Done.
    apply handler_result_accepted_by_caller.
    assumption.
  - match goal with
    | Hprog : ProgramWellTyped _ _ (HProceed _ :: _) |- _ =>
        inversion Hprog; subst
    end.
    apply WT_TargetHandler; assumption.
  - apply WT_Done.
    apply handler_result_accepted_by_caller.
    assumption.
  - apply WT_Handler.
    eapply program_last_refinement; eassumption.
  - apply WT_Done.
    eapply contract_caller_downward_closed; eassumption.
Qed.

(** Finality is a decidable property of a selected declared arm (it is a
    declaration flag), so progress needs no classical axiom. *)
Hypothesis target_final_dec :
  forall key, {target_final key} + {~ target_final key}.

Hypothesis final_direct_progress :
  forall contract,
    target_final (entry_target_arm contract) ->
    DirectSelection
      (caller_site contract)
      (entry_target_arm contract)
    /\
    caller_accepts
      contract
      (key_result (entry_target_arm contract)).

Definition terminal (control : Control) : Prop :=
  match control with
  | Done _ _ => True
  | _ => False
  end.

Theorem fixed_machine_progress :
  forall control,
    WellTypedControl control ->
    terminal control \/
    exists next, Step control next.
Proof.
  intros control Htyped.
  inversion Htyped; subst.
  - destruct
      (target_final_dec (entry_target_arm contract))
      as [Hfinal | Hnotfinal].
    + right.
      exists
        (Target
           contract
           []
           (entry_target_arm contract)
           ReturnToCaller).
      pose proof
        (final_direct_progress contract Hfinal)
        as [Hdirect Haccepted].
      apply Step_StubFinal.
      * exact Hfinal.
      * exact Hdirect.
      * exact Haccepted.
    + right.
      exists (Handler contract program None).
      apply Step_StubEnter.
      exact Hnotfinal.
  - inversion H; subst.
    + right.
      exists (Done contract result).
      apply Step_HandlerReturn.
      assumption.
    + right.
      exists (Target contract rest target ReturnToHandler).
      apply Step_HandlerProceed.
      assumption.
    + right.
      exists (Done contract result).
      apply Step_HandlerReturnLast.
      assumption.
  - right.
    exists
      (Handler
         contract
         rest
         (Some (key_result target))).
    apply Step_TargetToHandler.
    apply subtype_reflexive.
  - right.
    exists
      (Done contract (key_result target)).
    apply Step_TargetToCaller.
    apply subtype_reflexive.
  - left.
    simpl.
    exact I.
Qed.

Theorem ordinary_contract_handler_result_accepted :
  forall site arm entry_target
         (Hinv : SourceInvocation site arm)
         (Htarget : ProceedSelection arm entry_target),
    caller_accepts
      (make_ordinary_contract
        site arm entry_target Hinv Htarget)
      (handler_result_bound
        (make_ordinary_contract
          site arm entry_target Hinv Htarget)).
Proof.
  intros.
  simpl.
  destruct Hinv as [_ _ Hresult].
  exact Hresult.
Qed.

Theorem mapped_contract_handler_result_is_rekeyed_arm :
  forall site arm transformed_site transformed_arm entry_target
         accepts
         (Hinv : SourceInvocation site arm)
         (Hrekey : RekeyShape arm transformed_arm)
         (Hentry : ProceedSelection arm entry_target)
         (Haccepted :
           accepts (key_result transformed_arm))
         (Hdownward :
           forall actual bound,
             subtype actual bound ->
             accepts bound ->
             accepts actual),
    handler_result_bound
      (make_mapped_contract
        site arm transformed_site transformed_arm entry_target
        accepts Hinv Hrekey Hentry Haccepted Hdownward)
    =
    key_result transformed_arm.
Proof.
  reflexivity.
Qed.

Theorem mapped_handler_return_preserves_caller_contract :
  forall (site arm transformed_site transformed_arm entry_target : CallKey)
         (accepts : Ty -> Prop)
         (Hinv : SourceInvocation site arm)
         (Hrekey : RekeyShape arm transformed_arm)
         (Hentry : ProceedSelection arm entry_target)
         (Haccepted :
           accepts (key_result transformed_arm))
         (Hdownward :
           forall actual bound,
             subtype actual bound ->
             accepts bound ->
             accepts actual)
         result,
    subtype result (key_result transformed_arm) ->
    accepts result.
Proof.
  intros site arm transformed_site transformed_arm entry_target accepts
    Hinv Hrekey Hentry Haccepted Hdownward result Hresult.
  eapply Hdownward.
  - exact Hresult.
  - exact Haccepted.
Qed.

(**
  Scope notes:

  * SourceInvocation is the TI-P1 construction result. This file does not
    axiomatize which arm is selected; production/shared-dispatch correspondence
    must supply the actual least-arm evidence.
  * RekeyShape plus caller_accepts is the TI-P2 surface correspondence
    boundary. The mapped Arm result must be accepted by a downward-closed
    transformed caller contract; that contract may be a concrete union/join
    type or a finite alternative relation. It must not be obtained by assuming
    F(Site.Result).
  * ProceedSelection is the TI-P3 target-reselection premise.
  * fixed_machine_preservation and fixed_machine_progress are local P4/P5
    results for this calculus only. They are not production Telos proofs.
  * entry_target_arm is the ordinary target selection used to classify exact
    target finality at stub entry. It may be more specific than source_arm.
    Proceed remains a separate fresh-selection rule.
  * final_direct_progress requires both structural direct-selection evidence
    and caller acceptance of the entry target result. It does not manufacture
    a new target selection.
  * escaped/live Proceed is intentionally absent.
*)

End FixedSurfaceMachine.

End TypedInterceptionMachine.
