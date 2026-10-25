# Telosdoc CLI and Tooling Integration

**Status:** Proposed implementation contract  
**Baseline:** `main` at `ada585065dbb560620b2b0d75ccdca951203d45a`

This document defines Telosdoc integration with `telos compile`, `telos doc`, `telos inspect`, and `telos verify`.

---

## 1. Current CLI baseline

Current:

```text
telos-cli/src/cli.rs
```

defines:

```text
Compile
Check
Run
Repl
Inspect
Verify
```

Current inspect topics include:

```text
All
Header
Sections
Modules
Semantic
Queries
Metadata
```

There is currently no:

```text
Doc
Presentation
```

CLI surface.

---

## 2. `telos compile`

Compilation needs an explicit documentation retention policy.

Recommended CLI:

```text
telos compile ... --documentation none|public|all
```

Exact spelling may follow final toolchain conventions.

Default policy should be chosen consistently with package/toolchain publication semantics.

The compiler must map the requested policy to:

```text
None
Public
All
```

as defined normatively.

### `none`

Do not request Telosdoc presentation products.

Do not emit `PRESENTATION`.

### `public`

Request documentation and emit only public package-owned records.

### `all`

Request documentation and emit all eligible package-owned records.

---

## 3. `telos doc`

Add:

```rust
Command::Doc(DocArgs)
```

The command is documentation/presentation tooling owned by Telos because it consumes compiler/artifact semantic identity.

It must not perform package-version resolution that belongs to Archon.

---

## 4. `telos doc` inputs

The command should support two conceptual modes.

### Source package

Using an already-resolved source world:

```text
telos doc --package-root ... --universe ... --dependency ...
```

Reusing the resolved-world arguments used by compile/check is preferred.

### Artifact

```text
telos doc package.telosc
```

with optional dependency/Universe artifacts as required for composed semantic links.

Exact argument ergonomics may evolve, but source and artifact paths must converge on the same documentation model.

---

## 5. `telos doc` outputs

Required v1 output families:

```text
human
markdown
json
html
```

Recommended options:

```text
--format human|markdown|json|html
--check
--output <path>
```

Structured JSON must use stable explicit field names and enum spellings.

Do not serialize Rust `Debug`.

---

## 6. `telos doc --check`

`--check` evaluates Telosdoc diagnostics/policy.

It may fail for configured documentation errors such as:

```text
dangling docs
unknown parameters
unknown type parameters
unresolved links
ambiguous links
invalid directives
missing required summary
```

It does not redefine semantic program correctness.

Exit status should distinguish:

```text
semantic/compiler failure
artifact validation failure
documentation-check failure
```

where existing CLI conventions permit.

---

## 7. HTML generation

HTML rendering must:

- escape raw HTML by default;
- sanitize external URL schemes;
- use resolved semantic links;
- avoid embedding machine-local source paths;
- operate from the structured documentation model.

Do not reparse source comments in the renderer.

---

## 8. `telos inspect ... presentation`

Extend:

```rust
Topic
```

with:

```rust
Presentation
```

Expected command:

```text
telos inspect package.telosc presentation
```

Human output should summarize structure, not dump an unbounded documentation site.

Recommended fields:

```text
schema_version
coverage
record_count
owner_count
parameter_doc_count
typeparam_doc_count
link_count
external_link_count
example_count
decoded_bytes
```

JSON should expose the same information structurally.

An optional verbose/detail flag may inspect specific records later.

---

## 9. `telos inspect ... all`

`All` should include a concise `PRESENTATION` section summary when present.

It should report absence explicitly:

```text
PRESENTATION: absent
```

rather than treating absence as artifact invalidity.

---

## 10. `telos verify`

Current `VerifyArgs` already supports:

```text
artifact
--universe
--with-artifact
```

When `PRESENTATION` exists, verification must include:

```text
schema validation
allocation/size limits
owner referential integrity
parameter/type-parameter bounds
semantic-link target integrity
external-project closure
capability/section consistency
deterministic structural constraints
```

No separate `--verify-docs` flag is required for structural artifact validity.

Documentation-quality checks belong to:

```text
telos doc --check
```

---

## 11. Source-free tooling

This must work:

```text
telos doc dependency.telosc
```

without source, provided retained presentation and required semantic/project identity context are available.

Likewise:

```text
telos inspect dependency.telosc presentation
```

must not seek source.

---

## 12. Artifact stripping

If tooling later supports explicit presentation stripping, it must:

- remove the `PRESENTATION` section;
- clear the corresponding capability;
- recompute affected artifact/container digests;
- preserve executable/semantic sections byte-for-byte where possible;
- never alter executable behavior.

This operation is optional for initial v1.

---

## 13. Archon relationship

Archon owns package/toolchain resolution and publication policy.

Telos owns:

```text
documentation extraction
documentation validation
PRESENTATION projection
artifact presentation inspection
documentation rendering
```

Archon may pass the requested retention/publication profile into Telos.

Telos must not independently choose registry/package resolution.

---

## 14. Fast CLI tests

Required tests:

```text
CLI parses --documentation none/public/all
Doc command parses source mode
Doc command parses artifact mode
Inspect accepts presentation topic
Inspect presentation reports absent section
Inspect presentation reports valid counts
Verify rejects malformed PRESENTATION
Doc --check fails on Telosdoc errors
Doc artifact works without source
```

Prefer `clap` parser tests and small artifact fixtures.

Do not require full package compilation for every CLI parsing gate.
