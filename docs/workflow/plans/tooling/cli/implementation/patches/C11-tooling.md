# C11 — CLI tooling consumers

## Objective

Use C8's source-free descriptive CLI schema as shared infrastructure for developer tooling.

No C11 tool may discover a CLI by executing arbitrary application initialization.

## 1 — telos inspect cli

Extend existing artifact inspection with a CLI view.

Human output should show:

- target;
- command hierarchy;
- options/arguments;
- required/repeatable;
- aliases/deprecations;
- value names/default/environment metadata;
- version/help;
- schema version in detailed mode.

Provide a stable versioned machine-readable form for IDE/tool consumers.

## 2 — Archon integration

Archon should reuse the same artifact decoder/library rather than parse the binary section independently.

Choose UX consistent with current command taxonomy, such as an inspect subcommand or info flag. Avoid a second schema representation.

## 3 — shell completion generators

Recommended ownership:

~~~text
packages/cli / CLI_SCHEMA:
  shell-independent semantics

tooling layer:
  Bash
  Zsh
  Fish
  PowerShell
  shell-specific escaping and script format
~~~

Each generator owns quoting/escaping fixtures.

## 4 — documentation

Generate command reference pages/sections from CLI_SCHEMA.

Documentation should include command hierarchy, options, arguments, defaults, environment metadata, aliases/deprecations, examples, and source navigation where stable identity permits it.

No guest execution is necessary.

## 5 — LSP/editor features

Expose reusable library data for:

- command/option hover;
- possible values;
- deprecation;
- source declaration navigation;
- completion for run configurations and manifests.

Do not let the LSP maintain its own binary CLI schema decoder.

## 6 — compatibility diffing

Classify semantic changes using stable binding/command identity.

Breaking examples:

- remove command/option;
- rename without retained alias;
- optional -> required;
- repeated -> scalar;
- positional role/order change;
- remove accepted choice;
- tighten a constraint in a way that rejects previously valid invocations.

Usually compatible:

- add optional option;
- add command;
- add compatibility alias;
- broaden accepted choice set.

Behavioral/needs-review:

- default changes;
- environment fallback changes;
- help-only changes;
- deprecation without removal.

Diff identity first and spelling second; rendered help text is not a semantic diff source.

## 7 — source-free requirement

Every tool must work with artifact only, source unavailable, and guest initialization disabled.

An artifact without CLI_SCHEMA returns a clear "no statically published CLI schema" result.

## 8 — schema-version handling

Consumers accept supported versions, reject unsupported versions with actionable diagnostics, and never guess unknown binary layouts.

## Required tests

- human inspect golden;
- machine output snapshot;
- each shell generator;
- documentation generation;
- no-source/no-execution proof;
- missing-section behavior;
- compatibility diff corpus;
- malformed/oversized artifact rejection inherited from artifact decoder.

## Forbidden shortcuts

No Self.cli execution for inspection, no compatibility diff by rendered help text, no shell syntax embedded in the core schema, and no duplicated binary decoders across tools.

## Exit criteria

One persisted schema feeds inspect, completion scripts, documentation, LSP, and compatibility analysis without guest execution.
