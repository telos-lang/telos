# Telos developer resource

Status: active developer resource · Guide vertical slice added 2026-12-05

This workspace is the reader-facing resource for people building software in Telos. It teaches how to think, design, implement, test, and maintain Telos programs. It is not a second language specification and is not the compiler contributor wiki.

## Navigation

| Resource | Purpose |
|---|---|
| [Roadmap](planning/roadmap.md) | Scope, milestones, priorities and acceptance criteria |
| [Information architecture](planning/information-architecture.md) | Intended publication structure and learning paths |
| [Editorial policy](planning/editorial-policy.md) | Source authority, writing, examples and terminology |
| [Migration inventory](planning/source-inventory.md) | Existing material to reuse and reconcile |
| [Telos Guide](guide/13-authority-and-capabilities/README.md) | Main programmer guide; Chapter 13 is the first published vertical slice |\n| [Philosophy](philosophy/README.md) | Principles and rationale |
| [Learning path](learn/README.md) | Progressive tutorials |
| [Idioms](idioms/README.md) | Practical language-level recipes |
| [Design patterns](patterns/README.md) | Pattern catalogue and writing backlog |
| [Capability-oriented programming](patterns/capabilities/README.md) | Detailed pattern programme |
| [Style](style/README.md) | Proposed programming and documentation conventions |
| [Architecture](architecture/README.md) | Cross-cutting application design |
| [Case studies](case-studies/README.md) | Integrated examples based on real packages |
| [Verification](verification/README.md) | Example lifecycle, reproducibility and release gates |

## Boundaries

- [Language specification](../../../../docs/spec/lang) defines semantics. Guidance here never overrides it.
- [Universe specification](../../../../docs/spec/universe) and actual exported package source define library contracts.
- [Compiler wiki](../../../../docs/wiki/index.md) is for implementation knowledge, not end-user instruction.
- [Tasks](../../../../docs/tasks) tracks implementation defects; this workspace links to defects rather than duplicating tickets.

The initial contents are editorial plans and draft outlines. They are not certification that any proposed snippet compiles. No example becomes runnable documentation without the verification evidence defined in this workspace.

## Pattern book authoring

The [granular pattern-book plan](planning/pattern-book.md) and [recipe standard](patterns/recipe-standard.md) organize patterns as named head chapters and focused sub-pattern recipes with complete source, walkthroughs and demonstrations.

## Visual documentation

[Visual documentation system](visuals/README.md): semantic diagrams, static SVG tooling, visual conventions and component gallery.

## Website

The official book application is maintained at apps/telos-homepage. The reading experience, semantic atlas and source/specification reference are generated from this content and the repository's authoritative sources. See the application README for local development and production build instructions.

## Interactive guide

[Inside a Telos object](guide/14-inside-a-telos-object/README.md) — recursively explore an example value, its class, and surface projection results.
