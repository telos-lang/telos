# Checkpoints

## C0 - Skeleton integrity

- planned package layout and subsystem facades exist;
- identity domains are nominally distinct;
- canonical type vs solver-term ownership is documented;
- candidate source passes available syntax audit;
- no production package is required yet.

## C1 - Semantic indexing

- deterministic package/module graph;
- declaration heads form before bodies;
- lexical scopes and imports are indexed;
- duplicate/ambiguous/missing-name diagnostics are tested;
- parser declaration inventory is stable across repeated runs.

## C2 - Type elaboration

- selected parser TypeSyntax forms map explicitly;
- equivalent closed forms reuse canonical IDs;
- malformed and unsupported forms are distinguished;
- source provenance is retained.

## C3 - Relation kernel

- identity/equivalence/subtype laws are tested;
- union/intersection normalization is deterministic;
- nominal hierarchy, tuples, callables and selected records work;
- recursive/adversarial queries terminate under budget.

## C4 - Inference

- inference IDs remain solver-local;
- occurs checks and rigid variables are verified;
- unsatisfiable, ambiguous and blocked outcomes are distinct;
- solved closed terms materialize canonically.

## C5 - Body checking

- chosen expression/call/pattern subset is typed;
- call resolution uses shared semantic authority;
- negative fixtures produce expected diagnostics;
- parser AST remains immutable.

## C6 - Incrementality

- explicit dependency graph;
- unchanged products reuse safely;
- controlled edits invalidate bounded dependents;
- stale products cannot survive input changes.

## C7 - Differential parity

- supported cases compare against Rust;
- unsupported and disagreement are separate;
- package summaries are deterministic and diffable.

## C8 - Self-hosting stress

- parser, HTTP and ecom analysis complete under budgets;
- semantic package analyzes itself;
- repeated self-analysis is deterministic;
- cold/incremental baselines are recorded;
- no known unbounded type/relation/inference explosion remains.
