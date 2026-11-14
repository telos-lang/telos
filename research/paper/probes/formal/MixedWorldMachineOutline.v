(* UNCHECKED OPERATIONAL DEVELOPMENT. No command has checked the current file.
   This extends BehaviorWorldSeed with syntax, certificate-indexed typing,
   operand evaluation, captured sends, and mixed-world machine steps.
   Several local checker/preservation proofs are now authored, but the current
   source has not been run through Coq and end-to-end preservation/progress
   remain open.  See MACHINE-OBLIGATIONS.md for the current boundary.
*)
From Coq Require Import List Bool Arith.
Require Import FiniteDispatchCore ExactCallEncoding BehaviorWorldSeed SemanticProjection.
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

Definition exact_call_eqb (left right : ExactCall) : bool :=
  Nat.eqb (call_receiver left) (call_receiver right) &&
  (Nat.eqb (call_selector left) (call_selector right) &&
   (nat_list_eqb (call_arguments left) (call_arguments right) &&
    Nat.eqb (call_generic left) (call_generic right))).

Lemma exact_call_eqb_refl (call : ExactCall) :
  exact_call_eqb call call = true.
Proof.
  destruct call as [receiver selector arguments generic].
  unfold exact_call_eqb. simpl.
  repeat rewrite Nat.eqb_refl.
  rewrite nat_list_eqb_refl.
  reflexivity.
Qed.

Lemma exact_call_eqb_exact (left right : ExactCall) :
  exact_call_eqb left right = true <-> left = right.
Proof.
  destruct left as [lr ls la lg].
  destruct right as [rr rs ra rg].
  unfold exact_call_eqb. simpl.
  split.
  - intro Hcheck.
    apply andb_true_iff in Hcheck as [Hreceiver Hrest].
    apply andb_true_iff in Hrest as [Hselector Hrest].
    apply andb_true_iff in Hrest as [Harguments Hgeneric].
    apply Nat.eqb_eq in Hreceiver.
    apply Nat.eqb_eq in Hselector.
    apply nat_list_eqb_exact in Harguments.
    apply Nat.eqb_eq in Hgeneric.
    subst. reflexivity.
  - intro Heq. inversion Heq; subst.
    repeat rewrite Nat.eqb_refl.
    rewrite nat_list_eqb_refl.
    reflexivity.
Qed.

Fixpoint exact_call_list_eqb
    (left right : list ExactCall) : bool :=
  match left, right with
  | [], [] => true
  | l :: left_tail, r :: right_tail =>
      exact_call_eqb l r &&
      exact_call_list_eqb left_tail right_tail
  | _, _ => false
  end.

Lemma exact_call_list_eqb_refl (calls : list ExactCall) :
  exact_call_list_eqb calls calls = true.
Proof.
  induction calls as [|head tail IH]; simpl.
  - reflexivity.
  - rewrite exact_call_eqb_refl, IH. reflexivity.
Qed.

Lemma exact_call_list_eqb_exact
    (left right : list ExactCall) :
  exact_call_list_eqb left right = true <-> left = right.
Proof.
  revert right.
  induction left as [|left_head left_tail IH];
    intros right; destruct right as [|right_head right_tail]; simpl.
  - split; auto.
  - split; intro H; discriminate.
  - split; intro H; discriminate.
  - rewrite andb_true_iff.
    split.
    + intros [Hhead Htail].
      apply exact_call_eqb_exact in Hhead.
      apply IH in Htail.
      subst. reflexivity.
    + intro Heq. inversion Heq; subst.
      split.
      * apply exact_call_eqb_refl.
      * apply exact_call_list_eqb_refl.
Qed.

(* A seed CallCert is executable metadata, not an authority for its own finite
   domain.  The structural exact-call domain must equal the semantic generator,
   and the encoded domain must be exactly its runtime lookup projection. *)
Definition CallCertDomainExact
    (g : FiniteTypes) (cert : CallCert) : Prop :=
  cert_exact_domain cert =
    generate_call_domain
      g
      (cert_receiver_bound cert)
      (cert_selector cert)
      (cert_argument_bounds cert)
      (cert_generic cert) /\
  cert_finite_domain cert =
    map encode_exact_call (cert_exact_domain cert).

Definition DependencyDomainExact
    (g : FiniteTypes) (dependency : Dependency) : Prop :=
  match dependency with
  | CallDependency cert => CallCertDomainExact g cert
  | DirectDependency _ => True
  end.

Definition DependenciesDomainsExact
    (g : FiniteTypes) (dependencies : list Dependency) : Prop :=
  Forall (DependencyDomainExact g) dependencies.

Definition call_cert_domain_exactb
    (g : FiniteTypes) (cert : CallCert) : bool :=
  exact_call_list_eqb
    (cert_exact_domain cert)
    (generate_call_domain
      g
      (cert_receiver_bound cert)
      (cert_selector cert)
      (cert_argument_bounds cert)
      (cert_generic cert)) &&
  nat_list_eqb
    (cert_finite_domain cert)
    (map encode_exact_call (cert_exact_domain cert)).

Definition dependency_domain_exactb
    (g : FiniteTypes) (dependency : Dependency) : bool :=
  match dependency with
  | CallDependency cert => call_cert_domain_exactb g cert
  | DirectDependency _ => true
  end.

Definition dependencies_domains_exactb
    (g : FiniteTypes) (dependencies : list Dependency) : bool :=
  forallb (dependency_domain_exactb g) dependencies.

Lemma call_cert_domain_exactb_sound
    (g : FiniteTypes) (cert : CallCert) :
  call_cert_domain_exactb g cert = true ->
  CallCertDomainExact g cert.
Proof.
  unfold call_cert_domain_exactb, CallCertDomainExact.
  intro Hcheck.
  apply andb_true_iff in Hcheck as [Hexact Hencoded].
  split.
  - apply exact_call_list_eqb_exact. exact Hexact.
  - apply nat_list_eqb_exact. exact Hencoded.
Qed.

Lemma dependency_domain_exactb_sound
    (g : FiniteTypes) (dependency : Dependency) :
  dependency_domain_exactb g dependency = true ->
  DependencyDomainExact g dependency.
Proof.
  destruct dependency as [cert | direct]; simpl.
  - apply call_cert_domain_exactb_sound.
  - intros _. exact I.
Qed.

Lemma dependencies_domains_exactb_sound
    (g : FiniteTypes) (dependencies : list Dependency) :
  dependencies_domains_exactb g dependencies = true ->
  DependenciesDomainsExact g dependencies.
Proof.
  unfold dependencies_domains_exactb, DependenciesDomainsExact.
  intro Hcheck.
  apply Forall_forall.
  intros dependency Hin.
  apply dependency_domain_exactb_sound.
  rewrite forallb_forall in Hcheck.
  apply Hcheck. exact Hin.
Qed.

Lemma dependencies_domains_exact_call
    (g : FiniteTypes) (dependencies : list Dependency) (cert : CallCert) :
  DependenciesDomainsExact g dependencies ->
  In (CallDependency cert) dependencies ->
  CallCertDomainExact g cert.
Proof.
  intros Hdomains Hin.
  induction Hdomains as [|dependency tail Hhead Htail IH].
  - contradiction.
  - simpl in Hin.
    destruct Hin as [Heq | Hin].
    + inversion Heq; subst dependency. simpl in Hhead. exact Hhead.
    + apply IH. exact Hin.
Qed.

Definition BodyTyped (g : FiniteTypes) (body : Body) : Prop :=
  DependenciesDomainsExact g (body_dependencies body) /\
  exists actual_result,
    ExprTyped g (body_dependencies body)
      (receiver_bound body :: argument_bounds body)
      (body_expression body) actual_result /\
    subtypeb g actual_result (return_bound body) = true.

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

Lemma forall2_nth_error {A B : Type} (relation : A -> B -> Prop)
    (left : list A) (right : list B) (index : nat) (x : A) (y : B) :
  Forall2 relation left right ->
  nth_error left index = Some x ->
  nth_error right index = Some y ->
  relation x y.
Proof.
  intro Hrelated.
  revert index x y.
  induction Hrelated as [|head_left head_right tail_left tail_right
                          Hhead Htail IH];
    intros index x y Hleft Hright.
  - destruct index; discriminate.
  - destruct index as [|index].
    + simpl in Hleft, Hright.
      inversion Hleft; inversion Hright; subst.
      exact Hhead.
    + simpl in Hleft, Hright.
      eapply IH; eassumption.
Qed.

Lemma forall2_nth_error_right_exists {A B : Type}
    (relation : A -> B -> Prop)
    (left : list A) (right : list B)
    (index : nat) (y : B) :
  Forall2 relation left right ->
  nth_error right index = Some y ->
  exists x,
    nth_error left index = Some x /\
    relation x y.
Proof.
  intro Hrelated.
  revert index y.
  induction Hrelated as
    [|left_head right_head left_tail right_tail
      Hhead Htail IH];
    intros index y Hright.
  - destruct index; discriminate.
  - destruct index as [|index].
    + simpl in Hright.
      inversion Hright; subst y.
      exists left_head.
      split; [reflexivity | exact Hhead].
    + simpl in Hright.
      eapply IH. exact Hright.
Qed.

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
  In
    (lease_exact_call lease)
    (cert_exact_domain (lease_certificate lease)) /\
  In (lease_key lease) (cert_finite_domain (lease_certificate lease)) /\
  CallSatisfied (lease_world lease) (lease_certificate lease).

Section Machine.

(* Executable body checking for the bounded ANF language. The checker infers
   one principal static type for each expression shape, verifies send
   dependencies and operand admission, then requires the inferred body result
   to be below the declared return bound. *)

Definition call_cert_eqb (left right : CallCert) : bool :=
  Nat.eqb (cert_id left) (cert_id right) &&
  (Nat.eqb (cert_receiver_bound left) (cert_receiver_bound right) &&
   (Nat.eqb (cert_selector left) (cert_selector right) &&
    (nat_list_eqb (cert_argument_bounds left) (cert_argument_bounds right) &&
     (Nat.eqb (cert_generic left) (cert_generic right) &&
      (exact_call_list_eqb
         (cert_exact_domain left) (cert_exact_domain right) &&
       (nat_list_eqb (cert_finite_domain left) (cert_finite_domain right) &&
        Nat.eqb (cert_result_bound left) (cert_result_bound right))))))).


Lemma call_cert_eqb_refl (cert : CallCert) :
  call_cert_eqb cert cert = true.
Proof.
  destruct cert as
    [id receiver selector arguments generic exact_domain encoded_domain result].
  unfold call_cert_eqb. simpl.
  repeat rewrite Nat.eqb_refl.
  rewrite nat_list_eqb_refl, exact_call_list_eqb_refl,
    nat_list_eqb_refl.
  reflexivity.
Qed.

Lemma finite_types_eqb_refl_local (g : FiniteTypes) :
  finite_types_eqb g g = true.
Proof.
  destruct g as [types runtime pairs].
  unfold finite_types_eqb. simpl.
  rewrite nat_list_eqb_refl, nat_list_eqb_refl,
    nat_pair_list_eqb_refl.
  reflexivity.
Qed.

Lemma finite_types_eqb_sound_local (left right : FiniteTypes) :
  finite_types_eqb left right = true ->
  left = right.
Proof.
  destruct left as [left_types left_runtime left_pairs].
  destruct right as [right_types right_runtime right_pairs].
  unfold finite_types_eqb. simpl.
  intro Hcheck.
  apply andb_true_iff in Hcheck as [Htypes Hrest].
  apply andb_true_iff in Hrest as [Hruntime Hpairs].
  apply nat_list_eqb_exact in Htypes.
  apply nat_list_eqb_exact in Hruntime.
  apply nat_pair_list_eqb_exact in Hpairs.
  subst. reflexivity.
Qed.

Lemma call_cert_eqb_exact_lemma (left right : CallCert) :
  call_cert_eqb left right = true <-> left = right.
Proof.
  destruct left as
    [lid lreceiver lselector larguments lgeneric lexact lencoded lresult].
  destruct right as
    [rid rreceiver rselector rarguments rgeneric rexact rencoded rresult].
  unfold call_cert_eqb. simpl.
  split.
  - intro H.
    apply andb_true_iff in H as [Hid H].
    apply andb_true_iff in H as [Hreceiver H].
    apply andb_true_iff in H as [Hselector H].
    apply andb_true_iff in H as [Harguments H].
    apply andb_true_iff in H as [Hgeneric H].
    apply andb_true_iff in H as [Hexact H].
    apply andb_true_iff in H as [Hencoded Hresult].
    apply Nat.eqb_eq in Hid.
    apply Nat.eqb_eq in Hreceiver.
    apply Nat.eqb_eq in Hselector.
    apply nat_list_eqb_exact in Harguments.
    apply Nat.eqb_eq in Hgeneric.
    apply exact_call_list_eqb_exact in Hexact.
    apply nat_list_eqb_exact in Hencoded.
    apply Nat.eqb_eq in Hresult.
    subst. reflexivity.
  - intro H. inversion H; subst.
    exact (call_cert_eqb_refl
      (Build_CallCert rid rreceiver rselector rarguments rgeneric
         rexact rencoded rresult)).
