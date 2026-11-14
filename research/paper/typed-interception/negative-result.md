# Negative result: why caller-site-only transformers fail

## Statement

Let one statically typed call site cover a finite family of runtime-selected arms with result types \(R_1,\ldots,R_n\). When the static result is exactly their finite join,

\[
R_S = \bigvee_i R_i,
\]

an armwise result mapping produces transformed Arm results `F(R_i)`. Their exact semantic result envelope is

\[
R_T = \bigvee_i F(R_i).
\]

A hypothetical caller-site-only transformer is instead allowed to return \(F(R_S)\). For that handler type to be valid regardless of which transformed Arm is selected, preservation therefore requires:

\[
F\left(\bigvee_i R_i\right) <: \bigvee_i F(R_i).
\]

If that inclusion fails, a handler can construct a value legal at its Site-derived return type but outside the selected transformed Arm contract and outside the exact armwise semantic envelope. If the concrete caller Result is represented exactly by that envelope, the value is also outside the caller's static Result. If the compiler deliberately chooses a broader safe caller Result, the selected-Arm violation remains even though caller packaging alone may not expose it.

## Why monotonicity does not save the rule

Assume \(F\) is monotone. Since every branch result satisfies \(R_i <: \bigvee_j R_j\), monotonicity gives \(F(R_i) <: F(\bigvee_j R_j)\). Taking the finite join yields the opposite inclusion:

\[
\bigvee_i F(R_i) <: F\left(\bigvee_i R_i\right).
\]

Thus, when the static result is the exact finite join, caller-site-only safety requires equality up to subtype equivalence. This is a **join-preservation** boundary, not merely a monotonicity boundary.

## Important qualification: semantic envelope versus concrete caller packaging

The join above is the exact armwise semantic envelope, not necessarily the concrete nominal/structural Result type chosen by the compiler for the caller. A concrete caller Result `C` is preservation-safe when every armwise mapped result is below `C`. It may therefore be broader than the exact envelope.

This does **not** make Site-only handler typing sound. The handler still executes for one actual selected Arm and must return within that Arm's mapped result. The P3 repair is Arm-indexed handler typing; exact caller-result packaging is a separate precision question.

## Important qualification: upper bound versus exact join

Telos may sometimes represent a caller result by a declared upper bound wider than the exact join of currently selected arm results. If \(\bigvee_i R_i <: R_S\), the necessary site-only condition remains:

\[
F(R_S) <: \bigvee_i F(R_i).
\]

That condition is stronger than finite-join preservation. The paper should state the join characterization only for the exact route-derived-join fragment, while stating the general negative result as the inclusion above.

## Canonical admitted witness

The shared model now contains a canonical two-branch fixture:

- abstract argument bound: `Node`;
- exact runtime inhabitants in the modeled call domain: `Expr` and `Stmt`;
- source arms: `Node -> Result`, `Expr -> ExprId`, `Stmt -> StmtId`;
- source covariance: `ExprId <: Result` and `StmtId <: Result`;
- mapped results: `Result -> BoxResult`, `ExprId -> BoxExprId`, `StmtId -> BoxStmtId`;
- mapped covariance: `BoxExprId <: BoxResult` and `BoxStmtId <: BoxResult`.

`Node` is deliberately not an exact runtime inhabitant in the finite fixture. Every exact call in the static domain therefore selects either the `Expr` or `Stmt` arm. The broad arm still makes the source route and static result bound explicit.

The mapped route is admitted by the same result-monotonicity discipline. The denotation of `BoxResult`, however, includes `box-expr`, `box-stmt`, and `box-mixed`, while the two selected branch images contain only `box-expr` and `box-stmt`. A site-only handler may return `box-mixed`; no selected mapped branch permits that result. A precise caller envelope rejects it as well. A broader safe caller Result may contain it, but that does not change the selected-Arm violation.

## Why this is stronger than an invariant-container example

An invariant `List<T>`-style transform can already violate mapped-route monotonicity. In that case Telos rejects the mapped surface before interception, so the example proves the wrong failure.

The canonical fixture separates the obligations:

1. source route formation succeeds;
2. armwise mapped route formation succeeds;
3. every runtime branch has a unique corresponding mapped arm;
4. the broad mapped site result still has an inhabitant outside the armwise caller union.

That directly targets caller-site-only interception.

## Positive boundary control

A control transform whose joined-site image is exactly the union of branch images has no `box-mixed` witness. This does not argue that Site-only typing is the preferred design; it verifies that the negative theorem identifies a semantic boundary rather than declaring all transformations unsafe.

## Mechanization requirements

The formal artifact should establish separately:

1. a concrete witness theorem;
2. branch-to-site monotonicity of the witness transform;
3. exclusion of the witness from the armwise mapped join;
4. a positive join-preserving control;
5. the general safety inclusion for arbitrary finite branch families;
6. the exact-join characterization under explicit monotonicity assumptions.

The current seed is `../probes/formal/TypedInterceptionNegative.v` and remains unexecuted.

## Production relevance gate

The abstract witness is not the final systems evidence. The evaluation must demonstrate a Telos-expressible mapped surface with the same semantic shape and no unchecked cast, `Dynamic` escape, or manual overload enumeration. If Telos cannot express such a transform, the theoretical theorem remains valid but the practical systems claim must be narrowed.
