(*
  Region-level small-step machine (milestone M2 of
  docs/formal/typed-dispatch-core.md).

  MixedWorldMachineOutline.v types runtime values with the nominal closure
  [FiniteDispatchCore.subtypeb]. This file restates the operational core over
  the set-theoretic regions of RegionRouteCore.v: a value is an exact runtime
  tag, a type is a region, and value typing is region membership.

  The machine has:

    - proven sends, justified by a retained route dependency and executed
      with no argument check, no route-miss branch, and no result check;
    - checked sends, which may miss and which check the delivered value
      against the caller result region;
    - a live dependency set [D] of retained route proofs [(A, R)], extended
      with a method's own dependencies when the method is invoked;
    - publication of any world [W1] with [W0 ⪯_D W1] (section 13 of the spec):
      [W1] is admitted, its bodies are typed, and every live dependency still
      has a covering proof in [W1]. Arm removal and body or arm replacement
      are allowed; additive publication is a derived case.

  Results: preservation, progress, multi-step safety across arbitrary
  compatible publications, the fact that the failure state is entered only at
  a checked boundary, an executable decision procedure for compatibility, and
  witnesses that a non-additive replacement is accepted while a removal that
  breaks a live proof is refused and would otherwise miss.

  Scope limits. One route set per world; operands are variables; no leases,
  code registry, exact-call encoding, authority, or interception. Those remain
  in MixedWorldMachineOutline.v over the nominal fragment. The live dependency
  set only grows; collection of dead dependencies is not modelled.
*)

From Coq Require Import List Bool Arith.
Require Import RegionRouteCore.
Import ListNotations.

Inductive SendMode :=
| Proven
| Checked.

(* [ELet mode args R k] binds the result of a send, at region [R], as
   variable 0 of the continuation [k]. *)
Inductive Expr :=
| ERet (n : nat)
| ELet (mode : SendMode) (args : list nat) (R : Region) (k : Expr).

Definition Method := (Arm * Expr)%type.

Definition arms_of (ms : list Method) : list Arm := map fst ms.

(* A retained route dependency: a proven send with argument pack [A] and
   caller result [R]. *)
Definition Dep := (list Region * Region)%type.

Record Frame := {
  f_env : list Tag;
  f_k : Expr;
  f_R : Region;
  f_mode : SendMode
}.

Inductive State :=
| Run (env : list Tag) (e : Expr)
| Halted (v : Tag)
| Failed.

Record Config := {
  c_world : list Method;
  c_deps : list Dep;
  c_state : State;
  c_stack : list Frame
}.

Fixpoint eval_args (env : list Tag) (args : list nat) : option (list Tag) :=
  match args with
  | [] => Some []
  | n :: rest =>
      match nth_error env n, eval_args env rest with
      | Some v, Some vs => Some (v :: vs)
      | _, _ => None
      end
  end.

(* Static argument regions of a send, read from the typing context. *)
Fixpoint args_regions (G : list Region) (args : list nat) : option (list Region) :=
  match args with
  | [] => Some []
  | n :: rest =>
      match nth_error G n, args_regions G rest with
      | Some r, Some rs => Some (r :: rs)
      | _, _ => None
      end
  end.

(* Route dependencies of an expression checked in context [G]. *)
Fixpoint expr_deps (G : list Region) (e : Expr) : list Dep :=
  match e with
  | ERet _ => []
  | ELet mode args Rx k =>
      let rest := expr_deps (Rx :: G) k in
      match mode, args_regions G args with
      | Proven, Some A => (A, Rx) :: rest
      | _, _ => rest
      end
  end.

(* A body is checked at its arm domain, so its dependencies are a function
   of the method alone and can be retained with the code. *)
Definition method_deps (m : Method) : list Dep :=
  expr_deps (arm_dom (fst m)) (snd m).

Section Machine.

Variable U : Universe.

(* ------------------------------------------------------------------ *)
(* Static semantics                                                    *)
(* ------------------------------------------------------------------ *)

Definition ValueTyped (v : Tag) (r : Region) : Prop :=
  In v (u_tags U) /\ memb U r v = true.

Definition EnvTyped (env : list Tag) (G : list Region) : Prop :=
  Forall2 ValueTyped env G.

Definition ArgsTyped (G : list Region) (args : list nat) (A : list Region) : Prop :=
  Forall2 (fun n r => nth_error G n = Some r) args A.

Definition DepHolds (arms : list Arm) (d : Dep) : Prop :=
  exists C, CallProof U arms (fst d) (snd d) C.

(* Expression typing relative to a provider [P] of proven-send evidence. *)
Inductive ExprTypedBy (P : list Region -> Region -> Prop)
  : list Region -> Expr -> Region -> Prop :=
| T_Ret G n r R :
    nth_error G n = Some r ->
    subb U r R = true ->
    ExprTypedBy P G (ERet n) R
| T_LetProven G args A Rx k R :
    ArgsTyped G args A ->
    P A Rx ->
    ExprTypedBy P (Rx :: G) k R ->
    ExprTypedBy P G (ELet Proven args Rx k) R
| T_LetChecked G args A Rx k R :
    ArgsTyped G args A ->
    ExprTypedBy P (Rx :: G) k R ->
    ExprTypedBy P G (ELet Checked args Rx k) R.

(* Typing against a route set: every proven send has a call proof there. *)
Definition ExprTyped (arms : list Arm) : list Region -> Expr -> Region -> Prop :=
  ExprTypedBy (fun A R => DepHolds arms (A, R)).

(* Typing against a retained dependency set. *)
Definition InDeps (D : list Dep) : list Region -> Region -> Prop :=
  fun A R => In (A, R) D.

