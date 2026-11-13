(* UNCHECKED OPERATIONAL OUTLINE. No command has checked this file.
   This extends BehaviorWorldSeed with syntax, certificate-indexed typing,
   operand evaluation, captured sends, and mixed-world machine steps.
   It contains NO completed preservation/progress theorem.
   See MACHINE-OBLIGATIONS.md before attempting to finish the development.
*)
From Coq Require Import List Bool Arith.
Require Import BehaviorWorldSeed SemanticProjection.
Import ListNotations.

Module MixedWorldOutline.

(* Runtime values carry their exact nominal type identity. Payloads are
   intentionally opaque to dispatch; this finite theorem fragment reasons about
   exact type tags and result bounds, not representation-specific value data. *)
Record Value := {
  value_type : TypeId;
  value_payload : nat
}.

Definition Environment := list Value.
Definition TypeEnvironment := list TypeId.

Definition ValueTyped
    (g : FiniteTypes) (value : Value) (bound : TypeId) : Prop :=
  runtime_typeb g (value_type value) = true /\
  subtypeb g (value_type value) bound = true.

Inductive Operand :=
| Literal : Value -> Operand
| Local : nat -> Operand.

Definition eval_operand (env : Environment) (op : Operand) : option Value :=
  match op with Literal v => Some v | Local index => nth_error env index end.

Fixpoint eval_operands (env : Environment) (ops : list Operand)
  : option (list Value) :=
  match ops with
  | [] => Some []
  | op :: tail =>
      match eval_operand env op, eval_operands env tail with
      | Some v, Some values => Some (v :: values)
      | _, _ => None
      end
  end.

(* A-normal form: effectful argument expressions are evaluated by preceding
   Lets. Thus sends capture after their pure operand reads. A source-to-ANF
   simulation is required before claiming source evaluation-order correctness. *)
Inductive Expr :=
| Return : Operand -> Expr
| Let : Expr -> Expr -> Expr
| Send : CallCert -> Operand -> list Operand -> Expr.

Inductive OperandTyped
    (g : FiniteTypes) (gamma : TypeEnvironment)
    : Operand -> TypeId -> Prop :=
| OT_Literal : forall v bound,
    ValueTyped g v bound ->
    OperandTyped g gamma (Literal v) bound
| OT_Local : forall index source bound,
    nth_error gamma index = Some source ->
    subtypeb g source bound = true ->
    OperandTyped g gamma (Local index) bound.

Inductive ExprTyped
    (g : FiniteTypes) (deps : list Dependency)
    : TypeEnvironment -> Expr -> TypeId -> Prop :=
| ET_Return : forall gamma op result,
    OperandTyped g gamma op result ->
    ExprTyped g deps gamma (Return op) result
| ET_Let : forall gamma first next middle result,
    ExprTyped g deps gamma first middle ->
    ExprTyped g deps (middle :: gamma) next result ->
    ExprTyped g deps gamma (Let first next) result
| ET_Send : forall gamma cert receiver arguments,
    In (CallDependency cert) deps ->
    OperandTyped g gamma receiver (cert_receiver_bound cert) ->
    Forall2 (OperandTyped g gamma)
      arguments (cert_argument_bounds cert) ->
    ExprTyped g deps gamma (Send cert receiver arguments)
      (cert_result_bound cert).

Record Body := {
  code_identity : nat;
  body_identity : nat;
  body_digest : nat;
  body_inline_digest : option nat;
  receiver_bound : TypeId;
  argument_bounds : list TypeId;
  return_bound : TypeId;
  body_dependencies : list Dependency;
  body_expression : Expr
}.

Definition BodyTyped (g : FiniteTypes) (body : Body) : Prop :=
  ExprTyped g (body_dependencies body)
    (receiver_bound body :: argument_bounds body)
    (body_expression body) (return_bound body).

Definition registration_of (body : Body) : CodeRegistration :=
  {| registered_code_id := code_identity body;
     registered_body_id := body_identity body;
     registered_dependencies := body_dependencies body |}.

Definition find_body (bodies : list Body) (identity : nat) : option Body :=
  find (fun body => Nat.eqb (body_identity body) identity) bodies.

Record Lease := {
  lease_world : DispatchWorld;
  lease_owner : nat;
  lease_certificate : CallCert;
  lease_exact_call : ExactCall;
  lease_key : nat;
  lease_receiver : Value;
  lease_arguments : list Value
}.

