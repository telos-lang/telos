# Typed-dispatch architecture terminology

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative architecture vocabulary for Telos NEXT**, established 2026-11-16.

This document fixes terms used across `docs/spec/arch/typed-dispatch/`. Owning
language specifications may provide richer domain-specific definitions; these
terms state the cross-layer meaning expected by compiler and runtime
architecture.

## Type and semantic terms

**Semantic type.** A denotation in the canonical Telos type system. Semantic
types participate in equivalence, subtyping, membership, substitution,
conformance and reification.

**Source type term.** A type expression while it is being elaborated or
checked. It may contain unresolved binders, inference variables, `Self`,
type-level applications or other symbolic material that is not a ground runtime
type.

**Ground type.** A semantic type with no unresolved/free inference variables
or unresolved source-only binders. A live runtime value has a ground semantic
type when its runtime type is reifiable.

**Admitted ground type.** A ground semantic type whose required formation,
regularity, depth, route-set and publication checks have succeeded, so that it
may participate in runtime semantic operations.

**Type identity.** The semantic identity of a type. A process-local handle such
as `TypeId` may address that identity inside one owning type arena, but the
numeric handle is not portable identity.

**Type value.** A first-class Telos type-level value classified by
`TypeForm<K>`. A proper type value has kind `Kind::Type`. `Dynamic` is not a
type value; it is the explicit `Boundary::Dynamic` boundary defined by the type
value specification.

**Type descriptor.** Immutable reflection data that describes a semantic type.
`TypeDescriptor` is a projection of the semantic type system, not an alternate
type ontology and not executable authority.

**Semantic equivalence.** Equality in the canonical semantic type relation.
Intern-node identity, descriptor allocation identity, display-text equality and
process-local numeric IDs are never substitutes for semantic equivalence.

**Canonical formation.** Construction of a semantic composite through the
shared type algebra/normalizer so that every subsystem observes the same
formation and normalization laws.

**Relation query.** A request to the canonical semantic relation, including
subtyping or membership. Symbolic compiler queries may be unresolved because
their inputs are incomplete; runtime queries over admitted ground facts may not
invent a different relation.

## Behavior and dispatch terms

**Selector.** The exact identity of one operation shape as defined by the
selector specification. Parameter types are not part of selector identity.

**Dispatch route.** The declaration route by which a callable contribution can
serve selectors: an exact selector or a symbolic rest-capable declaration
route.

**Surface.** A structural behavioral contract consisting of exact entries,
symbolic rest entries, extension-tail state and the implicit reserved root base.
A surface is a contract, not an implementation table.

**Surface entry.** The contract for one exact selector in a surface: presence,
admitted route contract and compiler-derived routability.

**Route set.** The admitted set of callable arms effective for one exact
selector in one receiver/world context.

**Route arm.** One callable declaration/implementation contribution in a route
set. An arm is never a selector.

**Declared-arm evidence.** Compiler-owned evidence that a callable contract is
one declared arm of a surface/route relation. It does not assert that a runtime
send selected that arm.

**Selected-arm evidence.** Event-local evidence that the runtime route kernel
selected a particular admitted arm for one send.

**Route head.** Runtime dispatch machinery used to resolve/select among an
effective route set. A route head is not a source declaration, does not own
`Method` identity and is not portable semantic identity.

**Call site.** The caller-side operation contract, including exact selector,
argument contract, expected result and fixed route generic state required by
the typed-dispatch specification.

**Proven send.** A send whose required call/route/result facts are statically
established and whose persistent proof remains valid.

**Checked boundary.** An explicitly specified Dynamic/erased/native/reflective
transition at which missing static evidence is reconstructed and validated at
runtime. The core catalogue is closed by `checked-boundaries.md`.

## World and authority terms

**Dispatch world.** One immutable published snapshot of behavior-sensitive
dispatch state. One live send captures one world for all behavior-sensitive
phases of that send.

**Live operation.** An activation that captures the latest published world when
the activation starts.

**Exact implementation capability.** An authority-bearing handle to one
acquired implementation identity, such as `Method` or `DynamicMethod`.

**Snapshot capability.** A capability that retains a captured effective arm
inventory while possibly selecting among that frozen inventory.

**Persistent proof dependency.** A semantic proof established earlier whose
continued validity is required by a later activation, loaded code path or
capability.

**Viewer.** The lexical module context used for access-relative proof or
reflection.

**Authority.** Permission retained by an identity-bearing capability to invoke
or observe behavior that a later lexical viewer might not independently be
allowed to access.

**Capability provenance.** Hidden immutable acquisition information proving the
bounded authority carried by an authority-bearing capability.

**Declaration provenance.** The semantic declaration owner/context associated
with an arm. It is distinct from the caller viewer and from transferable
capability authority.

## Reflection and representation terms

**Semantic reification.** Recovery of the canonical semantic type/contract
facts required at runtime. Reification does not imply heap allocation.

**Reflection projection.** Immutable descriptive data derived from canonical
semantic or world state under a specified viewer/authority.

**Materialization.** Creation of a concrete Telos-visible reflection/capability
object from semantic state. A materialized wrapper's allocation identity is not
the semantic identity it describes unless the owning semantic specification
explicitly says otherwise.

**View representation.** A non-owning or arena-backed immutable representation
of reflection data that preserves the same observable value semantics without
eagerly allocating a container.

**Generated behavior.** Source-less behavior synthesized from a semantic recipe,
such as a proxy generated type and its logical arms.

**Generated type identity.** Canonical semantic identity derived from the
generation recipe. It excludes target allocation identity, authority token and
process-local world identity.

## Artifact terms

**Portable semantic identity.** Stable identity/encoding that remains meaningful
across processes and artifact loads.

**Artifact-local reference.** A deterministic index inside one artifact payload
used to connect portable records. It is not a runtime `TypeId`, pointer,
`ClassId`, object reference or world ID.

**Relocation.** Reconstruction of artifact-local/stable semantic references into
fresh receiving-process semantic identities.

**Declared contribution.** A source/semantic behavior contribution persisted in
an artifact before effective receiver/world behavior is linked.

**Effective behavior.** The linked, admitted behavior visible in one
`DispatchWorld`; it is derived from declarations, inheritance, traits/impls,
generated contributions and other linked inputs.

## Representation freedom

The following pairs must remain distinct:

```text
semantic type              != TypeDescriptor allocation
selector                   != route arm
surface                    != method table
route arm                  != route head
call contract              != execution authority
viewer                     != authority
type identity              != TypeId integer
portable identity          != DispatchWorld identity
descriptor observation     != executable Method capability
reification                != heap allocation
```

Collapsing any pair above is an architectural change and requires explicit
specification review.