Definition MethodTyped (arms : list Arm) (m : Method) : Prop :=
  ExprTyped arms (arm_dom (fst m)) (snd m) (arm_res (fst m)).

Definition WorldOK (ms : list Method) : Prop :=
  admittedb U (arms_of ms) = true /\
  forall m, In m ms -> MethodTyped (arms_of ms) m.

(* World compatibility [W0 ⪯_D W1]: the candidate is admitted with typed
   bodies, and every retained dependency has a covering proof in it. It does
   not mention [W0]: existing arms may be removed or replaced. *)
Definition Compatible (D : list Dep) (ms1 : list Method) : Prop :=
  WorldOK ms1 /\ Forall (DepHolds (arms_of ms1)) D.

(* ------------------------------------------------------------------ *)
(* Dynamic semantics                                                   *)
(* ------------------------------------------------------------------ *)

Definition select_method (ms : list Method) (ts : list Tag) : option Method :=
  find (fun m => leastb U (arms_of ms) ts (fst m)) ms.

Definition mkC (ms : list Method) (D : list Dep) (st : State)
  (stack : list Frame) : Config :=
  {| c_world := ms; c_deps := D; c_state := st; c_stack := stack |}.

Inductive Step : Config -> Config -> Prop :=
| S_Halt ms D env n v :
    nth_error env n = Some v ->
    Step (mkC ms D (Run env (ERet n)) []) (mkC ms D (Halted v) [])
| S_ReturnProven ms D env n v f stack :
    nth_error env n = Some v ->
    f_mode f = Proven ->
    Step (mkC ms D (Run env (ERet n)) (f :: stack))
         (mkC ms D (Run (v :: f_env f) (f_k f)) stack)
| S_ReturnChecked ms D env n v f stack :
    nth_error env n = Some v ->
    f_mode f = Checked ->
    memb U (f_R f) v = true ->
    Step (mkC ms D (Run env (ERet n)) (f :: stack))
         (mkC ms D (Run (v :: f_env f) (f_k f)) stack)
| S_ReturnRejected ms D env n v f stack :
    nth_error env n = Some v ->
    f_mode f = Checked ->
    memb U (f_R f) v = false ->
    Step (mkC ms D (Run env (ERet n)) (f :: stack)) (mkC ms D Failed stack)
| S_Invoke ms D env mode args Rx k ts a body stack :
    eval_args env args = Some ts ->
    select_method ms ts = Some (a, body) ->
    Step (mkC ms D (Run env (ELet mode args Rx k)) stack)
         (mkC ms (method_deps (a, body) ++ D) (Run ts body)
              ({| f_env := env; f_k := k; f_R := Rx; f_mode := mode |} :: stack))
| S_Miss ms D env args Rx k ts stack :
    eval_args env args = Some ts ->
    select_method ms ts = None ->
    Step (mkC ms D (Run env (ELet Checked args Rx k)) stack) (mkC ms D Failed stack)
