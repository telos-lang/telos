# Telosdoc Validation and Security

**Status:** Proposed implementation contract

Telosdoc source is untrusted author input and `.telosc` presentation is untrusted artifact input.

The implementation must remain bounded, deterministic, and non-executable.

---

## 1. Validation layers

Validation is divided into:

```text
source syntax validation
semantic documentation validation
artifact structural validation
artifact referential validation
renderer security validation
```

These layers must not be collapsed into one string-based error path.

---

## 2. Source parsing limits

Telosdoc parsing should be bounded by source/module size already admitted by the compiler.

Avoid algorithms with pathological behavior such as:

```text
quadratic paragraph rescanning
quadratic link matching
unbounded recursive Markdown descent
regex backtracking over whole modules
```

Prefer single-pass or bounded linear parsing.

---

## 3. Artifact limits

Extend:

```text
phalcom-compiler-artifact/src/limits.rs
```

with presentation-specific limits.

Recommended minimum:

```rust
pub max_presentation_bytes: u64,
pub max_documentation_records: usize,
pub max_documentation_directives: usize,
pub max_documentation_links: usize,
pub max_documentation_examples: usize,
pub max_documentation_example_bytes: usize,
```

Also enforce existing:

```text
max_artifact_bytes
max_total_allocation_bytes
max_encoded_section_bytes
max_decoded_section_bytes
max_string_bytes
max_recursion_depth
```

Do not alias presentation size to `max_metadata_bytes` as the permanent design.

---

## 4. Allocation accounting

Every decode/import allocation must charge:

```rust
AllocationBudget
```

Use a child budget for presentation decode/import.

Required property:

```text
budget failure
    → no partial DocumentationIndex publication
```

No post-hoc estimation.

---

## 5. Record integrity

Reject records where:

```text
owner cannot be relocated
owner is duplicated
owner belongs to an inadmissible project
parameter ordinal is out of range
type-parameter ordinal is out of range
semantic target is invalid
semantic target project is absent from closure
Markdown range is out of bounds
example mode is unknown
string exceeds limits
count exceeds limits
```

Validation must be fail-closed.

---

## 6. Stable identity integrity

Portable presentation must never rely on:

```text
raw TypeId
raw session ModuleId
SourceSiteId
Debug strings
display-name identity
memory addresses
absolute source paths
process-local counters
unordered hash iteration
```

Use only existing stable artifact identity machinery.

---

## 7. Capability consistency

Reject:

```text
PRESENTATION capability set
+
section missing
```

and:

```text
section present
+
capability contract says presentation unavailable
```

according to the artifact capability model.

Absence of both is valid.

---

## 8. Deterministic encoding

The encoder must produce identical bytes for logically identical presentation input.

Reject or canonicalize nondeterministic sources such as:

```text
HashMap iteration
pointer ordering
process-global IDs
temporary paths
Debug-derived strings
```

Tests should encode the same logical image from varied insertion order and compare bytes.

---

## 9. External URLs

Rendered documentation may contain external URLs.

HTML/IDE renderers must reject or neutralize unsafe schemes such as:

```text
javascript:
data:
```

unless an explicit trusted policy later allows specific cases.

Safe defaults should admit:

```text
https:
http:
```

and possibly other schemes only by explicit renderer policy.

The artifact may retain authored URLs as data, but rendering must remain safe.

---

## 10. Raw HTML

Normative Telosdoc treats raw HTML as inert.

HTML rendering must escape it.

Do not pass authored Telosdoc directly through a Markdown renderer configured for unrestricted raw HTML.

---

## 11. Example execution

Core v1 does not execute examples.

Therefore ordinary:

```text
compile
hover
completion
doc rendering
artifact load
inspect
verify
```

must never execute code found in documentation fences.

A future doctest runner requires a separate sandbox/resource specification.

---

## 12. Source-path privacy

Do not serialize machine-local absolute source paths into `PRESENTATION`.

If source mapping is required later, use artifact source-map infrastructure and logical identities.

Public artifacts must not leak developer home/worktree paths through documentation provenance.

---

## 13. Public/private filtering

`Public` documentation projection is a confidentiality boundary.

Filtering must occur before serialization using:

```text
artifact ownership
export reachability
visibility
```

Do not embed private docs and rely on renderer filtering.

---

## 14. Malformed optional presentation

Compiler-only `Ignore` policy may skip presentation decode entirely.

When a caller explicitly requests documentation and `PRESENTATION` exists, malformed presentation must not be silently treated as valid empty docs.

Acceptable caller policies:

```text
fail artifact documentation load
```

or an explicitly requested:

```text
semantic-only downgrade with visible warning/error
```

Silent downgrade is prohibited.

---

## 15. Diagnostic text

Artifact validation errors should be structured and should not include unbounded attacker-controlled payloads.

Truncate or summarize hostile strings in human rendering while preserving structured identity/range information.

Do not use raw attacker strings as format strings.

---

## 16. Fuzz/property tests

High-value fuzz targets:

```text
PRESENTATION decoder
portable owner decoder
Markdown range validation
link arrays
example payloads
capability/section combinations
```

Properties:

```text
never panic
never exceed configured allocation budget
deterministic result
invalid references rejected
round-trip valid images
```

---

## 17. Fast security gates

Required deterministic tests:

```text
oversized presentation rejected before copy
allocation budget exhaustion rolls back
duplicate owner rejected
bad ordinal rejected
unknown project rejected
unsafe HTML escaped
unsafe URL neutralized
PRESENTATION ignored without decode under Ignore policy
public filtering excludes private records
```

These should not require running the VM.
