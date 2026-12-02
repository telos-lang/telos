# Matching semantic model

## 1. One recursive pattern algebra, multiple sites

Telos should retain one recursive semantic pattern algebra shared by:

- `match` arms;
- `if let`;
- `while let`;
- `for` lanes where the language site permits the pattern;
- declaration destructuring for the irrefutable subset.

The site controls failure behavior and admissibility. The pattern node itself describes semantic acceptance, decomposition, bindings, and refinement.

This is already substantially how `Pattern` / `PatternResolution` are structured and should remain the architecture.

## 2. Match expression semantics

For:

```telos
match subject {
  P1 => E1
  P2 => E2
  ...
}
```

the semantic contract is:

1. evaluate `subject` once;
2. establish its canonical and local type knowledge;
3. process arms in source order;
4. resolve each source pattern under the scrutinee domain;
5. compute its reachable space against the residual space left by earlier arms;
6. establish bindings/refinements/proofs only for the successful arm;
7. evaluate exactly one selected branch;
8. join the results of reachable normal branches;
9. require proven exhaustiveness for executable lowering, unless a separately specified non-total match form is introduced.

Pattern probing must not re-evaluate the scrutinee.

## 3. Core existing pattern forms

### 3.1 Wildcard

`_` covers the complete current subject space and introduces no binding.

### 3.2 Binding

A bare name normally binds the entire matched value:

```telos
match value {
  item => use(item)
}
```

The semantic resolver first performs the already-existing contextual nullary-case check. Therefore, in a closed-sum context a bare case name may resolve as a case rather than a binding when the owner is established by the subject.

This disambiguation must be declaration/type directed, never capitalization heuristics.

### 3.3 Character exact pattern

`'x'` denotes the exact Char singleton for that Unicode scalar.

Acceptance is scalar identity. Coverage is that exact singleton type. No user equality dispatch occurs.

### 3.4 Variant patterns

Canonical qualification:

```telos
match result {
  Result::Ok(value) => value
  Result::Error(error) => recover(error)
}
```

Contextual qualification may omit the owner when the semantic subject establishes it:

```telos
match result {
  Ok(value) => value
  Error(error) => recover(error)
}
```

Nullary exact cases use the case name, not a fake zero-argument call unless the declaration's actual selector shape is callable.

Variant-family syntax already supports:

```telos
Case*
Case(first, ..., label: last)
```

These are selector-family patterns over declared variant constructor families. They are not “rest payload” syntax.

A successful exact candidate establishes:

- canonical `VariantId`;
- exact-case type;
- case-local generic substitutions;
- GADT result equalities;
- payload component types and identities;
- exact-case-only behavior availability where the enclosing type rules permit it.

Coverage enumerates only applicable exact cases for the applied sum type. GADT-impossible cases are not required for exhaustiveness.

### 3.5 Or-pattern

`p1 | p2` is a union of pattern spaces:

```telos
match result {
  Result::Ok(_) | Result::Error(_) => complete
}
```

All reachable alternatives must bind the same names with compatible type knowledge and local evidence. Only facts common to every successful alternative survive into the arm body.

An alternative already covered by earlier alternatives is redundant. An alternative disjoint from the subject is impossible unless proof is blocked.

### 3.6 Tuple pattern

Tuple patterns preserve independent positional and labeled coordinates:

```telos
match pair {
  (left, right) => ...
}

match value {
  (first, name: named) => ...
  (_: label) => ...
}
```

`_: label` is the existing restricted pun for `label: label`.

Tuple matching is recognized-product decomposition. Labeled entries do not advance the positional lane. The compiler must resolve coordinates against the semantic Tuple type, not physical offsets.

### 3.7 List pattern

Current syntax:

```telos
match items {
  [] => empty
  [head, *tail] => consume(head, tail)
}
```

A rest-free pattern requires exact length. A rest pattern requires at least the fixed prefix length.

Current implementation recognizes canonical List, Array, and Vector and binds `*tail` as `List<T>`. This policy requires specification confirmation before it is generalized.

The matching layer must not infer sequence compatibility merely because an arbitrary object happens to respond to `size` and `at(_)`.

### 3.8 Record pattern

Current syntax includes keyed decomposition and optional remainder capture:

```telos
match row {
  {name, age: years, **rest} => ...
}
```

Record matching is recognized Record-row decomposition. It is not arbitrary object getter matching.

The semantic contract must be reconciled precisely with closed/open Record row typing, optional fields, key identity, and viewer-visible structural shape.

### 3.9 Map pattern

Current syntax:

```telos
match values {
  Map {#name: value} => ...
  _ => ...
}
```

Map is behaviorally/structurally distinct from Record. The parser keeps a distinct AST node and static keys. Its exact subset/exactness and rest rules still require specification closure.

## 4. Ratified type pattern

The required new source form is:

```telos
match value {
  n is Int => useInt(n)
  s is String => useString(s)
  _ => fallback
}
```

The semantic node should contain, at minimum:

- bound name identity;
- subject knowledge;
- resolved type-test target;
- certified membership plan/equivalent semantic proof product;
- positive refinement type;
- static/runtime target classification;
- coverage space;
- blocked reason if the target cannot be certified.

### 4.1 Static target

For a static proper type `T` and subject type `A`:

