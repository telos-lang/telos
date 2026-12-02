# Granular pattern book authoring plan

**Status: active planning baseline, 2026-12-01.** The developer resource's pattern section is a cookbook organized as named chapters, not an exhaustive sequence of abstract feature surveys.

## Structure

The [pattern book](../patterns/README.md) is the entry point. Categories group related families. A head chapter explains the general pattern; a named recipe chapter explains one distinctive variant. Each family has a physical head-chapter plan, and each recipe has a planned filename, concrete example objective, source seed and stable identifier in the [chapter catalogue](../patterns/chapter-catalogue.json).

Do not create empty recipe files. Create a recipe when it has a substantial chapter draft and source bundle or a clearly labeled spec-level example. As recipes are authored, replace their planned filename in the head plan with a link, and update the catalogue state. Head plans are not completed head chapters.

## Authoring waves

| Wave | Priority | Families and first recipes |
|---|---|---|
| 1 | P0 | Semantic Scalar: nominal identifier; Validated Construction: smart constructor and transitions; Closed Sum: case payload; Capability Contract: segregation and law-bearing trait; Typed Pipeline: associated-stage composition |
| 2 | P0 | Derived Capability: blanket adaptation; Iterator: pull cursor and cursor factory; Collection Builder: typed collector; Typed Failure; Invariant Testing |
| 3 | P1 | Shape Composition, Typed Variadic, Indexed Algebra, Type-State, Static Computation and Dimensional Algebra |
| 4 | P1 | Strategy, Operation Capability, Multimethod, Structural Contract, Forwarding |
| 5 | P1/P2 | Decorator: semantic, associated-preserving and typed interceptor first; logging, tracing, metrics and auditing next; then contracts, authorization, memoization, retry, timeout, transactions and single-flight |
| 6 | P2 | Authority Delegation, Surface Adapter, Decorator Stack, Typed Router, Semantic Mirror, checked boundaries and behavioral tooling |
| 7 | P1/P2 | Application architecture, environment substitution, resource scope, events and revisioned repositories; compose verified recipes into case studies |

Waves can overlap; do not block foundational authoring on unfinished proxy or reflection support. Within a family, draft the head with one complete representative example first. Then author and verify children incrementally. A family need not wait for every variant to publish a verified head.

## Migration

Preserve existing broad drafts in place until their relevant content is incorporated into named chapters. Keep their incoming links and example IDs working; on retirement, replace with a short navigation page or update all links/registry entries together. The chapter catalogue maps all prior 85 editorial identifiers and all 38 numbered historical headings actually found (1, 3–39). Historical pattern 2 is not present as a numbered heading in the inspected baseline and is not fabricated.

Every historical pattern has one primary destination; related recipes can cross-reference it. The new granularity additionally identifies independent patterns that were previously embedded in a larger discussion. Historical headings and source seeds still require semantic/API review.

## Quality gates

Use the [recipe standard](../patterns/recipe-standard.md). A finished recipe explains the problem, shows full source, breaks it down, demonstrates expected/observed behavior, distinguishes guarantees from obligations, and links verification. Prefer a few coherent complete examples to many snippets. A recipe should be independently navigable and useful as a cookbook entry.

No language redesign or implementation claim is authorized by adding a chapter plan. Link blockers to the existing task workspace rather than inventing a passing test.

## First authoring increment

Three head drafts now include full representative sources: Semantic Scalar, Validated Construction and Typed Pipeline. Five named recipes are authored (Nominal Identifier, Phantom-Indexed Identifier, Smart Constructor, Invariant-Preserving Transition, Associated-Stage Composition). Their five positive and three negative loose-source files are registered and parse-checked; semantic and execution gates remain pending. Next: Closed Sum, Capability Contract and the remaining Wave 1 recipes.

## Visual authoring

The [visual documentation system](../visuals/README.md) now provides reusable static semantic components. Use organizational maps in family heads and relationship-specific views in recipes. Prefer semantic accuracy and complete source over decorative diagrams.
