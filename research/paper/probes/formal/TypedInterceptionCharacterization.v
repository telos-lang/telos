(**
  TI-N1 / TI-N2 / TI-N3: the site-only failure, its finite-join
  characterization, and the index-precision theorem.

  Status: CHECKED_PROOF once compiled by gate-p3.sh and audited by
  audit_p3.py (no axioms, no admits; every result is closed under the global
  context, section premises are discharged as ordinary hypotheses).

  Layout:

  * [JoinBoundary] (TI-N2) works over an abstract subtype preorder with a
    finite least-upper-bound operator and a result map [F].  It proves:
      - arm-indexed authority is always inside the armwise envelope;
      - for monotone [F], the armwise envelope is always below [F (join Rs)];
      - exact-join caller: site-only authority is safe iff [F] preserves the
        route-derived finite join;
      - any caller upper bound: site-only safety forces join preservation, so
        a join-breaking [F] defeats every site-only rule, however the caller
        result is chosen.
    It does NOT claim a general lattice-homomorphism result: the join is the
    finite join of one route family's branch results.

  * [SemanticWitness] connects the order-level statement to values: a value
    inhabiting [F site] but not the armwise envelope refutes site-only safety
    whenever subtyping is sound for the denotation.

  * [IndexPrecision] (TI-N3) states what "must be indexed by the arm" means.
    For any index [I] over runtime arms with static authority [B (I a)], branch
    soundness ([B (I a) <: F (R a)]) plus full branch authority
    ([F (R a) <: B (I a)]) force [I a = I b -> F (R a) ~ F (R b)].  Arm
    identity is the canonical index meeting both; a constant (site-only)
    index meets both only when every mapped branch result is equivalent.
    Escape hatches outside the theorem's hypotheses are named in the
    manuscript: restricting [F] to the join-preserving fragment, dynamic result
    checks, or giving the handler a common lower bound (losing full authority).

  * [DualInstance] (TI-N1) is a closed concrete model: values are atoms and
    pairs, types are value predicates, [F] is the covariant repeated-product
    [Dual T = T * T].  [F] is monotone, the source route family
    [build(Expr) -> ExprOut], [build(Stmt) -> StmtOut] is route-result
    monotone, so is the mapped family, and the mixed pair
    [(exprOut, stmtOut)] inhabits [Dual (ExprOut | StmtOut)] but not
    [Dual ExprOut | Dual StmtOut].  Unlike TypedInterceptionNegative.v, the
    mixed value is derived from [F], not listed by hand.
*)

From Coq Require Import List.
Import ListNotations.

(* ------------------------------------------------------------------ *)
(** * TI-N2: finite-join characterization *)

Section JoinBoundary.

Context {Ty : Type}.

Variable sub : Ty -> Ty -> Prop.
Hypothesis sub_refl : forall t, sub t t.
Hypothesis sub_trans : forall a b c, sub a b -> sub b c -> sub a c.