Qed.

Definition call_dependency_inb
    (cert : CallCert) (deps : list Dependency) : bool :=
  existsb
    (fun dep =>
       match dep with
       | CallDependency candidate => call_cert_eqb candidate cert
       | DirectDependency _ => false
       end)
    deps.


Lemma call_dependency_inb_sound
    (cert : CallCert) (deps : list Dependency) :
  call_dependency_inb cert deps = true ->
  In (CallDependency cert) deps.
Proof.
  unfold call_dependency_inb.
  rewrite existsb_exists.
  intros [dep [Hin Hmatch]].
  destruct dep as [candidate | direct].
  - simpl in Hmatch.
    apply call_cert_eqb_exact_lemma in Hmatch.
    subst candidate. exact Hin.
  - discriminate.
Qed.

Definition infer_operand_typeb
    (g : FiniteTypes) (gamma : TypeEnvironment) (op : Operand)
    : option TypeId :=
  match op with
  | Literal value =>
      if runtime_typeb g (value_type value) &&
         subtypeb g (value_type value) (value_type value)
      then Some (value_type value)
      else None
  | Local index =>
      match nth_error gamma index with
      | Some source =>
          if subtypeb g source source then Some source else None
      | None => None
      end
  end.

Definition operand_acceptsb
    (g : FiniteTypes) (gamma : TypeEnvironment)
    (op : Operand) (bound : TypeId) : bool :=
  match infer_operand_typeb g gamma op with
  | Some actual => subtypeb g actual bound
  | None => false
  end.

Fixpoint operands_acceptb
    (g : FiniteTypes) (gamma : TypeEnvironment)
    (ops : list Operand) (bounds : list TypeId) : bool :=
  match ops, bounds with
  | [], [] => true
  | op :: op_tail, bound :: bound_tail =>
      operand_acceptsb g gamma op bound &&
      operands_acceptb g gamma op_tail bound_tail
  | _, _ => false
  end.


Lemma infer_operand_typeb_sound
    (g : FiniteTypes) (gamma : TypeEnvironment)
    (op : Operand) (result : TypeId) :
  infer_operand_typeb g gamma op = Some result ->
  OperandTyped g gamma op result.
Proof.
  destruct op as [value | index].
  - simpl.
    destruct
      (runtime_typeb g (value_type value) &&
       subtypeb g (value_type value) (value_type value))
      eqn:Hcheck; try discriminate.
    intro H. inversion H; subst result.
    apply andb_true_iff in Hcheck as [Hruntime Hself].
    apply OT_Literal. split; assumption.
  - simpl.
    destruct (nth_error gamma index) as [source |] eqn:Hsource;
      try discriminate.
    destruct (subtypeb g source source) eqn:Hself; try discriminate.
    intro H. inversion H; subst result.
    eapply OT_Local; eauto.
Qed.

Lemma operand_acceptsb_sound
    (g : FiniteTypes) (gamma : TypeEnvironment)
    (op : Operand) (bound : TypeId) :
  operand_acceptsb g gamma op bound = true ->
  OperandTyped g gamma op bound.
Proof.
  destruct op as [value | index].
  - unfold operand_acceptsb, infer_operand_typeb.
    destruct
      (runtime_typeb g (value_type value) &&
       subtypeb g (value_type value) (value_type value))
      eqn:Hcheck; try discriminate.
    simpl. intro Hbound.
    apply andb_true_iff in Hcheck as [Hruntime _].
    apply OT_Literal. split; assumption.
  - unfold operand_acceptsb, infer_operand_typeb.
    destruct (nth_error gamma index) as [source |] eqn:Hsource;
      try discriminate.
    destruct (subtypeb g source source) eqn:Hself; try discriminate.
    simpl. intro Hbound.
    eapply OT_Local; eauto.
Qed.

Lemma operands_acceptb_sound
    (g : FiniteTypes) (gamma : TypeEnvironment)
    (ops : list Operand) (bounds : list TypeId) :
  operands_acceptb g gamma ops bounds = true ->
  Forall2 (OperandTyped g gamma) ops bounds.
Proof.
  revert bounds.
  induction ops as [|op ops IH]; intros bounds;
    destruct bounds as [|bound bounds]; simpl; try discriminate.
  - intros _. constructor.
  - intro H.
    apply andb_true_iff in H as [Hop Htail].
    constructor.
    + apply operand_acceptsb_sound. exact Hop.
    + apply IH. exact Htail.
Qed.

Fixpoint infer_expr_typeb
    (g : FiniteTypes) (deps : list Dependency)
    (gamma : TypeEnvironment) (expr : Expr) : option TypeId :=
  match expr with
  | Return op => infer_operand_typeb g gamma op
  | Let first next =>
      match infer_expr_typeb g deps gamma first with
      | Some middle =>
          infer_expr_typeb g deps (middle :: gamma) next
      | None => None
      end
  | Send cert receiver arguments =>
      if call_dependency_inb cert deps &&
         (operand_acceptsb g gamma receiver (cert_receiver_bound cert) &&
          operands_acceptb g gamma arguments (cert_argument_bounds cert))
      then Some (cert_result_bound cert)
      else None
  end.

Definition body_bounds_knownb (g : FiniteTypes) (body : Body) : bool :=
  type_knownb g (receiver_bound body) &&
  forallb (type_knownb g) (argument_bounds body) &&
  type_knownb g (return_bound body).

Definition check_body (g : FiniteTypes) (body : Body) : bool :=
  body_bounds_knownb g body &&
  dependencies_domains_exactb g (body_dependencies body) &&
  match infer_expr_typeb
          g
          (body_dependencies body)
          (receiver_bound body :: argument_bounds body)
          (body_expression body) with
  | Some actual_result => subtypeb g actual_result (return_bound body)
  | None => false
  end.

Fixpoint nat_ids_uniqueb (ids : list nat) : bool :=
  match ids with
  | [] => true
  | id :: tail =>
      negb (existsb (Nat.eqb id) tail) &&
      nat_ids_uniqueb tail
  end.

Definition body_ids_uniqueb (bodies : list Body) : bool :=
  nat_ids_uniqueb (map body_identity bodies).

Definition code_ids_uniqueb (bodies : list Body) : bool :=
  nat_ids_uniqueb (map code_identity bodies).

Lemma nat_ids_uniqueb_sound (ids : list nat) :
  nat_ids_uniqueb ids = true ->
  NoDup ids.
Proof.
  induction ids as [|head tail IH]; simpl.
  - intros _. constructor.
  - intro Hcheck.
    apply andb_true_iff in Hcheck as [Habsent Htail].
    constructor.
    + intro Hin.
      assert (Hexists : existsb (Nat.eqb head) tail = true).
      {
        apply existsb_exists.
        exists head. split.
        - exact Hin.
        - apply Nat.eqb_refl.
      }
      rewrite Hexists in Habsent. discriminate.
    + apply IH. exact Htail.
Qed.

Lemma body_ids_uniqueb_sound (bodies : list Body) :
  body_ids_uniqueb bodies = true ->
  NoDup (map body_identity bodies).
Proof.
  unfold body_ids_uniqueb.
  apply nat_ids_uniqueb_sound.
Qed.

Lemma code_ids_uniqueb_sound (bodies : list Body) :
  code_ids_uniqueb bodies = true ->
  NoDup (map code_identity bodies).
Proof.
  unfold code_ids_uniqueb.
  apply nat_ids_uniqueb_sound.
Qed.

Definition binding_same_executableb
    (left right : Binding) : bool :=
  Nat.eqb (binding_body_id left) (binding_body_id right) &&
  Nat.eqb (binding_body_digest left) (binding_body_digest right) &&
  option_nat_eqb (binding_inline_digest left) (binding_inline_digest right) &&
  nat_list_eqb
    (binding_argument_bounds left)
    (binding_argument_bounds right) &&
  Nat.eqb (binding_result left) (binding_result right).

Definition binding_identity_consistentb
    (left right : Binding) : bool :=
  if Nat.eqb (binding_id left) (binding_id right)
  then binding_same_executableb left right
  else true.

Definition binding_ids_consistentb
    (routes : list (nat * Binding)) : bool :=
  forallb
    (fun left =>
       forallb
         (fun right =>
            binding_identity_consistentb (snd left) (snd right))
         routes)
    routes.

Definition body_matches_bindingb
    (g : FiniteTypes) (body : Body) (binding : Binding) : bool :=
  Nat.eqb (body_identity body) (binding_body_id binding) &&
  Nat.eqb (body_digest body) (binding_body_digest binding) &&
  option_nat_eqb (body_inline_digest body) (binding_inline_digest binding) &&
  subtypeb g (binding_receiver_bound binding) (receiver_bound body) &&
  vector_subtypeb g
    (binding_argument_bounds binding)
    (argument_bounds body) &&
  subtypeb g (return_bound body) (binding_result binding).

Definition binding_link_okb
    (g : FiniteTypes) (bodies : list Body) (binding : Binding) : bool :=
  match find_body bodies (binding_body_id binding) with
  | Some body => body_matches_bindingb g body binding
  | None => false
  end.

Definition code_world_linkb
    (world : DispatchWorld) (bodies : list Body) : bool :=
  let g := world_types world in
  body_ids_uniqueb bodies &&
  code_ids_uniqueb bodies &&
  forallb (check_body g) bodies &&
  binding_ids_consistentb (world_routes world) &&
  forallb
    (fun row => binding_link_okb g bodies (snd row))
    (world_routes world).

Definition BindingLinked
    (g : FiniteTypes) (bodies : list Body) (binding : Binding) : Prop :=
  exists body,
    In body bodies /\
    body_identity body = binding_body_id binding /\
    body_digest body = binding_body_digest binding /\
    body_inline_digest body = binding_inline_digest binding /\
    subtypeb g (binding_receiver_bound binding) (receiver_bound body) = true /\
    vector_subtypeb g
      (binding_argument_bounds binding)
      (argument_bounds body) = true /\
    subtypeb g (return_bound body) (binding_result binding) = true /\
    BodyTyped g body.

Definition BindingIdentityConsistent
    (routes : list (nat * Binding)) : Prop :=
  forall left_key left right_key right,
    In (left_key, left) routes ->
    In (right_key, right) routes ->
    binding_id left = binding_id right ->
    binding_body_id left = binding_body_id right /\
    binding_body_digest left = binding_body_digest right /\
    binding_inline_digest left = binding_inline_digest right /\
    binding_argument_bounds left = binding_argument_bounds right /\
    binding_result left = binding_result right.

Definition WorldLinked
    (world : DispatchWorld) (bodies : list Body) : Prop :=
  NoDup (map body_identity bodies) /\
  NoDup (map code_identity bodies) /\
  Forall (BodyTyped (world_types world)) bodies /\
  BindingIdentityConsistent (world_routes world) /\
  (forall key binding,
     In (key, binding) (world_routes world) ->
     BindingLinked (world_types world) bodies binding).

Lemma find_body_sound
    (all_bodies : list Body) (identity : nat) (body : Body) :
  find_body all_bodies identity = Some body ->
  In body all_bodies /\ body_identity body = identity.
Proof.
  unfold find_body.
  induction all_bodies as [|head tail IH]; simpl.
  - discriminate.
  - destruct (Nat.eqb (body_identity head) identity)
      eqn:Hidentity.
    + intro Hfind. inversion Hfind; subst body.
      split.
      * left. reflexivity.
      * apply Nat.eqb_eq. exact Hidentity.
    + intro Hfind.
      destruct (IH Hfind) as [Hin Hid].
      split.
      * right. exact Hin.
      * exact Hid.
Qed.

Lemma find_body_exists_for_identity
    (all_bodies : list Body) (identity : nat) :
  (exists witness,
     In witness all_bodies /\
     body_identity witness = identity) ->
  exists body,
    find_body all_bodies identity = Some body.
