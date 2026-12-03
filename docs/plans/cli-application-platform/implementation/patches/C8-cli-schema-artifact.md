# C8 — derived subcommands and source-free CLI schema artifact

## Objective

Add sum/subcommand derivation and publish compiler-proven descriptive CLI schemas for static tooling.

## Part A — sum/subcommand derivation

After C7 product derivation stabilizes, support an explicitly specified sum mapping.

Candidate shape:

~~~telos
data Command {
  Serve(ServeArgs)
  Check(CheckArgs)
} deriving CliArguments
~~~

Each case becomes a subcommand; payload types provide CliArguments.

Before implementation specify:

- command-name inference and casing;
- case help/documentation source;
- explicit command-name override;
- nullary command behavior;
- generic/refined case legality;
- duplicate name diagnostics;
- hidden/deprecated command metadata when later available.

Do not infer these ad hoc from current case spelling.

## Part B — dedicated artifact section

Recommendation: add an optional known CLI_SCHEMA section using the next available tag only after the artifact contract is accepted.

Primary owners:

~~~text
telos-compiler-artifact/src/section.rs
new telos-compiler-artifact/src/cli_schema.rs
container/payload readers
compiler artifact capture/export
telos inspect
~~~

## Portable schema requirements

PortableCliSchemaV1 should contain descriptive data only:

~~~text
target identity
command tree
name / summary / version
options
positionals
constraints
source/semantic identity where available
future aliases/deprecations/value-source metadata
~~~

Never serialize:

- Decoder<T>;
- closures;
- ValueParser runtime functions;
- heap handles;
- VM-local Symbol numeric ids;
- callable capabilities.

## Stable binding identity

Runtime CliSchema uses Symbol as a convenient key, but artifact schemas need stable identities.

Use either:

- stable field/component declaration identity; or
- deterministic schema-local binding ordinal plus canonical stable name.

Constraints reference those portable binding IDs.

The decoder validates every reference.

## Versioning and limits

Create explicit schema/version constants and allocation limits for:

- number of CLI targets;
- command nodes;
- tree depth;
- options;
- positionals;
- constraints;
- aliases;
- total text/string bytes.

Follow telos-compiler-artifact allocation-budget patterns.

## Determinism

Preserve user-visible declaration order when it affects help/completion.

Sort only semantically unordered collections. Identical semantic inputs must encode identically.

## Emission boundary

Initially emit CLI_SCHEMA only for compiler-proven schemas such as derived CliArguments and derived command sums.

Do not execute arbitrary manual Self.cli during compilation or inspection.

An executable with a manual CLI may legitimately have no static schema.

## Inspection

Add source-free inspection, conceptually:

~~~text
telos inspect <artifact> cli
~~~

Human and machine-readable forms should show:

- target identity;
- command hierarchy;
- options/arguments;
- required/repeatable;
- version/help;
- schema version.

An artifact without CLI_SCHEMA reports "no statically published CLI schema" rather than failing artifact validation.

## Required tests

- codec round trip;
- deterministic bytes;
- malformed binding reference rejection;
- duplicate/collision rejection;
- maximum count/depth/text budget rejection;
- unsupported schema version;
- artifact with no CLI_SCHEMA;
- source-denied inspection;
- derived schema matches runtime/manual descriptive expectations.

## Forbidden shortcuts

No runtime CliSchema heap serialization, no VM-local Symbol IDs, no application initialization during inspect, and no hiding the product inside unrelated ATTRIBUTES or PRESENTATION records without an explicit architecture decision.

## Exit criteria

Supported sum derivation works, CLI_SCHEMA is versioned/bounded/deterministic, and source-free inspect can render the entire statically known command tree.
