# Questions

Ordered by architectural leverage.

## Q001 — Generic parameter domain authority — highest priority

How should generic constraint syntax become a semantic domain product?

Current indexing still recognizes T: Type by token spelling. Required direction:

- declaration heads preserve constraint syntax/provenance;
- a later query resolves the classifier under the owner's workspace environment;
- Type is recognized only through CoreDeclarationRole::TypeClassifier;
- static classifications, subtype/equivalence/conformance restrictions and packs remain distinct;
- generic application, hierarchy and inference consume the same domain product.

## Q002 — Production package/compiler adapter

Define the adapter from resolved Archon/telos-modules projects into:

- PackageInput / ModuleInput;
- deterministic workspace ModuleId allocation or stable module identity;
- WorkspaceDependency aliases;
- canonical Universe designation;
- PreludeBindingInput;
- CoreDeclarationInput.

The adapter must not leak filesystem paths or native metadata into semantic algorithms.

## Q003 — Canonical Unit and FieldKey consumption

Once core roles are resolved:

- should zero tuple formation canonicalize directly to the source-backed Unit alias, or preserve tuple structure with an equivalence edge?
- how should the canonical FieldKey domain be represented without hard-coding a closed union in multiple subsystems?

## Q004 — External publication completeness

Which corpus features require external reexport/expose and selector-qualified selections before packages/telos-parser can be indexed without false diagnostics?

## Q005 — Stable identity across generations

Define source-derived package/module/declaration keys for C6 fingerprints and artifacts while keeping dense IDs for generation-local arrays/stores.

## Q006 — Type alias representation

Choose guarded query-time alias expansion versus named canonical alias nodes. Recursive aliases, diagnostics, editor identity and invalidation must remain bounded.

## Q007 — Reusable substitution

Design one substitution facility for generic aliases, generic superclass templates, conformance and later inference. Do not add subsystem-specific substitution.

## Q008 — Pack semantics

Tuple/callable/type-parameter pack shapes exist, but elaboration and relations remain blocked. Define canonical lane semantics, substitution and inference interaction.

## Q009 — Conformance and existentials

Determine the smallest self-hosted trait/protocol conformance authority needed for useful package analysis without prematurely porting the full Rust witness/proof subsystem.

## Q010 — Typed-expression publication

Choose sparse expression products versus a parallel typed arena. Do not clone the parser AST merely to attach types.

## Q011 — Incremental explanation evidence

Decide whether relation/inference explanations retain proof evidence eagerly or reconstruct bounded slices later.

## Q012 — Self-hosting bootstrap cycle

Define the pinned compiler/artifact sequence before telos-semantic participates in compiling or analyzing its promoted production package.