Proof.
  unfold find_body.
  induction all_bodies as [|head tail IH].
  - intros [witness [Hin _]]. contradiction.
  - intro Hexists.
    simpl.
    destruct (Nat.eqb (body_identity head) identity)
      eqn:Hhead.
    + exists head. reflexivity.
    + apply IH.
      destruct Hexists as [witness [Hin Hid]].
      simpl in Hin.
      destruct Hin as [Heq | Hin].
      * subst witness.
        rewrite Hid, Nat.eqb_refl in Hhead.
        discriminate.
      * exists witness. split; assumption.
Qed.

Lemma body_identity_unique
    (all_bodies : list Body) (left right : Body) :
  NoDup (map body_identity all_bodies) ->
  In left all_bodies ->
  In right all_bodies ->
  body_identity left = body_identity right ->
  left = right.
Proof.
  intro Hunique.
  induction all_bodies as [|head tail IH].
  - intros Hleft. contradiction.
  - inversion Hunique as [|mapped_head mapped_tail Hfresh HtailUnique];
      subst mapped_head mapped_tail.
    intros Hleft Hright Heq.
    simpl in Hleft, Hright.
    destruct Hleft as [Hleft | Hleft];
      destruct Hright as [Hright | Hright].
    + subst. reflexivity.
    + subst left.
      exfalso.
      apply Hfresh.
      assert (HinId :
        In (body_identity right) (map body_identity tail)).
      {
        apply in_map.
        exact Hright.
      }
      rewrite <- Heq in HinId.
      exact HinId.
    + subst right.
      exfalso.
      apply Hfresh.
      assert (HinId :
        In (body_identity left) (map body_identity tail)).
      {
        apply in_map.
        exact Hleft.
      }
      rewrite Heq in HinId.
      exact HinId.
    + eapply IH; eauto.
Qed.

Lemma world_linked_resolved_body
    (world : DispatchWorld)
    (all_bodies : list Body)
    (key : nat)
    (target : Binding)
    (body : Body) :
  WorldLinked world all_bodies ->
  resolve world key = Some target ->
  find_body all_bodies (binding_body_id target) = Some body ->
  subtypeb
    (world_types world)
    (binding_receiver_bound target)
    (receiver_bound body) = true /\
  vector_subtypeb
    (world_types world)
    (binding_argument_bounds target)
    (argument_bounds body) = true /\
  subtypeb
    (world_types world)
    (return_bound body)
    (binding_result target) = true /\
  BodyTyped (world_types world) body.
Proof.
  intros Hlinked Hresolve Hfind.
  unfold WorldLinked in Hlinked.
  destruct Hlinked as
    [HbodyIds [_ [_ [_ Hlinks]]]].
  pose proof (resolve_sound_member world key target Hresolve) as Hroute.
  destruct (Hlinks key target Hroute) as
    [linked_body
      [HlinkedIn
        [HlinkedId
          [_ [_ [Hreceiver [Harguments [Hresult HbodyTyped]]]]]]]].
  destruct (find_body_sound
    all_bodies (binding_body_id target) body Hfind)
    as [HbodyIn HbodyId].
  assert (Heq : body = linked_body).
  {
    eapply body_identity_unique.
    - exact HbodyIds.
    - exact HbodyIn.
    - exact HlinkedIn.
    - rewrite HbodyId, HlinkedId. reflexivity.
  }
  subst linked_body.
  split; [exact Hreceiver |].
  split; [exact Harguments |].
  split; assumption.
Qed.

Lemma body_matches_bindingb_sound
    (g : FiniteTypes) (body : Body) (binding : Binding) :
  body_matches_bindingb g body binding = true ->
  body_identity body = binding_body_id binding /\
  body_digest body = binding_body_digest binding /\
  body_inline_digest body = binding_inline_digest binding /\
  subtypeb g
    (binding_receiver_bound binding) (receiver_bound body) = true /\
  vector_subtypeb g
    (binding_argument_bounds binding) (argument_bounds body) = true /\
  subtypeb g (return_bound body) (binding_result binding) = true.
Proof.
  unfold body_matches_bindingb.
  intro Hcheck.
  apply andb_true_iff in Hcheck as [Hbefore Hresult].
  apply andb_true_iff in Hbefore as [Hbefore Harguments].
  apply andb_true_iff in Hbefore as [Hbefore Hreceiver].
  apply andb_true_iff in Hbefore as [Hbefore Hinline].
  apply andb_true_iff in Hbefore as [Hbody Hdigest].
  apply Nat.eqb_eq in Hbody.
  apply Nat.eqb_eq in Hdigest.
  apply option_nat_eqb_sound in Hinline.
  repeat split; assumption.
Qed.

Lemma binding_link_okb_sound
    (g : FiniteTypes) (all_bodies : list Body) (binding : Binding) :
  binding_link_okb g all_bodies binding = true ->
  exists body,
    find_body all_bodies (binding_body_id binding) = Some body /\
    body_identity body = binding_body_id binding /\
    body_digest body = binding_body_digest binding /\
    body_inline_digest body = binding_inline_digest binding /\
    subtypeb g
      (binding_receiver_bound binding) (receiver_bound body) = true /\
    vector_subtypeb g
      (binding_argument_bounds binding) (argument_bounds body) = true /\
    subtypeb g (return_bound body) (binding_result binding) = true.
Proof.
  unfold binding_link_okb.
  destruct (find_body all_bodies (binding_body_id binding))
    as [body |] eqn:Hfind; try discriminate.
  intro Hcheck.
  apply body_matches_bindingb_sound in Hcheck.
  exists body.
  destruct Hcheck as
    [Hbody [Hdigest [Hinline [Hreceiver [Harguments Hresult]]]]].
  repeat split; assumption.
Qed.

Lemma binding_ids_consistentb_sound
    (routes : list (nat * Binding)) :
  binding_ids_consistentb routes = true ->
  BindingIdentityConsistent routes.
Proof.
  intro Hcheck.
  unfold BindingIdentityConsistent.
  intros left_key left right_key right Hleft Hright Hbinding.
  unfold binding_ids_consistentb in Hcheck.
  pose proof
    (finite_forallb_true_forall
      (fun row =>
         forallb
           (fun other =>
              binding_identity_consistentb (snd row) (snd other))
           routes)
      routes Hcheck (left_key, left) Hleft) as HleftCheck.
  pose proof
    (finite_forallb_true_forall
      (fun other =>
         binding_identity_consistentb left (snd other))
      routes HleftCheck (right_key, right) Hright) as Hpair.
  simpl in Hpair.
  unfold binding_identity_consistentb in Hpair.
  rewrite Hbinding, Nat.eqb_refl in Hpair.
  unfold binding_same_executableb in Hpair.
  apply andb_true_iff in Hpair as [Hbefore Hresult].
  apply andb_true_iff in Hbefore as [Hbefore Harguments].
  apply andb_true_iff in Hbefore as [Hbefore Hinline].
  apply andb_true_iff in Hbefore as [Hbody Hdigest].
  apply Nat.eqb_eq in Hbody.
  apply Nat.eqb_eq in Hdigest.
  apply option_nat_eqb_sound in Hinline.
  apply nat_list_eqb_exact in Harguments.
  apply Nat.eqb_eq in Hresult.
  repeat split; assumption.
Qed.

Definition CallCertEqbExact : Prop :=
  forall left right,
    call_cert_eqb left right = true <-> left = right.

Theorem call_cert_eqb_exact :
  CallCertEqbExact.
Proof.
  unfold CallCertEqbExact.
  apply call_cert_eqb_exact_lemma.
Qed.

Definition ExprInferenceSound : Prop :=
  forall g deps gamma expr result,
    finite_types_validb g = true ->
    infer_expr_typeb g deps gamma expr = Some result ->
    ExprTyped g deps gamma expr result.


Theorem expr_inference_sound :
  ExprInferenceSound.
Proof.
  unfold ExprInferenceSound.
  intros g deps gamma expr.
  revert gamma.
  induction expr as [op | first IHfirst next IHnext | cert receiver arguments];
    intros gamma result Hvalid Hinfer.
  - simpl in Hinfer.
    apply ET_Return.
    eapply infer_operand_typeb_sound. exact Hinfer.
  - simpl in Hinfer.
    destruct (infer_expr_typeb g deps gamma first)
      as [middle |] eqn:Hfirst; try discriminate.
    eapply ET_Let.
    + eapply IHfirst; eauto.
    + eapply IHnext; eauto.
  - simpl in Hinfer.
    destruct
      (call_dependency_inb cert deps &&
       (operand_acceptsb g gamma receiver (cert_receiver_bound cert) &&
        operands_acceptb g gamma arguments (cert_argument_bounds cert)))
      eqn:Hcheck; try discriminate.
    inversion Hinfer; subst result.
    apply andb_true_iff in Hcheck.
    destruct Hcheck as [Hdep Hrest].
    apply andb_true_iff in Hrest.
    destruct Hrest as [Hreceiver Harguments].
    apply ET_Send.
    + apply call_dependency_inb_sound. exact Hdep.
    + apply operand_acceptsb_sound. exact Hreceiver.
    + apply operands_acceptb_sound. exact Harguments.
Qed.

Definition BodyCheckerSound : Prop :=
  forall g body,
    finite_types_validb g = true ->
    check_body g body = true ->
    BodyTyped g body.


Theorem body_checker_sound :
  BodyCheckerSound.
Proof.
  unfold BodyCheckerSound, BodyTyped.
  intros g body Hvalid Hcheck.
  unfold check_body in Hcheck.
  apply andb_true_iff in Hcheck as [Hbefore Hresult].
  apply andb_true_iff in Hbefore as [_ Hdomains].
  split.
  - apply dependencies_domains_exactb_sound. exact Hdomains.
  - destruct
      (infer_expr_typeb
         g
         (body_dependencies body)
         (receiver_bound body :: argument_bounds body)
         (body_expression body))
      as [actual |] eqn:Hinfer; try discriminate.
    exists actual. split.
    + eapply expr_inference_sound; eauto.
    + exact Hresult.
Qed.

Definition WorldLinkCheckerSound : Prop :=
  forall world bodies,
    world_validb world = true ->
    code_world_linkb world bodies = true ->
    WorldLinked world bodies.

Theorem world_link_checker_sound :
  WorldLinkCheckerSound.
Proof.
  unfold WorldLinkCheckerSound.
  intros world all_bodies Hworld Hcheck.
  pose proof (world_validb_finite_types_valid _ Hworld) as Hfinite.
  unfold code_world_linkb in Hcheck.
  simpl in Hcheck.
  apply andb_true_iff in Hcheck as [Hbefore Hlinks].
  apply andb_true_iff in Hbefore as [Hbefore Hconsistent].
  apply andb_true_iff in Hbefore as [Hbefore HbodyChecks].
  apply andb_true_iff in Hbefore as [HbodyIds HcodeIds].
  rewrite forallb_forall in HbodyChecks.
  rewrite forallb_forall in Hlinks.
  unfold WorldLinked.
  split.
  - apply body_ids_uniqueb_sound. exact HbodyIds.
  - split.
    + apply code_ids_uniqueb_sound. exact HcodeIds.
    + split.
      * apply Forall_forall.
        intros body Hin.
        eapply body_checker_sound.
        -- exact Hfinite.
        -- apply HbodyChecks. exact Hin.
      * split.
        -- apply binding_ids_consistentb_sound.
           exact Hconsistent.
        -- intros key binding Hin.
           pose proof (Hlinks (key, binding) Hin) as Hlink.
           simpl in Hlink.
           destruct
             (binding_link_okb_sound
               (world_types world) all_bodies binding Hlink)
             as
               [body
                 [Hfind
                   [Hbody
                     [Hdigest
                       [Hinline
                         [Hreceiver [Harguments Hresult]]]]]]].
           destruct
             (find_body_sound
               all_bodies (binding_body_id binding) body Hfind)
             as [HbodyIn _].
           exists body.
           split; [exact HbodyIn |].
           split; [exact Hbody |].
           split; [exact Hdigest |].
           split; [exact Hinline |].
           split; [exact Hreceiver |].
           split; [exact Harguments |].
           split; [exact Hresult |].
           eapply body_checker_sound.
           ++ exact Hfinite.
           ++ apply HbodyChecks. exact HbodyIn.
Qed.

(* Exact-call key construction is not abstract: S_Capture constructs an
   ExactCall from runtime value tags plus the certificate selector/generic and
   uses SemanticProjection.encode_exact_call directly. *)

Lemma value_types_within_bounds
    (g : FiniteTypes) (values : list Value) (bounds : list TypeId) :
  Forall2 (ValueTyped g) values bounds ->
  Forall2
    (fun actual bound =>
       runtime_typeb g actual = true /\
       subtypeb g actual bound = true)
    (map value_type values)
    bounds.
