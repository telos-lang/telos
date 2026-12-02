# Query model

## Goal

Be incremental by architecture before being incremental by implementation.

Every derived semantic fact has an explicit key, dependencies, immutable product, deterministic blocked/failure product and instrumentation.

## Candidate query families

```text
moduleIndex(ModuleId) -> ModuleIndex
declarationHead(DeclarationId) -> DeclarationHead
resolveName(ScopeId, Name, Namespace) -> Resolution
elaborateType(ModuleId, ScopeId, parser.TypeId) -> TypeElaboration
declarationType(DeclarationId) -> TypeAnalysis
relation(RelationKey) -> Relation
checkCallable(CallableId) -> CallableAnalysis
checkExpression(ExpressionKey) -> ExpressionAnalysis
```

Prefer typed query functions until a generic `Query<K,V>` abstraction proves ergonomic.

## Dependency recording

C6 introduces a workspace evaluation frame recording child query keys. Product reuse requires unchanged direct inputs, green/equivalent dependencies and unchanged semantic configuration/budget policy.

## Cycles

Legitimate semantic cycles require per-family SCC/fixpoint policy. Accidental recursion becomes an internal query-cycle failure, not stack overflow or partially initialized state.

## Determinism

Same inputs/configuration must produce the same diagnostics and serializable summaries independent of hash-map order or scheduling.
