# A7 — Authority-Safe Type Observation and Caching

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below, then delete this amendment file.  
**Primary normative target:** `docs/specs/typing/type-values.md`  
**Secondary normative target:** `docs/specs/typing/runtime-reflection.md`  
**Implementation target:** `docs/implementation-spec/type-system-and-callables/type-values-runtime.md` and future `plans/P4-type-values.md`

## 1. Purpose

Make the authority boundary around type-value observation explicit enough that runtime
caching cannot accidentally leak private structural information.

The normative model already states:

- type construction from type values already held is capability-free;
- `shape` is visibility-gated;
- private structure requires `TypingContext` authority;
- physical representation, interning, and caching are not observable;
- runtime reflection is an explicit authority boundary.

The missing rule is:

> A cached observation computed under stronger authority must not later be returned under
> weaker authority merely because the semantic type value is the same.

This amendment adds that law without prescribing a specific cache structure.

---

## 2. Amend `docs/specs/typing/type-values.md`

### 2.1 Strengthen §6 rule 3, “Observation is gated”

Replace or extend:

```markdown
3. **Observation is gated.** `shape` on a type whose structure is not visible to the caller
   returns only what the caller's access permits. Inspecting private structure requires a
   `TypingContext` grant.
```

with:

```markdown
3. **Observation is gated.** `shape` on a type whose structure is not visible to the caller
   returns only what the caller's access permits. Inspecting private structure requires a
   `TypingContext` grant.

   Observation authority is evaluated for each observation. Interning, memoization, or a
   previous observation under stronger authority must not cause a later observation under
   weaker authority to expose additional structure. A cache may store capability-neutral
   semantic structure or authority-keyed observations, but cached state is never itself
   authority.
```

### 2.2 Clarify `TypeShape`

In §7, after the description of `shape`, add:

```markdown
`TypeShape` is an authority-filtered observation of canonical type structure, not the
canonical internal structure itself. Two callers holding the same type value may receive
different permitted observations when their reflection authority differs, while both
observations still denote the same semantic type.

An implementation may cache the underlying canonical shape skeleton, but any public
`TypeShape` result that can reveal access-controlled declarations or structure must be
projected through the current caller/context authority.
```

### 2.3 Clarify identity independence

In §8, add:

```markdown
Type identity and hashing are authority-independent. Redacting an observation does not
create a different semantic type, and additional reflection authority does not change
`==`, `hash`, subtyping, equivalence, or membership.
```

This prevents an implementation from solving authority-sensitive shape caching by
creating separate semantic type IDs per authority.

### 2.4 Add invariant

Add to §12:

```markdown
| **RT-OBSERVATION-AUTHORITY** | Caching or interning a type value cannot grant observation authority. Every authority-sensitive observation is filtered for the current caller/context; a result computed under stronger authority cannot be reused unfiltered under weaker authority. |
```

Also add if useful:

```markdown
| **RT-IDENTITY-AUTHORITY-INDEPENDENT** | Type identity, hashing, subtype/equivalence, and membership do not depend on reflection authority; only observations of protected metadata do. |
```

The second invariant is optional if the same rule is already stated clearly elsewhere.

---

## 3. Amend `docs/specs/typing/runtime-reflection.md`

### 3.1 Strengthen §3, `TypingContext`

After:

```markdown
A context is an explicit authority boundary.
```

add:

```markdown
Authority must be checked at observation time. Cached descriptor state, cached type
shapes, prior queries, or possession of a canonical runtime type handle do not carry
forward the authority of the context that first computed them.
```

### 3.2 Strengthen §6, “Coherence, access, and lifetime”

Add:

```markdown
Caches shared across contexts must be authority-neutral or keyed by all authority inputs
that affect the result. In particular, a fully privileged structural observation must
not be stored in a globally reusable public-result cache and returned to a
`RuntimeMinimal` or `RuntimePublic` caller without reapplying access filtering.

This restriction applies to observations such as structural shape, private declaration
details, signatures, source uses, proof information, and implementation provenance where
those observations are capability-gated. It does not require duplicate semantic type
identities per context.
```

---

## 4. Amend `type-values-runtime.md`

The current draft says:

```text
TypeInternEntry
    ... lazily attached plan and shape
```

and later:

```text
shape, display, and reflective accessors build their payloads lazily by id and cache them
in TypeInternEntry
```

This is too ambiguous for an authority-sensitive `shape`.

Replace the representation requirement with a separation such as:

```rust
struct TypeInternEntry {
    canonical: RuntimeTypeRef,
    fingerprint: Fingerprint128,

    // Safe to share across all callers:
    kind: OnceCell<RuntimeKindRef>,
    shape_skeleton: OnceCell<InternalTypeShape>,
    membership_plan: OnceCell<Option<RuntimePlanId>>,

    // Do not put an unqualified privileged public TypeShape here.
}
```

The exact Rust types are non-normative. The required architecture is:

```text
canonical type structure
    ↓
capability-neutral cached skeleton
    +
current observation authority
    ↓
public TypeShape
```

### 4.1 Alternative permitted implementation

A cache of fully formed public results is acceptable only if it is keyed by all
authority-relevant inputs, for example:

```text
(type id, reflection profile/capability set, metadata snapshot)
```

However, the preferred design is one capability-neutral skeleton plus cheap redaction/
projection, because it avoids duplicate structural materialization and reduces the risk of
authority-key mistakes.

### 4.2 `display`

Do not automatically assume `display` is capability-insensitive.

P4 should audit whether display may reveal:

- private nested declaration names;
- private generic argument structure;
- private aliases;
- non-public source spelling.

If display is guaranteed to use only public/canonical presentation, it may be cached
globally. Otherwise apply the same authority rule as `shape`.

Record that decision explicitly in P4 rather than leaving it accidental.

---

## 5. Distinguish three categories of cached data

P4 should classify runtime type caches.

### 5.1 Semantic canonical data

Authority-independent:

```text
canonical type identity
fingerprint
kind
normalization
subtype/equivalence results on closed semantic forms
membership plan
```

These may be cached globally/per VM according to their normal lifetime rules.

### 5.2 Structural skeleton

Potentially contains non-public semantic structure but is internal and not directly
returned to Telos code:

```text
InternalTypeShape
canonical declaration IDs
canonical type arguments
product/callable structural nodes
```

This may be cached internally as long as only trusted implementation code can access it
and public projection reapplies authority.

### 5.3 Public observations

Potentially authority-sensitive:

```text
TypeShape values
private declaration metadata
signature/source-use/proof results
implementation provenance
```

These must be filtered per authority or cached with an authority-complete key.

---

## 6. `TypingContext` is not part of semantic type identity

P4 must not encode a `TypingContextId` into the canonical runtime type identity merely to
solve observation permissions.

Do not model:

```text
(TypeId, TypingContextId) = different semantic type value
```

The same canonical type may be observed by multiple contexts.

This is especially important because the current implementation draft notes that older
descriptor caches were context-scoped and could allocate distinct descriptor objects for
one semantic type. The new per-VM canonical type identity should remove that duplication
without collapsing authority boundaries.

---

## 7. Materialization and possession do not imply privilege

Add a normative clarification in `type-values.md` or `runtime-reflection.md`:

```markdown
Possessing a reified type value proves only possession of that semantic type value.
It does not grant private reflection authority over the declaration or structure from
which the value was formed.
```

Examples:

```telos
let t: Type = somePublicAPI()
t == SecretAliasTarget       // semantic relation may be valid if both values are held

t.shape                      // must still obey observation authority
```

The exact source example can be adjusted to current visibility rules.

Construction and relation operations over already-held values remain capability-free
where already specified; private structural disclosure remains gated.

---

## 8. Interaction with `Testable`

Membership evidence is not private-reflection authority.

A value of:

```text
Testable<B>
```

is authority to execute the certified membership plan represented by the type value. It
does **not** grant the caller permission to inspect private structural details used by that
plan.

Therefore:

```telos
t.admits(v)
```

may be legal while:

```telos
t.shape
```

returns a redacted observation.

P4/P5 must not expose the internals of a membership plan through `shape`.

---

## 9. Required tests

Add tests with at least two authority contexts over the same canonical type value.

Equivalent test intentions:

```text
same_type_value_shared_across_contexts
privileged_shape_does_not_leak_to_public_context
public_shape_then_privileged_shape_can_reveal_more_without_changing_identity
type_hash_same_across_authority_contexts
type_equality_same_across_authority_contexts
membership_plan_usable_without_private_shape_access
typing_context_restriction_attenuates_cached_observation
```

Critical sequence test:

```text
1. privileged context observes full private shape
2. same semantic type is observed from RuntimePublic
3. public result remains redacted
```

Run the reverse order as well to ensure cache population order does not affect results.

---

## 10. Performance requirement

The authority rule must not force repeated full type reconstruction.

P4 should preserve:

```text
O(1) canonical type lookup by runtime type id
lazy one-time internal shape construction where appropriate
cheap authority projection/redaction per observation
```

A capability-neutral skeleton is the preferred mechanism.

Benchmark both:

```text
repeated public shape queries
alternating public/privileged shape queries
```

and ensure no unbounded allocation occurs solely because authority changes.

---

## 11. Non-goals

This amendment does not:

- redesign `TypingContext`;
- change the capability vocabulary;
- make type identity capability-sensitive;
- prohibit internal caching of private semantic structure;
- require public `TypeShape` values to have stable object identity;
- prescribe one exact redaction representation;
- make ordinary type relations privileged;
- allow reflection to bypass language visibility.

---

## 12. Completion checklist

- [ ] `type-values.md` states that observation authority is checked per observation.
- [ ] `RT-OBSERVATION-AUTHORITY` is added.
- [ ] `TypeShape` is described as an authority-filtered observation, not canonical internal storage.
- [ ] `runtime-reflection.md` states that cache state is not authority.
- [ ] P4 replaces an ambiguous globally cached public `shape` with a capability-neutral skeleton or authority-complete cache key.
- [ ] Type identity/hash/relation semantics remain authority-independent.
- [ ] Possessing `Testable` does not reveal private structural metadata.
- [ ] Tests cover cache population under strong authority followed by weak authority and vice versa.
