# C3 — Nominal product pattern decomposition

## Objective

Implement nominal `data` product matching as a distinct semantic capability based on product/component identity and projection authority.

This checkpoint must remove the legacy conceptual shortcut where product values are treated as if they were sum variants merely because construction/matching syntax can look constructor-shaped.

## Preconditions

- C0 product-pattern spelling ratified on 2026-12-01 ([authority](../../../../../spec/lang/product/decomposition-and-reflection.md)).
- Product component/projection specs are authoritative and stable.
- C2 has separated existing Record/Tuple structural behavior from nominal product behavior.
- Representation-aware data projection is available from semantic lowering/runtime.

## Semantic model

Add a dedicated resolved Product pattern product containing at minimum:

- canonical product owner/declaration;
- exact/specialized product result type;
- selected logical components as `DataComponentId`;
- each component's specialized TypeKnowledge/local type;
- recursive child resolution;
- viewer-authority result/projection surface;
- source coordinate/label information needed for diagnostics;
- rest/omission semantics only if ratified.

Do not store:

- raw physical offsets as semantic identity;
- synthesized getter CallableId as component identity;
- fake VariantId;
- source-only names as the sole key.

## C3.P1 — Parser/source classification

Implement contextual `(x, y)`, `{id, name}`, qualified `Point(x, y)`,
`Account {id, name}`, and applied `Pair<Int>(x, y)` forms. An all-hidden
product admits an empty qualified pattern. Declaration sites require
irrefutability. Do not add new rest-capture syntax here.

If source constructor shape is shared with variant patterns, the AST may represent an unresolved constructor-shaped pattern, but semantic resolution must classify Product versus Variant using declaration identity.

Do not choose by capitalization, arity, payload shape, or “has variants” heuristics that can change under unrelated declarations.

Ambiguity must be diagnosed.

## C3.P2 — Product owner resolution

Resolve:

1. owner declaration;
2. exact applied generic environment;
3. product topology;
4. current viewer authority;
5. visible projection surface.

A product pattern cannot target a sum root.

A sum exact case's payload remains Variant matching with payload field projection, even though its payload is product-shaped state.

## C3.P3 — Component addressing

For each source component pattern, resolve the canonical logical component.

Ordered products:

- positional coordinates address constructor/product coordinates according to the ratified product syntax;
- labeled coordinates use exact semantic labels;
- visibility monotonicity means a viewer sees an authorized prefix.

Unordered products:

- select exact visible keys/components;
- insertion/source order has no semantic identity.

Getter labels and constructor labels must not be conflated if the product spec distinguishes them.

## C3.P4 — Visibility and slot-only state

Enforce product visibility before creating child PatternResolution.

A hidden or slot-only component cannot become a child pattern and cannot appear in rest.

Diagnostics must not enumerate hidden alternatives.

Tests need multiple viewer modules/packages to prove the authority boundary rather than only private/public within one file.

## C3.P5 — Binding and refinement

Child bindings use specialized component types from the product's exact applied type.

A successful product pattern may establish that the value has the resolved product type, but should not invent stronger nominal/refinement facts beyond what the pattern actually proves.

Nested TypeTest/Variant/Product children contribute their ordinary proof facts.

## C3.P6 — Coverage

A nominal product exact type has one product constructor. Coverage can recursively reason over visible components when the component domains themselves support useful finite/algebraic decomposition.

Rules:

- complete internal inhabitation/coverage evidence may retain hidden components; only observable child constraints and public witness presentation are projection-filtered;
- omission/rest semantics are relative to the authorized projection surface;
- coverage must not infer equality of hidden state;
- product pattern coverage is not sum-case enumeration.

If the scrutinee is an open supertype and the pattern names one nominal product subtype, use canonical subtype/intersection reasoning rather than pretending all values have the product constructor.

## C3.P7 — Static evaluator

Move `StaticValueData::Data` out of the Variant pattern arm.

Match using the dedicated resolved Product product:

- validate canonical owner/result type;
- retrieve logical components;
- map by DataComponentId/canonical product schema;
- recursively match children;
- stage/merge bindings.

Remove any fallback that matches Data by comparing a variant owner.

## C3.P8 — Artifact closure

Add Product pattern forms to proof freeze/artifact/fingerprint/root consumers.

Persist canonical component identity and type specialization. Viewer authority needs to be represented sufficiently to ensure imported/source-denied lowering cannot expose a component that was inaccessible at analysis time.

## C3.P9 — Core executable projection

Add `ExecutablePattern::Product` or equivalent.

Executable component projections should carry a representation-aware recipe derived from semantic DataComponentId and exact product specialization.

Do not make the compiler search for getters.

If current data lowering already has a reusable component projection spec, reuse it.

## C3.P10 — Runtime emission

Integrate with the staged pattern frame.

For each child:

- skip projection for wildcard where safe;
- direct-stage simple binding where safe;
- otherwise project to hidden temp and recurse.

A product type/owner test must use canonical runtime semantic identity, not class-name text.

Representation variants (boxed/unboxed/scalar-replaced/virtual) must preserve behavior.

## C3.P11 — Virtual/scalar replacement path

Only after generic Product execution works.

Extend `product_opt` / virtual matching so materialized and unmaterialized products select identical arms and bindings.

No optimization may make a hidden component observable.

## C3.P12 — Tooling

After syntax is ratified:

- product pattern completion exposes only visible components;
- generated pattern uses canonical Telos syntax;
- hidden/slot-only components never appear;
- round-trip generated pattern resolves to same DataComponentIds;
- variant witness presentation preserves privacy, coalescing projected-equivalent
  candidates only when the generated pattern is sound;
- no selector-string fallback may disclose hidden constructor labels or arity.

## Negative matrix

Must reject or block:

- sum root treated as product;
- wrong nominal product owner;
- inaccessible component;
- slot-only component;
- duplicate component;
- invalid label/coordinate;
- generic specialization mismatch;
- ambiguous Product/Variant source shape;
- source-denied artifact missing required component identity.

## Exit gate

No runtime/static/product pattern path needs VariantId for a nominal product. Matching remains correct across representation specialization and viewer authority boundaries, including source-denied artifact execution.
