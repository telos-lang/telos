# Artifact Inspection

**Status:** Proposed specification

This specification defines the read-only inspection interface for portable
`.telosc` compiler artifacts. It complements the artifact container contract in
[`../compiler/telosc.md`](../compiler/telosc.md) and the
command boundary in [`telos-cli.md`](telos-cli.md).

## Purpose and authority

`telos inspect` explains what an artifact contains and which compiler
authorities it records. Inspection reports are derived information. They do
not authorize an artifact, change it, or replace validation by the normal
artifact loader.

Inspection MUST:

- be read-only;
- treat the artifact as untrusted input and apply the normal decoding and
  allocation limits;
- avoid executing portable code, initializing modules, resolving packages, or
  finding neighboring artifacts implicitly;
- distinguish facts stored in the artifact from conclusions that require
  explicitly supplied external authority;
- preserve deterministic ordering where the reported data has no semantic
  order.

Inspection MUST NOT convert malformed, unsupported, or incompatible content
into an empty or successful report. It reports a structured failure.

## Inspection topics

The command may expose focused topics and filters over these report families:

| Topic | Reported information |
|---|---|
| Summary | Package identity, artifact digest, validity, capabilities, section inventory, and available content counts. |
| Header | Container and compatibility dimensions, package identity, and source/interface/semantic/query/metadata/artifact digests. |
| Sections and size | Section kind and schema, encoded and decoded sizes, digest, and available ownership attribution. |
| Compatibility | The artifact's declared reader/compiler requirements compared with the selected toolchain, when one is explicitly supplied. |
| Dependencies and composition | Recorded package/module requirements and reference checks against explicitly supplied Universe and dependency artifacts. |
| Modules and imports | Module inventory, topology, import relationships, and externally visible module boundaries. |
| Exports and symbols | Exported declarations and stable semantic identities, with filters by module, kind, or name. |
| Semantic and types | Retained semantic authorities such as declarations, types, conformances, statics, and references. |
| Queries and impact | Portable query roots, dependency evidence, and bounded impact explanations derived from retained graph data. |
| Metadata and presentation | Runtime/reflection metadata and documentation records retained in the artifact. |
| Executable and source maps | Portable executable inventory, callable disassembly, call relationships, and source-map coverage. |
| Diff and consistency checks | Structured differences between two artifacts and non-authoritative consistency checks. |

Topic names, filters, bounds, and detail levels are part of the CLI contract
and are documented in the command help. A report MUST identify when a topic is
unavailable because the artifact lacks the required optional section or
capability. Absence is not equivalent to a zero count.

## Composition-aware inspection

An artifact can be inspected without its external dependency artifacts.
Composition checks require the caller to name the exact Universe and any
additional artifacts to use. The inspector MUST validate those inputs through
the ordinary artifact validation path and MUST report which supplied
authorities participated in the result.

The inspector MUST NOT search adjacent directories, a registry, or a cache to
complete composition checks. It does not perform package resolution.

## Human-readable output

Human output is for people. It may use tables, summaries, truncation, and
terminal styling, provided that:

- `--plain` disables color and non-ASCII drawing characters;
- color follows the explicit option and terminal/environment policy;
- truncation never changes the underlying machine-readable value;
- large reports can be narrowed with topic filters and limits;
- failures remain distinguishable from an empty successful report.

Human presentation is not a persistence or scripting protocol.

## JSON protocol

Machine-readable output uses the versioned envelope:

```json
{
  "schema": "telos.artifact-inspection/v1",
  "topic": "summary",
  "artifact": {
    "package": { "name": "example", "version": "1.0.0" },
    "artifact_digest": "..."
  },
  "data": {}
}
```

The schema identifier is `telos.artifact-inspection/v1`. Fields and enum
spellings within that version are stable. Incompatible shape changes require
a new schema version. JSON MUST:

- use explicit values for absent or unavailable information;
- contain no ANSI styling or Rust `Debug` output;
- use deterministic collection ordering where order is not semantically
  significant;
- write the report to stdout and diagnostics to stderr;
- preserve exact full digests even when human output abbreviates them.

JSON object key order is not significant. Consumers MUST use the schema and
field names rather than display text.

## Failure and exit behavior

Inspection fails when the input cannot be read, exceeds a decoding budget,
fails structural or digest validation, or requests a composition check whose
explicit authority is missing or invalid. Reports MUST distinguish these
cases with stable diagnostic codes. A partial report may be returned only
when the requested contract explicitly allows independent sections to be
reported after another optional section fails.

`telos inspect check` may perform consistency checks over decoded data. These
checks are advisory and MUST NOT weaken compiler validation or publish
semantic proofs.

## Stability boundary

Only documented topic data and the versioned JSON envelope are stable
interfaces. Internal IDs, row positions, debug descriptions, allocator
details, and implementation-specific graph encodings are not stable unless a
topic explicitly assigns them a versioned meaning.

## CLI schemas

`telos inspect FILE cli` reads the optional `CLI_SCHEMA` section. The
`cli` topic reports presence, the directory schema version and the declared
targets. A missing section means no static schema was published. Inspection
must never call a manual parser to fill the gap.

The directory and payload versions must agree. Readers accept versions 1
and 2. V1 aliases are visible and V1 `RequiresOneOf` becomes `ExactlyOne`
in memory. Writers emit V2. Each target has a rooted command tree with
command-local binding IDs. Constraints may reference only bindings of their
own command. Inspection retains hidden names, source references and
deprecation metadata so authors can audit compatibility.