Proof.
  intro Htyped.
  induction Htyped as [|value bound values bounds Hvalue Htail IH].
  - constructor.
  - simpl. constructor.
    + exact Hvalue.
    + exact IH.
Qed.

Lemma vector_subtypeb_transitive_local
    (g : FiniteTypes)
    (actual middle upper : list TypeId) :
  finite_types_validb g = true ->
  vector_subtypeb g actual middle = true ->
  vector_subtypeb g middle upper = true ->
  vector_subtypeb g actual upper = true.
Proof.
  revert middle upper.
  induction actual as [|actual_head actual_tail IH];
    intros middle upper Hvalid Hleft Hright;
    destruct middle as [|middle_head middle_tail];
    destruct upper as [|upper_head upper_tail];
    simpl in Hleft, Hright |-; try discriminate; try reflexivity.
  apply andb_true_iff in Hleft as [HleftHead HleftTail].
  apply andb_true_iff in Hright as [HrightHead HrightTail].
  apply andb_true_iff. split.
  - eapply finite_types_subtypeb_transitive; eauto.
  - eapply IH; eauto.
Qed.

Lemma values_rebound_from_vector
    (g : FiniteTypes)
    (values : list Value)
    (source_bounds target_bounds : list TypeId) :
  Forall2 (ValueTyped g) values source_bounds ->
  vector_subtypeb g (map value_type values) target_bounds = true ->
  Forall2 (ValueTyped g) values target_bounds.
Proof.
  intro Htyped.
  revert target_bounds.
  induction Htyped as
    [|value source values source_bounds Hvalue Htail IH];
    intros target_bounds Hvector;
    destruct target_bounds as [|target target_tail];
    simpl in Hvector; try discriminate.
  - constructor.
  - apply andb_true_iff in Hvector as [Hhead HtailVector].
    constructor.
    + unfold ValueTyped in Hvalue |-.
      destruct Hvalue as [Hruntime _].
      split; assumption.
    + apply IH. exact HtailVector.
Qed.

Lemma exact_call_of_within_bounds
    (g : FiniteTypes) (cert : CallCert)
    (receiver : Value) (arguments : list Value) :
  ValueTyped g receiver (cert_receiver_bound cert) ->
  Forall2 (ValueTyped g) arguments (cert_argument_bounds cert) ->
  ExactCallWithinBounds
    g
    (cert_receiver_bound cert)
    (cert_selector cert)
    (cert_argument_bounds cert)
    (cert_generic cert)
    (exact_call_of cert receiver arguments).
Proof.
  intros Hreceiver Harguments.
  unfold ExactCallWithinBounds, exact_call_of. simpl.
  destruct Hreceiver as [Hruntime Hsubtype].
  split; [exact Hruntime |].
  split; [exact Hsubtype |].
  split; [reflexivity |].
  split; [reflexivity |].
  apply value_types_within_bounds.
  exact Harguments.
Qed.

Definition EncodingDomainComplete : Prop :=
  forall world cert receiver arguments,
    finite_types_validb (world_types world) = true ->
    CallCertDomainExact (world_types world) cert ->
    ValueTyped (world_types world) receiver (cert_receiver_bound cert) ->
    Forall2
      (ValueTyped (world_types world))
      arguments (cert_argument_bounds cert) ->
    In
      (exact_call_of cert receiver arguments)
      (cert_exact_domain cert) /\
    In
      (encode_exact_call (exact_call_of cert receiver arguments))
      (cert_finite_domain cert).

(* Encoded membership alone cannot identify one structural ExactCall without a
   global injectivity theorem.  Soundness therefore exposes the source-domain
   witness that produced the key.  This is exactly the fact available from a
   domain projected by map encode_exact_call, and does not smuggle global
   encoder injectivity into the machine. *)
Definition EncodingDomainSound : Prop :=
  forall world cert key,
    finite_types_validb (world_types world) = true ->
    CallCertDomainExact (world_types world) cert ->
    In key (cert_finite_domain cert) ->
    exists call,
      ExactCallWithinBounds
        (world_types world)
        (cert_receiver_bound cert)
        (cert_selector cert)
        (cert_argument_bounds cert)
        (cert_generic cert)
        call /\
      encode_exact_call call = key.

Theorem encoding_domain_complete :
  EncodingDomainComplete.
Proof.
  unfold EncodingDomainComplete.
  intros world cert receiver arguments _ Hdomain Hreceiver Harguments.
  destruct Hdomain as [Hexact Hencoded].
  assert (Hgenerated :
    In
      (exact_call_of cert receiver arguments)
      (generate_call_domain
        (world_types world)
        (cert_receiver_bound cert)
        (cert_selector cert)
        (cert_argument_bounds cert)
        (cert_generic cert))).
  {
    apply generate_call_domain_complete.
    apply exact_call_of_within_bounds; assumption.
  }
  split.
  - rewrite Hexact. exact Hgenerated.
  - rewrite Hencoded.
    apply in_map.
    rewrite Hexact.
    exact Hgenerated.
Qed.

Theorem encoding_domain_sound :
  EncodingDomainSound.
Proof.
  unfold EncodingDomainSound.
  intros world cert key _ Hdomain Hin.
  destruct Hdomain as [Hexact Hencoded].
  rewrite Hencoded in Hin.
  apply in_map_iff in Hin.
  destruct Hin as [call [Hkey Hin]].
  exists call. split.
  - apply generate_call_domain_sound.
    rewrite <- Hexact.
    exact Hin.
  - exact Hkey.
Qed.

Lemma body_typed_call_dependency_domain_exact
    (g : FiniteTypes) (body : Body) (cert : CallCert) :
  BodyTyped g body ->
  In (CallDependency cert) (body_dependencies body) ->
  CallCertDomainExact g cert.
Proof.
  intros [Hdomains _] Hdependency.
  eapply dependencies_domains_exact_call; eauto.
Qed.

(* The checked body path now discharges encoded-domain completeness from the
   generated exact-call semantics.  Encoding soundness intentionally stops at
   an existential source-call witness: global encode_exact_call injectivity is
   neither required nor assumed. *)

Definition publish_with_code (c : Configuration) (candidate : DispatchWorld)
    (new_bodies : list Body) : option Configuration :=
  let all_bodies := new_bodies ++ bodies c in
  let registry := map registration_of new_bodies ++ state_loaded_code (runtime c) in
  if finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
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

(* code_world_linkb checks all retained old + new bodies together, rejects
   duplicate body/code identities, rejects incompatible binding-ID reuse, and
   requires every resolved row to link to a checked body whose input domain is
   broad enough and whose declared return is below the binding result. This
   outline keeps all old code; no reclamation rule is present. *)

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

(* Concrete, indexed continuation typing. A continuation consumes a value
   whose exact type is bounded by hole and eventually produces final_bound.
   ResumeLet restores its saved owner/environment; ReturnBound checks the
   callee-to-caller result boundary without adding a dynamic check to the
   reduction rule. *)
Definition OwnerBody
    (all_bodies : list Body) (owner : nat) (body : Body) : Prop :=
  In body all_bodies /\ code_identity body = owner.

Inductive ContinuationTyped
    (g : FiniteTypes) (all_bodies : list Body)
    : list Continuation -> TypeId -> TypeId -> Prop :=
| KT_Empty : forall hole final_bound,
    subtypeb g hole final_bound = true ->
    ContinuationTyped g all_bodies [] hole final_bound
| KT_ResumeLet :
    forall owner env next tail hole gamma result final_bound body,
    OwnerBody all_bodies owner body ->
    EnvironmentTyped g env gamma ->
    ExprTyped g (body_dependencies body)
      (hole :: gamma) next result ->
    ContinuationTyped g all_bodies tail result final_bound ->
    ContinuationTyped g all_bodies
      (ResumeLet owner env next :: tail) hole final_bound
| KT_ReturnBound :
    forall bound tail hole final_bound,
    subtypeb g hole bound = true ->
    ContinuationTyped g all_bodies tail bound final_bound ->
    ContinuationTyped g all_bodies
      (ReturnBound bound :: tail) hole final_bound.

Inductive ControlTyped
    (g : FiniteTypes) (all_bodies : list Body)
    : Control -> list Continuation -> TypeId -> Prop :=
| CT_Evaluate :
    forall owner env expr stack gamma result final_bound body,
    OwnerBody all_bodies owner body ->
    EnvironmentTyped g env gamma ->
    ExprTyped g (body_dependencies body) gamma expr result ->
    ContinuationTyped g all_bodies stack result final_bound ->
    ControlTyped g all_bodies
      (Evaluate owner env expr) stack final_bound
| CT_Returned :
    forall value stack hole final_bound,
    ValueTyped g value hole ->
    ContinuationTyped g all_bodies stack hole final_bound ->
    ControlTyped g all_bodies (Returned value) stack final_bound
| CT_Captured :
    forall lease stack final_bound,
    finite_types_eqb g (world_types (lease_world lease)) = true ->
    world_validb (lease_world lease) = true ->
    LeaseCertified lease ->
    ValueTyped g (lease_receiver lease)
      (cert_receiver_bound (lease_certificate lease)) ->
    Forall2 (ValueTyped g)
      (lease_arguments lease)
      (cert_argument_bounds (lease_certificate lease)) ->
    WorldLinked (lease_world lease) all_bodies ->
    ContinuationTyped g all_bodies stack
      (cert_result_bound (lease_certificate lease)) final_bound ->
    ControlTyped g all_bodies (Captured lease) stack final_bound.

Definition TypedConfiguration
    (c : Configuration) (final_bound : TypeId) : Prop :=
  let g := world_types (state_world (runtime c)) in
  world_validb (state_world (runtime c)) = true /\
  RegistryCodeAgreement c /\
  CurrentWorldInvariant c /\
  WorldLinked (state_world (runtime c)) (bodies c) /\
  ControlTyped g (bodies c)
    (control c) (continuation c) final_bound.


Definition BodiesExtend (before after : list Body) : Prop :=
  forall body, In body before -> In body after.

Lemma owner_body_extend
    (before after : list Body) (owner : nat) (body : Body) :
  BodiesExtend before after ->
  OwnerBody before owner body ->
  OwnerBody after owner body.
Proof.
  intros Hextend [Hin Howner].
  split.
  - apply Hextend. exact Hin.
  - exact Howner.
Qed.

Lemma continuation_typed_extend
    (g : FiniteTypes) (before after : list Body)
    (stack : list Continuation) (hole final_bound : TypeId) :
  BodiesExtend before after ->
  ContinuationTyped g before stack hole final_bound ->
  ContinuationTyped g after stack hole final_bound.
Proof.
  intros Hextend Htyped.
  induction Htyped as
    [hole0 final0 Hsub
    | owner0 env0 next0 tail0 hole0 gamma0 result0 final0 body0
      Howner Henv Hexpr Htail IH
    | bound0 tail0 hole0 final0 Hsub Htail IH].
  - apply KT_Empty. exact Hsub.
  - eapply KT_ResumeLet.
    + eapply owner_body_extend; eauto.
    + exact Henv.
    + exact Hexpr.
    + exact IH.
  - eapply KT_ReturnBound.
    + exact Hsub.
    + exact IH.
Qed.

Lemma world_linked_retained_under_extension
    (historical candidate : DispatchWorld)
    (before after : list Body) :
  world_types historical = world_types candidate ->
  BodiesExtend before after ->
  WorldLinked historical before ->
  WorldLinked candidate after ->
  WorldLinked historical after.
Proof.
  intros Htypes Hextend Hhistorical Hcandidate.
  unfold WorldLinked in Hhistorical, Hcandidate |-.
  destruct Hhistorical as
    [_ [_ [_ [HconsistentHistorical HlinksHistorical]]]].
  destruct Hcandidate as
    [HbodyIds [HcodeIds [HtypedAfter [_ _]]]].
  split; [exact HbodyIds |].
  split; [exact HcodeIds |].
  split.
  - rewrite Htypes. exact HtypedAfter.
  - split; [exact HconsistentHistorical |].
    intros key binding Hin.
    destruct (HlinksHistorical key binding Hin) as
      [body
        [HbodyIn
          [HbodyId
            [Hdigest
              [Hinline
                [Hreceiver
                  [Harguments [Hresult HbodyTyped]]]]]]]].
    exists body.
    split.
    + apply Hextend. exact HbodyIn.
    + split; [exact HbodyId |].
      split; [exact Hdigest |].
      split; [exact Hinline |].
      split; [exact Hreceiver |].
      split; [exact Harguments |].
      split; [exact Hresult |].
      exact HbodyTyped.
