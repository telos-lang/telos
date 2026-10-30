# A4 — Hide Record-Row Representation from Public Reflection

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below, then delete this amendment file.  
**Primary normative targets:** `docs/specs/type-level-domains.md`, `docs/specs/structural-products.md`, `docs/specs/type-members.md`, `docs/specs/universe.md`  
**Primary implementation target:** `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md`  
**Universe source target:** `packages/universe/src/collections/record.telos`

## 1. Purpose

Resolve P1 specification gap **SG-P1-4** by choosing the “remove the member” branch:

> Do not expose the compiler's internal Record row as a public associated type member such as `Record::Fields`.

The public structural reflection model for Records is already defined by:

```telos
trait Product {
    type Kind: ProductKind
    type Shape: ProductShape
}

trait UnorderedProduct {
    type UnorderedShape: UnorderedShape
}
```

and by the ordinary static data:

```text
UnorderedShape
FixedFields
FieldInfo
Presence
UnorderedTail
FieldLookup
```

The kinded row:

```text
Kind::Row(Type)
```

is required for Record formation, row-polymorphic binders, solver state, substitution,
and internal canonicalization. It does **not** need to be exposed as an independent
public reflection value/member domain.

This amendment keeps row semantics and removes the representation leak.

---

## 2. Existing normative model to preserve

`docs/specs/type-level-domains.md` already states in §5.3:

```markdown
`Kind::Row(_ field: Type)` classifies unordered Record field rows. Row polymorphism,
presence, and open tails are owned by the row solver.

Public unordered reflection uses `UnorderedShape`, `FieldKey`, `FieldInfo`, and
`UnorderedTail`.
```

It also already carries the invariant:

```text
TL-ROW-PUBLIC
    Public unordered reflection uses the Product/UnorderedShape model.
```

That is the desired architecture.

The amendment therefore makes other files and P1 conform to this existing normative
boundary.

---

## 3. Amend `docs/specs/type-level-domains.md`

No conceptual rewrite is required.

### 3.1 Strengthen §5.3

After the existing public-reflection sentence, add:

```markdown
A row value classified by `TypeForm<Kind::Row(T)>` is a type-formation and solver term,
not an automatically reified public structural-reflection object. A source declaration
must not expose a compiler `RecordRow` representation merely to make row structure
inspectable; public inspection is performed through the `Product` /
`UnorderedProduct` capability surface and `UnorderedShape`.
```

### 3.2 Strengthen `TL-ROW-PUBLIC`

Replace or extend the invariant row with:

```markdown
| **TL-ROW-PUBLIC** | Public unordered reflection uses the `Product` / `UnorderedProduct` / `UnorderedShape` model. Internal `RecordRow` representations and `TypeForm<Kind::Row(T)>` terms used for formation/solving do not automatically become public reflection members. |
```

Do not remove `Kind::Row`.

---

## 4. Amend `docs/specs/structural-products.md`

### 4.1 Add a Record reflection paragraph after §3.4

Insert:

```markdown
Record row terms are not the public reflection surface of a Record specialization.
A concrete or symbolic Record participates in the compiler-derived `Product` and
`UnorderedProduct` capabilities. Its public structural description is obtained through
`Product::Shape` and `UnorderedProduct::UnorderedShape`, whose values use
`ProductShape`, `UnorderedShape`, `FixedFields`, `FieldInfo`, and `UnorderedTail`.

No inherent `Record::Fields` member is required to expose the compiler's row term.
```

### 4.2 Do not invent a replacement `Record::Shape` member

Do **not** replace:

```telos
Record::Fields
```

with a new inherent member:

```telos
Record::Shape
```

or:

```telos
Record::UnorderedShape
```

unless such a member independently exists through the already specified structural
capability system.

The canonical public route remains capability-owned:

```text
Product::Shape
UnorderedProduct::UnorderedShape
```

This preserves one reflection vocabulary instead of creating Record-specific aliases.

---

## 5. Amend `docs/specs/type-members.md`

After the paragraph:

```markdown
Historical internal TypePack/RecordRow representations do not create independent public
member domains.
```

add:

```markdown
In particular, Record's internal row term is not exposed through an inherent
`Record::Fields` type member. Record structure is reflected through the canonical
`Product` / `UnorderedProduct` associated surface and `UnorderedShape`.
```

If any representative declaration block in this file still shows:

```telos
impl<**Fs> Record<**Fs> {
    intrinsic type Fields: ...
}
```

remove that declaration.

Do not add an alias to the same row under another name.

---

## 6. Amend `docs/specs/universe.md`

Where the canonical Universe Record surface is described, remove any requirement for:

```telos
intrinsic type Fields: RecordFields
```

or:

```telos
intrinsic type Fields: TypeForm<Kind::Row(Type)>
```

from the public `Record` member surface.

The Universe specification should instead state or preserve that Record receives the
compiler-derived structural capabilities:

```text
Product
UnorderedProduct
```

with the associated public reflection data defined in `structural-products.md`.

If Universe §10.2 currently omits `Record::Fields`, **leave it omitted**. Do not amend
Universe solely to add the row member.

---

## 7. Amend P1 — resolve SG-P1-4

P1 currently records SG-P1-4 approximately as:

```text
Record's intrinsic type Fields: RecordFields has no classifier under the new model.
Options:
- spell it with TypeForm<Kind::Row(Type)>;
- remove it.

Current plan assumption: keep it with the row classifier.
```

Change the resolution to:

