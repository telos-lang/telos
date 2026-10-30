# A12 — P1: Align Pack and Record Facades with the Normative Structural Surface

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below to P1 after A3 and A4 have been applied to the normative specifications; then delete this amendment file.  
**Primary target:** `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md` §5.7, T9, T10, SG-P1-4  
**Normative basis:** `docs/specs/structural-products.md`, `docs/specs/type-members.md`, A3, A4  
**Universe targets:** `packages/universe/src/collections/pack.telos`, `tuple.telos`, `record.telos`

## 1. Purpose

Bring P1's concrete Universe migration steps into exact agreement with the intended public
structural API.

P1 currently contains stale target text in T10 that would introduce:

```telos
impl CompletePack<Type> {
    intrinsic type Positionals: PositionalPack<Type>
    intrinsic type Labeled: LabeledPack<Type>
    ...
}
```

while the normative structural surface uses:

```telos
impl<T: Type> CompletePack<T> {
    intrinsic type PositionalEntries: PositionalPack<T>
    intrinsic type LabeledEntries: LabeledPack<T>
}
```

P1 also leaves `Record::Fields` unresolved through SG-P1-4 and currently assumes it may
be kept with a row classifier.

After A3/A4, P1 must instead converge on:

```text
Pack public surface:
    View
    PositionalEntries
    LabeledEntries

Tuple concrete surface:
    Positionals
    Labeled
    Entries
    At
    Map
    ...

Record public structural reflection:
    Product / UnorderedProduct / UnorderedShape

Record internal formation:
    Kind::Row(Type), RecordRowId
```

---

## 2. Amend P1 §5.7 “Pack binders”

Keep the binder/classifier table and the optimized `PackRepr` design.

Replace the paragraph:

```text
Pack type members (`Positionals`, `Labeled`, `Entries`, `Map`) ...
```

with a distinction between generic Pack capability members and concrete Tuple members.

Use prose equivalent to:

```markdown
Public Pack member ownership follows the canonical structural surface:

- `PositionalPack<T>::View : PositionalPackView<T>`;
- `LabeledPack<T>::View : LabeledPackView<T>`;
- `CompletePack<T>::PositionalEntries : PositionalPack<T>`;
- `CompletePack<T>::LabeledEntries : LabeledPack<T>`.

Concrete Tuple specializations retain their separately specified members such as
`Positionals`, `Labeled`, `Entries`, `At`, and `Map`.

Internal `TypePack` / `LabeledTypePack` / `CompleteTypePack` nodes remain optimized
representations during P1 but do not define public member owners.
```

---

## 3. Clarify Pack `Map`

The current P1 T10 proposes `Map` directly on several Pack aliases.

Before preserving those rows, the applying agent must verify `Map` is actually normative
in the current structural/type-member specifications.

Use this rule:

```text
if current normative specs explicitly define Pack::Map:
    implement it on the canonical Pack façade owner

if current normative specs do not define Pack::Map:
    do not preserve it merely because the historical TypePack surface had it
```

Do not infer public API from the old compiler implementation.

This amendment intentionally does **not** declare `Map` itself; it requires P1 to follow
the normative source of truth.

Tuple `Map` remains if independently normative.

---

## 4. Amend P1 T9 member-owner migration

Replace any requirement that moves owners from retired TypePack declarations to:

```text
PositionalPack<Type>
LabeledPack<Type>
CompletePack<Type>
```

with a generic declaration-identity model when the public member is generic in `T`.

For example:

```telos
impl<T: Type> PositionalPack<T> {
    intrinsic type View: PositionalPackView<T>
}
```

is one canonical member declaration parameterized by the owner specialization, not a
special public member that exists only on `PositionalPack<Type>`.

The semantic implementation may optimize the common `T = Type` case used by compiler
type packs, but the declaration owner should match the normative source declaration.

Required distinction:

```text
public declaration identity
    generic Pack member declaration

optimized reduction
    PackRepr lane / element classifier
```

Do not encode `T = Type` into the member's semantic identity unless the normative
declaration itself does so.

---

## 5. Rewrite P1 T10 Pack façade target

Replace the stale T10 Pack migration instructions with a target equivalent to:

```telos
// pack.telos / appropriate canonical module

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

Only include additional members such as `Map` if they remain explicitly normative.

---

## 6. Keep Tuple's concrete member names separate

P1 T10 may retain/introduce Tuple declarations equivalent to the normative Tuple surface:

```telos
impl<***Es> Tuple<***Es> {
    intrinsic type Positionals: PositionalPack<Type>
    intrinsic type Labeled: LabeledPack<Type>
    intrinsic type Entries: CompletePack<Type>
    ...
}
```

subject to the actual current spec.

Do not mechanically rename Tuple:

```text
Positionals -> PositionalEntries
Labeled -> LabeledEntries
```

A3's distinction is intentional.

Member declaration identities differ because their owners differ:

```text
CompletePack<T>::PositionalEntries
Tuple<...>::Positionals
```

Even when reduction yields related values.

---

## 7. Resolve SG-P1-4 by removing `Record::Fields`

Rewrite the SG-P1-4 row to:

```markdown
| SG-P1-4 | Historical `Record::Fields` exposes the retired RecordFields/row representation | Resolved by removing the public member. Record formation continues to use `Kind::Row(Type)` / `RecordRowId`; public structural reflection is `Product` / `UnorderedProduct` / `UnorderedShape` | T10 |
```

Delete P1's current assumption:

```text
keep, spelled with the row classifier
```

and remove the temporary identity-recognized row-member plan.

---

## 8. Rewrite P1 T10 Record migration

The Record portion should require:

```telos
intrinsic data Record<**Fs> {
    **Fs
}
```

and any currently normative Record operations, but **not**:

```telos
intrinsic type Fields: RecordFields
```

or:

```telos
intrinsic type Fields: TypeForm<Kind::Row(Type)>
```

Public structural observation is inherited/derived through:

```text
Product
UnorderedProduct
UnorderedShape
```

as specified elsewhere.

Keep internal formation:

```text
**Fs in Record<...>
    classifier = TypeForm<Kind::Row(Type)>

