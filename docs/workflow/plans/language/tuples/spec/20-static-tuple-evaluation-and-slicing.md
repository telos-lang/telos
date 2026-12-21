# Static Tuple evaluation and slicing

**Status:** Draft static-evaluator specification  
**Depends on:** `03-variadic-binders-as-tuple-values.md`, `19-static-tuple-backing-and-views.md`
**Owns:** Checked static evaluation, demand classification, residual computation and failure/budget outcomes.

## Purpose

This document defines static evaluation of Tuple construction, expansion, indexing, iteration, lane projection, and slicing after the static Tuple representation gains full positional/labeled topology.

The static evaluator must be able to evaluate the same closed immutable Tuple values that runtime execution can represent.

## Verified current gap

The current source evaluator accepts only positional Tuple literals.

In `telos-semantic/src/static_eval/machine.rs`, Tuple literal evaluation rejects:

```rust
TupleLiteralEntry::Labeled { .. }
| TupleLiteralEntry::Expand { .. }
    => UnsupportedExpression
```

Current static Tuple iteration reads a flat `StaticTupleId` element array.

By contrast, Pack evaluation already supports richer positional/labeled construction and iteration through the static Pack backing/view machinery.

This is an implementation asymmetry, not a semantic reason to keep Pack.

## Target capability

A const/static context may evaluate any Tuple expression whose complete result can be determined under ordinary static-evaluation rules, including:

```telos
(1, 2)
(name: "A", enabled: true)
(1, 2, name: "A")
(*xs, y: 3)
(**fields)
(***parts)
```

provided each expansion source and computed label is statically known and satisfies the corresponding Tuple construction rules.

## Evaluation order

Static Tuple construction follows source evaluation order exactly.

For each entry:

- positional value expression is evaluated at its source position;
- labeled key expression, where computed labels are supported by the checked construction, is evaluated before its value according to the same source ordering used at runtime;
- expansion operands are evaluated at the expansion position before later entries.

Static evaluation may canonicalize the final immutable representation only after all source effects/diagnostics relevant to the static evaluator have been accounted for.

## Checked-construction authority

The static evaluator must consume semantic lowering/checking products for Tuple construction.

It must not independently infer expansion legality from AST syntax.

For a checked Tuple construction, the semantic product should tell static evaluation enough to determine:

- positional contribution;
- static labeled contribution;
- computed label requirement;
- positional/labeled/complete expansion mode;
- exact result type/shape where proven.

This authority is **not complete in the current checker**. `synthesize_tuple_literal` records static label names when available and analyzes expansion operands, but a computed `ProductLabel::Computed` does not currently have a dedicated checked label-evidence/construction-plan record comparable to the sequence-literal expansion side tables. Runtime compilation handles the computed label through the dynamic argument builder and the VM enforces that the result is a Symbol.

Therefore supporting computed labels in static evaluation requires one of:

1. extending the checked Tuple construction product with computed-label expression/type/effect authority; or
2. a checker-owned per-entry side table that static evaluation can authenticate.

The static evaluator must not invent that authority merely by re-parsing the AST.

If semantic checking did not establish a valid Tuple construction, static evaluation must not manufacture one.

## Positional entry

A positional entry appends one static child to the positional lane.

The child must be a static value allowed in the surrounding evaluation context.

## Static labeled entry

A static label appends:

```text
StaticSymbolId
+
StaticValueRef
```

to the labeled lane.

The `StaticSymbolId` must be interned from the **canonical exact Symbol spelling**, including selector/subscript shape where applicable. Static evaluation must not use the lossy checker helper that keeps only a selector's base name.

The existing `canonical_symbol_spelling` helper in static evaluation demonstrates the required Name/Selector/Subscript normalization. The implementation should centralize this authority with checker/compiler label normalization rather than maintaining divergent encoders.

Selector patterns are not exact Symbol labels and are rejected.

Duplicate labels are rejected after canonical Symbol normalization. A statically proven duplicate may be rejected during checking. For a checked runtime-shaped construction that is evaluated statically, the reservation/validation and value-evaluation order must match the builder contract in spec 18; do not evaluate a value after an earlier label failure if the runtime would not.