Qed.

Lemma control_typed_publish_extension
    (current candidate : DispatchWorld)
    (before after : list Body)
    (current_control : Control)
    (stack : list Continuation)
    (final_bound : TypeId) :
  world_types current = world_types candidate ->
  BodiesExtend before after ->
  WorldLinked candidate after ->
  ControlTyped
    (world_types current) before current_control stack final_bound ->
  ControlTyped
    (world_types candidate) after current_control stack final_bound.
Proof.
  intros Htypes Hextend HcandidateLinked Htyped.
  rewrite <- Htypes.
  inversion Htyped; subst; clear Htyped.
  - match goal with
    | Howner : OwnerBody before ?owner ?body,
      Henv : EnvironmentTyped (world_types current) ?env ?gamma,
      Hexpr :
        ExprTyped (world_types current) (body_dependencies ?body)
          ?gamma ?expr ?result,
      Hcontinuation :
        ContinuationTyped
          (world_types current) before ?stack0 ?result ?final0
      |- _ =>
        eapply CT_Evaluate;
        [ eapply owner_body_extend; eauto
        | exact Henv
        | exact Hexpr
        | eapply continuation_typed_extend; eauto ]
    end.
  - match goal with
    | Hvalue : ValueTyped (world_types current) ?value ?hole,
      Hcontinuation :
        ContinuationTyped
          (world_types current) before ?stack0 ?hole ?final0
      |- _ =>
        eapply CT_Returned;
        [ exact Hvalue
        | eapply continuation_typed_extend; eauto ]
    end.
  - match goal with
    | HleaseTypes :
        finite_types_eqb
          (world_types current)
          (world_types (lease_world ?lease)) = true,
      HhistoricalValid : world_validb (lease_world ?lease) = true,
      HleaseCertified : LeaseCertified ?lease,
      HreceiverTyped :
        ValueTyped
          (world_types current)
          (lease_receiver ?lease)
          (cert_receiver_bound (lease_certificate ?lease)),
      HargumentsTyped :
        Forall2
          (ValueTyped (world_types current))
          (lease_arguments ?lease)
          (cert_argument_bounds (lease_certificate ?lease)),
      HhistoricalLinked : WorldLinked (lease_world ?lease) before,
      Hcontinuation :
        ContinuationTyped
          (world_types current) before ?stack0
          (cert_result_bound (lease_certificate ?lease)) ?final0
      |- _ =>
        pose proof
          (finite_types_eqb_sound_local
            (world_types current)
            (world_types (lease_world lease))
            HleaseTypes) as HcurrentHistorical;
        assert (HhistoricalCandidate :
          world_types (lease_world lease) = world_types candidate);
        [ transitivity (world_types current);
          [ symmetry; exact HcurrentHistorical
          | exact Htypes ]
        | ];
        assert (HhistoricalLinkedAfter :
          WorldLinked (lease_world lease) after);
        [ eapply world_linked_retained_under_extension;
          [ exact HhistoricalCandidate
          | exact Hextend
          | exact HhistoricalLinked
          | exact HcandidateLinked ]
        | ];
        eapply CT_Captured;
        [ exact HleaseTypes
        | exact HhistoricalValid
        | exact HleaseCertified
        | exact HreceiverTyped
        | exact HargumentsTyped
        | exact HhistoricalLinkedAfter
        | eapply continuation_typed_extend; eauto ]
    end.
Qed.

Definition PublicationBodyExtensionObligation : Prop :=
  forall c candidate new_bodies next,
    publish_with_code c candidate new_bodies = Some next ->
    BodiesExtend (bodies c) (bodies next).


Theorem publication_body_extension :
  PublicationBodyExtensionObligation.
Proof.
  unfold PublicationBodyExtensionObligation, BodiesExtend.
  intros c candidate new_bodies next Hpublish body Hbody.
  unfold publish_with_code in Hpublish.
  destruct
    (finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     code_world_linkb candidate (new_bodies ++ bodies c) &&
     registry_okb candidate
       (map registration_of new_bodies ++ state_loaded_code (runtime c)))
    eqn:Haccepted; try discriminate.
  inversion Hpublish; subst next. simpl.
  apply in_or_app. right. exact Hbody.
Qed.

Definition PublicationWorldLinkedObligation : Prop :=
  forall c candidate new_bodies next,
    publish_with_code c candidate new_bodies = Some next ->
    WorldLinked (state_world (runtime next)) (bodies next).

Theorem publication_world_linked :
  PublicationWorldLinkedObligation.
Proof.
  unfold PublicationWorldLinkedObligation.
  intros c candidate new_bodies next Hpublish.
  unfold publish_with_code in Hpublish.
  destruct
    (finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     code_world_linkb candidate (new_bodies ++ bodies c) &&
     registry_okb candidate
       (map registration_of new_bodies ++ state_loaded_code (runtime c)))
    eqn:Haccepted; try discriminate.
  inversion Hpublish; subst next. simpl.
  apply andb_true_iff in Haccepted as [Hbefore _].
  apply andb_true_iff in Hbefore as [Hbefore Hlink].
  apply andb_true_iff in Hbefore as [_ HcandidateValid].
  eapply world_link_checker_sound; eauto.
Qed.

Definition PublicationRegistryAgreementObligation : Prop :=
  forall c candidate new_bodies next,
    publish_with_code c candidate new_bodies = Some next ->
    RegistryCodeAgreement c ->
    RegistryCodeAgreement next.

Theorem publication_registry_code_agreement :
  PublicationRegistryAgreementObligation.
Proof.
  unfold PublicationRegistryAgreementObligation.
  intros c candidate new_bodies next Hpublish Hagreement.
  unfold publish_with_code in Hpublish.
  destruct
    (finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     code_world_linkb candidate (new_bodies ++ bodies c) &&
     registry_okb candidate
       (map registration_of new_bodies ++ state_loaded_code (runtime c)))
    eqn:Haccepted; try discriminate.
  inversion Hpublish; subst next. simpl.
  apply andb_true_iff in Haccepted as [Hbefore _].
  apply andb_true_iff in Hbefore as [Hbefore Hlink].
  apply andb_true_iff in Hbefore as [_ HcandidateValid].
  pose proof
    (world_link_checker_sound
      candidate (new_bodies ++ bodies c)
      HcandidateValid Hlink) as Hlinked.
  unfold RegistryCodeAgreement in Hagreement |-.
  simpl.
  destruct Hagreement as [_ [_ [_ HregisteredOld]]].
  unfold WorldLinked in Hlinked.
  destruct Hlinked as
    [HbodyIds [HcodeIds [HtypedBodies [_ _]]]].
  split; [exact HtypedBodies |].
  split; [exact HbodyIds |].
  split; [exact HcodeIds |].
  intros body Hin.
  apply in_app_or in Hin.
  destruct Hin as [Hnew | Hold].
  - apply in_or_app. left.
    apply in_map. exact Hnew.
  - apply in_or_app. right.
    apply HregisteredOld. exact Hold.
Qed.

Definition PublicationCurrentWorldInvariantObligation : Prop :=
  forall c candidate new_bodies next,
    publish_with_code c candidate new_bodies = Some next ->
    CurrentWorldInvariant next.

Theorem publication_current_world_invariant :
  PublicationCurrentWorldInvariantObligation.
Proof.
  unfold PublicationCurrentWorldInvariantObligation.
  intros c candidate new_bodies next Hpublish.
  unfold publish_with_code in Hpublish.
  destruct
    (finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     code_world_linkb candidate (new_bodies ++ bodies c) &&
     registry_okb candidate
       (map registration_of new_bodies ++ state_loaded_code (runtime c)))
    eqn:Haccepted; try discriminate.
  inversion Hpublish; subst next. simpl.
  unfold CurrentWorldInvariant. simpl.
  apply registry_okb_sound.
  apply andb_true_iff in Haccepted as [_ Hregistry].
  exact Hregistry.
Qed.

Definition CapturedHistoricalLinkRetentionObligation : Prop :=
  forall c candidate new_bodies next lease,
    publish_with_code c candidate new_bodies = Some next ->
    control c = Captured lease ->
    finite_types_eqb
      (world_types (state_world (runtime c)))
      (world_types (lease_world lease)) = true ->
    world_validb (lease_world lease) = true ->
    WorldLinked (lease_world lease) (bodies c) ->
    WorldLinked (lease_world lease) (bodies next).

Theorem captured_historical_link_retention :
  CapturedHistoricalLinkRetentionObligation.
Proof.
  unfold CapturedHistoricalLinkRetentionObligation.
  intros c candidate new_bodies next lease
    Hpublish _ HcurrentHistorical _ HhistoricalLinked.
  unfold publish_with_code in Hpublish.
  destruct
    (finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     code_world_linkb candidate (new_bodies ++ bodies c) &&
     registry_okb candidate
       (map registration_of new_bodies ++ state_loaded_code (runtime c)))
    eqn:Haccepted; try discriminate.
  inversion Hpublish; subst next. simpl.
  apply andb_true_iff in Haccepted as [Hbefore _].
  apply andb_true_iff in Hbefore as [Hbefore Hlink].
  apply andb_true_iff in Hbefore as [HcurrentCandidate HcandidateValid].
  pose proof
    (world_link_checker_sound
      candidate (new_bodies ++ bodies c)
      HcandidateValid Hlink) as HcandidateLinked.
  pose proof
    (finite_types_eqb_sound_local
      (world_types (state_world (runtime c)))
      (world_types candidate)
      HcurrentCandidate) as HcurrentCandidateEq.
  pose proof
    (finite_types_eqb_sound_local
      (world_types (state_world (runtime c)))
      (world_types (lease_world lease))
      HcurrentHistorical) as HcurrentHistoricalEq.
  assert (HhistoricalCandidate :
    world_types (lease_world lease) = world_types candidate).
  {
    transitivity (world_types (state_world (runtime c))).
    - symmetry. exact HcurrentHistoricalEq.
    - exact HcurrentCandidateEq.
  }
  eapply world_linked_retained_under_extension.
  - exact HhistoricalCandidate.
  - intros body Hin. apply in_or_app. right. exact Hin.
  - exact HhistoricalLinked.
  - exact HcandidateLinked.
Qed.

Definition CapturedTypingPublicationObligation : Prop :=
  forall c candidate new_bodies next lease final_bound,
    publish_with_code c candidate new_bodies = Some next ->
    control c = Captured lease ->
    TypedConfiguration c final_bound ->
    ControlTyped
      (world_types (state_world (runtime next)))
      (bodies next)
      (control next)
      (continuation next)
      final_bound.

Theorem captured_typing_publication :
  CapturedTypingPublicationObligation.
