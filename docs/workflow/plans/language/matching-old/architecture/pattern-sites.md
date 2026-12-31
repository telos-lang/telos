# Pattern-site semantics

The recursive pattern language is shared, but each syntactic site owns its own success/failure control-flow contract. This file prevents implementation reuse from accidentally flattening those distinctions.

## 1. Site model

| Site | Refutable? | On success | On failure | Exhaustiveness requirement |
|---|---:|---|---|---|
| `match` arm | yes | commit bindings, execute arm | try next arm | whole match must be semantically proven exhaustive before executable lowering |
| `if let` | yes | commit bindings, execute then region | execute failure/else path | none |
| `while let` | yes | commit bindings, execute body | exit loop | none |
| `for` lane | implementation currently executes as required match | commit bindings, execute iteration body | runtime mismatch raise | no filter semantics |
| declaration destructuring | only admitted irrefutable subset | bind declaration leaves | runtime shape error where legacy contract requires it | pattern itself must be legal for declaration site |

This table describes the current repository contract. Any change to `for` filtering or declaration refutability is a language change and must leave this plan's current checkpoints.

## 2. Shared execution algorithm

Every refutable executable site should use the same conceptual operation:

```text
executePattern(pattern, value, stagingFrame)
    -> Success(stagedBindings)
     | Failure
     | RuntimeError
```

Only the site decides what `Failure` means.

The implementation already approximates this with `ExecutablePattern`, failure jump lists, and `PatternExecutionFrame`.

New pattern kinds should extend that machinery rather than add site-specific mini matchers.

## 3. `match`

### 3.1 Evaluation

```telos
match subject {
  P1 => E1
  P2 => E2
}
```

Required ordering:

1. evaluate `subject` exactly once;
2. retain it;
3. attempt P1;
4. on failure discard P1 staging and attempt P2;
5. on success commit that arm's bindings;
6. execute exactly one branch;
7. produce that branch's value.

### 3.2 Exhaustiveness

The semantic layer must prove coverage before `MatchLoweringSpec` is projected.

The runtime `MatchInvariantFailure` is therefore an internal assertion that semantic proof and execution disagreed. It is not the ordinary implementation of a non-exhaustive source match.

### 3.3 Result typing

Only reachable normal branches participate in result joins. Impossible/redundant arms may still receive diagnostics but must not contaminate inferred result types.

Branch-local GADT/type-pattern evidence must be applied while checking the branch and removed before the outer join except where ordinary flow joining proves a surviving fact.

## 4. `if let`

A successful pattern creates one refinement region.

Implementation requirements:

- matched expression evaluated once;
- bindings exist only in the success region;
- exact-case/type-membership facts may refine a stable source binding where authoritative;
- failure path receives only justified negative facts; for runtime-selected type targets this may be intentionally weak;
- no pattern binding leaks into the else or post-join scope.

The semantic pattern resolution product should be the same form used by `match`; only coverage/exhaustiveness handling differs.

## 5. `while let`

Each loop test is a fresh pattern execution against the loop condition value.

Required semantics:

- evaluate condition expression once per iteration test;
- success bindings are iteration-local;
- success refinements apply inside the body;
- on loop backedge, recompute the pattern against a fresh condition value;
- failure exits;
- post-loop facts follow ordinary loop-flow rules rather than assuming the last successful bindings survive.

Do not cache a success binding across iterations merely because the source AST node is the same.

## 6. `for` lanes

Current compiler evidence shows a failed executable lane pattern emits:

`for pattern did not match iterable value`

and raises rather than skipping the element.

Therefore C2 treats `for` as a required-pattern site, not a filtering site.

Implementation requirements:

- iterator element obtained according to normal iteration semantics;
- pattern attempted exactly once for that element;
- success commits bindings for the iteration body;
- failure raises through the established compiler-synthesized mismatch path;
- no silent continue/filter behavior;
- static iteration must model the same required-match contract.

If a filtering `for` form is desired later, add explicit syntax and a separate site kind rather than changing the meaning of existing `for P in xs`.

## 7. Declaration destructuring

Declaration patterns are not ordinary refutable pattern sites.

Existing contract:

- name, Tuple, List, Record and recursively admitted forms may participate according to current declaration validation;
- Char, Variant, Or, Map are rejected as refutable;
- Tuple/List legacy destructuring uses runtime shape checks where the declared static type does not eliminate the shape mismatch;
- declaration bindings are created as declarations, not staged arm-local pattern bindings.

C1 type patterns must be rejected in ordinary declaration destructuring unless a separate irrefutable declaration rule is ratified. The default implementation choice is `declaration.pattern_refutable`.

C3 nominal product patterns are ratified for declarations when statically irrefutable under the established product type and the existing declaration-site rules (2026-12-01).

## 8. Or-patterns across sites

Or-pattern semantics are shared:

- alternatives tried left to right;
- only common binding names/types are publishable;
- partial staged bindings from a failed alternative are discarded;
- common branch proofs are retained.

For required sites such as current `for`, failure of every alternative triggers the site's mismatch behavior.

## 9. Nested pattern failure

Nested child failure propagates to the nearest pattern-site failure boundary.

Example:

```telos
match value {
  Result::Ok([head, *tail]) => ...
  _ => ...
}
```

If the value is `Ok` but the list subpattern fails, the **whole first arm** fails. The `Ok` candidate does not commit any binding and the next arm is attempted.

The same staging guarantee applies to nested Product and TypeTest nodes.

## 10. Runtime errors versus non-match

The implementation must distinguish ordinary non-match from runtime failure.

Examples:

- wrong exact case: non-match;
- Char scalar mismatch: non-match;
- missing required Map key under subset semantics: non-match;
- certified runtime membership says false: non-match;
- membership evidence cannot execute despite checker certification: runtime/compiler invariant error, not “false”;
- compiler cannot project an identity-bearing pattern due to missing semantic lowering: compile error;
- required `for` pattern returns non-match: synthesized mismatch raise.

This distinction must survive static evaluation as Matched / NoMatch / Symbolic-or-Blocked / Invalid / Cancelled / BudgetExceeded where appropriate.
