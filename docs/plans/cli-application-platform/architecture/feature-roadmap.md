# CLI feature roadmap

This roadmap separates core execution requirements from convenience features so the package can become useful before becoming feature-complete.

## Tier 0 — required for real CLI applications

### Typed parse core

Already substantially present:

- long options;
- short options and clusters;
- attached values;
- -- termination;
- flags/count flags;
- required/optional/default/repeated values;
- required/optional/rest positionals;
- typed value parsing;
- constraints;
- subcommands;
- help/version outcomes.

### Process integration

Required:

- System.args;
- System.argsBytes;
- telos run trailing argv transport;
- archon run trailing argv transport;
- deterministic exit semantics.

### Diagnostics

Before 1.0-style stabilization, ensure every parse error includes enough structured data to render:

- unknown option;
- missing value;
- invalid typed value;
- duplicate scalar option;
- missing required option/argument;
- unknown subcommand;
- constraint violation.

Do not make fuzzy suggestions part of the semantic error identity. Suggestions can be a presentation layer.

## Tier 1 — standard-library quality

### Global/inherited options

Support command trees where selected options are valid before or after subcommand boundaries according to an explicit rule.

Required design points:

- inheritance;
- duplicate/conflict behavior across levels;
- child shadowing;
- help projection;
- completion projection.

### Aliases

Model aliases explicitly:

- canonical spelling;
- visible alias;
- hidden compatibility alias;
- deprecated alias plus replacement.

All spellings map to one canonical binding key.

### Environment fallback

After System.env is available, optional binding metadata may describe an environment fallback.

Recommended precedence:

~~~text
argv > environment > typed default
~~~

Environment lookup should happen in a boundary/helper layer that keeps the scanner pure when feasible.

### Better help

Potential additions:

- headings/sections;
- examples;
- long descriptions;
- default display;
- possible values;
- environment source display;
- aliases/deprecations;
- command aliases;
- deterministic wrapping policy.

Keep a plain deterministic representation suitable for tests and non-TTY output.

### Rich completion model

CompletionItem should be able to express:

- option/argument/command;
- value kind/metavar;
- repeated/required state;
- possible values;
- hidden/deprecated state;
- file/path hints only as metadata.

Shell escaping/generation may live outside the core package.

## Tier 2 — compiler ergonomics

### deriving CliArguments

Support data types first.

Candidate rules:

- Bool + @flag -> presence flag;
- Int + @countFlag -> repeat count;
- scalar T + @option -> typed value option;
- Option<T> -> optional value;
- List<T> -> repeated value or rest depending on metadata;
- @argument -> positional;
- @flatten -> merge nested CliArguments schema;
- @short/@long/@valueName/@help/@hidden/@defaultValue -> descriptive modifiers.

Derivation must reject ambiguous or contradictory shapes at compile time.

Sum-type derivation can follow as subcommand derivation only after data derivation is stable.

### Static schema persistence

Publish a versioned descriptive schema for derived targets. Include enough structure for help/completion/compatibility tooling without executable closures or runtime values.

## Tier 3 — registered application commands

Add checked command execution only after the general registration-target callable bridge exists.

Potential high-level model:

~~~telos
class Commands {
  @command("serve", "Serve requests")
  serve(_ args: ServeArgs) -> Unit { ... }
}
~~~

A launcher discovers validated registrations, selects the command, parses ServeArgs.cli, and invokes the exact registered handler.

Do not make command names reflection lookups.

## Tier 4 — tooling products

### inspect

Potential command:

~~~text
archon inspect cli
telos inspect <artifact> cli
~~~

Output:

- command tree;
- options/arguments;
- requiredness/repeatability;
- value names;
- defaults where statically representable;
- aliases/deprecations;
- source/semantic identity;
- schema version.

### documentation

Generate CLI reference sections from the artifact schema and integrate with Telos documentation products.

### shell completion

Generate Bash, Zsh, Fish and PowerShell scripts from the same schema.

### compatibility diff

Classify changes:

Potentially breaking:

- remove command/option;
- remove alias relied on for compatibility;
- make optional input required;
- narrow accepted enum choices;
- change positional ordering/meaning.

Potentially compatible:

- add optional option;
- add command;
- add non-conflicting alias;
- expand accepted choice set.

## Deferred unless justified by a consumer

- response-file expansion;
- config-file merging;
- interactive prompts;
- terminal styling/theme framework;
- shell command strings;
- process spawning inside packages/cli.

These introduce unrelated IO/security policy and should not inflate the parsing core.