(** Finite least upper bound of a route family's branch results. *)
Variable join : list Ty -> Ty.
Hypothesis join_upper :
  forall rs r, In r rs -> sub r (join rs).
Hypothesis join_least :
  forall rs u, (forall r, In r rs -> sub r u) -> sub (join rs) u.

(** The result map of a result-only transformation. *)
Variable F : Ty -> Ty.

Definition Monotone : Prop :=
  forall a b, sub a b -> sub (F a) (F b).

Definition equiv (a b : Ty) : Prop := sub a b /\ sub b a.

(** Semantic transformed caller envelope: join of armwise mapped results. *)
Definition armwise_envelope (rs : list Ty) : Ty :=
  join (map F rs).

(** A static caller result covering every branch result. *)
Definition SiteUpperBound (site : Ty) (rs : list Ty) : Prop :=
  forall r, In r rs -> sub r site.

(** Site-only rule: the handler may return anything of type [F site]. *)
Definition SiteOnlySafe (site : Ty) (rs : list Ty) : Prop :=
  sub (F site) (armwise_envelope rs).

(** [F] preserves this route-derived finite join. *)
Definition PreservesJoin (rs : list Ty) : Prop :=
  equiv (F (join rs)) (armwise_envelope rs).

Lemma join_is_upper_bound :
  forall rs, SiteUpperBound (join rs) rs.
Proof.
  intros rs r Hin.
  apply join_upper.
  exact Hin.
Qed.

Lemma upper_bound_above_join :
  forall site rs,
    SiteUpperBound site rs ->
    sub (join rs) site.
Proof.
  intros site rs Hbound.
  apply join_least.
  exact Hbound.
Qed.

(** Arm-indexed authority [F (R a)] is always inside the caller envelope.
    No monotonicity or join preservation is needed. *)
Theorem arm_indexed_always_safe :
  forall rs r,
    In r rs ->
    sub (F r) (armwise_envelope rs).
Proof.
  intros rs r Hin.
  unfold armwise_envelope.
  apply join_upper.
  apply in_map.
  exact Hin.
Qed.

(** For monotone [F], the armwise envelope never exceeds [F (join Rs)]. *)
Lemma armwise_envelope_below_mapped_join :
  Monotone ->
  forall rs,
    sub (armwise_envelope rs) (F (join rs)).
Proof.
  intros Hmono rs.
  unfold armwise_envelope.
  apply join_least.
  intros mapped Hin.
  apply in_map_iff in Hin as [r [Hmapped Hin]].
  subst mapped.
  apply Hmono.
  apply join_upper.
  exact Hin.
Qed.

(** TI-N2, exact-join specialization. *)
Theorem site_only_safe_iff_preserves_join :
  Monotone ->
  forall rs,
    SiteOnlySafe (join rs) rs <-> PreservesJoin rs.
Proof.
  intros Hmono rs.
  unfold SiteOnlySafe, PreservesJoin, equiv.
  split.
  - intros Hsafe.
    split.
    + exact Hsafe.
    + apply armwise_envelope_below_mapped_join.
      exact Hmono.
  - intros [Hsafe _].
    exact Hsafe.
Qed.

(** TI-N2, general caller upper bound: a safe site-only rule at any static
    caller result forces join preservation and pins [F site] to the envelope. *)
Theorem site_only_safe_at_upper_bound_forces_join :
  Monotone ->
  forall site rs,
    SiteUpperBound site rs ->
    SiteOnlySafe site rs ->
    PreservesJoin rs /\ equiv (F site) (armwise_envelope rs).
Proof.
  intros Hmono site rs Hbound Hsafe.
  pose proof (upper_bound_above_join site rs Hbound) as HjoinSite.
  pose proof (Hmono _ _ HjoinSite) as HmappedJoinSite.
  pose proof (armwise_envelope_below_mapped_join Hmono rs) as HenvJoin.
  unfold SiteOnlySafe in Hsafe.
  split.
  - split.
    + eapply sub_trans.
      * exact HmappedJoinSite.
      * exact Hsafe.
    + exact HenvJoin.
  - split.
    + exact Hsafe.
    + eapply sub_trans.
      * exact HenvJoin.
      * exact HmappedJoinSite.
Qed.

(** Contrapositive form used by the manuscript: a join-breaking [F] defeats
    every site-only rule over that route family. *)
Corollary join_failure_defeats_every_site_only_rule :
  Monotone ->
  forall rs,
    ~ PreservesJoin rs ->
    forall site,
      SiteUpperBound site rs ->
      ~ SiteOnlySafe site rs.
Proof.
  intros Hmono rs Hbreak site Hbound Hsafe.
  apply Hbreak.
  exact
    (proj1
      (site_only_safe_at_upper_bound_forces_join
        Hmono site rs Hbound Hsafe)).
Qed.

(** Handler-rule view.  A handler rule assigns static result authority to
    each runtime branch; it is caller-safe when every authority lies inside
    the armwise envelope. *)
Definition CallerSafeRule (rs : list Ty) (authority : Ty -> Ty) : Prop :=
  forall r, In r rs -> sub (authority r) (armwise_envelope rs).

Theorem arm_indexed_rule_caller_safe :
  forall rs, CallerSafeRule rs F.
Proof.
  intros rs r Hin.
  apply arm_indexed_always_safe.
  exact Hin.
Qed.

Theorem site_only_rule_caller_safe_iff :
  forall site rs,
    rs <> [] ->
    CallerSafeRule rs (fun _ => F site) <-> SiteOnlySafe site rs.
Proof.
  intros site rs Hnonempty.
  unfold CallerSafeRule, SiteOnlySafe.
  split.
  - intros Hrule.
    destruct rs as [| r rest].
    + contradiction Hnonempty.
      reflexivity.
    + apply (Hrule r).
      left.
      reflexivity.
  - intros Hsafe r Hin.
    exact Hsafe.
Qed.

End JoinBoundary.

(* ------------------------------------------------------------------ *)
(** * Semantic witness: a value refutes site-only safety *)

Section SemanticWitness.

Context {Ty Value : Type}.

Variable sub : Ty -> Ty -> Prop.
Variable denotes : Value -> Ty -> Prop.

(** Subtyping is sound for the denotation. *)
Hypothesis sub_sound :
  forall a b v, sub a b -> denotes v a -> denotes v b.

Variable join : list Ty -> Ty.
Variable F : Ty -> Ty.

Theorem mixed_value_refutes_site_only_safety :
  forall site rs v,
    denotes v (F site) ->
    ~ denotes v (armwise_envelope join F rs) ->
    ~ SiteOnlySafe sub join F site rs.
Proof.
  intros site rs v Hin Hout Hsafe.
  apply Hout.
  eapply sub_sound.
  - exact Hsafe.
  - exact Hin.
Qed.

End SemanticWitness.

(* ------------------------------------------------------------------ *)
(** * TI-N3: index precision *)

Section IndexPrecision.

Context {Ty Arm Index : Type}.

Variable sub : Ty -> Ty -> Prop.
Hypothesis sub_trans : forall a b c, sub a b -> sub b c -> sub a c.

Variable F : Ty -> Ty.
Variable arm_result : Arm -> Ty.

(** A fully static handler indexing scheme. *)
Variable index : Arm -> Index.
Variable authority : Index -> Ty.

(** Branch soundness: the handler can never exceed the selected arm's mapped
    result contract (needed when the handler result is consumed at the
    selected arm's contract, e.g. as the inner Site of a stack). *)
Definition BranchSound : Prop :=
  forall a, sub (authority (index a)) (F (arm_result a)).

(** Full authority: the handler may return anything the selected arm's mapped
    contract admits (no loss of branch-specific transformer power). *)
Definition FullAuthority : Prop :=
  forall a, sub (F (arm_result a)) (authority (index a)).

Theorem index_must_separate_mapped_results :
  BranchSound ->
  FullAuthority ->
  forall a b,
    index a = index b ->
    sub (F (arm_result a)) (F (arm_result b)) /\
    sub (F (arm_result b)) (F (arm_result a)).
Proof.
  intros Hsound Hfull a b Hsame.
  split.
  - eapply sub_trans.
    + apply Hfull.
    + rewrite Hsame.
      apply Hsound.
  - eapply sub_trans.
    + apply Hfull.
    + rewrite <- Hsame.
      apply Hsound.
Qed.

End IndexPrecision.

Section ArmIndexCanonical.

Context {Ty Arm : Type}.

Variable sub : Ty -> Ty -> Prop.
Hypothesis sub_refl : forall t, sub t t.
Hypothesis sub_trans : forall a b c, sub a b -> sub b c -> sub a c.

Variable F : Ty -> Ty.
Variable arm_result : Arm -> Ty.

(** Arm identity with authority [F (R a)] meets both requirements. *)
Theorem arm_identity_index_is_sound_and_full :
  BranchSound sub F arm_result (fun a => a) (fun a => F (arm_result a)) /\
  FullAuthority sub F arm_result (fun a => a) (fun a => F (arm_result a)).
Proof.
  split; intros a; apply sub_refl.
Qed.

(** A constant (site-only) index meets both only when all mapped branch
    results are equivalent. *)
Corollary constant_index_collapses_mapped_results :
  forall (site_authority : Ty),
    BranchSound sub F arm_result (fun _ => tt) (fun _ => site_authority) ->
    FullAuthority sub F arm_result (fun _ => tt) (fun _ => site_authority) ->
    forall a b,
      sub (F (arm_result a)) (F (arm_result b)).
Proof.
  intros site_authority Hsound Hfull a b.
  exact
    (proj1
      (index_must_separate_mapped_results
        sub sub_trans F arm_result
        (fun _ => tt) (fun _ => site_authority)
        Hsound Hfull a b eq_refl)).
Qed.

End ArmIndexCanonical.

(* ------------------------------------------------------------------ *)
(** * TI-N1: closed concrete witness, F = Dual *)

Module DualInstance.

Inductive Value : Type :=
| VExpr
| VStmt
| VExprOut
| VStmtOut
| VPair : Value -> Value -> Value.

Definition Ty := Value -> Prop.

Definition sub (a b : Ty) : Prop := forall v, a v -> b v.

Definition join (rs : list Ty) : Ty :=
  fun v => exists r, In r rs /\ r v.

(** [Dual T = T * T]: covariant, repeated parameter. *)
Definition Dual (t : Ty) : Ty :=
  fun v => exists x y, v = VPair x y /\ t x /\ t y.

Definition ExprT : Ty := fun v => v = VExpr.
Definition StmtT : Ty := fun v => v = VStmt.
Definition ExprOut : Ty := fun v => v = VExprOut.
Definition StmtOut : Ty := fun v => v = VStmtOut.

Lemma sub_refl : forall t, sub t t.
Proof. intros t v H. exact H. Qed.

Lemma sub_trans : forall a b c, sub a b -> sub b c -> sub a c.
Proof. intros a b c Hab Hbc v H. apply Hbc. apply Hab. exact H. Qed.

Lemma join_upper : forall rs r, In r rs -> sub r (join rs).
Proof. intros rs r Hin v H. exists r. split; assumption. Qed.

Lemma join_least :
  forall rs u, (forall r, In r rs -> sub r u) -> sub (join rs) u.
Proof.
  intros rs u Hall v [r [Hin H]].
  exact (Hall r Hin v H).
Qed.

Lemma dual_monotone : Monotone sub Dual.
Proof.
  intros a b Hab v [x [y [Hv [Hx Hy]]]].
  exists x, y.
  repeat split.
  - exact Hv.
  - apply Hab. exact Hx.
  - apply Hab. exact Hy.
Qed.

(** Single-parameter route arms: [build(param) -> result]. *)
Record RouteArm : Type := {
  arm_param : Ty;
  arm_res : Ty;
}.

Definition RouteResultMonotone (arms : list RouteArm) : Prop :=
  forall a b,
    In a arms ->
    In b arms ->
    sub (arm_param a) (arm_param b) ->
    sub (arm_res a) (arm_res b).

Definition map_arm (f : Ty -> Ty) (a : RouteArm) : RouteArm :=
  {| arm_param := arm_param a; arm_res := f (arm_res a) |}.

(** Generic: a monotone result map preserves route-result monotonicity, so
    the mapped family is admitted whenever the source family is. *)
Lemma map_preserves_route_monotone :
  forall f arms,
    Monotone sub f ->
    RouteResultMonotone arms ->
    RouteResultMonotone (map (map_arm f) arms).
Proof.
  intros f arms Hf Harms a' b' Ha' Hb' Hparams.
  apply in_map_iff in Ha' as [a [Ha Hain]].
  apply in_map_iff in Hb' as [b [Hb Hbin]].
  subst a' b'.
  simpl in *.
  apply Hf.
  apply Harms; assumption.
Qed.

Definition build_expr : RouteArm :=
  {| arm_param := ExprT; arm_res := ExprOut |}.
Definition build_stmt : RouteArm :=
  {| arm_param := StmtT; arm_res := StmtOut |}.

Definition builder_arms : list RouteArm := [build_expr; build_stmt].

Lemma expr_not_below_stmt : ~ sub ExprT StmtT.
Proof.
  intros H.
  specialize (H VExpr eq_refl).
  discriminate H.
Qed.

Lemma stmt_not_below_expr : ~ sub StmtT ExprT.
Proof.
  intros H.
  specialize (H VStmt eq_refl).
  discriminate H.
Qed.

Theorem builder_family_admitted : RouteResultMonotone builder_arms.
Proof.
  intros a b Ha Hb Hparams.
  simpl in Ha, Hb.
  destruct Ha as [Ha | [Ha | []]];
    destruct Hb as [Hb | [Hb | []]];
    subst a b; simpl in *.
  - apply sub_refl.
  - contradiction (expr_not_below_stmt Hparams).
  - contradiction (stmt_not_below_expr Hparams).
  - apply sub_refl.
Qed.

Theorem mapped_builder_family_admitted :
  RouteResultMonotone (map (map_arm Dual) builder_arms).
Proof.
  apply map_preserves_route_monotone.
  - exact dual_monotone.
  - exact builder_family_admitted.
Qed.

Definition branch_results : list Ty := [ExprOut; StmtOut].

Definition mixed : Value := VPair VExprOut VStmtOut.

Lemma mixed_in_site_image : Dual (join branch_results) mixed.
Proof.
  exists VExprOut, VStmtOut.
  repeat split.
  - exists ExprOut. split.
    + left. reflexivity.
    + reflexivity.
  - exists StmtOut. split.
    + right. left. reflexivity.
    + reflexivity.
Qed.

Lemma mixed_not_in_armwise_envelope :
  ~ armwise_envelope join Dual branch_results mixed.
Proof.
  intros [r [Hin Hr]].
  simpl in Hin.
  destruct Hin as [Hr' | [Hr' | []]]; subst r;
    destruct Hr as [x [y [Hpair [Hx Hy]]]];
    unfold mixed in Hpair;
    inversion Hpair; subst x y.
  - discriminate Hy.
  - discriminate Hx.
Qed.

(** TI-N1: the site-only rule at the exact-join caller result is unsound for
    an admitted source family whose mapped family is also admitted. *)
Theorem dual_site_only_unsound :
  RouteResultMonotone builder_arms /\
  RouteResultMonotone (map (map_arm Dual) builder_arms) /\
  (exists v,
     Dual (join branch_results) v /\
     ~ armwise_envelope join Dual branch_results v) /\
  ~ SiteOnlySafe sub join Dual (join branch_results) branch_results.
Proof.
  split; [exact builder_family_admitted |].
  split; [exact mapped_builder_family_admitted |].
  split.
  - exists mixed.
    split.
    + exact mixed_in_site_image.
    + exact mixed_not_in_armwise_envelope.
  - eapply mixed_value_refutes_site_only_safety
      with (denotes := fun v (t : Ty) => t v).
    + intros a b v Hab Hv. exact (Hab v Hv).
    + exact mixed_in_site_image.
    + exact mixed_not_in_armwise_envelope.
Qed.

(** Dual breaks the builder join, so every site-only rule over this family is
    unsound, whatever static caller upper bound is chosen. *)
Corollary dual_defeats_every_site_only_rule :
  forall site,
    SiteUpperBound sub site branch_results ->
    ~ SiteOnlySafe sub join Dual site branch_results.
Proof.
  intros site Hbound.
  apply (join_failure_defeats_every_site_only_rule
           sub sub_trans join join_upper join_least Dual dual_monotone).
  - intros [Hsafe _].
    apply mixed_not_in_armwise_envelope.
    apply Hsafe.
    exact mixed_in_site_image.
  - exact Hbound.
Qed.

(** Arm-indexed authority is safe on the same family. *)
Corollary dual_arm_indexed_safe :
  forall r,
    In r branch_results ->
    sub (Dual r) (armwise_envelope join Dual branch_results).
Proof.
  intros r Hin.
  apply (arm_indexed_always_safe sub join join_upper Dual).
  exact Hin.
Qed.

(** Join-preserving control: the identity map preserves the builder join, so
    site-only authority is safe there (the boundary is tight). *)
Corollary identity_map_site_only_safe :
  SiteOnlySafe sub join (fun t => t) (join branch_results) branch_results.
Proof.
  intros v [r [Hin Hr]].
  exists r.
  split.
  - rewrite map_id. exact Hin.
  - exact Hr.
Qed.

End DualInstance.
