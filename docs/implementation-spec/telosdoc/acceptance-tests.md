# Telosdoc Acceptance Tests

**Status:** Proposed verification contract

This document defines the fast correctness gates for Telosdoc v1.

Tests are organized by invariant rather than implementation file.

---

## 1. Test strategy

Default development verification should use:

```text
crate-local cargo check
focused unit tests
focused integration tests
small deterministic fixtures
```

Only a small number of high-value source-free/fresh-process tests should exercise full artifact workflows.

Avoid making ordinary Telosdoc correctness depend on long full-workspace builds.

---

## 2. Gate A — lexical classification

Prove:

```text
/// doc                 -> outer doc
//! module              -> inner/module doc
//// ordinary           -> ordinary comment
// ! ordinary           -> ordinary comment
"///"                   -> string content
/* /// */               -> ordinary block comment
```

Also prove ordinary token stream is unchanged for equivalent source with documentation removed.

---

## 3. Gate B — normalization

Input:

```telos
/// Summary.
///
///    indented
/// ünicode
```

Expected normalized body preserves:

```text
Summary.

   indented
ünicode
```

Source mappings must map normalized lines back to original ranges.

---

## 4. Gate C — attachment

Prove:

```telos
/// docs
class C {}
```

attaches.

Prove:

```telos
/// docs
@sealed
class C {}
```

attaches to the same class.

Prove:

```telos
/// docs

class C {}
```

does not attach.

Prove:

```telos
/// docs
// ordinary
class C {}
```

does not attach.

---

## 5. Gate D — module docs

Prove module-preamble:

```telos
//! Module docs.
```

attaches to `ModuleId`.

Prove nested:

```telos
class C {
    //! invalid v1 nested docs
}
```

produces a documentation diagnostic.

---

## 6. Gate E — existing directive syntax

Realistic existing forms must parse:

```telos
/// @typeparam U The result type.
/// @param f The callback.
/// @returns A transformed value.
```

Canonical em-dash forms must parse equivalently:

```telos
/// @typeparam U — The result type.
/// @param f — The callback.
/// @returns — A transformed value.
```

---

## 7. Gate F — parameter identity

For overloaded callables:

```text
foo()
foo(_)
foo(_,_)
```

parameter docs must remain attached to exact callable identity.

Rename fixture:

```text
parameter x -> value
documentation still says @param x
```

must yield:

```text
telosdoc.unknown_parameter
```

not bind to some other parameter.

---

## 8. Gate G — type parameter identity

Prove:

```telos
/// @typeparam U — Result type.
map<U>(...)
```

resolves.

Unknown/duplicate type parameters produce diagnostics.

Portable type-parameter encoding must not rely on authored name alone.

---

## 9. Gate H — semantic links

Prove distinct resolution for:

```text
[`foo()`]
[`foo(_)`]
[`Object#foo(_)`]
[`Object::foo(_)`]
[`#at(_)`]
[`::new(_)`]
```

Ambiguous reference must diagnose.

Unresolved reference must diagnose.

No arbitrary first match is allowed.

---

## 10. Gate I — examples

Recognize:

```text
telos
telos no_run
telos compile_fail
telos ignore
phalcom   # compatibility
```

Unknown mode diagnoses.

Directives and semantic links inside fences remain inert.

No example executes during parsing, hover, or rendering.

---

## 11. Gate J — authority isolation

Create two source versions differing only in Telosdoc.

Assert:

```text
DocumentationIndex differs
source digest may differ
presentation digest differs when retained
whole artifact digest may differ

