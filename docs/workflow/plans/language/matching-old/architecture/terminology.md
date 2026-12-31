# Matching terminology

Use these terms consistently across the plan and implementation.

## Pattern

A source-level recursive syntactic form represented by `telos_ast::ast::Pattern`.

A Pattern has syntax and source ranges. It does not, by itself, establish canonical owner/type/component identity.

## Pattern site

A syntactic context that executes or binds a Pattern:

- match arm;
- if-let;
- while-let;
- for lane;
- declaration destructuring.

The site owns failure/control-flow policy.

## PatternResolution

The semantic checker product for one resolved Pattern against a subject domain.

It owns canonical identities, binding types, child resolutions, proof/refinement data, and blocked information required by later phases.

## MatchResolution

The semantic product for a whole match expression:

- scrutinee knowledge;
- arm resolutions;
- per-arm reachable/residual spaces;
- result knowledge;
- exhaustiveness proof.

## PatternSiteResolution

The semantic product for an executable pattern site outside match.

Do not call this a “match resolution” merely because it uses the same recursive pattern semantics.

## CoveragePattern

The query-local symbolic form consumed by the usefulness/exhaustiveness engine.

CoveragePattern is not an executable matcher and should contain only information needed for semantic space reasoning.

## Pattern space

The semantic set of values accepted by a pattern under a specific subject/type environment.

Pattern space is a semantic/type-algebra concept, not a runtime class set.

## Residual space

The part of the current subject space not covered by earlier successful pattern spaces.

## Usefulness

One of:

- Useful;
- Redundant;
- Impossible.

Blocked proof is represented separately and must not be collapsed into Impossible.

## Branch proof

Type equalities/substitutions/refinements established by successful matching and valid inside the branch.

## ExecutablePattern

The core lowering product projected from PatternResolution. It contains enough certified runtime information to execute matching without redoing semantic resolution.

## Variant pattern

A pattern that selects one or more cases from a closed sum via canonical VariantId/selector-family semantics.

A Variant pattern is not a nominal Product pattern.

## Product pattern

A future/ratified source form that destructures one nominal data product through DataComponentId and viewer projection authority.

Do not use “product pattern” as a loose synonym for Tuple/Record/variant payload matching when discussing implementation identity.

## Structural pattern

A broad descriptive term for compiler-owned decomposition such as Tuple, Record, List, nominal Product, or variant payload children.

Avoid using it when a more precise term exists.

## Type pattern

The ratified pattern `name is T` that performs compiler-owned type membership and binds the matched value at a refined type.

Do not call ordinary Variant matching a “type pattern.”

## Exact-value pattern

A pattern selecting one exact semantic value, such as a Char literal. This term does not imply that every literal expression is legal in pattern position.

## Contextual case pattern

A case pattern whose owner is omitted in source and inferred/resolved from the subject semantic context.

## Selector-family pattern

Variant pattern forms such as `Case*` or `Case(prefix, ..., suffix)` selecting a constructor family by canonical selector pattern.

Do not call `...` here a payload rest capture.

## Rest capture

A structural pattern that binds unmatched remainder data:

- List: `*rest`;
- Record: `**rest`.

This is distinct from selector-family `...`.

## Blocked

Semantic proof cannot complete soundly because evidence/budget/authority is unavailable.

Blocked is neither false nor missing coverage.

## Static matching

Execution of PatternResolution against StaticValueData in the static evaluator.

## Runtime matching

Execution of ExecutablePattern against runtime values.

Static and runtime matching implement the same language relation with different execution mechanisms.