```markdown
SG-P1-4 — RESOLVED: remove the public `Record::Fields` member.

`Kind::Row(Type)` remains the classifier for Record-field binder/formation terms and
internal row values. The public structural-reflection API is `Product::Shape` /
`UnorderedProduct::UnorderedShape`; the compiler's `RecordRow` representation is not
reified as an inherent Record member.
```

### 7.1 Remove the temporary row-member implementation work

Delete P1 tasks that exist only to support:

```telos
intrinsic type Fields: TypeForm<Kind::Row(Type)>
```

including any proposed temporary identity-recognized `Record::Fields` projection.

Do **not** remove:

- row interning;
- `RecordRowId` or equivalent optimized semantic representation;
- `Kind::Row(Type)`;
- row solver integration;
- record-field binder handling;
- bound row substitution;
- artifact metadata needed to reconstruct Record types;
- `UnorderedShape` reflection.

### 7.2 P1 completion gate

Add:

```text
P1-ROW-REP-HIDDEN

The public Universe type-member surface does not expose compiler RecordRow/RecordFields
representations. Record structure is observable through the normative
Product/UnorderedProduct/UnorderedShape surface.
```

---

## 8. Amend Universe source

In:

```text
packages/universe/src/collections/record.telos
```

remove the public associated member:

```telos
impl<**Fs: RecordFields> Record<**Fs> {
    intrinsic type Fields: RecordFields
    ...
}
```

or its post-P1 spelling.

Preserve other members only if independently normative. For example, if `Record::Value`
or `Record::Map<F>` is still specified elsewhere, this amendment does not remove it.

However, the applying agent should verify those members' result classifiers against the
current normative structural-product/type-member specs rather than assuming the old
`RecordFields` model remains authoritative.

### 8.1 Retire `RecordFields` only where P1 independently requires it

This amendment does **not** by itself require deleting every compiler/internal symbol
named:

```text
RecordFields
RecordRow
RecordRowId
```

P1 already owns the broader migration from historical public kind/domain names.

The rule here is narrower:

```text
internal row representation may remain
public Record::Fields reflection member must not
```

---

## 9. Public reflection examples after the amendment

The public conceptual route should be:

```text
Record specialization R
    ↓ compiler-derived Product evidence
R::Shape
    -> ProductShape::Unordered(...)

Record specialization R
    ↓ compiler-derived UnorderedProduct evidence
R::UnorderedShape
    -> UnorderedShape(fields, tail)
```

Then:

```text
UnorderedShape::View
UnorderedShape::Tail
UnorderedShape::Lookup<K>
```

provide structural operations.

The exact qualification syntax is whatever the existing associated-member specification
already defines; this amendment does not add new qualification syntax.

The following route should not be public:

```text
Record specialization
    -> Record::Fields
    -> compiler row value / RecordRow
```

---

## 10. Why this boundary is required

### 10.1 It separates formation from observation

`Kind::Row(Type)` exists because Record constructors consume unordered row terms.

`UnorderedShape` exists because users need stable, ordinary static data for inspecting
unordered product structure.

Those are different roles.

### 10.2 It keeps representation freedom

The compiler may represent rows using:

- interned row nodes;
- normalized field maps;
- row variables;
- union-find/e-graph structures;
- compact artifact pools;
- solver-specific open-tail forms.

If `Record::Fields` exposes the internal row term, that representation becomes part of
the public language contract.

### 10.3 It avoids duplicate reflection APIs

Without this amendment users could ask for the same Record structure through both:

```text
Record::Fields
```

and:

```text
UnorderedProduct::UnorderedShape
```

with different value domains and different helper operations.

The canonical structural-product API is already sufficient.

---

## 11. Search-and-cleanup requirements

After applying the amendment:

```bash
rg -n \
  "Record::Fields|intrinsic type Fields|RecordFields" \
  docs/specs \
  docs/implementation-spec/type-system-and-callables \
  packages/universe/src/collections/record.telos
```

Classify each result.

Expected outcomes:

- historical implementation records may retain old text as historical evidence;
- current normative specs must not require public `Record::Fields`;
- current P1 must mark SG-P1-4 resolved by removal;
- Universe source must not export the member;
- internal compiler row names may remain where implementation-owned.

---

## 12. Required tests

Add or preserve tests equivalent to:

```text
record_has_product_shape_reflection
record_has_unordered_product_shape_reflection
unordered_shape_lookup_reflects_required_field
unordered_shape_lookup_reflects_optional_field
unordered_shape_reflects_closed_tail
unordered_shape_reflects_typed_open_tail
record_fields_member_is_not_public
record_row_internal_representation_is_not_discoverable_as_type_member
row_binder_still_uses_kind_row
record_formation_still_accepts_row_terms
artifact_round_trip_preserves_record_shape_without_public_row_member
```

Also keep a row-polymorphism test proving the removal of `Record::Fields` did not remove
the language's row semantics.

---

## 13. Completion checklist

- [ ] `type-level-domains.md` explicitly distinguishes internal row terms from public reflection.
- [ ] `TL-ROW-PUBLIC` is strengthened.
- [ ] `structural-products.md` states that Record reflection uses Product/UnorderedProduct/UnorderedShape.
- [ ] No replacement Record-specific shape alias is introduced.
- [ ] `type-members.md` explicitly says `Record::Fields` is not public.
- [ ] `universe.md` does not add `Record::Fields`.
- [ ] P1 resolves SG-P1-4 by removal, not by assigning the row classifier.
- [ ] Universe source removes the associated `Fields` member.
- [ ] Internal row representations and row solving remain intact.
- [ ] Tests prove public structural reflection still works and the row member is absent.
