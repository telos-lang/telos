# A9 — P1: `TypeForm` Has One Semantic-Store Representation

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below to P1, then delete this amendment file.  
**Primary target:** `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md`  
**Normative basis:** `docs/specs/type-level-domains.md`, including A1 after application  
**Primary code targets named by P1:** `telos-semantic/src/types/store.rs`, `telos-semantic/src/types/classifier.rs`, type metadata/artifact codecs

## 1. Purpose

Make P1's existing intended representation rule fully authoritative:

```rust
TypeData::TypeForm(KindId)
```

is the **only** semantic-store representation of:

```text
TypeForm<k>
```

P1 already states:

```rust
TypeForm(KindId)
```

and comments:

```text
Never formed as an Applied node (AD-1).
```

The amendment does not change that design. It strengthens the plan so every construction,
import, elaboration, artifact decode, and normalization path is required to converge on
that representation.

The objective is to prevent a dual identity such as:

```text
TypeData::TypeForm(k)
```

versus:

```text
TypeData::Applied {
    origin: canonical TypeForm declaration,
    arguments: [k],
}
```

for one semantic classifier.

---

## 2. Amend P1 §5.2 “Type nodes”

Retain the existing node:

```rust
TypeForm(KindId)
```

and add immediately after the node description:

```markdown
### Single-representation rule

`TypeData::TypeForm(KindId)` is the sole semantic-store representation of
`TypeForm<k>`.

The canonical `TypeForm` declaration remains a source/reflection declaration, but
applying that declaration to a `Kind` value must normalize through
`TypeStore::type_form(kind)` rather than creating an ordinary generic `Applied` node.

No semantic query, artifact importer, static evaluator, or source elaborator may create a
second applied-type representation for `TypeForm<k>`.
```

---

## 3. Strengthen the `TypeStore` API contract

Keep:

```rust
pub fn type_classifier(&self) -> TypeId;
pub fn type_form(&mut self, kind: KindId) -> TypeId;
pub fn split_classifier(&self, classifier: TypeId) -> StaticValueDomain;
pub fn classifier_of_kind(&mut self, kind: KindId) -> TypeId;
```

Add the following contract:

```markdown
All code that needs a classifier for a kind MUST call `type_form` or
`classifier_of_kind`; code outside the store must not construct a `TypeForm` node
directly.

`type_form(k)` canonicalizes by the canonical `KindId`. Repeated construction of the same
kind returns the same `TypeId`.
```

Preferred internal ownership:

```rust
impl TypeStore {
    pub fn type_form(&mut self, kind: KindId) -> TypeId {
        // canonical interning path only
    }

    pub fn is_type_form(&self, ty: TypeId) -> bool { ... }

    pub fn type_form_kind(&self, ty: TypeId) -> Option<KindId> { ... }
}
```

The exact helper names may differ, but P1 should define one central observation path
rather than repeatedly matching `TypeData::TypeForm` throughout the compiler.

---

## 4. Amend classifier elaboration requirements

P1 §5.5 currently constructs:

```text
TypeForm(intern Arrow { ... })
```

for classifier arrows.

Rewrite the implementation instruction conceptually as:

```text
k = intern Arrow { parameters, result }
store.type_form(k)
```

Likewise, when an earlier binder is classified by `Kind`:

```text
store.type_form(store.parameter_kind(b.id))
```

or equivalent.

Do not let classifier elaboration manually create `TypeData::TypeForm`.

The same rule applies after static evaluation of a concrete `Kind` value:

```text
Kind value
    -> value_to_kind(...)
    -> KindId
    -> TypeStore::type_form(KindId)
```

---

## 5. Canonical `Type` bootstrap

P1 currently defines:

```text
Type = TypeForm<Kind::Type>
```

through:

```rust
type_classifier_id
```

Keep the bootstrap order, but add:

```markdown
`type_classifier_id` is exactly the `TypeId` returned by `type_form(KindId::TYPE)`.
The primordial construction path may seed this entry before the general interner is fully
available, but after bootstrap the ordinary canonical lookup must return that same ID.
There is no separate alias-owned semantic `Type` node.
```

This prevents:

```text
Type alias semantic node
```

and:

```text
TypeForm(TYPE)
```

from drifting into different types.

The source declaration `type Type = TypeForm<Kind::Type>` remains the canonical source
surface. Its elaborated semantic result is the primordial/canonical `TypeForm(TYPE)`.

---

## 6. `split_classifier` must recognize only the canonical form

