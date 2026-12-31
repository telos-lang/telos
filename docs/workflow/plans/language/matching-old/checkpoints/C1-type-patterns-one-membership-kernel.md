# C1 — Type patterns through the one membership kernel

## Objective

Implement the ratified pattern `name is T` end to end using exactly the same compiler-owned membership semantics as `subject is T`.

This checkpoint is the highest-priority missing normative capability because its source syntax and semantic relation are already specified.

## Preconditions

- C0 complete for unrelated site policies.
- Existing expression type tests are green enough to serve as authority.
- No redesign of the membership kernel occurs inside this checkpoint.

## Patch sequence

### C1.P1 — AST and parser

Touchpoints:

- `telos-ast/src/ast.rs`
- `telos-ast/src/parser.rs`
- `telos-ast/src/structural_hash.rs`
- AST tests.

Add a recursive pattern node representing:

```telos
name is Target
```

The node must retain:

- bound name + source range;
- target syntax using the canonical type-test RHS representation;
- operator/whole range as needed for diagnostics.

Grammar requirements:

- binds tighter than pattern `|`;
- is legal anywhere an ordinary recursive refutable pattern is legal;
- does not collide with Tuple/Record labels;
- rejects `is not` in pattern position unless the authoritative spec explicitly permits it; current §28.1 ratifies the positive form;
- chained `is` remains invalid.

### C1.P2 — Refactor reusable type-test classification

Touchpoint: `telos-semantic/src/checker/type_test.rs`.

Extract/factor checker-internal operations so both expression and pattern consumers share:

1. target formation;
2. static membership proof;
3. runtime evidence selection;
4. dependency phase upgrades;
5. evidence-specific diagnostics.

Do not fabricate an `Expr::TypeTest` just to call expression synthesis.

Preserve `TypeTestAnalysis` for expression sites; introduce a pattern-owned semantic result only where source identity/lifetime differs.

### C1.P3 — Pattern semantic IR

Touchpoints:

- `match_semantics.rs`
- `checker/pattern.rs`
- proof helpers.

Add `PatternResolution::TypeTest` or equivalent containing:

- binding identity;
- bound name;
- subject TypeKnowledge/local type;
- formed target;
- classification/runtime evidence;
- positive refinement;
- source range;
- any blocked/terminal state represented according to existing checker policy.

Binding type:

- static target: strongest justified `Subject & Target`;
- runtime target with static bound `B`: strongest justified `Subject & B`;
- do not claim the exact runtime-denoted subtype statically.

### C1.P4 — Flow refinement

For stable scrutinee bindings, a successful type pattern establishes the same trusted positive membership fact as an equivalent certified `is` condition.

Do not synthesize negative complement facts beyond what the existing type-test flow system can justify.

Nested TypeTest patterns refine their own bound child values without automatically refining unrelated outer objects.

### C1.P5 — Coverage

Extend the coverage algebra.

Required outcomes:

- proven disjoint target -> impossible pattern;
- target covers residual subject -> consumes residual space;
- partial overlap -> leaves the type difference/residual represented conservatively by existing algebra;
- blocked relation -> blocked coverage;
- runtime-selected target with only bound `B` -> never claim exact runtime target coverage beyond justified static space.

Coverage must use semantic type relations, not execute the runtime membership evaluator.

### C1.P6 — Static execution

Add TypeTest handling to `static_eval/pattern.rs`.

Static values should be classified through the canonical static membership relation/type algebra. Do not run VM membership bytecode merely for parity.

Outcomes still use Matched / NoMatch / Symbolic / Invalid / Cancelled / BudgetExceeded as appropriate.

### C1.P7 — Artifact and fingerprints

Update every PatternResolution consumer listed in `architecture/persistence-and-tooling.md`.

Round-trip the target and certified evidence without re-forming from source.

### C1.P8 — Core projection and runtime

Touchpoints:

- `telos-core/src/modules/semantic_lowering.rs`
- `compiler/lib/patterns.rs`
- ordinary type-test lowering/membership path.

Add executable TypeTest information that invokes the same certified runtime membership machinery as expression `is`.

Do not:

- send `is(_)`;
- call user `matches`;
- derive target from class-name text;
- use broad reflection as a substitute for the certified plan.

On false: pattern failure jump.
On membership execution invariant failure: runtime/compiler error, not false.

### C1.P9 — Site integration

Verify legal use in:

- match arms;
- if let;
- while let.

For declarations: reject as refutable.
For `for`: follow current required-match policy if parser/site admits it.

### C1.P10 — Tooling

Add enough semantic/tooling support that:

- pattern completion can propose a type-pattern form only when useful;
- missing-case rendering does not invent arbitrary type targets;
- imported artifacts retain inspectable target semantics.

## Diagnostics

Reuse type-test target/evidence codes for target formation failures.

Use matching coverage codes for impossible/redundant/non-exhaustive consequences.

Avoid duplicate “always false” + “impossible pattern” noise for one root fact.

## Acceptance tests

Must include:

1. static true/false nominal types;
2. subclass/superclass;
3. union/intersection;
4. applied generics with complete evidence;
5. applied generics with missing evidence -> proper diagnostic/blocked path;
6. GADT branch target;
7. runtime reified target;
8. surface/protocol membership where existing `is` supports it;
9. user override named `is` cannot change result;
10. nested TypeTest;
11. or-pattern with common binding;
12. artifact round-trip;
13. cold/incremental equivalence;
14. static/runtime truth agreement.

## Exit gate

C1 is complete only when one value/target test corpus produces the same semantic truth across expression `is`, pattern TypeTest, static evaluation, runtime execution, and relevant handler/TestOf/reflection surfaces already covered by the one-membership-kernel suite.
