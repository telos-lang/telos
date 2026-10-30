# A1 — Canonical `TypeForm<k>` Semantics

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below to the normative specification and implementation plan, then delete this amendment file.  
**Primary target:** `docs/specs/type-level-domains.md`  
**Secondary target:** `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md`  
**Related normative owners:** `docs/specs/typing/type-values.md`, `docs/specs/typing/type/type.kind.md`, `docs/specs/typing/type/type.type-value.md`

## 1. Purpose

Make one point explicit that is currently implied but not stated strongly enough:

> For every canonical `Kind` value `k`, `TypeForm<k>` denotes one canonical semantic proper type.

The language model already states that type-level entities of kind `k` inhabit `TypeForm<k>`, that every well-formed static entity has exactly one canonical classifier, and that `TypeForm` is invariant in its kind. The implementation plan also intends a dedicated `TypeData::TypeForm(KindId)` representation.

This amendment closes the remaining possibility that an implementation could accidentally admit two semantic encodings of the same classifier, for example:

```text
TypeData::TypeForm(k)
```

and independently:

```text
Applied(TypeFormConstructor, [k])
```

with distinct `TypeId`s.

The amendment is deliberately semantic. It does **not** require a particular VM representation, object identity, or allocation strategy.

---

## 2. Amend `docs/specs/type-level-domains.md`

### 2.1 Add canonical-uniqueness text in §1, “Classifiers are proper types”

Insert the following paragraph after the existing definition of `classifier(e)` and the discussion of `canonicalType(v)`:

```markdown
`TypeForm` is canonical in its `Kind` argument. For every canonical `Kind` value `k`,
there is exactly one semantic proper type `TypeForm<k>`. If `k₁ ≡ k₂` by canonical
kind equality, then `TypeForm<k₁> ≡ TypeForm<k₂>`; an implementation must not admit
distinct semantic type identities for alternative encodings of the same form.

This is a semantic identity rule, not a runtime-allocation rule. Reification may reuse a
class object, an interned immediate, a cached descriptor, or another representation
allowed by the runtime specification, provided all such representations denote the same
canonical proper type.
```

### 2.2 Strengthen §9, “Argument checking”

Immediately after:

```text
a ∈ TypeForm<k> iff kind(a) ≡ k
```

add:

```markdown
Because `TypeForm` is canonical in `k`, membership and equality never depend on how the
classifier was constructed internally. There is no second applied-type identity for
`TypeForm<k>`.
```

### 2.3 Add an invariant in §13

Add:

```markdown
| **DOM-TYPEFORM-UNIQUE** | For each canonical `Kind` value `k`, `TypeForm<k>` denotes exactly one canonical proper type; equivalent `Kind` values cannot produce distinct `TypeForm` identities. |
```

Keep the existing `DOM-TYPE-FORM` invariant. The two invariants serve different roles:

- `DOM-TYPE-FORM` defines the inhabitants of `TypeForm<k>`;
- `DOM-TYPEFORM-UNIQUE` defines identity/canonicalization of the classifier itself.

Do not merge them.

---

## 3. Amend P1 implementation plan

In `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md`, make the dedicated representation authoritative.

Where the plan introduces:

```rust
TypeData::TypeForm(KindId)
```

add or replace nearby prose with:

```markdown
`TypeData::TypeForm(KindId)` is the sole semantic-store representation of
`TypeForm<k>`. Generic `Applied` construction must not create a second representation
for the same form. All construction routes normalize through `TypeStore::type_form(k)`.
```

Require a canonical constructor:

```rust
impl TypeStore {
    pub fn type_form(&mut self, kind: KindId) -> TypeId;
}
```

with the invariant:

```text
type_form(k1) == type_form(k2)  iff  canonical_kind(k1) == canonical_kind(k2)
```

The implementation may achieve this through interning, primordial IDs, or another
canonical store mechanism.

### 3.1 Explicitly reject dual representation

Add a P1 gate:

```text
P1-TYPEFORM-SINGLE-REP

No checked semantic type graph contains both a dedicated TypeForm node and an Applied
node denoting the same TypeForm<k>. All recognized TypeForm construction paths normalize
to the dedicated representation.
```

### 3.2 Do not encode source spelling into identity

The following must not affect the canonical `TypeForm` identity:

- whether `Type` was written explicitly or inferred;
- whether a `Kind` expression was reduced before or during classifier elaboration;
- source aliases that normalize to the same `Kind`;
- pretty-printed `Kind` spelling;
- AST identity;
- declaration source range.

---

## 4. Cross-file consistency checks

No large normative rewrite is required in the related files, but the applying agent should verify the following statements remain consistent:

### `docs/specs/typing/type-values.md`

The rule:

```text
A type value's classifier is TypeForm<t.kind>.
```

must continue to mean the canonical form defined by `type-level-domains.md`.

Do not introduce a second runtime-facing `TypeForm` identity model here.

### `docs/specs/typing/type/type.kind.md`

The statement:

```text
Type = TypeForm<Kind::Type>
```

must remain ordinary semantic equality, not an alias to a separately allocated
classifier node.

### `docs/specs/typing/type/type.type-value.md`

Any law referring to `classifier(v)` or `TypeForm<t.kind>` must use the same canonical
identity.

---

## 5. Non-goals

This amendment does **not** decide:

- whether runtime `TypeForm` values are class objects, immediates, or heap descriptors;
- whether all `TypeForm` values are materialized at runtime;
- the width of runtime type IDs;
- interning-table layout;
- artifact pool layout;
- whether a `TypeForm` is eagerly or lazily reified.

Those belong to the runtime type-value plan.

It also does not alter:

```text
Type : Type
```

or the semantics of `Kind::Type`, `Kind::Arrow`, `Kind::Row`, or dependent bound
references.

---

## 6. Required tests / verification

Add or preserve tests equivalent to:

```text
type_form_same_kind_is_same_type_id
type_form_alias_kind_normalizes_to_same_type_id
classifier_of_same_kind_uses_same_type_form
type_form_is_not_represented_as_generic_applied_type
type_form_round_trip_artifact_preserves_identity
```

At minimum verify:

```text
kind(Int) == Kind::Type
classifier(Int) == Type
Type == TypeForm<Kind::Type>
```

and for an arrow-kinded entity:

```text
kind(List) == Kind::Arrow(...)
classifier(List) == TypeForm<kind(List)>
```

with the result obtained through the canonical `TypeForm` constructor.

---

## 7. Completion checklist

- [ ] `type-level-domains.md` states canonical uniqueness of `TypeForm<k>`.
- [ ] `DOM-TYPEFORM-UNIQUE` is added.
- [ ] P1 states that `TypeData::TypeForm(KindId)` is the sole semantic-store representation.
- [ ] All construction paths normalize through one `TypeStore::type_form`-style API.
- [ ] Generic `Applied` cannot independently encode `TypeForm<k>`.
- [ ] Related type-value specs remain representation-neutral and refer to the same semantic identity.
- [ ] Tests cover canonicalization and absence of a dual representation.