P1 currently says:

```text
split_classifier is a single match on TypeData
```

Keep that.

Specify:

```text
TypeData::TypeForm(k)
    -> StaticValueDomain::Kind(k)

anything else
    -> StaticValueDomain::ValueType(type_id)
```

Do not recognize an ordinary generic application of the source `TypeForm` declaration as
a second classifier representation.

If artifact import or legacy migration encounters such a shape during the transition,
normalize it **at import/migration time** into the canonical node or reject the stale
schema. Do not preserve both shapes in the live store.

---

## 7. Artifact and metadata requirements

P1 §5.10 already introduces:

```text
TypeNode::TypeForm(KindNodeId)
```

Strengthen it:

```markdown
The exported type graph has one row for `TypeForm`: `TypeNode::TypeForm`.
An exported ordinary application whose origin is the canonical `TypeForm` declaration is
invalid canonical metadata.

The importer either:
1. accepts only the new schema and rejects stale dual encodings; or
2. during an explicitly supported migration, rewrites the legacy form into
   `TypeNode::TypeForm` before interning.
```

Validation should include:

```text
artifact.type-form-not-canonical
```

or an existing equivalent internal validation error.

No source diagnostic is required; this is an artifact/compiler invariant.

---

## 8. Shared helper requirements

Add these P1 utility requirements, using exact names only if appropriate for the existing
code style:

```rust
TypeStore::type_form(kind)
TypeStore::type_form_kind(ty)
TypeStore::is_type_form(ty)
TypeStore::type_classifier()
```

All other subsystems should consume these helpers:

- classifier elaboration;
- argument fitting;
- `kind_to_value` / `value_to_kind`;
- type-member result classifiers;
- artifact export/import;
- API surface presentation;
- P4 runtime reification.

Do not duplicate `match TypeData::TypeForm(...)` if a helper is semantically clearer.

---

## 9. Search requirement

After the P1 change, search for direct construction or alternative application logic.

Suggested searches:

```bash
rg -n "TypeData::TypeForm|TypeNode::TypeForm|TypeForm" telos-semantic telos-type-meta telos-compiler-artifact
```

Classify every direct constructor.

Allowed:

```text
central TypeStore intern/bootstrap code
artifact codec enum mapping
pattern matching in canonical helpers/validators
```

Suspicious:

```text
arbitrary elaborators constructing TypeData::TypeForm directly
generic Applied special cases left alive
string-based TypeForm detection
artifact code exporting TypeForm as Applied
```

---

## 10. Required tests

Extend P1 T2/T7 tests with:

```text
type_form_same_kind_interns_to_same_type_id
type_alias_type_is_exactly_type_form_kind_type
classifier_arrow_uses_canonical_type_form
type_form_source_application_normalizes_to_dedicated_node
artifact_round_trip_preserves_dedicated_type_form
artifact_validator_rejects_noncanonical_type_form_encoding
split_classifier_recognizes_dedicated_type_form_only
```

At least one test should exercise:

```text
Type
TypeForm<Kind::Type>
```

through two independent source/elaboration routes and assert canonical `TypeId` equality.

---

## 11. Performance requirement

The dedicated node must remain cheaper than an ordinary generic application.

Expected properties:

```text
classifier-of-kind lookup
    O(1) expected through interning/cache

split_classifier
    O(1)

kind extraction from TypeForm
    O(1)
```

Do not represent `TypeForm<k>` as an argument vector or allocate a one-element argument
pack.

---

## 12. Non-goals

This amendment does not:

- change the source declaration `TypeForm<K: Kind>`;
- change `Type = TypeForm<Kind::Type>`;
- prescribe the later runtime `Value` representation;
- remove `Applied` for ordinary generic type constructors;
- change kind interning;
- change the classifier elaboration semantics of A2;
- require backward artifact compatibility.

---

## 13. Completion checklist

- [ ] P1 explicitly states that `TypeData::TypeForm` is the sole live semantic-store representation.
- [ ] `type_form` is the only ordinary construction path.
- [ ] `Type` is exactly the canonical `TypeForm(TYPE)` entry.
- [ ] `split_classifier` recognizes that dedicated node.
- [ ] classifier elaboration goes through the canonical constructor.
- [ ] artifact metadata has only `TypeNode::TypeForm` for the form.
- [ ] generic `Applied(TypeForm, ...)` cannot survive into the canonical store.
- [ ] tests cover source, bootstrap, classifier, and artifact canonicalization.
