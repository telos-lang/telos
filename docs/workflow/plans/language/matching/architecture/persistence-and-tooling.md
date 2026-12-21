# Pattern persistence, incremental, and tooling contract

Matching semantic products participate in cross-module compilation and incremental correctness. This is part of the feature, not post-feature cleanup.

## 1. Persistence principle

The frozen/artifact form must preserve every fact needed to reproduce executable matching without source re-resolution.

For each resolved pattern node, persist semantic identity, not syntax.

Examples:

- Variant: canonical candidate identities, exact cases, selected fields, proof environment.
- TypeTest: formed target, certified classification/runtime evidence, refinement information required by lowering.
- Product: canonical owner, component identities, specialized component types/projection plan inputs, viewer-relevant authority result.
- Tuple: logical coordinate, not just physical element index.
- Record/Map: canonical key representation required by execution.
- Binding: stable binding identity/remapping information already used by proof freeze.

## 2. Required consumer audit

Adding a `PatternResolution` variant requires an exhaustive audit of:

- `types/proof.rs`
- `artifact/export/proof.rs`
- `artifact/import/proof.rs`
- artifact wire/schema types
- `artifact/roots.rs`
- `db/fingerprint.rs`
- `phase_evidence.rs`
- `static_callable.rs`
- static-body/static-definition products
- semantic analysis snapshots
- module semantic lowering
- tests constructing PatternResolution directly
- any debugging/inspection format that pattern tests depend on

Compiler exhaustiveness errors are useful but insufficient as the only audit method.

## 3. Fingerprint contract

A pattern fingerprint must change when executable/semantic meaning changes, including:

- selected Variant/Product identity;
- component/case specialization;
- type-test target;
- runtime membership evidence recipe;
- relevant viewer authority;
- child pattern structure;
- binding shape;
- proof facts that affect checking/lowering.

It should not change merely because an equivalent contextual spelling becomes qualified or vice versa if canonical resolution is unchanged.

## 4. Incremental invalidation

Relevant edits must invalidate affected matching products.

Examples:

- add/remove/reshape a sum case;
- change a variant payload type or label;
- change GADT result specialization;
- change product projection visibility;
- add/remove product component;
- convert projected component to slot-only;
- change type alias/union/intersection used by a TypeTest target;
- alter conformance/surface evidence required by runtime membership;
- edit Record row shape relevant to a Record pattern.

Irrelevant body edits should not invalidate unrelated match coverage/products.

## 5. Source-denied execution

Where the repository supports compiling imported semantic artifacts without source, matching must still work from canonical artifact data.

This is a hard test for architectural correctness:

- no variant display-name reconstruction;
- no parsing stored source snippets;
- no product getter-name discovery;
- no re-forming TypeTest targets from text.

If source-denied compilation cannot lower a new pattern kind, the checkpoint is incomplete.

## 6. Versioning

If artifact wire schemas are versioned, new pattern variants need an explicit versioning/migration decision.

Do not encode a new semantic kind into an old catch-all representation merely to avoid a schema bump.

A reader that cannot understand a required new pattern product should fail deterministically with the repository's artifact compatibility error, not silently degrade to Wildcard/Opaque.

## 7. Tooling model

Tooling is protocol-neutral but semantic.

Current products include:

- pattern completion;
- missing-case plans;
- Generate Match.

The recommended architecture is:

```text
semantic expected type + residual coverage
            |
            v
candidate/witness semantic model
            |
            v
canonical Telos pattern formatter
            |
            v
editor edit plan
```

Formatting should be centralized enough that diagnostics and editor actions do not invent divergent syntax.

## 8. Generate Match

For a closed sum:

- enumerate only applicable exact cases for the exact applied scrutinee type;
- honor GADT impossibility;
- use canonical qualification policy appropriate to the editing context;
- render constructor payload labels using actual semantic field metadata;
- never generate a fake `Case()` if the case is getter-shaped/nullary under current syntax;
- preserve source ownership and imports through the editor layer rather than embedding textual guesses in the semantic layer.

## 9. Missing-case witnesses

Coverage witnesses should become syntax only when the witness maps to a ratified pattern form.

Examples:

- Char witness -> Char literal.
- exact Variant witness -> canonical variant pattern.
- Tuple witness -> exact tuple shape only when component witness structure is representable.
- List witness -> use the actual list pattern grammar; do not emit placeholder `[...]` as if it were a valid rest pattern.
- Opaque/blocked space -> recommend wildcard or explain that precise generation is unavailable.
- TypeTest residual -> only generate a type pattern when a meaningful canonical target can be surfaced.
- Product witness -> require viewer-safe visible component information and ratified product syntax.

## 10. Authority filtering in tooling

Tooling has no extra structural authority.

A completion request from a module that cannot view a product component must not receive:

- the component name;
- its type;
- its ordinal;
- a suggested pattern containing it.

The same rule applies to diagnostics generated from coverage witnesses.

## 11. Tooling tests

For every checkpoint adding pattern semantics, add tests for:

- cold completion;
- incremental completion after relevant edit;
- imported/source-denied semantic snapshot;
- ambiguous contextual case names;
- GADT impossible cases excluded;
- hidden product components excluded;
- missing-case plan syntax parses back into the intended AST;
- generated pattern round-trip resolves to the same semantic identity.

Round-trip parse/resolve tests are especially important: tooling output should be validated as real Telos syntax, not snapshot text only.
