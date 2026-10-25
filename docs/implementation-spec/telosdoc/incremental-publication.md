# Telosdoc Incremental Publication

**Status:** Proposed implementation contract

Telosdoc must update incrementally without contaminating semantic invalidation.

The central difficulty is intentional:

> Documentation comments are absent from executable AST structural hashing.

Therefore a documentation-only edit may leave all semantic syntax fingerprints unchanged while still requiring documentation publication to change.

---

## 1. Required separation

The incremental system must distinguish:

```text
semantic source structure changed
```

from:

```text
presentation source changed
```

Documentation rebuilds cannot be keyed solely from semantic AST fingerprints.

---

## 2. Initial v1 rebuild frontier

For v1, the simple correct rule is:

> When presentation is requested, every source module whose source revision/text changed must have its Telosdoc shard reconsidered.

This includes:

```text
documentation text changed
documentation added
documentation removed
/// changed to //
blank line inserted/removed
ordinary comment inserted/removed
declaration moved
attribute inserted/removed
module //! changed
semantic link text changed
directive text changed
```

Unchanged modules should reuse prior immutable documentation shards.

---

## 3. Module shard model

Prefer module-level immutable shards:

```rust
pub struct ModuleDocumentationShard {
    pub module: ModuleId,
    pub records: Arc<[Arc<DocumentationRecord>]>,
    pub diagnostics: Arc<[TelosDocDiagnostic]>,
}
```

The final `DocumentationIndex` can compose deterministic shards.

This makes changed-module replacement straightforward.

Exact type shape is implementation-defined.

---

## 4. Reuse behavior

### Documentation-only edit

Expected:

```text
source module revision              changed
documentation shard                 rebuilt
DocumentationIndex                  changed
LSP hover/docs                      changed

semantic declaration structure      reused
type products                       reused
semantic query fingerprints         unchanged
semantic-world digest               unchanged
query-image digest                  unchanged
```

### Implementation-body-only edit

If attachment-relevant declaration structure and documentation text are unchanged, the documentation shard may be reused.

A conservative initial implementation may rescan the changed module.

Correctness is more important than premature micro-optimization.

### Declaration relocation

Source ranges/provenance update.

Owner identity remains canonical if semantics preserve the same owner identity.

### Documentation removal

The prior record must disappear in the next snapshot.

### Parameter rename

A stale `@param` should become a documentation diagnostic.

---

## 5. Optional documentation source fingerprint

A later optimization may add:

```rust
pub struct DocumentationSourceFingerprint(Fingerprint128);
```

computed from:

```text
documentation comment lexemes
+
attachment-relevant declaration/attribute structure
```

This fingerprint is presentation invalidation state only.

It MUST NOT enter semantic structural identity or `QUERY_IMAGE`.

---

## 6. Session integration

Likely integration point:

```text
phalcom-semantic/src/session.rs
```

When:

```rust
request.presentation == PresentationLevel::Full
```

the session should:

1. determine changed source modules;
2. obtain/reuse documentation shards;
3. parse/resolve rebuilt shards;
4. compose `DocumentationIndex`;
5. publish it into the new immutable snapshot.

When:

```rust
PresentationLevel::None
```

skip all steps.

---

## 7. Artifact dependency docs

Imported artifact documentation is immutable for the loaded artifact generation.

Do not rebuild it because local workspace source changed.

Composition should reuse imported documentation indexes and overlay local source shards by canonical owner/project boundaries.

---

## 8. Ownership collisions

Local workspace source and dependency artifacts should not claim the same package-owned canonical owner under a valid world.

If a collision appears, fail closed or emit an internal/artifact consistency error.

Do not choose based on source-first/display-name precedence.

Native fallback is different: it is an explicitly defined presentation fallback for the same logical owner.

---

## 9. Digest behavior

A documentation-only edit may change:

```text
source digest
documentation fingerprint
PRESENTATION section digest
whole artifact digest
package artifact fingerprint if source/content identity includes it
```

It must not change:

```text
semantic-world digest
query-image digest
declaration interface semantic fingerprint
executable semantic fingerprint
```

unless some non-documentation semantic source also changed.

---

## 10. Zero-work verification

Add counters/assertions proving:

```text
runtime_minimal
canonical_compiler_image
workspace_full
```

with `PresentationLevel::None` perform no Telosdoc publication work.

At minimum tests should observe:

```text
0 modules scanned
0 blocks parsed
0 links resolved
0 presentation imports
```

The final observability implementation is specified separately.

---

## 11. Snapshot consistency

A published snapshot must never combine:

```text
new semantic products
+
stale DocumentationIndex
```

or:

```text
new docs
+
wrong source owner ranges
```

Documentation publication belongs inside the same snapshot publication transaction/boundary as other immutable presentation products.

---

## 12. Error behavior

Telosdoc diagnostics do not block semantic snapshot publication by default.

A snapshot may contain:

```text
valid semantic program
+
DocumentationIndex
+
TelosDocDiagnostics
```

A stricter `telos doc --check` policy is a consumer concern.

Internal consistency failures—such as impossible owner mapping or artifact identity corruption—should fail the corresponding compiler/artifact operation rather than fabricate records.

---

## 13. Fast tests

Required focused tests:

```text
docs-only edit rebuilds documentation shard
docs-only edit preserves semantic fingerprints
unchanged module reuses shard
remove docs removes record
insert attribute preserves attachment
insert blank line detaches
parameter rename reports stale @param
PresentationLevel::None performs zero doc work
```

These should use direct session/update APIs and avoid long full-workspace builds.
