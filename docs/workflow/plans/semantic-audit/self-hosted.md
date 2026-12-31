# Self-hosted analysis and inference

[Audit index](README.md) · [Reproduction](evidence/README.md) · [Test coverage](coverage.md)

## What can run

A direct offline `archon check` of the library and a separate consumer run
both exited 65 on the current build. Their [diagnostics](evidence/package.txt)
were byte-for-byte identical. The first failure was
`error[match.coverage-blocked]: match analysis could not establish executable coverage`
at `telos-semantic/src/checking/context.telos:153:5` in the package copy.
Neither run reached consumer execution.

| Diagnostics | First producer to inspect | What the source establishes |
|---|---|---|
| Four coverage failures at [context.telos](../../../../packages/telos-semantic/src/checking/context.telos#L153) lines 153, 162, 186 and 244 | Types of the match subjects | The checker uses `_arena.item`, `.pattern` and `.expr`. The [parser arena](../../../../packages/telos-parser/src/syntax/arena.telos#L97) overloads `get` and returns a [SyntaxNode](../../../../packages/telos-parser/src/syntax/identity.telos#L24) with a value and span. |
| Two coverage failures at [session.telos](../../../../packages/telos-semantic/src/session.telos#L576) lines 578 and 582 | Row lookup before the tail matches | The session calls `_store.row`. [TypeStore](../../../../packages/telos-semantic/src/types/store.telos#L111) supplies `getRow`, which [the relation engine](../../../../packages/telos-semantic/src/types/derive.telos#L994) already uses. |
| `type.generic.inference_conflict` and `type.generic.underconstrained` at [alias_template.telos](../../../../packages/telos-semantic/src/types/alias_template.telos#L182) lines 182 and 183 | Contextual types flowing through `ready.get(...).map(...).unwrapOr(...)` | The compiler reports conflicting constraints at the mapping expression and missing evidence at `Analysis::Blocked`. The receipt does not identify which producer first lost the type. |

The first two rows show API discrepancies adjacent to coverage failures.
Confirm the subject type at the coverage boundary before attributing all six
to one cause. The last two diagnostics came from the compiler checking Telos
source. They give no evidence about the execution of the library's solver.

### Independent observations

[The extractor](evidence/isolate.py) runs the package's type store, term
translation, solver and overload resolver in a single module. The first
run supplies only reflexivity, top, bottom and two negative cases. A second
run includes the real relation evaluator, proof arena, query runtime and
environment-aware session methods. Both use a small host in place of the
whole library. No test needs a hierarchy or conformance search. The first
19 lines of the [small run](evidence/isolated.txt) and
[engine run](evidence/engine.txt) agree exactly.

This establishes behavior of the extracted functions on explicit inputs.
The functioning compiler and VM execute them. Full library integration,
the exported facade, the parser-to-body path and source-free artifacts
remain unqualified.

## SA-06. The solver returns unequal bindings for equal variables

Assert `Any <: X`, `Y <: Never` and `X == Y`.
Transitivity would require `Any <: Never`, which the session refutes on
line 1. The solver returns `Solved` with `X = Any` and `Y = Never` on
lines 2–5. Moving equality to the front gives `Failed` on line 6. The
contradiction violates [T1009 and T1034](../../../spec/lang/typing/type/type.inference-solver.md).
T1013 and T1016 explain the joint bound obligation.

1. [Bound collection](../../../../packages/telos-semantic/src/inference/solver.telos#L264)
   stores the lower bound against X and the upper bound against Y.
2. [Unification](../../../../packages/telos-semantic/src/inference/solver.telos#L99)
   records X → Y. The [solve loop](../../../../packages/telos-semantic/src/inference/solver.telos#L352)
   retains no equality obligation.
3. [Commitment](../../../../packages/telos-semantic/src/inference/solver.telos#L377)
   resolves X to an unbound variable, discards its identity, then looks up
   X's original lower bound. Inserting X → Any replaces X → Y. The next
   iteration commits Y → Never.
4. [Verification](../../../../packages/telos-semantic/src/inference/solver.telos#L418)
   checks two true propositions, `Any <: Any` and `Never <: Never`. It
   checks delayed subtyping and conformance too. It never checks the
   equality against the final substitution.

The result needs only reflexivity to slip through. More powerful subtype
reasoning alone cannot stop it. Require every original equality, bound
and obligation to hold after substitution. Check both orientations of the
alias, all permutations and a satisfiable case where both bounds force
the same type. Distinguish contradictory from underconstrained failures.

## SA-07. The first lower bound determines whether a solution exists

In lines 7–8 the library fails on
`Atom <: X` followed by `Any <: X`. Reversing the constraints gives
`X = Any`, satisfying both. This case contains no equality. The
[same commitment loop](../../../../packages/telos-semantic/src/inference/solver.telos#L383)
selects the first lower bound and falls back to the first upper bound.
When it selects Atom, later verification correctly rejects `Any <: Atom`.
It never considers the join. [T1014 and T1034](../../../spec/lang/typing/type/type.inference-solver.md)
apply even if the implementation supports only joins that coincide with
an existing bound.

The [existing lower-bound test](../../../../packages/telos-semantic/tests/inference_test.telos#L245)
requires failure for `Sub` and `Other`. That different example needs review
against the declared inference fragment before anyone treats it as a
general oracle. Include comparable bounds, unrelated bounds, upper bounds
and a genuine contradiction as distinct cases.

### Rust controls for SA-06 and SA-07

The [Rust witness](evidence/inference.rs) tests the corresponding public
inference API. All six permutations of the contradiction returned
`Conflicting`. With Unit as both bounds, all six returned Unit for both
variables. Both orders of Unit and Any chose Any. Both orders of
`exact(1)` and Unit chose the same non-top type admitting both lowers.
See the [16 outcomes](evidence/inference.txt), [bound aggregation](../../../../telos-semantic/src/checker/inference.rs#L3535)
and [representative lookup](../../../../telos-semantic/src/checker/inference.rs#L3685).
This comparison covers these constraint shapes only. The package uses a
nominal Atom in the comparable pair, while the Rust probe uses Unit.

## SA-08. Generic call checking forgets the callback label

The driver compares a positional callback and one
whose external label is `to`. Both take and return Atom. Direct subtyping
blocks on the differing label. The generic function takes a type parameter
and the callback and returns that type parameter. Passing Atom and the
positional callback instantiates the call for either signature. Lines 9–13
also show that a round trip of the labeled type through solver terms
returns exactly the positional type.

- [Term translation](../../../../packages/telos-semantic/src/inference/term.telos#L46)
  keeps parameter types and result. The callable term has no label or rest
  lane. The unlabeled Tuple case similarly omits remainders.
- [Materialization](../../../../packages/telos-semantic/src/inference/solver.telos#L238)
  calls [the positional constructor](../../../../packages/telos-semantic/src/types/store.telos#L254).
  [Instantiation](../../../../packages/telos-semantic/src/inference/solver.telos#L521)
  checks the translated obligation and returns the materialized result.
- [Direct comparison](../../../../packages/telos-semantic/src/types/derive.telos#L553)
  explicitly blocks variadic or differently labeled parameters. The
  [function registry](../../../spec/lang/typing/type/type.function.md#L298)
  reserves detailed compatibility rules. The demonstrable error is
  upgrading an unsupported distinction to success by losing information.
  The witness makes no assumption that every label mismatch must refute.

Require a lossless round trip for closed terms and check each original
parameter after substitution. Repeat with a rest lane, a typed Tuple
remainder and a type variable nested inside a shape. Those variants still
need their own call witnesses.

## SA-09. A blocked competitor disappears from overload selection

Lines 14–19 exercise
[resolveOverload](../../../../packages/telos-semantic/src/checking/context.telos#L25)
with argument Atom. Candidate 1 accepts Any. Candidate 2 needs a parameter
whose relation to Atom is unresolved. The candidate list and each
relation result are independently observable.

| Candidates | Result |
|---|---|
| 1 | Resolved 1 |
| 2 | NoMatch |
| 1, 2 or 2, 1 | Resolved 1 |
| 1 and a second known match | Ambiguous |

The resolver has three result variants. A wildcard arm handles both
`Blocked` and `Refuted` by dropping the candidate. Its caller can
[record the winner](../../../../packages/telos-semantic/src/checking/context.telos#L247)
as a checked call. A candidate with no failed requirement and an open one
can still apply. [T1004–T1005](../../../spec/lang/typing/type/type.inference-solver.md)
explain why uncertainty cannot settle that question. A proven mismatch in
a separate necessary argument would exclude the candidate. Test that
control as well. This witness exercises the package helper. It establishes
no failure of Rust dispatch or VM arm selection.

## SA-10. Body products can record an expected type without support

The library build blocks an executable check. In the source,
[BodyChecker.checkExpr](../../../../packages/telos-semantic/src/checking/context.telos#L181)
returns the supplied expectation for any literal and for an unresolved
name. Otherwise those paths fall back to Dynamic. A literal checked against
Never is a discriminating case. The [call fallback](../../../../packages/telos-semantic/src/checking/context.telos#L267)
reads a callable result without checking argument types against the shape.
[Argument collection](../../../../packages/telos-semantic/src/checking/context.telos#L136)
also drops label and expansion information. The [common exit](../../../../packages/telos-semantic/src/checking/context.telos#L382)
records a type even for the unsupported fallback. The checker has no call
to [addDiagnostic](../../../../packages/telos-semantic/src/checking/product.telos#L45)
on these paths.

Name lookup deserves a separate check. The parser's [name expression](../../../../packages/telos-parser/src/syntax/expressions.telos#L31)
carries a [TokenIndex](../../../../packages/telos-parser/src/source.telos#L7).
The checker uses `tok.raw.toString` at binding and use sites. Two occurrences
of a spelling have distinct positions. The [symbol index](../../../../packages/telos-semantic/src/symbol/index.telos#L195)
retrieves token text from span and source.

The [current checker test](../../../../packages/telos-semantic/tests/checking_query_parity_test.telos#L65)
asserts an empty initial product, then calls the overload helper directly.
Once the library builds, run actual parsed bodies with a local use, a shadow,
an unknown name, an impossible literal expectation and a wrong-arity call.
Inspect both the product and its diagnostics before treating any recorded
type as formal evidence.
