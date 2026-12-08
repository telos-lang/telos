# Nested block identity audit

Source-confirmed against feat/const-data HEAD 89fa9338f45d, 2026-12-08.

## Dispatch callable identity is not a block-literal identity

CallableId names a source callable contributing to one dispatch entry. Its owner is Declaration, Variant or Conformance; CallableLocalId distinguishes multiple source callables contributing typed arms to the same owner/side/selector entry.

CallableLocalId must not be reused as an ordinal for arbitrary nested block literals. That would conflate dispatch-entry source identity with lexical closure-site identity.

## SourceSiteId is the right local coordinate, but not durable identity

SourceSiteId is explicitly snapshot-local. It consists of:

- SourceOwner::Module(ModuleId) or SourceOwner::Callable(CallableId);
- a dense SourceSiteLocalId within that owner.

Expression sites are allocated under their enclosing CallableId and are independent of SourceRange. This makes a block's expression site a suitable local analysis coordinate for "this closure-producing syntax in this immutable snapshot".

However, the type documentation explicitly forbids reusing a SourceSiteId after its source snapshot is replaced unless guarded by SourceSiteRef/SnapshotId. It therefore cannot itself be a portable cross-package closure identity.

## Checker/compiler gap

TypedExpression and durable ExpressionAnalysis can carry callable: Option<CallableId>. Ordinary resolved calls populate that field.

Block-literal checking constructs callable type/capture knowledge but does not assign TypedExpression.callable. Advisory Expr::Block analyzes the body and returns Unknown.

Compiler lowering later invokes compile_block with the synthetic name "<closure>". FunctionState contains capture/receiver/control metadata but no semantic nested-block CallableId. The generated ClosureObject template is therefore a runtime/compiler object identity, not a portable semantic identity.

## Design consequence

Do not extend dispatch CallableId merely to make HOF analysis convenient.

A future HOF bridge should distinguish:

1. local block-site identity: SourceSiteRef or equivalent snapshot-guarded expression identity;
2. compiled block template identity: compiler/runtime local;
3. portable optimization identity, only if cross-package specialization needs one.

A durable optimization identity could be derived from stable enclosing callable identity plus a versioned body-local ordinal/fingerprint in an optimization-summary schema. That is a design candidate, not an existing Telos contract.

The first same-package HOF prototype can remain source-site-local and therefore does not require a new portable identity at all.