Inductive Continuation :=
| ResumeLet : nat -> Environment -> Expr -> Continuation
| ReturnBound : TypeId -> Continuation.

Inductive Control :=
| Evaluate : nat -> Environment -> Expr -> Control
| Returned : Value -> Control
| Captured : Lease -> Control.

Record Configuration := {
  runtime : RuntimeState;
  bodies : list Body;
  control : Control;
  continuation : list Continuation
}.

Definition with_control (c : Configuration) (next : Control)
    (stack : list Continuation) : Configuration :=
  {| runtime := runtime c; bodies := bodies c;
     control := next; continuation := stack |}.

Definition EnvironmentTyped
    (g : FiniteTypes) (env : Environment) (gamma : TypeEnvironment) : Prop :=
  Forall2 (ValueTyped g) env gamma.

Definition RegistryCodeAgreement (c : Configuration) : Prop :=
  let g := world_types (state_world (runtime c)) in
  Forall (BodyTyped g) (bodies c) /\
  NoDup (map body_identity (bodies c)) /\
  NoDup (map code_identity (bodies c)) /\
  (forall body, In body (bodies c) ->
    In (registration_of body) (state_loaded_code (runtime c))).

Definition CurrentWorldInvariant (c : Configuration) : Prop :=
  RegistrySatisfied (state_world (runtime c)) (state_loaded_code (runtime c)).

Definition exact_call_of
    (cert : CallCert) (receiver : Value) (arguments : list Value) : ExactCall :=
  {| call_receiver := value_type receiver;
     call_selector := cert_selector cert;
     call_arguments := map value_type arguments;
     call_generic := cert_generic cert |}.


Definition LeaseCertified (lease : Lease) : Prop :=
  lease_exact_call lease =
    exact_call_of
      (lease_certificate lease)
      (lease_receiver lease)
      (lease_arguments lease) /\
  lease_key lease = encode_exact_call (lease_exact_call lease) /\
  In (lease_key lease) (cert_finite_domain (lease_certificate lease)) /\
  CallSatisfied (lease_world lease) (lease_certificate lease).

Section Machine.

(* Explicit unfinished bridges, not axioms asserted as proven:
   check_body and code_world_linkb must be implemented and proved sound.
   Exact-call key construction is no longer abstract: S_Capture constructs an
   ExactCall from runtime value tags plus the certificate selector/generic and
   uses SemanticProjection.encode_exact_call directly. *)
Variable check_body : FiniteTypes -> Body -> bool.
Variable code_world_linkb : DispatchWorld -> list Body -> bool.

Definition BodyCheckerSound : Prop :=
  forall g body,
    finite_types_validb g = true ->
    check_body g body = true ->
    BodyTyped g body.

Definition EncodingDomainComplete : Prop :=
  forall world cert receiver arguments,
    finite_types_validb (world_types world) = true ->
    ValueTyped (world_types world) receiver (cert_receiver_bound cert) ->
    Forall2
      (ValueTyped (world_types world))
      arguments (cert_argument_bounds cert) ->
    In
      (encode_exact_call (exact_call_of cert receiver arguments))
      (cert_finite_domain cert).

Definition EncodingDomainSound : Prop :=
  forall world cert receiver arguments,
    finite_types_validb (world_types world) = true ->
    In
      (encode_exact_call (exact_call_of cert receiver arguments))
      (cert_finite_domain cert) ->
    ValueTyped (world_types world) receiver (cert_receiver_bound cert) /\
    Forall2
      (ValueTyped (world_types world))
      arguments (cert_argument_bounds cert).

(* These domain obligations are intended to be discharged by the proved
   projection from generate_call_domain/project_call_cert, not by trusting
   producer-supplied finite keys. *)

Definition publish_with_code (c : Configuration) (candidate : DispatchWorld)
    (new_bodies : list Body) : option Configuration :=
  let all_bodies := new_bodies ++ bodies c in
  let registry := map registration_of new_bodies ++ state_loaded_code (runtime c) in
  if finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     forallb (check_body (world_types candidate)) new_bodies &&
     code_world_linkb candidate all_bodies &&
     registry_okb candidate registry
  then Some
    {| runtime :=
         {| state_epoch := S (state_epoch (runtime c));
            state_world := candidate;
            state_loaded_code := registry;
            state_frozen_methods := state_frozen_methods (runtime c) |};
       bodies := all_bodies;
       control := control c;
       continuation := continuation c |}
  else None.

