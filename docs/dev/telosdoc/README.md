# Telosdoc content and style guide

This directory defines the contributor-facing standard for documentation comments in Telos source, with particular emphasis on `packages/universe`.

Telosdoc is part of the public API surface. A declaration's documentation should let a competent Telos developer understand what the declaration means, when to use it, what behavior may be relied on, and how it relates to neighboring abstractions without requiring the language specification or compiler source.

## Guide

- [Principles](principles.md) — purpose, audience, priorities, and the boundary between public semantics and implementation detail.
- [Writing style](style.md) — summaries, structure, terminology, examples, cross-references, and prose rules.
- [Declaration guidance](declarations.md) — what to document for modules, types, traits, functions, methods, properties, constructors, data cases, and type-level declarations.
- [Directives and syntax](directives.md) — supported Telosdoc directives, links, Markdown structure, and checked examples.
- [Universe guidance](universe.md) — stricter rules for foundational Universe declarations and type-system concepts.
- [Canonical examples](examples.md) — model documentation for `AnyForm`, `Kind`, `Meta<C>`, `Class`, and `Metaclass`.
- [Review checklist](review-checklist.md) — a compact checklist for authors and reviewers.

## Status

This guide is the default documentation standard for new and substantially revised Telos APIs. Existing comments do not become correct merely because they predate this guide; when a declaration is touched, improve its documentation when doing so is reasonably scoped.

The guide distinguishes:

- **required content**, which affects whether the public contract is understandable or complete;
- **recommended content**, which should be included when it materially helps developers;
- **optional detail**, which is appropriate only when the declaration's semantic density warrants it.

Documentation length is not the goal. Useful semantic coverage is.

## Core rule

> Document the programmer-visible contract and conceptual model, not the machinery used to implement them.

A good Telosdoc comment should answer the questions a developer has at the use site:

1. What is this?
2. When should I use it?
3. What observable semantics and guarantees can I rely on?
4. What important limitations, failure modes, costs, or edge cases exist?
5. How does it differ from the nearby abstraction I am likely to confuse it with?
6. What does idiomatic usage look like?

Compiler phases, lowering strategy, VM representation, canonicalization machinery, proof artifacts, internal IDs, registry details, and specification section numbers are not substitutes for those answers.

## Scope

The rules apply to both outer declaration documentation (`///`) and module/package documentation (`//!`). Universe uses a stricter interpretation because its public declarations define much of Telos's developer-facing semantic vocabulary.

Later guide and reference documentation may provide longer tutorials and cross-links. Telosdoc must remain useful before those links exist.