## Computed label

If the language permits a computed label at this construction site, static evaluation succeeds only when the label expression produces a canonical static Symbol.

The failure for a statically known non-Symbol must match the runtime computed-label contract (currently `ComputedLabelNotSymbol`), rather than being silently coerced into text or treated as an ordinary field key.

A dynamic/unknown label makes the expression non-static/residual according to the evaluator contract rather than forcing a runtime-shaped static placeholder.

## Positional expansion

For:

```telos
(*source)
```

static evaluation appends the source's statically enumerable positional contribution.

When the checked expansion specifically requires Tuple semantics, a static Tuple source exposes only its visible positional lane.

Other statically expandable sequence families retain their own expansion contracts.

## Labeled expansion

For:

```telos
(**source)
```

the static evaluator appends statically known labeled entries in canonical encounter order.

Duplicate labels against prior entries are rejected.

A static Tuple source contributes only its visible labeled lane.

Record/Map-like sources, if admitted by ordinary language semantics, use their respective static expansion rules.

## Complete expansion

For:

```telos
(***source)
```

a static Tuple contributes:

1. visible positional entries;
2. visible labeled entries.

Both lanes are appended without converting the source into a separate Pack value.

## Expansion from Tuple view

Expansion of a static Tuple view must read directly from the visible backing ranges.

It must not flatten the source into a temporary root Tuple before contributing its lanes.

The result construction may still create a fresh backing if it combines multiple sources.

## Unit expansion

Unit contributes zero entries to `*`, `**`, and `***` where Tuple expansion semantics admit the corresponding lane.

No placeholder static Tuple is created.

## Construction completion

After all entries are evaluated:

```text
no entries
    → Unit

otherwise
    → intern_tuple(positionals, labeled)
```

The evaluator does not produce StaticPack.

## Static slicing

A statically known Tuple range operation should use `intern_tuple_slice` when:

- the receiver is a static Tuple;
- range bounds normalize statically;
- no runtime-only behavior is required.

The result is O(1) in selected length at the store representation boundary.

The same two-stage Range rule as runtime applies (spec 13 owns the error and normalization contract; 15 owns coordinate decomposition; 25 owns static result typing):

1. canonical endpoint normalization;
2. descending normalized bounds become an empty slice.

## Static positional projection

`tuple.positionals` returns:

- Unit when no visible positional entries exist;
- an existing positional-only Tuple when the receiver already has no labeled lane;
- otherwise a shared-backing Tuple view with an empty labeled range.

It does not copy children.

## Static labeled projection

`tuple.labeled` analogously returns:

- Unit when empty;
- receiver when already labeled-only;
- otherwise a view with an empty positional range.

## Static integer indexing

A statically known integer index resolves through the same normalized total-order indexing contract as runtime Tuple.

Negative integer indices count from the end. The successful payload is the exact child static value, not a singleton Tuple; safe at returns the appropriately specialized Option and raising subscript returns the payload or raises. Do not conflate the raw store read with the checked operation.

## Static Symbol lookup

A statically known Symbol lookup reads only the visible labeled lane.

A missing label follows the public operation's static error/Option behavior.

Hidden labels in the backing are not observable.

## Structural property projection

For a statically typed and statically valued Tuple:

```telos
t.0
t.name
```

the evaluator consumes the already-resolved structural projection coordinate from semantic lowering.

It does not perform method/DNU lookup for a checked structural site. A colliding resolved getter remains an ordinary callable and is evaluated under its own authority.

If the Tuple value is available statically, the projection directly returns the child static value.

## Checked lookup specialization

Static integer/Symbol/range access consumes the resolved canonical callable or structural proof and the specialized expression type from `25-tuple-lookup-and-slice-shape-calculus.md`. Static evaluation must preserve Option versus raising semantics, evaluate required receiver/key expressions in order, and observe only visible view entries. A runtime concrete value may be more precise than the checked expression type without retroactively changing that type. Static evaluator and runtime normalize negative indices and range bounds identically.

## Static iteration

Tuple static iteration traverses visible components in total Tuple order:

```text
all visible positionals
then
all visible labeled values
```

