# Collection operations

## Existing APIs

Branch Universe declares Iter.map/filter/filterMap/flatMap/zip, Iterate.find/any/all/fold/indexed/toList. Ordinary for syntax is demonstrated by core fixtures for iterable evaluation and capture freshness. Use exact selectors from the branch rather than old Iterable/Iterator docs. Note List.toList returns self: preserve independent copies via explicit traversal or a verified copy constructor.

## M1 inventory

- index: direct traversal of modules, scopes, dependencies, metrics and copy helpers; keep byte comparison and insertion-position search.
- module_link: find for first-match lookup, any for membership, direct traversal for copying, linking, selection and surface derivation. Keep offset-one traversal, pair alignment, fixed point until qualified replacements.
- workspace: map plus toList, using one allocator and preserving input order; regression checks empty input and shared identity.
- types/store: direct traversal for framing, key formation, tuple/callable construction, row candidates and recursive normalization. Keep byte comparison, interning position and insertion indices.
- types/elaborate: find for declarations and direct traversal of source type forms. Reverse parameter lookup must preserve innermost shadowing; paired template substitution retains index alignment.
- types/relation: direct member iteration and declaration find. Retain paired positional traversals; preserve early proof/refutation and blocked selection.
- symbol/scope: direct binding and target iteration; preserve precedence and distinct target order. Remaining reset-index merge can be rewritten explicitly in next batch.

## Next batch

Audit workspace_graph, workspace_authority, symbol/index, signature/*, constraint/*, conformance/*, types/alias*, types/hierarchy, types/substitution, types/parameter_domain, types/workspace_query, analysis, and tests. Classify each loop: direct traversal, search, map/filter, fold, indexed/paired, worklist, convergence, or mutating storage. Review aliasing and iterator mutation contracts before rewriting. Prefer meaningful local names and keep short-circuit returns in loops when closures obscure control flow.

## Higher-level examples (qualification pending)

```telos
const scopeCount = modules.fold(
  initial: 0,
  using: |count, module| count + module.scopes.size
)
```

Use strict zip only after verifying equal-length handling, lane evaluation, and absence of extra iterator pulls. Do not replace early return from an outer semantic method with return from a closure.

## Second pass

Workspace graph/authority, symbol index, signature and constraint formation, alias/hierarchy/substitution, and conformance modules now use direct loops and existing find/any/map. Workspace declaration inventory uses flatMap; package metrics use fold; member binder composition uses chain; offset tails use skip. Remaining pair-sensitive loops must be checked against strict zip semantics and existing duplicate diagnostic ordering. Use proposed List.copy/appendAll/findLast where applicable rather than writing package-local substitutes. See [Universe additions](universe/README.md).
