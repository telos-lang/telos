# Questions

Ordered by architectural leverage.

## Q001 — Package-loading input — partially resolved

The semantic boundary is now explicit parsed `ModuleInput` / `PackageInput`. Still open: the production adapter from Archon/compiler package discovery into those values, including dependency identities and module kinds.

## Q002 — External package dependency authority — highest priority

How should a workspace describe dependency edges between indexed packages and resolve absolute module paths without coupling semantic algorithms to Archon internals?

Required properties:

- all dependency declarations share one semantic identity generation;
- dependency package/module aliases are explicit;
- missing/ambiguous dependency targets are diagnostics;
- the mechanism supports a canonical Universe/core package without spelling-based identities.

## Q003 — Prelude/core surface injection — highest priority

Which canonical Universe declarations form the default semantic prelude, and how are those bindings injected into lexical lookup?

Do not special-case ordinary core types by spelling. The adapter must supply real `DeclarationId` identities.

## Q004 — Stable identity across generations

Current dense IDs are workspace-generation local. Define source-derived stable keys needed by C6 fingerprints/artifacts without making dense IDs themselves persistent.

## Q005 — Type alias authority

When C2 elaborates a type declaration, should aliases normalize eagerly, remain named semantic definitions with query-time expansion, or use a guarded mixed strategy? Recursive aliases and invalidation must remain bounded.

## Q006 — Generic superclass templates

C3 currently blocks generic subclasses such as `Child<T> is Base<T>`. Define substitution/template representation before enabling these edges.

## Q007 — Row/default-key authority

Open rows require canonical `FieldKey = Symbol | String | Int | Bool`. Resolve this only through the core-surface adapter, not source spelling.

## Q008 — Pack semantics

Tuple/callable/type-parameter pack representations exist, but elaboration and relations remain blocked. Define canonical lane semantics, substitution and inference interaction before enabling them.

## Q009 — Conformance and existentials

Determine the first self-hosted trait/protocol conformance authority required for useful package analysis without prematurely porting the entire Rust witness/proof subsystem.

## Q010 — Typed-expression publication

Choose sparse expression analysis products versus a parallel typed arena. Avoid cloning the parser AST only to attach types.

## Q011 — Incremental explanation evidence

Decide whether relation/inference explanations retain proof evidence eagerly or reconstruct bounded slices later.

## Q012 — Self-hosting bootstrap cycle

Define the pinned compiler and artifact sequence before `telos-semantic` participates in compiling/analyzing its own production package.