Proof.
  unfold CapturedTypingPublicationObligation.
  intros c candidate new_bodies next lease final_bound
    Hpublish Hcontrol Htyped.
  unfold TypedConfiguration in Htyped.
  destruct Htyped as
    [HcurrentValid
      [Hregistry [HcurrentInvariant [HcurrentLinked HcontrolTyped]]]].
  rewrite Hcontrol in HcontrolTyped.
  inversion HcontrolTyped; subst; clear HcontrolTyped.
  unfold publish_with_code in Hpublish.
  destruct
    (finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     code_world_linkb candidate (new_bodies ++ bodies c) &&
     registry_okb candidate
       (map registration_of new_bodies ++ state_loaded_code (runtime c)))
    eqn:Haccepted; try discriminate.
  inversion Hpublish; subst next. simpl.
  apply andb_true_iff in Haccepted as [Hbefore _].
  apply andb_true_iff in Hbefore as [Hbefore Hlink].
  apply andb_true_iff in Hbefore as [HcurrentCandidate HcandidateValid].
  pose proof
    (finite_types_eqb_sound_local
      (world_types (state_world (runtime c)))
      (world_types candidate)
      HcurrentCandidate) as HcurrentCandidateEq.
  pose proof
    (world_link_checker_sound
      candidate (new_bodies ++ bodies c)
      HcandidateValid Hlink) as HcandidateLinked.
  match goal with
  | HleaseTypes :
      finite_types_eqb
        (world_types (state_world (runtime c)))
        (world_types (lease_world lease)) = true,
    HhistoricalValid : world_validb (lease_world lease) = true,
    HleaseCertified : LeaseCertified lease,
    HreceiverTyped :
      ValueTyped
        (world_types (state_world (runtime c)))
        (lease_receiver lease)
        (cert_receiver_bound (lease_certificate lease)),
    HargumentsTyped :
      Forall2
        (ValueTyped (world_types (state_world (runtime c))))
        (lease_arguments lease)
        (cert_argument_bounds (lease_certificate lease)),
    HhistoricalLinked :
      WorldLinked (lease_world lease) (bodies c),
    Hcontinuation :
      ContinuationTyped
        (world_types (state_world (runtime c)))
        (bodies c)
        (continuation c)
        (cert_result_bound (lease_certificate lease))
        final_bound
    |- _ =>
      pose proof
        (finite_types_eqb_sound_local
          (world_types (state_world (runtime c)))
          (world_types (lease_world lease))
          HleaseTypes) as HcurrentHistoricalEq;
      assert (HhistoricalCandidate :
        world_types (lease_world lease) = world_types candidate);
      [ transitivity (world_types (state_world (runtime c)));
        [ symmetry; exact HcurrentHistoricalEq
        | exact HcurrentCandidateEq ]
      | ];
      assert (Hextend :
        BodiesExtend (bodies c) (new_bodies ++ bodies c));
      [ intros body Hin; apply in_or_app; right; exact Hin
      | ];
      assert (HhistoricalLinkedAfter :
        WorldLinked
          (lease_world lease)
          (new_bodies ++ bodies c));
      [ eapply world_linked_retained_under_extension;
        [ exact HhistoricalCandidate
        | exact Hextend
        | exact HhistoricalLinked
        | exact HcandidateLinked ]
      | ];
      assert (HcontinuationAfter :
        ContinuationTyped
          (world_types (state_world (runtime c)))
          (new_bodies ++ bodies c)
          (continuation c)
          (cert_result_bound (lease_certificate lease))
          final_bound);
      [ eapply continuation_typed_extend;
        [ exact Hextend
        | exact Hcontinuation ]
      | ];
      rewrite HcurrentCandidateEq in HcontinuationAfter;
      rewrite Hcontrol;
      eapply CT_Captured;
      [ rewrite <- HcurrentCandidateEq; exact HleaseTypes
      | exact HhistoricalValid
      | exact HleaseCertified
      | rewrite <- HcurrentCandidateEq; exact HreceiverTyped
      | rewrite <- HcurrentCandidateEq; exact HargumentsTyped
      | exact HhistoricalLinkedAfter
      | exact HcontinuationAfter ]
  end.
Qed.

Definition PublicationControlTypingObligation : Prop :=
  forall c candidate new_bodies next final_bound,
    publish_with_code c candidate new_bodies = Some next ->
    TypedConfiguration c final_bound ->
    ControlTyped
      (world_types (state_world (runtime next)))
      (bodies next)
      (control next)
      (continuation next)
      final_bound.

Theorem publication_control_typing :
  PublicationControlTypingObligation.
Proof.
  unfold PublicationControlTypingObligation.
  intros c candidate new_bodies next final_bound Hpublish Htyped.
  unfold TypedConfiguration in Htyped.
  destruct Htyped as
    [HcurrentValid
      [Hregistry [HcurrentInvariant [HcurrentLinked HcontrolTyped]]]].
  pose proof Hpublish as HpublishShape.
  unfold publish_with_code in HpublishShape.
  destruct
    (finite_types_eqb
       (world_types (state_world (runtime c))) (world_types candidate) &&
     world_validb candidate &&
     code_world_linkb candidate (new_bodies ++ bodies c) &&
     registry_okb candidate
       (map registration_of new_bodies ++ state_loaded_code (runtime c)))
    eqn:Haccepted; try discriminate.
  inversion HpublishShape; subst next. simpl.
  apply andb_true_iff in Haccepted as [Hbefore _].
  apply andb_true_iff in Hbefore as [Hbefore Hlink].
  apply andb_true_iff in Hbefore as [HcurrentCandidate HcandidateValid].
  pose proof
    (finite_types_eqb_sound_local
      (world_types (state_world (runtime c)))
      (world_types candidate)
      HcurrentCandidate) as Htypes.
  pose proof
    (world_link_checker_sound
      candidate (new_bodies ++ bodies c)
      HcandidateValid Hlink) as HcandidateLinked.
  eapply control_typed_publish_extension.
  - exact Htypes.
  - intros body Hin. apply in_or_app. right. exact Hin.
  - exact HcandidateLinked.
  - exact HcontrolTyped.
Qed.

(* Small semantic lemmas required by the transition proofs. They are named
   separately so failures in finite-subtype transport or operand evaluation are
   not hidden inside a large preservation proof. *)

Definition ValueTypingTransitiveObligation : Prop :=
  forall g value middle upper,
    finite_types_validb g = true ->
    ValueTyped g value middle ->
    subtypeb g middle upper = true ->
    ValueTyped g value upper.

Definition EvalOperandSoundObligation : Prop :=
  forall g gamma env op bound value,
    finite_types_validb g = true ->
    EnvironmentTyped g env gamma ->
    OperandTyped g gamma op bound ->
    eval_operand env op = Some value ->
    ValueTyped g value bound.

Definition EvalOperandsSoundObligation : Prop :=
  forall g gamma env ops bounds values,
    finite_types_validb g = true ->
    EnvironmentTyped g env gamma ->
    Forall2 (OperandTyped g gamma) ops bounds ->
    eval_operands env ops = Some values ->
    Forall2 (ValueTyped g) values bounds.

Definition EvalOperandCompleteObligation : Prop :=
  forall g gamma env op bound,
    EnvironmentTyped g env gamma ->
    OperandTyped g gamma op bound ->
    exists value, eval_operand env op = Some value.

Definition EvalOperandsCompleteObligation : Prop :=
  forall g gamma env ops bounds,
    EnvironmentTyped g env gamma ->
    Forall2 (OperandTyped g gamma) ops bounds ->
    exists values, eval_operands env ops = Some values.

Theorem eval_operand_complete :
  EvalOperandCompleteObligation.
Proof.
  unfold EvalOperandCompleteObligation.
  intros g gamma env op bound Henv Htyped.
  inversion Htyped; subst; simpl.
  - eexists. reflexivity.
  - destruct
      (forall2_nth_error_right_exists
        (ValueTyped g)
        env gamma index source
        Henv H)
      as [value [Hvalue _]].
    rewrite Hvalue.
    eexists. reflexivity.
Qed.

Theorem eval_operands_complete :
  EvalOperandsCompleteObligation.
Proof.
  unfold EvalOperandsCompleteObligation.
  intros g gamma env ops bounds Henv Htyped.
  induction Htyped as
    [|op bound ops bounds Hop Htail IH].
  - exists []. reflexivity.
  - destruct
      (eval_operand_complete
        g gamma env op bound Henv Hop)
      as [value Hvalue].
    destruct IH as [values Hvalues].
    exists (value :: values).
    simpl.
    rewrite Hvalue, Hvalues.
    reflexivity.
Qed.

Definition CurrentCallDependencySatisfiedObligation : Prop :=
  forall c body cert,
    CurrentWorldInvariant c ->
    RegistryCodeAgreement c ->
    In body (bodies c) ->
    In (CallDependency cert) (body_dependencies body) ->
    CallSatisfied (state_world (runtime c)) cert.

Theorem value_typing_transitive :
  ValueTypingTransitiveObligation.
Proof.
  unfold ValueTypingTransitiveObligation, ValueTyped.
  intros g value middle upper Hvalid [Hruntime Hmiddle] Hupper.
  split; [exact Hruntime |].
  eapply finite_types_subtypeb_transitive; eauto.
Qed.

Theorem eval_operand_sound :
  EvalOperandSoundObligation.
Proof.
  unfold EvalOperandSoundObligation.
  intros g gamma env op bound value Hvalid Henv Htyped Heval.
  inversion Htyped; subst; simpl in Heval.
  - inversion Heval; subst. assumption.
  - destruct (nth_error env index) as [actual |] eqn:Hactual;
      try discriminate.
    inversion Heval; subst value.
    pose proof
      (forall2_nth_error (ValueTyped g) env gamma index actual source
         Henv Hactual H) as HactualTyped.
    eapply value_typing_transitive; eauto.
Qed.

Theorem eval_operands_sound :
  EvalOperandsSoundObligation.
Proof.
  unfold EvalOperandsSoundObligation.
  intros g gamma env ops bounds values Hvalid Henv Htyped.
  revert values.
  induction Htyped as [|op bound ops bounds Hop Htail IH];
    intros values Heval.
  - simpl in Heval. inversion Heval. constructor.
  - simpl in Heval.
    destruct (eval_operand env op) as [head |] eqn:Hhead;
      try discriminate.
    destruct (eval_operands env ops) as [tail |] eqn:HtailEval;
      try discriminate.
    inversion Heval; subst values.
    constructor.
    + eapply eval_operand_sound; eauto.
    + eapply IH. reflexivity.
Qed.


Theorem current_call_dependency_satisfied :
  CurrentCallDependencySatisfiedObligation.
Proof.
  unfold CurrentCallDependencySatisfiedObligation.
  intros c body cert Hcurrent Hagreement Hbody Hdependency.
  unfold CurrentWorldInvariant in Hcurrent.
  unfold RegistryCodeAgreement in Hagreement.
  destruct Hagreement as [_ [_ [_ Hregistered]]].
  specialize (Hregistered body Hbody).
  unfold RegistrySatisfied in Hcurrent.
  specialize
    (Hcurrent
       (registration_of body)
       Hregistered
       (CallDependency cert)).
  simpl in Hcurrent.
  apply Hcurrent. exact Hdependency.
Qed.

(* One proposition per program-step constructor. Each conclusion is the exact
   successor built by that constructor rather than an arbitrary ProgramStep,
   so the later proof script can expose which typing component is needed. *)

Definition ReturnStepPreservationObligation : Prop :=
  forall c owner env op value final_bound,
    TypedConfiguration c final_bound ->
    control c = Evaluate owner env (Return op) ->
    eval_operand env op = Some value ->
    TypedConfiguration
      (with_control c (Returned value) (continuation c))
      final_bound.

Theorem return_step_preservation : ReturnStepPreservationObligation.
Proof.
  unfold ReturnStepPreservationObligation.
  intros c owner env op value final_bound Htyped Hcontrol Heval.
  unfold TypedConfiguration in Htyped |-.
  simpl in Htyped |-.
  destruct Htyped as [Hworld [Hregistry [Hcurrent [Hlinked Hcontroltyped]]]].
  pose proof (world_validb_finite_types_valid _ Hworld) as Hfinite.
  rewrite Hcontrol in Hcontroltyped.
  inversion Hcontroltyped; subst; clear Hcontroltyped.
  match goal with
  | Hexpr : ExprTyped _ _ _ (Return op) _ |- _ =>
      inversion Hexpr; subst; clear Hexpr
  end.
  split; [exact Hworld |].
  split; [exact Hregistry |].
  split; [exact Hcurrent |].
  split; [exact Hlinked |].
  eapply CT_Returned.
  - eapply eval_operand_sound; eauto.
  - eassumption.
Qed.

Definition LetStepPreservationObligation : Prop :=
  forall c owner env first next final_bound,
    TypedConfiguration c final_bound ->
    control c = Evaluate owner env (Let first next) ->
    TypedConfiguration
      (with_control c
        (Evaluate owner env first)
        (ResumeLet owner env next :: continuation c))
      final_bound.

Theorem let_step_preservation : LetStepPreservationObligation.
Proof.
  unfold LetStepPreservationObligation.
  intros c owner env first next final_bound Htyped Hcontrol.
  unfold TypedConfiguration in Htyped |-.
  simpl in Htyped |-.
  destruct Htyped as [Hworld [Hregistry [Hcurrent [Hlinked Hcontroltyped]]]].
  rewrite Hcontrol in Hcontroltyped.
  inversion Hcontroltyped; subst; clear Hcontroltyped.
  match goal with
  | Hexpr : ExprTyped _ _ _ (Let first next) _ |- _ =>
      inversion Hexpr; subst; clear Hexpr
  end.
  split; [exact Hworld |].
  split; [exact Hregistry |].
  split; [exact Hcurrent |].
  split; [exact Hlinked |].
  eapply CT_Evaluate; [eassumption | eassumption | eassumption |].
  econstructor; eassumption.
Qed.

Definition ResumeLetStepPreservationObligation : Prop :=
  forall c value owner env next tail final_bound,
    TypedConfiguration c final_bound ->
    control c = Returned value ->
    continuation c = ResumeLet owner env next :: tail ->
    TypedConfiguration
      (with_control c (Evaluate owner (value :: env) next) tail)
      final_bound.

