# A11 — P1: Canonical Typing Builtins Must Come from the Universe Catalog

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below to P1, then delete this amendment file.  
**Primary target:** `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md` §5.8 / T3  
**Normative basis:** `docs/specs/universe.md` §3, `docs/specs/type-level-domains.md` §11  
**Primary code targets named by P1:** `telos-semantic/src/typing_builtins.rs`, `telos-semantic/src/prelude.rs`, `telos-native-meta/src/universe.rs`, `DeclarationTypeTable`

## 1. Purpose

Keep `TypingBuiltins`, but remove the remaining duplication of canonical Universe identity
construction.

P1 currently proposes:

```rust
TypingBuiltins::from_catalog(...)
```

which is correct, but then says each identity is constructed as:

```rust
DeclarationId::new(ModuleId::universe(path), name)
```

for fourteen typing builtins.

That creates a second hand-maintained source of canonical module paths and declaration
names beside the canonical Universe declaration catalog / `UniverseKey` mapping.

The amendment requires one identity authority:

```text
canonical Universe source declaration catalog
        ↑
UniverseKey / canonical key association
        ↑
TypingBuiltins
```

Never:

```text
TypingBuiltins
    independently reconstructs canonical path + name strings
```

---

## 2. Preserve `TypingBuiltins` as a convenience table

Keep the conceptual structure:

```rust
pub struct TypingBuiltins {
    pub any: DeclarationId,
    pub never: DeclarationId,
    pub type_alias: DeclarationId,
    pub type_form: DeclarationId,
    pub any_form: DeclarationId,
    pub kind: DeclarationId,
    pub parameter: DeclarationId,
    pub binder_mode: DeclarationId,
    pub bound_type: DeclarationId,
    pub subtype_of: DeclarationId,
    pub testable: DeclarationId,
    pub meta: DeclarationId,
    pub boundary: DeclarationId,
    pub dynamic: DeclarationId,
}
```

The purpose of this table is efficient semantic classification after ordinary name
resolution.

It is not a declaration registry.

---

## 3. Amend P1 §5.8 construction rule

Replace the sentence equivalent to:

```text
Each identity is DeclarationId::new(ModuleId::universe(path), name)
```

with:

```markdown
Every `TypingBuiltins` field is resolved from the canonical Universe declaration catalog
through its canonical Universe key / declaration association. `TypingBuiltins` does not
reconstruct module paths or declaration names.

The catalog is the single semantic authority for the source declaration identity.
`UniverseKey` (or the repository's equivalent canonical key type) is a compact association
with that declaration, not a second declaration database.
```

---

## 4. Extend `UniverseKey` only as the canonical catalog association requires

P1 T3 already plans new `UniverseKey` variants for typing declarations.

Use explicit keys for the builtins that semantic code must recognize frequently, for
example:

```rust
UniverseKey::Type
UniverseKey::TypeForm
UniverseKey::AnyForm
UniverseKey::Kind
UniverseKey::Parameter
UniverseKey::BinderMode
UniverseKey::BoundType
UniverseKey::SubtypeOf
UniverseKey::Testable
UniverseKey::Meta
UniverseKey::Any
UniverseKey::Never
UniverseKey::Boundary
UniverseKey::Dynamic
```

Exact enum naming may follow current conventions.

The important rule is:

```text
UniverseKey -> canonical declaration entry -> DeclarationId
```

not:

```text
UniverseKey -> duplicated hardcoded path/name reconstruction in semantic code
```

If some entries are canonical constants rather than ordinary declarations, the catalog
must expose their canonical binding/declaration identity through the existing appropriate
association.

---

## 5. Preferred construction API

P1 should require an API equivalent to:

```rust
impl TypingBuiltins {
    pub fn from_catalog(
        catalog: &UniverseSourceDeclarationCatalog,
    ) -> Result<Self, TypingBuiltinsError> {
        Ok(Self {
            any: catalog.require(UniverseKey::Any)?.declaration_id(),
            never: catalog.require(UniverseKey::Never)?.declaration_id(),
            type_alias: catalog.require(UniverseKey::Type)?.declaration_id(),
            // ...
        })
    }
}
```

The exact catalog API may differ.

The semantic requirement is that lookup uses the key-to-canonical-declaration association
already owned by the Universe catalog.

---

## 6. No builtin recognition by spelling

After ordinary lexical/name resolution, semantic recognition may compare:

```rust
resolved_declaration == builtins.any
```

or:

```rust
builtins.classify(&resolved_declaration)
```

It must not compare:

```rust
name == "Any"
name == "Type"
name == "Never"
module_path == "universe.typing.type"
```

to decide semantics.

User homonyms must continue to work:

```telos
class Never {
    ...
}
```