(* code_world_linkb must also reject reused code/body IDs with different
   content. This outline keeps all old code; no reclamation rule is present. *)

(* Program execution and publication are deliberately separate relations.
   Progress/no-stuck quantifies only over ProgramStep: an unrelated publication
   must not count as progress for a computation that cannot dispatch. Combined
   Step remains the interleaving relation used by preservation and mixed-world
   safety. *)
Inductive ProgramStep : Configuration -> Configuration -> Prop :=
| S_Return : forall c owner env op value,
    control c = Evaluate owner env (Return op) ->
    eval_operand env op = Some value ->
    ProgramStep c (with_control c (Returned value) (continuation c))
| S_Let : forall c owner env first next,
    control c = Evaluate owner env (Let first next) ->
    ProgramStep c (with_control c (Evaluate owner env first)
      (ResumeLet owner env next :: continuation c))
| S_ResumeLet : forall c value owner env next tail,
    control c = Returned value ->
    continuation c = ResumeLet owner env next :: tail ->
    ProgramStep c (with_control c (Evaluate owner (value :: env) next) tail)
| S_Capture : forall c owner env cert receiver arguments rv av,
    control c = Evaluate owner env (Send cert receiver arguments) ->
    eval_operand env receiver = Some rv ->
    eval_operands env arguments = Some av ->
    let exact := exact_call_of cert rv av in
    ProgramStep c (with_control c (Captured
      {| lease_world := state_world (runtime c);
         lease_owner := owner;
         lease_certificate := cert;
         lease_exact_call := exact;
         lease_key := encode_exact_call exact;
         lease_receiver := rv;
         lease_arguments := av |}) (continuation c))
| S_Invoke : forall c lease target body,
    control c = Captured lease ->
    resolve (lease_world lease) (lease_key lease) = Some target ->
    find_body (bodies c) (binding_body_id target) = Some body ->
    ProgramStep c (with_control c
      (Evaluate (code_identity body) (lease_receiver lease :: lease_arguments lease)
        (body_expression body))
      (ReturnBound (cert_result_bound (lease_certificate lease)) :: continuation c))
| S_ReturnToCaller : forall c value bound tail,
    control c = Returned value ->
    continuation c = ReturnBound bound :: tail ->
    ProgramStep c (with_control c (Returned value) tail).

Inductive PublicationStep : Configuration -> Configuration -> Prop :=
| S_Publish : forall c candidate new_bodies next,
    publish_with_code c candidate new_bodies = Some next ->
    PublicationStep c next.

Inductive Step : Configuration -> Configuration -> Prop :=
| Step_Program : forall c next, ProgramStep c next -> Step c next
| Step_Publication : forall c next, PublicationStep c next -> Step c next.

(* S_ReturnToCaller deliberately has no result-subtype premise.
   Preservation must derive value_type(value) <: bound from checked body typing
   and linkage;
   assuming it in the program-step rule would hide the result-safety obligation. *)

Inductive Steps : Configuration -> Configuration -> Prop :=
| Steps_refl : forall c, Steps c c
| Steps_next : forall c middle final,
    Step c middle -> Steps middle final -> Steps c final.

Definition Terminal (c : Configuration) : Prop :=
  exists value, control c = Returned value /\ continuation c = [].

(* Named target propositions. No proof is supplied and no proposition is
   declared as an axiom. TypedConfiguration is an explicit unfinished typing
   relation, not permission to instantiate it with False or invariant=True. *)
Definition PreservationObligation
    (TypedConfiguration : Configuration -> TypeId -> Prop) : Prop :=
  forall c next result,
    TypedConfiguration c result -> Step c next ->
    TypedConfiguration next result.

Definition ProgramProgressObligation
    (TypedConfiguration : Configuration -> TypeId -> Prop) : Prop :=
  forall c result, TypedConfiguration c result ->
    Terminal c \/ exists next, ProgramStep c next.

Definition MixedWorldSafetyObligation
    (TypedConfiguration : Configuration -> TypeId -> Prop) : Prop :=
  forall initial final bound value,
    TypedConfiguration initial bound ->
    Steps initial final ->
    control final = Returned value ->
    continuation final = [] ->
    subtypeb
      (world_types (state_world (runtime final)))
      (value_type value) bound = true.

End Machine.
End MixedWorldOutline.