Theorem resume_let_step_preservation :
  ResumeLetStepPreservationObligation.
Proof.
  unfold ResumeLetStepPreservationObligation.
  intros c value owner env next tail final_bound Htyped Hcontrol Hstack.
  unfold TypedConfiguration in Htyped |-.
  simpl in Htyped |-.
  destruct Htyped as [Hworld [Hregistry [Hcurrent [Hlinked Hcontroltyped]]]].
  rewrite Hcontrol in Hcontroltyped.
  inversion Hcontroltyped; subst; clear Hcontroltyped.
  match goal with
  | Hk : ContinuationTyped _ _ (continuation c) _ _ |- _ =>
      rewrite Hstack in Hk; inversion Hk; subst; clear Hk
  end.
  split; [exact Hworld |].
  split; [exact Hregistry |].
  split; [exact Hcurrent |].
  split; [exact Hlinked |].
  eapply CT_Evaluate; [eassumption | | eassumption | eassumption].
  constructor; assumption.
Qed.

Lemma lease_certified_target_admission
    (lease : Lease) (target : Binding) :
  LeaseCertified lease ->
  resolve (lease_world lease) (lease_key lease) = Some target ->
  call_receiver (lease_exact_call lease) =
    binding_receiver_bound target /\
  vector_subtypeb
    (world_types (lease_world lease))
    (call_arguments (lease_exact_call lease))
    (binding_argument_bounds target) = true /\
  subtypeb
    (world_types (lease_world lease))
    (binding_result target)
    (cert_result_bound (lease_certificate lease)) = true.
Proof.
  intros Hlease Hresolve.
  destruct Hlease as
    [Hexact
      [Hkey
        [HexactIn [_ Hsatisfied]]]].
  specialize
    (Hsatisfied (lease_exact_call lease) HexactIn).
  destruct Hsatisfied as
    [resolved
      [Hresolved
        [Hreceiver [Harguments Hresult]]]].
  rewrite <- Hkey in Hresolved.
  rewrite Hresolve in Hresolved.
  inversion Hresolved; subst resolved.
  split; [exact Hreceiver |].
  split; assumption.
Qed.

Lemma lease_certified_invocation_exists
    (lease : Lease) (all_bodies : list Body) :
  LeaseCertified lease ->
  WorldLinked (lease_world lease) all_bodies ->
  exists target body,
    resolve (lease_world lease) (lease_key lease) = Some target /\
    find_body all_bodies (binding_body_id target) = Some body.
Proof.
  intros Hlease Hlinked.
  destruct Hlease as
    [Hexact
      [Hkey
        [HexactIn [_ Hsatisfied]]]].
  specialize
    (Hsatisfied (lease_exact_call lease) HexactIn).
  destruct Hsatisfied as
    [target [Hresolve _]].
  rewrite <- Hkey in Hresolve.
  unfold WorldLinked in Hlinked.
  destruct Hlinked as
    [_ [_ [_ [_ Hlinks]]]].
  pose proof
    (resolve_sound_member
      (lease_world lease)
      (lease_key lease)
      target Hresolve) as Hroute.
  destruct (Hlinks (lease_key lease) target Hroute) as
    [linked_body [HbodyIn [HbodyId _]]].
  destruct
    (find_body_exists_for_identity
      all_bodies
      (binding_body_id target))
    as [body Hfind].
  - exists linked_body.
    split; assumption.
  - exists target, body.
    split; assumption.
Qed.

Definition CaptureStepPreservationObligation : Prop :=
  forall c owner env cert receiver arguments rv av final_bound,
    TypedConfiguration c final_bound ->
    control c = Evaluate owner env (Send cert receiver arguments) ->
    eval_operand env receiver = Some rv ->
    eval_operands env arguments = Some av ->
    let exact := exact_call_of cert rv av in
    TypedConfiguration
      (with_control c
        (Captured
          {| lease_world := state_world (runtime c);
             lease_owner := owner;
             lease_certificate := cert;
             lease_exact_call := exact;
             lease_key := encode_exact_call exact;
             lease_receiver := rv;
             lease_arguments := av |})
        (continuation c))
      final_bound.

Theorem capture_step_preservation :
  CaptureStepPreservationObligation.
Proof.
  unfold CaptureStepPreservationObligation.
  intros c owner env cert receiver arguments rv av final_bound
    Htyped Hcontrol HreceiverEval HargumentsEval.
  simpl.
  unfold TypedConfiguration in Htyped |-.
  simpl in Htyped |-.
  destruct Htyped as
    [Hworld [Hregistry [Hcurrent [Hlinked Hcontroltyped]]]].
  pose proof (world_validb_finite_types_valid _ Hworld) as Hfinite.
  rewrite Hcontrol in Hcontroltyped.
  inversion Hcontroltyped; subst; clear Hcontroltyped.
  match goal with
  | Howner : OwnerBody (bodies c) owner ?body,
    Henv : EnvironmentTyped _ env ?gamma,
    Hexpr : ExprTyped _ (body_dependencies ?body) ?gamma
              (Send cert receiver arguments) _,
    Hcont : ContinuationTyped _ (bodies c) (continuation c) _ final_bound
    |- _ =>
      destruct Howner as [HbodyIn HownerCode];
      inversion Hexpr; subst; clear Hexpr;
      match goal with
      | Hdep : In (CallDependency cert) (body_dependencies body),
        HreceiverTyped :
          OperandTyped _ _ receiver (cert_receiver_bound cert),
        HargumentsTyped :
          Forall2 (OperandTyped _ _)
            arguments (cert_argument_bounds cert)
        |- _ =>
          assert (HbodyTyped :
            BodyTyped
              (world_types (state_world (runtime c))) body)
          by
            (let HregistryBodies := fresh "HregistryBodies" in
             pose proof Hregistry as HregistryBodies;
             unfold RegistryCodeAgreement in HregistryBodies;
             destruct HregistryBodies as [HallBodies _];
             rewrite Forall_forall in HallBodies;
             apply HallBodies; exact HbodyIn);
          assert (Hdomain :
            CallCertDomainExact
              (world_types (state_world (runtime c))) cert)
          by
            (eapply body_typed_call_dependency_domain_exact;
             eauto);
          assert (HreceiverValue :
            ValueTyped
              (world_types (state_world (runtime c)))
              rv (cert_receiver_bound cert))
          by
            (eapply eval_operand_sound; eauto);
          assert (HargumentValues :
            Forall2
              (ValueTyped
                (world_types (state_world (runtime c))))
              av (cert_argument_bounds cert))
          by
            (eapply eval_operands_sound; eauto);
          assert (Hcall :
            CallSatisfied (state_world (runtime c)) cert)
          by
            (eapply current_call_dependency_satisfied; eauto);
          pose proof
            (encoding_domain_complete
              (state_world (runtime c))
              cert rv av
              Hfinite Hdomain HreceiverValue HargumentValues)
            as [HexactIn HkeyIn];
          split; [exact Hworld |];
          split; [exact Hregistry |];
          split; [exact Hcurrent |];
          split; [exact Hlinked |];
          eapply CT_Captured;
          [ apply finite_types_eqb_refl_local
          | exact Hworld
          | unfold LeaseCertified; simpl;
            split; [reflexivity |];
            split; [reflexivity |];
            split; [exact HexactIn |];
            split; [exact HkeyIn | exact Hcall]
          | exact HreceiverValue
          | exact HargumentValues
          | exact Hlinked
          | exact Hcont ]
      end
  end.
Qed.

Definition InvokeStepPreservationObligation : Prop :=
  forall c lease target body final_bound,
    TypedConfiguration c final_bound ->
    control c = Captured lease ->
    resolve (lease_world lease) (lease_key lease) = Some target ->
    find_body (bodies c) (binding_body_id target) = Some body ->
    TypedConfiguration
      (with_control c
        (Evaluate
          (code_identity body)
          (lease_receiver lease :: lease_arguments lease)
          (body_expression body))
        (ReturnBound
           (cert_result_bound (lease_certificate lease))
         :: continuation c))
      final_bound.

Theorem invoke_step_preservation :
  InvokeStepPreservationObligation.
Proof.
  unfold InvokeStepPreservationObligation.
  intros c lease target body final_bound
    Htyped Hcontrol Hresolve Hfind.
  unfold TypedConfiguration in Htyped |-.
  simpl in Htyped |-.
  destruct Htyped as
    [Hworld [Hregistry [Hcurrent [HcurrentLinked HcontrolTyped]]]].
  pose proof (world_validb_finite_types_valid _ Hworld) as Hfinite.
  rewrite Hcontrol in HcontrolTyped.
  inversion HcontrolTyped; subst; clear HcontrolTyped.
  match goal with
  | Htypes :
      finite_types_eqb
        (world_types (state_world (runtime c)))
        (world_types (lease_world lease)) = true,
    HleaseCertified : LeaseCertified lease,
    HreceiverTyped :
      ValueTyped
        (world_types (state_world (runtime c)))
        (lease_receiver lease)
        (cert_receiver_bound (lease_certificate lease)),
    HargumentsTyped :
      Forall2
        (ValueTyped (world_types (state_world (runtime c))))
        (lease_arguments lease)
        (cert_argument_bounds (lease_certificate lease)),
    HhistoricalLinked :
      WorldLinked (lease_world lease) (bodies c),
    Hcontinuation :
      ContinuationTyped
        (world_types (state_world (runtime c)))
        (bodies c)
        (continuation c)
        (cert_result_bound (lease_certificate lease))
        final_bound
    |- _ =>
      pose proof
        (finite_types_eqb_sound_local
          (world_types (state_world (runtime c)))
          (world_types (lease_world lease))
          Htypes) as HtypesEq;
      pose proof
        (lease_certified_target_admission
          lease target HleaseCertified Hresolve)
        as [HreceiverExact [HcallArguments HcallResult]];
      pose proof
        (world_linked_resolved_body
          (lease_world lease)
          (bodies c)
          (lease_key lease)
          target body
          HhistoricalLinked Hresolve Hfind)
        as
          [HbindingReceiver
            [HbindingArguments [HbodyResult HbodyTyped]]];
      rewrite <- HtypesEq in
        HcallArguments, HcallResult,
        HbindingReceiver, HbindingArguments,
        HbodyResult, HbodyTyped;
      let HleaseShape := fresh "HleaseShape" in
      pose proof HleaseCertified as HleaseShape;
      destruct HleaseShape as
        [Hexact [_ [_ [_ _]]]];
      rewrite Hexact in HreceiverExact, HcallArguments;
      simpl in HreceiverExact, HcallArguments;
      destruct HreceiverTyped as
        [HreceiverRuntime HreceiverWithinCert];
      assert (HreceiverBody :
        ValueTyped
          (world_types (state_world (runtime c)))
          (lease_receiver lease)
          (receiver_bound body));
      [ unfold ValueTyped;
        split;
        [ exact HreceiverRuntime
        | rewrite HreceiverExact;
          exact HbindingReceiver ]
      | ];
      assert (HargumentsToBody :
        vector_subtypeb
          (world_types (state_world (runtime c)))
          (map value_type (lease_arguments lease))
          (argument_bounds body) = true);
      [ eapply vector_subtypeb_transitive_local;
        [ exact Hfinite
        | exact HcallArguments
        | exact HbindingArguments ]
      | ];
      pose proof
        (values_rebound_from_vector
          (world_types (state_world (runtime c)))
          (lease_arguments lease)
          (cert_argument_bounds (lease_certificate lease))
          (argument_bounds body)
          HargumentsTyped
          HargumentsToBody) as HargumentsBody;
      destruct HbodyTyped as
        [Hdomains
          [actual_result [Hexpression HactualReturn]]];
      assert (HactualBinding :
        subtypeb
          (world_types (state_world (runtime c)))
          actual_result
          (binding_result target) = true);
      [ eapply finite_types_subtypeb_transitive;
        [ exact Hfinite
        | exact HactualReturn
        | exact HbodyResult ]
      | ];
      assert (HactualCertificate :
        subtypeb
          (world_types (state_world (runtime c)))
          actual_result
          (cert_result_bound (lease_certificate lease)) = true);
      [ eapply finite_types_subtypeb_transitive;
        [ exact Hfinite
        | exact HactualBinding
        | exact HcallResult ]
      | ];
      destruct
        (find_body_sound
          (bodies c)
          (binding_body_id target)
          body Hfind)
        as [HbodyIn HbodyIdentity];
      split; [exact Hworld |];
      split; [exact Hregistry |];
      split; [exact Hcurrent |];
      split; [exact HcurrentLinked |];
      eapply CT_Evaluate;
      [ split;
        [ exact HbodyIn
        | reflexivity ]
      | constructor;
        [ exact HreceiverBody
        | exact HargumentsBody ]
      | exact Hexpression
      | eapply KT_ReturnBound;
        [ exact HactualCertificate
        | exact Hcontinuation ] ]
  end.
