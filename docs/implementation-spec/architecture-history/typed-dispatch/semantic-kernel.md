# Semantic kernel architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative typed-dispatch architecture for Telos NEXT**, established 2026-11-16.

This document specifies the shared semantic substrate below the checker, VM,
reflection and artifact loader. It does not redefine the public type algebra;
the accepted type-value and runtime-reflection specifications remain the
semantic owners.

Related owners:

- `../../lang/typing/type-values.md`
- `../../lang/reflection/runtime-typing.md`
- `../../lang/dispatch/surfaces.md`
- `../../lang/dispatch/route-sets.md`
- `../../compiler/telosc.md`

## 1. One semantic ontology

The implementation has one semantic type ontology.

Conceptually:

```text
source type term
      │ elaboration / inference / normalization
      ▼
semantic type identity
      │
      ├── checker relation
      ├── runtime membership/subtyping
      ├── Type value projection
      ├── TypeDescriptor projection
      └── artifact portable projection
```

A runtime class is a dispatch observation. A `TypeDescriptor` is reflective
data. A `Type` value is a first-class type-level value. None of those is a
second semantic type system.

- **ARCH-TYPE-IDENTITY-OWNER.** Semantic type identity is owned by the shared
  semantic kernel, not by VM class identity, descriptor object identity or
  source syntax nodes.

- **ARCH-TYPE-PROJECTIONS.** Checker terms, type values, descriptors and
  artifact encodings are projections/references to semantic types and must
  preserve the same denotation.

The accepted type-value specification defines `Dynamic` as
`Boundary::Dynamic`, not a proper type value. The semantic kernel must therefore
model Dynamic-boundary typing without pretending that every boundary state is a
proper runtime-reifiable type.

## 2. Internal semantic handles

An implementation may use compact process-local handles such as:

```text
TypeId
TypeStoreId
TypeArenaId
```

provided the owner/store relationship prevents accidental rebinding.

The semantic meaning of a compact handle is conceptually:

```text
(owner identity, local handle)
```

not the numeric handle alone.

- **ARCH-TYPEID-LOCAL.** A process-local `TypeId` may be used for equality,
  hashing and cache indexing only within the ownership domain that guarantees
  its interpretation.

- **ARCH-TYPEID-NOT-PORTABLE.** Raw runtime handles never cross an artifact
  boundary as semantic identity.

Stable declaration/type constructors and portable fingerprints may participate
in durable identity only under their owning artifact/semantic specifications.

## 3. Canonical formation authority

Every semantic composite that can become shared or observable is formed through
one canonical construction authority.

This includes, where supported by the language type system:

- applied nominal types;
- exact variants;
- existentials;
- tuples and records;
- callable contracts;
- route-set type forms;
- unions and intersections;
- surface/protocol forms;
- singleton/static-value types;
- meta types;
- parameter/binder references;
- generated semantic types.

The constructor performs the normalization required by the owning semantic
rules before interning/publication.

No subsystem may directly allocate a "close enough" semantic node and later
teach its own equality relation how to compensate.

- **ARCH-FORMATION-BEFORE-INTERN.** Normalization and semantic validation happen
  before a composite enters the canonical interned graph visible to other
  subsystems.

- **ARCH-NO-RAW-COMPOSITE.** Checker, VM, reflection, generated-behavior and
  artifact-load paths use the shared formation authority for semantic
  composites.

Canonical formation does not require every semantically equivalent expression
to have byte-identical source syntax or presentation metadata.

## 4. Source terms and ground runtime facts

Compiler type checking operates on terms that may not yet denote an admitted
ground runtime type. Runtime semantic operations operate on admitted ground
facts.

The architecture therefore distinguishes query state from semantic truth.

An internal symbolic query may conceptually produce:

```text
Proven
Refuted
Deferred
```

where `Deferred` means the current symbolic environment is insufficient to
finish the proof. It is not a third truth value of runtime subtyping.

Before a runtime descriptor/call contract requiring a concrete semantic answer
is published, all source-only incompleteness relevant to that answer must be
resolved or the publication must fail.

- **ARCH-SYMBOLIC-DEFERRED.** Compiler proof machinery may retain unresolved
  symbolic obligations without converting them into runtime "unknown" type
  answers.

- **ARCH-RUNTIME-GROUND.** Runtime membeship/subtype operations consume ground,
  admitted semantic identities. Unsupported/non-reifiable forms fail at the
  specified boundary rather than being approximated.

This matches runtime reflection's fail-closed rule: a runtime form without a
canonical source-owned descriptor representation does not acquire a fabricated
descriptor.

## 5. Shared relation kernel

Subtype, equivalence and runtime membership are implemented by one semantic
relation kernel.

Conceptually:

```text
RelationQuery {
    left
    right
    relation-kind
    environment
}
```

The environment may carry only semantic inputs required by the owning rules,
for example:

- binder/substitution environment;
- recursive/coinductive assumptions;
- viewer when access-relative structural behavior is being compared;
- captured `DispatchWorld when the queried fact is behavior-world-relative;
- deterministic implementation resource guards that reject construction rather
  than redefine semantic truth.

The checker and VM may have different adapters around the kernel. The semantic
drules and normalization authority are shared.

- **ARCH-RELATION-NO-VM-FORK.** The VM may not replace the shared relation with
  class-hierarchy or ad-hoc descriptor-case tests for forms whose semantics are
  defined by the canonical type relation.

- **ARCH-RELATION-NO-CHECKER-FORK.** The checker may not model route/surface
  compatibility with rules different from those used by runtime checked
  boundaries and reflection.

## 6. Viewer and world are explicit inputs

Viewer and world dependence must be explicit in relation/projection APIs.

A globally nominal fact should not be keyed by viewer merely because a public
reflection API accepts a viewer elsewhere. Conversely, a behavior-sensitive
surface comparison must not accidentally reuse a result computed in another
world/view.

Caches may canonicalize away irrelevant context only after proving that the
specific query is independent of that context.

- **ARCH-RELATION-CONTEXT-EXPLICIT.** Viewer/world dependence is represented in
  the query context or in a proof that the query is context-independent; it is
  never ambient mutable global state.

- **ARCH-CONTEXT-COLLAPSE-PROVEN.** A cache key may omit viewer/world only when
  the implementation proves the result cannot vary with that input.

## 7. Recursive relations

Recursive protocols/types require cycle-aware relation evaluation.

The architecture must distinguish:

1. a local recursive assumption used to make a coinductive/fixed-point query;
2. a completeY relation verdict safe to publish in a shared cache.

A verdict obtained only because an in-progress recursive assumption was
temporarily accepted must not escape into a global cache until the complete
query is validated.

- **ARCH-RELATION-RECURSION-LOCAL.** In-progress recursive assumptions are query
  local.

- **ARCH-RELATION-CACHE-COMPLETE.** Shared relation caches receive only completed
  semantic verdicts.

The exact SCC/fixed-point algorithm is implementation-defined.

## 8. Type values and descriptors

The public projections remain deliberately different:

```text
Type value
    first-class type-level value / kinded entity

TypeDescriptor
    immutable runtime reflection data
```

A descriptor may be structurally materialized, interned, arena-backed or
recreated. Its wrapper allocation identity is not semantic type identity.

Descriptor equality, if provided as ordinary data equality, must not be assumed
to implement the complete semantic equivalence relation unless the owning
reflection specification explicitly guarantees that property.

Semantic algorithms use semantic identities/relation operations directly.

- **ARCH-DESCRIPTOR-NOT-KERNEL-NODE.** The semantic kernel does not require a
  public `TypeDescriptor` object to exist in order to perform type operations.

- **ARCH-DESCRIPTOR-DENOTES.** A descriptor must denote the same semantic type
  before and after cache eviction, wrapper recreation or artifact relocation.

## 9. Runtime exact-type recovery

Every runtime value category participating in checked dispatch must expose
enough trusted metadata to recover its canonical semantic runtime type without
guessing from display names.

Different value categories may use different physical mechanisms;

- object/class plus specialization metadata;
- immediate tags;
- data declaration plus generic specialization;
- exact variant identity;
- closure/callable metadata;
- generated proxy type identity.

Those mechanisms converge on one semantic `TypeId`/type identity before the
shared relation is queried.

- **ARCH-RUNTIME-TYPE-RECOVERY.** Runtime representation-specific recovery ends
  at canonical semantic identity; representation-specific code does not own
  subtype semantics.
- **ARCH-GENERIC-ARGS-PRESERVED.** Generic semantic arguments needed for exact
  runtime identity are stored/recoverable explicitly and are never reconstructed
  from an erased class name.

## 10. Cache architecture

Relation and formation caches are accelerators.

Permitted examples include:

```text
(TypeId, TypeId, relation-kind)
(TypeId, TypeId, viewer, relation-kind)
(TypeId, TypeId, world, viewer, relation-kind)
normalized-constructor-inputs -> TypeId
```

The exact key is implementation-defined but must include every semantic input
that can affect the answer.

Eviction changes cost only.

- **ARCH-SEMANTIC-CACHE-GUARDED.** A cached semantic verdict is reused only
  under a key/guard proving all semantic inputs relevant to that verdict still
  match.

- **ARCH-SEMANTIC-CACHE-NO-AUTHORITY.** Privileged/viewer-sensitive cached data
  never grants authority to a weaker operation.

## 11. Artifact reconstruction

Portable type graphs are decoded into fresh process-local semantic identities.

The loader sequence is conceptually:

```text
portable type graph
    ↓ validate stable/artifact-local references
canonical formation / relocation
    ↓
fresh semantic identities
    ↓
cross-section validation
```

A portable artifact never asks the VM to "restore" raw `TypeId` values from a
previous process.

The `.telosc` owner defines exact wire schemas. This architecture requires that
those schemas re-enter the same canonical type kernel used by source
compilation.

## 12. Required implementation interfaces

Physical APIs are implementation-defined, but the architecture must expose
equivalent authorities for:

```text
form_type(constructor, normalized inputs) -> semantic type identity
relate(A, B, context) -> semantic relation verdict
reify_runtime_value(value) -> semantic type identity / failure
project_type_descriptor(type identity, reflection context) -> descriptor view
relocate_portable_type(record, relocation context) -> semantic type identity
```

No public reflection wrapper is required on the hot path.

## 13. Certification requirements

The semantic kernel slice is not complete until tests establish at least:

1. compiler subtype verdict equals runtime descriptor subtype verdict for the
   same admitted ground types and viewer/world context;
2. `is`/membership agrees with `Narrow` and checked-boundary membership;
3. artifact round-trip reconstructs semantically equivalent types without
   preserving raw process-local IDs;
4. runtime generic types retain exact arguments without class-name inference;
5. recursive relation cache results are independent of query traversal order;
6. privileged reflection cache population does not change weaker-view answers;
7. repeated descriptor materialization/eviction does not change type identity or
   relation answers.
