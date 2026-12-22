> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 08 · Replace cubic callable body lookup with a per-source index

Canonical owner [T0199](../../../../../../tasks/open/opt.compile.callable-source-body-location-index.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

**Priority P1 for large modules and generated classes.** The asymptotic defect is confirmed by the loop structure. Its absolute cost on small modules is unknown.

## The remaining scan after ACQ-007

[ACQ-007](../../../../../../tasks/closed/opt.compile.archon.single-source-callable-identity-resolution.md) made the declaration contract search linear per lookup in `telos-semantic/src/db/query.rs::source_callable_function` and `source_callable_member`. The session still has a separate search.

1. In `session.rs` around 11265 the initial module pass walks all functions, computes each ID, checks its route and calls `source_body_for_callable` for eligibility. `revalidate_downstream_callable_body` calls the helper again around 20667. Later frontier filters also use it.
2. The module-function branch of `source_body_for_callable` walks from the start through the target. For **each candidate**, `module_functions.rs::callable_id_for_function_in` recomputes the base ID and walks earlier statements to count equal selectors. Even distinct function names incur that prefix scan.
3. For n valid, executable, admitted module functions, looking up target i this way forms 1 + … + i base IDs. One search for every function forms n(n+1)(n+2)/6 IDs. At 256 functions that is 2,829,056 formations before the second search. The analogous class branch uses `callable_id_for_member_in`, which finds the member position and examines the prefix. Effective implementation definitions already use exact member indices.

## Design

* Let the existing semantic declaration collection produce a source-local projection from complete CallableId to statement position and optional member position, plus an ordered view for enumeration. Use `checker/declaration_signature.rs::callable_ids_for_members` for ordinary class members. Factor module ordinal assignment into one shared source-order traversal over the canonical base identity. Keep intrinsic exclusions, invalid selector behavior, side, initializer body versus factory identity and local ordinal semantics. Retain detached helper behavior for callers outside the source slice.
* Own the projection in `ModuleSemanticStructureShard` and bind positions to its parsed source generation. Build during `from_source`, refresh in `with_source` even when declaration structure is shared. Look up current ranges and bodies in the owning AST. No raw pointers in retained state. Duplicate or recovered identities must reproduce existing first-match or rejection semantics. A route's primary entry alone cannot distinguish typed arms.
* First pass the already selected body through eligibility and analysis. Then use the index in downstream filtering, revalidation and module-function signature/body enumeration in `semantic_shard.rs` and `session.rs`. For a missing or incompatible index retain the existing exact search. Effective definition origin, impl identity, conformance kind and member index still take precedence. Avoid changing route admission or query fingerprints. Use sorted source order for publication regardless of hash table iteration.
* Keep a test-only scan oracle. Avoid a second long-lived selector authority. The index records where existing identities live, never whether a declaration is admitted.

## Tests and scale gate

Extend the identity oracle tests in `db/query.rs` and `session.rs::source_body_selection_uses_impl_identity_and_member_index`. Compare syntax identity, body range, expression versus block, declaration-only, duplicate exact selectors, overloads, static/instance sides, indexers, initializer factories, bottom intrinsics, rejected declarations and absent ordinals. Include an edit that shifts siblings, a deleted first arm, changed module identity and rollback. Require identical diagnostics, semantic edges and source attachments.

Generate 16, 64, 256 and 1,024 small functions in a single module and an analogous class. Count base ID formations, earlier candidates visited, lookups and index bytes. Require one ordinal traversal per source generation and zero prefix scans on indexed body lookup. Time the production session in release, including index construction, separately from parsing. Check real Ecom query functions and parser grammar modules as controls. Retain the simpler direct-body handoff if indexing overhead dominates ordinary files.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

The index is source-location authority only. It maps an already canonical `CallableId` to syntax coordinates; admission and semantic eligibility remain owned by existing tables and queries.

### Files and symbols

- `telos-semantic/src/semantic_shard.rs`
  - `ModuleSemanticStructureShard`
  - `from_source`
  - `with_source`
- `telos-semantic/src/module_functions.rs`
  - factor ordinal assignment used by `callable_id_for_function_in`
- `telos-semantic/src/checker/declaration_signature.rs`
  - reuse `callable_ids_for_members`
- `telos-semantic/src/session.rs`
  - `source_body_for_callable`
  - initial module-function pass and downstream filters
- `telos-semantic/src/db/query.rs`
  - retain scan helpers as oracle for detached lookup

### 1. Add source-generation-local coordinates

Add:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallableSourceLocation {
    ModuleFunction { statement_index: u32 },
    ClassMember { statement_index: u32, member_index: u32 },
    TraitMember { statement_index: u32, member_index: u32 },
    ImplMember {
        statement_index: u32,
        member_index: u32,
        conformance: bool,
    },
}

pub struct CallableSourceIndex {
    by_callable: BTreeMap<CallableId, CallableSourceLocation>,
    ordered: Arc<[CallableId]>,
}
```

Store `Arc<CallableSourceIndex>` on `ModuleSemanticStructureShard`. Coordinates are indices into that shard's `ParsedModuleUnit`; never retain raw AST pointers.

### 2. Build module-function IDs in one source-order traversal

Factor:

```rust
pub(crate) fn callable_ids_for_module_functions(
    module: &ModuleId,
    statements: &[Statement],
) -> Vec<(usize, CallableId)>
```

Maintain selector/base-identity ordinals while traversing once. Preserve bottom-intrinsic exclusion, invalid selectors, duplicate exact-selector ordinal semantics and the first primary local ID.

Make `callable_id_for_function_in` share this ordinal algorithm so there is one identity authority.

### 3. Reuse canonical member identity builders

For classes, zip source members with `callable_ids_for_members`.

For initializers, use the existing initializer-body identity helper rather than reconstructing a factory identity.

For impl members, index syntax coordinates only. An accepted `EffectiveCallableDefinition` and its `source_member_index` remain stronger authority.

For trait members, use existing owner/side identity formation.

### 4. Refresh coordinates on every source generation

`with_source` must always rebuild the source index even when structural declaration data is shared. Body/range shifts can move syntax without changing the structural fingerprint.

`from_source` builds it alongside the existing module-function collection.

### 5. Add indexed body selection

Add:

```rust
fn indexed_source_body_for_callable<'a>(
    callable: &CallableId,
    definition: Option<&EffectiveCallableDefinition>,
    shard: &'a ModuleSemanticStructureShard,
) -> Option<(CallableBodyContent<'a>, SourceRange)>
```

Precedence:

1. accepted impl/conformance definition with exact member coordinate;
2. shard index for module/class/trait source declarations;
3. existing scan oracle for missing/incompatible index or detached callers.

In debug/tests, verify indexed syntax still forms the requested callable. A stale/ambiguous coordinate falls back rather than selecting the wrong body.

### 6. Pass already-selected bodies forward

Where the initial pass already enumerates shard callables, select `(body, range)` once and pass it into eligibility/query formation.

Use indexed lookup in downstream/revalidation filters around the current calls near lines 11438, 11933, 12745 and 20667. Avoid an index hit followed by a second scan.

### 7. Scale and differential tests

Add counters for index builds, indexed lookups, fallback scans, base ID formations and prefix candidates visited.

Generate 16/64/256/1,024 module functions and analogous class members. Require one ordinal traversal per source generation and zero prefix scans on the indexed production path.

Cover duplicate selectors, overload arms, instance/static sides, indexers, initializer body/factory distinction, declaration-only members, rejected declarations, deleted first duplicate arm, sibling range shifts, module identity replacement and rollback.

The index must not change diagnostics, route admission, body fingerprints or query keys.