Qed.

Definition ReturnToCallerStepPreservationObligation : Prop :=
  forall c value bound tail final_bound,
    TypedConfiguration c final_bound ->
    control c = Returned value ->
    continuation c = ReturnBound bound :: tail ->
    TypedConfiguration
      (with_control c (Returned value) tail)
      final_bound.

Theorem return_to_caller_step_preservation :
  ReturnToCallerStepPreservationObligation.
Proof.
  unfold ReturnToCallerStepPreservationObligation.
  intros c value bound tail final_bound Htyped Hcontrol Hstack.
  unfold TypedConfiguration in Htyped |-.
  simpl in Htyped |-.
  destruct Htyped as
    [Hworld [Hregistry [Hcurrent [Hlinked Hcontroltyped]]]].
  pose proof (world_validb_finite_types_valid _ Hworld) as Hfinite.
  rewrite Hcontrol in Hcontroltyped.
  inversion Hcontroltyped; subst; clear Hcontroltyped.
  match goal with
  | Hk : ContinuationTyped _ _ (continuation c) _ _ |- _ =>
      rewrite Hstack in Hk
  end.
  match goal with
  | Hvalue : ValueTyped _ value ?hole,
    Hcontinuation :
      ContinuationTyped _ (bodies c)
        (ReturnBound bound :: tail) ?hole final_bound
    |- _ =>
      inversion Hcontinuation; subst; clear Hcontinuation;
      match goal with
      | Hboundary : subtypeb _ hole bound = true,
        Htail :
          ContinuationTyped _ (bodies c) tail bound final_bound
        |- _ =>
          assert (HvalueBound :
            ValueTyped
              (world_types (state_world (runtime c))) value bound)
          by
            (eapply value_typing_transitive; eauto);
          split; [exact Hworld |];
          split; [exact Hregistry |];
          split; [exact Hcurrent |];
          split; [exact Hlinked |];
          eapply CT_Returned;
          [ exact HvalueBound
          | exact Htail ]
      end
  end.
Qed.

Definition ProgramStepPreservationObligation : Prop :=
  forall c next final_bound,
    TypedConfiguration c final_bound ->
    ProgramStep c next ->
    TypedConfiguration next final_bound.

Definition PublicationStepPreservationObligation : Prop :=
  forall c next final_bound,
    TypedConfiguration c final_bound ->
    PublicationStep c next ->
    TypedConfiguration next final_bound.

Theorem program_step_preservation_from_invoke :
  InvokeStepPreservationObligation ->
  ProgramStepPreservationObligation.
Proof.
  intro Hinvoke.
  unfold InvokeStepPreservationObligation in Hinvoke.
  unfold ProgramStepPreservationObligation.
  intros c next final_bound Htyped Hstep.
  inversion Hstep; subst.
  - eapply return_step_preservation; eauto.
  - eapply let_step_preservation; eauto.
  - eapply resume_let_step_preservation; eauto.
  - eapply capture_step_preservation; eauto.
  - eapply Hinvoke; eauto.
  - eapply return_to_caller_step_preservation; eauto.
Qed.

Theorem program_step_preservation :
  ProgramStepPreservationObligation.
Proof.
  apply program_step_preservation_from_invoke.
  exact invoke_step_preservation.
Qed.

Theorem publication_step_preservation :
  PublicationStepPreservationObligation.
Proof.
  unfold PublicationStepPreservationObligation.
  intros c next final_bound Htyped Hstep.
  inversion Hstep as [c0 candidate new_bodies next0 Hpublish];
    subst c0 next0.
  unfold TypedConfiguration.
  split.
  - unfold publish_with_code in Hpublish.
    destruct
      (finite_types_eqb
         (world_types (state_world (runtime c))) (world_types candidate) &&
       world_validb candidate &&
       code_world_linkb candidate (new_bodies ++ bodies c) &&
       registry_okb candidate
         (map registration_of new_bodies ++ state_loaded_code (runtime c)))
      eqn:Haccepted; try discriminate.
    inversion Hpublish; subst next. simpl.
    apply andb_true_iff in Haccepted as [Hbefore _].
    apply andb_true_iff in Hbefore as [Hbefore _].
    apply andb_true_iff in Hbefore as [_ HcandidateValid].
    exact HcandidateValid.
  - split.
    + eapply publication_registry_code_agreement.
      * exact Hpublish.
      * unfold TypedConfiguration in Htyped.
        destruct Htyped as [_ [Hregistry _]].
        exact Hregistry.
    + split.
      * eapply publication_current_world_invariant.
        exact Hpublish.
      * split.
        -- eapply publication_world_linked.
           exact Hpublish.
        -- eapply publication_control_typing.
           ++ exact Hpublish.
           ++ exact Htyped.
Qed.

(* Named theorem surfaces for the bounded machine. The current continuation
   now authors preservation, progress, and finite-prefix safety proofs over
   these propositions. They remain unverified until the current source is
   rerun through Coq. The fixed finite-type-environment publication gate is
   intentionally stronger than a future world-extension semantics. *)
Definition PreservationObligation
    : Prop :=
  forall c next result,
    TypedConfiguration c result -> Step c next ->
    TypedConfiguration next result.

Definition PreservationDecompositionObligation : Prop :=
  ProgramStepPreservationObligation /\
  PublicationStepPreservationObligation /\
  PreservationObligation.

Theorem preservation_from_invoke :
  InvokeStepPreservationObligation ->
  PreservationObligation.
Proof.
  intro Hinvoke.
  unfold PreservationObligation.
  intros c next result Htyped Hstep.
  inversion Hstep; subst.
  - eapply program_step_preservation_from_invoke; eauto.
  - eapply publication_step_preservation; eauto.
Qed.

Theorem preservation_decomposition_from_invoke :
  InvokeStepPreservationObligation ->
  PreservationDecompositionObligation.
Proof.
  intro Hinvoke.
  unfold PreservationDecompositionObligation.
  split.
  - apply program_step_preservation_from_invoke.
    exact Hinvoke.
  - split.
    + exact publication_step_preservation.
    + apply preservation_from_invoke.
      exact Hinvoke.
Qed.

Theorem preservation :
  PreservationObligation.
Proof.
  apply preservation_from_invoke.
  exact invoke_step_preservation.
Qed.

Theorem preservation_decomposition :
  PreservationDecompositionObligation.
Proof.
  apply preservation_decomposition_from_invoke.
  exact invoke_step_preservation.
Qed.

Definition ProgramProgressObligation
    : Prop :=
  forall c result, TypedConfiguration c result ->
    Terminal c \/ exists next, ProgramStep c next.

Theorem program_progress :
  ProgramProgressObligation.
Proof.
  unfold ProgramProgressObligation.
  intros c result Htyped.
  unfold TypedConfiguration in Htyped.
  destruct Htyped as [_ [_ [_ [_ HcontrolTyped]]]].
  destruct (control c) as [owner env expr | value | lease]
    eqn:Hcontrol.
  - destruct expr as [op | first next | cert receiver arguments].
    + inversion HcontrolTyped; subst; clear HcontrolTyped.
      match goal with
      | Henv : EnvironmentTyped ?g env ?gamma,
        Hexpr : ExprTyped ?g ?deps ?gamma (Return op) ?result_type
        |- _ =>
          inversion Hexpr; subst; clear Hexpr;
          match goal with
          | Hop : OperandTyped g gamma op ?bound |- _ =>
              destruct
                (eval_operand_complete
                  g gamma env op bound Henv Hop)
                as [returned Hreturned];
              right;
              eexists;
              eapply S_Return;
              [ exact Hcontrol
              | exact Hreturned ]
          end
      end.
    + right.
      eexists.
      eapply S_Let.
      exact Hcontrol.
    + inversion HcontrolTyped; subst; clear HcontrolTyped.
      match goal with
      | Henv : EnvironmentTyped ?g env ?gamma,
        Hexpr :
          ExprTyped ?g ?deps ?gamma
            (Send cert receiver arguments) ?result_type
        |- _ =>
          inversion Hexpr; subst; clear Hexpr;
          match goal with
          | HreceiverTyped :
              OperandTyped g gamma receiver
                (cert_receiver_bound cert),
            HargumentsTyped :
              Forall2 (OperandTyped g gamma)
                arguments (cert_argument_bounds cert)
            |- _ =>
              destruct
                (eval_operand_complete
                  g gamma env receiver
                  (cert_receiver_bound cert)
                  Henv HreceiverTyped)
                as [rv HreceiverEval];
              destruct
                (eval_operands_complete
                  g gamma env arguments
                  (cert_argument_bounds cert)
                  Henv HargumentsTyped)
                as [av HargumentsEval];
              right;
              eexists;
              eapply S_Capture;
              [ exact Hcontrol
              | exact HreceiverEval
              | exact HargumentsEval ]
          end
      end.
  - destruct (continuation c) as [|frame tail] eqn:Hstack.
    + left.
      exists value.
      split; assumption.
    + destruct frame as [owner env next | bound].
      * right.
        eexists.
        eapply S_ResumeLet.
        -- exact Hcontrol.
        -- exact Hstack.
      * right.
        eexists.
        eapply S_ReturnToCaller.
        -- exact Hcontrol.
        -- exact Hstack.
  - inversion HcontrolTyped; subst; clear HcontrolTyped.
    match goal with
    | HleaseCertified : LeaseCertified lease,
      HhistoricalLinked :
        WorldLinked (lease_world lease) (bodies c)
      |- _ =>
        destruct
          (lease_certified_invocation_exists
            lease (bodies c)
            HleaseCertified HhistoricalLinked)
          as [target [body [Hresolve Hfind]]];
        right;
        eexists;
        eapply S_Invoke;
        [ exact Hcontrol
        | exact Hresolve
        | exact Hfind ]
    end.
Qed.

Definition MixedWorldSafetyObligation
    : Prop :=
  forall initial final bound value,
    TypedConfiguration initial bound ->
    Steps initial final ->
    control final = Returned value ->
    continuation final = [] ->
    subtypeb
      (world_types (state_world (runtime final)))
      (value_type value) bound = true.

Lemma steps_preserve_typing
    (Hpreservation : PreservationObligation) :
  forall initial final bound,
    TypedConfiguration initial bound ->
    Steps initial final ->
    TypedConfiguration final bound.
Proof.
  unfold PreservationObligation in Hpreservation.
  intros initial final bound Htyped Hsteps.
  induction Hsteps.
  - exact Htyped.
  - apply IHHsteps.
    eapply Hpreservation; eauto.
Qed.

Theorem mixed_world_safety_from_preservation :
  PreservationObligation ->
  MixedWorldSafetyObligation.
Proof.
  intros Hpreservation initial final bound value
    Hinitial Hsteps Hcontrol Hstack.
  pose proof
    (steps_preserve_typing
      Hpreservation initial final bound Hinitial Hsteps) as Hfinal.
  unfold TypedConfiguration in Hfinal.
  destruct Hfinal as
    [Hworld [_ [_ [_ HcontrolTyped]]]].
  pose proof (world_validb_finite_types_valid _ Hworld) as Hfinite.
  rewrite Hcontrol in HcontrolTyped.
  rewrite Hstack in HcontrolTyped.
  inversion HcontrolTyped; subst; clear HcontrolTyped.
  match goal with
  | Hvalue :
      ValueTyped
        (world_types (state_world (runtime final)))
        value ?hole,
    Hcontinuation :
      ContinuationTyped
        (world_types (state_world (runtime final)))
        (bodies final) [] ?hole bound
    |- _ =>
      inversion Hcontinuation; subst; clear Hcontinuation;
      unfold ValueTyped in Hvalue;
      destruct Hvalue as [_ HvalueSubtype];
      eapply finite_types_subtypeb_transitive; eauto
  end.
Qed.

Theorem mixed_world_safety_from_invoke :
  InvokeStepPreservationObligation ->
  MixedWorldSafetyObligation.
Proof.
  intro Hinvoke.
  apply mixed_world_safety_from_preservation.
  apply preservation_from_invoke.
  exact Hinvoke.
Qed.

Theorem mixed_world_safety :
  MixedWorldSafetyObligation.
Proof.
  apply mixed_world_safety_from_invoke.
  exact invoke_step_preservation.
Qed.

End Machine.
End MixedWorldOutline.