argument representation
    RecordRowId / StaticArgument::RecordRow
```

This internal row representation is not a public associated member.

---

## 9. Internal `PackRepr` must remain invisible

Strengthen P1 §5.1 / §5.7:

```markdown
`PackRepr` is an implementation-only representation kind. It must not appear in:

- source diagnostics as a user-facing kind;
- type/member documentation;
- reflection `Kind` values;
- API-surface signatures;
- generated Telos source;
- artifact presentation intended as language-level structure.

Public presentation translates the representation to the corresponding proper Pack
classifier/value semantics.
```

Artifact internals may of course encode `PackRepr` as P1 already proposes.

---

## 10. Internal `RecordRowId` must remain invisible

Likewise:

```markdown
`RecordRowId` is an optimized semantic representation for row formation/solving. It is
not a public reflection value or type-member result.

Diagnostics and public presentation use Record syntax, row syntax where source-relevant,
or `UnorderedShape` reflection vocabulary—not implementation IDs or retired
`RecordFields` terminology.
```

---

## 11. Type-member identity must come from canonical source declarations

P1's current state notes that pack member owners are built from the retired
`CompleteTypePack` declaration.

After migration:

```text
member declaration identity
    = canonical impl/member declaration on Pack alias/capability owner
```

The reduction implementation may dispatch efficiently from:

```text
PackRepr { lane, element }
```

but lookup begins from the canonical declaration/evidence surface.

Do not invent synthetic source-visible owners named after internal representation kinds.

---

## 12. Update P1 tests

Replace stale tests such as:

```text
Ts::Positionals
Ts::Labeled
```

for Pack capability values with:

```text
Ts::PositionalEntries
Ts::LabeledEntries
```

where `Ts` is a complete Pack value/type-level Pack according to the final syntax.

Keep Tuple-specific tests for:

```text
Tuple::Positionals
Tuple::Labeled
```

where normative.

Add:

```text
pack_view_member_owner_is_public_pack_facade
complete_pack_positional_entries_owner_is_canonical
complete_pack_labeled_entries_owner_is_canonical
internal_pack_repr_never_prints_as_public_kind
record_has_no_fields_type_member
record_row_internal_rep_still_forms_record_types
unordered_shape_remains_record_reflection_surface
```

---

## 13. Update P1 migration gates

### G5

Keep retired spelling checks for:

```text
TypePack
LabeledTypePack
CompleteTypePack
RecordFields
PositionalTypePack
```

Extend current-plan checks so new stale aliases do not appear:

```bash
rg -n \
  'impl<.*CompletePack.*intrinsic type (Positionals|Labeled)|Record::Fields|intrinsic type Fields:.*Row' \
  packages/universe docs/specs docs/implementation-spec/type-system-and-callables
```

Adjust regexes to actual formatting.

Expected current-plan output: none.

### Presentation gate

Ensure no user-facing output includes:

```text
PackRepr
RecordRowId
CompleteTypePack
RecordFields
```

except diagnostics explicitly explaining a retired spelling.

---

## 14. Migration ordering

P1 should apply the façade rewrite atomically with semantic member-owner migration.

Recommended ordering within the P1 series:

```text
1. canonical Pack member declarations available in Universe catalog
2. semantic member identities switch to those declarations
3. optimized PackRepr reductions switch to new owners
4. Tuple concrete members remain separately owned
5. Record::Fields removed
6. retired TypePack/RecordFields source declarations deleted
7. fixtures/corpus migrated
```

Avoid an intermediate commit where semantic lookup points to a member declaration that the
Universe source catalog does not yet contain.

---

## 15. Non-goals

This amendment does not:

- remove optimized TypePack-family internal nodes in P1;
- remove `Kind::Row`;
- remove `RecordRowId`;
- rename Tuple's concrete projections;
- declare new Pack members not already normative;
- require compatibility aliases for retired names;
- change Pack performance guarantees;
- change Record subtyping or row-solving semantics.

---

## 16. Completion checklist

- [ ] P1 Pack members use `View`, `PositionalEntries`, and `LabeledEntries`.
- [ ] P1 does not give `CompletePack` public `Positionals` / `Labeled` aliases.
- [ ] Tuple retains its independently normative `Positionals` / `Labeled` surface.
- [ ] Pack member identity is owned by canonical public declarations, not retired TypePack declarations.
- [ ] generic Pack member ownership is not artificially restricted to `T = Type`.
- [ ] `Map` is retained only if explicitly normative.
- [ ] SG-P1-4 is resolved by removing `Record::Fields`.
- [ ] Record formation still uses row semantics internally.
- [ ] public Record reflection remains Product/UnorderedProduct/UnorderedShape.
- [ ] `PackRepr` and `RecordRowId` never leak into public presentation/reflection.
- [ ] T9/T10 tests and migration gates use the corrected surface.