Iteration yields values, not labels, unless a dedicated labeled-entry API explicitly requests labels.

The static cursor should carry Tuple view identity plus current index rather than eagerly collect visible components.

## Cursor representation

The existing `StaticIterationCursor::Tuple` currently stores a flat Tuple ID and length.

The target cursor may remain structurally similar if `StaticTupleId` now identifies a view.

It needs only:

```text
tuple id
visible total length
current index
```

and uses the store's representation-neutral total-index accessor.

There is no separate Pack cursor for first-class ordered products in the completed model.

## Static exactness

Tuple `===` during static evaluation compares:

- visible positional count;
- visible label sequence;
- corresponding children recursively by exactness.

Backing identity is irrelevant.

This allows root/view equivalence without materialization.

## Static equality/hash

Where ordinary Tuple `==` and `hash` are statically evaluable, they consume visible Tuple semantics only.

They must not depend on:

- static backing ID;
- slice descriptor ID;
- imported artifact table indices.

## Static type of construction

A fully evaluated Tuple literal has a closed visible Tuple value shape with fixed entries corresponding to the constructed lanes. Each fixed entry retains its canonical label and the concrete value's authenticated type information under the ordinary static/runtime type derivation contract; it need not equal a broader checked component annotation.

Static evaluation does not reinterpret a concrete finite value as an open Tuple merely because the source type annotation was open; the value itself is finite.

The surrounding expression type remains whatever semantic checking established.

## Residualization

If an otherwise static Tuple expression contains an unknown/dynamic child or expansion, residualization may preserve the checked Tuple construction rather than rejecting the entire body, according to existing static residual rules.

A residual Tuple must retain:

- entry order;
- labels;
- expansion modes;
- checked construction authority.

It must not residualize into Pack merely because expansion is involved.

## Static residual algebra

Existing residual data currently contains separate Tuple and Pack value cases:

```rust
Tuple {
    elements,
    result_type,
}

Pack {
    positionals,
    labels,
    labeled_values,
    result_type,
}
```

The Pack residual is confirmed to be **first-class value residual state**, not private call assembly: it is produced when specializing/evaluating the intrinsic Pack data constructor, requires a proper Pack result type, participates in `StaticValueDomain::ValueType`, and specializes back into `intern_pack_static_values`.

Stable Tuples therefore converges these value residuals into one lane-capable Tuple residual, conceptually:

```rust
Tuple {
    positionals: Box<[StaticEvalTerm]>,
    labels: Box<[Box<str>]>,
    labeled_values: Box<[StaticEvalTerm]>,
    result_type: TypeId,
}
```

or an equivalent checked construction representation.

The unified Tuple residual must validate:

- labels/value arity;
- label uniqueness;
- positional-before-labeled topology;
- Tuple/Unit-compatible result type;
- every child residual reference.

Private call-argument residual/evidence structures, where they exist elsewhere, are **not** converted into first-class Tuple residual values merely because they use positional/labeled lanes. They remain private call-shape IR under neutral terminology.

The lane-separated illustration is valid only after all ordering-sensitive computations and label reservations have resolved. An unresolved computed label, expansion, or effect/dependency-sensitive child MUST retain a source-ordered checked construction plan (with entry mode, label reservation, payload, exact lexical dependencies, and any already completed prefix) or equivalent evidence preserving evaluation and failure order. Resume without replaying completed effects or moving a later payload before earlier label validation. A lane-separated residual alone is not sufficient for unresolved construction. Normalize to lane-separated backing only when the remaining semantics are equivalent.

## Type-level Pack terms are separate

This specification removes first-class **value** Pack from static evaluation.

It does not require immediate deletion of compiler type-level terms such as:

```text
TypePack
LabeledTypePack
CompleteTypePack
```

when those are static-domain IR for variadic type computation.

Static iteration modes over those terms may remain specialized.

They must not be confused with a first-class `StaticValueData::Pack`.

## Failure behavior

Static evaluation fails closed or residualizes according to the ordinary evaluator contract when:

- a computed label is not statically a Symbol;
- an expansion source is not statically enumerable under its checked expansion contract;
- label duplication is detected;
- a static child belongs to the wrong store lineage;
- slice coordinates cannot be normalized statically;
- a required operation is not admitted in the static-evaluation subset.

