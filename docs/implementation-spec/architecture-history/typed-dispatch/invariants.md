# Typed-dispatch architecture invariants

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative architecture invariants for Telos NEXT**, established 2026-11-16.

These invariants bind the implementation architecture across compiler, runtime,
reflection, generated mediation and artifact loading. They do not replace the
more specific language rules cited by the dispatch and reflection suites.

## Semantic kernel

- **ARCH-ONE-TYPE-ONTOLOGY.** The checker, runtime membership/type tests,
  reflection and artifact loader operate on one semantic type ontology. A
  runtime class model or descriptor representation may project that ontology
  but may not define a competing notion of type identity.

- **ARCH-CANONICAL-FORMATION.** Every subsystem that constructs a semantic
  composite uses the canonical type formation/normalization authority before
  the composite becomes observable or interned.

- **ARCH-ONE-RELATION.** Static and runtime subtype/membership questions are
  answered by the same semantic relation implementation or a mechanically
  shared kernel with identical rules. Runtime adapters may specialize inputs;
  they may not substitute a class-table approximation.

- **ARCH-GROUND-ADMISSION.** Runtime semantic queries are performed only on
  admitted ground facts. Symbolic compiler incompleteness is resolved before a
  runtime descriptor/call contract requiring a total answer is published.

## Behavioral kernel

- **ARCH-ONE-BEHAVIOR-MODEL.** Selectors, surfaces, route sets and route arms are
  the only ordinary typed-dispatch behavior model. Methods, families,
  reflection, bilateral operators, forwarding and proxies consume this model;
  none defines a second overload/dispatch relation.

- **ARCH-SELECTOR-ARM-SEPARATION.** Selector identity, declared-arm identity,
  selected-arm evidence and route-head machinery remain distinct.

- **ARCH-STATIC-RUNTIME-AGREE.** Static route coverage and runtime least-arm
  selection are views of the same admitted route relation and generic-fixing
  rules.

- **ARCH-ROOT-RESERVED-DERIVED.** Reserved-root/non-routable behavior is derived
  from the accepted surface rules. The architecture has no open-ended
  "sacred selector" registry.

## Worlds and execution

- **ARCH-ONE-WORLD-PER-SEND.** One live send captures one immutable
  `DispatchWorld`; lookup, applicability, generic fixing, selection, access and
  activation for that send use the same captured world.

- **ARCH-PUBLISH-BEFORE-OBSERVE.** Effective behavior is built and validated as
  a candidate world before atomic publication. No thread/capability observes a
  partially admitted world.

- **ARCH-PERSISTENT-PROOF-STABLE.** World publication preserves or explicitly
  invalidates/rebuilds every persistent proof dependency before a newer world
  becomes observable by dependent typed code.

- **ARCH-BOUNDARIES-CLOSED.** Missing typed evidence crosses into typed execution
  only through a checked boundary explicitly owned by the accepted dispatch
  suite.

## Reflection and authority

- **ARCH-REFLECTION-PROJECTION.** Reflection projects canonical semantic and
  captured-world state; it never reconstructs an independent type, surface,
  route-selection or method-identity ontology.

- **ARCH-DESCRIPTOR-NONEXECUTABLE.** Descriptive metadata does not itself grant
  operation, snapshot or exact-implementation authority.

- **ARCH-AUTHORITY-NONIDENTITY.** Viewer/authority may restrict observation or
  invocation, but cannot change semantic type identity, selector identity,
  route contract identity or generated type identity.

- **ARCH-AUTHORITY-NO-CACHE.** Cache contents and previously privileged
  materializations are never permission. Every viewer/authority-sensitive
  projection is guarded by the authority appropriate to the current operation.

## Artifacts and identity

- **ARCH-PORTABLE-IDENTITY.** Portable artifacts contain stable semantic
  identities or artifact-local references. Raw process-local handles such as
  `TypeId`, arena indexes without artifact qualification, pointers,
  `DispatchWorld` IDs and authority tokens are never portable identity.

- **ARCH-ARTIFACT-READMIT.** Artifact loading relocates portable semantic data
  through the canonical semantic kernel and rebuilds/validates effective
  behavior before publication. A compiler-produced artifact does not bypass
  admission merely because its producer was trusted.

- **ARCH-DECLARED-NOT-EFFECTIVE-PERSISTENCE.** Persisted declarations and
  semantic products are authoritative inputs; process-local route heads,
  inline-cache verdicts and current-world effective tables are derived runtime
  state unless an artifact owner explicitly defines a portable equivalent.

## Optimization and representation

- **ARCH-CACHE-NONSEMANTIC.** Cache presence, eviction, layout and privilege do
  not change a semantic answer. Every reused verdict is keyed/guarded by every
  semantic distinction that influenced it.

- **ARCH-REPRESENTATION-FREEDOM.** Reification and first-class reflection do not
  require uniform heap-object representation. Immutable arena views, stack
  views, virtual capabilities and escape promotion are permitted when
  observable semantics and lifetime are preserved.

- **ARCH-HOT-PATH-NO-ALLOCATION.** A cache-hit proven/selected send must be
  architecturally capable of executing without allocating reflection,
  descriptor, pack or route-head objects solely to recover semantic facts.

## Specification architecture

- **ARCH-ONE-RULE-OWNER.** Every active normative rule has one semantic owner.
  Architecture pages may impose composition constraints but do not duplicate
  language-rule ownership.

- **ARCH-DEPENDENCY-DIRECTION.** Higher-level capability/reflection/artifact
  adapters depend on lower semantic kernels; lower kernels do not call into
  user-visible reflection or capability APIs to obtain semantic truth.

- **ARCH-CONTRADICTION-FAIL-CLOSED.** A discovered contradiction between two
  accepted owners is a specification defect. Implementation must not select an
  interpretation opportunistically; the owners are reconciled before the
  contradictory path is treated as certified.

## Required dependency graph

A conforming implementation preserves the following conceptual dependency
direction even if physical crate boundaries differ:

```text
declarations / stable identities
          ↓
canonical type algebra + relation
          ↓
surface projection + route admission
          ↓
candidate-world linking
          ↓
immutable DispatchWorld
          ↓
send / callable execution
          ↓
reflection + capabilities
          ↓
generated mediation
          ↓
artifact/runtime/tooling adapters
```

Cycles in physical modules are permitted only when they do not reverse semantic
authority. In particular, descriptor code may call the semantic relation;
semantic relation correctness may not depend on constructing a public
descriptor object first.