semantic-world digest equal
query-image digest equal
semantic structural fingerprint equal
```

Use actual repository digest APIs.

Do not assert package identity stability if source/content digest is part of that ABI.

---

## 12. Gate K — incremental rebuild

Documentation-only edit:

```text
changed module documentation shard rebuilt
unchanged module shard reused
semantic callable/type products reused
```

Removing docs removes the record.

Moving docs across an attachment boundary updates ownership/diagnostics.

---

## 13. Gate L — zero work

For:

```text
runtime_minimal
workspace_full
canonical_compiler_image
```

with `PresentationLevel::None`, assert:

```text
documentation_modules_scanned == 0
documentation_blocks_parsed == 0
documentation_links_resolved == 0
presentation_decode_requests == 0
presentation_decoded_bytes == 0
```

Use counters, not wall-clock timing.

---

## 14. Gate M — native precedence

Fixture with both source and native docs:

```text
source docs displayed
native docs not concatenated
```

Fixture with no source docs:

```text
native docs displayed
```

Native semantic metadata remains unchanged by prose.

---

## 15. Gate N — LSP cutover

Prove hover reads compiler-owned documentation.

Use a test double/instrumentation to prove raw-source harvest functions are not called.

Required feature gates:

```text
hover summary/body
signature help @param
completion summary
overload distinction
class/instance-side distinction
```

---

## 16. Gate O — LSP source-free dependency

High-value integration fixture:

1. compile dependency with public docs;
2. delete or deny dependency source;
3. start a fresh consumer process/session;
4. load dependency artifact;
5. open source workspace importing dependency;
6. request hover on dependency symbol;
7. assert retained documentation appears.

No filesystem fallback is allowed.

---

## 17. Gate P — PRESENTATION round trip

Construct a presentation image containing:

```text
module doc
class doc
callable doc
@param
@typeparam
@returns
@raises
semantic link
external URL
all example modes
```

Encode/decode and assert structural equality.

---

## 18. Gate Q — deterministic encoding

Create logically identical presentation images using varied insertion orders.

Assert encoded bytes are identical.

No map/process ordering may leak.

---

## 19. Gate R — hostile artifact validation

Reject:

```text
duplicate owner
unknown owner
invalid parameter ordinal
invalid type-parameter ordinal
invalid semantic target
unadmitted external project
out-of-range markdown span
oversized string
too many records
too many links
too many examples
allocation budget exhaustion
capability/section mismatch
```

No panic.

No partial publication.

---

## 20. Gate S — optional decode

Artifact contains large valid `PRESENTATION`.

Load under:

```text
ArtifactPresentationPolicy::Ignore
```

Assert:

```text
semantic import succeeds
presentation decode counters remain zero
```

Then load under:

```text
Documentation
```

and assert docs become available.

---

## 21. Gate T — public filtering

Fixture:

```text
exported public declaration
public declaration in unexported module
private declaration
dependency-owned declaration
```

Under `Public`, retain only the publishable package-owned exported API record.

Visibility alone must not determine retention.

---

## 22. Gate U — source-free artifact docs

Hard release gate:

1. compile documented package;
2. emit `PRESENTATION`;
3. remove/deny all package source;
4. start fresh process;
5. load artifact with documentation policy;
6. resolve canonical owner;
7. query `DocumentationIndex`;
8. assert summary/directives/links/examples.

---

## 23. Gate V — execution stripping parity

Produce:

```text
artifact A with PRESENTATION
artifact B with PRESENTATION stripped
```

Run the same executable entrypoint.

Assert identical:

```text
result
stdout/stderr where deterministic
runtime diagnostics
semantic behavior
```

Artifact/container digests may differ.

---

## 24. Gate W — CLI

Parser/unit gates:

```text
compile --documentation none/public/all
doc source args
doc artifact args
inspect presentation
verify
```

Behavior gates:

```text
inspect presentation JSON stable schema
doc --check returns documentation failure status
doc artifact requires no source
verify rejects malformed presentation
```

---

## 25. Gate X — renderer security

HTML renderer:

```text
raw <script> is escaped
javascript: link is neutralized/rejected
https: link is allowed
semantic links use validated target
```

No documentation content executes.

---

## 26. Gate Y — migration compatibility

Prove acceptance of:

```text
@typeparam T description
@param x description
@returns description
legacy phalcom fence
legacy @return if compatibility alias retained
legacy @throws if compatibility alias retained
```

Prove `//!` wins over legacy `@!documentation(...)` for human docs while the legacy compatibility consumer remains functional until migration closure.

---

## 27. Gate Z — no forbidden architecture

Static/repository checks should establish:

```text
no QueryKind::Documentation
no portable raw session IDs in presentation DTOs
no LSP harvest_doc_* calls after cutover
no docs in executable structural hash
no unconditional PRESENTATION decode in compiler wire
```

These may be compile-time exhaustiveness tests, grep-like CI assertions, or unit invariants.

---

## 28. Recommended verification ladder

During development:

```text
1. cargo check -p affected-crate
2. focused unit test module
3. focused integration test binary
4. cross-crate Telosdoc acceptance filter
5. source-free proof when artifact slices land
6. broader CI only at integration milestones
```

The program should not require repeated expensive full-repository runs to establish local correctness.