| S_Publish ms ms' D st stack :
    Compatible D ms' ->
    Step (mkC ms D st stack) (mkC ms' D st stack).

Inductive Steps : Config -> Config -> Prop :=
| Steps_refl c : Steps c c
| Steps_step c c' c'' : Step c c' -> Steps c' c'' -> Steps c c''.

(* ------------------------------------------------------------------ *)
(* Configuration typing                                                *)
(* ------------------------------------------------------------------ *)

(* [StackTyped P R stack Rf]: a value of region [R] returned into [stack]
   leads to a final value of region [Rf]. A proven frame trusts the callee
   result region; a checked frame tests the delivered value instead. *)
Inductive StackTyped (P : list Region -> Region -> Prop)
  : Region -> list Frame -> Region -> Prop :=
| ST_nil R Rf :
    subb U R Rf = true ->
    StackTyped P R [] Rf
| ST_cons R f stack G R' Rf :
    (f_mode f = Proven -> subb U R (f_R f) = true) ->
    EnvTyped (f_env f) G ->
    ExprTypedBy P (f_R f :: G) (f_k f) R' ->
    StackTyped P R' stack Rf ->
    StackTyped P R (f :: stack) Rf.

Definition StateTyped (P : list Region -> Region -> Prop) (st : State)
  (stack : list Frame) (Rf : Region) : Prop :=
  match st with
  | Run env e =>
      exists G R,
        EnvTyped env G /\
        ExprTypedBy P G e R /\
        StackTyped P R stack Rf
  | Halted v => ValueTyped v Rf
  | Failed => True
  end.

(* Running code is typed against the live dependency set, and every live
   dependency holds in the current world. *)
Definition ConfigTyped (c : Config) (Rf : Region) : Prop :=
  WorldOK (c_world c) /\
  Forall (DepHolds (arms_of (c_world c))) (c_deps c) /\
  StateTyped (InDeps (c_deps c)) (c_state c) (c_stack c) Rf.

(* ------------------------------------------------------------------ *)
(* Auxiliary facts                                                     *)
(* ------------------------------------------------------------------ *)

Lemma value_typed_sub (v : Tag) (r r' : Region) :
  ValueTyped v r -> subb U r r' = true -> ValueTyped v r'.
Proof.
  intros [Hin Hm] Hs. split; [exact Hin|].
  exact (proj1 (subb_spec U r r') Hs v Hin Hm).
Qed.

Lemma env_typed_nth (env : list Tag) (G : list Region) :
  EnvTyped env G ->
  forall n r, nth_error G n = Some r ->
    exists v, nth_error env n = Some v /\ ValueTyped v r.
Proof.
  intros H. induction H as [|v r0 env G Hv Hrest IH]; intros n r Hn.
  - destruct n; discriminate.
  - destruct n as [|n]; simpl in *.
    + inversion Hn; subst. exists v. split; [reflexivity | exact Hv].
    + exact (IH n r Hn).
Qed.

Lemma pack_env_typed :
  forall D ts, Known U ts -> pack_memb U D ts = true -> EnvTyped ts D.
Proof.
  induction D as [|r D IH]; intros [|t ts] Hk Hm;
    simpl in *; try discriminate.
  - constructor.
  - apply andb_true_iff in Hm as [Hr Hm].
    inversion Hk as [|? ? Ht Hk']; subst.
    constructor; [split; assumption | exact (IH ts Hk' Hm)].
Qed.

Lemma eval_args_typed (env : list Tag) (G : list Region) :
  EnvTyped env G ->
  forall args A, ArgsTyped G args A ->
    exists ts, eval_args env args = Some ts /\
               Known U ts /\ pack_memb U A ts = true.
Proof.
  intros Henv args A H. induction H as [|n r args A Hn Hrest IH].
  - exists []. simpl. repeat split. constructor.
  - destruct IH as [ts [He [Hk Hm]]].
    destruct (env_typed_nth env G Henv n r Hn) as [v [Hv [Hin Hmem]]].
    exists (v :: ts). simpl. rewrite Hv, He.
    split; [reflexivity|]. split.
    + constructor; assumption.
    + rewrite Hmem, Hm. reflexivity.
Qed.

Lemma find_map_fst (p : Arm -> bool) :
  forall ms : list Method,
    find p (map fst ms) = option_map fst (find (fun m => p (fst m)) ms).
Proof.
  induction ms as [|m ms IH]; simpl; [reflexivity|].
  destruct (p (fst m)); [reflexivity | exact IH].
Qed.

Lemma select_method_select (ms : list Method) (ts : list Tag) :
  select U (arms_of ms) ts = option_map fst (select_method ms ts).
Proof. unfold select, select_method, arms_of. apply find_map_fst. Qed.

Lemma select_method_some (ms : list Method) (ts : list Tag) (a : Arm) (body : Expr) :
  select_method ms ts = Some (a, body) ->
  In (a, body) ms /\ admitsb U a ts = true.
Proof.
  unfold select_method. intros H. apply find_some in H as [Hin Hl].
  split; [exact Hin|]. simpl in Hl. unfold leastb in Hl.
  apply andb_true_iff in Hl as [Had _]. exact Had.
Qed.

Lemma arms_of_extends (ms ms' : list Method) :
  incl ms ms' -> Extends (arms_of ms) (arms_of ms').
Proof.
  intros Hincl a Ha. unfold arms_of in *.
  apply in_map_iff in Ha as [m [Hm Hin]].
  apply in_map_iff. exists m. split; [exact Hm | apply Hincl; exact Hin].
Qed.

Lemma expr_typed_by_mono (P P' : list Region -> Region -> Prop) :
  (forall A R, P A R -> P' A R) ->
  forall G e R, ExprTypedBy P G e R -> ExprTypedBy P' G e R.
Proof.
  intros Hpp G e R H. induction H.
  - eapply T_Ret; eassumption.
  - eapply T_LetProven; [eassumption | apply Hpp; assumption | assumption].
  - eapply T_LetChecked; eassumption.
Qed.

Lemma stack_typed_mono (P P' : list Region -> Region -> Prop) :
  (forall A R, P A R -> P' A R) ->
  forall R stack Rf, StackTyped P R stack Rf -> StackTyped P' R stack Rf.
Proof.
  intros Hpp R stack Rf H.
  induction H as [R Rf Hsub | R f stack G R' Rf Hp Henv Hk Hrest IH].
  - apply ST_nil. exact Hsub.
  - apply ST_cons with (G := G) (R' := R'); [exact Hp | exact Henv | | exact IH].
    exact (expr_typed_by_mono P P' Hpp _ _ _ Hk).
Qed.

Lemma in_deps_app_r (D D' : list Dep) :
  forall A R, InDeps D A R -> InDeps (D' ++ D) A R.
Proof. intros A R H. unfold InDeps in *. apply in_or_app. right. exact H. Qed.

Lemma in_deps_app_l (D D' : list Dep) :
  forall A R, InDeps D' A R -> InDeps (D' ++ D) A R.
Proof. intros A R H. unfold InDeps in *. apply in_or_app. left. exact H. Qed.

Lemma args_typed_regions (G : list Region) (args : list nat) (A : list Region) :
  ArgsTyped G args A -> args_regions G args = Some A.
Proof.
  intros H. induction H as [|n r args A Hn Hrest IH]; simpl; [reflexivity|].
  rewrite Hn, IH. reflexivity.
Qed.

(* Every expression typed against a route set is typed against its own
   syntactic dependencies, and those dependencies hold in that route set. *)
Lemma expr_typed_own_deps (arms : list Arm) :
  forall G e R, ExprTyped arms G e R ->
    ExprTypedBy (InDeps (expr_deps G e)) G e R /\
    Forall (DepHolds arms) (expr_deps G e).
Proof.
  intros G e R H. induction H as
    [ G n r R Hn Hsub
    | G args A Rx k R Hargs Hdep Hk [IHt IHf]
    | G args A Rx k R Hargs Hk [IHt IHf] ]; simpl.
  - split; [eapply T_Ret; eassumption | constructor].
  - rewrite (args_typed_regions G args A Hargs). split.
    + eapply T_LetProven; [exact Hargs | left; reflexivity |].
      eapply expr_typed_by_mono; [|exact IHt].
      intros A' R' Hin. right. exact Hin.
    + constructor; [exact Hdep | exact IHf].
  - destruct (args_regions G args); (split; [|exact IHf]);
      eapply T_LetChecked; eassumption.
Qed.

Lemma deps_hold_in (arms : list Arm) (D : list Dep) (A : list Region) (R : Region) :
  Forall (DepHolds arms) D -> InDeps D A R -> exists C, CallProof U arms A R C.
Proof.
  intros HD Hin. exact (proj1 (Forall_forall _ _) HD (A, R) Hin).
Qed.

(* A brute-force call check yields a retained call proof, so the typing rule
   for proven sends has an executable premise. *)
Lemma call_checkb_call_proof (arms : list Arm) (A : list Region) (R : Region) :
  call_checkb U arms A R = true ->
  exists C, CallProof U arms A R C.
Proof.
  intros H.
  exists (filter (fun a => subb U (arm_res a) R) arms).
  split; [|split].
  - intros c Hc. apply filter_In in Hc. exact (proj1 Hc).
  - intros ts Hk HA.
    destruct (call_checkb_sound U arms A R ts H Hk HA) as [a [Hsel Hres]].
    destruct (select_sound U arms ts a Hsel) as [Ha [Had _]].
    exists a. split; [|exact Had].
    apply filter_In. split; assumption.
  - intros c Hc. apply filter_In in Hc. exact (proj2 Hc).
Qed.

Lemma tuples_sound :
  forall A ts, In ts (tuples U A) -> Known U ts /\ pack_memb U A ts = true.
Proof.
  induction A as [|r A IH]; intros ts Hin; simpl in Hin.
  - destruct Hin as [E|[]]; subst. split; [constructor | reflexivity].
  - apply in_flat_map in Hin as [t [Ht Hin]].
    apply filter_In in Ht as [Htag Hr].
    apply in_map_iff in Hin as [ts' [E Hin]]; subst.
    destruct (IH ts' Hin) as [Hk Hm]. split.
    + constructor; assumption.
    + simpl. rewrite Hr, Hm. reflexivity.
Qed.

(* Over an admitted route set the brute-force check is complete as well. *)
Lemma call_proof_call_checkb
  (arms : list Arm) (A : list Region) (R : Region) (C : list Arm) :
  admittedb U arms = true -> CallProof U arms A R C ->
  call_checkb U arms A R = true.
Proof.
  intros Hadm Hproof. unfold call_checkb.
  apply forallb_forall. intros ts Hin.
  destruct (tuples_sound A ts Hin) as [Hk Hm].
  destruct (proven_send_safe U arms A R C ts Hadm Hproof Hk Hm) as [a [Hsel Hres]].
  rewrite Hsel. exact Hres.
Qed.

Lemma dep_holds_reflect (arms : list Arm) (d : Dep) :
  admittedb U arms = true ->
  DepHolds arms d <-> call_checkb U arms (fst d) (snd d) = true.
Proof.
  intros Hadm. split.
  - intros [C HC]. exact (call_proof_call_checkb arms _ _ C Hadm HC).
  - intros H. exact (call_checkb_call_proof arms _ _ H).
Qed.

(* ------------------------------------------------------------------ *)
(* World compatibility                                                 *)
(* ------------------------------------------------------------------ *)

(* Executable side of [Compatible]: admission plus a call check per live
   dependency. Body typing is the separate per-method admission check. *)
Definition deps_compatibleb (D : list Dep) (ms1 : list Method) : bool :=
  admittedb U (arms_of ms1) &&
  forallb (fun d => call_checkb U (arms_of ms1) (fst d) (snd d)) D.

Theorem deps_compatibleb_reflect (D : list Dep) (ms1 : list Method) :
  (forall m, In m ms1 -> MethodTyped (arms_of ms1) m) ->
  deps_compatibleb D ms1 = true <-> Compatible D ms1.
Proof.
  intros Hbodies. unfold deps_compatibleb, Compatible, WorldOK. split.
  - intros H. apply andb_true_iff in H as [Hadm Hall].
    split; [split; assumption|].
    apply Forall_forall. intros d Hd.
    apply (proj2 (dep_holds_reflect (arms_of ms1) d Hadm)).
    exact (proj1 (forallb_forall _ _) Hall d Hd).
  - intros [[Hadm _] HD]. rewrite Hadm. simpl.
    apply forallb_forall. intros d Hd.
    apply (proj1 (dep_holds_reflect (arms_of ms1) d Hadm)).
    exact (proj1 (Forall_forall _ _) HD d Hd).
Qed.

(* 15.2: in a compatible world every retained dependency still yields a
   proven send that cannot miss or widen its result. *)
Theorem compatible_send_safe
  (D : list Dep) (ms1 : list Method) (A : list Region) (R : Region)
  (ts : list Tag) :
  Compatible D ms1 -> In (A, R) D ->
  Known U ts -> pack_memb U A ts = true ->
  exists a, select U (arms_of ms1) ts = Some a /\ subb U (arm_res a) R = true.
Proof.
  intros [[Hadm _] HD] Hin Hk HA.
  destruct (deps_hold_in (arms_of ms1) D A R HD Hin) as [C HC].
  exact (proven_send_safe U (arms_of ms1) A R C ts Hadm HC Hk HA).
Qed.

(* Additive publication is the special case: an admitted, typed superset of
   the current world is compatible with every dependency that holds now. *)
Theorem additive_compatible (D : list Dep) (ms ms' : list Method) :
  incl ms ms' -> WorldOK ms' ->
  Forall (DepHolds (arms_of ms)) D -> Compatible D ms'.
Proof.
  intros Hincl Hok HD. split; [exact Hok|].
  apply Forall_forall. intros d Hd.
  destruct (proj1 (Forall_forall _ _) HD d Hd) as [C HC].
  exists C. exact (call_proof_extends U _ _ _ _ C (arms_of_extends ms ms' Hincl) HC).
Qed.

(* Compatibility against a larger dependency set implies compatibility
   against any subset, so successive publications compose. *)
Lemma compatible_antitone (D D' : list Dep) (ms1 : list Method) :
  incl D D' -> Compatible D' ms1 -> Compatible D ms1.
Proof.
  intros Hincl [Hok HD]. split; [exact Hok|].
  apply Forall_forall. intros d Hd.
  exact (proj1 (Forall_forall _ _) HD d (Hincl d Hd)).
Qed.

(* ------------------------------------------------------------------ *)
(* Inversion                                                           *)
(* ------------------------------------------------------------------ *)

Lemma ret_typed_inv P (G : list Region) (n : nat) (R : Region) :
  ExprTypedBy P G (ERet n) R ->
  exists r, nth_error G n = Some r /\ subb U r R = true.
Proof. intros H. inversion H; subst. eauto. Qed.

Lemma let_proven_inv P
  (G : list Region) (args : list nat) (Rx : Region) (k : Expr) (R : Region) :
  ExprTypedBy P G (ELet Proven args Rx k) R ->
  exists A, ArgsTyped G args A /\ P A Rx /\ ExprTypedBy P (Rx :: G) k R.
Proof. intros H. inversion H; subst. eauto. Qed.

Lemma let_checked_inv P
  (G : list Region) (args : list nat) (Rx : Region) (k : Expr) (R : Region) :
  ExprTypedBy P G (ELet Checked args Rx k) R ->
  exists A, ArgsTyped G args A /\ ExprTypedBy P (Rx :: G) k R.
Proof. intros H. inversion H; subst. eauto. Qed.

Lemma stack_nil_inv P (R Rf : Region) :
  StackTyped P R [] Rf -> subb U R Rf = true.
Proof. intros H. inversion H; subst. assumption. Qed.

Lemma stack_cons_inv P
  (R : Region) (f : Frame) (stack : list Frame) (Rf : Region) :
  StackTyped P R (f :: stack) Rf ->
  exists G R',
    (f_mode f = Proven -> subb U R (f_R f) = true) /\
    EnvTyped (f_env f) G /\
    ExprTypedBy P (f_R f :: G) (f_k f) R' /\
    StackTyped P R' stack Rf.
Proof. intros H. inversion H; subst. eauto 8. Qed.

Lemma ret_value_typed
  (env : list Tag) (G : list Region) (n : nat) (r : Region) (v : Tag) :
  EnvTyped env G -> nth_error G n = Some r -> nth_error env n = Some v ->
  ValueTyped v r.
Proof.
  intros Henv Hn Hv.
  destruct (env_typed_nth env G Henv n r Hn) as [v' [Hv' Hty]].
  rewrite Hv in Hv'. inversion Hv'; subst. exact Hty.
Qed.

Lemma eval_args_typed_at
  (env : list Tag) (G : list Region) (args : list nat) (A : list Region)
  (ts : list Tag) :
  EnvTyped env G -> ArgsTyped G args A -> eval_args env args = Some ts ->
  Known U ts /\ pack_memb U A ts = true.
Proof.
  intros Henv Hargs Hev.
  destruct (eval_args_typed env G Henv args A Hargs) as [ts' [Hev' Hrest]].
  rewrite Hev in Hev'. inversion Hev'; subst. exact Hrest.
Qed.

(* ------------------------------------------------------------------ *)
(* Preservation                                                        *)
(* ------------------------------------------------------------------ *)

Theorem preservation (c c' : Config) (Rf : Region) :
  Step c c' -> ConfigTyped c Rf -> ConfigTyped c' Rf.
Proof.
  intros Hstep.
  destruct Hstep as
    [ ms D env n v Hv
    | ms D env n v f stack Hv Hmode
    | ms D env n v f stack Hv Hmode Hmemb
    | ms D env n v f stack Hv Hmode Hmemb
    | ms D env mode args Rx k ts a body stack Hev Hsel
    | ms D env args Rx k ts stack Hev Hsel
    | ms ms' D st stack Hcompat ];
    intros [Hw [HD Hst]]; unfold ConfigTyped; simpl in *.
  - (* halt *)
    split; [exact Hw|]. split; [exact HD|].
    destruct Hst as [G [R [Henv [He Hstack]]]].
    destruct (ret_typed_inv _ _ _ _ He) as [r [Hn Hsub]].
    pose proof (stack_nil_inv _ _ _ Hstack) as Hfinal.
    pose proof (ret_value_typed env G n r v Henv Hn Hv) as Hty.
    exact (value_typed_sub v R Rf (value_typed_sub v r R Hty Hsub) Hfinal).
  - (* return into a proven frame *)
    split; [exact Hw|]. split; [exact HD|].
    destruct Hst as [G [R [Henv [He Hstack]]]].
    destruct (ret_typed_inv _ _ _ _ He) as [r [Hn Hsub]].
    destruct (stack_cons_inv _ _ _ _ _ Hstack) as [G' [R' [Hp [Hfenv [Hk Hrest]]]]].
    pose proof (ret_value_typed env G n r v Henv Hn Hv) as Hty.
    exists (f_R f :: G'), R'. split; [|split; assumption].
    constructor; [|exact Hfenv].
    exact (value_typed_sub v R (f_R f) (value_typed_sub v r R Hty Hsub) (Hp Hmode)).
  - (* return into a checked frame, value accepted *)
    split; [exact Hw|]. split; [exact HD|].
    destruct Hst as [G [R [Henv [He Hstack]]]].
    destruct (ret_typed_inv _ _ _ _ He) as [r [Hn Hsub]].
    destruct (stack_cons_inv _ _ _ _ _ Hstack) as [G' [R' [Hp [Hfenv [Hk Hrest]]]]].
    destruct (ret_value_typed env G n r v Henv Hn Hv) as [Hin _].
    exists (f_R f :: G'), R'. split; [|split; assumption].
    constructor; [split; assumption | exact Hfenv].
  - (* return into a checked frame, value rejected *)
    split; [exact Hw|]. split; [exact HD | exact I].
  - (* invoke: the callee's own dependencies join the live set *)
    destruct Hst as [G [R [Henv [He Hstack]]]].
    destruct (select_method_some ms ts a body Hsel) as [Hin Had].
    pose proof Hw as [Hadm Hbodies].
    pose proof (Hbodies (a, body) Hin) as Hbody.
    unfold MethodTyped in Hbody. simpl in Hbody.
    destruct (expr_typed_own_deps (arms_of ms) _ _ _ Hbody) as [Hbt Hbd].
    split; [exact Hw|]. split; [apply Forall_app; split; assumption|].
    pose proof (in_deps_app_r D (method_deps (a, body))) as Hmono.
    exists (arm_dom a), (arm_res a).
    split; [|split].
    + destruct mode;
        [ destruct (let_proven_inv _ _ _ _ _ _ He) as [A [Hargs _]]
        | destruct (let_checked_inv _ _ _ _ _ _ He) as [A [Hargs _]] ];
        destruct (eval_args_typed_at env G args A ts Henv Hargs Hev) as [Hknown HA];
        apply pack_env_typed; assumption.
    + eapply expr_typed_by_mono; [apply in_deps_app_l | exact Hbt].
    + destruct mode.
      * (* proven: the live dependency fixes the selected result *)
        destruct (let_proven_inv _ _ _ _ _ _ He) as [A [Hargs [Hdep Hk]]].
        destruct (eval_args_typed_at env G args A ts Henv Hargs Hev) as [Hknown HA].
        destruct (deps_hold_in (arms_of ms) D A Rx HD Hdep) as [C Hproof].
        apply ST_cons with (G := G) (R' := R); simpl;
          [| exact Henv
           | exact (expr_typed_by_mono _ _ Hmono _ _ _ Hk)
           | exact (stack_typed_mono _ _ Hmono _ _ _ Hstack) ].
        intros _.
        destruct (proven_send_safe U (arms_of ms) A Rx C ts Hadm Hproof Hknown HA)
          as [a0 [Hsel0 Hres]].
        rewrite select_method_select, Hsel in Hsel0. simpl in Hsel0.
        inversion Hsel0; subst. exact Hres.
      * (* checked *)
        destruct (let_checked_inv _ _ _ _ _ _ He) as [A [Hargs Hk]].
        apply ST_cons with (G := G) (R' := R); simpl;
          [| exact Henv
           | exact (expr_typed_by_mono _ _ Hmono _ _ _ Hk)
           | exact (stack_typed_mono _ _ Hmono _ _ _ Hstack) ].
        intros Hmode. discriminate.
  - (* checked miss *)
    split; [exact Hw|]. split; [exact HD | exact I].
  - (* compatible publication: running code is typed against [D] alone *)
    destruct Hcompat as [Hok HD'].
    split; [exact Hok|]. split; [exact HD' | exact Hst].
Qed.

(* World preservation (15.2): a compatible publication keeps every
   well-typed configuration well typed. *)
Corollary publication_preserves_typing
  (ms ms' : list Method) (D : list Dep) (st : State) (stack : list Frame)
  (Rf : Region) :
  ConfigTyped (mkC ms D st stack) Rf -> Compatible D ms' ->
  ConfigTyped (mkC ms' D st stack) Rf.
Proof. intros Hty Hc. eapply preservation; [apply S_Publish; exact Hc | exact Hty]. Qed.

(* Additive publication remains available as a step of the machine. *)
Corollary additive_publish_step
  (ms ms' : list Method) (D : list Dep) (st : State) (stack : list Frame)
  (Rf : Region) :
  ConfigTyped (mkC ms D st stack) Rf -> incl ms ms' -> WorldOK ms' ->
  Step (mkC ms D st stack) (mkC ms' D st stack).
Proof.
  intros [_ [HD _]] Hincl Hok. apply S_Publish.
  exact (additive_compatible D ms ms' Hincl Hok HD).
Qed.

(* ------------------------------------------------------------------ *)
(* Progress                                                            *)
(* ------------------------------------------------------------------ *)

Definition Terminal (c : Config) : Prop :=
  (exists v, c_state c = Halted v) \/ c_state c = Failed.

(* A well-typed configuration is terminal or takes a program step in its
   current world. Publication is never needed to make progress. *)
Theorem progress (c : Config) (Rf : Region) :
  ConfigTyped c Rf ->
  Terminal c \/ exists c', Step c c' /\ c_world c' = c_world c.
Proof.
  destruct c as [ms D st stack]. intros [Hw [HD Hst]]. unfold Terminal. simpl in *.
  destruct st as [env e | v |].
  - right. destruct Hst as [G [R [Henv [He Hstack]]]].
    destruct e as [n | mode args Rx k].
    + (* return *)
      destruct (ret_typed_inv _ _ _ _ He) as [r [Hn _]].
      destruct (env_typed_nth env G Henv n r Hn) as [v [Hv _]].
      destruct stack as [|f stack].
      * exists (mkC ms D (Halted v) []). split; [|reflexivity].
        apply S_Halt. exact Hv.
      * destruct (f_mode f) eqn:Emode.
        -- exists (mkC ms D (Run (v :: f_env f) (f_k f)) stack).
           split; [|reflexivity]. apply S_ReturnProven; assumption.
        -- destruct (memb U (f_R f) v) eqn:Ememb.
           ++ exists (mkC ms D (Run (v :: f_env f) (f_k f)) stack).
              split; [|reflexivity]. apply S_ReturnChecked; assumption.
           ++ exists (mkC ms D Failed stack).
              split; [|reflexivity].
              apply S_ReturnRejected with (v := v); assumption.
    + destruct mode.
      * (* proven send: the live dependency rules out a miss *)
        destruct (let_proven_inv _ _ _ _ _ _ He) as [A [Hargs [Hdep _]]].
        destruct (eval_args_typed env G Henv args A Hargs) as [ts [Hev [Hknown HA]]].
        destruct Hw as [Hadm _].
        destruct (deps_hold_in (arms_of ms) D A Rx HD Hdep) as [C Hproof].
        destruct (proven_send_safe U (arms_of ms) A Rx C ts Hadm Hproof Hknown HA)
          as [a0 [Hsel _]].
        rewrite select_method_select in Hsel.
        destruct (select_method ms ts) as [[a body]|] eqn:Esel;
          [|simpl in Hsel; discriminate].
        exists (mkC ms (method_deps (a, body) ++ D) (Run ts body)
                  ({| f_env := env; f_k := k; f_R := Rx; f_mode := Proven |} :: stack)).
        split; [|reflexivity].
        apply S_Invoke with (a := a); eassumption.
      * (* checked send *)
        destruct (let_checked_inv _ _ _ _ _ _ He) as [A [Hargs _]].
        destruct (eval_args_typed env G Henv args A Hargs) as [ts [Hev _]].
        destruct (select_method ms ts) as [[a body]|] eqn:Esel.
        -- exists (mkC ms (method_deps (a, body) ++ D) (Run ts body)
                     ({| f_env := env; f_k := k; f_R := Rx; f_mode := Checked |} :: stack)).
           split; [|reflexivity].
           apply S_Invoke with (a := a); eassumption.
        -- exists (mkC ms D Failed stack). split; [|reflexivity].
           apply S_Miss with (ts := ts); assumption.
  - left. left. exists v. reflexivity.
  - left. right. reflexivity.
Qed.

(* ------------------------------------------------------------------ *)
(* Safety                                                              *)
(* ------------------------------------------------------------------ *)

Lemma steps_preserve_typing (c c' : Config) (Rf : Region) :
  Steps c c' -> ConfigTyped c Rf -> ConfigTyped c' Rf.
Proof.
  intros H. induction H; intros Hty; [exact Hty|].
  apply IHSteps. eapply preservation; eassumption.
Qed.

(* Every configuration reachable from a well-typed one, across any number of
   compatible publications (including removals and replacements), is
   terminal or can step. *)
Theorem region_machine_safety (c c' : Config) (Rf : Region) :
  ConfigTyped c Rf -> Steps c c' ->
  Terminal c' \/ exists c'', Step c' c'' /\ c_world c'' = c_world c'.
Proof.
  intros Hty Hsteps. eapply progress.
  eapply steps_preserve_typing; eassumption.
Qed.

(* A halted run delivers a member of the final result region. *)
Theorem halted_value_in_result (c c' : Config) (Rf : Region) (v : Tag) :
  ConfigTyped c Rf -> Steps c c' -> c_state c' = Halted v ->
  In v (u_tags U) /\ memb U Rf v = true.
Proof.
  intros Hty Hsteps Hhalt.
  destruct (steps_preserve_typing c c' Rf Hsteps Hty) as [_ [_ Hst]].
  rewrite Hhalt in Hst. exact Hst.
Qed.

(* Live dependencies hold in every reachable world: a publication can never
   invalidate a proof that running code still relies on. *)
Theorem live_deps_hold (c c' : Config) (Rf : Region) :
  ConfigTyped c Rf -> Steps c c' ->
  Forall (DepHolds (arms_of (c_world c'))) (c_deps c').
Proof.
  intros Hty Hsteps.
  destruct (steps_preserve_typing c c' Rf Hsteps Hty) as [_ [HD _]]. exact HD.
Qed.

(* Failure is entered only at a checked boundary: a checked send that misses,
   or a return into a checked frame whose value fails the result test. *)
Theorem failure_only_at_checked_boundary (c c' : Config) :
  Step c c' -> c_state c' = Failed -> c_state c <> Failed ->
  (exists env args Rx k, c_state c = Run env (ELet Checked args Rx k)) \/
  (exists env n f stack,
      c_state c = Run env (ERet n) /\
      c_stack c = f :: stack /\
      f_mode f = Checked).
Proof.
  intros Hstep.
  destruct Hstep as
    [ ms D env n v Hv
    | ms D env n v f stack Hv Hmode
    | ms D env n v f stack Hv Hmode Hmemb
    | ms D env n v f stack Hv Hmode Hmemb
    | ms D env mode args Rx k ts a body stack Hev Hsel
    | ms D env args Rx k ts stack Hev Hsel
    | ms ms' D st stack Hcompat ];
    simpl; intros Hfail Hnot; try discriminate.
  - right. exists env, n, f, stack. repeat split. exact Hmode.
  - left. exists env, args, Rx, k. reflexivity.
  - exfalso. apply Hnot. exact Hfail.
Qed.

End Machine.

(* ------------------------------------------------------------------ *)
(* Closed witness: typing is inhabited, a non-additive replacement is   *)
(* accepted, and a removal that breaks a live proof is refused          *)
(* ------------------------------------------------------------------ *)

Module MachineWitness.

  Import RegionWitness.

  Definition identity_body : Expr := ERet 0.

  Definition world : list Method :=
    [(on_animal, identity_body); (on_pet, identity_body); (on_both, identity_body)].

  Example world_ok : WorldOK U world.
  Proof.
    split; [vm_compute; reflexivity|].
    intros m Hin. simpl in Hin.
    destruct Hin as [E|[E|[E|[]]]]; subst m; unfold MethodTyped; simpl;
      (eapply T_Ret; [reflexivity | vm_compute; reflexivity]).
  Qed.

  (* let x : Animal | Pet = send(arg) in x, with arg : Animal | Pet. *)
  Definition program : Expr :=
    ELet Proven [0] (RUnion animal pet) (ERet 0).

  Definition ctx : list Region := [RUnion animal pet].

  Definition deps : list Dep := expr_deps ctx program.

  Example program_typed :
    ExprTyped U (arms_of world) ctx program (RUnion animal pet).
  Proof.
    destruct (call_checkb_call_proof U (arms_of world)
                [RUnion animal pet] (RUnion animal pet)) as [C HC];
      [vm_compute; reflexivity|].
    eapply T_LetProven with (A := [RUnion animal pet]).
    - constructor; [reflexivity | constructor].
    - exists C. exact HC.
    - eapply T_Ret; [reflexivity | vm_compute; reflexivity].
  Qed.

  (* A dog argument runs to completion through the explicit meet arm. *)
  Example dog_run_typed :
    ConfigTyped U (mkC world deps (Run [0] program) []) (RUnion animal pet).
  Proof.
    destruct (expr_typed_own_deps U (arms_of world) _ _ _ program_typed)
      as [Ht Hd].
    split; [exact world_ok|]. split; [exact Hd|]. simpl.
    exists ctx, (RUnion animal pet).
    split; [|split].
    - constructor; [|constructor]. split; [simpl; auto | vm_compute; reflexivity].
    - exact Ht.
    - apply ST_nil. vm_compute. reflexivity.
  Qed.

  Example dog_run_halts :
    Steps U (mkC world deps (Run [0] program) []) (mkC world deps (Halted 0) []).
  Proof.
    eapply Steps_step.
    { eapply S_Invoke with (ts := [0]) (a := on_both) (body := identity_body);
        vm_compute; reflexivity. }
    eapply Steps_step.
    { eapply S_ReturnProven with (v := 0); reflexivity. }
    eapply Steps_step.
    { eapply S_Halt with (v := 0). reflexivity. }
    apply Steps_refl.
  Qed.

  (* Replacement: the meet arm is swapped for one with the same domain and an
     equivalent result region. The new world is not a superset of the old. *)
  Definition on_both_alt :=
    {| arm_id := 2; arm_dom := [RInter animal pet]; arm_res := RInter animal pet |}.

  Definition world_replaced : list Method :=
    [(on_animal, identity_body); (on_pet, identity_body); (on_both_alt, identity_body)].

  Example replacement_not_additive : ~ incl world world_replaced.
  Proof.
    intros H.
    specialize (H (on_both, identity_body) ltac:(simpl; auto)).
    simpl in H. destruct H as [E|[E|[E|[]]]]; inversion E.
  Qed.

  Example world_replaced_ok : WorldOK U world_replaced.
  Proof.
    split; [vm_compute; reflexivity|].
    intros m Hin. simpl in Hin.
    destruct Hin as [E|[E|[E|[]]]]; subst m; unfold MethodTyped; simpl;
      (eapply T_Ret; [reflexivity | vm_compute; reflexivity]).
  Qed.

  Example replacement_compatible : Compatible U deps world_replaced.
  Proof.
    apply (proj1 (deps_compatibleb_reflect U deps world_replaced
                    (proj2 world_replaced_ok))).
    vm_compute. reflexivity.
  Qed.

  (* Publishing the replacement before the send still runs the dog through
     the (new) meet arm to a value in the caller result. *)
  Example dog_run_across_replacement :
    Steps U (mkC world deps (Run [0] program) [])
            (mkC world_replaced deps (Halted 0) []).
  Proof.
    eapply Steps_step; [apply S_Publish; exact replacement_compatible|].
    eapply Steps_step.
    { eapply S_Invoke with (ts := [0]) (a := on_both_alt) (body := identity_body);
        vm_compute; reflexivity. }
    eapply Steps_step.
    { eapply S_ReturnProven with (v := 0); reflexivity. }
    eapply Steps_step.
    { eapply S_Halt with (v := 0). reflexivity. }
    apply Steps_refl.
  Qed.

  (* Removal: dropping every arm but [on_animal] is an admitted world, yet the
     live proof for Animal | Pet no longer holds, so publication is refused. *)
  Definition world_removed : list Method := [(on_animal, identity_body)].

  Example world_removed_ok : WorldOK U world_removed.
  Proof.
    split; [vm_compute; reflexivity|].
    intros m Hin. simpl in Hin.
    destruct Hin as [E|[]]; subst m; unfold MethodTyped; simpl;
      (eapply T_Ret; [reflexivity | vm_compute; reflexivity]).
  Qed.

  Example removal_refused : ~ Compatible U deps world_removed.
  Proof.
    intros H.
    apply (proj2 (deps_compatibleb_reflect U deps world_removed
                    (proj2 world_removed_ok))) in H.
    vm_compute in H. discriminate.
  Qed.

  (* The refusal is necessary: in that world the robot, a pet that is not an
     animal, would make the proven send miss. *)
  Example removal_would_miss : select_method U world_removed [2] = None.
  Proof. vm_compute. reflexivity. Qed.

End MachineWitness.
