# Semantic model

## Identity ownership

The current staged model distinguishes:

- `PackageId`
- `ModuleId`
- `DeclarationId`
- `ScopeId`
- `CallableId`
- `SemanticTypeId`
- `RecordRowId`
- `TypeParameterId`
- `InferVariableId`

Dense IDs are generation-local. A `SemanticWorkspace` owns shared allocation when indexing multiple packages so IDs do not collide within one generation. Stable cross-generation keys remain future C6 work.

## Source and declarations

Semantic source input is the parser's complete `ParseOutput<List<ItemId>>`.

A `DeclarationHead` records:

- semantic identity;
- declaration kind;
- named versus anonymous identity;
- local/exported publication;
- owning module/scope;
- declaration-owned generic parameter heads;
- exact parser declaration anchor plus outer attributed source anchor;
- source span.

Bodies and derived semantic facts are deliberately separate.

## Generic binders

Each generic binder has owner-plus-ordinal identity and records:

- variance: invariant / covariant / contravariant;
- mode: single / positional pack / labeled pack / complete pack;
- classifier/restriction category;
- source name and span.

Only single parameters classified exactly as proper `Type` participate in the initial C2 generic-application path.

## Scope and module targets

Lexical scopes bind names in distinct namespaces:

```text
Value
Type
Member
Module
```

A binding target is either:

```text
Declaration(DeclarationId)
Module(ModuleId)
```

This prevents whole-module imports from becoming synthetic declarations.

Module publication is a separate `ModuleSurface` product computed through direct exports plus export/reexport/expose propagation.

## Canonical semantic types

The current type algebra is:

```telos
data SemanticType {
  Any
  Never
  Dynamic
  Error

  Nominal(_ declaration: DeclarationId, _ arguments: List<SemanticTypeId>)
  Parameter(_ parameter: TypeParameterId)

  Tuple(_ shape: TupleType)
  Callable(_ shape: CallableType)
  Record(_ row: RecordRowId)

  Union(_ members: List<SemanticTypeId>)
  Intersection(_ members: List<SemanticTypeId>)
  Existential(_ requirement: SemanticTypeId)
}
```

Tuple identity includes labels and independent positional/labeled remainder lanes.

Callable identity includes parameter labels, rest mode, parameter type and result type.

## Canonical record rows

Rows are stored separately and referenced through `RecordRowId`.

A row contains unordered canonical fields and a tail:

```text
Closed
Anonymous(Unconstrained(keyType))
Anonymous(Typed(keyType, valueType))
Parameter(TypeParameterId)
Projection(SemanticTypeId)
```

Current field keys support symbolic identifier keys. Computed/static keys are deferred to static-value elaboration.

## TypeStore invariants

`TypeStore` owns both type and row canonicalization.

Structural keys are allocation-independent. They drive:

- interning;
- canonical member ordering;
- record-field ordering;
- equality of closed canonical representations.

C2 currently performs structural normalization only:

- union/intersection flattening;
- duplicate elimination;
- deterministic ordering;
- `Never`/ `Any` identities and absorptions;
- singleton collapse;
- tuple-with-`Never` collapse.

Relation-aware subtype absorption is C3 work.

## Relation outcome

```telos
data Relation {
  Proven
  Refuted
  Blocked(_ reason: RelationBlock)
}
```

Blocked is not refuted. Missing hierarchy, conformance, bounds, unsupported forms and budget exhaustion remain epistemically distinct.

## Hierarchy authority

`HierarchyIndex` is a derived product, not TypeStore state. It records explicit superclass edges, complete local hierarchy heads, blocked heads and hierarchy diagnostics.

`RelationAuthority` combines declaration metadata with optional hierarchy authority. Future conformance/bounds authorities extend this bundle rather than making the type store a workspace.

## Solver boundary

C4 solver terms remain intentionally absent from the canonical store. The invariant remains:

```text
InferVariableId != SemanticTypeId
```

Only sufficiently closed solver results may materialize into canonical semantic types.
