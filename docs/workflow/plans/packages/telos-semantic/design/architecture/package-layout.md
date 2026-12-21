# Current and planned package layout

```text
packages/telos-semantic/
  Archon.toml
  README.md

  src/
    .telos                 public facade
    identity.telos         semantic identity domains
    source.telos           parsed package/module inputs
    diagnostic.telos       semantic diagnostics
    index.telos            deterministic package indexing
    module_link.telos      import/export/reexport/expose fixpoint
    analysis.telos         package analysis envelope
    workspace.telos        generation-wide orchestration

    symbol/
      .telos
      generic.telos        generic binder identity/metadata
      declaration.telos    declaration heads/provenance
      scope.telos          namespaces, bindings, resolution
      index.telos          module declaration/scope/dependency formation

    types/
      .telos
      type.telos           canonical type shapes
      row.telos            canonical row shapes
      store.telos          type/row interning + structural normalization
      elaborate.telos      parser TypeSyntax -> semantic types
      hierarchy.telos      explicit superclass authority
      relation.telos       bounded subtype/equivalence kernel

    query/
      .telos
      key.telos            typed query-key vocabulary
      result.telos         Ready / Blocked / Invalid products

    # later checkpoints
    constraint/
    checker/
    explain/
    incremental/

  tests/
    .telos
    main.telos
    index_test.telos
    type_model_test.telos
    type_elaboration_test.telos
    relation_test.telos

  verification/
    ...
```

The semantic package source now lives at `packages/telos-semantic/`. The
`packages/telos` package provides the combined `telos.parser` and
`telos.semantic` public modules while depending on the standalone parser and
semantic packages.

## Ownership rules

- root facade exports the stable candidate API only;
- parser syntax remains immutable input;
- `symbol/` owns identity-bearing declarations/scopes, not type algorithms;
- `module_link.telos` owns package-local publication/import propagation;
- `types/store.telos` owns canonical type/row representation, not workspace lookup;
- `types/elaborate.telos` owns syntax-to-type conversion under explicit lexical/declaration authority;
- `types/hierarchy.telos` owns derived superclass authority;
- `types/relation.telos` consumes explicit authority and budgets;
- future solver-local inference belongs under `constraint/`, never in TypeStore;
- no generic `utils.telos` dumping ground.
