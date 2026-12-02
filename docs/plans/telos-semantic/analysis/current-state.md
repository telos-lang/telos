# Current implementation state

## Rust authority

Root `telos-semantic/src` is already a broad compiler subsystem. Observed areas include:

- `checker/`: declarations, bodies, calls, inference, patterns, control flow, rows, exhaustiveness and proofs;
- `types/`: store, relations, substitution, rows, kinds, families, variance, applications, projections and specialization;
- `db/` and `incremental/`: query products, scheduling, fingerprints and invalidation;
- `source_index/`: symbols, scopes, occurrences, sites and references;
- `prover/`, `explain/`, `termination/`, `effects/`;
- artifact, metadata, static evaluation, reflection and advisory/tooling products.

The Rust relation engine treats resource-bounded outcomes and semantic authority explicitly. Rust inference keeps solver-local inference variables outside canonical `TypeStore`. Preserve those invariants without copying the Rust implementation shape.

## Self-hosted parser

`packages/telos-parser` already provides typed syntax IDs and rich `TypeSyntax`: names, applications, tuples, unions, intersections, callables, records, exact cases, projections, existentials, lambdas, protocol forms, packs, static expressions and errors.

The parser explicitly does not own name lookup, type elaboration, dispatch or semantic construction. That makes this package the natural next self-hosted frontend component.

## Reflective typing

Reflective typing work models first-class runtime/reflection type metadata. Compiler-local inference terms, proof evidence and query state must remain distinct.

## Stress targets

`examples/ecom` contains roughly forty modules spanning accounting, authorization, catalog, inventory, pricing, logistics, manufacturing, schema, repositories, reporting and workflows.

Target progression:

1. focused fixtures;
2. selected parser modules;
3. complete `packages/telos-parser`;
4. `packages/http`;
5. `examples/ecom`;
6. `packages/telos-semantic` itself.

## Consequence

Start with indexing and type elaboration. Do not start with static evaluation, artifacts, full proof machinery or whole-crate parity.
