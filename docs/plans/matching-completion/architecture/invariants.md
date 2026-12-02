# Matching invariants

These invariants are the non-negotiable contracts that every checkpoint and optimization must preserve. They consolidate the authoritative language rules and the current repository architecture into one implementation review checklist.

## I1 — Semantic identity precedes execution

Every identity-bearing pattern is resolved before core lowering.

- sum cases use canonical `VariantId`;
- product components use canonical `DataComponentId`;
- type patterns use a checker-certified membership product;
- Tuple coordinates retain positional versus labeled identity;
- Record/Map keys retain their canonical key category.

The compiler and VM must not reconstruct these identities from printed names, selector spellings, runtime classes, source snippets, or payload shapes.

## I2 — One subject evaluation

A `match` scrutinee is evaluated exactly once. Pattern attempts operate on the retained value. Nested structural projections may read the retained immutable structure multiple times only where that read is semantically pure and representation-safe.

The same rule applies to `if let` / `while let`: evaluate the matched expression according to the site's existing language semantics, then execute the resolved pattern against that value.

## I3 — Ordered first-success semantics

Match arms and or-pattern alternatives are tested in source order. The first successful alternative/arm wins.

Coverage analysis may prove later arms redundant, but execution may not reorder effectful work or change which arm wins.

## I4 — Pattern bindings are staged, then committed

Runtime refutable patterns must not leak partial bindings when a later nested child fails.

The current executable-pattern compiler already stages bindings in hidden locals and commits them only after the whole pattern succeeds. All new executable forms must preserve this transaction-like behavior.

For an or-pattern, each alternative stages into the same logical binding set; only the successful alternative commits.

## I5 — Failure does not execute the branch

A failed pattern performs no branch body work. A successful arm executes one branch exactly once.

An exhaustive `match` reaching the runtime invariant-failure trap indicates compiler/runtime inconsistency, not an ordinary source-level non-match.

## I6 — Coverage is proof, not heuristic

Usefulness/exhaustiveness may classify a space as:

- proven covered/disjoint;
- missing;
- blocked/unknown.

A failed subtype proof is not disjointness. Unknown runtime evidence is not false. A blocked relation cannot justify redundancy, impossibility, or exhaustiveness.

## I7 — Branch facts come only from certified semantics

A pattern may refine flow only through compiler-trusted facts:

- exact case identity;
- GADT/case equalities;
- certified type membership;
- exact compiler-owned value domains;
- structural component types.

An ordinary method named `is`, `matches`, `==`, or any other selector cannot create proof authority.

## I8 — Or-pattern facts are common facts

The body of `P | Q => ...` receives only bindings and proof facts established compatibly by every reachable successful alternative.

Do not merge branch-local equalities by union. Intersect/commonize them.

## I9 — Product matching observes projection authority

Nominal product matching, when implemented, operates on the viewer-authorized projection surface.

- slot-only components are never destructurable;
- inaccessible components are not matchable;
- ordered products expose an authorized prefix;
- unordered products expose an authorized key subset;
- rest capture never smuggles hidden structure into an observable value;
- diagnostics and tooling must not leak hidden names, types, positions, or counts.

## I10 — Structural matching is not getter dispatch

Tuple, Record, nominal data product, and variant payload decomposition use compiler-owned structural identities/projections. They do not invoke arbitrary getters or Methods.

A synthesized final data getter may lower to the same physical projection, but matching authority comes from the structural component, not the callable.

## I11 — Sum identity and product identity remain distinct

A sum root is not a product merely because it declares common structural requirements. Exact-case matching remains variant matching. Shared structural requirements route to case witnesses under the sum's own semantics.

A nominal product is not a fake single-variant sum.

## I12 — Static and runtime matching agree

For any value/pattern pair admissible in both phases, static evaluation and runtime execution must agree on:

- match/no-match;
- selected arm;
- binding values;
- refined types/proofs;
- errors/blocked behavior where applicable.

Static evaluation may use stronger compile-time proofs internally, but it may not define a different language relation.

## I13 — Pattern sites share semantics, not necessarily failure policy

`match`, `if let`, `while let`, `for`, and declaration destructuring may reuse the same recursive pattern language while owning different site-level legality/failure rules.

Current repository behavior to preserve unless the language specification explicitly changes it:

- declaration destructuring admits only its irrefutable subset;
- `match` falls through to later arms;
- `if let` / `while let` use refutable success/failure control flow;
- `for` currently emits a runtime mismatch raise for a failed lane pattern; it is not an implicit filter.

Do not infer one site's policy from another.

## I14 — Pattern execution is representation-independent

Semantic patterns contain logical identities and types, not physical offsets/tags.

Representation-aware lowering may choose:

- tag tests;
- direct slot projections;
- optimized Tuple/List paths;
- scalar replacement;
- virtual product matching;
- membership-plan specialization.

These optimizations must preserve the same semantic relation.

## I15 — Artifacts are part of correctness

A new pattern semantic product is incomplete until it survives:

- proof freezing;
- artifact export/import;
- root tracing;
- stable fingerprinting;
- source-denied compilation where supported;
- incremental replay/invalidation.

Direct-source success alone is insufficient.

## I16 — Tooling consumes semantic products

Completion, Generate Match, and missing-case suggestions use semantic identities and coverage witnesses. Tooling must not reparse display strings or invent inaccessible cases/components.

## I17 — Exact compiler-owned patterns never call user equality

Character patterns compare scalar identity directly. Any future exact-value pattern domain must define a canonical identity relation and must not default to user-overridable `==`.

## I18 — Runtime class tests are not a semantic substitute

The current executable Tuple/List/Record/Map emitter contains class-based fast paths. Those are implementation mechanisms for already-resolved structural forms, not the semantic definition of the pattern.

Do not extend this into “matching is class-name equality.” New nominal product/type forms must carry semantic lowering products that justify their runtime test/projection strategy.

## I19 — Budget and cancellation remain compositional

Static pattern matching and semantic coverage work that can scale with input/domain size must retain the repository's budget/cancellation discipline. New recursive or key-search operations need explicit charging and cancellation checkpoints.

## I20 — No speculative pattern language in implementation patches

Guards, ranges, arbitrary literal patterns, alias patterns, extractors, and filtering `for` semantics remain out of scope until their language contracts are accepted. Internal refactors may prepare extension points but may not expose syntax or public semantic behavior.
