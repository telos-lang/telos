# Open questions

Q1 (version grammar) and Q2 (deprecation v1 shape) are resolved in `DECISIONS.md` and `implementation/lifecycle-metadata.md`: v1 uses strict `MAJOR.MINOR.PATCH`; deprecation requires a labeled `message`, accepts optional `since`, and defers structured replacement references.

Q3 (legal v1 deprecation targets) is resolved in `DECISIONS.md` and
`implementation/lifecycle-metadata.md`: v1 follows the existing canonical
attribute-host API surface and deliberately excludes parameters, modules/packages,
type members, and unsupported declaration hosts.

## Q4 — Configurable severity / migration-shim policy

V1 defaults deprecated-use diagnostics to warnings and suppresses self-reference inside the deprecated declaration's own implementation. Still open: whether projects may configure severity and whether explicitly designated migration shims receive broader suppression.

## Q5 — Artifact compatibility

Determine forward/backward compatibility requirements when older compiler/doc-site versions encounter new documentation metadata or deprecation attributes.