It does not silently fall back to Pack.

## Budget accounting

Tuple construction/expansion must charge static-evaluation work proportional to actual work performed.

O(1) backing-view slicing should not charge proportional to the slice length merely because the logical result contains many entries. Separately charge actual semantic shape analysis, exact type interning, and required static-key evaluation under spec 25; their cost is not guaranteed constant. Required static-key evaluation exhaustion is a diagnostic, not a widening policy.

Iteration and expansion remain proportional to entries actually visited/copied into another construction.

This is important so representation improvements also improve semantic-query/static-eval budgets.

## Import parity

A static Tuple imported from an artifact must behave identically to one evaluated in the current session.

The evaluator must not branch semantically on whether the backing lives in:

- frozen prefix;
- local overlay;
- compatibility-imported old Pack data.

Compatibility import should canonicalize first.

## Required tests

The static evaluator needs fixtures for:

- positional Tuple literal;
- labeled Tuple literal;
- mixed Tuple literal;
- computed static Symbol label;
- duplicate label rejection;
- positional expansion;
- labeled expansion;
- complete expansion;
- expansion from static Tuple root;
- expansion from static Tuple view;
- empty result → Unit;
- range slice;
- positional/labeled projection;
- integer lookup;
- Symbol lookup;
- structural `.0` and `.label` projection;
- static iteration over mixed Tuple;
- exactness root vs view;
- residualized Tuple expansion;
- static-evaluation budget for O(1) slice;
- imported Tuple parity.

## Deletion gate

The current static evaluator Pack value paths may be removed only after:

- every first-class Pack-producing static construction has a Tuple equivalent;
- every Pack-value iterator consumer uses Tuple;
- residual Pack value construction has migrated;
- artifact import canonicalizes explicitly admitted old Pack static values or rejects/rebuilds incompatible products under 28/31;
- type-level Pack-term iteration has been separated from value Pack terminology.

Removing StaticPack before these gates would strand existing semantic consumers.

## Static demand outcomes and source diagnostic boundary

A required static key observation is classified independently of whether an ordinary runtime expression can later be optimized: resolved canonical value, unresolved dependent static term, genuinely runtime expression, or a required evaluation that is pending/blocked/invalid/exhausted/cancelled. The last group uses the normal static evaluator/query dependency and diagnostic contracts. It is not equivalent to a runtime key and cannot silently select a broader signature. A lexical const or generic static argument participates in required demand through its existing authority; a runtime immutable parameter or optimizer-propagated constant alone does not.

Demand must retain the exact checked expression site, lexical generic environment and static-value dependencies, using ordinary scheduling and cycle reporting rather than recursively demanding the unfinished containing body. Construction keys and lookup keys share this owner/demand protocol (02/25/27); G2 establishes it for construction and G4 consumes it for canonical callable refinement, not a second scheduler. Imported reduced constants require authenticated owner/value authority and portable dependency closure under 31/41. A dependency-only imported owner is not thereby a reusable source computation. Reuse the session-owned StaticConstantDemandDriver and typed StaticExecutionOwner frontier already present in the implementation. The local value-domain callable/definition graph and V57 imported operational applications do not establish general kinded/assumed/family execution or cross-package early acquisition. Use existing ordinary owner scheduling and preserve cancellation, budgets, exact observed edge replacement and diagnostic authority; do not install a separate Tuple evaluator. A resolved static evaluator product is consumed by 25 before final result checking. Residual static terms retain the checked canonical operation and static key dependency. Import revalidates the same authority and relevant dependency revision.

A statically impossible raising key in an ordinary source check is a diagnostic (25). A generic source body accepted with a dependent potentially failing lookup may later instantiate to an impossible key; execution of that accepted operation retains its raise behavior, unless an independently specified generic well-formedness obligation rejects the instantiation. Optional folding never introduces a new source error or changes inferred type. Static evaluation of an actual raising operation propagates the ordinary static failure; do not turn it into None or Unit. Safe impossible operations still evaluate required operands and construct the appropriate specialized absence.
