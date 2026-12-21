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


## C8 revision clarification — exact artifact integration

### Wire identity

At the revalidation baseline, known section tags end at `TEST_ENTRIES = 11`. If the dedicated product is accepted, add exactly:

~~~rust
SectionKind::CliSchema
pub const TAG_CLI_SCHEMA: u32 = 12;
~~~

with `from_tag(12)`, `tag()`, `name() -> "CLI_SCHEMA"`, and `is_known()` behavior in `telos-compiler-artifact/src/section.rs`.

Recommended header capability:

~~~rust
const CLI_SCHEMA = 1 << 8;
~~~

in `telos-compiler-artifact/src/header.rs`.

### Required artifact files

~~~text
telos-compiler-artifact/src/section.rs
  enum/tag/name conversion

telos-compiler-artifact/src/header.rs
  CLI_SCHEMA capability bit

telos-compiler-artifact/src/lib.rs
  pub mod cli_schema; public records as needed

new telos-compiler-artifact/src/cli_schema.rs
  CLI_SCHEMA_SCHEMA_V1
  portable records
  encode/decode/validate
  CliSchemaLimitsV1

telos-compiler-artifact/src/container.rs
  known schema-version check
  capability <-> section symmetry

telos-core/src/modules/package_artifact.rs
  carry optional cli_schema_bytes in the package projection
  set capability when present
  add SectionKind::CliSchema to the builder

canonical artifact emission
  update only if canonical artifacts can legitimately publish a CLI schema product
~~~

### Container invariants

Mirror the existing capability/section discipline:

~~~text
CLI_SCHEMA capability set + no section -> MissingRequiredSection(CliSchema)
CLI_SCHEMA section present + capability absent -> CapabilitySectionMismatch
unsupported CLI schema version -> UnsupportedSectionSchema
~~~

### Section-local limits

Do not add a dozen CLI-specific fields to global `ValidationLimits`. Follow `AttributeSectionLimitsV1` / `ExecutableImageLimitsV1` precedent with `CliSchemaLimitsV1`, while charging allocations to the caller's shared `AllocationBudget`.

Suggested limits include target count, command count, options, positionals, constraints, aliases, total binding references, maximum command depth, and total strings/text bytes.

### Portable shape recommendation

Prefer a flat command-node table with schema-local integer IDs over recursively nested heap-shaped records. A flat table makes depth validation, allocation charging, deterministic traversal, and cross-reference checking straightforward.

Use schema-local `CliBindingId(u32)` for option/positional/constraint references. Attach optional stable source identity (`StableDataComponentRef`, `StableFieldRef`, etc.) separately for navigation. Do not make constraint semantics depend on VM-local `Symbol` handles.

Preserve declaration/presentation order in vectors; build indexes after decode if a consumer needs them.

### Emission authority

Initially emit only compiler-proven schemas from C7/C8 derivation. A manual `Self.cli` implementation may be arbitrary executable code and does not authorize compile-time execution for schema extraction.
