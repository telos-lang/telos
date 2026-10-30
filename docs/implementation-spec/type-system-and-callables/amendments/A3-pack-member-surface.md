# A3 — Canonical Pack Member Surface

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below, then delete this amendment file.  
**Primary normative targets:** `docs/specs/structural-products.md`, `docs/specs/type-members.md`  
**Primary implementation target:** `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md`  
**Universe source target:** `packages/universe/src/collections/pack.telos` and related collection declarations

## 1. Purpose

Normalize the public structural Pack member vocabulary and prevent P1 from reviving stale
or competing names.

The normative specifications already establish the intended surface:

```telos
impl<T: Type> PositionalPack<T> {
    intrinsic type View: PositionalPackView<T>
}

impl<T: Type> LabeledPack<T> {
    intrinsic type View: LabeledPackView<T>
}

impl<T: Type> CompletePack<T> {
    intrinsic type PositionalEntries: PositionalPack<T>
    intrinsic type LabeledEntries: LabeledPack<T>
}
```

This amendment makes that surface explicitly canonical and requires P1/Universe migration
to follow it.

The key distinction is:

```text
Pack capability members:
    View
    PositionalEntries
    LabeledEntries

Concrete Tuple-family members:
    Positionals
    Labeled
    At
    Map
```

`Positionals` and `Labeled` are therefore not alternate public names for
`CompletePack<T>::PositionalEntries` and `CompletePack<T>::LabeledEntries`.

---

## 2. Amend `docs/specs/structural-products.md`

### 2.1 Add a canonical-naming sentence in §2.3, “Pack views”

Immediately after the intrinsic Pack member declarations, insert:

```markdown
These member names are canonical. `View`, `PositionalEntries`, and `LabeledEntries`
are the public structural Pack operations. `Positionals`, `Labeled`, `Item`,
`TypePackView`, and historical TypePack-specific member names are not aliases for these
operations. Concrete structural types such as `Tuple` may define their own domain-native
members with different names where specified below.
```

### 2.2 Clarify the Tuple distinction in §3.3

After the Tuple-family member table:

```text
Positionals : PositionalPack<Type>
Labeled     : LabeledPack<Type>
At<I>       : Type
Map<F>      : Type
```

add:

```markdown
`Tuple::Positionals` and `Tuple::Labeled` are concrete Tuple-family projections.
They do not rename or replace the generic Pack capability members
`CompletePack<T>::PositionalEntries` and `CompletePack<T>::LabeledEntries`.
```

No compatibility aliases should be introduced.

---

## 3. Amend `docs/specs/type-members.md`

The existing representative structural surface is already correct. Add one normative
sentence after the representative declarations:

```markdown
The names in this structural surface are canonical member identities. Historical
TypePack spellings and the concrete Tuple-family names `Positionals` / `Labeled` do not
create alternate Pack member declarations or aliases.
```

Keep the existing rule:

```markdown
Historical internal TypePack/RecordRow representations do not create independent public
member domains.
```

This amendment strengthens that rule rather than replacing it.

---

## 4. Amend P1 implementation plan

Search P1 for any proposed public Pack members named:

```text
Positionals
Labeled
TypePackView
PositionalTypePackView
LabeledTypePackView
```

and classify each occurrence.

### 4.1 Required target mapping

Use this mapping for the public Pack façade:

| Semantic capability | Canonical public declaration |
|---|---|
| one-step positional decomposition | `PositionalPack<T>::View : PositionalPackView<T>` |
| one-step labeled decomposition | `LabeledPack<T>::View : LabeledPackView<T>` |
| positional lane of a complete Pack | `CompletePack<T>::PositionalEntries : PositionalPack<T>` |
| labeled lane of a complete Pack | `CompletePack<T>::LabeledEntries : LabeledPack<T>` |

P1 must not create public Pack members:

```text
CompletePack<T>::Positionals
CompletePack<T>::Labeled
```

### 4.2 Preserve optimized internal Pack representations

This naming amendment does **not** require the compiler to replace its optimized
representations.

Internal structures such as:

```text
TypePack
LabeledTypePack
CompleteTypePack
PackRepr
lane-specific canonical nodes
```

may continue to exist as implementation details during migration if P1 requires them.

The public semantic bridge must be:

```text
optimized internal pack representation
    -> canonical public Pack value/type semantics
    -> View / PositionalEntries / LabeledEntries
```

not:

```text
internal TypePack representation
    -> new public TypePack domain
```

### 4.3 Member identity

P1 should resolve Pack members by canonical declaration identity, never by string matching
on `"View"`, `"Positionals"`, or `"LabeledEntries"`.

The expected internal pattern is equivalent to:

