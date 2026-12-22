# Matching completion

> [T0231 — Complete pattern matching across semantic and executable paths](../../../tasks/open/lang.pattern-matching-closure.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Status: repository-grounded planning workspace; not a second normative specification or implementation lifecycle.

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/const-data`  
Branch at baseline: `feat/const-data`  
Baseline HEAD: `d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8`

The checkout was already dirty with unrelated callable/dispatch/collection work when this workspace was created. Matching work must preserve that boundary.

## Mission

Complete Telos matching as one coherent compiler capability from source syntax through semantic identity, recursive proof/refinement, coverage, static evaluation, executable lowering, artifacts, incremental replay, diagnostics, tooling, and optimization.

The plan is intentionally conservative about syntax: it implements already-ratified semantics and repairs live pattern forms before proposing new ones.

> **Core rule:** matching consumes canonical Telos semantic identities. It is not a second type system, not ordinary method dispatch, not user equality, and not a generic matcher protocol.

## Scope classification

### A. Already-live source forms to stabilize

```telos
match value {
  _ => fallback
  name => use(name)
  'x' => character

  Result::Ok(payload) => use(payload)
  Ok(payload) => use(payload)
  Result::Ok(_) | Result::Error(_) => terminal

  (left, right) => pair(left, right)
  (first, name: named) => tuple(first, named)
  (_: name) => labeledTuple(name)

  [head, *tail] => sequence(head, tail)

  {name, age: years, **rest} => record(name, years, rest)

  Map {#name: item} => mapEntry(item)
}
```

Variant-family machinery also admits forms such as:

```telos
Case*
Case(first, ..., named: last)
```

These selector-family forms are not sequence/record rest syntax.

### B. Ratified but missing source capability

```telos
match value {
  n is Int    => n + 1
  s is String => s.size
  _           => 0
}
```

`name is T` is specified by `docs/spec/lang/typing/type-tests.md` and must use the one certified membership kernel.

### C. Required semantic capability with gated source spelling

Nominal `data` product decomposition is required by the product model, but the source pattern spelling is not cleanly represented in the current AST. C3 therefore requires a source-syntax ratification gate before publication.

### D. Explicitly deferred language extensions

Not part of this implementation program unless separately ratified:

- match guards;
- range patterns;
- arbitrary Int/String/measure exact-value patterns;
- alias/whole-value patterns;
- extractors/active patterns;
- general object/getter structural patterns;
- pattern intersection syntax;
- filtering `for` semantics.

## Repository facts that drive the plan

The live implementation already has a mature semantic matching subsystem:

- declaration-backed Variant candidates;
- exact-case/GADT proof environments;
- recursive usefulness/exhaustiveness;
- blocked proof outcomes;
- staged runtime pattern bindings;
- executable semantic projection;
- artifact persistence and incremental products.

But the audit identified concrete closure gaps:

1. `name is T` has no Pattern AST/parser/resolver/lowering form.
2. semantic sequence patterns recognize List/Array/Vector while runtime `ExecutablePattern::List` currently performs an exact List class test.
3. Record `**rest` is parsed and its child is semantically visited, but the resolved/executable Record pattern product does not retain a rest child/value projection.
4. static Map matching currently returns `NoMatch` unconditionally.
5. static List rest only supports wildcard rest; binding/nested rest is unsupported.
6. `StaticValueData::Data` is currently matched under the Variant static-evaluation arm, conflicting with the newer product identity model.
7. Record/Map coverage is intentionally opaque and must remain conservative until their exact pattern contracts justify stronger subtraction.
8. `for` currently raises on a lane-pattern mismatch; it is not an implicit pattern filter.
9. tooling witness formatting includes placeholder-like syntax that is not guaranteed to round-trip as Telos source.

These are first-class plan items, not incidental cleanup.

## Architecture

The pipeline is:

```text
source Pattern
    ↓
semantic PatternResolution
    ├── canonical identity / binding types / branch proof
    └── CoveragePattern → usefulness / residual / exhaustiveness
    ↓
frozen + artifact semantic products
    ↓
ExecutablePattern / MatchLoweringSpec
    ↓
staged runtime pattern execution
    ↓
VM / representation-aware structural operations
```

Static evaluation consumes the same resolved semantic patterns before runtime projection.

Read [Matching invariants](architecture/invariants.md) before changing any layer.

## Checkpoint sequence

| Checkpoint | Purpose | Depends on |
|---|---|---|
| [C0](checkpoints/C0-authority-and-contract-lock.md) | lock Sequence/Record/Map/product/site contracts | repository/spec audit |
| [C1](checkpoints/C1-type-patterns-one-membership-kernel.md) | implement ratified `name is T` end to end | C0 boundary lock |
| [C2](checkpoints/C2-existing-pattern-parity.md) | repair all already-live pattern forms and phase/site parity | C0; may overlap C1 carefully |
| [C3](checkpoints/C3-nominal-product-patterns.md) | implement product patterns with DataComponentId/projection authority | C0.D4 ratified 2026-12-01; C2 structural cleanup remains |
| [C4](checkpoints/C4-proof-coverage-artifact-tooling-closure.md) | close proof algebra, artifacts, incremental, tooling | C1–C3 as applicable |
| [C5](checkpoints/C5-lowering-and-performance-stabilization.md) | optimize without semantic drift | correctness checkpoints green |

No checkpoint may “complete” by weakening an authoritative spec to current implementation behavior.

## Reading order

1. [STATUS](STATUS.md)
2. [DECISIONS](DECISIONS.md)
3. [QUESTIONS](QUESTIONS.md)
4. [Invariants](architecture/invariants.md)
5. [Requirements traceability](analysis/requirements-traceability.md)
6. [Current implementation state](analysis/current-state.md)
7. [Gap ledger](analysis/gap-ledger.md)
8. [Semantic model](architecture/semantic-model.md)
9. [Pattern-site semantics](architecture/pattern-sites.md)
10. [Implementation ownership map](architecture/implementation-map.md)
11. [Compiler pipeline](architecture/pipeline.md)
12. [Persistence/tooling contract](architecture/persistence-and-tooling.md)
13. [Checkpoint sequence](checkpoints/README.md)
14. [Implementation patch map](implementation/README.md)
15. [Verification](verification/README.md) and [diagnostics](verification/diagnostics.md)
16. [Baseline evidence](../../../logs/planning/language/matching/evidence/baseline.txt)

## Program completion definition

Matching completion means:

- every live accepted pattern has one documented semantic contract;
- checker/static/runtime/site behavior agrees;
- `name is T` shares the one membership kernel;
- Product and Variant identity are separate;
- product visibility/slot-only rules are enforced;
- GADT/type-pattern facts are proof-correct and region-scoped;
- coverage never converts unknown into false/exhaustive;
- all new pattern semantic products survive artifacts/incremental replay;
- generated tooling syntax round-trips;
- missing semantic lowering fails closed;
- optimizations preserve evaluation-once, arm order, staged binding commit, and authority.

Normative specs are changed only through explicit specification work, not as an implementation convenience.
