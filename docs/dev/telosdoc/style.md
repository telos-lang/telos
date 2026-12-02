# Writing style

## Summary first

Every public declaration SHOULD have a concise first paragraph. Foundational Universe declarations MUST have one.

The summary should:

- begin with the declaration's semantic role;
- use present tense;
- be understandable out of context;
- avoid 'This class...', 'This method...', and other filler when the noun can be stated directly;
- avoid repeating information already obvious from the signature unless that information is the semantic point.

Prefer:

```telos
/// A stateful, single-pass traversal that produces values of type `T`.
```

over:

```telos
/// This class represents an iterator of `T` values.
```

## Recommended information order

For semantically rich declarations, use this order unless another order is materially clearer:

1. **Summary** — what the declaration represents or does.
2. **Conceptual semantics** — the minimum model required for correct use.
3. **When to use** — decision guidance relative to neighboring abstractions.
4. **Important behavior** — mutation, ordering, identity, inheritance, laziness, exhaustion, ownership, etc.
5. **Example** — idiomatic use or a clarifying contrast.
6. **Complexity / errors / safety** — only when relevant.
7. **Relationships / see also** — nearby declarations worth exploring.

Do not mechanically add empty sections. Short declarations should remain short.

## Section headings

Use descriptive Markdown headings for substantial declaration docs. Prefer level-two headings inside a declaration comment:

```telos
/// Summary.
///
/// ## When to use
/// ...
///
/// ## Example
/// ...
```

Recommended headings include:

- `## When to use`
- `## Semantics`
- `## Example` or `## Examples`
- `## Complexity`
- `## Errors`
- `## Safety`
- `## Relationship to ...`

Avoid generic headings such as `Details`, `Notes`, or `Information` when a more specific heading exists.

## Mechanical formatting

Use one space after the doc marker:

```telos
/// Summary text.
//! Module summary.
```

Separate prose paragraphs and sections with an empty doc line (`///` or `//!`). End sentence-style summaries and prose with normal punctuation.

Wrap prose for source readability. In the absence of a formatter-enforced Telosdoc width, aim for roughly 100 columns including the doc marker, while allowing code, declaration references, and URLs to remain intact when wrapping would make them harder to read.

Use backticks for identifiers, source expressions, literal values, and short signatures. Use fenced blocks for multi-line source or diagrams.

Prefer `-` for unordered Markdown lists and keep list items grammatically parallel.

## Voice and grammar

Write direct declarative prose. Prefer active voice where natural.

Use:

- 'Returns the first element.'
- 'Iteration preserves insertion order.'
- 'Calling `next` advances the iterator.'

Avoid:

- 'Will return the first element.'
- 'It should be noted that iteration preserves insertion order.'
- 'The iterator is advanced by calling `next`.'

Use second person sparingly. 'Use `Meta<C>` when...' is appropriate decision guidance; most semantic statements should describe the API directly.

## Terminology

Use one canonical term for each public concept. Do not switch between compiler terminology and developer terminology.

For foundational type-system documentation, prefer developer-facing terms such as:

- **value** — an ordinary Telos value unless qualified;
- **proper type** — a type that classifies values;
- **type-level form** — a reified type-level entity such as a proper type or type constructor;
- **kind** — a classifier of type-level forms;
- **class object** — the first-class runtime object associated with a class declaration;
- **metaclass** — the runtime class of a class object.

If a term is essential but unfamiliar, define it at first use. Do not assume readers know internal phrases such as 'canonical membership kernel', 'witness', 'carrier', 'elaboration', or 'closedness'.

## Explain relationships explicitly

When two declarations are likely to be confused, name both and state the difference directly.

Prefer:

```telos
/// `Meta<C>` classifies class objects according to their instance type.
/// It is not the runtime metaclass of a class; that is [`Metaclass`].
```

over:

```telos
/// A metatype for `C`.
```

## Examples

Examples SHOULD demonstrate a decision, guarantee, or non-obvious behavior. Keep them short and focused.

Good examples:

- show normal idiomatic code;
- use realistic names;
- include the expected value or consequence when that clarifies semantics;
- isolate one concept at a time;
- compile or intentionally fail under the declared example mode where checking is available.

Avoid examples that:

- merely call the declaration with arbitrary literals;
- depend on unrelated setup;
- use internal compiler APIs;
- demonstrate implementation artifacts rather than supported source behavior.

## Complexity and allocation

Document performance when it affects API choice or when the surface syntax could create a misleading expectation.

Examples:

```telos
/// ## Complexity
/// Constant-time indexed access.
```

```telos
/// ## Complexity
/// Linear in the number of elements. Produces a new collection.
```

Do not state micro-implementation facts such as exact allocation counts unless they are contractual and intentionally stable.

## Failures and exceptional behavior

State recoverable error results in prose when they are central to normal use. Use `@raises` for declared raised diagnostics/errors.

Preconditions should be precise:

Bad: 'The index should be valid.'

Good: 'The index must be in `0..<size`.'

If misuse traps, panics, raises, or returns an error, describe the behavior using Telos's actual public terminology rather than a generic word.

## Cross-references

Use inline declaration references when the related declaration is part of the explanation:

```telos
/// Use [`Iterable`] when repeated independent traversal is required.
```

Use `@see` for supplemental related API after the body. Do not replace explanatory prose with a list of links.

## Duplication

Do not duplicate long conceptual chapters across many declarations. Do repeat the one or two sentences necessary to prevent a common category error at each relevant declaration.

## What not to write

Avoid:

- 'internally', 'under the hood', or 'the compiler stores...' unless implementation is the documented API;
- specification IDs such as `TYPE-ONE-MEMBERSHIP`;
- references like 'as defined in section 7.3 of the spec';
- migration notes and historical names;
- TODOs disguised as public semantics;
- unsupported promises inferred from today's implementation.

Public documentation should read as though the current API was designed intentionally in its present form.