- acceptance is the canonical membership relation `value is T`;
- the bound value has the strongest justified refinement of `A & T`;
- the positive pattern space is `A & T`;
- a proven-disjoint intersection is impossible;
- if the target covers the residual subject space, it may establish exhaustiveness.

### 4.2 Runtime target

For a runtime target `t : TestOf<B>`:

- evaluate the target according to the normal type-test evaluation rule;
- execute the same certified membership plan family as runtime `is`;
- bind the value at the statically justified refinement `A & B`;
- retain the exact runtime-denoted subtype as a runtime fact rather than fabricating a more precise static type;
- coverage must remain conservative when the runtime target's precise denotation is unknown.

### 4.3 No dispatch authority

A method named `is`, `matches`, or similar never supplies the membership proof. Overriding such a method cannot affect type-pattern acceptance.

## 5. Nominal product decomposition

The new product specs require a product pattern to bind viewer-projectable components, but current matching lacks a dedicated semantic node.

The semantic model should add a resolved product form conceptually like:

```text
ResolvedProductPattern {
    owner: DeclarationId
    result_type: TypeId
    components: [(DataComponentId, TypeKnowledge, child_pattern)]
    visible_projection: ProjectionSurface
    rest: optional remainder semantics
}
```

The source spelling is deliberately **not** ratified by this plan. If constructor-shaped syntax is chosen, the parser may initially produce a constructor-like unresolved shape and semantic owner classification can choose Variant versus Product. The resolved semantic products must still be distinct.

### 5.1 Projection authority

A product pattern may select only components visible in the current viewer's projection surface.

Consequences:

- slot-only components are unmatchable structurally;
- private/internal/module/package projection visibility is respected;
- ordered products expose only the permitted prefix;
- unordered products expose only permitted keys;
- rest-free exactness is relative to the projectable surface;
- rest cannot capture inaccessible structure;
- diagnostics/witnesses cannot disclose hidden count, names, positions, or types.

### 5.2 Structural projection versus getter dispatch

A product component has structural identity independent of its synthesized final getter. Matching uses canonical structural projection authority (`DataComponentId`), not ordinary Method/Family lookup.

This remains true even though the getter is a final faithful projection and may be optimized to the same physical read.

### 5.3 Sum roots are not products

A sum root may declare shared structural requirements. These route to exact-case structural witnesses, but they do not create root storage and do not make the sum root a Product.

Therefore:

- selecting a sum case is Variant matching;
- matching a nominal product value is Product matching;
- projecting a shared sum requirement is the closed-case root projection relation;
- these operations may share low-level projection machinery but not semantic identity.

## 6. Refinement and proof propagation

A successful pattern can establish facts from several sources:

- exact case;
- GADT case equalities;
- type membership;
- nested child patterns;
- exact-value pattern space;
- structural component types.

The branch proof product should compose only facts that are valid on every successful path represented by the arm.

For an or-pattern, this means intersection/commonality of proofs, not union of assumptions.

Nested patterns may contribute proofs recursively. The proof collector should be generalized from its current Variant/Or-only recursion to certified refining nodes.

Facts are region-scoped and subject to the existing escape and mutation invalidation rules.

## 7. Coverage algebra

Maintain the authoritative equations:

```text
R0 = ScrutineeSpace

Reachable(Pi) iff Space(Pi) & Ri != Never

Ri+1 = Ri - Space(Pi)

Exhaustive iff Rfinal == Never
```

where a pattern only contributes a precise space when the semantic system has authority to prove it.

Constructor domains:

- closed data sums: applicable exact variants;
- Bool: exact true/false semantic values, ordinarily reachable through canonical Bool cases unless direct Boolean literal patterns are separately ratified;
- Char: exact scalar singleton plus scalar domain reasoning;
- Tuple: product coordinates;
- List: length/cons-style domain as specified;
- TypeTest: subject intersection with target;
- nominal Product: one product domain with recursively decomposed visible coordinates, ratified 2026-12-01;
- Record/Map: precise only to the extent row/key semantics prove a finite partition.

Opaque or behavior-dependent tests must remain conservative.

## 8. Blocked is not missing and not impossible

The three-state proof discipline is essential:

- **proven** — a relation is established;
- **refuted** — disjointness/non-membership is established;
- **blocked/unknown** — the compiler lacks enough evidence.

A blocked pattern space cannot justify:

- an impossible-pattern error;
- a redundant-arm error;
- an exhaustive-match proof;
- a stronger branch type;
- a runtime lowering that assumes the missing proof.

This rule is already present in the current engine and is a non-regression invariant.

## 9. Irrefutable declaration patterns

Ordinary declaration destructuring must use only the site-authorized irrefutable subset.

Existing tuple/list declaration semantics preserve their established runtime shape checks. Refutable executable behavior must not silently change declaration bindings into conditional bindings.

If nominal product patterns become available in declarations, their irrefutability must follow from the declared product type and viewer-visible structure, not from a runtime fallthrough path.

## 10. Features intentionally outside the current semantic closure

Until separately ratified, this design does not add:

- arm guards;
- range patterns;
- arbitrary equality/value patterns;
- user-defined extractors;
- alias patterns;
- pattern intersections;
- object/class getter destructuring;
- relational matching;
- a general “match protocol”.

These can later extend the same pattern algebra without weakening the core identity/proof model.