inside a user scope may shadow the prelude name. It is not the builtin `Never` unless
resolution returns the canonical Universe declaration.

---

## 7. Prelude and `TypingBuiltins` must consume the same source catalog

P1 proposes building `TypingBuiltins` beside `PreludeTypeMap`.

Add:

```markdown
`PreludeTypeMap`, `TypingBuiltins`, native/runtime Universe associations, and tooling
presentation all consume the same canonical catalog records. They may cache different
derived lookup tables, but they must not independently reconstruct declaration identity.
```

This avoids future drift such as:

```text
prelude says Type lives in module A
TypingBuiltins says Type lives in module B
native registry says Type lives in module C
```

---

## 8. `DeclarationTypeTable` ownership

It is reasonable for:

```rust
DeclarationTypeTable
```

to carry:

```rust
Arc<TypingBuiltins>
```

as P1 proposes.

Clarify that this is a derived immutable convenience reference.

`DeclarationTypeTable` must not mutate or reinterpret builtin ownership.

Recommended direction:

```text
UniverseSourceDeclarationCatalog
    -> TypingBuiltins
    -> Arc<TypingBuiltins> held by semantic tables
```

---

## 9. Classification API

Keep:

```rust
pub fn classify(
    &self,
    declaration: &DeclarationId,
) -> Option<TypingBuiltin>;
```

This may be implemented as:

- a `match` over fields;
- a small map;
- a compact key lookup.

Do not optimize by reverting to string matching.

The number of entries is small enough that correctness and singular authority dominate.

---

## 10. `Dynamic` special case

`Dynamic` is the prelude binding of:

```text
Boundary::Dynamic
```

and is not a proper type.

P1 may recognize the canonical `Dynamic` binding by identity in type/checking position
without statically constructing the `Boundary` value before P2.

That identity must still come from the catalog/key association.

Do not add:

```rust
if unresolved_name == "Dynamic"
```

as semantic recognition.

Misspellings such as:

```text
Dynamc
```

remain ordinary unresolved-name diagnostics.

---

## 11. Canonical key versus declaration identity

Add an explicit note:

```markdown
`UniverseKey` is an implementation association key, not the semantic identity itself.
Semantic equality/ownership remains canonical `DeclarationId`. The key is used to obtain
that identity from the catalog and to associate native/runtime implementation metadata.
```

This preserves `universe.md` §3.4.

Do not let downstream semantic nodes persist `UniverseKey` in place of a declaration
identity when the semantic model expects `DeclarationId`.

---

## 12. Search-and-cleanup gate

Strengthen P1 G3 with searches for duplicated identity reconstruction.

Suggested additions:

```bash
rg -n \
  'DeclarationId::new\(ModuleId::universe|ModuleId::universe\([^)]*\).*"(Type|TypeForm|Kind|Any|Never|Dynamic|SubtypeOf|Testable|Meta)"' \
  telos-semantic telos-core telos-native-meta telos-lsp
```

and existing spelling checks.

Results must be classified:

Allowed:

```text
canonical catalog definition itself
tests constructing synthetic fixtures explicitly
presentation strings
```

Not allowed:

```text
semantic builtin recognition
typing builtin table construction
native/runtime association code duplicating canonical ownership
```

---

## 13. Required tests

Add/retain:

```text
typing_builtins_resolve_all_required_universe_keys
typing_builtins_ids_equal_catalog_declaration_ids
user_homonym_never_is_not_builtin_never
user_homonym_type_is_not_builtin_type
dynamic_identity_comes_from_catalog
prelude_and_typing_builtins_share_same_declaration_identity
missing_required_typing_key_fails_canonical_image_construction
```

A failure to resolve a required canonical typing builtin should fail canonical Universe
image construction deterministically; it must not silently fall back to spelling.

---

## 14. Non-goals

This amendment does not:

- remove `TypingBuiltins`;
- remove `UniverseKey`;
- make `UniverseKey` the semantic declaration identity;
- change ordinary lexical shadowing;
- change prelude membership;
- require all Universe declarations to have hand-written compact keys if current catalog
  machinery can derive equivalent canonical handles;
- prescribe one exact Rust map/table representation.

---

## 15. Completion checklist

- [ ] P1 no longer instructs `TypingBuiltins` to reconstruct `DeclarationId` from path/name strings.
- [ ] every typing builtin resolves through the canonical Universe catalog/key association.
- [ ] `TypingBuiltins` remains a derived immutable convenience table.
- [ ] `UniverseKey` remains an association key, not a competing identity database.
- [ ] prelude, semantic typing, and native/runtime associations consume the same catalog authority.
- [ ] user homonyms work by ordinary lexical resolution.
- [ ] G3/search gates catch string/path-based builtin recognition outside the catalog layer.
- [ ] tests fail closed when a required canonical typing declaration is missing.
