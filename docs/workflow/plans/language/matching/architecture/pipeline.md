# Matching compiler pipeline

## 1. Ownership flow

```text
source pattern
    |
    v
telos-ast
  syntax shape only
    |
    v
telos-semantic checker
  owner/type resolution
  component/case identity
  membership plans
  bindings + branch proof
    |
    +--> coverage engine
    |      usefulness
    |      residual space
    |      witnesses
    |      exhaustiveness
    |
    +--> flow/result typing
    |
    v
frozen semantic products
  artifact + incremental persistence
    |
    v
telos-core semantic projection
  ExecutablePattern / MatchLoweringSpec
    |
    v
compiler lowering
  tests, projections, bindings, branches
    |
    v
VM/runtime
```

Static evaluation consumes the same resolved semantic patterns before runtime projection.

## 2. Parser responsibilities

The parser owns only syntactic classification and source ranges.

It may distinguish forms that are unambiguous from tokens:

- wildcard;
- Char;
- Tuple/List/Record/Map;
- Or;
- `name is T` once implemented;
- constructor/family-shaped patterns.

It must not decide semantic owner identity by naming convention.

For constructor-shaped syntax that could refer to a sum case or nominal data product, semantic resolution must classify the owner. If the grammar needs a new disambiguator, that is a specification decision rather than an ad hoc parser heuristic.

## 3. AST changes for type patterns

Add a source node that retains:

- the bound name and its range;
- the RHS type-test syntax using the same target grammar as `is`;
- the whole pattern range.

Do not lower the RHS to a string or ordinary expression call.

Parser tests must cover static target, runtime target syntax, nesting position, or-pattern interaction, and ambiguity with Tuple/Record labels.

## 4. Semantic resolution responsibilities

The resolver owns:

- expected subject space;
- canonical declarations;
- exact cases;
- product components;
- type-test target certification;
- binding identities;
- refined TypeKnowledge/LocalType;
- blocked reasons;
- GADT/local proof products.

Recommended `PatternResolution` extensions:

```text
TypeTest {
    binding
    target
    membership
    refinement
}

Product {
    owner
    result_type
    components
    projection_authority
    rest
}
```

Exact concrete Rust shapes should reuse existing type-test and product semantic products instead of inventing duplicate representations.

## 5. Membership-kernel integration

For `name is T`, resolution should call the same checker-owned operation that resolves ordinary `value is T`.

The pattern stores or references the certified result required for later lowering.

Static execution may prove the membership through canonical type algebra rather than interpreting runtime bytecode, but the answer must agree with the same semantic relation.

Runtime executable projection should emit the existing/new certified TypeTest plan operation, not selector dispatch.

## 6. Product projection integration

Nominal product matching should resolve `DataComponentId` through product metadata and current access authority.

The semantic node should carry logical component identity and specialized component type. The compiler later maps those to representation-aware projection plans.

Do not put physical offsets into `PatternResolution`.

Static product matching should query canonical static Data components by semantic component identity/order as defined by the static-value schema, not reuse `VariantId`.

## 7. Coverage engine changes

### Type pattern

Add a coverage form representing the certified target space.

The domain decomposition should ask the canonical type algebra whether the target:

- is disjoint;
- fully covers the current domain;
- partially overlaps;
- is blocked.

For runtime-selected `TestOf<B>` targets, retain only the statically justified bound space when exact denotation is unavailable.

### Product pattern

A nominal product of a known exact product type has one product constructor. Recursively specialize the visible component subpatterns.

Coverage must not use hidden components. Witness formatting must be authority-filtered.

### Existing opaque forms

Do not make Record/Map finite merely to improve diagnostics. Precision may increase only when row/key semantics prove it.

## 8. Match result and flow analysis

Extend exact-case flow support with generic certified pattern refinements:

- stable scrutinee binding + TypeTest => positive membership fact;
- stable scrutinee binding + exact Product type where useful => exact nominal fact if not already known;
- nested patterns => component/local binding refinements;
- Or => only common refinements;
- blocked proof => no authoritative narrowing.

Reuse current mutation/alias invalidation and local-type escape checks.

## 9. Static evaluator

The static evaluator must support every statically admissible resolved pattern without reinterpreting AST syntax.

Required work:

1. TypeTest: call canonical static membership prover/type algebra.
2. Product: match `StaticValueData::Data` through dedicated product semantics.
3. Map: implement the specified key-match semantics or return a structured unsupported/symbolic outcome; never unconditional semantic `NoMatch` for a valid supported pattern.
4. List rest: create/reference the correct static rest value and recursively match the rest child.
5. Preserve budget charging and cancellation at every potentially unbounded scan/materialization.
6. Keep record canonical-order lookup accounting.

## 10. Executable semantic projection

`telos-core/src/modules/semantic_lowering.rs` should project only checker-certified nodes.

Add executable products for TypeTest and nominal Product, carrying:

- runtime membership plan recipe/constant as appropriate;
- product component projection identities/plans;
- binding indexes.

`MatchLoweringSpec` should continue rejecting non-proven exhaustive `match` resolutions.

Pattern sites such as `if let` do not require total coverage, but they still require a valid certified pattern lowering product.

## 11. Runtime compiler

The compiler may build an optimized decision graph from `ExecutablePattern`:

- share variant-tag tests;
- share product projections where effect/alias rules permit;
- share length tests;
- compile exact Char tests directly;
- compile type tests through membership-plan operations;
- switch on closed variant domains;
- avoid Tuple allocation for a synthetic multi-value match where source semantics permit.

Optimization must preserve:

- scrutinee evaluation once;
- source arm priority;
- binding scope;
- refutable-site failure behavior;
- no repeated effectful operation;
- authority boundaries.

Structural projections are compiler-owned and effect-free observations of the matched immutable structural value. Future extractor/guard behavior would be an effect barrier and must not be reordered as if structural.

## 12. Fallback compiler rule

If semantic lowering is unavailable:

- purely structural syntax with an existing formally safe fallback may use that fallback only where current architecture explicitly authorizes it;
- declaration-backed Variant/Product/TypeTest identity may **not** be reconstructed from names, classes, selectors, display types, or runtime guesses.

Prefer a structured “semantic lowering required” error to a plausible but unsound match.

## 13. Artifact closure

Any change to `PatternResolution` is incomplete until all of these agree:

- proof freeze;
- artifact wire representation/versioning;
- export;
- import;
- root tracing;
- stable fingerprints;
- source-denied artifact compilation;
- incremental replay;
- equality/hash of semantic products where applicable.

Add round-trip tests before declaring a new pattern kind complete.

## 14. Tooling closure

Pattern completion and Generate Match should consume:

- closed variant domains;
- exact applicable GADT cases;
- residual coverage witnesses;
- type-pattern targets only where meaningful;
- product component visibility under the viewer.

Tooling must not offer inaccessible component names or impossible GADT cases.

## 15. Optimization follow-up

After semantic completion, profile:

- large closed-sum matches;
- nested GADT matches;
- Char dispatch;
- List prefix/rest matches;
- product decomposition;
- repeated type patterns;
- static full reduction;
- mixed static/runtime specialization.

Only then add specialized bytecodes or decision-DAG optimizations. The semantic IR must remain representation-independent.