```rust
match member_id {
    BuiltinMemberId::PositionalPackView => ...,
    BuiltinMemberId::LabeledPackView => ...,
    BuiltinMemberId::CompletePackPositionalEntries => ...,
    BuiltinMemberId::CompletePackLabeledEntries => ...,
}
```

The exact Rust enum names are implementation-specific.

---

## 5. Amend Universe migration requirements

P1's Universe migration should converge on declarations equivalent to:

```telos
intrinsic data Pack<***Es>(***Es)

type PositionalPack<T: Type> = Pack<*: T>
type LabeledPack<T: Type> = Pack<**: T>
type CompletePack<T: Type> = Pack<***: T>

intrinsic data PositionalPackView<T> {
    Empty
    Entry(_ value: T, _ rest: PositionalPack<T>)
}

intrinsic data LabeledPackView<T> {
    Empty
    Entry(
        _ label: Symbol,
        _ value: T,
        _ rest: LabeledPack<T>,
    )
}

impl<T: Type> PositionalPack<T> {
    intrinsic type View: PositionalPackView<T>
}

impl<T: Type> LabeledPack<T> {
    intrinsic type View: LabeledPackView<T>
}

impl<T: Type> CompletePack<T> {
    intrinsic type PositionalEntries: PositionalPack<T>
    intrinsic type LabeledEntries: LabeledPack<T>
}
```

If the current Universe source still contains temporary aliases such as:

```telos
type PositionalTypePackView = ...
type LabeledTypePackView = ...
```

remove them unless another normative specification explicitly requires them.

Do not retain compatibility aliases merely to preserve the pre-migration surface.

---

## 6. Preserve concrete Tuple ergonomics

This amendment does not remove Tuple members such as:

```text
Tuple<...>::Positionals
Tuple<...>::Labeled
Tuple<...>::Entries
Tuple<...>::At<I>
Tuple<...>::Map<F>
```

where those are already normative.

The naming distinction is useful:

```text
CompletePack<T>::PositionalEntries
    says “extract the positional entry lane from this complete structural Pack”

Tuple<...>::Positionals
    says “project the positional type component of this concrete Tuple specialization”
```

Even where both normalize to related `PositionalPack<Type>` values, they are distinct
member declarations with distinct owning domains.

---

## 7. Reflection and documentation requirements

The applying agent should ensure generated documentation and reflection expose the
canonical declarations, not internal representations.

Expected public documentation:

```text
PositionalPack<T>
  View

LabeledPack<T>
  View

CompletePack<T>
  PositionalEntries
  LabeledEntries
```

Not:

```text
TypePack
  Positionals

CompleteTypePack
  Labeled

PositionalTypePackView
```

unless those names are independently normative for another reason.

Type-member reflection should report canonical declaration owners and result classifiers.

---

## 8. Search-and-cleanup requirements

After applying the amendment, perform repository searches for stale public names.

Suggested search:

```bash
rg -n \
  "CompletePack.*Positionals|CompletePack.*Labeled|TypePackView|PositionalTypePackView|LabeledTypePackView|intrinsic type Positionals|intrinsic type Labeled" \
  docs packages telos-*
```

Classify results instead of blindly replacing them:

- old implementation/history documents may remain historical;
- Tuple's `Positionals` / `Labeled` remain valid;
- Pack façade declarations should use the canonical names;
- internal compiler symbols may remain if not source-visible.

---

## 9. Required tests

Add or preserve tests equivalent to:

```text
positional_pack_view_member_resolves_by_identity
labeled_pack_view_member_resolves_by_identity
complete_pack_positional_entries_returns_positional_pack
complete_pack_labeled_entries_returns_labeled_pack
pack_member_surface_has_no_positionals_alias
pack_member_surface_has_no_labeled_alias
tuple_positionals_remains_distinct_from_pack_positional_entries
tuple_labeled_remains_distinct_from_pack_labeled_entries
artifact_round_trip_preserves_pack_member_identity
```

Static examples:

```telos
type P<***Es: Type> = Es::PositionalEntries
type L<***Es: Type> = Es::LabeledEntries
```

Use the actual final binder syntax accepted by P1 if it differs; the semantic assertion is
that complete Pack values expose the canonical two lane projections.

---

## 10. Completion checklist

- [ ] `structural-products.md` explicitly marks `View`, `PositionalEntries`, and `LabeledEntries` as canonical Pack names.
- [ ] `type-members.md` explicitly rejects historical/alternate Pack aliases.
- [ ] P1 uses the canonical Pack member vocabulary throughout.
- [ ] Universe Pack declarations expose exactly that surface.
- [ ] Tuple's own `Positionals` / `Labeled` members remain intact and distinct.
- [ ] No compatibility aliases are added for the retired Pack spellings.
- [ ] Public reflection/docs do not expose internal TypePack representations as member domains.
- [ ] Tests verify member identity and lane result types.
