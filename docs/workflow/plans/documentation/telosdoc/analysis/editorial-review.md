# Editorial review of the planned Universe Telosdoc

Status: second-pass review completed after drafting the P0/P1 comment set.

## Review objective

The drafts were reviewed as developer-facing API documentation, not as miniature specification prose. The target is the smallest comment that reliably gives a competent Telos developer the correct mental model at the use site.

The review optimized for five properties:

1. **hover value** — the opening paragraph must be useful without expansion;
2. **clarity** — category boundaries must be named directly rather than implied;
3. **essential information density** — each paragraph must change what the reader understands or chooses;
4. **local sufficiency** — basic use must not depend on `docs/spec`;
5. **mechanical durability** — examples and metadata should be checkable and should not encode unstable implementation details.

## Overall assessment

The first draft had the right semantic coverage but was too willing to repeat “when to use” framing and contained several subtle category ambiguities. The second pass reduced jargon, corrected those ambiguities, and moved advanced detail to the declarations that own it.

The resulting design is intentionally asymmetric:

- `Any`, `TypeForm`, `AnyForm`, `Kind`, `Meta<C>`, `Class`, and `Metaclass` receive rich conceptual comments;
- `Never`, `Dynamic`, relation traits, and value strata receive medium comments centered on one semantic distinction;
- obvious members remain one-line contracts;
- only behaviorally significant members repeat type-level concepts.

That asymmetry is a feature. Uniform comment length would reduce information density.

## Findings and improvements

### 1. `Any` and `AnyForm` were initially described too much like disjoint domains

Reified type-level forms are themselves Telos values, so they also belong to `Any`. The important distinction is specificity, not exclusion.

The revised comments now teach:

```text
Any
└── every Telos value, including reified type-level forms

AnyForm
└── values specifically known to be type-level forms

Type
└── type-level forms specifically known to be proper types
```

This is clearer than saying “Any is for values; AnyForm is for forms,” which can falsely imply that forms are not values.

### 2. `Class` must not be described as the exact runtime class of class objects

The first wording, “common runtime type,” risked collapsing the base type `Class` with a class object's exact metaclass.

The summary is now:

> The common base type of first-class class objects.

`Metaclass` then owns the exact runtime-class explanation. This preserves the distinction between a class object's common static/base classification and its exact runtime behavior.

### 3. `Metaclass` needs a category definition before inheritance detail

The most useful first sentence is not “defines class-side behavior”; that describes a responsibility but does not identify the object.

The revised opening is:

> Represents metaclass objects: the runtime classes of class objects.

Only after that definition does the comment explain class-side method ownership and parallel inheritance.

### 4. `Iterate` cannot promise repeatability

The initial draft leaned too strongly toward “repeatable iterable,” but current Universe provides `impl<I> Iterate for I where I |= Iter`, with `iter = self`.

The final draft therefore says:

- `Iterate` provides an iterator;
- collections *typically* return independent cursors;
- the trait itself does not promise freshness;
- concrete sources must document freshness when it matters.

This avoids a convenient but false abstraction.

### 5. `PartialOrd` must explicitly include `Ordering::Unordered`

The first trait draft inherited the current source's incomplete `@returns` wording. `Ordering` has an `Unordered` case, and that case is the semantic reason the trait is partial.

The revised draft makes the distinction central:

```text
PartialOrd -> may return Unordered
Ord        -> must never return Unordered
```

This is substantially more useful than simply saying “partial” versus “total.”

### 6. `Object` and `Value` should be explained through semantics, not representation jargon

Terms such as “reference-identity allocated” and “allocation-identity-free” are technically compact but poor entry-point language.

The drafts now prefer:

- `Object`: identity belongs to the particular object;
- `Value`: identity does not depend on which allocation represents it.

Allocation details remain useful only insofar as they establish the observable guarantee that copying, sharing, moving, or rematerializing a value cannot create new semantic identity.

### 7. `Data` should answer the developer's declaration choice

The useful question is not “what compiler structural machinery does Data use?” It is:

> Should I write a `data` declaration or a `class`?

The final comment says to use `data` when the value's state is exactly its declared components, and `class` when identity or mutable instance state is part of the abstraction.

That guidance is concise and actionable.

