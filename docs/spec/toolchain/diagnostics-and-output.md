# Diagnostics and Output

**Status:** Proposed specification

This specification defines the structured diagnostic model and the output
rules shared by Archon, Telos, the compiler, artifact inspection, and runtime
tooling. It builds on the presentation primitives in `telos-diagnostics` and
the CLI ownership described in [`archon-cli.md`](archon-cli.md) and
[`telos-cli.md`](telos-cli.md).

## Diagnostic data

A failure is represented as structured data before it is rendered. A
diagnostic carries, where applicable:

```text
stable code
severity
message
domain/family
source or artifact location
labels and source snippets
context
explanation
guidance or help
structured domain details
```

Fields that do not apply are omitted or represented according to the versioned
protocol. Rendered text is not the source of diagnostic identity or
correctness. Codes MUST remain stable within a protocol version; wording and
layout may improve without changing the code.

Compiler diagnostics preserve semantic distinction among parse, name
resolution, typing, artifact validation, runtime, and toolchain failures.
Archon adds package, target, resolution, registry, cache, and publication
context without replacing the typed root cause.

## Human output

Text output is optimized for diagnosis. It may include a headline, source
snippet, labels, explanatory sections, context, and a next action. The shared
renderer owns role-based styles, glyph selection, source caret layout, color
policy, and plain-text fallback.

The renderer MUST:

- honor `--color=auto|always|never`, `--plain`, and `NO_COLOR` according to the
  CLI contract;
- provide ASCII output when plain rendering is requested;
- keep stable codes visible and copyable;
- avoid hiding the original cause behind generic wrapper text;
- avoid presenting an advisory observation as a formal compiler proof.

Runtime stack and fiber traces may retain specialized structure, while using
the same severity, location, and style roles.

## JSON protocol

Diagnostic JSON uses the versioned schema identifier
`telos.diagnostic/v1`. One diagnostic is emitted as one JSON object per line
(NDJSON). The object contains the schema, code, severity, message, family,
and any applicable location, labels, context, notes/sections, help, and
structured details.

Within one schema version, field meanings and stable enum values do not
change. Additive optional fields are permitted. A change that alters the
meaning or required shape of existing fields requires a new schema version.
JSON output MUST contain no ANSI escapes. Paths and coordinates use explicit
fields rather than being encoded only in prose.

## Stream and exit rules

- Successful machine-readable reports go to stdout.
- Diagnostics go to stderr unless a command explicitly returns a diagnostic
  report as its requested machine-readable result.
- A command's exit status indicates success or failure independently of the
  presentation format.
- A failed command MUST NOT print a success-shaped report and then rely on
  exit status alone to signal that the report is invalid.
- Multiple diagnostics are emitted in deterministic order where ordering has
  no semantic meaning.

## Ownership

Domain layers own typed errors and diagnostic facts. The shared diagnostic
layer owns presentation primitives and versioned serialization types.
Frontends adapt domain errors into that representation and supply context;
they do not create independent styling systems or change compiler meaning.

Artifact inspection has its own report protocol because successful inspection
data is not a diagnostic. Inspection failures use this diagnostic protocol.
Administrative success reports such as paths, cache statistics, and registry
verification may define separate versioned report schemas.

## Compatibility and migration

Existing human text is not required to remain byte-for-byte stable. Existing
JSON consumers may depend only on explicitly versioned schemas. A frontend
that currently emits an unversioned or frontend-specific JSON shape must
either migrate to `telos.diagnostic/v1` or document a temporary compatibility
adapter before the schema is treated as stable.