### 8. Examples should carry semantic weight

Several first-pass examples were more illustrative than mechanically durable. They were removed or replaced.

Changes include:

- removing an `Iter` example whose only purpose was to show two `next` calls;
- replacing speculative `Option`/`Result` pipelines with minimal typed examples;
- keeping `Meta<C>` examples because the subtype/class-object relationship is difficult to explain as clearly in prose;
- using `text` fences for kind/classifier relationships that are conceptual judgments rather than source expressions.

Before production transfer, all `telos` examples should be compiled or explicitly marked with the appropriate Telosdoc example mode.

### 9. Formal terms should appear after the mental model

`classifier`, `semantic membership`, `proper type`, and `kind` are legitimate public terms, but documentation should not begin by stacking them.

The drafts follow the pattern:

```text
plain-language role
→ concrete contrast/example
→ formal vocabulary
→ advanced relationship
```

For example, `Kind` first explains the type/kind analogy before discussing arrow kinds.

### 10. Cross-comment repetition is now deliberate

The review kept repetition only where editor-hover entry points demand it:

- `Meta<C>` and `Metaclass` each state their difference;
- `AnyForm`, `Type`, and `Any` each state the nearest relevant boundary;
- `Object` and `Value` each state that they are sibling strata;
- `Iter` and `Iterate` each state who owns traversal state.

Long conceptual explanations are not duplicated.

## Density review by declaration group

| Group | Assessment | Final strategy |
| --- | --- | --- |
| Type forms | High semantic density; current comments far too terse | Rich comments on category boundaries; compact member docs |
| Kind system | High density but advanced binder mechanics can overwhelm | Rich `Kind`; move binder details to `Parameter`, `BinderMode`, `BoundType` |
| Class/metaclass | High confusion risk | Rich `Class`/`Metaclass`/`Meta`; explicit diagram/contrast |
| `Any`/`Object`/`Value` | Foundational identity model | Rich `Any`; medium sibling-stratum comments |
| `Data`/`SumData` | Important declaration choice | Medium comments centered on declared state and variants |
| `Option`/`Result` | Familiar shape, high daily usage | Moderate comments focused on choice and propagation |
| `Iter`/`Iterate` | Stateful semantics easy to misuse | Rich enough to establish consumption, laziness, freshness limits |
| `Eq`/`Hash`/ordering | Small syntax, law-heavy contract | Compact law-oriented comments |

## Remaining production gates

### `Any` declaration ownership is settled

`Any` has one public identity. The canonical declaration is the root `primitive abstract base class Any`, and the `Any` class object is the runtime value of the top proper type `Any`.

The separate `intrinsic type Any` is duplicate transitional surface and should be removed. Telosdoc should attach the rich `Any` documentation to the root class declaration only and generated docs should expose one `Any` entry.

### Example validation

All source-fenced examples must pass the Telosdoc example pipeline after transfer. Planning prose must not be used as an excuse for unchecked examples in production.

### Link resolution

Cross-references such as [`Meta`], [`Class`], [`AnyForm`], and member references must be validated by the current Telosdoc resolver. Where a bare reference is ambiguous, use the canonical qualified reference form.

### `@since`

Do not add planned `@since` metadata to production comments until parser, artifact, and documentation-site support lands. Historical versions must not be guessed.

## Final editorial rules derived from the review

1. Define the category before describing its machinery.
2. Put the common confusion in the comment, not in a separate guide only.
3. Prefer a decision rule over a feature inventory.
4. Prefer one contrastive example over three trivial examples.
5. State laws where generic code depends on them.
6. Do not promise freshness, complexity, stability, or identity properties beyond the actual contract.
7. Treat representation language as suspect unless it explains an observable guarantee.
8. Keep member comments short once the type comment establishes the model.
9. Use formal type-system vocabulary consistently, but introduce it progressively.
10. Optimize for a developer who lands on one declaration from autocomplete and has not read the language specification.

## Quality conclusion

The revised draft set is ready as the planning baseline for production Telosdoc work. The remaining risk is no longer prose quality; it is synchronization with current source ownership, cross-reference resolution, and example/tooling support. Those should be treated as implementation gates rather than reasons to weaken the documentation model.